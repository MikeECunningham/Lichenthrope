//! Checkpoints are a local acceleration index, never an input to lockstep or
//! an authority for imported films. Keys bind each entry to the executable,
//! complete command stream and byte offset. A missing, stale or corrupted
//! index falls back to executing commands. No script memory in shared files.
use super::super::{data_pool, inputs::Keys};
use super::{Archive, LIMIT};
use crate::chronicle::files;
use bevy_tasks::{Task, block_on};
use miniz_oxide::{deflate::compress_to_vec, inflate::decompress_to_vec_with_limit};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, Write},
    path::{Path, PathBuf},
};

type Id = [u8; 32];
type Row = [u8; 64];
struct Catalog {
    file: File,
    entries: Vec<Row>,
}
fn fields(row: &Row) -> [u64; 4] {
    std::array::from_fn(|i| u64::from_le_bytes(row[i * 8..(i + 1) * 8].try_into().unwrap()))
}
fn payload_hash(key: &Id, tick: u64, offset: u64, bytes: &[u8]) -> Id {
    *blake3::Hasher::new_keyed(key)
        .update(&tick.to_le_bytes())
        .update(&offset.to_le_bytes())
        .update(bytes)
        .finalize()
        .as_bytes()
}
impl Catalog {
    fn payload(&mut self, key: &Id, row: &Row) -> io::Result<Vec<u8>> {
        let [tick, offset, position, length] = fields(row);
        self.file.seek(io::SeekFrom::Start(position))?;
        let mut bytes = vec![0; length as usize];
        self.file.read_exact(&mut bytes)?;
        if payload_hash(key, tick, offset, &bytes) != row[32..] {
            return Err(invalid());
        }
        Ok(bytes)
    }
}
const MAGIC: &[u8; 8] = b"LICHX07\n";
const MAX_KEYS: usize = 1 << 20;
const MAX_ENTRIES: usize = 1 << 20;
fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid checkpoint index")
}
fn number(file: &mut File) -> io::Result<u64> {
    let mut n = [0; 8];
    file.read_exact(&mut n)?;
    Ok(u64::from_le_bytes(n))
}
pub(in super::super) struct Store {
    folder: PathBuf,
    key: Id,
}
#[derive(Clone)]
pub(super) struct Entry {
    // Number of committed ticks before this level was loaded. Two visits
    // to the very same XML file are distinct chapters of the film.
    pub chapter: u64,
    pub tick: u64,
    pub offset: u64,
    pub keys: Keys,
    pub state: Archive,
}
/// The first frame can be recorded concurrently in two clients. Lock
/// only the short initialization, never the executable hash or a replay.
/// A truncated key can be regenerated because the index is disposable.
fn device_key(root: &Path) -> io::Result<Id> {
    let path = root.join(".device");
    let mut key = [0; 32];
    let mut file = files::local_file(&path, true)?;
    file.lock()?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.len() > key.len() as u64 {
        return Err(invalid());
    }
    if metadata.len() < key.len() as u64 {
        getrandom::fill(&mut key).map_err(|e| io::Error::other(e.to_string()))?;
        file.write_all(&key)?;
        file.sync_all()?;
    } else {
        file.read_exact(&mut key)?;
    }
    Ok(key)
}

