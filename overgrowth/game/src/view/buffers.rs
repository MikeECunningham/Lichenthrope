//! Byte, word and reference arrays at the host boundary. No slice stays
//! borrowed across a resize. These same operations run in the native
//! comparison fixtures, including the SDK's destruction of Rust-built data.
use super::{owners, vector::Ops};
use crate::{NULL, Ptr};

const BYTES: Ops = Ops::plain(1);
#[cfg(not(lich_client))]
const INTS: Ops = Ops::plain(4);

#[cfg(not(lich_client))]
#[repr(C)]
struct Span {
    data: Ptr,
    len: usize,
}

unsafe fn start(owner: Ptr) -> Ptr {
    unsafe { owner.cast::<Ptr>().read() }
}

#[cfg(not(lich_client))]
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_std_count(strings: Ptr) -> usize {
    unsafe { Ops::plain(32).len(strings) }
}

#[cfg(not(lich_client))]
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_std_at(strings: Ptr, index: usize) -> Ptr {
    unsafe { Ops::plain(32).at(strings, index as u64) }
}

#[cfg(not(lich_client))]
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_std_names(names: Ptr, pairs: bool, index: usize) -> Ptr {
    let elements = Ops::plain(if pairs {
        2 * size_of::<Ptr>()
    } else {
        size_of::<Ptr>()
    });
    unsafe {
        if index >= elements.len(names) {
            return NULL;
        }
        elements.at(names, index as u64).cast::<Ptr>().read()
    }
}

/// A record may contain uninitialized padding. Never turn an arbitrary
/// byte range into a slice to copy it. Keep both the cursor and the
/// destination intact on short reads or arithmetic overflow.
#[inline]
pub(crate) unsafe fn read_at(dst: Ptr, size: u64, count: u64, v: Ptr, cursor: Ptr) {
    unsafe {
        let Ok(at) = usize::try_from(cursor.cast::<i32>().read_unaligned()) else {
            return;
        };
        let Some(n) = count
            .checked_mul(size)
            .and_then(|x| usize::try_from(x).ok())
        else {
            return;
        };
        let Some(end) = at
            .checked_add(n)
            .filter(|&end| end <= i32::MAX as usize && end <= BYTES.len(v))
        else {
            return;
        };
        if n != 0 {
            if dst.is_null() {
                return;
            }
            std::ptr::copy(start(v).add(at), dst, n);
        }
        cursor.cast::<i32>().write_unaligned(end as i32);
    }
}

#[inline]
pub(crate) unsafe fn read_first(dst: Ptr, size: u64, count: u64, v: Ptr) {
    let mut at = 0i32;
    unsafe { read_at(dst, size, count, v, (&raw mut at).cast()) }
}

/// Append bytes while allowing the source to be inside the old vector.
/// Rebase such a source after growth. A partial internal range is invalid.
#[inline]
pub(crate) unsafe fn store(data: Ptr, size: u64, count: u64, v: Ptr) {
    let Some(len) = count
        .checked_mul(size)
        .and_then(|x| usize::try_from(x).ok())
    else {
        return;
    };
    if len == 0 || data.is_null() || len > i32::MAX as usize {
        return;
    }
    unsafe {
        let old = BYTES.len(v);
        let offset = data.addr().wrapping_sub(start(v).addr());
        if offset < old && len > old - offset {
            return;
        }
        let total = old.saturating_add(len);
        if total > i32::MAX as usize || !BYTES.try_resize(v, total as u64) {
            return;
        }
        let base = start(v);
        let src = if offset < old { base.add(offset) } else { data };
        std::ptr::copy_nonoverlapping(src, base.add(old), len);
    }
}

#[cfg(test)]
#[test]
fn append_rebases_source_and_short_reads_leave_cursor_unchanged() {
    let mut owner = [NULL; 3];
    let v = owner.as_mut_ptr().cast();
    let mut word = 0x01020304u32;
    let out = (&raw mut word).cast();
    let mut at = 1i32;
    let cursor = (&raw mut at).cast();
    unsafe {
        store(out, 4, 1, v);
        for _ in 0..5 {
            store(start(v), BYTES.len(v) as u64, 1, v);
        }
        assert_eq!(BYTES.len(v), 128);
        word = 37;
        read_at(out, u64::MAX, 3, v, cursor);
        read_at(out, 128, 1, v, cursor);
        assert_eq!(at, 1);
        assert_eq!(word, 37);
        at = -1;
        read_at(out, 4, 1, v, cursor);
        assert_eq!(at, -1);
        at = 124;
        read_at(out, 4, 1, v, cursor);
        assert_eq!(at, 128);
        assert_eq!(word, 0x01020304);
        BYTES.free(v);
    }
}

#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_std_ints(v: Ptr) -> Span {
    unsafe {
        Span {
            data: start(v),
            len: INTS.len(v),
        }
    }
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn lich_std_int_result(out: Ptr, data: Ptr, count: usize) {
    unsafe {
        if count == 0 {
            owners::vector(out);
        } else {
            INTS.init_range(out, data, data.add(count * size_of::<i32>()));
        }
    }
}
// The receiving actor may keep the engine vector after dispatch. Preserve its
// three-word layout. Rust owns the memory until the receiver explicitly
// transfers it. There are no element destructors for bytes or packed IDs.
#[repr(C, align(8))]
pub(crate) struct WireArray<const KIND: i32>(owners::Vector);

impl<const KIND: i32> Default for WireArray<KIND> {
    fn default() -> Self {
        const { assert!(matches!(KIND, 0..=2)) }
        Self(owners::Vector {
            begin: NULL,
            end: NULL,
            limit: NULL,
        })
    }
}
impl<const KIND: i32> WireArray<KIND> {
    pub(crate) fn data(&self) -> &[u8] {
        let bytes = self.0.end.addr() - self.0.begin.addr();
        if bytes == 0 {
            return &[];
        }
        // SAFETY: put() only copies initialized bytes. Engine producers supply
        // live byte or integer vectors. A shared borrow excludes mutation.
        unsafe { std::slice::from_raw_parts(self.0.begin, bytes) }
    }
    pub(crate) fn put(&mut self, src: &[u8]) {
        // Kind 0 carries bytecode. Kinds 1 and 2 store complete 32-bit words.
        assert!(KIND == 0 || src.len().is_multiple_of(4));
        unsafe { super::vector::assign_copy::<1, u8>(std::ptr::from_mut(self).cast(), src) }
    }
}
impl<const KIND: i32> Drop for WireArray<KIND> {
    fn drop(&mut self) {
        // The vector allocator uses byte sizes for all three payload kinds.
        unsafe { BYTES.free(std::ptr::from_mut(self).cast()) }
    }
}
