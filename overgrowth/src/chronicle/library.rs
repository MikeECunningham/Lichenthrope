//! Local timeline library. Playback runs in the ordinary engine, with its
//! own seed, config overlay and transient campaign save. Closing the level
//! hands control back to the very same menu stack.
pub(super) mod history;
use super::{Reader, SESSION, Session, resume::Point};
use crate::host_abi::Text;
use std::{
    cell::RefCell,
    fs,
    io::{self, BufWriter},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

// A seed can span several maps. Reserve each diagnostic file independently
// so an earlier chapter (or another instance) can't block the next recording.
fn chapter_trace(root: &Path, kind: &str, seed: u32) -> io::Result<fs::File> {
    let mut name = format!("{kind}-{seed}.trace");
    for part in 1..=1024 {
        match fs::File::create_new(root.join(&name)) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                name = format!("{kind}-{seed}-{part}.trace");
            }
            result => return result,
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

fn menu_trace(root: &Path, kind: &str, seed: u32) -> Option<BufWriter<fs::File>> {
    std::env::var_os("LICH_TRACE_MENUS")?;
    match chapter_trace(root, kind, seed) {
        Ok(file) => Some(BufWriter::new(file)),
        Err(e) => {
            eprintln!("Skipping {kind} trace for seed {seed}: {e}");
            None
        }
    }
}

struct Film {
    path: PathBuf,
    bytes: u64,
    name: String,
    mode: String,
    map: String,
    modified: SystemTime,
    ticks: u64,
    id: [u8; 32],
    party: Option<Point>,
    checkpoint: Option<crate::session_saves::history::Checkpoint>,
    // During a map change an automatic run can have both its last-game
    // name and its archive name. Keep their separate selection keys.
    aliases: Vec<Film>,
}
impl Film {
    fn open(path: PathBuf, card: Option<(i32, [u8; 32], u64)>) -> Option<Self> {
        Self::open_for(path, card, None)
    }

    fn open_for(
        path: PathBuf,
        card: Option<(i32, [u8; 32], u64)>,
        chapter: Option<&[u8; 32]>,
    ) -> Option<Self> {
        let meta = path.symlink_metadata().ok()?;
        if !meta.is_file() {
            return None;
        }
        let reader = Reader::open_for(&path, chapter).ok()?;
        Self::from_reader(path, meta, &reader, card)
    }

    fn from_reader(
        path: PathBuf,
        meta: fs::Metadata,
        reader: &Reader,
        card: Option<(i32, [u8; 32], u64)>,
    ) -> Option<Self> {
        let modified = meta.modified().unwrap_or(UNIX_EPOCH);
        let name = if let Some((slot, id, ticks)) = card {
            if reader.id != id || reader.count != ticks {
                return None;
            }
            if slot == 0 {
                "Autosave".into()
            } else {
                format!("Slot {slot}")
            }
        } else {
            let name = path.file_stem()?.to_string_lossy();
            match name.as_ref() {
                "Last linked game" => "Last multiplayer game".into(),
                "Last game" => "Last local game".into(),
                name if name.starts_with("Branch ") => "Takeover".into(),
                name if name.starts_with("Linked - ") => "Multiplayer".into(),
                name if name.starts_with("Shared ") => {
                    label(name.rsplit_once(" - ").map_or(name, |p| p.0), 32)
                }
                name if name.starts_with("Game - ") => "Local game".into(),
                name => label(name, 28),
            }
        };
        Some(Self {
            name,
            bytes: meta.len(),
            path,
            modified,
            mode: label(
                reader.header.entry.as_ref().map_or("", |e| e.mode_label()),
                28,
            ),
            map: label(Path::new(&reader.header.level).file_stem()?.to_str()?, 38),
            ticks: reader.count,
            id: reader.id,
            party: Point::for_reader(reader),
            checkpoint: None,
            aliases: Vec::new(),
        })
    }
}
fn date(modified: SystemTime) -> String {
    let Some(local) = modified
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| d.as_secs().try_into().ok())
        .and_then(lichenthrope_storage::local_time)
    else {
        return String::new();
    };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        local.tm_year + 1900,
        local.tm_mon + 1,
        local.tm_mday,
        local.tm_hour,
        local.tm_min
    )
}

fn label(text: &str, n: usize) -> String {
    let mut chars = text
        .chars()
        .filter(|x| !x.is_control())
        .map(|c| if c == '_' { ' ' } else { c });
    let mut result: String = chars.by_ref().take(n).collect();
    if chars.next().is_some() {
        result.push_str("...")
    }
    result
}
fn catalog(root: &Path) -> Vec<Film> {
    catalog_for(root, None)
}

fn catalog_for(root: &Path, chapter: Option<&[u8; 32]>) -> Vec<Film> {
    let mut films = vec![];
    for (slot, path, id, ticks) in crate::session_saves::recordings(root) {
        if let Some(film) = Film::open_for(path, Some((slot, id, ticks)), chapter) {
            films.push(film)
        }
    }
    for snapshot in crate::session_saves::history::checkpoints(root) {
        if !snapshot.current
            && let Some((path, id, ticks)) = snapshot.tape
            && let Some(mut film) = Film::open_for(path, Some((0, id, ticks)), chapter)
        {
            film.name = "Checkpoint".into();
            films.push(film);
        }
    }
    if let Ok(files) = fs::read_dir(root.join("Replays")) {
        for entry in files.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "lct")
                && let Some(film) = Film::open_for(path, None, chapter)
            {
                films.push(film);
            }
        }
    }
    playable(films)
}

