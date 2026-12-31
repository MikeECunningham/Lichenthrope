//! Recover only complete, confirmed command prefixes after process death.
//! At 120 Hz the game flushes data once a second and writes 56 bytes to
//! alternating offsets. No fsync on the frame thread. A torn write can
//! lose the latest second but cannot bless bytes we never verified.
use super::*;
use crate::chronicle::files;
#[cfg(windows)]
use files::JournalIo;
use std::fs::{self, TryLockError};
#[cfg(unix)]
use std::os::unix::fs::FileExt;

const FORMAT: &[u8; 8] = b"LICHR01\n";
const SLOT: usize = 56;

pub(super) struct Journal {
    file: File,
    path: PathBuf,
    next: u64,
    has_mark: bool,
    keep: bool,
    pub(super) stalled: bool,
}
impl Journal {
    pub(super) fn create(part: &Path) -> io::Result<Self> {
        let path = part.with_added_extension("lcr");
        let file = files::create_private(&path)?;
        if let Err(e) = file.try_lock() {
            let _ = fs::remove_file(&path);
            return Err(e.into());
        }
        Ok(Self {
            file,
            path,
            next: 0,
            has_mark: false,
            keep: false,
            stalled: false,
        })
    }
    pub(super) fn preserve(&mut self) -> bool {
        self.keep = self.has_mark;
        self.keep
    }
    pub(super) fn record(&mut self, hasher: &blake3::Hasher, total: u64) -> io::Result<()> {
        let mut buf = [0u8; SLOT];
        buf[..8].copy_from_slice(FORMAT);
        buf[8..16].copy_from_slice(&hasher.count().to_le_bytes());
        buf[16..24].copy_from_slice(&total.to_le_bytes());
        let id = hasher.clone().update(&total.to_le_bytes()).finalize();
        buf[24..].copy_from_slice(id.as_bytes());
        self.file.write_all_at(&buf, self.next)?;
        self.has_mark = true;
        self.next = SLOT as u64 - self.next;
        Ok(())
    }
}
impl Drop for Journal {
    fn drop(&mut self) {
        if !self.keep {
            remove_open(&self.file, &self.path);
        }
    }
}

pub(super) fn remove_open(file: &File, path: &Path) {
    if files::same_file(file, path).unwrap_or(false) {
        let _ = fs::remove_file(path);
    }
}

struct Mark {
    len: u64,
    ticks: u64,
    roster: u8,
    id: [u8; 32],
}
impl Mark {
    fn read(f: &File, offset: u64, max: u64) -> Option<Self> {
        let mut buf = [0u8; SLOT];
        f.read_exact_at(&mut buf, offset).ok()?;
        if &buf[..8] != FORMAT {
            return None;
        }
        let len = u64::from_le_bytes(buf[8..16].try_into().unwrap());
        let (ticks, roster) = unpack_footer(u64::from_le_bytes(buf[16..24].try_into().unwrap()));
        if len > max || ticks == 0 || ticks > len / MIN_TICK || roster > 32 {
            return None;
        }
        Some(Self {
            len,
            ticks,
            roster,
            id: buf[24..].try_into().unwrap(),
        })
    }
    fn restore(&self, part: &mut File, dir: &Path) -> io::Result<PathBuf> {
        // Verify before allocating a copy. A sparse or truncated file with
        // a bogus record must not fill the disk with a bogus recording.
        part.rewind()?;
        let mut hash = blake3::Hasher::new();
        let end = footer(self.ticks, self.roster).to_le_bytes();
        if io::copy(&mut part.take(self.len), &mut hash)? != self.len
            || hash.update(&end).finalize().as_bytes() != &self.id
        {
            return Err(invalid("unverified recording prefix"));
        }
        let id = blake3::Hash::from_bytes(self.id).to_hex();
        let path = dir.join(format!("Recovered {}.lct", &id[..16]));
        let mut out = Writer::empty(path.clone())?;
        part.rewind()?;
        if io::copy(&mut part.take(self.len), &mut out)? != self.len {
            return Err(invalid("incomplete recording prefix"));
        }
        out.count = self.ticks;
        out.roster = self.roster;
        out.finish()?;
        let mut reader = Reader::open(&out.temporary)?;
        if reader.id != self.id {
            return Err(invalid("recording changed during recovery"));
        }
        let mut keys = super::super::Keys::new();
        let mut roster = 0;
        for i in 0..reader.count {
            let (changes, _) = reader.next(i)?;
            roster = super::super::arrivals::total(roster, &changes);
            super::super::inputs::patch(&mut keys, changes).map_err(invalid)?;
        }
        if roster != self.roster {
            return Err(invalid("recovered roster disagrees with the input history"));
        }
        // Atomic no-clobber publication. A crash immediately after linking
        // is idempotent. Never overwrite a save, branch or prior last game.
        match fs::hard_link(&out.temporary, &path) {
            Ok(()) => {}
            Err(e)
                if e.kind() == io::ErrorKind::AlreadyExists
                    && path.symlink_metadata()?.is_file()
                    && Reader::open(&path).is_ok_and(|r| r.id == self.id) => {}
            Err(e) => return Err(e),
        }
        files::sync_dir(dir)?;
        Ok(path)
    }
}

