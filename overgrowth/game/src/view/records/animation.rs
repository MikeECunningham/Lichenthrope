//! Layers own their fading tracks. A reader copies both the time-sorted events
//! and its queue of already-triggered events even on a move. Stealing that
//! queue on erase changes the next callback seen by the script.
use super::geometry::EVENTS;
use crate::{
    Ptr,
    asset::assetref::Animation,
    blend::channels,
    graphics::animationreader::{
        animation_reader_assign as assign,
        initialize_animation_reader_animation_reader as initialize,
    },
    text,
    view::{
        element::Ops,
        nodes::{Byte, Entries, Field, Int, Ordered, Pair, Text, elements, record},
    },
};

#[repr(transparent)]
pub(crate) struct Reader([u64; 29]);
impl Field for Reader {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { initialize(p) }
    }
    unsafe fn copy(dst: Ptr, src: Ptr) {
        unsafe {
            initialize(dst);
            assign(dst, src);
        }
    }
    unsafe fn take(dst: Ptr, src: Ptr) {
        unsafe { Self::copy(dst, src) }
    }
    unsafe fn release(p: Ptr) {
        unsafe {
            text::destroy(p.add(184));
            EVENTS.deque_release(p.add(72));
            channels::EVENTS.free(p.add(40));
            Animation::release(p.add(16));
            Animation::release(p);
        }
    }
}

record!(Fade,296,{reader:Reader,opacity:Int,weights:Ordered<Text,Int>,rate:Int,overshoot:Byte});
record!(Layer,280,{fades:Entries<Fade>,reader:Reader,fade:Int,opacity:Int,multiplier:Int,rate:Int,fading:Byte,id:Int});

unsafe extern "C" fn shift_fade(dst: Ptr, src: Ptr) {
    if dst == src {
        return;
    }
    unsafe {
        assign(dst, src);
        dst.add(232).copy_from_nonoverlapping(src.add(232), 4);
        Pair::<Text, Int>::ACCESS.move_assign(dst.add(240), src.add(240));
        dst.add(288).copy_from_nonoverlapping(src.add(288), 5);
    }
}

unsafe extern "C" fn shift_layer(dst: Ptr, src: Ptr) {
    if dst == src {
        return;
    }
    unsafe {
        Entries::<Fade>::release(dst);
        Entries::<Fade>::take(dst, src);
        assign(dst.add(24), src.add(24));
        dst.add(256).copy_from_nonoverlapping(src.add(256), 24);
    }
}

// Vector growth uses the copy constructor. Erasing an element instead
// move-assigns its successors into the live slots left behind.
pub(crate) const FADES: Ops = Ops {
    relocation: 1,
    shift: Some(shift_fade),
    ..elements::<Fade>()
};
pub(crate) const LAYERS: Ops = Ops {
    relocation: 1,
    shift: Some(shift_layer),
    ..elements::<Layer>()
};

// Keyframes combine variable-length IK paths with a packed flag vector.
// Copy growth preserves the source until every track is constructed.
use super::{geometry::Event, online::Identity};
use crate::view::{
    nodes::{Array, Plain, Point},
    vector::bits,
};
#[repr(transparent)]
pub(crate) struct Flags([u64; 5]);
impl Field for Flags {
    const DROP: bool = true;
    unsafe fn init(dst: Ptr) {
        unsafe { dst.write_bytes(0, 40) }
    }
    unsafe fn copy(dst: Ptr, src: Ptr) {
        unsafe { bits::copy_into(dst, src) }
    }
    unsafe fn take(dst: Ptr, src: Ptr) {
        unsafe {
            dst.copy_from_nonoverlapping(src, 40);
            Self::init(src);
        }
    }
    unsafe fn release(dst: Ptr) {
        unsafe { bits::free(dst) }
    }
}

record!(Chain,56,{bones:Array<4>,name:Text});
record!(Weight,40,{weight:Int,name:Text});
record!(Keyframe,376,{
    bones:Array<28>, inverse:Array<28>, enabled:Flags, weights:Array<4>,
    weapons:Array<28>,relatives:Array<4>,fractions:Array<4>,
    chains:Entries<Chain>,shapes:Entries<Weight>,states:Entries<Weight>,
    mobile:Byte, transform:Identity,offset:Point,rotation:Int, events:Entries<Event>,time:Int
});
pub(crate) const KEYFRAMES: Ops = Ops {
    relocation: 1,
    ..elements::<Keyframe>()
};

// A target can own further targets, each carrying four independent levels
// of detail. Vertices and UV flags are bytes here, not packed bits.
record!(Indices,96,{a:Array<4>,b:Array<4>,c:Array<4>,d:Array<4>});
record!(Changes,96,{a:Array<1>,b:Array<1>,c:Array<1>,d:Array<1>});
record!(Morph,496,{
    name:Text,models:Plain<[i32;4]>,copies:Plain<[u8;4]>,weights:Plain<[u32;8]>,
    checksum:Plain<u16>,verts:Indices,changed:Changes,uvs:Indices,uv_changed:Changes,
    children:Entries<Morph>
});
pub(crate) const MORPHS: Ops = elements::<Morph>();
pub(crate) unsafe extern "C" fn drop_morph_target(dst: Ptr) {
    unsafe { Morph::release(dst) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn growing_keyframes_keeps_packed_ik_and_nested_events() {
        let mut header = [0u64; 3];
        let list: Ptr = header.as_mut_ptr().cast();
        unsafe {
            KEYFRAMES.resize(list, 1);
            let first = KEYFRAMES.at(list, 0);
            for i in 0..137 {
                bits::push(first.add(48), i % 7 == 0);
            }
            assert_eq!(*first.add(260).cast::<f32>(), 1.0);
            assert_eq!(*first.add(320).cast::<f32>(), 1.0);
            EVENTS.resize(first.add(344), 2);
            let name = EVENTS.at(first.add(344), 1).add(8);
            text::assign_c(name, c"second long event label".as_ptr().cast_mut().cast());
            KEYFRAMES.reserve(list, 8);
            let moved = KEYFRAMES.at(list, 0);
            assert_ne!(first, moved);
            for i in 0..137 {
                assert_eq!(bits::value(moved.add(48), i), i % 7 == 0);
            }
            assert_eq!(
                text::bytes(EVENTS.at(moved.add(344), 1).add(8)),
                b"second long event label"
            );
            KEYFRAMES.free(list);
        }
    }
    #[test]
    fn each_morph_owns_its_nested_targets_and_all_four_lods() {
        let mut owner = [0u64; 62];
        let src: Ptr = owner.as_mut_ptr().cast();
        let mut copy = [0u64; 62];
        let dst: Ptr = copy.as_mut_ptr().cast();
        unsafe {
            Morph::init(src);
            MORPHS.resize(src.add(472), 2);
            let last = MORPHS.at(src.add(472), 1);
            text::assign_c(last, c"ears".as_ptr().cast_mut().cast());
            let mut index = 1234i32;
            Ops::plain(4).push(last.add(280 + 3 * 24), (&raw mut index).cast());
            Morph::copy(dst, src);
            drop_morph_target(src);
            let child = MORPHS.at(dst.add(472), 1);
            assert_eq!(text::bytes(child), b"ears");
            assert_eq!(
                *Ops::plain(4).at(child.add(280 + 3 * 24), 0).cast::<i32>(),
                1234
            );
            drop_morph_target(dst);
        }
    }
}
