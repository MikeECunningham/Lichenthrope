// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Survival may create many movement VMs for one wave. Share only the
//! immutable compiler output. Each load has a private reader and initializes
//! a fresh set of globals, even when another load is still in progress.
use super::*;
use std::{
    collections::VecDeque,
    ffi::CStr,
    sync::{Arc, Mutex},
};
const LIMIT: usize = 8 * 1024 * 1024;
const CAPACITY: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Key {
    path: Vec<u8>,
    hash: u64,
}
struct Entry {
    key: Key,
    data: Arc<[u8]>,
}
#[derive(Default)]
struct Cache(VecDeque<Entry>);
impl Cache {
    const fn new() -> Self {
        Self(VecDeque::new())
    }
    fn read(&self, k: &Key) -> Option<Arc<[u8]>> {
        self.0.iter().find(|e| e.key == *k).map(|e| e.data.clone())
    }
    fn store(&mut self, entry: Entry) {
        self.0.retain(|e| e.key.path != entry.key.path);
        if self.0.len() >= CAPACITY {
            self.0.pop_front();
        }
        self.0.push_back(entry);
    }
}
static WAVES: Mutex<Cache> = Mutex::new(Cache::new());

// The VM borrows this stream for one synchronous call. The first word is
// the asIBinaryStream interface. Only Read and Write can be called by the
// VM. No allocator, destructor, or Rust collection crosses this boundary.
type Transfer = unsafe extern "C" fn(Ptr, Ptr, u32) -> i32;
#[repr(C)]
struct Methods {
    read: Transfer,
    write: Transfer,
}
static CALLS: Methods = Methods { read, write };
enum Source {
    Cached(Arc<[u8]>),
    Legacy(Ptr),
    Output(Vec<u8>),
}
#[repr(C)]
struct Stream {
    table: &'static Methods,
    source: Source,
    offset: usize,
    valid: bool,
}
impl Stream {
    fn new(source: Source) -> Self {
        Self {
            table: &CALLS,
            source,
            offset: 0,
            valid: true,
        }
    }
    fn ptr(&mut self) -> Ptr {
        std::ptr::from_mut(self).cast()
    }
    fn fail(&mut self) -> i32 {
        self.valid = false;
        -1
    }
}
unsafe extern "C" fn write(raw: Ptr, src: Ptr, count: u32) -> i32 {
    unsafe {
        let s = &mut *raw.cast::<Stream>();
        if count == 0 {
            return 0;
        }
        let n = count as usize;
        let Source::Output(bytes) = &mut s.source else {
            return s.fail();
        };
        if !s.valid || src.is_null() || n > LIMIT - bytes.len() || bytes.try_reserve(n).is_err() {
            return s.fail();
        }
        bytes.extend_from_slice(std::slice::from_raw_parts(src, n));
        0
    }
}
unsafe extern "C" fn read(raw: Ptr, dst: Ptr, count: u32) -> i32 {
    unsafe {
        let s = &mut *raw.cast::<Stream>();
        if count == 0 {
            return 0;
        }
        if !s.valid || dst.is_null() {
            return s.fail();
        }
        let n = count as usize;
        match &s.source {
            Source::Legacy(file) => {
                if ffi::fread(dst, n as u64, 1, *file) == 1 {
                    1
                } else {
                    s.fail()
                }
            }
            Source::Cached(bytes) => {
                let Some(end) = s.offset.checked_add(n) else {
                    return s.fail();
                };
                let Some(span) = bytes.get(s.offset..end) else {
                    return s.fail();
                };
                std::ptr::copy_nonoverlapping(span.as_ptr(), dst, n);
                s.offset = end;
                0
            }
            Source::Output(_) => s.fail(),
        }
    }
}

pub(super) unsafe fn key(module: Ptr, path: Ptr, hash: u64) -> Option<Key> {
    unsafe {
        if !ffi::online_is_survival_mode(ffi::online_instance())
            || std::env::var_os("LICH_DISABLE_WAVE_CACHE").is_some()
        {
            return None;
        }
        let script = *module.add(AS_MODULE_MODULE).cast::<Ptr>();
        let engine = ffi::as_i_script_module_get_engine(script);
        if ffi::as_i_script_engine_get_global_property_index_by_name(engine, c_text(c"this_mo")) < 0
        {
            return None;
        }
        let name = CStr::from_ptr(ffi::path_get_full_path(path).cast()).to_bytes();
        Some(Key {
            path: name.to_vec(),
            hash,
        })
    }
}

