//! Compile the production array implementation without the game binary.
#![allow(dead_code, unused_imports, unused_macros)]

// The debugger owns a vector of breakpoints and a tree of callbacks.
// Exercise its real relocation and destructor paths in the SDK fixture.
extern crate self as view;

// This comparison links the stock SDK, while the game uses the Rust VM.
extern crate self as lichenthrope_language;
mod host {
    use crate::Ptr;
    unsafe extern "C" {
        #[link_name = "asGetActiveContext"]
        pub(crate) fn current() -> Ptr;
        #[link_name = "asGetLibraryOptions"]
        pub(crate) fn as_get_library_options() -> Ptr;
        #[link_name = "asGetLibraryVersion"]
        pub(crate) fn as_get_library_version() -> Ptr;
    }
}

#[path = "../src/view/contiguous.rs"]
mod contiguous;
use contiguous::Elements;
#[path = "../src/class.rs"]
mod class;
mod allocations {
    pub(crate) use crate::element::delete_scalar;
}
#[path = "../src/view/deque.rs"]
mod deque;
#[path = "../src/view/iter.rs"]
mod iter;
unsafe fn set_pointer(place: Ptr, value: Ptr) {
    unsafe { place.cast::<Ptr>().write(value) }
}
#[path = "../src/view/element.rs"]
mod element;
#[path = "../src/view/owners.rs"]
mod owners;
#[path = "../src/view/tree.rs"]
mod tree;
#[path = "../src/view/vector.rs"]
mod vector;
unsafe fn cursor(it: Ptr) -> Ptr {
    unsafe { it.cast::<Ptr>().read() }
}

type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
fn c_text(s: &'static std::ffi::CStr) -> Ptr {
    s.as_ptr().cast_mut().cast()
}
#[path = "../src/scripting/angelscript/callable.rs"]
pub(crate) mod callbacks;
#[path = "../src/view/components.rs"]
mod components;
pub(crate) use components::Components;
#[path = "../src/dispatch.rs"]
mod dispatch;
mod scripting {
    pub(crate) mod angelscript {
        pub(crate) use crate::callbacks as callable;
    }
}
#[path = "../src/scripting/angelscript/add_on/scriptarray/scriptarray.rs"]
pub(crate) mod array;
mod scriptarray {
    pub(crate) use crate::array as scriptarray;
}
#[path = "../src/scripting/angelscript/add_on/debugger/mod.rs"]
mod debugger;
#[path = "../src/scripting/angelscript/add_on/scripthelper/mod.rs"]
mod scripthelper;
#[path = "../src/scripting/angelscript/add_on/scriptstdstring/mod.rs"]
mod scriptstdstring;
#[path = "../src/text.rs"]
mod text;
#[path = "../src/sdk/streams.rs"]
mod sdk;
// The C++ test owns its streams. Only a borrowed byte range crosses the
// fixture boundary, just as it does for the standalone script compiler.
#[unsafe(no_mangle)]
unsafe extern "C" fn export_declarations(
    engine: Ptr,
    dst: Ptr,
    write: extern "C" fn(Ptr, *const u8, usize),
) {
    let bytes = unsafe { scripthelper::config::encode(engine) };
    write(dst, bytes.as_ptr(), bytes.len());
}
#[unsafe(no_mangle)]
unsafe extern "C" fn import_declarations(
    engine: Ptr,
    src: *const u8,
    len: usize,
    filename: Ptr,
    factory: Ptr,
) -> i32 {
    let data = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(src, len) }.to_vec()
    };
    unsafe { scripthelper::config::input::load(engine, data, filename, factory) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn string_utils(p: Ptr, generic: bool) {
    unsafe {
        scriptstdstring::scriptstdstring_utils::install(p, generic);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn register_generic(p: Ptr) {
    unsafe {
        array::registration::install(p, true, true);
    }
}
