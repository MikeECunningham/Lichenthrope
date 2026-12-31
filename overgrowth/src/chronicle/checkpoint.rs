//! State at a completed tick. Save typed values, object IDs and container
//! lengths. Native pointers and references never leave a single visit.
mod cache;
mod mounted;
pub(super) mod navigation;
mod pages;
mod scene;
mod timing;
mod vm;
use crate::host_abi::Handle;
use lichenthrope_game::CheckpointScene;
use std::collections::BTreeMap;
const LIMIT: usize = 64 << 20;

// Visit by level script order, then active hotspots and actors, exactly
// as we traverse them in the checkpoint. The callbacks run only after
// every borrowed SDK view has been dropped.
pub(crate) fn finalize_scripts() {
    crate::script_vm::finalize_step(|pending| {
        let result = unsafe {
            scene::loaded_scripts(|_, _, context| {
                let engine = lichenthrope_game::script_state::lich_ck_engine(context);
                if let Some(entry) = crate::script_vm::Scheduled::acquire(engine.cast()) {
                    pending.push(entry);
                }
                Ok(())
            })
        };
        if let Err(e) = result {
            super::with(|s| s.error = Some(format!("Cannot collect script state: {e}")));
        }
    });
}
pub(crate) type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, Default)]
pub(crate) struct Archive {
    bytes: Vec<u8>,
    inherited: Option<mounted::Inherited>,
    pages: Vec<pages::Page>,
    page_cursor: usize,
    cursor: usize,
    reading: bool,
    failure: Option<&'static str>,
    unsupported: BTreeMap<String, usize>,
}

impl lichenthrope_game::rules::Archive for Archive {
    unsafe fn region(&mut self, p: *mut u8, len: usize) -> Result<()> {
        unsafe { self.field(p.cast(), len) }
    }
    fn flag(&mut self, input: bool) -> Result<bool> {
        let mut byte = u8::from(input);
        self.data(std::slice::from_mut(&mut byte))?;
        match byte {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("invalid flag in gameplay table"),
        }
    }
}

impl crate::physics::checkpoint::Archive for Archive {
    fn position(&self) -> Option<usize> {
        Some(self.cursor)
    }

    fn loading(&self) -> bool {
        self.reading
    }
    fn data(&mut self, bytes: &mut [u8]) -> Result<()> {
        self.data(bytes)
    }
    unsafe fn field(&mut self, cell: Handle, size: usize) -> Result<()> {
        unsafe { self.field(cell, size) }
    }
    #[track_caller]
    fn matches(&mut self, n: u32) -> Result<()> {
        self.matches(n)
    }
}
impl Archive {
    #[cfg(test)]
    pub(crate) fn into_reader(self) -> Self {
        Self {
            reading: true,
            cursor: 0,
            page_cursor: 0,
            ..self
        }
    }
    pub(crate) fn loading(&self) -> bool {
        self.reading
    }
    fn range(&mut self, len: usize) -> Result<std::ops::Range<usize>> {
        let pos = self.cursor;
        self.cursor = self
            .cursor
            .checked_add(len)
            .filter(|&n| n <= LIMIT)
            .ok_or("checkpoint exceeds budget")?;
        if self.reading && self.cursor > self.bytes.len() {
            return Err("truncated checkpoint");
        }
        Ok(pos..self.cursor)
    }
    pub(crate) fn data(&mut self, value: &mut [u8]) -> Result<()> {
        let range = self.range(value.len())?;
        if self.reading {
            value.copy_from_slice(&self.bytes[range])
        } else {
            self.bytes.extend_from_slice(value)
        }
        Ok(())
    }
    /// Only for initialized primitive storage returned by the scene visitor.
    /// In particular there are no C++ objects with internal pointers here.
    pub(crate) unsafe fn field(&mut self, cell: Handle, size: usize) -> Result<()> {
        if size == 0 {
            return Ok(());
        }
        if cell.is_null() || size > LIMIT {
            return Err("invalid scalar storage");
        }
        let range = self.range(size)?;
        if self.reading {
            unsafe { std::ptr::copy_nonoverlapping(self.bytes[range].as_ptr(), cell.cast(), size) }
        } else {
            let data = unsafe { std::slice::from_raw_parts(cell.cast::<u8>(), size) };
            self.bytes.extend_from_slice(data)
        }
        Ok(())
    }
    pub(crate) fn word(&mut self, n: u32) -> Result<u32> {
        let mut data = n.to_le_bytes();
        self.data(&mut data)?;
        Ok(u32::from_le_bytes(data))
    }
    #[track_caller]
    pub(crate) fn matches(&mut self, n: u32) -> Result<()> {
        let actual = self.word(n)?;
        if actual != n {
            eprintln!(
                "Checkpoint layout at {} ({}): expected {n}, found {actual}",
                std::panic::Location::caller(),
                self.cursor - 4
            );
            return Err("incompatible scene or script layout");
        }
        Ok(())
    }
    pub(crate) fn size(&mut self, n: usize, limit: usize) -> Result<usize> {
        let size = self.word(n.try_into().map_err(|_| "container too large")?)? as usize;
        if size > limit {
            return Err("invalid container length");
        }
        Ok(size)
    }
    // A prediction anchor can be several MiB. Reuse only its allocation.
    // In particular, a previously restored anchor is still in read mode.
    pub(super) fn reset(&mut self) {
        self.bytes.clear();
        self.inherited = None;
        self.pages.clear();
        self.page_cursor = 0;
        self.cursor = 0;
        self.reading = false;
        self.failure = None;
        self.unsupported.clear();
    }

