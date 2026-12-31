//! Streaming command tape. The packet length, content digest and number of
//! simulation ticks are independent checks. A replay stores no host paths,
//! raw process memory, configuration commands, scripts or simulated poses.
use super::{Change, Digest};
use lichenthrope_game::timeline::persistence::History;
mod recovery;
pub(super) use recovery::recover;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::fs::File;
#[cfg(test)]
use std::fs::OpenOptions;
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

// One simulation contract for recording, rewind, takeover and live
// lockstep. Revisions are identities, never runtime feature masks.
// Initial enemy ranks and mid-battery restoration affect simulation and replay.
pub(super) const WITNESS: u8 = 47;
const MAGIC: &[u8; 8] = b"LICH\0\x01\r\n";
const MAX_PACKET: usize = 1 << 20;
const FOOTER: u64 = 40;
// The high byte indexes the last human seat appended to this chapter.
// Zero means an unchanged roster. The commands remain authoritative.
// Keeping this in the authenticated footer makes listing years of games
// independent of decoding all of their input rows.
const TICKS: u64 = (1 << 56) - 1;
fn footer(count: u64, roster: u8) -> u64 {
    count | (u64::from(roster) << 56)
}
fn unpack_footer(total: u64) -> (u64, u8) {
    (total & TICKS, (total >> 56) as u8)
}

// Even a tick with no input changes has a length and an encoded empty list.
const MIN_TICK: u64 = 4 + 1;
// Command lengths have plenty of spare bits. Use one to omit the observation,
// keeping a real all-zero digest distinct from an unchecked tick. Histories
// transferred during a party resume use the same flag on their wire lengths.
const INPUTS_ONLY: u32 = 1 << 31;

pub(super) fn row_length(bytes: usize, checked: bool) -> [u8; 4] {
    debug_assert!(bytes < INPUTS_ONLY as usize);
    (bytes as u32 | if checked { 0 } else { INPUTS_ONLY }).to_le_bytes()
}

pub(super) fn read_length(length: [u8; 4]) -> (usize, bool) {
    let raw = u32::from_le_bytes(length);
    ((raw & !INPUTS_ONLY) as usize, raw & INPUTS_ONLY == 0)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub(super) struct Header {
    pub level: String,
    pub seed: u32,
    pub no_dialogues: bool,
    pub environment: Option<super::environment::Environment>,
    pub entry: Option<super::entry::Entry>,
    pub witness: u8,
    // Independent of campaign routing. Standalone mod levels have no Entry.
    #[serde(default, skip_serializing_if = "History::is_empty")]
    pub level_history: History,
}
impl Header {
    // A live invitation precedes negotiation. A recording is always sealed
    // with the result of that negotiation, including solo and saved games.
    pub(super) fn recorded_environment(&self) -> Result<&super::environment::Environment, String> {
        self.environment
            .as_ref()
            .ok_or_else(|| "Missing gameplay fingerprint in timeline".into())
    }

    fn validate_recording(&self) -> Result<(), String> {
        self.validate()?;
        self.recorded_environment().map(|_| ())
    }

    pub fn validate(&self) -> Result<(), String> {
        if !self.level_history.valid() {
            return Err("Invalid level save in recording".into());
        }
        if self.witness != WITNESS {
            return Err(format!(
                "Incompatible timeline revision {}. This build uses {WITNESS}.",
                self.witness
            ));
        }
        if let Some(env) = &self.environment {
            env.validate()?;
        }
        if let Some(entry) = &self.entry {
            entry.validate()?;
        }
        let level = &self.level;
        if level.len() > 1024 || !lichenthrope_game::session_saves::valid_map(level.as_bytes()) {
            return Err("A recording requires a local level XML file in a Levels directory".into());
        }
        Ok(())
    }
}

fn invalid(reason: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason.to_string())
}

fn encode<W: Write, T: Serialize + ?Sized>(
    out: &mut W,
    value: &T,
    checked: bool,
) -> io::Result<()> {
    let data = rmp_serde::to_vec(value).map_err(invalid)?;
    if data.len() > MAX_PACKET {
        return Err(invalid("timeline packet too big"));
    }
    out.write_all(&row_length(data.len(), checked))?;
    out.write_all(&data)
}
fn packet(src: &mut impl Read, size: usize) -> io::Result<Vec<u8>> {
    if size == 0 || size > MAX_PACKET {
        return Err(invalid("bad timeline packet length"));
    }
    let mut data = vec![0; size];
    src.read_exact(&mut data)?;
    Ok(data)
}
fn decode<T: DeserializeOwned>(src: &mut impl Read, size: usize) -> io::Result<T> {
    rmp_serde::from_slice(&packet(src, size)?).map_err(invalid)
}
fn header_bytes(src: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut magic = [0; 8];
    src.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Err(invalid("unknown timeline format"));
    }
    let mut size = [0; 4];
    src.read_exact(&mut size)?;
    packet(src, u32::from_le_bytes(size) as usize)
}

