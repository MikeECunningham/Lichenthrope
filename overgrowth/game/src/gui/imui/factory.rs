//! AngelScript factories for the immediate-mode menu. Allocation must
//! match the virtual deleting destructors. The complete-object constructor
//! installs the behavior's dispatch table and initializes its state.
//! From GUI/IMUI, Copyright 2022 Wolfire Games LLC. Apache-2.0.
use super::style;
use crate::Storage;
use crate::{Ptr, text, view::Components as V};

// These entry points are registered with the VM. Their constructors are
// ordinary Rust functions, including those taking vectors by value.
macro_rules! widget {
    ($name:ident($($arg:ident: $ty:ty),*), $size:literal, $constructor:path) => {
        pub(crate) unsafe extern "C" fn $name($($arg: $ty),*) -> Ptr {
            unsafe {
                let dst = style::allocate($size);
                $constructor(dst, $($arg),*);
                dst
            }
        }
    };
}

widget!(
    fade_in(time: u64, curve: u32),
    56,
    super::behavior::fade_in::construct
);
widget!(
    move_in(time: u64, offset: V<2>, curve: u32),
    56,
    super::behavior::move_in::construct
);
widget!(
    change_text_fade_out_in(time: u64, name: Ptr, curve1: u32, curve2: u32),
    104,
    super::behavior::change_text_fade_out_in::construct
);
widget!(
    change_image_fade_out_in(time: u64, name: Ptr, curve1: u32, curve2: u32),
    104,
    super::behavior::change_image_fade_out_in::construct
);
widget!(
    pulse_alpha(low: f32, high: f32, speed: f32),
    40,
    super::behavior::pulse_alpha::construct
);
widget!(
    pulse_border_alpha(low: f32, high: f32, speed: f32),
    40,
    super::behavior::pulse_border_alpha::construct
);
widget!(
    mouse_over_scale(time: u64, amount: f32, curve: u32),
    128,
    super::behavior::mouse_over_scale::construct
);
widget!(
    mouse_over_move(time: u64, offset: V<2>, curve: u32),
    120,
    super::behavior::mouse_over_move::construct
);
widget!(
    mouse_over_show_border(),
    16,
    super::behavior::mouse_over_show_border::construct
);
widget!(
    mouse_over_pulse_color(first: V<4>, second: V<4>, speed: f32),
    80,
    super::behavior::mouse_over_pulse_color::construct
);
widget!(
    mouse_over_pulse_border(first: V<4>, second: V<4>, speed: f32),
    80,
    super::behavior::mouse_over_pulse_border::construct
);
widget!(
    mouse_over_pulse_border_alpha(low: f32, high: f32, speed: f32),
    40,
    super::behavior::mouse_over_pulse_border_alpha::construct
);
widget!(
    fixed_message_on_mouse_over(enter: Ptr, over: Ptr, leave: Ptr),
    40,
    super::behavior::fixed_message_on_mouse_over::construct
);
widget!(
    mouse_over_fade_in(time: u64, curve: u32, amount: f32),
    56,
    super::behavior::mouse_over_fade_in::construct
);
widget!(
    mouse_over_sound(name: Ptr),
    48,
    super::behavior::mouse_over_sound::construct
);
widget!(
    fixed_message_on_click(name: Ptr),
    24,
    super::behavior::fixed_message_on_click::construct
);
widget!(
    fixed_message_on_click_int(name: Ptr, value: i32),
    24,
    super::behavior::fixed_message_on_click::construct_int
);
widget!(
    fixed_message_on_click_string(name1: Ptr, name2: Ptr),
    24,
    super::behavior::fixed_message_on_click::construct_string
);
widget!(
    fixed_message_on_click_float(name: Ptr, amount: f32),
    24,
    super::behavior::fixed_message_on_click::construct_float
);
widget!(
    fixed_message_on_click_message(message: Ptr),
    24,
    super::behavior::fixed_message_on_click::construct_message
);
widget!(
    sound_on_click(name: Ptr),
    48,
    super::behavior::sound_on_click::construct
);
widget!(
    func_on_click(callback: Ptr),
    24,
    super::behavior::func_on_click::construct
);
widget!(
    spacer_static(orientation: u32, amount: f32),
    400,
    super::im_spacer::initialize_im_spacer_im_spacer
);
widget!(
    spacer_dynamic(orientation: u32),
    400,
    super::im_spacer::initialize_im_spacer_im_spacer_2
);
widget!(
    new_container_named(name: Ptr, policy1: Ptr, policy2: Ptr),
    520,
    super::im_container::initialize_im_container_im_container
);
widget!(
    new_container_unnamed(policy1: Ptr, policy2: Ptr),
    520,
    super::im_container::initialize_im_container_im_container_2
);
widget!(
    divider_named(name: Ptr, orientation: u32),
    432,
    super::im_divider::initialize_im_divider_im_divider
);
widget!(
    divider_unnamed(orientation: u32),
    432,
    super::im_divider::initialize_im_divider_im_divider_2
);
widget!(
    new_text_selection_list(name: Ptr, font: Ptr, amount: f32, behavior: Ptr),
    528,
    super::im_selection_list::initialize_im_text_selection_list_im_text_selection_list
);
widget!(
    image(name: Ptr),
    576,
    super::im_image::initialize_im_image_im_image_3
);
widget!(
    text_named(name: Ptr),
    688,
    super::im_text::initialize_im_text_im_text_2
);
widget!(
    text_unnamed(text: Ptr, font: Ptr, size: i32, color: V<4>),
    688,
    super::im_text::initialize_im_text_im_text_3
);
widget!(
    new_text_fontsetup(name: Ptr, font: Ptr),
    688,
    super::im_text::initialize_im_text_im_text_4
);

