//! Lifetime and virtual methods shared by menu behavior families.
//! The base owns one tracker entry. On destruction the leaf releases
//! any resources it owns before the base unregisters that entry.
use super::{factory, im_behaviors::*, message, style};
use crate::{Ptr, text, view::Components as V};

unsafe extern "C" fn accept(_: Ptr, _: Ptr, _: u64, _: V<2>, _: Ptr) -> bool {
    true
}
unsafe extern "C" fn ignore(_: Ptr, _: Ptr, _: u64, _: V<2>, _: Ptr) {}
unsafe extern "C" fn cleanup(_: Ptr, _: Ptr) {}

macro_rules! family {
    ($name:ident,$id:literal,$tag:expr,$offset:literal,$($callback:ident),+) => {
        pub(super) mod $name {
            use super::*;
            crate::class::root_class!($id; $($callback,)+ copy,complete,delete);
            pub(in crate::gui::imui) unsafe fn init(p:Ptr){
                unsafe{
                    p.write_bytes(0,16);
                    p.cast::<*const ()>().write(VIRTUALS);
                    p.add($offset).cast::<i32>().write(1);
                    message::track($tag,true);
                }
            }
            unsafe extern "C" fn copy(_:Ptr)->Ptr{
                unsafe{let p=style::allocate(16); init(p); p}
            }
            pub(super) unsafe extern "C" fn complete(p:Ptr){
                unsafe{
                    p.cast::<*const ()>().write(VIRTUALS);
                    message::track($tag,false);
                }
            }
            unsafe extern "C" fn delete(p:Ptr) {
                unsafe{complete(p);style::delete(p,16)}
            }
        }
    };
}

family!(
    update,
    "16IMUpdateBehavior",
    c"UpdateBehavior",
    12,
    accept,
    accept,
    cleanup
);
family!(
    over,
    "19IMMouseOverBehavior",
    c"MouseOverBehavior",
    8,
    ignore,
    ignore,
    accept,
    cleanup
);
family!(
    click,
    "20IMMouseClickBehavior",
    c"MouseClickBehavior",
    8,
    accept,
    accept,
    accept,
    cleanup
);

unsafe fn duplicate(p: Ptr) -> Ptr {
    if p.is_null() {
        p
    } else {
        unsafe { message::duplicate(p) }
    }
}
unsafe fn release_message(p: Ptr) {
    if !p.is_null() {
        unsafe { message::release_message(p) }
    }
}

macro_rules! leaf {
    ($class:literal, $parent:literal, $family:ident, $width:literal,
        $destroy:ident $release:block, $($slot:ident),+ $(,)?)=>{
        crate::class::derived_class!($class,$parent;$($slot,)+copy,complete,delete);
        pub(super) const ID:*const ()=VIRTUALS;
        unsafe fn begin(p:Ptr){
            unsafe{
                p.write_bytes(0,$width);
                $family::init(p);
                p.cast::<*const ()>().write(VIRTUALS);
            }
        }
        #[unsafe(export_name=concat!("_ZN",$class,"D1Ev"))]
        unsafe extern "C" fn complete($destroy:Ptr){
            $release
            unsafe{$family::complete($destroy)}
        }
        #[unsafe(export_name=concat!("_ZN",$class,"D2Ev"))]
        unsafe extern "C" fn destroy_base(p:Ptr){unsafe{complete(p)}}
        #[unsafe(export_name=concat!("_ZN",$class,"D0Ev"))]
        unsafe extern "C" fn delete(p:Ptr){
            unsafe{complete(p);style::delete(p,$width)}
        }
    }
}

unsafe fn load<T: Copy>(p: Ptr, offset: usize) -> T {
    unsafe { p.add(offset).cast::<T>().read() }
}

pub(super) mod fade_in {
    use super::*;
    leaf!(
        "8IMFadeIn",
        "16IMUpdateBehavior",
        update,
        56,
        _p {},
        im_fade_in_initialize,
        im_fade_in_update,
        im_fade_in_clean_up
    );
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, time: u64, curve: u32) {
        unsafe {
            begin(p);
            initialize_im_fade_in_im_fade_in(p, time, curve);
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe {
            let dst = factory::fade_in(load(p, 40), load(p, 24));
            dst.add(48).copy_from_nonoverlapping(p.add(48), 4);
            dst
        }
    }
}

pub(super) mod move_in {
    use super::*;
    leaf!(
        "8IMMoveIn",
        "16IMUpdateBehavior",
        update,
        56,
        _p {},
        im_move_in_initialize,
        im_move_in_update,
        cleanup
    );
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, time: u64, mut offset: V<2>, curve: u32) {
        unsafe {
            begin(p);
            offset.store(p.add(48));
            initialize_im_move_in_im_move_in(p, time, (&raw mut offset).cast(), curve);
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe { factory::move_in(load(p, 40), load(p, 48), load(p, 24)) }
    }
}

