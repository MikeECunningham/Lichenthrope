//! Deferred calls shared with the SDK. A function contains two words
//! of erased storage, a manager, then the signature-specific invoker.
//! We may receive a native target (including inline storage). Move it
//! without interpreting those bytes and use its own destruction routine.
//! Rust-created targets copy the translated lambda's capture record. The
//! capture has 16-byte alignment, larger than the inline storage allows.
use crate::Ptr;
use std::{mem::MaybeUninit, ptr};

type Manager = unsafe extern "C" fn(Ptr, Ptr, i32) -> bool;

#[repr(C)]
struct Function {
    storage: [MaybeUninit<usize>; 2],
    manager: Option<Manager>,
    call: Ptr,
}
const _: () = {
    assert!(size_of::<Function>() == 32);
    assert!(std::mem::offset_of!(Function, manager) == 16);
    assert!(std::mem::offset_of!(Function, call) == 24);
};

#[derive(Copy, Clone)]
#[repr(C, align(16))]
struct Target {
    env: [MaybeUninit<u8>; 16],
    callback: Ptr,
}

unsafe fn target(p: Ptr) -> *mut Target {
    unsafe { p.cast::<*mut Target>().read() }
}

unsafe extern "C" fn manage(dst: Ptr, src: Ptr, operation: i32) -> bool {
    unsafe {
        // libstdc++ _Manager_operation. No C++ type_info exists for a
        // Rust closure. As for a target built without RTTI, report null.
        match operation {
            0 => dst.cast::<Ptr>().write(ptr::null_mut()),
            1 => dst.cast::<*mut Target>().write(target(src)),
            2 => dst
                .cast::<*mut Target>()
                .write(Box::into_raw(Box::new(target(src).read()))),
            3 => drop(Box::from_raw(target(dst))),
            _ => unreachable!(),
        }
    }
    false
}

unsafe fn capture<const N: usize>(out: Ptr, source: Ptr, callback: Ptr, invoke: Ptr) {
    const {
        assert!(N <= 16);
    }
    unsafe {
        let mut value = Box::new(Target {
            env: [MaybeUninit::uninit(); 16],
            callback,
        });
        if N != 0 {
            ptr::copy_nonoverlapping(source.cast(), value.env.as_mut_ptr(), N);
        }
        empty(out);
        out.cast::<*mut Target>().write(Box::into_raw(value));
        let f = out.cast::<Function>();
        (*f).manager = Some(manage);
        (*f).call = invoke;
    }
}
pub(crate) unsafe fn empty(out: Ptr) {
    unsafe { out.write_bytes(0, size_of::<Function>()) }
}
pub(crate) unsafe fn present(p: Ptr) -> bool {
    unsafe { (*p.cast::<Function>()).manager.is_some() }
}
pub(crate) unsafe extern "C" fn destroy(p: Ptr) {
    if let Some(manager) = unsafe { (*p.cast::<Function>()).manager } {
        unsafe {
            manager(p, p, 3);
        }
    }
}
pub(crate) unsafe fn clear(p: Ptr, _: Ptr) -> Ptr {
    unsafe {
        destroy(p);
        empty(p);
    }
    p
}
// The manager owns the representation (inline, indirect, or a Rust
// capture). Operation 2 clones only the target. Install the manager and
// invoker after the target has successfully been constructed.
pub(crate) unsafe fn copy(out: Ptr, src: Ptr) {
    unsafe {
        empty(out);
        if let Some(manager) = (*src.cast::<Function>()).manager {
            manager(out, src, 2);
            (*out.cast::<Function>()).manager = Some(manager);
            (*out.cast::<Function>()).call = (*src.cast::<Function>()).call;
        }
    }
}
pub(crate) unsafe fn take(out: Ptr, src: Ptr) {
    unsafe {
        ptr::copy_nonoverlapping(src.cast::<Function>(), out.cast(), 1);
        empty(src);
    }
}
pub(crate) unsafe fn assign(out: Ptr, src: Ptr) -> Ptr {
    if out != src {
        unsafe {
            let mut old = MaybeUninit::<Function>::uninit();
            take(old.as_mut_ptr().cast(), out);
            take(out, src);
            destroy(old.as_mut_ptr().cast());
        }
    }
    out
}

unsafe fn invoker<F: Copy>(obj: Ptr) -> F {
    const {
        assert!(size_of::<F>() == size_of::<Ptr>());
    }
    unsafe {
        assert!(present(obj), "empty callback");
        (&raw const (*obj.cast::<Function>()).call)
            .cast::<F>()
            .read()
    }
}
unsafe fn parts<F: Copy>(p: Ptr) -> (F, Ptr) {
    const {
        assert!(size_of::<F>() == size_of::<Ptr>());
    }
    unsafe {
        let t = target(p);
        ((&raw const (*t).callback).cast::<F>().read(), t.cast())
    }
}

type Nullary = unsafe extern "C" fn(Ptr);
pub(crate) unsafe fn deferred<const N: usize>(f: Nullary, out: Ptr, src: Ptr) {
    unsafe extern "C" fn run(p: Ptr) {
        unsafe {
            let (f, ctx) = parts::<Nullary>(p);
            f(ctx);
        }
    }
    unsafe { capture::<N>(out, src, f as Ptr, run as Ptr) }
}
pub(crate) unsafe fn invoke(obj: Ptr) {
    unsafe { invoker::<Nullary>(obj)(obj) }
}

pub(crate) unsafe fn from_pointer(out: Ptr, address: Ptr) {
    unsafe extern "C" fn run(p: Ptr) {
        unsafe {
            let (f, _) = parts::<unsafe extern "C" fn()>(p);
            f();
        }
    }
    unsafe {
        let f = address.cast::<Ptr>().read();
        if f.is_null() {
            empty(out);
        } else {
            capture::<0>(out, ptr::null_mut(), f, run as Ptr);
        }
    }
}

// The ID is forwarded by reference to the editor remapping function.
type Edit = unsafe extern "C" fn(Ptr, i32) -> i32;
pub(crate) unsafe fn editing<const N: usize>(f: Edit, out: Ptr, src: Ptr) {
    unsafe extern "C" fn run(p: Ptr, id: *mut i32) -> i32 {
        unsafe {
            let (f, ctx) = parts::<Edit>(p);
            f(ctx, id.read())
        }
    }
    unsafe { capture::<N>(out, src, f as Ptr, run as Ptr) }
}
pub(crate) unsafe fn translate(obj: Ptr, mut id: i32) -> i32 {
    type Entry = unsafe extern "C" fn(Ptr, *mut i32) -> i32;
    unsafe { invoker::<Entry>(obj)(obj, &raw mut id) }
}

type Frame = unsafe extern "C" fn(Ptr, Ptr, u32, u32);
pub(crate) unsafe fn frame<const N: usize>(f: Frame, out: Ptr, src: Ptr) {
    unsafe extern "C" fn run(p: Ptr, image: *mut Ptr, width: *mut u32, height: *mut u32) {
        unsafe {
            let (f, ctx) = parts::<Frame>(p);
            f(ctx, image.read(), width.read(), height.read());
        }
    }
    unsafe { capture::<N>(out, src, f as Ptr, run as Ptr) }
}
pub(crate) unsafe fn draw(obj: Ptr, mut image: Ptr, mut w: u32, mut h: u32) {
    type Entry = unsafe extern "C" fn(Ptr, *mut Ptr, *mut u32, *mut u32);
    unsafe { invoker::<Entry>(obj)(obj, &raw mut image, &raw mut w, &raw mut h) }
}