pub(super) struct Writer {
    path: PathBuf,
    temporary: PathBuf,
    // A Windows replacement can require an exclusive handle to the new
    // file. The only operation allowed to close this buffer consumes self.
    file: Option<BufWriter<File>>,
    count: u64,
    roster: u8,
    complete: bool,
    digest: blake3::Hasher,
    journal: Option<recovery::Journal>,
}
impl Write for Writer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let n = self.buffer().write(bytes)?;
        self.digest.update(&bytes[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.buffer().flush()
    }
}
fn directory(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}
impl Writer {
    fn buffer(&mut self) -> &mut BufWriter<File> {
        self.file.as_mut().expect("live recording")
    }

    pub fn create(path: PathBuf, header: &Header) -> io::Result<Self> {
        header.validate_recording().map_err(invalid)?;
        recovery::target(&path);
        let mut result = Self::empty(path)?;
        result.write_all(MAGIC)?;
        encode(&mut result, header, true)?;
        // Save snapshots copy an already recorded prefix via empty(), so
        // they never create their own live-recovery journal.
        if result.path.extension().is_some_and(|x| x == "lct") {
            match recovery::Journal::create(&result.temporary) {
                Ok(journal) => result.journal = Some(journal),
                Err(error) => eprintln!("Replay recovery unavailable for this run: {error}"),
            }
        }
        Ok(result)
    }
    fn empty(path: PathBuf) -> io::Result<Self> {
        // A stale file from a recycled PID must not block a new recording.
        let mut sequence = 0u32;
        let (temporary, file) = loop {
            let temporary =
                path.with_added_extension(format!("{}.{sequence}.part", std::process::id()));
            match super::files::create_private(&temporary) {
                Ok(file) => break (temporary, file),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists && sequence < 1024 => {
                    sequence += 1
                }
                Err(e) => return Err(e),
            }
        };
        Ok(Self {
            path,
            temporary,
            file: Some(BufWriter::new(file)),
            count: 0,
            roster: 0,
            complete: true,
            digest: blake3::Hasher::new(),
            journal: None,
        })
    }
    /// A save card has an immutable, independently verifiable past. Copy
    /// only complete, confirmed commands, without moving the live cursor.
    pub fn snapshot(&mut self, path: &Path) -> io::Result<Option<(u64, [u8; 32])>> {
        if !self.complete {
            return Err(invalid("incomplete recording"));
        }
        if self.count == 0 {
            return Ok(None);
        }
        self.flush()?;
        let mut snapshot = Self::empty(path.to_owned())?;
        let mut source = File::open(&self.temporary)?.take(self.offset());
        if io::copy(&mut source, &mut snapshot)? != self.offset()
            || self.digest.finalize() != snapshot.digest.finalize()
        {
            return Err(invalid("live recording changed during save"));
        }
        snapshot.count = self.count;
        snapshot.roster = self.roster;
        Ok(Some((self.count, snapshot.commit()?)))
    }
    pub fn push(&mut self, changes: &[Change], hash: Option<Digest>) -> io::Result<()> {
        // A failed deferred write may surface during a save request. Never
        // append after a partial row, even if that caller handled the error.
        if !self.complete {
            return Err(invalid("incomplete recording"));
        }
        self.complete = false;
        encode(self, changes, hash.is_some())?;
        if let Some(hash) = hash {
            self.write_all(&hash)?;
        }
        self.roster = super::arrivals::total(self.roster, changes);
        self.count += 1;
        if self.journal.is_some() && (self.count == 1 || self.count.is_multiple_of(120)) {
            self.mark()?;
        }
        self.complete = true;
        Ok(())
    }
    fn mark(&mut self) -> io::Result<()> {
        self.flush()?;
        if let Some(journal) = &mut self.journal
            && !journal.stalled
            && let Err(error) = journal.record(&self.digest, footer(self.count, self.roster))
        {
            eprintln!("Could not checkpoint the recording for recovery: {error}");
            // Keep the other slot and its lock until commit.
            journal.stalled = true;
        }
        Ok(())
    }
    /// Copy just the selected past. Always validate the command payload
    /// even if a cached snapshot will skip executing most of these ticks.
    pub fn prefix(
        &mut self,
        source: &mut Reader,
        tick: u64,
        mut visit: impl FnMut(&Self),
    ) -> io::Result<()> {
        if self.count != 0 || tick > source.count {
            return Err(invalid("invalid timeline branch"));
        }
        let first = source.offset()?;
        // The source remains available until takeover has completed.
        // Don't publish thousands of intermediate recovery records while
        // importing an already verified history.
        let journal = self.journal.take();
        let mut keys = super::Keys::new();
        for i in 0..tick {
            let (changes, hash) = source.next(i)?;
            super::inputs::patch(&mut keys, changes.clone()).map_err(invalid)?;
            self.push(&changes, hash)?;
            visit(self);
        }
        self.journal = journal;
        if self.count != 0 && self.journal.is_some() {
            self.mark()?;
        }
        source.jump(first)
    }
    pub fn offset(&self) -> u64 {
        self.digest.count()
    }
    pub fn confirmed(&self) -> Option<u64> {
        (self.complete && self.count > 0).then_some(self.count)
    }
    /// Identity of the tape if the current confirmed tick were its end.
    pub fn prefix_digest(&self) -> [u8; 32] {
        *self
            .digest
            .clone()
            .update(&footer(self.count, self.roster).to_le_bytes())
            .finalize()
            .as_bytes()
    }
    /// Borrow an independent file handle pinned to this confirmed prefix.
    /// The transfer worker never seeks the writer or reads later inputs.
    pub fn live(&mut self) -> io::Result<Reader> {
        let count = self
            .confirmed()
            .ok_or_else(|| invalid("No confirmed timeline yet"))?;
        self.flush()?;
        let meta = footer(count, self.roster);
        let id = self.prefix_digest();
        Reader::prefix_file(
            &self.temporary,
            BufReader::new(File::open(&self.temporary)?),
            meta,
            id,
            self.offset(),
        )
    }
    fn finish(&mut self) -> io::Result<()> {
        let length = footer(self.count, self.roster).to_le_bytes();
        self.write_all(&length)?;
        let checksum = self.digest.finalize();
        self.buffer().write_all(checksum.as_bytes())?;
        self.flush()?;
        self.buffer().get_ref().sync_all()
    }
    pub fn commit(mut self) -> io::Result<[u8; 32]> {
        if !self.complete {
            return Err(invalid("incomplete recording"));
        }
        // Leave a verified prefix on disk when the final flush or rename
        // fails. A successful rename transfers ownership to the destination.
        self.complete = false;
        if self.count != 0 && self.journal.is_some() {
            self.mark()?;
        }
        self.finish()?;
        if let Err(err) = std::fs::rename(&self.temporary, &self.path) {
            #[cfg(unix)]
            return Err(err);
            #[cfg(windows)]
            {
                if err.kind() != io::ErrorKind::PermissionDenied
                    || !super::files::same_file(
                        self.file.as_ref().expect("live recording").get_ref(),
                        &self.temporary,
                    )?
                {
                    return Err(err);
                }
                drop(self.file.take());
                super::files::replace_viewed(&self.temporary, &self.path)?;
            }
        }
        self.complete = true;
        super::files::sync_dir(directory(&self.path))?;
        Ok(*self.digest.finalize().as_bytes())
    }
}
impl Drop for Writer {
    fn drop(&mut self) {
        if !self.complete
            && self
                .journal
                .as_mut()
                .is_some_and(recovery::Journal::preserve)
        {
            return;
        }
        if let Some(file) = &self.file {
            recovery::remove_open(file.get_ref(), &self.temporary);
        }
    }
}
pub(super) struct Reader {
    file: BufReader<File>,
    // Local metadata. Never serialized or supplied by another machine.
    path: PathBuf,
    pub header: Header,
    pub count: u64,
    pub joined: u8,
    pub id: [u8; 32],
    first: u64,
    end: u64,
}
impl Reader {
    // Serve the same file handle that passed the digest and header checks.
    pub(super) fn into_file(self) -> File {
        self.file.into_inner()
    }