    pub(super) fn restore(
        &mut self,
        scene: &mut CheckpointScene,
        capture: &mut pages::Capture,
    ) -> Result<()> {
        self.reading = true;
        self.cursor = 0;
        self.page_cursor = 0;
        self.failure = None;
        self.unsupported.clear();
        crate::script_vm::reconstruct(|| self.visit(scene, capture))
    }
    pub(super) fn visit(
        &mut self,
        graph: &mut CheckpointScene,
        capture: &mut pages::Capture,
    ) -> Result<()> {
        let scene = graph.as_ptr();
        let mut sample = timing::Sample::start();
        if self.reading {
            capture.base.expand(self)?;
        }
        // Restore actor, item and decal identities before reading any
        // script handle, collision pair, equipment or attack history.
        unsafe { capture.roster(self, scene)? }
        // SAFETY: visits are synchronous, on the main thread at the fixed
        // tick barrier. The owning SDK containers never escape each visit.
        sample.mark("roster");
        unsafe { scene::visit(self, scene, &mut sample, capture)? }
        sample.mark("physics");
        let mut lap = lichenthrope_game::timeline::watch::origin();
        self.value(&mut lap)?;
        if self.loading() {
            lichenthrope_game::timeline::watch::restore(lap);
        }
        if let Some(msg) = self.failure {
            return Err(msg);
        }
        // SAFETY: same main-thread visit as above. Restore only after the
        // shape and identities of all scene objects have been checked.
        let mut ids = if self.reading {
            Vec::new()
        } else {
            graph.update_order(None)?
        };
        self.value(&mut ids)?;
        if self.reading {
            graph.update_order(Some(&ids))?;
        }
        // Card and story bookkeeping lives off the scene graph. Retain
        // only this campaign's records. UI slot choices survive rewinds.
        use lichenthrope_game::timeline::persistence;
        let mut saves = if self.reading {
            persistence::State::default()
        } else {
            unsafe { persistence::snapshot()? }
        };
        self.value(&mut saves)?;
        unsafe {
            persistence::visit_json(|p| lichenthrope_game::rules::json(self, p.cast(), false))?;
        }
        crate::session_mods::checkpoint(self)?;
        super::mod_sync::checkpoint(self.loading(), |values| self.value(values))?;
        lichenthrope_game::rules::with_sight(|sight| self.value(sight))?;
        lichenthrope_game::rules::with_traits(|state| self.value(state))?;
        lichenthrope_game::random::games::checkpoint(self, false)?;
        lichenthrope_game::rules::with_regroup(self.loading(), |state| self.value(state))?;
        self.game_rules(graph)?;
        if let Some(msg) = self.failure {
            return Err(msg);
        }
        if self.size_in_bytes() > LIMIT || self.pages.len() > pages::MAX_PAGES {
            return Err("checkpoint exceeds budget");
        }
        if self.page_cursor != self.pages.len() || (self.reading && self.cursor != self.bytes.len())
        {
            return Err("trailing checkpoint fields");
        }
        if self.reading {
            unsafe { persistence::restore(saves)? };
        } else {
            capture.base.compact(self);
        }
        sample.finish(self);
        Ok(())
    }
    fn game_rules(&mut self, graph: &mut CheckpointScene) -> Result<()> {
        let scene = graph.as_ptr();
        // SAFETY: exclusive engine barrier with the local roster in place.
        // The visitors rebind actor IDs and scene ownership on a read.
        unsafe {
            lichenthrope_game::rules::score(self)?;
            lichenthrope_game::rules::loadouts(self)?;
            lichenthrope_game::rules::progression(self, scene)?;
            lichenthrope_game::rules::challenge(self, scene)?;
            lichenthrope_game::rules::director(self, scene)?;
            factions(self, scene)
        }
    }
    /// The MessagePack representation is internal to this executable. Use
    /// a length-delimited value so corruption cannot read into another table.
    pub(crate) fn value<T: serde::Serialize + serde::de::DeserializeOwned>(
        &mut self,
        value: &mut T,
    ) -> Result<()> {
        self.bounded_value(value, 8 << 20)
    }
    fn bounded_value<T: serde::Serialize + serde::de::DeserializeOwned>(
        &mut self,
        value: &mut T,
        limit: usize,
    ) -> Result<()> {
        if self.reading {
            let length = self.size(0, limit)?;
            let bytes = self.range(length)?;
            *value =
                rmp_serde::from_slice(&self.bytes[bytes]).map_err(|_| "invalid gameplay table")?;
        } else {
            let mut buffer = rmp_serde::to_vec(value).map_err(|_| "cannot store gameplay table")?;
            self.size(buffer.len(), limit)?;
            self.data(&mut buffer)?;
        }
        Ok(())
    }
    fn skip(&mut self, kind: &str) {
        *self.unsupported.entry(kind.to_string()).or_default() += 1;
    }
}
struct Visit {
    name: std::ffi::CString,
    level: Vec<u8>,
    offset: u64,
    keys: super::Keys,
    opening_rules: Option<Vec<u8>>,
}
#[derive(Default)]
pub(super) struct Index {
    pub(super) capture: pages::Capture,
    pub(super) navigation: [u8; 32],
    pub target: u64,
    interval: u64,
    chapter: u64,
    // Names come from the mounted engine, never from a checkpoint file.
    visited: BTreeMap<u64, Visit>,
    returning: bool,
    pending: Option<cache::Entry>,
    later: Option<cache::Entry>,
    start: Option<cache::Entry>,
    recent: std::collections::VecDeque<cache::Entry>,
    last_saved: u64,
    store: Option<cache::Store>,
    recording: Option<cache::Recording>,
}
impl Index {
    /// A new header can have a different encoded size. A checkpoint from
    /// the viewer, even one at the right tick, has the old stream offset.
    /// Start the new index with a fresh capture of the selected frame.
    pub(super) fn begin_branch(&mut self, tick: u64) {
        self.recording = None;
        self.start = None;
        self.visited.clear();
        self.recent.clear();
        self.pending = None;
        self.later = None;
        self.last_saved = 0;
        self.target = tick;
        if let Some(store) = &self.store {
            match store.record() {
                Ok(record) => self.recording = Some(record),
                Err(e) => eprintln!("Branch checkpoint cache unavailable: {e}"),
            }
        }
    }

