//! Local autosaves. Slot zero is Continue's live checkpoint. Earlier
//! checkpoints and full local and linked games share one age limit. Manual
//! cards, downloaded replays and files named by the user are outside it.
use super::{Film, LOCAL, Library, Path, PathBuf, Reader, UNIX_EPOCH, fs, io};
use crate::session_saves::{
    self,
    history::{self as cards, Checkpoint, WINDOW},
};
use std::time::SystemTime;

pub(super) fn archive_name(id: [u8; 32], linked: bool) -> String {
    let prefix = if linked { "Linked" } else { "Game" };
    format!(
        "{prefix} - {}.lct",
        &blake3::Hash::from_bytes(id).to_hex()[..16]
    )
}

// Match only the filenames created by the recorder. A previously downloaded
// or manually named copy of the exact same game is independently owned.
fn generated(path: &Path) -> bool {
    let Some(stem) = path.file_stem().and_then(|v| v.to_str()) else {
        return false;
    };
    if path.extension().is_none_or(|ext| ext != "lct") {
        return false;
    }
    matches!(stem, "Last linked game" | "Last game")
        || stem.strip_prefix("Branch auto-").is_some_and(|s| {
            !s.is_empty() && s.len() <= 24 && s.bytes().all(|b| b.is_ascii_digit())
        })
        || stem.rsplit_once(" - ").is_some_and(|(title, id)| {
            !title.starts_with("Shared ")
                && !title.starts_with("Branch ")
                && id.len() == 16
                && id.bytes().all(|b| b.is_ascii_hexdigit())
        })
}

impl Film {
    fn automatic_match(&self) -> bool {
        if !generated(&self.path) {
            return false;
        }
        let Some(name) = self.path.file_stem().and_then(|s| s.to_str()) else {
            return false;
        };
        let Some((title, suffix)) = name.rsplit_once(" - ") else {
            return true;
        };
        // Early campaign recordings used the level stem as their title.
        suffix == &blake3::Hash::from_bytes(self.id).to_hex()[..16]
            && (matches!(title, "Linked" | "Game") || title.replace('_', " ") == self.map)
    }

    fn checkpoint(snapshot: Checkpoint) -> Self {
        let film = snapshot
            .tape
            .as_ref()
            .and_then(|(path, id, ticks)| Self::open(path.clone(), Some((0, *id, *ticks))));
        let mut film = film.unwrap_or_else(|| Self {
            path: snapshot.path.clone(),
            bytes: 0,
            name: String::new(),
            mode: String::new(),
            map: String::new(),
            modified: snapshot.modified,
            ticks: 0,
            id: [0; 32],
            party: None,
            checkpoint: None,
            aliases: Vec::new(),
        });
        film.name = if snapshot.current {
            "Continue"
        } else {
            "Checkpoint"
        }
        .into();
        film.mode = snapshot.mode.clone();
        film.map = snapshot.map.clone();
        film.modified = snapshot.modified;
        film.checkpoint = Some(snapshot);
        film
    }

    // Bind the action to the displayed file, never to the current sort index.
    pub(super) fn delete_key(&self) -> String {
        let mut hash = blake3::Hasher::new();
        hash.update(self.path.as_os_str().as_encoded_bytes());
        hash.update(&self.id);
        hash.update(&self.bytes.to_le_bytes());
        if let Some(c) = &self.checkpoint {
            hash.update(c.path.as_os_str().as_encoded_bytes());
            hash.update(&c.identity);
        }
        hash.update(
            &self
                .modified
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
                .to_le_bytes(),
        );
        hash.finalize().to_hex().to_string()
    }

