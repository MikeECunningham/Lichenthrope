//! Exercise the shipping IMUI values against the matching SDK classes.
#![allow(dead_code, unused_imports)]
type Ptr = *mut u8;
// A copied policy is constructed before its fields are assigned. The fixture
// supplies the actual C++ constructors and vtable for this standalone test.
mod im_container {
    use crate::Ptr;
    unsafe extern "C" {
        pub(crate) fn initialize_size_policy_size_policy(p: Ptr);
        pub(crate) fn initialize_size_policy_size_policy_2(p: Ptr, size: f32);
    }
}
#[path = "../src/gui/imui/style.rs"]
mod style;
#[path = "../src/text.rs"]
mod text;
#[path = "../src/view/components.rs"]
mod view;

// stream_vec3 is unreachable in this fixture.
fn c_text(value: &std::ffi::CStr) -> Ptr {
    value.as_ptr().cast_mut().cast()
}
mod sdk {
    use super::Ptr;
    pub fn basic_ostream_append_v3(_: Ptr, _: f32) -> Ptr {
        unreachable!()
    }
    pub fn std_append(_: Ptr, _: Ptr) -> Ptr {
        unreachable!()
    }
}

#[unsafe(no_mangle)]
extern "C" fn style_fn(slot: usize) -> Ptr {
    use style::*;
    [
        default_font as *const (),
        font as *const (),
        copy_font as *const (),
        assign_font as *const (),
        text::destroy as *const (),
        new_font as *const (),
        delete_font as *const (),
        copy_policy as *const (),
        assign_policy as *const (),
        drop_policy as *const (),
    ][slot]
        .cast_mut()
        .cast()
}