    /// The last local match, a manual save or an autosave can be a
    /// strict prefix of a live match. Its device-authenticated anchors
    /// remain usable after the host has advanced to a different digest.
    pub(super) fn extend(&mut self, prefixes: &[[u8; 32]]) {
        let Some(store) = &self.store else {
            return;
        };
        let mut best = self
            .later
            .as_ref()
            .or(self.pending.as_ref())
            .map_or(0, |e| e.tick);
        let mut chosen = None;
        for id in prefixes.iter().rev() {
            if let Ok(Some(entry)) = store.nearest_after(id, best, self.target) {
                best = entry.tick;
                chosen = Some((entry, id));
            }
        }
        if let Some((entry, id)) = chosen {
            lichenthrope_game::timeline::log(
                false,
                &format!(
                    "Reusing verified local checkpoint at tick {} of {}",
                    entry.tick, self.target
                ),
            );
            self.route(entry, 0, id);
        }
    }

    pub fn new(
        path: &std::path::Path,
        interval: u64,
        target: u64,
        reader: Option<&super::Reader>,
    ) -> Self {
        let mut state = Self {
            interval,
            target,
            ..Self::default()
        };
        let store = match cache::Store::new(path) {
            Ok(store) => store,
            Err(e) => {
                eprintln!("Checkpoint cache unavailable: {e}");
                return state;
            }
        };
        if let Some(reader) = reader
            && target > 1
        {
            match store.nearest(&reader.id, target) {
                Ok(entry) => state.pending = entry,
                Err(e) => eprintln!("Ignoring stale checkpoint index: {e}"),
            }
        }
        // Seeking can begin in an already cached prefix and reach new
        // territory later in the film. The store merges successful writes
        // and never replaces a good index with an empty recording.
        match store.record() {
            Ok(record) => state.recording = Some(record),
            Err(e) => eprintln!("Checkpoint recording unavailable: {e}"),
        }
        state.store = Some(store);
        if let (Some(reader), Some(entry)) = (reader, state.pending.take()) {
            state.route(entry, 0, &reader.id);
        }
        state
    }
    /// The playback viewer retains a bounded set of uncompressed anchors.
    /// The first is kept for Home even on a read-only installation.
    fn remember(&mut self, tick: u64, offset: u64, keys: &super::Keys, state: &Archive) {
        if tick != 1 && !tick.is_multiple_of(120) {
            return;
        }
        let entry = cache::Entry {
            chapter: self.chapter,
            tick,
            offset,
            keys: keys.clone(),
            state: state.clone(),
        };
        if tick == 1 {
            self.start = Some(entry);
            return;
        }
        self.recent.retain(|e| e.tick != tick);
        self.recent.push_back(entry);
        // Count each immutable allocation once even if all sixteen seek
        // points share it. Home has its own lifetime, as before.
        let mut seen = std::collections::HashSet::new();
        let mut bytes = 0;
        let mut retain = 0;
        for entry in self.recent.iter().rev().take(16) {
            let state = &entry.state;
            bytes += state.bytes.len() + state.pages.len() * size_of::<pages::Page>();
            for page in &state.pages {
                if seen.insert(page.as_ptr()) {
                    bytes += page.len();
                }
            }
            if bytes > (16 << 20) {
                break;
            }
            retain += 1;
        }
        while self.recent.len() > retain {
            self.recent.pop_front();
        }
    }
    // A long campaign film can span several level loads. Restore the last
    // usable checkpoint in this chapter, let the ordinary campaign script
    // issue its level change and only then restore the next chapter. Never
    // apply a roster from a different map to the current scene. Keep at
    // most the current hop and the final destination decompressed.
    fn route(&mut self, entry: cache::Entry, frame: u64, id: &[u8; 32]) {
        if entry.chapter == self.chapter {
            self.pending = Some(entry);
            return;
        }
        if entry.chapter < self.chapter {
            return;
        }
        let mut limit = entry.chapter;
        self.later = Some(entry);
        if let Some(store) = &self.store {
            while limit > frame + 1 {
                // Leave the last command of the previous chapter in the
                // stream. It may queue the actual level transition.
                let Ok(Some(hop)) = store.nearest_after(id, frame, limit - 1) else {
                    break;
                };
                if hop.tick <= frame || hop.chapter < self.chapter {
                    break;
                }
                if hop.chapter == self.chapter {
                    self.pending = Some(hop);
                    break;
                }
                limit = hop.chapter;
            }
        }
    }

