//! Drive the Rust ownership paths directly with the game's native records.
#![allow(dead_code, unused_imports, unused_macros)]
type Ptr = *mut u8;
extern crate self as view;
#[path = "../src/view/element.rs"]
mod element;
#[path = "../src/storage.rs"]
mod storage;
#[path = "../src/view/strings.rs"]
mod strings;
#[path = "../src/text.rs"]
mod text;
use storage::Storage;
#[path = "../src/sound/descriptors.rs"]
mod descriptors;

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
mod sound {
    use super::Ptr;
    unsafe extern "C" {
        pub fn sound_play(sound: Ptr, handle: Ptr, moved: Ptr);
    }
}
mod threaded_sound_wrapper {
    pub use super::sound::sound_play as threaded_sound_play;
}

#[unsafe(no_mangle)]
extern "C" fn operation(index: usize) -> Ptr {
    use descriptors::*;
    [
        create as *const (),
        delete as *const (),
        copy as *const (),
        assign as *const (),
        destroy as *const (),
        create_group as *const (),
        delete_group as *const (),
        queue as *const (),
        assign_filter as *const (),
        destroy_group as *const (),
    ][index]
        .cast_mut()
        .cast()
}
