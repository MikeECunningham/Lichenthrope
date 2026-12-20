//! Render-only shop state. Every local seat owns its focus and input
//! latches. Panels may move when switching between columns and tabs.
use crate::{
    Ptr,
    view::{
        element::Ops,
        nodes::{
            Array, Byte, DefaultBits, Entries, Field, Int, Pair, Plain, Text, Two, Unassigned,
            Word, elements, record,
        },
    },
};

#[repr(transparent)]
struct Fade(f64);
impl Field for Fade {
    const DROP: bool = false;
    unsafe fn init(p: Ptr) {
        unsafe { p.cast::<f64>().write(0.4) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { Word::copy(p, src) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { Word::take(p, src) }
    }
    unsafe fn release(_: Ptr) {}
}
type Mouse = DefaultBits<{ (-10000.0f32).to_bits() }>;
record!(Wallet,104,{
    seen:Byte,balances:Plain<[u64;6]>,commit:Int,started:Word,duration:Fade,strength:Word,
    world_remaining:Word,encounter_expected:Word,
});
record!(Seat,304,{
    wallet:Wallet,shopping:Byte,dropdown:Byte,page:Int,target:Unassigned,
    focus:Text,notice:Text,menu:Text,notice_until:Word,purchase_until:Word,
    serial:Int,scroll:Two,drag_column:Unassigned,drag_offset:Int,
    old_dx:Int,old_dy:Int,stick_latched:Byte,next_move:Word,buttons:Plain<[u8;5]>,
    generation:Int,key_masks:Int,pad:Int,previous_mouse:Pair<Mouse,Mouse>,
});
type Rect = Plain<[u32; 4]>;
record!(Button,184,{
    id:Text,title:Text,detail:Text,badge:Text,action:Int,area:Rect,active:crate::view::nodes::On,in_list:Byte,
    target:Unassigned,rarity:Int,material:Int,column:Int,unaffordable:Byte,owned:Int,total:Int,
});
record!(Panel,232,{
    bounds:Rect,wallet:Rect,heading:Rect,note:Rect,stats:Rect,lists:Plain<[u32;8]>,
    totals:Two,scale:Int,columns:Byte,compact:Byte,buttons:Entries<Button>,
    sections:Array<16>,empty:Text,empty_bounds:Rect,empty_size:Int,
});
const _: () = {
    use std::mem::offset_of;
    assert!(offset_of!(Wallet, duration) == 72 && offset_of!(Seat, focus) == 120);
    assert!(offset_of!(Seat, drag_column) == 244 && offset_of!(Seat, previous_mouse) == 292);
    assert!(offset_of!(Button, total) == 176 && offset_of!(Panel, buttons) == 128);
};

pub(crate) const BUTTONS: Ops = elements::<Button>();
pub(crate) const SECTIONS: Ops = Ops::plain(16);
pub(crate) const EDGES: Ops = Ops::plain(8);
pub(crate) unsafe extern "C" fn transfer(dst: Ptr, src: Ptr) {
    unsafe { Panel::take(dst, src) }
}
pub(crate) unsafe extern "C" fn destroy(panel: Ptr) {
    unsafe { Panel::release(panel) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_focus_starts_without_a_target_mouse_or_active_column() {
        let mut words = [0u64; 38];
        let p = words.as_mut_ptr().cast::<u8>();
        unsafe {
            Seat::init(p);
            assert_eq!(p.add(72).cast::<f64>().read(), 0.4);
            assert_eq!(p.add(112).cast::<u32>().read(), u32::MAX);
            assert_eq!(p.add(244).cast::<i32>().read(), -1);
            assert_eq!(p.add(292).cast::<[f32; 2]>().read(), [-10000., -10000.]);
            Seat::release(p);
        }
    }
}