    fn enter(&mut self, frame: u64, id: Option<&[u8; 32]>) {
        if self.chapter == frame {
            return;
        }
        self.chapter = frame;
        self.capture = pages::Capture::default();
        self.pending = None;
        if let (Some(id), Some(entry)) = (id, self.later.take()) {
            self.route(entry, frame, id);
        }
    }

    /// A relative transport command belongs to the user's cursor. During
    /// catch-up the simulation can be several 64-tick batches behind it.
    /// Keep the requested position across an earlier chapter's reload too.
    pub(super) fn cursor(&self, frame: u64) -> u64 {
        if self.returning || self.pending.is_some() {
            self.target
        } else {
            self.target.max(frame)
        }
    }

    fn seek(&mut self, at: u64, frame: u64, id: &[u8; 32]) -> bool {
        let better = |t: u64| t <= at && (at < frame || t > frame);
        let near = self
            .start
            .iter()
            .chain(&self.recent)
            .filter(|e| better(e.tick))
            .max_by_key(|e| e.tick);
        let mut candidate = near.cloned();
        let floor = candidate
            .as_ref()
            .map_or(if at < frame { 0 } else { frame }, |c| c.tick);
        if candidate.as_ref().is_none_or(|c| c.tick < at)
            && let Some(store) = self.store.as_ref()
            && let Ok(Some(entry)) = store.nearest_after(id, floor, at)
        {
            candidate = Some(entry);
        }
        if candidate.is_none() && at < frame {
            eprintln!("No earlier replay checkpoint is available");
            self.target = frame;
            return false;
        }
        self.target = at;
        self.pending = None;
        self.later = None;
        if let Some(entry) = candidate {
            if entry.chapter < self.chapter {
                if !self.visited.contains_key(&entry.chapter) {
                    eprintln!("The earlier level is not mounted in this viewer");
                    self.target = frame;
                    return false;
                }
                self.returning = true;
                self.pending = Some(entry);
            } else {
                self.route(entry, frame, id);
            }
        }
        self.pending.is_some()
    }
    fn save_due(&self, tick: u64, branch: Option<u64>) -> bool {
        self.recording.is_some()
            && tick > self.last_saved
            && (tick.is_multiple_of(self.interval) || branch == Some(tick))
            && branch.is_none_or(|t| tick >= t)
    }
    pub fn snapshot(&mut self, id: &[u8; 32]) {
        if let (Some(w), Some(store)) = (&mut self.recording, &self.store)
            && let Err(e) = w.snapshot(store, id)
        {
            eprintln!("Cannot index save checkpoint: {e}");
        }
    }
    pub fn commit(&mut self, id: &[u8; 32]) {
        if let (Some(w), Some(store)) = (self.recording.take(), self.store.as_ref())
            && let Err(e) = w.commit(store, id)
        {
            eprintln!("Cannot commit checkpoint index: {e}")
        }
    }
}
#[unsafe(no_mangle)]
extern "C" fn lich_chapter_begin(path: &crate::host_abi::Text, level: &crate::host_abi::Text) {
    super::mod_sync::reset();
    super::ENTRY_PENDING.set(true);
    super::with(|s| {
        let index = &mut s.checkpoints;
        let first = if index.returning {
            index.pending.as_ref().is_some_and(|e| e.chapter == 0)
        } else {
            s.frame == 0
        };
        let empty = lichenthrope_game::timeline::persistence::History::default();
        let recorded = if first && s.reader.is_some() {
            Some(&s.header.level_history)
        } else if first && s.link.is_some() {
            Some(&empty)
        } else {
            None
        };
        lichenthrope_game::timeline::persistence::begin_level(recorded);
        if index.returning {
            let entry = index.pending.as_ref().expect("return destination");
            let visit = &index.visited[&entry.chapter];
            if visit.name.as_bytes() != path.bytes() || visit.level != level.bytes() {
                s.error = Some("The engine opened a different replay chapter".into());
                return;
            }
            // Prime the loaded scene with its original first command.
            // The first tick creates VM globals and local cameras that
            // do not exist at the end of loading. Verify it normally.
            if let Err(e) = s.reader.as_mut().expect("viewer").jump(visit.offset) {
                s.error = Some(e.to_string());
                return;
            }
            s.current.clone_from(&visit.keys);
            s.expected = None;
            s.frame = entry.chapter;
            lichenthrope_game::timeline::advance(s.frame);
            index.chapter = entry.chapter;
            index.capture = pages::Capture::default();
            index.returning = false;
            return;
        }
        let id = s.reader.as_ref().map(|r| &r.id);
        index.enter(s.frame, id);
        if s.viewer.is_some()
            && let Ok(name) = std::ffi::CString::new(path.bytes())
            && let Some(Ok(offset)) = s.reader.as_mut().map(|r| r.offset())
        {
            index.visited.insert(
                s.frame,
                Visit {
                    name,
                    level: level.bytes().to_vec(),
                    offset,
                    keys: s.current.clone(),
                    opening_rules: None,
                },
            );
        }
    })
}

