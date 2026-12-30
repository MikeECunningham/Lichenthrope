//! Exercise the actual Rust JSON value and both writers through the client ABI.
#![allow(dead_code, unused_imports, unused_macros)]
type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
#[path = "../src/view/iter.rs"]
mod iter;
#[path = "../src/view/tree.rs"]
mod tree;
unsafe fn cursor(it: Ptr) -> Ptr {
    unsafe { it.cast::<Ptr>().read() }
}
#[path = "../src/view/deque.rs"]
mod deque;
#[path = "../src/view/element.rs"]
mod element;
#[path = "../src/view/owners.rs"]
pub(crate) mod owners;
unsafe fn set_pointer(p: Ptr, v: Ptr) {
    unsafe {
        p.cast::<Ptr>().write(v);
    }
}
#[path = "../src/view/scan.rs"]
mod scan;
#[path = "../src/view/vector.rs"]
pub(crate) mod vector;

#[path = "../src/view/pair.rs"]
mod pair;
#[path = "../src/sdk/streams.rs"]
mod sdk;
#[path = "../src/view/contiguous.rs"]
mod contiguous;
use contiguous::Elements;
#[path = "../src/text.rs"]
mod text;
fn c_text(text: &'static std::ffi::CStr) -> Ptr {
    text.as_ptr().cast_mut().cast()
}

mod view {pub(crate) use crate::{owners,vector};}
#[path="../src/json/jsoncpp.rs"]
pub(crate) mod jsoncpp;
#[cfg(not(session_mods_check))]
#[path = "json_symbols.rs"]
mod symbols;

#[unsafe(no_mangle)]
unsafe extern "C" fn encode(s:Ptr,v:Ptr,pretty:bool){
    unsafe {
        if pretty {jsoncpp::writer::write::<true>(s,v);}else{jsoncpp::writer::write::<false>(s,v);}
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn json_first(s:Ptr,v:Ptr){unsafe{jsoncpp::api::begin(s,v)}}
#[unsafe(no_mangle)]
unsafe extern "C" fn json_step(s:Ptr)->Ptr{
    unsafe {
        let p=jsoncpp::api::deref(s);
        jsoncpp::api::advance(s);
        p
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn decode(text:Ptr, v:Ptr,comments:bool,errors:Ptr)->bool{
    unsafe {
        let result=jsoncpp::reader::decode(crate::text::bytes(text),&mut *v.cast(),comments);
        if let Err(mut problem)=result{
            crate::text::assign_n(errors,problem.as_mut_ptr(),problem.len() as u64);
            false
        }else{true}
    }
}

// The mod fixture uses the same Value implementation and writer as the game.
#[cfg(session_mods_check)]
mod json {
    pub(crate) use crate::jsoncpp;
}
#[cfg(session_mods_check)]
#[path="../src/online/session_mods/registry.rs"]
mod registry;
#[cfg(session_mods_check)]
include!("session_mods.rs");