// A saved prefix can also be the complete match. Keep both ways of
// identifying it on one row, including when the final autosave is exact.
fn playable(mut films: Vec<Film>) -> Vec<Film> {
    films.sort_by_key(|f| match f.name.as_str() {
        "Last multiplayer game" => 0,
        "Last local game" => 1,
        slot if slot.starts_with("Slot ") => 2,
        "Autosave" => 3,
        _ => 4,
    });
    let mut unique = std::collections::BTreeMap::<_, Film>::new();
    for film in films.into_iter().filter(|f| f.ticks > 1) {
        unique
            .entry(film.id)
            .and_modify(|first| {
                if matches!(
                    first.name.as_str(),
                    "Last multiplayer game" | "Last local game"
                ) && (film.name == "Autosave" || film.name.starts_with("Slot "))
                {
                    first.name.push_str(" / ");
                    first.name.push_str(&film.name);
                }
                first.modified = first.modified.max(film.modified);
            })
            .or_insert(film);
    }
    let mut rows: Vec<_> = unique.into_values().collect();
    rows.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.path.cmp(&b.path)));
    rows
}
#[derive(Default)]
struct Library {
    root: PathBuf,
    films: Vec<Film>,
    last_error: String,
    previous: Option<Session>,
    recording: bool,
    continuing: bool,
    audience: Option<(
        lichenthrope_game::screening::Setup,
        crate::profiles::SavedSeats,
    )>,
    browse: bool,
}
thread_local! {
    static LOCAL:RefCell<Library>=RefCell::new(Library::default());
}
pub(super) fn init(root: PathBuf) {
    super::tape::recover(&root.join("Replays"));
    crate::session_saves::history::install_rotation(history::trim);
    lichenthrope_game::timeline::slot::register(prepare_slot);
    LOCAL.with_borrow_mut(|s| s.root = root)
}

#[cfg(test)]
pub(super) fn index_recordings(root: &Path) {
    LOCAL.set(Library {
        root: root.into(),
        films: catalog(root),
        ..Default::default()
    });
}

fn prepare_slot(slot: i32, map: &str) -> Result<lichenthrope_game::timeline::slot::Start, String> {
    // Validate the card, recording, active providers and output file before
    // accepting the load. The active session may still be using the same map.
    let session = LOCAL.with_borrow(|library| {
        let ready = SESSION.with(|current| {
            current.try_borrow().is_ok_and(|s| {
                s.as_ref().is_some_and(|s| {
                    s.link.is_none()
                        && s.reader.is_none()
                        && s.viewer.is_none()
                        && (!s.streaming() || library.previous.is_some())
                })
            })
        });
        if !ready {
            return Err("Return to the main menu before loading this save.".to_owned());
        }
        let (path, id, ticks) = crate::session_saves::recording(&library.root, slot)
            .ok_or("The saved timeline is unavailable.")?;
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) || ticks == 0 {
            return Err("The saved timeline is missing or empty.".into());
        }
        let mut session = library.read_film(path, id, true)?;
        if session.header.level != map
            || (session.header.entry.is_some()
                && !crate::session_saves::history::is_run(&library.root, slot))
            || session.branch != Some(ticks)
        {
            return Err("The replay does not belong to this standalone save.".into());
        }
        session.mounted(false)?;
        session.trace = menu_trace(&library.root, "resume", session.seed);
        Ok(session)
    })?;
    Ok(Box::new(move || {
        // Only the engine thread invokes this after disposing the old world.
        // The normal library exit restores the player's private save file.
        unsafe { lich_library_config(true) };
        if let Some(entry) = &session.header.entry
            && let Err(e) = entry.start(&session.header.level, None)
        {
            super::environment::clear();
            unsafe { lich_library_config(false) };
            eprintln!("Cannot start saved game in slot {slot}: {e}");
            return;
        }
        session.apply_slot_rules();
        LOCAL.with_borrow_mut(|library| {
            eprintln!(
                "Resuming slot {slot} at tick {}",
                session.branch.unwrap_or_default()
            );
            library.begin_playback(session);
        });
    }))
}
pub(super) fn automatic() -> bool {
    LOCAL.with_borrow(|s| s.recording)
}
unsafe extern "C" {
    fn lich_library_config(save: bool);
    fn lich_library_ready() -> bool;
}

pub(super) fn branch_path(root: &Path) -> Result<PathBuf, String> {
    if root.as_os_str().is_empty() {
        return Err("No replay directory selected.".into());
    }
    let dir = root.join("Replays");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros();
    let path = dir.join(format!("Branch auto-{stamp}.lct"));
    if path.exists() {
        return Err("Choose a new replay name.".into());
    }
    Ok(path)
}

// A filename alone could point to an older match, a previous chapter, or
// even a file replaced outside the game. Select the committed tape by ID.
thread_local! {
    static RECENT: std::cell::RefCell<Option<(String,[u8;32])>> = const {std::cell::RefCell::new(None)};
}

