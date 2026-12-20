//! Hash chains shared with libstdc++ on Linux. A bucket points one
//! link *before* its first entry. Adjacent buckets share this list,
//! so a lookup has to stop at the first change of bucket number.
//! Pointers used as renderer cache keys never become simulation IDs.
use super::{owners::Hash, tree::lookup::bytes};
use crate::{NULL, Ptr};
#[path = "hash/mutation.rs"]
pub(crate) mod mutation;

#[derive(Clone, Copy)]
pub(crate) enum Key {
    Signed,
    Unsigned,
    Byte,
    Word,
    Text,
}

// Match the 64-bit _Hash_bytes specialization behind std::hash<string>.
// Empty, inline, arbitrary binary and allocated strings use the same seed.
pub(super) fn hash_bytes(data: &[u8]) -> usize {
    const MULT: usize = 0xc6a4_a793_5bd1_e995;
    let mut h = 0xc70f_6907 ^ data.len().wrapping_mul(MULT);
    let (words, rest) = data.as_chunks::<8>();
    for &word in words {
        let k = usize::from_le_bytes(word).wrapping_mul(MULT);
        h = (h ^ (k ^ (k >> 47)).wrapping_mul(MULT)).wrapping_mul(MULT);
    }
    if !rest.is_empty() {
        let mut word = [0; 8];
        word[..rest.len()].copy_from_slice(rest);
        h = (h ^ usize::from_le_bytes(word)).wrapping_mul(MULT);
    }
    h = (h ^ (h >> 47)).wrapping_mul(MULT);
    h ^ (h >> 47)
}

#[inline]
unsafe fn next(node: Ptr) -> Ptr {
    unsafe { node.cast::<Ptr>().read() }
}

#[inline]
unsafe fn payload(node: Ptr) -> Ptr {
    unsafe { node.add(size_of::<Ptr>()) }
}

impl Key {
    #[inline]
    pub(crate) unsafe fn code(self, key: Ptr) -> usize {
        unsafe {
            match self {
                Self::Signed => key.cast::<i32>().read() as usize,
                Self::Unsigned => key.cast::<u32>().read() as usize,
                Self::Byte => key.read() as usize,
                Self::Word => key.cast::<usize>().read(),
                Self::Text => hash_bytes(bytes(key)),
            }
        }
    }

    #[inline]
    unsafe fn matches(self, a: Ptr, b: Ptr) -> bool {
        unsafe {
            match self {
                Self::Text => bytes(a) == bytes(b),
                _ => self.code(a) == self.code(b),
            }
        }
    }

    unsafe fn before(self, table: *mut Hash, key: Ptr, bucket: usize) -> Ptr {
        unsafe {
            let mut prev = (*table).buckets.cast::<Ptr>().add(bucket).read();
            while !prev.is_null() {
                let current = next(prev);
                if current.is_null() {
                    break;
                }
                let stored = payload(current);
                if self.code(stored) % (*table).capacity != bucket {
                    break;
                }
                if self.matches(stored, key) {
                    return prev;
                }
                prev = current;
            }
            NULL
        }
    }

    /// Borrow the stored value or pair, invalidated by erasure or destruction.
    pub(crate) unsafe fn pair(self, object: Ptr, key: Ptr) -> Option<Ptr> {
        unsafe {
            let node = self.lookup(object, key);
            (!node.is_null()).then(|| payload(node))
        }
    }

    #[inline]
    pub(crate) unsafe fn lookup(self, object: Ptr, key: Ptr) -> Ptr {
        unsafe {
            let t = object.cast::<Hash>();
            let prev = self.before(t, key, self.code(key) % (*t).capacity);
            if prev.is_null() { NULL } else { next(prev) }
        }
    }
}

/// Borrow each entry until the next mutation. The caller must impose a
/// stable key order before using these for simulation or persistence.
pub(crate) unsafe fn entries(table: Ptr, mut f: impl FnMut(Ptr)) {
    unsafe {
        let mut node = (*table.cast::<Hash>()).next;
        while !node.is_null() {
            f(payload(node));
            node = next(node);
        }
    }
}

pub(crate) unsafe extern "C" fn size(p: Ptr) -> u64 {
    unsafe { (*p.cast::<Hash>()).length as u64 }
}

pub(crate) unsafe extern "C" fn empty(p: Ptr) -> bool {
    unsafe { size(p) == 0 }
}

macro_rules! lookup {
    ($kind:ident, $find:ident, $count:ident) => {
        pub(crate) unsafe extern "C" fn $find(dst: Ptr, p: Ptr, k: Ptr) {
            unsafe { dst.cast::<Ptr>().write(Key::$kind.lookup(p, k)) }
        }
        pub(crate) unsafe extern "C" fn $count(p: Ptr, k: Ptr) -> u64 {
            unsafe { (!Key::$kind.lookup(p, k).is_null()) as u64 }
        }
    };
}
lookup!(Signed, find_signed, count_signed);
lookup!(Unsigned, find_unsigned, count_unsigned);
lookup!(Byte, find_byte, count_byte);
lookup!(Word, find_word, count_word);
lookup!(Text, find_text, count_text);
