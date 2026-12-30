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
pub(crate) mod descriptors;
pub(crate) use text::EngineText;
#[path = "../../src/pcg.rs"]
mod pcg;
#[path = "../../src/playback.rs"]
mod playback;
include!("../../tests/support/audio_host.rs");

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
    pub(crate) use crate::descriptors;
    unsafe extern "C" {
        pub fn sound_play(sound: Ptr, handle: Ptr, moved: Ptr);
    }
}
mod threaded_sound_wrapper {
    pub use super::sound::sound_play as threaded_sound_play;
}

// Snapshot on the sender, check the reconstructed records while pinned on
// the receiving side, then exercise move/assign on the original layouts.
type Inspect = extern "C" fn(Ptr, Ptr);
#[unsafe(no_mangle)]
unsafe extern "C" fn inspect_clip(src: &playback::Sound, ctx: Ptr, inspect: Inspect) {
    let snapshot = src.snapshot();
    snapshot.with_clip(|p| inspect(ctx, p));
}
#[unsafe(no_mangle)]
unsafe extern "C" fn inspect_group(src: &playback::Group, ctx: Ptr, inspect: Inspect) {
    let snapshot = src.snapshot();
    snapshot.with_group(|p| inspect(ctx, p));
}

#[unsafe(no_mangle)]
extern "C" fn operation(index: usize) -> Ptr {
    use descriptors::*;
    [
        copy as *const (),
        assign as *const (),
        destroy as *const (),
        queue as *const (),
        assign_filter as *const (),
    ][index]
        .cast_mut()
        .cast()
}
