// SPDX-License-Identifier: Apache-2.0
//! Immutable bytecode for repeated loads in the same process. The first
//! successful decode records *unrelocated* instruction words. Private VMs
//! still resolve every address, type, call and stack offset themselves.
//! There are no host pointers and no new on-disk format.
use std::{ptr, sync::OnceLock};

const MAX_WORDS: usize = 2 * 1024 * 1024;
const MAX_FUNCTIONS: usize = 16384;

struct Block {
    start: usize,
    end: usize,
    first: usize,
    last: usize,
}

#[derive(Default)]
struct Instructions {
    blocks: Vec<Block>,
    words: Vec<u32>,
}

pub struct Image {
    bytes: Box<[u8]>,
    decoded: OnceLock<Instructions>,
}

impl Image {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self {
            bytes: bytes.into(),
            decoded: OnceLock::new(),
        }
    }

    /// Supply an asIBinaryStream for exactly one synchronous module load.
    /// Nested loads and concurrent readers have independent cursors. No lock
    /// is held during linking or script initialization.
    pub fn load(&self, cache: bool, load: impl FnOnce(*mut u8) -> i32) -> bool {
        let decoded = cache.then(|| self.decoded.get()).flatten();
        let mut reader = Reader {
            methods: &METHODS,
            bytes: &self.bytes,
            valid: true,
            offset: 0,
            next: 0,
            decoded,
            pending: (cache && decoded.is_none()).then(Instructions::default),
        };
        let ok = load(ptr::from_mut(&mut reader).cast()) >= 0 && reader.valid;
        if ok
            && let Some(blocks) = reader.pending
            && !blocks.blocks.is_empty()
        {
            let _ = self.decoded.set(blocks);
        }
        ok
    }

    pub fn decoded_functions(&self) -> usize {
        self.decoded.get().map_or(0, |d| d.blocks.len())
    }
}

type Transfer = unsafe extern "C" fn(*mut u8, *mut u8, u32) -> i32;
#[repr(C)]
struct Methods {
    read: Transfer,
    write: Transfer,
}
static METHODS: Methods = Methods {
    read,
    write: reject,
};
#[repr(C)]
struct Reader<'a> {
    methods: &'static Methods,
    bytes: &'a [u8],
    valid: bool,
    offset: usize,
    next: usize,
    decoded: Option<&'a Instructions>,
    pending: Option<Instructions>,
}

unsafe extern "C" fn reject(_: *mut u8, _: *mut u8, _: u32) -> i32 {
    -1
}

unsafe extern "C" fn read(stream: *mut u8, dst: *mut u8, len: u32) -> i32 {
    // SAFETY: the VM calls this method on our reader during Image::load.
    let reader = unsafe { &mut *stream.cast::<Reader>() };
    if len == 0 {
        return 0;
    }
    if !reader.valid || dst.is_null() || len as usize > reader.bytes.len() - reader.offset {
        reader.valid = false;
        return -1;
    }
    let prev = reader.offset;
    reader.offset += len as usize;
    unsafe {
        ptr::copy_nonoverlapping(reader.bytes[prev..].as_ptr(), dst, len as usize);
    }
    0
}

// SAFETY: asCReader passes a live asIBinaryStream, exclusively during a
// synchronous load. Inspect only its public method table before casting.
// In particular, file streams and SDK-provided streams always fall through.
unsafe fn ours<'a>(stream: *mut u8) -> Option<&'a mut Reader<'a>> {
    if ptr::eq(unsafe { stream.cast::<*const Methods>().read() }, &METHODS) {
        Some(unsafe { &mut *stream.cast::<Reader>() })
    } else {
        None
    }
}

pub(super) unsafe fn reuse(
    stream: *mut u8,
    copy: impl FnOnce(&[u32]) -> bool,
) -> Option<(u32, bool)> {
    let reader = unsafe { ours(stream)? };
    let instructions = reader.decoded?;
    let span = instructions.blocks.get(reader.next)?;
    if reader.offset != span.start || !reader.valid {
        return None;
    }
    reader.offset = span.end;
    reader.next += 1;
    let words = &instructions.words[span.first..span.last];
    Some(((span.end - span.start) as u32, copy(words)))
}

pub(super) unsafe fn remember(stream: *mut u8, count: u32, words: &[u32]) {
    let Some(reader) = (unsafe { ours(stream) }) else {
        return;
    };
    let Some(dst) = &mut reader.pending else {
        return;
    };
    if dst.blocks.len() >= MAX_FUNCTIONS
        || words.len() > MAX_WORDS - dst.words.len()
        || count as usize > reader.offset
        || !reader.valid
    {
        reader.pending = None;
        return;
    }
    let first = dst.words.len();
    dst.words.extend_from_slice(words);
    dst.blocks.push(Block {
        start: reader.offset - count as usize,
        end: reader.offset,
        first,
        last: dst.words.len(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_cursors_skip_only_exact_blocks_after_success() {
        let image = Image::new(vec![1, 2, 3, 4, 5]);
        for result in [-1, 0] {
            assert_eq!(image.decoded_functions(), 0);
            assert_eq!(
                image.load(true, |s| unsafe {
                    let mut bytes = [0; 4];
                    assert_eq!(read(s, bytes.as_mut_ptr(), 4), 0);
                    remember(s, 3, &[0xabc, 0xdef]);
                    result
                }),
                result == 0
            );
        }
        assert_eq!(image.decoded_functions(), 1);
        std::thread::scope(|scope| {
            for use_cache in [true, false, true, true] {
                let image = &image;
                scope.spawn(move || {
                    assert!(image.load(use_cache, |s| unsafe {
                        let mut byte = 0;
                        assert_eq!(reuse(s, |_| panic!()), None);
                        assert_eq!(read(s, &mut byte, 1), 0);
                        assert_eq!(byte, 1);
                        let hit = reuse(s, |code| code == [0xabc, 0xdef]);
                        assert_eq!(hit, use_cache.then_some((3, true)));
                        assert_eq!(read(s, &mut byte, 1), 0);
                        assert_eq!(byte, if use_cache { 5 } else { 2 });
                        0
                    }))
                });
            }
        });
    }

    #[test]
    fn rejects_short_reads_and_oversize_hints() {
        let image = Image::new(vec![5]);
        assert!(!image.load(true, |s| unsafe {
            assert_eq!(read(s, [0; 2].as_mut_ptr(), 2), -1);
            0
        }));
        assert!(image.load(true, |s| unsafe {
            remember(s, 2, &[1, 2]);
            0
        }));
        assert_eq!(image.decoded_functions(), 0);
    }
}