// Replaying an earlier chapter loads the original actors again, but the
// campaign keeps its accounts and difficulty between maps. Restore this
// small part of the opening state before even the first verified command.
// A fresh run through the same map creates a new Visit at its own tick.
pub(crate) fn chapter_rules(scene: &mut CheckpointScene) {
    super::with(|s| {
        let Some(visit) = s.checkpoints.visited.get_mut(&s.frame) else {
            return;
        };
        let mut archive = Archive {
            reading: visit.opening_rules.is_some(),
            bytes: visit.opening_rules.take().unwrap_or_default(),
            ..Archive::default()
        };
        if let Err(e) = archive.game_rules(scene) {
            s.error = Some(format!("Cannot rewind the chapter rules: {e}"));
        } else if archive.cursor != archive.bytes.len() {
            s.error = Some("Incomplete chapter rules".into());
        } else {
            visit.opening_rules = Some(archive.bytes);
        }
    });
}

pub(crate) fn confirmed_chapter_ticks() -> Option<u64> {
    super::SESSION.with_borrow(|slot| {
        let s = slot.as_ref()?;
        Some(
            s.rollback
                .confirmed(s.frame)
                .saturating_sub(s.checkpoints.chapter),
        )
    })
}

pub(super) fn changing_level() -> bool {
    super::active()
        && super::SESSION.with_borrow(|slot| slot.as_ref().is_some_and(|s| s.checkpoints.returning))
}

pub(crate) enum Navigation {
    Play,
    Takeover,
    Apply,
    Load(std::ffi::CString, Vec<u8>),
    Wait,
}

pub(crate) fn load_failed() {
    super::with(|s| {
        s.checkpoints.returning = false;
        s.checkpoints.pending = None;
        s.checkpoints.target = s.frame;
        eprintln!("Could not resolve the earlier replay level");
    });
}

