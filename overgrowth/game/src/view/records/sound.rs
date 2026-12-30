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
    ..Ops::plain(size_of::<Segment>() as _)
};
pub(crate) const SONGS: Ops = Ops {
    relocation: 1,
    destroy: Some(soundtrack::destroy),
    copy: Some(counted::copy),
    take: Some(counted::copy),
    ..Ops::plain(16)
};
// The leading pair belongs to PlayedInterface. The remaining 288 bytes
// of track metadata and two flags may contain uninitialized padding.
use crate::sound::loader::Decoder;
use std::mem::MaybeUninit;

#[repr(C)]
#[derive(Clone)]
struct Segment {
    table: *const (),
    owner: Ptr,
    decoder: Decoder,
    track: [MaybeUninit<u8>; 290],
}
const _: () = {
    assert!(size_of::<Segment>() == 328);
    assert!(std::mem::offset_of!(Segment, decoder) == 16);
    assert!(std::mem::offset_of!(Segment, track) == 32);
};

unsafe extern "C" fn copy_segment(to: Ptr, from: Ptr) {
    unsafe {
        to.cast::<Segment>()
            .write((*from.cast::<Segment>()).clone())
    }
}
unsafe extern "C" fn drop_segment(segment: Ptr) {
    unsafe { segment.cast::<Segment>().drop_in_place() }
}
pub(crate) unsafe extern "C" fn assign(to: Ptr, from: Ptr) -> Ptr {
    if to != from {
        unsafe {
            let source = &*from.cast::<Segment>();
            let target = &mut *to.cast::<Segment>();
            target.owner = source.owner;
            target.decoder.clone_from(&source.decoder);
            target.track = source.track;
        }
    }
    to
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn segment_assignment_preserves_the_interface_and_promotes_the_decoder() {
        let mut from = Segment {
            table: std::ptr::null(),
            owner: std::ptr::dangling_mut::<u8>(),
            decoder: Decoder::Failed,
            track: [MaybeUninit::new(1); 290],
        };
        let table = std::ptr::dangling();
        let mut to = Segment {
            table,
            owner: std::ptr::null_mut(),
            decoder: Decoder::Silent,
            track: [MaybeUninit::uninit(); 290],
        };
        let mut copy = MaybeUninit::<Segment>::uninit();
        let queued = copy.as_mut_ptr().cast();
        let active = (&raw mut to).cast();
        unsafe {
            copy_segment(queued, (&raw mut from).cast());
            assign(active, queued);
            assign(active, active);
            drop_segment(queued);
        }
        assert_eq!(to.table, table);
        assert_eq!(to.owner, from.owner);
        assert!(matches!(to.decoder, Decoder::Failed));
        assert!(to.track.iter().all(|v| unsafe { v.assume_init() } == 1));
    }
}