    fn checked_run(&self, root: &Path) -> Result<Reader, String> {
        let changed = "This game changed. Reopen Autosaves and try again.";
        let dir = root.join("Replays");
        if self.path.parent() != Some(&dir) || !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return Err(changed.into());
        }
        let meta = self
            .path
            .symlink_metadata()
            .ok()
            .filter(|m| m.is_file())
            .ok_or(changed)?;
        let reader = Reader::open(&self.path).map_err(|_| changed)?;
        let disk = Self::from_reader(self.path.clone(), meta, &reader, None).ok_or(changed)?;
        if !disk.automatic_match() || disk.delete_key() != self.delete_key() {
            return Err(changed.into());
        }
        Ok(reader)
    }

    fn remove(&self, root: &Path) -> Result<(), String> {
        if let Some(snapshot) = &self.checkpoint {
            snapshot
                .remove(root)
                .map_err(|e| format!("Cannot remove the checkpoint. {e}"))?;
        } else {
            self.checked_run(root)?;
            for other in &self.aliases {
                other.checked_run(root)?;
            }
            for game in self.aliases.iter().chain(std::iter::once(self)) {
                fs::remove_file(&game.path).map_err(|e| format!("Cannot delete this game. {e}"))?;
            }
        }
        if self.ticks > 0 {
            remove_unused_index(root, self.id);
        }
        Ok(())
    }

    fn keep(&self, root: &Path) -> Result<i32, String> {
        let result = if let Some(snapshot) = &self.checkpoint {
            if snapshot.tape.is_some() && self.ticks == 0 {
                return Err("The checkpoint recording is missing or damaged.".into());
            }
            snapshot.keep(root)
        } else {
            let mut reader = self.checked_run(root)?;
            // Prefer a real preview from this very run. Same map, party
            // or seed alone isn't proof of an identical playthrough.
            let mut candidates = cards::checkpoints(root);
            candidates.sort_by_key(|c| std::cmp::Reverse(c.modified));
            let header = rmp_serde::to_vec(&reader.header)
                .map(|bytes| blake3::hash(&bytes))
                .ok();
            let preview = candidates.iter().find(|c| {
                let Some((path, id, ticks)) = &c.tape else {
                    return false;
                };
                *ticks > 0
                    && *ticks <= reader.count
                    && root
                        .join("Data")
                        .join(&c.image)
                        .symlink_metadata()
                        .is_ok_and(|m| m.is_file())
                    && path.symlink_metadata().is_ok_and(|m| m.is_file())
                    && Reader::open_for(path, header.as_ref().map(|h| h.as_bytes()))
                        .is_ok_and(|r| r.id == *id)
                    && reader.prefix_id(*ticks).is_ok_and(|v| v == *id)
            });
            cards::Run {
                source: &self.path,
                id: self.id,
                ticks: self.ticks,
                map: &reader.header.level,
                mode: &self.mode,
                date: &super::date(self.modified),
                preview,
            }
            .keep(root)
        };
        let slot = result.map_err(|e| format!("Cannot keep this autosave. {e}"))?;
        // Publish a complete, readable copy first. Keep Continue intact.
        if self.ticks > 0 {
            let valid = session_saves::recording(root, slot)
                .and_then(|(path, id, ticks)| Self::open(path, Some((slot, id, ticks))))
                .is_some_and(|f| f.id == self.id);
            if !valid {
                return Err("Could not verify the copy. The autosave was kept.".into());
            }
        }
        if !self.checkpoint.as_ref().is_some_and(|c| c.current)
            && let Err(err) = self.remove(root)
        {
            eprintln!("Kept slot {slot}. The automatic copy remains. {err}");
        }
        Ok(slot)
    }
}