impl Store {
    pub fn new(root: &Path) -> io::Result<Self> {
        files::ensure_dir(root)?;
        let key = device_key(root)?;
        let mut hash = blake3::Hasher::new_keyed(&key);
        io::copy(&mut File::open(std::env::current_exe()?)?, &mut hash)?;
        Ok(Self {
            folder: root.into(),
            key: *hash.finalize().as_bytes(),
        })
    }
    fn path(&self, id: &Id) -> PathBuf {
        self.folder
            .join(format!("{}.lcx", blake3::Hash::from_bytes(*id)))
    }
    pub fn record(&self) -> io::Result<Recording> {
        Ok(Recording(Stage::Ready(self.temporary()?)))
    }
    fn temporary(&self) -> io::Result<Output> {
        let temporary = self.folder.join(format!(
            ".{}-{}.part",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let mut file = files::create_private(&temporary)?;
        file.write_all(MAGIC)?;
        Ok(Output {
            file,
            temporary,
            entries: vec![],
        })
    }
    fn sign(&self, id: &Id, bytes: &[u8]) -> Id {
        *blake3::Hasher::new_keyed(&self.key)
            .update(id)
            .update(bytes)
            .finalize()
            .as_bytes()
    }
    fn catalog(&self, id: &Id) -> io::Result<Option<Catalog>> {
        let mut file = match File::open(self.path(id)) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let mut magic = [0; 8];
        file.read_exact(&mut magic)?;
        if &magic != MAGIC {
            return Err(invalid());
        }
        let size = file.metadata()?.len();
        if size < 48 {
            return Err(invalid());
        }
        file.seek(io::SeekFrom::End(-40))?;
        let count = number(&mut file)?;
        if count == 0 || count > MAX_ENTRIES as u64 || count * 64 + 48 > size {
            return Err(invalid());
        }
        let mut signature = [0; 32];
        file.read_exact(&mut signature)?;
        let end = size - 40 - count * 64;
        file.seek(io::SeekFrom::Start(end))?;
        let mut index = vec![0u8; count as usize * 64 + 8];
        file.read_exact(&mut index)?;
        if self.sign(id, &index) != signature {
            return Err(invalid());
        }
        let entries = index.as_chunks::<64>().0.to_vec();
        let mut previous = 0;
        for row in &entries {
            let [at, _, position, length] = fields(row);
            if at <= previous
                || position < 8
                || length > 2 * LIMIT as u64
                || position.checked_add(length).is_none_or(|n| n > end)
            {
                return Err(invalid());
            }
            previous = at;
        }
        Ok(Some(Catalog { file, entries }))
    }
    pub(super) fn nearest(&self, id: &Id, tick: u64) -> io::Result<Option<Entry>> {
        let Some(mut catalog) = self.catalog(id)? else {
            return Ok(None);
        };
        let end = catalog
            .entries
            .partition_point(|row| fields(row)[0] <= tick);
        let Some(&row) = catalog.entries[..end].last() else {
            return Ok(None);
        };
        let [tick, offset, _, _] = fields(&row);
        let bytes = catalog.payload(&self.key, &row)?;
        let plain =
            decompress_to_vec_with_limit(&bytes, LIMIT + MAX_KEYS + 4).map_err(|_| invalid())?;
        let n =
            u32::from_le_bytes(plain.get(..4).ok_or_else(invalid)?.try_into().unwrap()) as usize;
        if n > MAX_KEYS || n + 4 >= plain.len() {
            return Err(invalid());
        }
        let (chapter, keys): (u64, Keys) =
            rmp_serde::from_slice(&plain[4..n + 4]).map_err(|_| invalid())?;
        if chapter >= tick {
            return Err(invalid());
        }
        let state = Archive {
            reading: true,
            bytes: plain[n + 4..].to_vec(),
            ..Default::default()
        };
        Ok(Some(Entry {
            chapter,
            tick,
            offset,
            keys,
            state,
        }))
    }
}
/// Move the entire writer into one job at a time. A barrier before the
/// next checkpoint bounds memory and fixes on-disk order even on slow
/// drives. VM handles and references into the scene never leave the tick.
pub(in super::super) struct Recording(Stage);
enum Stage {
    Ready(Output),
    Writing(Task<io::Result<Output>>),
    Failed,
}
impl Recording {
    fn take(&mut self) -> io::Result<Output> {
        match std::mem::replace(&mut self.0, Stage::Failed) {
            Stage::Ready(out) => Ok(out),
            Stage::Writing(task) => block_on(task),
            Stage::Failed => Err(invalid()),
        }
    }
    pub(super) fn append(
        &mut self,
        store: &Store,
        chapter: u64,
        tick: u64,
        offset: u64,
        keys: &Keys,
        world: Archive,
    ) -> io::Result<()> {
        if chapter >= tick || world.bytes.len() > LIMIT {
            return Err(invalid());
        }
        let mut out = self.take()?;
        if out.entries.len() >= MAX_ENTRIES {
            return Err(invalid());
        }
        let key = store.key;
        let input = rmp_serde::to_vec(&(chapter, keys)).map_err(|_| invalid())?;
        if input.len() > MAX_KEYS {
            return Err(invalid());
        }
        let bytes = world.bytes;
        self.0 = Stage::Writing(data_pool().spawn(async move {
            out.append(&key, tick, offset, &input, &bytes)?;
            Ok(out)
        }));
        Ok(())
    }
    pub fn snapshot(&mut self, store: &Store, id: &Id) -> io::Result<()> {
        let out = self.take()?;
        let status = out.snapshot(store, id);
        self.0 = Stage::Ready(out);
        status
    }
    pub fn commit(mut self, store: &Store, id: &Id) -> io::Result<()> {
        self.take()?.commit(store, id)
    }
}
impl Drop for Recording {
    fn drop(&mut self) {
        // No writer may outlive a discarded session or its private folder.
        if matches!(self.0, Stage::Writing(_)) {
            let _ = self.take();
        }
    }
}

struct Output {
    file: File,
    temporary: PathBuf,
    entries: Vec<Row>,
}
impl Output {
    fn append(
        &mut self,
        key: &Id,
        tick: u64,
        offset: u64,
        input: &[u8],
        world: &[u8],
    ) -> io::Result<()> {
        let mut row = Vec::with_capacity(4 + input.len() + world.len());
        row.extend_from_slice(&(input.len() as u32).to_le_bytes());
        row.extend_from_slice(input);
        row.extend_from_slice(world);
        let compressed = compress_to_vec(&row, 1);
        let position = self.file.stream_position()?;
        self.file.write_all(&compressed)?;
        let mut entry = [0; 64];
        for (out, n) in entry.as_chunks_mut::<8>().0.iter_mut().zip([
            tick,
            offset,
            position,
            compressed.len() as u64,
        ]) {
            out.copy_from_slice(&n.to_le_bytes());
        }
        entry[32..].copy_from_slice(&payload_hash(key, tick, offset, &compressed));
        self.entries.push(entry);
        Ok(())
    }
    pub fn snapshot(&self, store: &Store, id: &Id) -> io::Result<()> {
        if self.entries.is_empty() {
            return Ok(());
        }
        let mut copy = store.temporary()?;
        let mut src = File::open(&self.temporary)?;
        src.seek(io::SeekFrom::Start(MAGIC.len() as u64))?;
        io::copy(&mut src, &mut copy.file)?;
        copy.entries.clone_from(&self.entries);
        copy.commit(store, id)
    }
    // Playing from the beginning records regular intervals. Keep any
    // additional anchors from a takeover, a different interval, or a
    // previous pass that played further into this exact film. Old payloads
    // stay compressed and must authenticate before they can be carried over.
    fn retain_anchors(&mut self, store: &Store, id: &Id) -> io::Result<()> {
        let Ok(Some(mut old)) = store.catalog(id) else {
            return Ok(());
        };
        let fresh = self.entries.len();
        for mut row in std::mem::take(&mut old.entries) {
            if self.entries.len() >= MAX_ENTRIES {
                break;
            }
            let tick = fields(&row)[0];
            if self.entries[..fresh]
                .binary_search_by_key(&tick, |r| fields(r)[0])
                .is_ok()
            {
                continue;
            }
            let Ok(data) = old.payload(&store.key, &row) else {
                continue;
            };
            row[16..24].copy_from_slice(&self.file.stream_position()?.to_le_bytes());
            self.file.write_all(&data)?;
            self.entries.push(row);
        }
        if fresh != self.entries.len() {
            self.entries.sort_unstable_by_key(|r| fields(r)[0]);
        }
        Ok(())
    }
    pub fn commit(mut self, store: &Store, id: &Id) -> io::Result<()> {
        if self.entries.is_empty() {
            return Ok(());
        }
        // Serialize only publication. Different clients can finish playing
        // the same film at the same time, including disjoint checkpoint sets.
        #[cfg(unix)]
        let folder = File::open(&store.folder)?;
        #[cfg(windows)]
        let folder = files::local_file(&store.folder.join(".publish"), true)?;
        folder.lock()?;
        self.retain_anchors(store, id)?;
        let count = self.entries.len();
        let mut footer = self.entries.as_flattened().to_vec();
        footer.extend_from_slice(&(count as u64).to_le_bytes());
        self.file.write_all(&footer)?;
        self.file.write_all(&store.sign(id, &footer))?;
        self.file.sync_all()?;
        fs::rename(&self.temporary, store.path(id))?;
        eprintln!("Indexed {count} local checkpoints");
        Ok(())
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.temporary);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concurrent_first_launch_and_interrupted_key_creation() {
        let dir =
            std::env::temp_dir().join(format!("chronicle-device-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let barrier = std::sync::Barrier::new(8);
        for partial in [None, Some(b"short".as_slice())] {
            if let Some(bytes) = partial {
                fs::write(dir.join(".device"), bytes).unwrap();
            }
            std::thread::scope(|scope| {
                let mut clients = Vec::new();
                for _ in 0..8 {
                    clients.push(scope.spawn(|| {
                        barrier.wait();
                        device_key(&dir).unwrap()
                    }));
                }
                let keys: Vec<_> = clients.into_iter().map(|j| j.join().unwrap()).collect();
                assert!(keys.iter().all(|key| key == &keys[0]));
                assert_eq!(device_key(&dir).unwrap(), keys[0]);
            });
        }
        fs::remove_dir_all(dir).unwrap();
    }

    fn assert_only_index(dir: &Path, index: &Path) {
        let entries: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            // Windows uses a permanent lock file instead of a directory lock.
            .filter(|path| !cfg!(windows) || path != &dir.join(".publish"))
            .collect();
        assert_eq!(entries, [index]);
    }

    #[test]
    fn worker_snapshot_is_exact_and_discard_removes_inflight_output() {
        let dir = std::env::temp_dir().join(format!("chronicle-worker-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let store = Store {
            folder: dir.clone(),
            key: [27; 32],
        };
        let id = [50; 32];
        let mut worker = store.record().unwrap();
        let mut direct = store.temporary().unwrap();
        let keys = Keys::new();
        let input = rmp_serde::to_vec(&(0u64, &keys)).unwrap();
        for i in 1..=8 {
            let state = Archive {
                bytes: (0..95_123u64).map(|v| (v * i) as u8).collect(),
                ..Default::default()
            };
            direct
                .append(&store.key, i, i * 60, &input, &state.bytes)
                .unwrap();
            worker.append(&store, 0, i, i * 60, &keys, state).unwrap();
            if i == 4 {
                worker.snapshot(&store, &id).unwrap();
                let saved = fs::read(store.path(&id)).unwrap();
                direct.snapshot(&store, &id).unwrap();
                assert_eq!(saved, fs::read(store.path(&id)).unwrap());
                assert_eq!(store.nearest(&id, 8).unwrap().unwrap().tick, 4);
            }
        }
        worker.commit(&store, &id).unwrap();
        let saved = fs::read(store.path(&id)).unwrap();
        direct.commit(&store, &id).unwrap();
        assert_eq!(saved, fs::read(store.path(&id)).unwrap());
        assert_eq!(store.nearest(&id, 8).unwrap().unwrap().tick, 8);

        let mut abandoned = store.record().unwrap();
        let state = Archive {
            bytes: vec![31; 1 << 20],
            ..Default::default()
        };
        abandoned.append(&store, 0, 1, 60, &keys, state).unwrap();
        drop(abandoned);
        assert_only_index(&dir, &store.path(&id));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn replaying_from_start_keeps_authenticated_takeover_and_other_interval_anchors() {
        let dir = std::env::temp_dir().join(format!("chronicle-merge-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let store = Store {
            folder: dir.clone(),
            key: [6; 32],
        };
        let id = [23; 32];
        let row = rmp_serde::to_vec(&(0u64, &Keys::new())).unwrap();
        let record = |ticks: &[u64], byte| {
            let mut output = store.temporary().unwrap();
            for tick in ticks {
                output
                    .append(&store.key, *tick, *tick * 10, &row, &[byte])
                    .unwrap();
            }
            output.commit(&store, &id).unwrap();
        };
        record(&[268, 600, 1200, 1800], 1);
        // A partial verification with no explicit seek can complete before
        // the original run. Prefer its fresh sample at a duplicate tick.
        record(&[600], 2);
        let get = |at| store.nearest(&id, at).unwrap().unwrap();
        assert_eq!(get(268).tick, 268);
        assert_eq!(get(600).state.bytes, [2]);
        assert_eq!(get(1200).offset, 12000);
        assert_eq!(get(1800).state.bytes, [1]);
        // Damage just the payload for tick 600. A subsequent index must
        // retain its valid neighbors without blessing the damaged block.
        let mut data = fs::read(store.path(&id)).unwrap();
        data[8] ^= 1;
        fs::write(store.path(&id), data).unwrap();
        assert!(store.nearest(&id, 600).is_err());
        std::thread::scope(|scope| {
            for tick in [340, 450, 660, 2000] {
                let write = &record;
                scope.spawn(move || write(&[tick], 3));
            }
        });
        for tick in [268, 340, 450, 660, 1200, 1800, 2000] {
            assert_eq!(get(tick).tick, tick);
        }
        assert_eq!(get(600).tick, 450);
        assert_only_index(&dir, &store.path(&id));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn nearest_is_bound_to_install_commands_and_payload() {
        let dir = std::env::temp_dir().join(format!("chronicle-test-{}", std::process::id()));
        let store = Store::new(&dir).unwrap();
        let id = [78; 32];
        let mut w = store.record().unwrap();
        let mut a = Archive::default();
        let keys = Keys::new();
        for i in [1, 345, 900] {
            a.bytes = i.to_string().into_bytes();
            w.append(
                &store,
                if i < 300 { 0 } else { 230 },
                i,
                100 * i,
                &keys,
                a.clone(),
            )
            .unwrap();
        }
        let card = [11; 32];
        w.snapshot(&store, &card).unwrap();
        assert_eq!(store.nearest(&card, 400).unwrap().unwrap().tick, 345);
        w.commit(&store, &id).unwrap();
        assert!(store.nearest(&id, 0).unwrap().is_none());
        for t in [345, 899] {
            let entry = store.nearest(&id, t).unwrap().unwrap();
            assert_eq!((entry.tick, entry.offset), (345, 34500));
            assert_eq!(entry.chapter, 230);
            assert_eq!(entry.state.bytes, b"345")
        }
        fs::copy(store.path(&id), store.path(&[1; 32])).unwrap();
        assert!(store.nearest(&[1; 32], 999).is_err());
        let mut bytes = fs::read(store.path(&id)).unwrap();
        for i in [0, 10, bytes.len() - 40, bytes.len() - 80] {
            bytes[i] ^= 3;
            fs::write(store.path(&id), &bytes).unwrap();
            assert!(store.nearest(&id, 1).is_err());
            bytes[i] ^= 3;
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