widget!(
    new_image_path(name: Ptr, absolute: bool),
    576,
    super::im_image::initialize_im_image_im_image_4
);

pub(crate) unsafe extern "C" fn image_path(path: Ptr) -> Ptr {
    let full = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
    unsafe {
        new_image_path(
            full.create(|dst| crate::internal::path::absolute_string(dst, path)),
            true,
        )
    }
}

// The VM owns the originals. Pass separate copies to by-value constructors.
pub(crate) unsafe extern "C" fn container_named(name: Ptr, x: Ptr, y: Ptr) -> Ptr {
    let sx = std::pin::pin!(Storage::<24>::new(None));
    let sy = std::pin::pin!(Storage::<24>::new(None));
    unsafe {
        new_container_named(
            name,
            sx.create(|dst| style::copy_policy(dst, x)),
            sy.create(|dst| style::copy_policy(dst, y)),
        )
    }
}

pub(crate) unsafe extern "C" fn container_unnamed(x: Ptr, y: Ptr) -> Ptr {
    let sx = std::pin::pin!(Storage::<24>::new(None));
    let sy = std::pin::pin!(Storage::<24>::new(None));
    unsafe {
        new_container_unnamed(
            sx.create(|dst| style::copy_policy(dst, x)),
            sy.create(|dst| style::copy_policy(dst, y)),
        )
    }
}

pub(crate) unsafe extern "C" fn text_selection_list(
    name: Ptr,
    font: Ptr,
    spacing: f32,
    behavior: Ptr,
) -> Ptr {
    let copy = std::pin::pin!(Storage::<64>::new(Some(text::destroy)));
    unsafe {
        new_text_selection_list(
            name,
            copy.create(|dst| style::copy_font(dst, font)),
            spacing,
            behavior,
        )
    }
}

pub(crate) unsafe extern "C" fn text_fontsetup(name: Ptr, font: Ptr) -> Ptr {
    let copy = std::pin::pin!(Storage::<64>::new(Some(text::destroy)));
    unsafe { new_text_fontsetup(name, copy.create(|dst| style::copy_font(dst, font))) }
}