pub(super) mod change_text_fade_out_in {
    use super::*;
    leaf!("21IMChangeTextFadeOutIn","16IMUpdateBehavior",update,104,p {unsafe{text::destroy(p.add(64));}},im_change_text_fade_out_in_initialize,im_change_text_fade_out_in_update,cleanup);
    pub(in crate::gui::imui) unsafe fn construct(
        p: Ptr,
        time: u64,
        name: Ptr,
        curve1: u32,
        curve2: u32,
    ) {
        unsafe {
            begin(p);
            text::empty(p.add(64));
            initialize_im_change_text_fade_out_in_im_change_text_fade_out_in(
                p, time, name, curve1, curve2,
            );
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe {
            factory::change_text_fade_out_in(load(p, 48), p.add(64), load(p, 32), load(p, 36))
        }
    }
}

pub(super) mod change_image_fade_out_in {
    use super::*;
    leaf!("22IMChangeImageFadeOutIn","16IMUpdateBehavior",update,104,p {unsafe{text::destroy(p.add(64));}},im_change_image_fade_out_in_initialize,im_change_image_fade_out_in_update,cleanup);
    pub(in crate::gui::imui) unsafe fn construct(
        p: Ptr,
        time: u64,
        name: Ptr,
        curve1: u32,
        curve2: u32,
    ) {
        unsafe {
            begin(p);
            text::empty(p.add(64));
            initialize_im_change_image_fade_out_in_im_change_image_fade_out_in(
                p, time, name, curve1, curve2,
            );
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe {
            factory::change_image_fade_out_in(load(p, 48), p.add(64), load(p, 32), load(p, 36))
        }
    }
}

pub(super) mod pulse_alpha {
    use super::*;
    leaf!(
        "12IMPulseAlpha",
        "16IMUpdateBehavior",
        update,
        40,
        _p {},
        im_pulse_alpha_initialize,
        im_pulse_alpha_update,
        cleanup
    );
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, low: f32, high: f32, speed: f32) {
        unsafe {
            begin(p);
            initialize_im_pulse_alpha_im_pulse_alpha(p, low, high, speed);
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe {
            let dst = factory::pulse_alpha(0.0, 0.0, 0.0);
            dst.add(16).copy_from_nonoverlapping(p.add(16), 12);
            dst
        }
    }
}

pub(super) mod pulse_border_alpha {
    use super::*;
    leaf!(
        "18IMPulseBorderAlpha",
        "16IMUpdateBehavior",
        update,
        40,
        _p {},
        im_pulse_border_alpha_initialize,
        im_pulse_border_alpha_update,
        cleanup
    );
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, low: f32, high: f32, speed: f32) {
        unsafe {
            begin(p);
            initialize_im_pulse_border_alpha_im_pulse_border_alpha(p, low, high, speed);
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe {
            let dst = factory::pulse_border_alpha(0.0, 0.0, 0.0);
            dst.add(16).copy_from_nonoverlapping(p.add(16), 12);
            dst
        }
    }
}

pub(super) mod mouse_over_scale {
    use super::*;
    leaf!(
        "16IMMouseOverScale",
        "19IMMouseOverBehavior",
        over,
        128,
        _p {},
        im_mouse_over_scale_on_start,
        im_mouse_over_scale_on_continue,
        im_mouse_over_scale_on_finish,
        cleanup
    );
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, time: u64, amount: f32, curve: u32) {
        unsafe {
            begin(p);
            initialize_im_mouse_over_scale_im_mouse_over_scale(p, time, amount, curve);
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe {
            let dst = factory::mouse_over_scale(load(p, 104), load(p, 112), load(p, 88));
            dst.add(12).copy_from_nonoverlapping(p.add(12), 32);
            dst.add(72).copy_from_nonoverlapping(p.add(72), 4);
            dst
        }
    }
}

pub(super) mod mouse_over_move {
    use super::*;
    leaf!(
        "15IMMouseOverMove",
        "19IMMouseOverBehavior",
        over,
        120,
        _p {},
        im_mouse_over_move_on_start,
        im_mouse_over_move_on_continue,
        im_mouse_over_move_on_finish,
        cleanup
    );
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, time: u64, mut offset: V<2>, curve: u32) {
        unsafe {
            begin(p);
            offset.store(p.add(112));
            initialize_im_mouse_over_move_im_mouse_over_move(
                p,
                time,
                (&raw mut offset).cast(),
                curve,
            );
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe {
            let dst = factory::mouse_over_move(load(p, 104), load(p, 112), load(p, 88));
            dst.add(12).copy_from_nonoverlapping(p.add(12), 32);
            dst.add(72).copy_from_nonoverlapping(p.add(72), 4);
            dst
        }
    }
}

pub(super) mod mouse_over_show_border {
    use super::*;
    leaf!(
        "21IMMouseOverShowBorder",
        "19IMMouseOverBehavior",
        over,
        16,
        _p {},
        im_mouse_over_show_border_on_start,
        im_mouse_over_show_border_on_continue,
        im_mouse_over_show_border_on_finish,
        cleanup
    );
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr) {
        unsafe {
            begin(p);
        }
    }
    unsafe extern "C" fn copy(_: Ptr) -> Ptr {
        unsafe { factory::mouse_over_show_border() }
    }
}

pub(super) mod mouse_over_pulse_color {
    use super::*;
    leaf!(
        "21IMMouseOverPulseColor",
        "19IMMouseOverBehavior",
        over,
        80,
        _p {},
        im_mouse_over_pulse_color_on_start,
        im_mouse_over_pulse_color_on_continue,
        im_mouse_over_pulse_color_on_finish,
        cleanup
    );
    pub(in crate::gui::imui) unsafe fn construct(
        p: Ptr,
        mut first: V<4>,
        mut second: V<4>,
        speed: f32,
    ) {
        unsafe {
            begin(p);
            initialize_im_mouse_over_pulse_color_im_mouse_over_pulse_color(
                p,
                (&raw mut first).cast(),
                (&raw mut second).cast(),
                speed,
            );
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe {
            let dst = factory::mouse_over_pulse_color(V::<4>::splat(0.0), V::<4>::splat(0.0), 0.0);
            dst.add(12).copy_from_nonoverlapping(p.add(12), 32);
            dst.add(72).copy_from_nonoverlapping(p.add(72), 4);
            dst
        }
    }
}

pub(super) mod mouse_over_pulse_border {
    use super::*;
    leaf!(
        "22IMMouseOverPulseBorder",
        "19IMMouseOverBehavior",
        over,
        80,
        _p {},
        im_mouse_over_pulse_border_on_start,
        im_mouse_over_pulse_border_on_continue,
        im_mouse_over_pulse_border_on_finish,
        cleanup
    );
    pub(in crate::gui::imui) unsafe fn construct(
        p: Ptr,
        mut first: V<4>,
        mut second: V<4>,
        speed: f32,
    ) {
        unsafe {
            begin(p);
            initialize_im_mouse_over_pulse_border_im_mouse_over_pulse_border(
                p,
                (&raw mut first).cast(),
                (&raw mut second).cast(),
                speed,
            );
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe {
            let dst = factory::mouse_over_pulse_border(V::<4>::splat(0.0), V::<4>::splat(0.0), 0.0);
            dst.add(12).copy_from_nonoverlapping(p.add(12), 32);
            dst.add(72).copy_from_nonoverlapping(p.add(72), 4);
            dst
        }
    }
}

pub(super) mod mouse_over_pulse_border_alpha {
    use super::*;
    leaf!(
        "27IMMouseOverPulseBorderAlpha",
        "19IMMouseOverBehavior",
        over,
        40,
        _p {},
        im_mouse_over_pulse_border_alpha_on_start,
        im_mouse_over_pulse_border_alpha_on_continue,
        im_mouse_over_pulse_border_alpha_on_finish,
        cleanup
    );
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, low: f32, high: f32, speed: f32) {
        unsafe {
            begin(p);
            initialize_im_mouse_over_pulse_border_alpha_im_mouse_over_pulse_border_alpha(
                p, low, high, speed,
            );
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe {
            let dst = factory::mouse_over_pulse_border_alpha(0.0, 0.0, 0.0);
            dst.add(12).copy_from_nonoverlapping(p.add(12), 8);
            dst.add(24).copy_from_nonoverlapping(p.add(24), 4);
            dst
        }
    }
}

pub(super) mod fixed_message_on_mouse_over {
    use super::*;
    leaf!("25IMFixedMessageOnMouseOver","19IMMouseOverBehavior",over,40,p {unsafe{for i in [16,24,32]{release_message(load(p,i))}}},im_fixed_message_on_mouse_over_on_start,im_fixed_message_on_mouse_over_on_continue,im_fixed_message_on_mouse_over_on_finish,cleanup);
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, enter: Ptr, over: Ptr, leave: Ptr) {
        unsafe {
            begin(p);
            initialize_im_fixed_message_on_mouse_over_im_fixed_message_on_mouse_over(
                p, enter, over, leave,
            );
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe {
            // Keep the original menu's clone behavior. The third cloned
            // message is a second independent copy of the entry message.
            factory::fixed_message_on_mouse_over(
                duplicate(load(p, 16)),
                duplicate(load(p, 24)),
                duplicate(load(p, 16)),
            )
        }
    }
}

pub(super) mod mouse_over_fade_in {
    use super::*;
    leaf!(
        "17IMMouseOverFadeIn",
        "19IMMouseOverBehavior",
        over,
        56,
        _p {},
        im_mouse_over_fade_in_on_start,
        im_mouse_over_fade_in_on_continue,
        im_mouse_over_fade_in_on_finish,
        cleanup
    );
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, time: u64, curve: u32, amount: f32) {
        unsafe {
            begin(p);
            initialize_im_mouse_over_fade_in_im_mouse_over_fade_in(p, time, curve, amount);
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe { factory::mouse_over_fade_in(load(p, 40), load(p, 24), 1.0) }
    }
}

pub(super) mod mouse_over_sound {
    use super::*;
    leaf!("16IMMouseOverSound","19IMMouseOverBehavior",over,48,p {unsafe{text::destroy(p.add(16));}},im_mouse_over_sound_on_start,im_mouse_over_sound_on_continue,im_mouse_over_sound_on_finish,cleanup);
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, name: Ptr) {
        unsafe {
            begin(p);
            text::empty(p.add(16));
            initialize_im_mouse_over_sound_im_mouse_over_sound(p, name);
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe { factory::mouse_over_sound(p.add(16)) }
    }
}

pub(super) mod fixed_message_on_click {
    use super::*;
    leaf!("21IMFixedMessageOnClick","20IMMouseClickBehavior",click,24,p {unsafe{release_message(load(p,16));}},accept,accept,im_fixed_message_on_click_on_up,cleanup);
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, name: Ptr) {
        unsafe {
            begin(p);
            initialize_im_fixed_message_on_click_im_fixed_message_on_click(p, name);
        }
    }
    pub(in crate::gui::imui) unsafe fn construct_int(p: Ptr, name: Ptr, value: i32) {
        unsafe {
            begin(p);
            initialize_im_fixed_message_on_click_im_fixed_message_on_click_2(p, name, value);
        }
    }
    pub(in crate::gui::imui) unsafe fn construct_string(p: Ptr, name1: Ptr, name2: Ptr) {
        unsafe {
            begin(p);
            initialize_im_fixed_message_on_click_im_fixed_message_on_click_3(p, name1, name2);
        }
    }
    pub(in crate::gui::imui) unsafe fn construct_float(p: Ptr, name: Ptr, amount: f32) {
        unsafe {
            begin(p);
            initialize_im_fixed_message_on_click_im_fixed_message_on_click_4(p, name, amount);
        }
    }
    pub(in crate::gui::imui) unsafe fn construct_message(p: Ptr, message: Ptr) {
        unsafe {
            begin(p);
            initialize_im_fixed_message_on_click_im_fixed_message_on_click_5(p, message);
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe {
            // The message constructor takes ownership of one reference.
            let msg: Ptr = load(p, 16);
            if !msg.is_null() {
                message::add_ref(msg);
            }
            factory::fixed_message_on_click_message(msg)
        }
    }
}

pub(super) mod sound_on_click {
    use super::*;
    leaf!("14IMSoundOnClick","20IMMouseClickBehavior",click,48,p {unsafe{text::destroy(p.add(16));}},accept,accept,im_sound_on_click_on_up,cleanup);
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, name: Ptr) {
        unsafe {
            begin(p);
            text::empty(p.add(16));
            initialize_im_sound_on_click_im_sound_on_click(p, name);
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe { factory::sound_on_click(p.add(16)) }
    }
}

pub(super) mod func_on_click {
    use super::*;
    leaf!("13IMFuncOnClick","20IMMouseClickBehavior",click,24,p {unsafe{crate::dispatch::script::function_release(load(p,16));}},accept,accept,im_func_on_click_on_up,cleanup);
    pub(in crate::gui::imui) unsafe fn construct(p: Ptr, callback: Ptr) {
        unsafe {
            begin(p);
            initialize_im_func_on_click_im_func_on_click(p, callback);
        }
    }
    unsafe extern "C" fn copy(p: Ptr) -> Ptr {
        unsafe { factory::func_on_click(load(p, 16)) }
    }
}
pub(super) const IDS: [*const (); 18] = [
    fade_in::ID,
    move_in::ID,
    change_text_fade_out_in::ID,
    change_image_fade_out_in::ID,
    pulse_alpha::ID,
    pulse_border_alpha::ID,
    mouse_over_scale::ID,
    mouse_over_move::ID,
    mouse_over_show_border::ID,
    mouse_over_pulse_color::ID,
    mouse_over_pulse_border::ID,
    mouse_over_pulse_border_alpha::ID,
    fixed_message_on_mouse_over::ID,
    mouse_over_fade_in::ID,
    mouse_over_sound::ID,
    fixed_message_on_click::ID,
    sound_on_click::ID,
    func_on_click::ID,
];
