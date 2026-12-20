//! Rust port of the AngelScript 2.32 debugger add-on (zlib license).
//! The same public virtual methods are used for the built-in debugger and
//! the custom in-game debugger. No Rust borrow may cross one of these calls.
use crate::{
    NULL, Ptr,
    dispatch::{debug as call, script::*},
    text,
};
use std::{
    ffi::CStr,
    io::{BufRead, Write},
};

mod commands;
pub(crate) mod debugger;
mod values;

#[repr(C)]
struct Debugger {
    vtable: Ptr,
    action: u32,
    level: u32,
    last: Ptr,
    start: *mut Break,
    end: *mut Break,
    capacity: *mut Break,
    engine: Ptr,
    callbacks: [std::mem::MaybeUninit<u64>; 6],
}

#[repr(C)]
struct Break {
    name: [std::mem::MaybeUninit<u64>; 4],
    line: i32,
    function: bool,
    adjust: bool,
}

type This = *mut Debugger;
const _: () = {
    assert!(size_of::<Debugger>() == 104);
    assert!(size_of::<Break>() == 40);
    assert!(std::mem::offset_of!(Debugger, engine) == 48);
    assert!(std::mem::offset_of!(Debugger, start) == 24);
};

mod storage;

fn addr<T>(v: &mut T) -> Ptr {
    std::ptr::from_mut(v).cast()
}
unsafe fn bytes<'a>(value: Ptr) -> &'a [u8] {
    if value.is_null() {
        &[]
    } else {
        unsafe { CStr::from_ptr(value.cast()).to_bytes() }
    }
}

unsafe fn count(this: This) -> usize {
    unsafe { ((*this).end as usize - (*this).start as usize) / size_of::<Break>() }
}

fn from_bytes<R>(s: &[u8], call: impl FnOnce(Ptr) -> R) -> R {
    let mut tmp = [0u64; 4];
    unsafe {
        text::from_bytes(addr(&mut tmp), s.as_ptr().cast_mut(), s.len() as u64);
        let result = call(addr(&mut tmp));
        text::destroy(addr(&mut tmp));
        result
    }
}

unsafe fn display(this: This, msg: &[u8]) {
    unsafe {
        from_bytes(msg, |str| call::output(this.cast(), str));
    }
}

unsafe fn inactive(this: This, ctx: Ptr) -> bool {
    if ctx.is_null() {
        unsafe {
            display(this, b"No script is running\n");
        }
        true
    } else {
        false
    }
}

fn file_name(path: &[u8]) -> &[u8] {
    path.rsplit(|b| matches!(*b, b'/' | b'\\'))
        .next()
        .unwrap_or_default()
}

fn trim(mut s: &[u8]) -> &[u8] {
    while matches!(s.first(), Some(b' ' | b'\t')) {
        s = &s[1..];
    }
    while matches!(s.last(), Some(b' ' | b'\t')) {
        s = &s[..s.len() - 1];
    }
    s
}

crate::class::root_class!("9CDebugger";
    complete,
    delete,
    values::register,
    commands::commands,
    commands::output,
    debugger::line,
    commands::help,
    debugger::file,
    debugger::function,
    debugger::list,
    values::locals,
    values::globals,
    values::members,
    debugger::statistics,
    debugger::stack,
    values::print,
    commands::interpret,
    debugger::check,
    values::to_string,
    debugger::set_engine,
    debugger::engine);

// The game debugger shares the add-on's dispatch except for line handling
// and the derived destructor. It also needs to release its engine before
// dismantling the callback map.
pub(crate) const fn methods() -> [*const (); 21] {
    let mut out = [std::ptr::null(); 21];
    let mut i = 0;
    while i < out.len() {
        out[i] = TABLE.0[i + 2];
        i += 1;
    }
    out
}
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN9CDebuggerC1Ev"))]
pub(crate) unsafe extern "C" fn create(p: Ptr) {
    unsafe {
        // CONTINUE, stack depth zero, no function, breakpoints, or engine.
        p.write_bytes(0, 104);
        p.cast::<*const ()>().write(VIRTUALS);
        crate::view::owners::tree(p.add(std::mem::offset_of!(Debugger, callbacks)));
    }
}
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN9CDebuggerC2Ev"))]
unsafe extern "C" fn create_base(p: Ptr) {
    unsafe { create(p) }
}
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN9CDebuggerD1Ev"))]
pub(crate) unsafe extern "C" fn complete(p: Ptr) {
    unsafe {
        p.cast::<*const ()>().write(VIRTUALS);
        debugger::set_engine(p.cast(), NULL);
        storage::release(p.cast());
    }
}
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN9CDebuggerD2Ev"))]
unsafe extern "C" fn complete_base(p: Ptr) {
    unsafe { complete(p) }
}
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN9CDebuggerD0Ev"))]
unsafe extern "C" fn delete(p: Ptr) {
    unsafe {
        complete(p);
        crate::view::allocations::delete_scalar::<104>(p);
    }
}
