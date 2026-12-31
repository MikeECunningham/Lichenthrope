//! Checkpoints are a local acceleration index, never an input to lockstep or
//! an authority for imported films. Keys bind each entry to the executable,
//! complete command stream and byte offset. A missing, stale or corrupted
//! index falls back to executing commands. No script memory in shared files.
use super::super::{data_pool, inputs::Keys};
use super::{
    Archive, LIMIT,
    pages::{MAX_PAGE, MAX_PAGES, Page},
};
use crate::chronicle::files;
use bevy_tasks::{Task, block_on};
use miniz_oxide::{deflate::compress_to_vec, inflate::decompress_to_vec_with_limit};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Read, Seek, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

type Id = [u8; 32];
type Row = [u8; 64];
// Each reference points straight at a compressed page. The authenticated
// frame owns its directory, so seeking never walks a chain of dependencies.
type Span = [u8; 48];
mod runs;

fn directory(bytes: &[u8]) -> io::Result<(&[Span], &[u8])> {
    let (count, body) = bytes.split_first_chunk::<4>().ok_or_else(invalid)?;
    let n = u32::from_le_bytes(*count) as usize;
    if n > MAX_PAGES {
        return Err(invalid());
    }
    let (spans, compressed) = body
        .split_at_checked(n * size_of::<Span>())
        .ok_or_else(invalid)?;
    Ok((spans.as_chunks().0, compressed))
}

fn page_id(span: &Span) -> Id {
    span[..32].try_into().unwrap()
}