pub(super) fn remember(level: String, id: [u8; 32]) {
    RECENT.set(Some((level, id)));
}

pub(super) fn recent(level: &str) -> Option<[u8; 32]> {
    RECENT.with_borrow(|r| {
        r.as_ref()
            .filter(|(map, _)| map == level)
            .map(|(_, id)| *id)
    })
}

pub(super) fn root() -> PathBuf {
    LOCAL.with_borrow(|s| s.root.clone())
}
pub(super) fn party(index: usize) -> Result<Point, String> {
    LOCAL
        .with_borrow(|s| s.films.get(index).and_then(|f| f.party))
        .ok_or_else(|| "This replay does not contain a multiplayer party.".into())
}
pub(super) fn candidates(
    root: &Path,
    point: Point,
    prefixes: &mut super::resume::Prefixes,
) -> Vec<PathBuf> {
    let mut found: Vec<_> = catalog_for(root, Some(&point.header))
        .into_iter()
        .filter(|f| {
            f.party.is_some_and(|p| {
                if p.header == point.header && p.ticks < point.ticks {
                    prefixes.consider(p, &f.path);
                }
                p.possible(point)
            })
        })
        .collect();
    found.sort_by_key(|f| f.ticks);
    found.into_iter().map(|f| f.path).collect()
}

pub(super) fn film(at: usize) -> Option<super::watch::Film> {
    LOCAL.with_borrow(|s| {
        s.films
            .get(at)
            .filter(|f| f.ticks > 1)
            .map(|f| super::watch::Film {
                id: f.id,
                name: f.name.clone(),
                map: f.map.clone(),
                ticks: f.ticks,
                bytes: f.bytes,
            })
    })
}

pub(super) fn find_film(id: &[u8; 32], refresh: bool) -> Option<usize> {
    if refresh {
        lich_film_count(true);
    }
    LOCAL.with_borrow(|s| s.films.iter().position(|f| &f.id == id && f.ticks > 1))
}

pub(super) fn replay_dir() -> io::Result<PathBuf> {
    LOCAL.with_borrow(|s| {
        if s.root.as_os_str().is_empty() {
            return Err(io::Error::other("No local replay directory"));
        }
        Ok(s.root.join("Replays"))
    })
}