pub(crate) fn requested() -> bool {
    super::with(|s| {
        s.error.is_none()
            && !s.rollback.active()
            && s.first_mismatch.is_none()
            && (s.checkpoints.pending.is_some()
                || (s.viewer.is_some() && (s.frame == 1 || s.frame.is_multiple_of(120)))
                || s.checkpoints.save_due(s.frame, s.branch))
    })
}
pub(crate) fn navigation() -> Navigation {
    use Navigation::*;
    super::with(|s| {
        if s.error.is_some() {
            return Play;
        }
        if s.checkpoints.returning {
            return Wait;
        }
        if let (Some(viewer), Some(reader)) = (&mut s.viewer, &s.reader)
            && let Some(dest) = viewer.destination.take()
        {
            let at = dest.clamp(1, s.until - 1);
            eprintln!("Replay seek from {} to {at}", s.frame);
            if s.checkpoints.seek(at, s.frame, &reader.id) {
                if s.checkpoints.returning {
                    let chapter = s.checkpoints.pending.as_ref().unwrap().chapter;
                    let visit = &s.checkpoints.visited[&chapter];
                    return Load(visit.name.clone(), visit.level.clone());
                }
                return Apply;
            }
        }
        if s.checkpoints.cursor(s.frame) == s.frame && super::viewer::takeover(s) {
            return Takeover;
        }
        Play
    })
}
pub(crate) fn at_destination() -> bool {
    super::with(|s| {
        if s.frame == 0 || s.frame != s.checkpoints.target {
            return false;
        }
        if s.branch == Some(s.frame) && s.reader.take().is_some() {
            s.expected = None;
            if let Some(link) = &mut s.link
                && let Err(e) = link.prime(&s.current)
            {
                s.error = Some(e);
                return false;
            }
            s.publish_access();
            eprintln!("Control returned at tick {}", s.frame);
        }
        true
    })
}
pub(crate) fn service(scene: &mut CheckpointScene) {
    super::with(|s| {
        let index = &mut s.checkpoints;
        if let Some(mut entry) = index.pending.take() {
            // The first tick initializes scripts, input seats and cameras.
            // A mismatch in scene topology falls back to the original state.
            let mut origin = Archive::default();
            if let Err(e) = origin.visit(scene, &mut index.capture) {
                eprintln!("No seek anchor: {e}");
                return;
            }
            if s.viewer.is_some()
                && s.frame == 1
                && index.start.is_none()
                && let Some(Ok(offset)) = s.reader.as_mut().map(|r| r.offset())
            {
                index.remember(s.frame, offset, &s.current, &origin);
            }
            // Prime a second tick only if first-tick spawns are still
            // waiting for a player script. This tick is verified normally.
            if s.frame == index.chapter + 1
                && entry.tick > s.frame + 1
                && unsafe { scene::awaiting_control(scene.as_ptr()) }.unwrap_or(false)
            {
                index.pending = Some(entry);
                return;
            }
            if let Err(e) = entry.state.restore(scene, &mut index.capture) {
                eprintln!("Skipping incompatible checkpoint: {e}");
                if let Err(fatal) = origin.restore(scene, &mut index.capture) {
                    s.error = Some(format!("Cannot recover seek anchor: {fatal}"));
                }
                return;
            }
            if std::env::var_os("LICH_CHECKPOINT_TEST").is_some() {
                let mut rebuilt = Archive::default();
                // Inspect the restored world independently. Reusing the
                // source pages here would mask a missed physics write.
                if let Err(e) = rebuilt.visit(scene, &mut index.capture.inspector()) {
                    eprintln!("Checkpoint inspection failed: {e}");
                } else if rebuilt.pages != entry.state.pages {
                    eprintln!("Checkpoint recovery differs in shared pages");
                } else if rebuilt.bytes != entry.state.bytes {
                    let changes = rebuilt
                        .bytes
                        .iter()
                        .zip(&entry.state.bytes)
                        .enumerate()
                        .filter_map(|(i, (a, b))| (a != b).then_some(i))
                        .collect::<Vec<_>>();
                    eprintln!(
                        "Checkpoint recovery {}/{} bytes, {} changes, first {:?}",
                        rebuilt.bytes.len(),
                        entry.state.bytes.len(),
                        changes.len(),
                        &changes[..changes.len().min(24)]
                    );
                } else {
                    eprintln!("Checkpoint recovery exact");
                }
            }
            let Some(reader) = s.reader.as_mut() else {
                return;
            };
            if let Err(e) = reader.jump(entry.offset) {
                s.error = Some(e.to_string());
                return;
            }
            s.frame = entry.tick;
            if s.viewer.is_some() {
                lichenthrope_game::timeline::seek_complete();
            }
            lichenthrope_game::timeline::advance(s.frame);
            s.current = entry.keys;
            eprintln!(
                "Restored tick {}. Advancing {} ticks to requested view.",
                s.frame,
                index.target - s.frame
            );
            if s.branch != Some(s.frame) || s.writer.is_none() {
                return;
            }
        }
        let mut a = Archive::default();
        if let Err(e) = a.visit(scene, &mut index.capture) {
            eprintln!("Skipping checkpoint at {}: {e}", s.frame);
            return;
        }
        if std::env::var_os("LICH_CHECKPOINT_TEST").is_some() {
            eprintln!(
                "Checkpoint {}: {} bytes, external {:?}",
                s.frame,
                a.size_in_bytes(),
                a.unsupported
            );
        }
        let offset = if let Some(w) = &mut s.writer {
            match w.ready() {
                Ok(tape) => tape.offset(),
                Err(error) => {
                    s.error = Some(error.to_string());
                    return;
                }
            }
        } else if let Some(Ok(n)) = s.reader.as_mut().map(|r| r.offset()) {
            n
        } else {
            return;
        };
        if s.viewer.is_some() {
            index.remember(s.frame, offset, &s.current, &a)
        }
        if !index.save_due(s.frame, s.branch) {
            return;
        }
        index.last_saved = s.frame;
        if let (Some(w), Some(store)) = (index.recording.as_mut(), index.store.as_ref())
            && let Err(e) = w.append(store, index.chapter, s.frame, offset, &s.current, a)
        {
            eprintln!("Disabling checkpoint cache: {e}");
            index.recording = None;
        }
    })
}