struct Catalog {
    file: io::BufReader<File>,
    next: u64,
    entries: Vec<Row>,
    scratch: Vec<u8>,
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
    fn page(&mut self, key: &Id, span: &Span, end: u64) -> io::Result<&[u8]> {
        let pos = u64::from_le_bytes(span[32..40].try_into().unwrap());
        let len = u64::from_le_bytes(span[40..].try_into().unwrap());
        if pos < MAGIC.len() as u64
            || len == 0
            || len > (2 * MAX_PAGE) as u64
            || pos.checked_add(len).is_none_or(|n| n > end)
        {
            return Err(invalid());
        }
        self.scratch.resize(len as usize, 0);
        // The writer lays down new pages in traversal order. Retain the
        // read-ahead buffer across adjacent pages, including a cold seek.
        // A failed read must force an absolute seek on the next attempt.
        if std::mem::take(&mut self.next) != pos {
            self.file.seek(io::SeekFrom::Start(pos))?;
        }
        self.file.read_exact(&mut self.scratch)?;
        self.next = pos + len;
        if blake3::keyed_hash(key, &self.scratch).as_bytes() != &page_id(span) {
            return Err(invalid());
        }
        Ok(&self.scratch)
    }
    fn payload(&mut self, key: &Id, row: &Row) -> io::Result<Vec<u8>> {
        let [tick, offset, position, length] = fields(row);
        self.next = 0;
        self.file.seek(io::SeekFrom::Start(position))?;
        let mut bytes = vec![0; length as usize];
        self.file.read_exact(&mut bytes)?;
        if payload_hash(key, tick, offset, &bytes) != row[32..] {
            return Err(invalid());
        }
        Ok(bytes)
    }
}
const MAGIC: &[u8; 8] = b"LICHX13\n";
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
    // Last successful disk seek only. Most of these allocations are shared
    // with the live capture. Never keep an unbounded history of old maps.
    decoded: Mutex<Arc<HashMap<Id, Page>>>,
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
        // A running Linux client may outlive replacement of its executable.
        // Always key caches to the image actually executing these scripts.
        #[cfg(target_os = "linux")]
        let mut executable =
            File::open("/proc/self/exe").or_else(|_| File::open(std::env::current_exe()?))?;
        #[cfg(not(target_os = "linux"))]
        let mut executable = File::open(std::env::current_exe()?)?;
        io::copy(&mut executable, &mut hash)?;
        Ok(Self {
            folder: root.into(),
            key: *hash.finalize().as_bytes(),
            decoded: Default::default(),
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
            pages: HashMap::new(),
            previous: vec![],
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
        Ok(Some(Catalog {
            file: io::BufReader::with_capacity(2 * MAX_PAGE, file),
            next: 0,
            entries,
            scratch: Vec::new(),
        }))
    }
    pub(super) fn nearest(&self, id: &Id, tick: u64) -> io::Result<Option<Entry>> {
        self.nearest_after(id, 0, tick)
    }
    pub(super) fn nearest_after(
        &self,
        id: &Id,
        lower: u64,
        tick: u64,
    ) -> io::Result<Option<Entry>> {
        let Some(mut catalog) = self.catalog(id)? else {
            return Ok(None);
        };
        let end = catalog
            .entries
            .partition_point(|row| fields(row)[0] <= tick);
        let Some(&row) = catalog.entries[..end].last() else {
            return Ok(None);
        };
        let [tick, offset, position, _] = fields(&row);
        // The in-memory window often has a newer frame. Don't read or
        // inflate an entire map just to discard this older anchor.
        if tick <= lower {
            return Ok(None);
        }
        let bytes = catalog.payload(&self.key, &row)?;
        let (directory, compressed) = directory(&bytes)?;
        let spans = catalog.resolve(&self.key, directory, position)?;
        let plain = decompress_to_vec_with_limit(compressed, LIMIT + MAX_KEYS + 4)
            .map_err(|_| invalid())?;
        let n =
            u32::from_le_bytes(plain.get(..4).ok_or_else(invalid)?.try_into().unwrap()) as usize;
        if n > MAX_KEYS || n + 4 >= plain.len() {
            return Err(invalid());
        }
        let (chapter, keys, inherited): (u64, Keys, Option<super::mounted::Inherited>) =
            rmp_serde::from_slice(&plain[4..n + 4]).map_err(|_| invalid())?;
        if chapter >= tick {
            return Err(invalid());
        }
        let mut remaining = LIMIT.checked_sub(plain.len() - n - 4).ok_or_else(invalid)?;
        let mut pages = Vec::with_capacity(spans.len());
        // A second reader can seek independently. No lock spans disk I/O.
        let decoded = self
            .decoded
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let mut next = HashMap::with_capacity(spans.len());
        let mut budget = 16 << 20;
        for span in &spans {
            // Validate even a resident page against the current file. A
            // truncated/replaced index must still follow the recovery path.
            let data = catalog.page(&self.key, span, position)?;
            let id = page_id(span);
            let page = match decoded.get(&id).or_else(|| next.get(&id)) {
                Some(p) => p.clone(),
                None => Page::from(
                    decompress_to_vec_with_limit(data, remaining.min(MAX_PAGE))
                        .map_err(|_| invalid())?,
                ),
            };
            if page.is_empty() || page.len() > remaining {
                return Err(invalid());
            }
            if page.len() <= budget && !next.contains_key(&id) {
                budget -= page.len();
                next.insert(id, page.clone());
            }
            remaining -= page.len();
            pages.push(page);
        }
        *self.decoded.lock().unwrap_or_else(|e| e.into_inner()) = Arc::new(next);
        let state = Archive {
            reading: true,
            inherited,
            bytes: plain[n + 4..].to_vec(),
            pages,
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
        if chapter >= tick || world.size_in_bytes() > LIMIT {
            return Err(invalid());
        }
        let mut out = self.take()?;
        if out.entries.len() >= MAX_ENTRIES {
            return Err(invalid());
        }
        let key = store.key;
        let input = rmp_serde::to_vec(&(chapter, keys, &world.inherited)).map_err(|_| invalid())?;
        if input.len() > MAX_KEYS {
            return Err(invalid());
        }
        self.0 = Stage::Writing(data_pool().spawn(async move {
            out.append(&key, tick, offset, &input, &world.bytes, &world.pages)?;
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
    pages: HashMap<Id, runs::Location>,
    previous: Vec<(Page, Span)>,
}
impl Output {
    fn store_page(&mut self, id: Id, data: &[u8]) -> io::Result<Span> {
        if let Some(known) = self.pages.get(&id) {
            return Ok(known.span);
        }
        let mut span = [0u8; 48];
        span[..32].copy_from_slice(&id);
        span[32..40].copy_from_slice(&self.file.stream_position()?.to_le_bytes());
        span[40..].copy_from_slice(&(data.len() as u64).to_le_bytes());
        self.file.write_all(data)?;
        self.pages.insert(id, runs::Location::new(span));
        Ok(span)
    }

    fn append(
        &mut self,
        key: &Id,
        tick: u64,
        offset: u64,
        input: &[u8],
        world: &[u8],
        pages: &[Page],
    ) -> io::Result<()> {
        if pages.len() > MAX_PAGES {
            return Err(invalid());
        }
        let mut spans = Vec::with_capacity(pages.len());
        // A newly live scenery page shifts all following tables. The old
        // Arcs stay alive until we finish, so their addresses cannot be
        // recycled and no data needs to be re-compressed merely for moving.
        let moved = (self.previous.len() != pages.len() && !self.previous.is_empty()).then(|| {
            self.previous
                .iter()
                .map(|(p, span)| (p.as_ptr(), *span))
                .collect::<HashMap<_, _>>()
        });
        for (i, page) in pages.iter().enumerate() {
            if page.is_empty() || page.len() > MAX_PAGE {
                return Err(invalid());
            }
            let span = if let Some(span) = moved
                .as_ref()
                .and_then(|by_address| by_address.get(&page.as_ptr()))
            {
                *span
            } else if let Some((last, span)) = self.previous.get(i)
                && last == page
            {
                *span
            } else {
                let compressed = compress_to_vec(page, 1);
                self.store_page(
                    *blake3::keyed_hash(key, &compressed).as_bytes(),
                    &compressed,
                )?
            };
            spans.push(span);
        }
        self.previous.clear();
        self.previous
            .extend(pages.iter().cloned().zip(spans.iter().copied()));
        let mut row = Vec::with_capacity(4 + input.len() + world.len());
        row.extend_from_slice(&(input.len() as u32).to_le_bytes());
        row.extend_from_slice(input);
        row.extend_from_slice(world);
        self.write_row(key, tick, offset, &spans, &compress_to_vec(&row, 1))
    }

    fn write_row(
        &mut self,
        key: &Id,
        tick: u64,
        offset: u64,
        spans: &[Span],
        body: &[u8],
    ) -> io::Result<()> {
        let position = self.file.stream_position()?;
        let mut compressed = self.pack(key, position, spans)?;
        compressed.extend_from_slice(body);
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
        copy.pages.clone_from(&self.pages);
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
        'anchor: for row in std::mem::take(&mut old.entries) {
            if self.entries.len() >= MAX_ENTRIES {
                break;
            }
            let [tick, offset, position, _] = fields(&row);
            if self.entries[..fresh]
                .binary_search_by_key(&tick, |r| fields(r)[0])
                .is_ok()
            {
                continue;
            }
            let Ok(data) = old.payload(&store.key, &row) else {
                continue;
            };
            let Ok((packed, body)) = directory(&data) else {
                continue;
            };
            let Ok(mut spans) = old.resolve(&store.key, packed, position) else {
                continue;
            };
            for span in &mut spans {
                let id = page_id(span);
                *span = if let Some(known) = self.pages.get(&id) {
                    known.span
                } else {
                    let Ok(bytes) = old.page(&store.key, span, position) else {
                        continue 'anchor;
                    };
                    self.store_page(id, bytes)?
                };
            }
            self.write_row(&store.key, tick, offset, &spans, body)?;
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
    fn three_ages_of_pages_need_three_ranges_and_no_intermediate_restore() {
        let dir = std::env::temp_dir().join(format!("film-page-runs-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let store = Store {
            folder: dir.clone(),
            key: [25; 32],
            decoded: Default::default(),
        };
        let id = [49; 32];
        let mut writer = store.record().unwrap();
        let mut pages = vec![];
        for (tick, total) in [(8, 14u8), (20, 21), (55, 32), (100, 32), (101, 32)] {
            for n in pages.len() as u8..total {
                pages.push(Page::from([n; 11]));
            }
            let archive = Archive {
                bytes: vec![tick as u8; 13],
                pages: pages.clone(),
                ..Default::default()
            };
            writer
                .append(&store, 0, tick, tick * 11, &Keys::new(), archive)
                .unwrap();
        }
        writer.commit(&store, &id).unwrap();
        let mut catalog = store.catalog(&id).unwrap().unwrap();
        let last = catalog.entries[4];
        let payload = catalog.payload(&store.key, &last).unwrap();
        let (runs, _) = directory(&payload).unwrap();
        assert_eq!(runs.len(), 3);
        // Independent addressability applies to the dynamic state as
        // well. Overwriting an intervening frame can't break tick 101.
        let mut data = fs::read(store.path(&id)).unwrap();
        let [_, _, start, length] = fields(&catalog.entries[3]);
        data[start as usize..(start + length) as usize].fill(0xff);
        fs::write(store.path(&id), &data).unwrap();
        assert!(store.nearest(&id, 100).is_err());
        let read = store.nearest(&id, 101).unwrap().unwrap();
        assert_eq!(read.state.pages, pages);
        assert_eq!(read.state.bytes, [101; 13]);
        // Damage to a referenced table is detected, even with resident pages.
        let [_, _, start, _] = fields(&catalog.entries[1]);
        data[start as usize + 4 + size_of::<Span>()] ^= 1;
        fs::write(store.path(&id), data).unwrap();
        assert!(store.nearest(&id, 101).is_err());
        assert_eq!(
            store.nearest(&id, 8).unwrap().unwrap().state.pages,
            pages[..14]
        );
        drop(catalog);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn read_ahead_survives_crossing_a_buffer_and_returning_to_an_older_group() {
        let dir = std::env::temp_dir().join(format!("film-adjacent-pages-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let store = Store {
            folder: dir.clone(),
            key: [17; 32],
            decoded: Default::default(),
        };
        let id = [8; 32];
        let mut writer = store.record().unwrap();
        let mut contents = vec![0; MAX_PAGE * 4];
        // Pages must remain distinct after compression and be large
        // enough to span more than one read-ahead buffer.
        blake3::Hasher::new()
            .update(b"read-ahead")
            .finalize_xof()
            .fill(&mut contents);
        let mut pages: Vec<Page> = contents.chunks(MAX_PAGE).map(Page::from).collect();
        let frame = |pages: &[Page]| Archive {
            bytes: vec![33; 12],
            pages: pages.to_vec(),
            ..Default::default()
        };
        writer
            .append(&store, 0, 20, 12, &Keys::new(), frame(&pages))
            .unwrap();
        pages.swap(0, 3);
        pages.push(pages[0].clone());
        writer
            .append(&store, 0, 40, 19, &Keys::new(), frame(&pages))
            .unwrap();
        writer.commit(&store, &id).unwrap();
        for tick in [40, 20, 40] {
            let read = store.nearest(&id, tick).unwrap().unwrap().state;
            if tick == 20 {
                assert_eq!(read.pages.concat(), contents);
            } else {
                assert!(read.pages == pages);
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn shared_pages_are_directly_seekable_and_stay_bound_to_merged_anchors() {
        let dir = std::env::temp_dir().join(format!("film-pages-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let store = Store {
            folder: dir.clone(),
            key: [42; 32],
            decoded: Default::default(),
        };
        let film = [1; 32];
        let save = [2; 32];
        let common = Page::from(vec![1; MAX_PAGE]);
        let moving = Page::from(vec![2; 4096]);
        let changed = Page::from(vec![3; 4096]);
        let entry = |p: &Page| Archive {
            bytes: vec![11; 16],
            pages: vec![common.clone(), p.clone()],
            ..Default::default()
        };
        let mut w = store.record().unwrap();
        for t in [20, 40, 60] {
            let page = if t == 20 { &moving } else { &changed };
            w.append(&store, 0, t, t * 12, &Keys::new(), entry(page))
                .unwrap();
            if t == 40 {
                w.snapshot(&store, &save).unwrap();
            }
        }
        w.commit(&store, &film).unwrap();
        let read = |id: &Id, t| store.nearest(id, t).unwrap().unwrap();
        let mut old = store.catalog(&film).unwrap().unwrap();
        let mut spans = vec![];
        for row in old.entries.clone() {
            let bytes = old.payload(&store.key, &row).unwrap();
            spans.push(directory(&bytes).unwrap().0.to_vec());
        }
        assert_eq!(spans[0][0], spans[1][0]);
        assert_ne!(spans[0][1], spans[1][1]);
        assert_eq!(spans[1], spans[2]);
        drop(old);
        // A replay pass starting in the middle can replace just one row.
        let mut w = store.record().unwrap();
        w.append(&store, 0, 40, 99, &Keys::new(), entry(&moving))
            .unwrap();
        w.commit(&store, &film).unwrap();
        let first = read(&film, 20).state;
        let second = read(&film, 60).state;
        assert_eq!(first.pages, entry(&moving).pages);
        assert!(std::sync::Arc::ptr_eq(&first.pages[0], &second.pages[0]));
        assert!(!std::sync::Arc::ptr_eq(&first.pages[1], &second.pages[1]));
        assert_eq!(read(&film, 40).offset, 99);
        assert_eq!(read(&film, 60).state.pages, entry(&changed).pages);
        assert_eq!(read(&save, 60).tick, 40);
        assert_eq!(read(&save, 40).state.pages, entry(&changed).pages);
        // Neither directory references a dependent chain. Losing the page
        // unique to 20 in the save still allows a direct seek to 40.
        let mut bytes = fs::read(store.path(&save)).unwrap();
        // Reading tick 20 primes the decode cache with the target page.
        assert_eq!(read(&save, 20).state.pages, first.pages);
        let start = u64::from_le_bytes(spans[0][1][32..40].try_into().unwrap()) as usize;
        bytes[start] ^= 1;
        fs::write(store.path(&save), bytes).unwrap();
        assert!(store.nearest(&save, 20).is_err());
        assert_eq!(read(&save, 40).state.pages, entry(&changed).pages);
        assert!(directory(&(u32::MAX).to_le_bytes()).is_err());
        assert!(directory(&[2, 0, 0, 0, 7]).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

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
            decoded: Default::default(),
        };
        let id = [50; 32];
        let mut worker = store.record().unwrap();
        let mut direct = store.temporary().unwrap();
        let keys = Keys::new();
        let input = rmp_serde::to_vec(&(0u64, &keys, None::<()>)).unwrap();
        for i in 1..=8 {
            let state = Archive {
                bytes: (0..95_123u64).map(|v| (v * i) as u8).collect(),
                ..Default::default()
            };
            direct
                .append(&store.key, i, i * 60, &input, &state.bytes, &[])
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
            decoded: Default::default(),
        };
        let id = [23; 32];
        let row = rmp_serde::to_vec(&(0u64, &Keys::new(), None::<()>)).unwrap();
        let record = |ticks: &[u64], byte| {
            let mut output = store.temporary().unwrap();
            for tick in ticks {
                output
                    .append(&store.key, *tick, *tick * 10, &row, &[byte], &[])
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