// The index belongs to the tape ID. A manual save, a second autosave or
// a downloaded recording may still use it, including after Keep.
fn remove_unused_index(root: &Path, id: [u8; 32]) {
    let cache = root.join("Cache");
    let index = cache.join("Chronicle");
    let file = index.join(format!("{}.lcx", blake3::Hash::from_bytes(id)));
    if !cache.symlink_metadata().is_ok_and(|m| m.is_dir())
        || !index.symlink_metadata().is_ok_and(|m| m.is_dir())
        || !file.symlink_metadata().is_ok_and(|m| m.is_file())
    {
        return;
    }
    if session_saves::recordings(root).any(|(_, _, key, _)| key == id)
        || cards::checkpoints(root)
            .iter()
            .any(|c| c.tape.as_ref().is_some_and(|(_, key, _)| *key == id))
    {
        return;
    }
    // Only the last 32 bytes are needed to rule out sharing. Never hash
    // a whole library on the thread that just committed a checkpoint.
    use std::io::{Read, Seek, SeekFrom};
    if let Ok(entries) = fs::read_dir(root.join("Replays")) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|x| x == "lct")
                && entry.file_type().is_ok_and(|t| t.is_file())
            {
                let mut tail = [0; 32];
                if let Ok(mut f) = fs::File::open(path)
                    && f.seek(SeekFrom::End(-32)).is_ok()
                    && f.read_exact(&mut tail).is_ok()
                    && tail == id
                {
                    return;
                }
            }
        }
    }
    if let Err(e) = fs::remove_file(file)
        && e.kind() != io::ErrorKind::NotFound
    {
        eprintln!("Could not remove the unused replay cache: {e}");
    }
}

enum Entry {
    Snapshot(Checkpoint),
    Game(PathBuf, SystemTime),
}
impl Entry {
    fn order(&self) -> (SystemTime, bool, &Path) {
        match self {
            Self::Game(p, t) => (
                *t,
                p.ends_with("Last game.lct") || p.ends_with("Last linked game.lct"),
                p,
            ),
            Self::Snapshot(c) => (c.modified, c.current, &c.path),
        }
    }
    fn open(self) -> Option<Film> {
        match self {
            Self::Snapshot(c) => Some(Film::checkpoint(c)),
            Self::Game(path, _) => {
                Film::open(path, None).filter(|f| f.ticks > 1 && f.automatic_match())
            }
        }
    }
}
fn entries(root: &Path) -> Vec<Entry> {
    if root.as_os_str().is_empty() {
        return vec![];
    }
    let mut all: Vec<_> = cards::checkpoints(root)
        .into_iter()
        .map(Entry::Snapshot)
        .collect();
    let dir = root.join("Replays");
    if dir.symlink_metadata().is_ok_and(|m| m.is_dir())
        && let Ok(files) = fs::read_dir(dir)
    {
        for entry in files.flatten() {
            let path = entry.path();
            if generated(&path)
                && let Ok(meta) = path.symlink_metadata()
                && meta.is_file()
            {
                all.push(Entry::Game(path, meta.modified().unwrap_or(UNIX_EPOCH)));
            }
        }
    }
    all.sort_unstable_by(|a, b| b.order().cmp(&a.order()));
    all
}

pub(super) fn matches(root: &Path) -> Vec<Film> {
    // A launch can stop after archiving the last game and before writing
    // its successor. Count the same completed timeline only once, just as
    // trim does. A playable checkpoint has its own independent lifetime.
    let mut rows: Vec<Film> = Vec::new();
    let mut runs = std::collections::BTreeMap::new();
    for film in entries(root).into_iter().filter_map(Entry::open) {
        if film.checkpoint.is_none() {
            let index: usize = *runs.entry(film.id).or_insert(rows.len());
            if index < rows.len() {
                rows[index].aliases.push(film);
                continue;
            }
        }
        rows.push(film);
    }
    rows
}

// Count only real games. A failed capture, a corrupt file, or a player's
// similarly named replay must never push a good save out of the window.
// Cache the small set of verified names for *counting* only. The recording
// is always checked again before playing, copying or removing it.
type Verified = std::collections::BTreeMap<PathBuf, (SystemTime, u64, [u8; 32])>;
thread_local! {
    static VERIFIED: std::cell::RefCell<Verified> = const {std::cell::RefCell::new(Verified::new())};
}

