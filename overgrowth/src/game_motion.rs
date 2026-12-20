// Altered Rust port of Bullet 2.89 btDefaultMotionState.h.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! MotionState bridges a rendered pose and the center of mass. Do not
//! optimize away the offset even when the constructor supplies identity.
//! The game and the script API can both update it after construction.
use super::{INITIAL, Ptr, Transform, Vector, aligned};
use crate::physics::{
    bullet_abi::{self as bt_abi, Pointers},
    bullet_memory::release,
    dynamics::{apply, rows, transpose},
    joints::frame,
};

#[repr(C)]
struct Motion {
    table: *const (),
    graphics: Transform,
    offset: Transform,
    start: Transform,
    user: Ptr,
}
const _: () = assert!(size_of::<Motion>() == 208 && std::mem::offset_of!(Motion, start) == 136);

mod base {
    use super::*;
    bt_meta!("13btMotionState");
}
bt_class!("20btDefaultMotionState","13btMotionState";4,[];
    0=>destroy, 1=>dispose, 2=>get, 3=>set);

extern "C" fn destroy(_: *mut Motion) {}
unsafe extern "C" fn dispose(p: *mut Motion) {
    unsafe { release(p.cast()) }
}

unsafe extern "C" fn get(p: *const Motion, dst: *mut Transform) {
    unsafe {
        let t = (*p).offset;
        let basis = transpose(rows(&t.basis));
        let offset = Transform {
            basis: basis.map(Vector::new),
            origin: Vector::new(apply(basis, t.origin.xyz.map(|x| -x))),
        };
        dst.write(frame(&(*p).graphics, &offset));
    }
}

unsafe extern "C" fn set(p: *mut Motion, src: *const Transform) {
    unsafe { (*p).graphics = frame(&*src, &(*p).offset) }
}

/// # Safety
/// Supply an initialized transform. The returned heap allocation is owned
/// by the caller. A rigid body borrows this state until it is detached.
pub unsafe fn new_motion(start: Ptr) -> Ptr {
    let p = aligned::<Motion>();
    unsafe {
        let pose = start.cast::<Transform>().read();
        p.write(Motion {
            table: VIRTUALS,
            graphics: pose,
            offset: INITIAL,
            start: pose,
            user: std::ptr::null_mut(),
        });
    }
    p.cast()
}