    pub fn open(path: &Path) -> io::Result<Self> {
        Self::open_for(path, None)
    }
    pub(super) fn open_for(path: &Path, chapter: Option<&[u8; 32]>) -> io::Result<Self> {
        let mut file = BufReader::new(File::open(path)?);
        // A guest may have years of unrelated games. Reject them after the
        // setup packet, before reading all their input rows. A match never
        // skips the full integrity check or the later command-prefix check.
        if let Some(expected) = chapter {
            if blake3::hash(&header_bytes(&mut file)?).as_bytes() != expected {
                return Err(invalid("different match setup"));
            }
            file.rewind()?;
        }
        let size = file.get_ref().metadata()?.len();
        if size < FOOTER + MAGIC.len() as u64 {
            return Err(invalid("truncated timeline"));
        }
        let mut expected = [0; 32];
        let mut hasher = blake3::Hasher::new();
        io::copy(&mut file.by_ref().take(size - 32), &mut hasher)?;
        file.read_exact(&mut expected)?;
        if hasher.finalize().as_bytes() != &expected {
            return Err(invalid("timeline checksum mismatch"));
        }
        file.seek(SeekFrom::Start(size - FOOTER))?;
        let mut total = [0; 8];
        file.read_exact(&mut total)?;
        Self::prefix_file(
            path,
            file,
            u64::from_le_bytes(total),
            expected,
            size - FOOTER,
        )
    }
    fn prefix_file(
        path: &Path,
        mut file: BufReader<File>,
        total: u64,
        expected: [u8; 32],
        end: u64,
    ) -> io::Result<Self> {
        let (count, joined) = unpack_footer(total);
        file.rewind()?;
        let header: Header = rmp_serde::from_slice(&header_bytes(&mut file)?).map_err(invalid)?;
        header.validate_recording().map_err(invalid)?;
        if joined != 0
            && (joined > 32
                || header
                    .entry
                    .as_ref()
                    .and_then(|e| e.room.as_ref())
                    .is_none_or(|room| room.humans >= u32::from(joined)))
        {
            return Err(invalid("invalid final roster"));
        }
        let first = file.stream_position()?;
        if count == 0 || count > end.saturating_sub(first) / MIN_TICK {
            return Err(invalid("invalid tick count"));
        }
        Ok(Self {
            file,
            path: path.to_owned(),
            header,
            joined,
            id: expected,
            count,
            first,
            end,
        })
    }
    /// A paused viewer is already partway through this stream. Open a
    /// separate cursor so even an I/O failure cannot move the viewer, and
    /// reject a replacement file before writing any of its commands.
    pub fn branch(&self, path: PathBuf, header: &Header, tick: u64) -> io::Result<Writer> {
        if tick == 0 || tick > self.count || path == self.path {
            return Err(invalid("invalid replay takeover"));
        }
        let mut source = Self::open(&self.path)?;
        if source.id != self.id {
            return Err(invalid("recording changed during playback"));
        }
        let mut writer = Writer::create(path, header)?;
        writer.prefix(&mut source, tick, |_| {})?;
        Ok(writer)
    }