fn open(path: &Path) -> io::Result<File> {
    files::local_file(path, false)
}

fn check(dir: &Path, path: &Path) -> io::Result<()> {
    let marker = open(path)?;
    match marker.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(()),
        Err(TryLockError::Error(e)) => return Err(e),
    }
    let part_path = path.with_extension("");
    let mut part = open(&part_path)?;
    let max = part.metadata()?.len();
    let mut marks = [0, SLOT as u64]
        .into_iter()
        .filter_map(|offset| Mark::read(&marker, offset, max))
        .collect::<Vec<_>>();
    marks.sort_by_key(|m| std::cmp::Reverse(m.ticks));
    let mut error = None;
    for mark in marks {
        match mark.restore(&mut part, dir) {
            Ok(recovered) => {
                eprintln!(
                    "Recovered {} confirmed ticks in {}",
                    mark.ticks,
                    recovered.display()
                );
                remove_open(&part, &part_path);
                remove_open(&marker, path);
                return Ok(());
            }
            Err(e) if e.kind() == io::ErrorKind::InvalidData => error = Some(e),
            Err(e) => return Err(e),
        }
    }
    error.map_or(Ok(()), Err)
}

pub(in super::super) fn recover(dir: &Path) {
    scan(dir, None)
}

// --record may designate a directory shared with other applications.
// Only inspect the journal for the same, explicitly requested recording.
pub(super) fn target(path: &Path) {
    if path.extension().is_some_and(|x| x == "lct")
        && let Some(name) = path.file_name()
    {
        scan(directory(path), Some(name.as_encoded_bytes()))
    }
}