// Type-erased native storage, always visited synchronously. The C++ side
// provides borrowed scalar ranges, individual strings and container views.
// All capacity decisions, compatibility checks and I/O stay on this side.
#[repr(C)]
#[derive(Clone, Copy)]
struct Scalar {
    ptr: Handle,
    bytes: usize,
}
impl Archive {
    fn text(&mut self, s: &mut crate::host_abi::Text) -> Result<()> {
        let n = self.size(s.bytes().len(), 1 << 20)?;
        let r = self.range(n)?;
        if self.reading {
            s.set(&self.bytes[r])
        } else {
            self.bytes.extend_from_slice(s.bytes())
        }
        Ok(())
    }
}

// Campaign affiliation is Rust-owned. During playback only the field values
// cross the archive. A fresh allocation rebinds the destination scene.
unsafe fn factions(a: &mut Archive, scene: Handle) -> Result<()> {
    unsafe { lichenthrope_game::rules::factions(scene.addr(), a.reading, |saved| a.value(saved)) }
}

/// Capture gameplay-specific counters and timers for a heartbeat. The
/// caller is the main thread immediately after the last scene update.
/// Never include native handles, a command peer address or local display data.
// The roots use the same archive visitor as checkpoints, without invoking
// a provider, loading storage or retaining live VM state on checksum workers.
pub(super) fn script_roots(scratch: &mut Vec<u8>) -> Result<()> {
    // Flat arrays write into an indexed byte range. Skip the navigation
    // and squad observations already present in the prefix.
    let mut a = Archive {
        cursor: scratch.len(),
        bytes: std::mem::take(scratch),
        ..Archive::default()
    };
    let result = unsafe {
        scene::loaded_scripts(|owner, index, context| vm::witness(&mut a, owner, index, context))
    };
    *scratch = a.bytes;
    result
}

