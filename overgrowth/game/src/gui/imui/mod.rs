mod behavior;
pub(crate) mod factory;
pub(crate) mod handles;
pub(crate) mod im_behaviors;
pub(crate) mod im_container;
pub(crate) mod im_divider;
pub(crate) mod im_element;
pub(crate) mod im_events;
pub(crate) mod im_image;
pub(crate) mod im_selection_list;
pub(crate) mod im_spacer;
pub(crate) mod im_support;
pub(crate) mod im_text;
pub(crate) mod im_tween;
pub(crate) mod imgui;
pub(crate) mod imui;
pub(crate) mod imui_script;
pub(crate) mod message;
pub(crate) mod style;

/// The VM exposes the same sentinel as a read-only property. Rust layout
/// code compares against the value, never a script-owned pointer.
pub(crate) static UNDEFINED_SIZE: f32 = -1.;
pub(crate) static UNDEFINED_SIZE_I: i32 = -1;