fn scan(dir: &Path, only: Option<&[u8]>) {
    if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(prefix) = name.as_encoded_bytes().strip_suffix(b".part.lcr") else {
            continue;
        };
        let mut pieces = prefix.rsplitn(3, |&c| c == b'.');
        let number = |s: &[u8]| !s.is_empty() && s.len() <= 10 && s.iter().all(u8::is_ascii_digit);
        if !pieces.next().is_some_and(number)
            || !pieces.next().is_some_and(number)
            || !pieces
                .next()
                .is_some_and(|s| s.ends_with(b".lct") && only.is_none_or(|name| s == name))
            || !entry.file_type().is_ok_and(|t| t.is_file())
        {
            continue;
        }
        if let Err(e) = check(dir, &entry.path())
            && e.kind() != io::ErrorKind::NotFound
        {
            eprintln!(
                "Could not recover recording {}: {e}",
                entry.path().display()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Directory(PathBuf);
    impl Directory {
        fn new(suffix: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "lich-recovery-{}-{suffix}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            fs::create_dir(&root).unwrap();
            Self(root)
        }
        fn path(&self) -> PathBuf {
            self.0.join("Last game.lct")
        }
        fn record(&self) -> Writer {
            let mut writer = Writer::create(
                self.path(),
                &Header {
                    level: "Data/Levels/Recovery.xml".into(),
                    seed: 812,
                    no_dialogues: true,
                    level_history: Default::default(),
                    witness: WITNESS,
                    environment: Some(crate::chronicle::environment::tests::sample()),
                    entry: None,
                },
            )
            .unwrap();
            for tick in 0..275 {
                writer
                    .push(&[], (tick % 8 == 0).then_some([tick as u8; 16]))
                    .unwrap();
            }
            writer.flush().unwrap();
            writer
        }
        fn interrupted(&self) -> (PathBuf, PathBuf) {
            // Exercise the interrupted-writer path. Windows correctly
            // prevents a second handle from reading a locked live journal.
            let mut writer = self.record();
            let source = writer.temporary.clone();
            let journal = writer.journal.as_ref().unwrap().path.clone();
            writer.complete = false;
            drop(writer);
            let part = self.path().with_added_extension("1337.4.part");
            let marker = part.with_added_extension("lcr");
            fs::rename(source, &part).unwrap();
            fs::rename(journal, &marker).unwrap();
            (part, marker)
        }
        fn films(&self) -> Vec<PathBuf> {
            recover(&self.0);
            fs::read_dir(&self.0)
                .unwrap()
                .flatten()
                .map(|f| f.path())
                .filter(|p| {
                    p.file_name()
                        .unwrap()
                        .as_encoded_bytes()
                        .starts_with(b"Recovered ")
                        && p.extension().is_some_and(|s| s == "lct")
                })
                .collect()
        }
    }
    impl Drop for Directory {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    #[test]
    fn recovered_join_keeps_the_roster_separate_from_elapsed_ticks() {
        use crate::chronicle::{arrivals, entry::Entry, match_setup};
        let dir = Directory::new("late");
        let mut header = Header {
            level: "Data/Levels/Recovery.xml".into(),
            seed: 812,
            no_dialogues: true,
            level_history: Default::default(),
            witness: WITNESS,
            environment: Some(crate::chronicle::environment::tests::sample()),
            entry: None,
        };
        header.entry = Some(Entry::lobby(
            &match_setup::Options {
                mode: Some("deathmatch".into()),
                players: Some(1),
                ..Default::default()
            },
            None,
        ));
        let mut writer = Writer::create(dir.path(), &header).unwrap();
        for _ in 0..119 {
            writer.push(&[], None).unwrap();
        }
        let join = arrivals::command(&lichenthrope_game::timeline::Arrival {
            id: 8,
            index: 1,
            team: 2,
            policy: 0,
            ledge_assist: true,
            name: "Rook".into(),
        });
        writer.push(std::slice::from_ref(&join), None).unwrap();
        let marker = writer.journal.as_ref().unwrap().path.clone();
        writer.complete = false;
        drop(writer);
        let latest = Mark::read(&File::open(marker).unwrap(), SLOT as u64, u64::MAX).unwrap();
        assert_eq!((latest.ticks, latest.roster), (120, 2));
        let films = dir.films();
        assert_eq!(films.len(), 1);
        let mut replay = Reader::open(&films[0]).unwrap();
        assert_eq!((replay.count, replay.joined), (120, 2));
        for i in 0..119 {
            replay.next(i).unwrap();
        }
        assert_eq!(replay.next(119).unwrap().0, vec![join]);
    }

    #[test]
    fn failed_publication_retains_final_prefix_and_retries_only_this_path() {
        let dir = Directory::new("publish");
        let writer = dir.record();
        let marker = writer.journal.as_ref().unwrap().path.clone();
        let partial = writer.temporary.clone();
        fs::create_dir(dir.path()).unwrap();
        assert!(writer.commit().is_err());
        assert!(dir.path().is_dir());
        target(&dir.0.join("game.lct"));
        assert!(marker.exists() && partial.exists());
        fs::remove_dir(dir.path()).unwrap();
        // A new writer in the same process may immediately reuse both
        // names. Check publication before dropping it, then check cleanup.
        let recording = dir.record();
        let recovered = fs::read_dir(&dir.0)
            .unwrap()
            .flatten()
            .map(|entry| entry.path())
            .filter(|p| p.extension().is_some_and(|s| s == "lct"))
            .collect::<Vec<_>>();
        assert!(recording.temporary.exists());
        assert_eq!(recovered.len(), 1);
        assert_eq!(Reader::open(&recovered[0]).unwrap().count, 275);
        recording.commit().unwrap();
        assert!(!marker.exists() && !partial.exists());
        assert_eq!(directory(Path::new("test.lct")), Path::new("."));
    }

    #[test]
    fn truncated_in_flight_command_never_replaces_good_recording() {
        let dir = Directory::new("partial");
        let prior = dir.record().commit().unwrap();
        let mut tape = dir.record();
        tape.complete = false;
        tape.write_all(b"truncated").unwrap();
        assert!(tape.commit().is_err());
        assert_eq!(Reader::open(&dir.path()).unwrap().id, prior);
        let recovered = dir.films();
        assert_eq!(Reader::open(&recovered[0]).unwrap().count, 240);
    }

    #[test]
    fn active_recording_and_previous_game_are_never_replaced() {
        let dir = Directory::new("live");
        let old = dir.record().commit().unwrap();
        let writer = dir.record();
        assert!(dir.films().is_empty());
        let (part, marker) = dir.interrupted();
        assert!(writer.temporary.exists());
        let films = dir.films();
        assert_eq!(films.len(), 1);
        let mut replay = Reader::open(&films[0]).unwrap();
        assert_eq!(replay.count, 240);
        for i in 0..240 {
            assert_eq!(
                replay.next(i).unwrap().1,
                (i % 8 == 0).then_some([i as u8; 16])
            );
        }
        assert!(!part.exists() && !marker.exists());
        assert_eq!(Reader::open(&dir.path()).unwrap().id, old);
        dir.interrupted();
        assert_eq!(dir.films(), films);
        assert_eq!(writer.commit().unwrap(), old);
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2);
    }

    #[test]
    fn damaged_last_record_or_payload_uses_the_prior_verified_second() {
        for damage in ["marker", "truncated", "changed"] {
            let dir = Directory::new(damage);
            let (part, marker) = dir.interrupted();
            let file = OpenOptions::new().write(true).open(&part).unwrap();
            let latest = Mark::read(&File::open(&marker).unwrap(), 0, u64::MAX).unwrap();
            assert_eq!(latest.ticks, 240);
            match damage {
                "marker" => OpenOptions::new()
                    .write(true)
                    .open(&marker)
                    .unwrap()
                    .write_all_at(&[0; 32], 24)
                    .unwrap(),
                "truncated" => file.set_len(latest.len - 1).unwrap(),
                _ => file.write_all_at(&[0], latest.len - 1).unwrap(),
            }
            let films = dir.films();
            assert_eq!(films.len(), 1);
            assert_eq!(Reader::open(&films[0]).unwrap().count, 120);
        }
    }
    #[test]
    fn unsigned_files_and_symlinks_are_left_alone() {
        let dir = Directory::new("bad");
        let (part, marker) = dir.interrupted();
        #[cfg(unix)]
        {
            let original = dir.0.join("saved");
            fs::rename(&part, &original).unwrap();
            std::os::unix::fs::symlink(&original, &part).unwrap();
            assert!(dir.films().is_empty());
            assert!(part.is_symlink() && marker.exists());
            fs::remove_file(&part).unwrap();
            fs::rename(original, &part).unwrap();
        }
        OpenOptions::new()
            .write(true)
            .open(&part)
            .unwrap()
            .write_all_at(b"broken", 0)
            .unwrap();
        assert!(dir.films().is_empty());
        assert!(part.exists() && marker.exists());
    }
}