pub(super) fn witness(
    tick: u64,
    scratch: &mut Vec<u8>,
    mut sections: Option<&mut super::diagnostics::Sections>,
) -> Result<()> {
    let trace = std::env::var("LICH_TRACE_WITNESS")
        .ok()
        .and_then(|x| x.parse::<u64>().ok())
        .is_some_and(|max| tick <= max);
    let mut start = 0;
    let mut part = |name: &'static str, archive: &Archive| {
        if let Some(index) = sections.as_deref_mut() {
            index.push((name, archive.bytes.len()));
        }
        if trace {
            let data = &archive.bytes[start..];
            eprintln!(
                "Rule checksum {tick} {name} {} {}",
                data.len(),
                &blake3::hash(data).to_hex()[..16]
            );
            start = archive.bytes.len();
        }
    };
    let mut a = Archive {
        bytes: std::mem::take(scratch),
        ..Archive::default()
    };
    a.bytes.clear();
    lichenthrope_game::rules::with_sight(|sight| a.value(sight))?;
    part("sight", &a);
    lichenthrope_game::rules::with_traits(|state| a.value(state))?;
    part("pvp", &a);
    {
        a.value(&mut lichenthrope_game::timeline::watch::origin())?;
        part("script_watch", &a);
    }
    {
        lichenthrope_game::random::games::checkpoint(&mut a, true)?;
        part("streams", &a);
    }
    // SAFETY: read-only field visitors. A scene is consulted only on load.
    unsafe {
        let scene = std::ptr::null_mut();
        lichenthrope_game::rules::points(&mut a)?;
        part("score", &a);
        lichenthrope_game::rules::loadouts(&mut a)?;
        part("gear", &a);
        lichenthrope_game::rules::accounts(&mut a)?;
        part("exp", &a);
        lichenthrope_game::rules::challenge(&mut a, scene)?;
        part("challenge", &a);
        lichenthrope_game::rules::director(&mut a, scene)?;
        part("director", &a);
        factions(&mut a, scene)?;
        part("teams", &a);
        {
            scene::coop(&mut a)?;
            lichenthrope_game::rules::with_regroup(a.loading(), |state| a.value(state))?;
            a.value(&mut lichenthrope_game::timeline::assignments())?;
            {
                a.value(&mut lichenthrope_game::timeline::team_changes())?;
            }
            {
                a.value(&mut lichenthrope_game::timeline::companions())?;
            }
            part("cooperation", &a);
            a.data(&mut crate::session_mods::fingerprint())?;
            part("mods", &a);
        }
        {
            let (round, armed) = lichenthrope_game::timeline::persistence::arena(|p| {
                lichenthrope_game::rules::json(&mut a, p.cast(), false)
            })?;
            a.data(&mut round.to_le_bytes())?;
            a.data(&mut [u8::from(armed)])?;
            part("arena", &a);
        }
        {
            a.witness_parameters()?;
            part("parameters", &a);
        }
    }
    if let Some(err) = a.failure {
        return Err(err);
    }
    *scratch = a.bytes;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recent_seek_budget_counts_resident_pages_once() {
        let mut index = Index::default();
        let mut state = Archive {
            pages: (0..144)
                .map(|_| pages::Page::from(vec![7; 65536]))
                .collect(),
            ..Default::default()
        };
        for tick in 1..=20 {
            state.pages[0] = pages::Page::from(vec![tick as u8; 65536]);
            index.remember(tick * 120, tick, &Default::default(), &state);
        }
        assert_eq!(index.recent.len(), 16);
        assert_eq!(index.recent[0].state.pages[0][0], 5);
        // The same number of pages in new allocations must be charged.
        state.pages = (0..144)
            .map(|_| pages::Page::from(vec![7; 65536]))
            .collect();
        index.remember(2520, 21, &Default::default(), &state);
        assert_eq!(index.recent.len(), 1);
    }

    #[test]
    fn actor_history_round_trips_in_place_and_rejects_truncated_transitions() {
        use lichenthrope_game::combat::AttackHistory;
        use std::collections::BTreeMap;
        // The wire record is a time/move pair and a sorted transition table.
        let moves = (
            Some((2.5_f32, (b"right".to_vec(), 1_i32, 2_i32))),
            BTreeMap::from([(42_u64, BTreeMap::from([(b"left".to_vec(), 1.5_f32)]))]),
        );
        let mut saved = Archive::default();
        saved.bounded_value(&mut moves.clone(), 1 << 20).unwrap();
        saved.reading = true;
        saved.cursor = 0;
        let mut history = AttackHistory::default();
        saved.bounded_value(&mut history, 1 << 20).unwrap();
        assert_ne!(history, AttackHistory::default());
        let mut again = Archive::default();
        again.bounded_value(&mut history, 1 << 20).unwrap();
        assert_eq!(again.bytes, saved.bytes);
        saved.bytes.pop();
        saved.cursor = 0;
        assert!(saved.bounded_value(&mut history, 1 << 20).is_err());
        assert_eq!(
            rmp_serde::to_vec(&history).unwrap(),
            rmp_serde::to_vec(&moves).unwrap()
        );
    }
    #[test]
    fn seek_waits_for_the_recorded_level_instead_of_replacing_the_old_roster() {
        let dir = std::env::temp_dir().join(format!("film-route-{}", std::process::id()));
        let store = cache::Store::new(&dir).unwrap();
        let id = [69; 32];
        let mut w = store.record().unwrap();
        for (chapter, tick) in [(0, 200), (0, 257), (257, 450), (500, 700)] {
            let mut state = Archive::default();
            state.bytes.push(123);
            w.append(
                &store,
                chapter,
                tick,
                tick + 9,
                &super::super::Keys::new(),
                state,
            )
            .unwrap();
        }
        w.commit(&store, &id).unwrap();
        let entry = store.nearest(&id, 720).unwrap().unwrap();
        let mut index = Index {
            store: Some(store),
            ..Index::default()
        };
        index.route(entry, 0, &id);
        // Tick 257 queued the map change. Re-execute it after the hop.
        assert_eq!(index.pending.take().unwrap().tick, 200);
        assert_eq!(index.later.as_ref().unwrap().tick, 700);
        index.enter(257, Some(&id));
        assert_eq!(index.pending.take().unwrap().tick, 450);
        index.enter(500, Some(&id));
        assert_eq!(index.pending.take().unwrap().tick, 700);
        assert!(index.later.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn reusing_an_anchor_keeps_only_its_allocation() {
        let mut a = Archive::default();
        a.data(&mut [0xcc; 16384]).unwrap();
        let base = a.bytes.as_ptr();
        a.reading = true;
        a.failure = Some("bad layout");
        a.skip("unsupported handle");
        a.reset();
        assert!(a.failure.is_none() && a.unsupported.is_empty());
        assert_eq!(a.cursor, 0);
        assert!(!a.reading);
        a.data(&mut [3, 2, 1]).unwrap();
        assert_eq!(a.bytes.as_ptr(), base);
        assert_eq!(a.bytes, [3, 2, 1]);
        a.reading = true;
        a.cursor = 0;
        let mut buf = [0; 3];
        a.data(&mut buf).unwrap();
        assert_eq!(buf, [3, 2, 1]);
        assert!(a.data(&mut [0]).is_err());
    }

    #[test]
    fn layout_length_and_capacity_guard_both_directions() {
        let mut a = Archive::default();
        a.matches(78).unwrap();
        assert_eq!(a.size(34, 300).unwrap(), 34);
        a.reading = true;
        a.cursor = 0;
        assert!(a.matches(79).is_err());
        assert!(a.size(0, 3).is_err());
        assert!(a.word(0).is_err());
        assert!(a.range(usize::MAX).is_err());
    }
}
