//! Collection lifetime operations at the Linux libstdc++ ABI.
//!
//! Every owner must be initialized in its final storage. List and tree
//! sentinels and the single inline hash bucket point into the owner itself.
//! Only a vector can transfer its backing allocation by moving three words.
//! Clear and free apply only to standard-alignment vectors whose elements
//! need no destruction. The game ABI checks those instantiations at build time.
use crate::{NULL, Ptr};
use lichenthrope_storage::release as sized_delete;

// Like ScriptText, this three-word header can be embedded in a value on
// AngelScript's 32-bit stack. The allocation it points to is still aligned
// for its elements. Only the header needs to work at a four-byte offset.
#[repr(C, packed(4))]
pub(super) struct Vector {
    pub(super) begin: Ptr,
    pub(super) end: Ptr,
    pub(super) limit: Ptr,
}

#[repr(C)]
pub(super) struct List {
    pub(super) next: Ptr,
    pub(super) previous: Ptr,
    pub(super) length: usize,
}

#[repr(C)]
pub(super) struct Hash {
    pub(super) buckets: Ptr,
    pub(super) capacity: usize,
    pub(super) next: Ptr,
    pub(super) length: usize,
    pub(super) factor: f32,
    pub(super) padding: u32,
    pub(super) resize_at: usize,
    pub(super) bucket: Ptr,
}

const _: () = {
    assert!(std::mem::size_of::<Vector>() == 24);
    assert!(std::mem::align_of::<Vector>() == 4);
    assert!(std::mem::size_of::<List>() == 24);
    assert!(std::mem::size_of::<Hash>() == 56);
    assert!(std::mem::offset_of!(Hash, bucket) == 48);
};

#[inline]
pub(crate) unsafe extern "C" fn vector(dst: Ptr) {
    unsafe {
        dst.cast::<Vector>().write(Vector {
            begin: NULL,
            end: NULL,
            limit: NULL,
        })
    }
}

#[inline]
pub(crate) unsafe fn take(dst: Ptr, src: Ptr) {
    unsafe {
        dst.cast::<Vector>().write(src.cast::<Vector>().read());
        vector(src);
    }
}

#[inline]
pub(crate) unsafe fn clear(object: Ptr) {
    unsafe {
        let range = object.cast::<Vector>();
        (*range).end = (*range).begin;
    }
}

#[inline]
pub(crate) unsafe extern "C" fn free(object: Ptr) {
    unsafe {
        let range = object.cast::<Vector>().read();
        if !range.begin.is_null() {
            // Capacity is in bytes here, independent of the live length.
            sized_delete(range.begin, range.limit.offset_from_unsigned(range.begin));
        }
    }
}

#[inline]
pub(crate) unsafe extern "C" fn list(dst: Ptr) {
    unsafe {
        dst.cast::<List>().write(List {
            next: dst,
            previous: dst,
            length: 0,
        })
    }
}

/// libstdc++ embeds a red header node after the comparator. Its parent
/// points at the root. Its children point at the minimum and maximum.
#[inline]
pub(crate) unsafe extern "C" fn tree(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 48);
        let header = dst.add(8);
        dst.add(24).cast::<Ptr>().write(header);
        dst.add(32).cast::<Ptr>().write(header);
    }
}

#[inline]
pub(crate) unsafe extern "C" fn chain(dst: Ptr) {
    unsafe {
        let table = dst.cast::<Hash>();
        table.write(Hash {
            buckets: (&raw mut (*table).bucket).cast(),
            capacity: 1,
            next: NULL,
            length: 0,
            factor: 1.0,
            padding: 0,
            resize_at: 0,
            bucket: NULL,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::MaybeUninit;

    #[test]
    fn moving_a_vector_leaves_one_owner_and_clearing_keeps_capacity() {
        let mut data = [1i32, 2, 3];
        let base = data.as_mut_ptr().cast::<u8>();
        let mut source = Vector {
            begin: base,
            end: base.wrapping_add(8),
            limit: base.wrapping_add(12),
        };
        let mut target = MaybeUninit::<Vector>::uninit();
        unsafe {
            take(target.as_mut_ptr().cast(), (&raw mut source).cast());
            assert!(source.begin.is_null() && source.end.is_null() && source.limit.is_null());
            let mut target = target.assume_init();
            assert_eq!({ target.end }, base.add(8));
            clear((&raw mut target).cast());
            assert_eq!({ target.begin }, base);
            assert_eq!({ target.end }, base);
            assert_eq!({ target.limit }, base.add(12));
        }
    }

    #[test]
    fn empty_collections_are_initialized_in_place() {
        use crate::view::{iter, tree as ordered};
        let mut buffer = [u64::MAX; 7];
        let object = buffer.as_mut_ptr().cast::<u8>();
        let mut cursors = [NULL; 2];
        let start = cursors.as_mut_ptr().cast::<u8>();
        let end = start.wrapping_add(8);
        unsafe {
            list(object);
            iter::list_begin(start, object);
            iter::list_end(end, object);
            assert!(iter::equal(start, end));
            assert_eq!((*object.cast::<List>()).previous, object);
            assert_eq!((*object.cast::<List>()).length, 0);
            tree(object);
            ordered::begin(start, object);
            ordered::end(end, object);
            assert!(iter::equal(start, end));
            assert!(ordered::empty(object));
            chain(object);
            let hash = object.cast::<Hash>();
            assert_eq!((*hash).buckets, object.add(48));
            assert_eq!((*hash).capacity, 1);
            assert!((*hash).bucket.is_null());
            iter::chain_begin(start, object);
            iter::chain_end(end, object);
            assert!(iter::equal(start, end));
        }
    }
}