pub(crate) fn trim(root: &Path) {
    let all = entries(root);
    if all.len() <= WINDOW {
        return;
    }
    let pinned = |e: &Entry| matches!(e, Entry::Snapshot(s) if s.current);
    let mut room = WINDOW - usize::from(all.iter().any(pinned));
    let mut seen = std::collections::BTreeSet::new();
    let mut verified = Verified::new();
    for entry in all.into_iter().filter(|e| !pinned(e)) {
        if room == 0 {
            if let Some(game) = entry.open() {
                // During a scene change the recorder can have both a
                // "Last game" and its immutable archive for one run.
                if game.checkpoint.is_none() && seen.contains(&game.id) {
                    continue;
                }
                if let Err(e) = game.remove(root) {
                    eprintln!("Could not rotate an old autosave. {e}");
                }
            }
            continue;
        }
        if let Entry::Game(path, modified) = entry {
            let Some(size) = path
                .symlink_metadata()
                .ok()
                .filter(|m| m.is_file())
                .map(|m| m.len())
            else {
                continue;
            };
            let known = VERIFIED.with_borrow(|previous| previous.get(&path).copied());
            let id = if let Some((when, bytes, id)) = known
                && when == modified
                && size == bytes
            {
                id
            } else if let Some(film) = Entry::Game(path.clone(), modified).open() {
                film.id
            } else {
                continue;
            };
            if !seen.insert(id) {
                continue;
            }
            verified.insert(path, (modified, size, id));
        }
        room -= 1;
    }
    VERIFIED.set(verified);
}

impl Library {
    fn selected(&self, key: &str) -> Result<&Film, String> {
        self.films
            .iter()
            .find(|f| f.delete_key() == key)
            .ok_or_else(|| "Check the list and select the autosave again.".into())
    }
    pub(super) fn delete_match(&self, key: &str) -> Result<(), String> {
        self.selected(key)?.remove(&self.root)
    }
}

// The pause menu can keep the last confirmed checkpoint without touching
// the live writer or replacing the current replay selection.
pub(crate) fn keep_current(image: &str) -> Result<String, String> {
    let root = super::root();
    let current = cards::checkpoints(&root)
        .into_iter()
        .find(|c| c.current && c.image == image)
        .ok_or("The autosave has changed. Reopen Load game and try again.")?;
    Film::checkpoint(current).keep(&root).map(|n| n.to_string())
}