unsafe fn load(module: Ptr, source: Source) -> bool {
    unsafe {
        let script = *module.add(AS_MODULE_MODULE).cast::<Ptr>();
        let mut stream = Stream::new(source);
        if ffi::as_i_script_module_load_byte_code(script, stream.ptr()) >= 0 && stream.valid {
            return true;
        }
        // A read failure can leave partially registered functions and globals.
        // Discard that module before trying the next input.
        let engine = ffi::as_i_script_module_get_engine(script);
        ffi::as_i_script_module_discard(script);
        as_module_attach_to_engine(module, engine);
        false
    }
}
pub(super) unsafe fn cached(module: Ptr, key: &Key) -> bool {
    // Leave the lock before entering user code, including global initializers
    // which can instantiate another character using the same module.
    let bytes = WAVES.lock().unwrap_or_else(|e| e.into_inner()).read(key);
    let status = if let Some(data) = bytes {
        if unsafe { load(module, Source::Cached(data)) } {
            "hit"
        } else {
            "rejected"
        }
    } else {
        "miss"
    };
    if std::env::var_os("LICH_TRACE_WAVE_CACHE").is_some() {
        eprintln!(
            "Wave bytecode {} {:x} {}",
            status,
            key.hash,
            String::from_utf8_lossy(&key.path)
        );
    }
    status == "hit"
}
pub(super) unsafe fn remember(module: Ptr, key: Key) {
    unsafe {
        let mut stream = Stream::new(Source::Output(Vec::new()));
        let script = *module.add(AS_MODULE_MODULE).cast::<Ptr>();
        if ffi::as_i_script_module_save_byte_code(script, stream.ptr()) < 0 || !stream.valid {
            return;
        }
        let Source::Output(bytes) = stream.source else {
            return;
        };
        if !bytes.is_empty() {
            let entry = Entry {
                key,
                data: bytes.into(),
            };
            WAVES.lock().unwrap_or_else(|e| e.into_inner()).store(entry);
        }
    }
}

const HEADER: usize = 4 + 512 + 8;
fn compatible(header: &[u8; HEADER], build: &[u8], hash: u64) -> bool {
    header[..4] == 10u32.to_ne_bytes()
        && header[516..] == hash.to_ne_bytes()
        && header[4..516].split(|&c| c == 0).next() == Some(build)
}
/// The Linux build only reads existing disk caches. The wave cache never
/// writes bytecode to the user’s data directory.
pub(super) unsafe fn legacy(module: Ptr, path: Ptr, hash: u64) -> bool {
    unsafe {
        let file = ffi::my_fopen(path, c_text(c"rb"));
        if file.is_null() {
            return false;
        }
        let mut header = [0u8; HEADER];
        let loaded = ffi::fread(header.as_mut_ptr(), HEADER as u64, 1, file) == 1
            && compatible(
                &header,
                crate::text::bytes(ffi::get_full_build_string()),
                hash,
            )
            && load(module, Source::Legacy(file));
        ffi::fclose(file);
        loaded
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn id(n: u64) -> Key {
        Key {
            path: vec![n as u8],
            hash: n,
        }
    }
    #[test]
    fn in_flight_readers_survive_eviction_and_source_changes() {
        let mut cache = Cache::new();
        let mut data: Arc<[u8]> = Arc::from([1, 2, 3, 4]);
        cache.store(Entry {
            key: id(0),
            data: data.clone(),
        });
        let old = cache.read(&id(0)).unwrap();
        data = Arc::from([8, 7]);
        cache.store(Entry {
            key: id(256),
            data: data.clone(),
        });
        assert!(cache.read(&id(0)).is_none());
        assert_eq!(cache.0.len(), 1);
        for i in 1..=4 {
            cache.store(Entry {
                key: id(i),
                data: data.clone(),
            });
        }
        assert!(cache.read(&id(256)).is_none());
        assert_eq!(cache.0.len(), 4);
        assert_eq!(&*old, &[1, 2, 3, 4]);
        std::thread::scope(|scope| {
            for n in 1..=4 {
                let old = old.clone();
                scope.spawn(move || unsafe {
                    let mut input = Stream::new(Source::Cached(old));
                    let mut prefix = [0u8; 4];
                    let p = input.ptr();
                    assert_eq!((input.table.read)(p, prefix.as_mut_ptr(), n), 0);
                    assert_eq!(prefix[n as usize - 1], n as u8);
                    assert_eq!(read(p, prefix.as_mut_ptr(), 5 - n), -1);
                    assert!(!input.valid);
                    assert_eq!(input.offset, n as usize);
                });
            }
        });
    }
    #[test]
    fn encoder_limit_and_partial_disk_header() {
        unsafe {
            let mut data = [4u8, 3, 2, 1];
            let mut output = Stream::new(Source::Output(vec![0; LIMIT - 4]));
            let p = output.ptr();
            assert_eq!(write(p, NULL, 0), 0);
            assert_eq!((output.table.write)(p, data.as_mut_ptr(), 4), 0);
            assert!(output.valid);
            assert_eq!(write(p, data.as_mut_ptr(), 1), -1);
            assert!(!output.valid);
            let Source::Output(result) = output.source else {
                unreachable!()
            };
            assert_eq!(&result[LIMIT - 4..], &data);
        }
        let mut header = [0u8; HEADER];
        header[..4].copy_from_slice(&10u32.to_ne_bytes());
        header[4..8].copy_from_slice(b"test");
        assert!(!compatible(&header, b"test", 117));
        header[516..].copy_from_slice(&117u64.to_ne_bytes());
        assert!(compatible(&header, b"test", 117));
        assert!(!compatible(&header, b"test2", 117));
        header[0] ^= 1;
        assert!(!compatible(&header, b"test", 117));
    }
}