    // A host save taken mid-match is shorter than the guests' final
    // recording. Compute the ID the writer would have emitted at the save.
    // All bounds and tick lengths are checked by the normal tape decoder.
    pub fn prefix_id(&mut self, ticks: u64) -> io::Result<[u8; 32]> {
        self.prefix_location(ticks).map(|(id, _)| id)
    }
    /// Return the byte immediately after the indicated prefix as well as
    /// its standalone identity. Never seek to an offset supplied by a peer.
    pub fn prefix_location(&mut self, ticks: u64) -> io::Result<([u8; 32], u64)> {
        if ticks == 0 || ticks > self.count {
            return Err(invalid("invalid resume tick"));
        }
        if ticks == self.count {
            return Ok((self.id, self.end));
        }
        let start = self.offset()?;
        let result = (|| {
            self.jump(self.first)?;
            let mut joined = 0;
            for i in 0..ticks {
                joined = super::arrivals::total(joined, &self.next(i)?.0);
            }
            let size = self.offset()?;
            self.file.rewind()?;
            let mut hash = blake3::Hasher::new();
            if io::copy(&mut self.file.by_ref().take(size), &mut hash)? != size {
                return Err(invalid("truncated recording prefix"));
            }
            hash.update(&footer(ticks, joined).to_le_bytes());
            Ok((*hash.finalize().as_bytes(), size))
        })();
        self.jump(start)?;
        result
    }
    pub fn offset(&mut self) -> io::Result<u64> {
        self.file.stream_position()
    }
    pub fn jump(&mut self, position: u64) -> io::Result<()> {
        if position < self.first || position > self.end {
            return Err(invalid("bad checkpoint position"));
        }
        self.file.seek(SeekFrom::Start(position))?;
        Ok(())
    }
    pub fn next(&mut self, tick: u64) -> io::Result<(Vec<Change>, Option<Digest>)> {
        if tick >= self.count {
            return Err(invalid("read past last tick"));
        }
        let mut size = [0; 4];
        self.file.read_exact(&mut size)?;
        let (size, checked) = read_length(size);
        let changes: Vec<Change> = decode(&mut self.file, size)?;
        let hash = if checked {
            let mut digest = [0; 16];
            self.file.read_exact(&mut digest)?;
            Some(digest)
        } else {
            None
        };
        if tick + 1 == self.count && self.file.stream_position()? != self.end {
            return Err(invalid("unexpected trailing timeline data"));
        }
        Ok((changes, hash))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn takeover_copies_only_the_selected_past_and_leaves_the_viewer_cursor_untouched() {
        let dir = std::env::temp_dir().join(format!("lich-branch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("original.lct");
        let dst = dir.join("branch.lct");
        let header = Header {
            level: "Data/Levels/test.xml".into(),
            no_dialogues: true,
            environment: Some(crate::chronicle::environment::tests::sample()),
            entry: None,
            level_history: Default::default(),
            witness: crate::chronicle::tape::WITNESS,
            seed: 101,
        };
        let record = |start: u8| {
            let mut writer = Writer::create(path.clone(), &header).unwrap();
            for n in start..start + 4 {
                writer.push(&[], (n != 2).then_some([n; 16])).unwrap();
            }
            writer.commit().unwrap();
        };
        record(1);
        let mut viewer = Reader::open(&path).unwrap();
        assert_eq!(viewer.next(0).unwrap().1, Some([1; 16]));
        let cursor = viewer.offset().unwrap();
        assert!(viewer.branch(path.clone(), &header, 1).is_err());
        assert!(viewer.branch(dst.clone(), &header, 0).is_err());
        assert!(viewer.branch(dst.clone(), &header, 5).is_err());
        let mut branch = viewer.branch(dst.clone(), &header, 2).unwrap();
        branch.push(&[], Some([99; 16])).unwrap();
        let id = branch.commit().unwrap();
        assert_eq!(viewer.offset().unwrap(), cursor);
        let mut replay = Reader::open(&dst).unwrap();
        assert_eq!(replay.count, 3);
        for (i, hash) in [Some([1; 16]), None, Some([99; 16])]
            .into_iter()
            .enumerate()
        {
            assert_eq!(replay.next(i as u64).unwrap().1, hash);
        }
        // A different, correctly sealed timeline now occupies the old
        // filename. Neither the viewer nor the branch should change.
        record(10);
        assert!(viewer.branch(dst.clone(), &header, 2).is_err());
        assert_eq!(viewer.offset().unwrap(), cursor);
        assert_eq!(viewer.next(1).unwrap().1, None);
        assert_eq!(Reader::open(&dst).unwrap().id, id);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn command_file_is_committed_once_and_rejects_corruption() {
        let path = std::env::temp_dir().join(format!("lich-{}-test.lct", std::process::id()));
        let header = Header {
            level: "Data/Levels/Test Level.xml".into(),
            no_dialogues: true,
            environment: Some(crate::chronicle::environment::tests::sample()),
            entry: None,
            level_history: Default::default(),
            witness: crate::chronicle::tape::WITNESS,
            seed: 84,
        };
        let _ = std::fs::remove_file(&path);
        let mut tape = Writer::create(path.clone(), &header).unwrap();
        assert!(!path.exists());
        tape.push(&[], Some([7; 16])).unwrap();
        tape.commit().unwrap();
        let setup = *blake3::hash(&rmp_serde::to_vec(&header).unwrap()).as_bytes();
        assert!(Reader::open_for(&path, Some(&[0; 32])).is_err());
        let mut reader = Reader::open_for(&path, Some(&setup)).unwrap();
        assert_eq!(reader.header, header);
        assert_eq!(reader.next(0).unwrap(), (vec![], Some([7; 16])));
        assert!(reader.next(1).is_err());
        let mut bytes = std::fs::read(&path).unwrap();
        for n in [0, bytes.len() / 2, bytes.len() - 1] {
            bytes[n] ^= 1;
            std::fs::write(&path, &bytes).unwrap();
            assert!(Reader::open(&path).is_err());
            assert!(Reader::open_for(&path, Some(&setup)).is_err());
            bytes[n] ^= 1;
        }
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn save_snapshot_can_be_played_while_recording_continues() {
        let path =
            std::env::temp_dir().join(format!("lich-{}-snapshot-test.lct", std::process::id()));
        let snap = path.with_extension("copy");
        let header = Header {
            level: "Data/Levels/First.xml".into(),
            seed: 123,
            no_dialogues: false,
            environment: Some(crate::chronicle::environment::tests::sample()),
            entry: None,
            level_history: Default::default(),
            witness: crate::chronicle::tape::WITNESS,
        };
        let mut w = Writer::create(path.clone(), &header).unwrap();
        assert!(w.snapshot(&snap).unwrap().is_none());
        w.push(&[], Some([1; 16])).unwrap();
        let (count, id) = w.snapshot(&snap).unwrap().unwrap();
        w.push(&[], Some([2; 16])).unwrap();
        let mut r = Reader::open(&snap).unwrap();
        assert_eq!((count, id), (r.count, r.id));
        assert_eq!(r.next(0).unwrap().1, Some([1; 16]));
        assert!(r.next(1).is_err());
        assert_ne!(id, w.commit().unwrap());
        let mut full = Reader::open(&path).unwrap();
        assert_eq!(full.count, 2);
        assert_eq!(full.prefix_id(1).unwrap(), id);
        assert_eq!(full.prefix_id(2).unwrap(), full.id);
        assert!(full.prefix_id(0).is_err());
        assert!(full.prefix_id(3).is_err());
        assert_eq!(full.next(0).unwrap().1, Some([1; 16]));
        assert_eq!(Reader::open(&snap).unwrap().id, id);
        std::fs::remove_file(snap).unwrap();
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn branching_long_shop_histories_expires_orders_at_tick_boundaries() {
        use crate::chronicle::{inputs::Action, orders::PULSE};
        use lichenthrope_game::timeline::orders::Order;
        let path = std::env::temp_dir().join(format!("lich-{}-orders.lct", std::process::id()));
        let branch = path.with_extension("branch.lct");
        let header = Header {
            level: "Data/Levels/Test Level.xml".into(),
            no_dialogues: true,
            environment: Some(crate::chronicle::environment::tests::sample()),
            entry: None,
            level_history: Default::default(),
            witness: WITNESS,
            seed: 84,
        };
        let mut tape = Writer::create(path.clone(), &header).unwrap();
        for generation in 1..=4100 {
            let order = Order::new(255, 255, generation, "buy", "bone").unwrap();
            let action = Action(0, order.encode(0).unwrap());
            tape.push(&[Change(action, PULSE)], Some([7; 16])).unwrap();
        }
        let expected = tape.commit().unwrap();
        let mut reader = Reader::open(&path).unwrap();
        let mut fork = Writer::create(branch.clone(), &header).unwrap();
        fork.prefix(&mut reader, 4100, |_| {}).unwrap();
        assert_eq!(fork.commit().unwrap(), expected);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(branch).unwrap();
    }

    #[test]
    fn levels_cannot_inject_config() {
        for bad in [
            "Data/Levels/../foo.xml",
            "Data/Levels/abc\nother: xx.xml",
            "/usr/local/file.xml",
            "Data/Levels/a\\..\\b.xml",
        ] {
            assert!(
                Header {
                    level: bad.into(),
                    environment: Some(crate::chronicle::environment::tests::sample()),
                    entry: None,
                    level_history: Default::default(),
                    witness: crate::chronicle::tape::WITNESS,
                    seed: 0,
                    no_dialogues: false
                }
                .validate()
                .is_err()
            )
        }
    }
}

#[cfg(test)]
#[test]
fn timeline_contract_is_exact_in_both_directions() {
    let mut header = Header {
        level: "Data/Levels/test.xml".into(),
        seed: 11,
        no_dialogues: false,
        environment: Some(crate::chronicle::environment::tests::sample()),
        entry: None,
        level_history: Default::default(),
        witness: WITNESS,
    };
    assert!(header.validate_recording().is_ok());
    header.environment = None;
    assert!(header.validate().is_ok());
    assert!(header.validate_recording().is_err());
    for revision in [0, WITNESS - 1, WITNESS + 1] {
        header.witness = revision;
        assert!(
            header
                .validate()
                .unwrap_err()
                .contains("Incompatible timeline")
        );
    }
}
