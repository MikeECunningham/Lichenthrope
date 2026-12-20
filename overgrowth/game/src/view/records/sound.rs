//! The audio thread keeps the active loader alive when a queued segment
//! is promoted. Deferring its release until playback has stopped is
//! important when a transition and a decoder share the same counter.
use crate::{
    Ptr, text,
    view::{counted, element::Ops, handles::soundtrack, tree::mutation::Ops as Map},
};

pub(crate) const CURSORS: Map = Map::owned(72, 32, make_cursor, text::destroy);

unsafe extern "C" fn make_cursor(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, key);
        dst.add(32).cast::<i64>().write(0);
    }
}

// PlayedSegment has a destructor. Both rvalue and lvalue insertion copy
// the reference. Assignment must preserve the existing vtable.
pub(crate) const SEGMENTS: Ops = Ops {
    relocation: 1,
    destroy: Some(drop_segment),
    copy: Some(copy_segment),
    take: Some(copy_segment),
    ..Ops::plain(328)
};
pub(crate) const SONGS: Ops = Ops {
    relocation: 1,
    destroy: Some(soundtrack::destroy),
    copy: Some(counted::copy),
    take: Some(counted::copy),
    ..Ops::plain(16)
};
const LOADER: usize = 16;
const SEGMENT: usize = 32;
const PATH_AND_FLAGS: usize = 288 + 2;

unsafe extern "C" fn copy_segment(to: Ptr, from: Ptr) {
    unsafe {
        to.copy_from_nonoverlapping(from, LOADER);
        counted::copy(to.add(LOADER), from.add(LOADER));
        to.add(SEGMENT)
            .copy_from_nonoverlapping(from.add(SEGMENT), PATH_AND_FLAGS);
    }
}
unsafe extern "C" fn drop_segment(segment: Ptr) {
    unsafe {
        soundtrack::destroy(segment.add(LOADER));
    }
}
pub(crate) unsafe extern "C" fn assign(to: Ptr, from: Ptr) -> Ptr {
    if to != from {
        unsafe {
            to.add(8).copy_from_nonoverlapping(from.add(8), 8);
            soundtrack::assign(to.add(LOADER), from.add(LOADER));
            to.add(SEGMENT)
                .copy_from_nonoverlapping(from.add(SEGMENT), PATH_AND_FLAGS);
        }
    }
    to
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn segment_queue_and_playback_hold_references_independently() {
        let (mut a, mut b, mut c) = ([1u64; 41], [0u64; 41], [3u64; 41]);
        let [x, y, z] = [&mut a, &mut b, &mut c].map(|m| m.as_mut_ptr().cast::<u8>());
        unsafe {
            counted::adopt(x.add(LOADER), std::ptr::null_mut());
            counted::adopt(z.add(LOADER), std::ptr::null_mut());
            copy_segment(y, x);
            assert_eq!(counted::count(x.add(LOADER)), 2);
            assign(z, y);
            assign(z, z);
            assert_eq!(counted::count(x.add(LOADER)), 3);
            assert_eq!(c[0], 3);
            assert_eq!(c[1], 1);
            assert_eq!(&c[4..40], &a[4..40]);
            assert_eq!(c[40] & 0xffff, 1);
            drop_segment(y);
            drop_segment(x);
            assert_eq!(counted::count(z.add(LOADER)), 1);
            drop_segment(z);
        }
    }
}