pub(crate) fn manage(action: &str, value: &str) -> Result<String, String> {
    if !super::super::active() || super::super::streaming() {
        return Err("Finish the current game first.".into());
    }
    LOCAL.with_borrow_mut(|library| {
        if library.previous.is_some() || library.root.as_os_str().is_empty() {
            return Err("Return to the menu first.".into());
        }
        let result = match action {
            "autosaves" => Ok("ok".into()),
            "delete_auto" => library.delete_match(value).map(|_| "ok".into()),
            "keep_auto" => library
                .selected(value)
                .and_then(|g| g.keep(&library.root))
                .map(|slot| slot.to_string()),
            "saved_run" => {
                let changed = "This recording has changed. Select it again.";
                let slot = value.parse::<i32>().map_err(|_| changed)?;
                if !cards::is_run(&library.root, slot) {
                    return Err(changed.into());
                }
                let (path, id, ticks) =
                    session_saves::recording(&library.root, slot).ok_or(changed)?;
                let film = Film::open(path, Some((slot, id, ticks))).ok_or(changed)?;
                library.films = vec![film];
                return Ok("ok".into());
            }
            _ => return Err("Unknown autosave action.".into()),
        };
        library.films = matches(&library.root);
        result
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chronicle::{Header, Writer};
    use std::time::Duration;

    fn run(path: &Path, n: u32) -> [u8; 32] {
        let mut writer = Writer::create(
            path.to_owned(),
            &Header {
                level: "Data/Levels/Practice_Room.xml".into(),
                seed: n,
                no_dialogues: false,
                environment: Some(crate::chronicle::environment::tests::sample()),
                entry: None,
                level_history: Default::default(),
                witness: crate::chronicle::tape::WITNESS,
            },
        )
        .unwrap();
        writer.push(&[], Some([n as u8; 16])).unwrap();
        writer.push(&[], None).unwrap();
        let id = writer.commit().unwrap();
        age(path, n);
        id
    }
    fn age(path: &Path, n: u32) {
        fs::OpenOptions::new()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(UNIX_EPOCH + Duration::from_secs(1_700_000_000 + u64::from(n)))
            .unwrap();
    }

    #[test]
    fn rotation_preserves_continue_kept_games_downloads_and_shared_indexes() {
        let root = std::env::temp_dir().join(format!(
            "lich-history-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let files = root.join("Replays");
        let data = root.join("Data/SessionSaves");
        let cache = root.join("Cache/Chronicle");
        for path in [&data, &files, &cache] {
            fs::create_dir_all(path).unwrap();
        }
        let record = |id: u32| {
            serde_json::to_vec(&serde_json::json!({
            "version":2,"image_id":id.to_string(),"lobby":true,"map":"Data/Levels/a.xml","mode":"survival",
            "campaign":"","world":{"round":0},"rules":{},"session_mods":{},"date":"2026-12-15"
        })).unwrap()
        };
        fs::write(data.join("slot0.json"), record(1)).unwrap();
        age(&data.join("slot0.json"), 1);
        fs::write(data.join("auto-2.json"), record(2)).unwrap();
        age(&data.join("auto-2.json"), 2);
        fs::write(data.join("slot1.json"), record(3)).unwrap();
        let full = files.join("Last linked game.lct");
        let kept = run(&full, 4);
        let index = cache.join(format!("{}.lcx", blake3::Hash::from_bytes(kept)));
        fs::write(&index, b"cached").unwrap();
        let mut history = matches(&root);
        let game = history.remove(0);
        let slot = game.keep(&root).unwrap();
        assert!(slot > 1 && cards::is_run(&root, slot));
        assert!(!full.exists());
        assert!(index.exists());
        assert!(game.keep(&root).is_err());
        let download = files.join("Shared room - 0123456789abcdef.lct");
        run(&download, 85);
        let custom = files.join("Mine - 0011223344556677.lct");
        run(&custom, 86);
        fs::write(files.join("Game - 0011223344556677.lct"), b"not a game").unwrap();
        let mut expected = Vec::new();
        for i in 5..(WINDOW as u32 + 9) {
            let p = files.join(format!("Branch auto-{i}.lct"));
            let id = run(&p, i);
            let path = if i % 3 == 0 {
                p
            } else {
                let to = files.join(archive_name(id, i % 3 == 1));
                fs::rename(p, &to).unwrap();
                to
            };
            expected.push(path);
            trim(&root);
        }
        let all = matches(&root);
        assert_eq!(all.len(), WINDOW);
        assert!(all.last().unwrap().checkpoint.as_ref().unwrap().current);
        assert_eq!(
            all.iter()
                .take(WINDOW - 1)
                .map(|f| f.path.clone())
                .collect::<Vec<_>>(),
            expected
                .iter()
                .rev()
                .take(WINDOW - 1)
                .cloned()
                .collect::<Vec<_>>()
        );
        assert!(download.exists() && custom.exists() && index.exists());
        assert!(!data.join("auto-2.json").exists());
        assert!(data.join("slot1.json").exists());
        let (tape, id, ticks) = session_saves::recording(&root, slot).unwrap();
        assert_eq!(
            (Reader::open(&tape).unwrap().id, id, ticks),
            (kept, kept, 2)
        );
        // Opening the next map temporarily gives the previous one two names.
        fs::hard_link(expected.last().unwrap(), files.join("Last game.lct")).unwrap();
        trim(&root);
        let mut rows = matches(&root);
        assert_eq!(rows.len(), WINDOW);
        assert!(all[WINDOW - 2].path.exists());
        let latest = rows.remove(0);
        assert_eq!(latest.aliases.len(), 1);
        let copy = latest.keep(&root).unwrap();
        assert!(!expected.last().unwrap().exists() && !files.join("Last game.lct").exists());
        assert_eq!(matches(&root).len(), WINDOW - 1);
        assert_eq!(session_saves::recording(&root, copy).unwrap().1, latest.id);
        fs::remove_dir_all(root).unwrap();
    }
}