// No path or catalog index from the wire can select a file to share.
pub(super) fn recording(selected: &super::watch::Film) -> io::Result<fs::File> {
    LOCAL.with_borrow(|s| {
        let path = s
            .films
            .iter()
            .find(|f| f.id == selected.id)
            .map(|f| &f.path)
            .ok_or(io::ErrorKind::NotFound)?;
        let meta = path.symlink_metadata()?;
        if !meta.is_file() || meta.len() != selected.bytes {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let reader = Reader::open(path)?;
        if reader.id != selected.id || reader.count != selected.ticks {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(reader.into_file())
    })
}

pub(super) fn keep_recording(part: &Path, reader: &Reader) -> io::Result<()> {
    let dir = replay_dir()?;
    // Use the validated map and digest, never the name sent by the host.
    let map = Path::new(&reader.header.level)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .filter(|ch| ch.is_alphanumeric() || *ch == '_')
        .take(16)
        .collect::<String>();
    let digest = blake3::Hash::from_bytes(reader.id).to_hex();
    let path = dir.join(format!("Shared {map} - {}.lct", &digest[..16]));
    archive(part, &path, reader.id)?;
    let film = Film::from_reader(path.clone(), path.symlink_metadata()?, reader, None)
        .ok_or(io::ErrorKind::InvalidData)?;
    LOCAL.with_borrow_mut(|s| {
        s.films.retain(|old| old.path != path);
        s.films.insert(0, film);
    });
    Ok(())
}

pub(super) fn screen(id: [u8; 32], party: super::watch::Playback) -> Result<String, String> {
    if !super::active() || super::streaming() {
        return Err("Finish the current game before watching.".into());
    }
    let at = find_film(&id, false).ok_or("Refresh the replay list before starting.")?;
    LOCAL.with_borrow_mut(|library| {
        if library.previous.is_some() || library.audience.is_some() {
            return Err("A replay is already open.".into());
        }
        let saved = crate::profiles::suspend_seats()?;
        // Only the menu thread can enter or leave the projection session.
        let setup = match unsafe { lichenthrope_game::screening::Setup::enter() } {
            Ok(setup) => setup,
            Err(e) => {
                saved.restore();
                return Err(e);
            }
        };
        match library.launch(at, false) {
            Ok(level) => {
                super::with(|s| {
                    if let Some(v) = &mut s.viewer {
                        v.party = Some(party);
                    }
                });
                lichenthrope_game::spectator::configure(setup.count, setup.devices.clone());
                library.audience = Some((setup, saved));
                Ok(level)
            }
            Err(e) => {
                unsafe { setup.restore() };
                saved.restore();
                Err(e)
            }
        }
    })
}

pub(super) fn ready_to_join() -> bool {
    unsafe { lich_library_ready() }
}

pub(super) fn saved_party(slot: i32, level: &str) -> Result<Point, String> {
    let (path, id, ticks) = crate::session_saves::recording(&root(), slot)
        .ok_or("The selected save has no playable history.")?;
    let reader = Reader::open(&path).map_err(|e| e.to_string())?;
    if reader.header.level != level || reader.id != id || reader.count != ticks {
        return Err("The save changed before the match started.".into());
    }
    Point::for_reader(&reader).ok_or("This save has no multiplayer party.".into())
}

pub(super) fn connect_party(ready: super::menu::Ready) -> Result<(), String> {
    let saved = crate::profiles::suspend_seats()?;
    // Keep the actual lobby (party, transport and controllers) alive while
    // every peer runs a private copy of the exact same logical seats.
    let setup = match unsafe { lichenthrope_game::screening::Setup::enter() } {
        Ok(setup) => setup,
        Err(error) => {
            saved.restore();
            return Err(error);
        }
    };
    setup.play();
    if let Err(error) = connect(ready) {
        unsafe { setup.restore() };
        saved.restore();
        return Err(error);
    }
    LOCAL.with_borrow_mut(|library| library.audience = Some((setup, saved)));
    Ok(())
}

pub(super) fn connect(ready: super::menu::Ready) -> Result<String, String> {
    if super::streaming() || !super::active() {
        return Err("Return to the menu before joining.".into());
    }
    LOCAL.with_borrow_mut(|library| {
        if library.previous.is_some() || library.root.as_os_str().is_empty() {
            return Err("A game is already running.".into());
        }
        let super::menu::Ready {
            link,
            header,
            environment,
            count,
            prediction,
        } = ready;
        let room = header
            .entry
            .as_ref()
            .and_then(|e| e.room.as_ref())
            .ok_or("No match roster.")?;
        let level = header.level.clone();
        let mut launch = crate::Options {
            write: Some(library.root.clone().into()),
            seed: Some(header.seed),
            level: level.clone().into(),
            ..Default::default()
        };
        if !room.honour {
            let dir = library.root.join("Replays");
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let last = dir.join("Last linked game.lct");
            if let Some(restoring) = &link.resume {
                launch.timeline.replay = Some(restoring.path.clone());
                launch.timeline.seek = Some(restoring.ticks);
                launch.timeline.resume = true;
                launch.timeline.strict = true;
                launch.seed = None;
                launch.level.clear();
            }
            // The source could be Last linked game itself. Pin completed
            // sessions before publishing another file over the same name.
            let mut parent = None;
            if let Some(old) = Film::open(last.clone(), None) {
                let path = dir.join(history::archive_name(old.id, true));
                archive(&last, &path, old.id)
                    .map_err(|e| format!("Cannot retain the previous party: {e}"))?;
                if launch.timeline.replay.as_ref() == Some(&last) {
                    parent = Some(path);
                }
            }
            if let Some(path) = parent {
                launch.timeline.replay = Some(path);
            }
            launch.timeline.record = Some(last);
        }
        let mut session = super::build(&mut launch)?.ok_or("Cannot start a match.")?;
        if !room.honour {
            session.trace = menu_trace(&library.root, "match", header.seed);
        }
        if let Some(source) = &link.resume
            && session
                .reader
                .as_ref()
                .is_none_or(|r| r.id != source.source)
        {
            return Err("The replay changed during admission. Reopen the library.".into());
        }
        session.header = header;
        session.rollback = super::rollback::Window::new(Some(prediction));
        session.link = Some(link);
        unsafe { lich_library_config(true) };
        if let Err(e) = session.activate(environment, count, true) {
            super::environment::clear();
            unsafe { lich_library_config(false) };
            return Err(e);
        }
        let cfg = std::ffi::CString::new(format!(
            "no_dialogues: {}\nskip_loading_pause: true\n",
            session.header.no_dialogues
        ))
        .unwrap();
        unsafe { lichenthrope_game::load_config(&cfg) };
        library.last_error.clear();
        library.push(session, false);
        lichenthrope_game::timeline::log(false, &format!("Starting shared timeline on {level}"));
        eprintln!("Starting command match on {level}");
        Ok(level)
    })
}

impl Library {
    fn push(&mut self, session: Session, recording: bool) {
        crate::random::restore_seed(session.seed);
        session.publish_access();
        self.previous = SESSION.replace(Some(session));
        self.recording = recording;
    }
    fn launch(&mut self, at: usize, takeover: bool) -> Result<String, String> {
        if self.previous.is_some()
            || self.root.as_os_str().is_empty()
            || !unsafe { lich_library_ready() }
            || super::streaming()
        {
            return Err("Return to the main menu before opening a replay.".into());
        }
        let film = self.films.get(at).ok_or("Select a replay.")?;
        let mut session = self.read_film(film.path.clone(), film.id, takeover)?;
        let level = session.header.level.clone();
        unsafe { lich_library_config(true) };
        if let Err(e) = session.mounted(true) {
            super::environment::clear();
            unsafe { lich_library_config(false) };
            return Err(e);
        }
        eprintln!("Opening {} from the replay library", film.name);
        self.begin_playback(session);
        Ok(level)
    }
    fn read_film(&self, path: PathBuf, id: [u8; 32], takeover: bool) -> Result<Session, String> {
        let mut opts = crate::Options {
            write: Some(self.root.clone().into()),
            ..Default::default()
        };
        opts.timeline.replay = Some(path);
        opts.timeline.resume = takeover;
        opts.timeline.strict = takeover;
        if takeover {
            opts.timeline.record = Some(branch_path(&self.root)?);
        }
        let session = super::build(&mut opts)?.ok_or("Replay unavailable")?;
        if session.reader.as_ref().is_none_or(|r| r.id != id) {
            return Err("This replay has changed. Reopen the library.".into());
        }
        Ok(session)
    }
    fn begin_playback(&mut self, session: Session) {
        let cfg = std::ffi::CString::new(format!(
            "no_dialogues: {}\nskip_loading_pause: true\n",
            session.header.no_dialogues
        ))
        .unwrap();
        unsafe { lichenthrope_game::load_config(&cfg) };
        self.push(session, false);
    }
    fn record(&mut self, level: &str, no_dialogues: bool) -> Result<(), String> {
        if self.previous.is_some() || self.root.as_os_str().is_empty() || super::streaming() {
            return Ok(());
        }
        let path = self.root.join("Replays");
        fs::create_dir_all(&path).map_err(|e| e.to_string())?;
        let seed = super::with(|s| s.seed);
        let mut launch = crate::Options {
            write: Some(self.root.clone().into()),
            seed: Some(seed),
            level: level.into(),
            ..Default::default()
        };
        if no_dialogues {
            launch.flags.push("no_dialogues")
        }
        let last = path.join("Last game.lct");
        if let Some(old) = Film::open(last.clone(), None).filter(|old| old.ticks > 1) {
            let name = history::archive_name(old.id, false);
            archive(&last, &path.join(name), old.id)
                .map_err(|e| format!("Cannot keep the last game: {e}"))?;
        }
        launch.timeline.record = Some(last);
        let mut session = super::build(&mut launch)?.ok_or("Recording unavailable")?;
        session.trace = menu_trace(&self.root, "level", seed);
        session.header.entry = super::entry::Entry::capture()?;
        session.mounted(false)?;
        self.push(session, true);
        Ok(())
    }
}
// Last game is published by rename. Retain its inode (and checkpoint key)
// when a new map takes over. Replaying the same chapter can produce the
// same ID. Only an intact recording with that ID is safe to reuse.
fn archive(last: &Path, record: &Path, id: [u8; 32]) -> std::io::Result<()> {
    use std::io::{self, ErrorKind};
    match fs::hard_link(last, record) {
        Ok(()) => (),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            if !fs::symlink_metadata(record)?.is_file() || Reader::open(record)?.id != id {
                return Err(e);
            }
        }
        Err(_) => {
            // Some filesystems don't support hard links. Never follow an
            // existing link or overwrite an unrelated file on this path.
            let mut source = fs::File::open(last)?;
            let mut dest = fs::File::create_new(record)?;
            if let Err(e) = io::copy(&mut source, &mut dest).and_then(|_| dest.sync_all()) {
                drop(dest);
                let _ = fs::remove_file(record);
                return Err(e);
            }
            // A copy on a filesystem without hard links has today's
            // timestamp. Keep the original place in the autosave window.
            if let Ok(time) = source.metadata().and_then(|m| m.modified()) {
                let _ = dest.set_modified(time);
            }
        }
    }
    if let Some(parent) = record.parent() {
        super::files::sync_dir(parent)?;
    }
    Ok(())
}

fn preserve_chapter(root: &Path, prior: &mut Session, linked: bool) -> Result<(), String> {
    let Some(writer) = prior.writer.take() else {
        return Ok(());
    };
    let writer = writer.finish().map_err(|e| e.to_string())?;
    if writer.confirmed().is_none() {
        return Ok(());
    }
    let id = writer.commit().map_err(|e| e.to_string())?;
    prior.checkpoints.commit(&id);
    let dir = root.join("Replays");
    let last = dir.join(if linked {
        "Last linked game.lct"
    } else {
        "Last game.lct"
    });
    let name = Path::new(&prior.header.level)
        .file_stem()
        .and_then(|v| v.to_str())
        .unwrap_or("Map");
    let map: String = name
        .chars()
        .filter(|v| v.is_alphanumeric() || matches!(v, '-' | '_' | ' '))
        .take(38)
        .collect();
    let record = dir.join(history::archive_name(id, linked));
    archive(&last, &record, id).map_err(|e| format!("Could not preserve {map}: {e}"))?;
    history::trim(root);
    eprintln!("Archived {} ticks of {}", prior.frame, prior.header.level);
    Ok(())
}

#[unsafe(no_mangle)]
extern "C" fn lich_chain_film() -> bool {
    if !super::active() {
        return false;
    }
    LOCAL.with_borrow_mut(|state| {
        super::with(|session| {
            if session.error.is_some()
                || session.first_mismatch.is_some()
                || session.frame == 0
                || session.rollback.active()
                || session.link.as_ref().is_some_and(|l| l.return_at.is_some())
            {
                return false;
            }
            let linked = session.link.is_some();
            // A continuing film retains its command cursor, seed and
            // persistence permissions. A real return to a menu still
            // unloads it. Live network peers negotiate a new chapter below.
            if !linked
                && (session.follow_levels || session.reader.is_some() || session.branch.is_some())
            {
                return session.frame < session.until;
            }
            if state.previous.is_none() || session.reader.is_some() || !linked && !state.recording {
                return false;
            }
            if let Err(e) = preserve_chapter(&state.root, session, linked) {
                session.error = Some(format!("Could not close campaign chapter: {e}"));
                return false;
            }
            state.continuing = linked;
            linked
        })
    })
}

impl Library {
    fn next_level(&self, prior: &mut Session, map: &str) -> Result<(), String> {
        let mut hash = blake3::Hasher::new();
        hash.update(b"Lichenthrope next map v1")
            .update(&prior.seed.to_le_bytes())
            .update(&prior.frame.to_le_bytes())
            .update(map.as_bytes());
        let seed = u32::from_le_bytes(hash.finalize().as_bytes()[..4].try_into().unwrap());
        let mut options = crate::Options {
            write: Some(self.root.clone().into()),
            level: map.into(),
            seed: Some(seed),
            ..Default::default()
        };
        let honour = prior
            .header
            .entry
            .as_ref()
            .and_then(|e| e.room.as_ref())
            .is_some_and(|r| r.honour);
        if !honour {
            options.timeline.record = Some(self.root.join("Replays/Last linked game.lct"));
        }
        let mut next = super::build(&mut options)?.ok_or("Cannot record the next level")?;
        if !honour {
            next.trace = menu_trace(&self.root, "match", seed);
        }
        next.header.no_dialogues = prior.header.no_dialogues;
        next.header.environment = Some(
            prior
                .header
                .environment
                .as_ref()
                .ok_or("Missing asset manifest")?
                .next_map(map)?,
        );
        next.header.entry = if honour {
            prior.header.entry.clone()
        } else {
            let mut captured = super::entry::Entry::capture()?;
            // The live profile database belongs to the waiting room.
            // Keep the match's frozen, public selections across chapters.
            if let (Some(entry), Some(start)) = (&mut captured, &prior.header.entry) {
                entry.appearance.clone_from(&start.appearance);
                entry.upgrades.clone_from(&start.upgrades);
            }
            captured
        };
        let room = next
            .header
            .entry
            .as_ref()
            .and_then(|e| e.room.as_ref())
            .ok_or("Missing party after the map change")?;
        next.header.validate()?;
        let link = prior.link.as_mut().ok_or("Campaign link closed")?;
        if room.humans != link.required() {
            return Err("The number of command seats changed between levels.".into());
        }
        let bytes = rmp_serde::to_vec(&next.header).map_err(|e| e.to_string())?;
        // Use the same opt-in as the local observation trace. Never write
        // an Honour session or disclose the roster to a remote peer.
        if !honour && std::env::var_os("LICH_TRACE_MENUS").is_some() {
            let path = self.root.join(format!("match-{seed}.transition.json"));
            if let Ok(data) = serde_json::to_vec(&next.header)
                && let Err(err) = fs::write(path, data)
            {
                eprintln!("Cannot write local transition trace: {err}");
            }
            eprintln!(
                "Command transition at {} to {map} manifest {}",
                prior.frame,
                blake3::hash(&bytes)
            );
        }
        link.next_level(prior.frame, *blake3::hash(&bytes).as_bytes())?;
        next.rollback = prior.rollback.restart();
        next.open_writer()?;
        next.link = prior.link.take();
        next.publish_access();
        crate::random::restore_seed(seed);
        eprintln!("Continuing command session on {map} with seed {seed}");
        *prior = next;
        Ok(())
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_chain_start(map: &Text) -> bool {
    LOCAL.with_borrow_mut(|state| {
        if !std::mem::take(&mut state.continuing) {
            return true;
        }
        super::with(|s| {
            let result = std::str::from_utf8(map.bytes())
                .map_err(|e| e.to_string())
                .and_then(|name| state.next_level(s, name));
            match result {
                Ok(()) => true,
                Err(error) => {
                    eprintln!("Map change rejected: {error}");
                    s.error = Some(error);
                    false
                }
            }
        })
    })
}

pub(super) fn leave() {
    LOCAL.with_borrow_mut(|state| {
        let Some(mut previous) = state.previous.take() else {
            return;
        };
        let local = super::with(|s| s.link.as_ref().map(|l| l.local_count));
        if let Some(n) = local {
            // The game has already disposed the outgoing scene. Restore its
            // original local roster before the menu can accept another invite.
            unsafe { lichenthrope_game::timeline::retire(n) };
            lichenthrope_game::timeline::persistence::predict(false);
        } else if !state.recording {
            // The film can contain a lobby even for a solo viewer. Its local
            // simulation outlives level disposal unless we explicitly retire
            // it. A real recording is still owned by the live game.
            unsafe { lichenthrope_game::timeline::retire(0) };
        }
        if state.audience.is_some() {
            super::with(|s| {
                if let Some(party) = s.viewer.as_ref().and_then(|v| v.party.as_ref()) {
                    party.close();
                }
            });
        }
        crate::random::restore_seed(previous.seed);
        previous.frame = 0;
        super::mod_sync::reset();
        previous.publish_access();
        let session = SESSION.replace(Some(previous));
        if !state.recording {
            super::environment::clear();
            unsafe { lich_library_config(false) };
        }
        if let Some((setup, saved)) = state.audience.take() {
            unsafe { setup.restore() };
            saved.restore();
            unsafe { lichenthrope_game::screening::refresh_party() };
            super::watch::returned();
        }
        state.continuing = false;
        let recording = std::mem::take(&mut state.recording);
        if let Some(s) = session {
            let writing = s.writer.is_some();
            if let Err(error) = super::close(s, recording) {
                eprintln!("Timeline: {error}");
                if local.is_some() {
                    super::menu::disconnected();
                }
                state.last_error = error;
            } else if writing {
                history::trim(&state.root);
            }
        }
    })
}
#[unsafe(no_mangle)]
extern "C" fn lich_auto_film(level: &Text, no_dialogues: bool) {
    if !super::active() {
        return;
    }
    let Ok(path) = std::str::from_utf8(level.bytes()) else {
        return;
    };
    if super::streaming() {
        super::with(|s| {
            if s.destination.is_none() || s.error.is_some() {
                return;
            }
            let start = || {
                if path != s.header.level {
                    return Err("Recording opened a different map".into());
                }
                if s.header.entry.is_some() {
                    let mut data = super::entry::Entry::capture()?
                        .ok_or("Campaign launch did not enter its story")?;
                    if let Some(start) = &mut s.header.entry
                        && s.link.is_some()
                    {
                        data.appearance = start.appearance.take();
                        data.upgrades = start.upgrades.take();
                    }
                    s.header.entry = Some(data);
                }
                s.open_writer()
            };
            let mut try_start = start;
            if let Err(error) = try_start() {
                s.error = Some(error)
            }
        });
        return;
    }
    LOCAL.with_borrow_mut(|s| {
        if let Err(e) = s.record(path, no_dialogues) {
            eprintln!("Cannot record level: {e}")
        }
    })
}
#[unsafe(no_mangle)]
extern "C" fn lich_finish_film() -> bool {
    if super::checkpoint::changing_level() {
        return false;
    }
    if LOCAL.with_borrow(|state| state.previous.is_some()) {
        // A library film or a lobby chapter has an interactive parent.
        leave();
        return false;
    }
    // A command-line recording normally owns one scene. Even when
    // following levels a return to the menu ends it. There are no ticks
    // to wait for in the menu. Normal shutdown commits the confirmed prefix
    // and still reports premature termination during strict verification.
    super::active() && super::with(|s| s.streaming() && s.frame != 0)
}
#[unsafe(no_mangle)]
extern "C" fn lich_menu_film() -> bool {
    LOCAL.with_borrow(|s| s.previous.is_some() && !s.recording)
}
#[unsafe(no_mangle)]
extern "C" fn lich_film_browse(set: bool, value: bool) -> bool {
    LOCAL.with_borrow_mut(|s| {
        if set {
            s.browse = value
        }
        s.browse
    })
}
#[unsafe(no_mangle)]
extern "C" fn lich_film_count(refresh: bool) -> i32 {
    if !super::active() {
        return 0;
    }
    LOCAL.with_borrow_mut(|s| {
        if refresh {
            s.films = catalog(&s.root)
        }
        s.films.len().min(i32::MAX as usize) as i32
    })
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_film_label(out: *mut Text, index: i32, field: i32) -> *mut Text {
    let value = LOCAL.with_borrow(|s| {
        if field == 11 {
            return crate::session_saves::history::WINDOW.to_string();
        }
        if field == 3 {
            return label(&s.last_error, 80);
        }
        let Some(film) = s.films.get(index as usize) else {
            return String::new();
        };
        match field {
            0 => film.name.clone(),
            1 => film.map.clone(),
            2 if film.ticks < 120 => "<1 s".into(),
            6 => film.mode.clone(),
            7 => film.delete_key(),
            2 => super::viewer::time(film.ticks),
            5 => film
                .checkpoint
                .as_ref()
                .map(|c| c.date.clone())
                .unwrap_or_else(|| date(film.modified)),
            8 => match &film.checkpoint {
                Some(c) if c.current => "current",
                Some(_) => "checkpoint",
                None => "run",
            }
            .into(),
            9 => {
                if film.ticks > 1 {
                    "1".into()
                } else {
                    String::new()
                }
            }
            10 => film
                .checkpoint
                .as_ref()
                .map(|c| c.image.clone())
                .unwrap_or_default(),
            4 => film
                .party
                .map_or_else(String::new, |p| p.players.to_string()),
            _ => String::new(),
        }
    });
    unsafe { Text::create(out, value.as_bytes()) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_film_open(out: *mut Text, index: i32, play: bool) -> *mut Text {
    let value = LOCAL.with_borrow_mut(|s| {
        s.last_error.clear();
        match s.launch(index as usize, play) {
            Ok(level) => level,
            Err(e) => {
                eprintln!("Replay: {e}");
                s.last_error = e;
                String::new()
            }
        }
    });
    unsafe { Text::create(out, value.as_bytes()) }
}

#[cfg(test)]
mod tests {
    use super::super::{Header, Writer};
    use super::*;

    #[test]
    fn chapters_with_the_same_seed_never_overwrite_a_trace() {
        use std::io::Write;
        let root = std::env::temp_dir().join(format!("chapter-trace-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for data in [b"first", b"intro"] {
            chapter_trace(&root, "level", 42)
                .unwrap()
                .write_all(data)
                .unwrap();
        }
        assert_eq!(fs::read(root.join("level-42.trace")).unwrap(), b"first");
        assert_eq!(fs::read(root.join("level-42-1.trace")).unwrap(), b"intro");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn library_only_accepts_complete_local_recordings() {
        let root = std::env::temp_dir().join(format!("library-test-{}", std::process::id()));
        let dir = root.join("Replays");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.lct");
        let mut writer = Writer::create(
            path.clone(),
            &Header {
                level: "Data/Levels/Practice_Room.xml".into(),
                seed: 12,
                no_dialogues: false,
                environment: Some(crate::chronicle::environment::tests::sample()),
                entry: None,
                level_history: Default::default(),
                witness: crate::chronicle::tape::WITNESS,
            },
        )
        .unwrap();
        writer.push(&[], Some([15; 16])).unwrap();
        writer.push(&[], None).unwrap();
        fs::write(dir.join("bad.lct"), b"bad").unwrap();
        assert!(catalog(&root).is_empty());
        let id = writer.commit().unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&path, dir.join("alias.lct")).unwrap();
        // Creating a symlink can require special privileges on Windows.
        // A directory is another invalid destination for the same check.
        #[cfg(windows)]
        fs::create_dir(dir.join("alias.lct")).unwrap();
        assert!(archive(&path, &dir.join("alias.lct"), id).is_err());
        assert!(archive(&path, &dir.join("bad.lct"), id).is_err());
        assert_eq!(fs::read(dir.join("bad.lct")).unwrap(), b"bad");
        let saved = dir.join("saved.lct");
        archive(&path, &saved, id).unwrap();
        archive(&path, &saved, id).unwrap();
        assert_eq!(catalog(&root).len(), 1, "same history appears only once");
        assert!(archive(&path, &saved, [99; 32]).is_err());
        fs::remove_file(path.clone()).unwrap();
        assert_eq!(Reader::open(&saved).unwrap().id, id);
        let path = saved;
        let films = catalog(&root);
        assert_eq!(films.len(), 1);
        assert_eq!(films[0].id, id);
        assert_eq!(films[0].map, "Practice Room");
        let slot = Film::open(path.clone(), Some((0, id, 2))).unwrap();
        let mut last = Film::open(path.clone(), None).unwrap();
        last.name = "Last multiplayer game".into();
        let rows = playable(vec![slot, last]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "Last multiplayer game / Autosave");

        let last = dir.join("Last linked game.lct");
        let archive_path = dir.join(history::archive_name(id, true));
        let index = root.join("Cache/Chronicle");
        fs::create_dir_all(&index).unwrap();
        let cache = index.join(format!("{}.lcx", blake3::Hash::from_bytes(id)));
        fs::write(&cache, b"test cache").unwrap();
        archive(&path, &last, id).unwrap();
        archive(&path, &archive_path, id).unwrap();
        let library = Library {
            root: root.clone(),
            films: history::matches(&root),
            ..Default::default()
        };
        assert_eq!(library.films.len(), 1);
        assert_eq!(library.films[0].path, last);
        assert_eq!(library.films[0].aliases[0].path, archive_path);
        assert!(library.delete_match("../saved.lct").is_err());
        let key = library.films[0].delete_key();
        fs::rename(&last, dir.join("other.lct")).unwrap();
        fs::write(&last, b"changed").unwrap();
        assert!(library.delete_match(&key).is_err());
        assert_eq!(fs::read(&last).unwrap(), b"changed");
        fs::remove_file(&last).unwrap();
        fs::rename(dir.join("other.lct"), &last).unwrap();
        // The archived name is validated too, before either file is removed.
        fs::rename(&archive_path, dir.join("other.lct")).unwrap();
        fs::write(&archive_path, b"unexpected replacement").unwrap();
        assert!(library.delete_match(&key).is_err());
        assert_eq!(Reader::open(&last).unwrap().id, id);
        assert_eq!(fs::read(&archive_path).unwrap(), b"unexpected replacement");
        fs::remove_file(&archive_path).unwrap();
        fs::rename(dir.join("other.lct"), &archive_path).unwrap();
        library.delete_match(&key).unwrap();
        assert!(!last.exists() && !archive_path.exists());
        assert!(history::matches(&root).is_empty());
        assert_eq!(Reader::open(&path).unwrap().id, id);
        assert!(Film::open(path.clone(), Some((1, [0; 32], 1))).is_none());
        assert!(cache.is_file());
        let shared = dir.join(format!(
            "Shared Practice Room - {}.lct",
            &blake3::Hash::from_bytes(id).to_hex()[..16]
        ));
        fs::rename(&path, &shared).unwrap();
        assert!(history::matches(&root).is_empty());
        let shared_film = Film::open(shared.clone(), None).unwrap();
        assert!(library.delete_match(&shared_film.delete_key()).is_err());
        fs::rename(&shared, &last).unwrap();
        let last_copy = Library {
            root: root.clone(),
            films: history::matches(&root),
            ..Default::default()
        };
        last_copy
            .delete_match(&last_copy.films[0].delete_key())
            .unwrap();
        assert!(!cache.exists());
        fs::remove_dir_all(root).unwrap()
    }
}
