//! Ownership transfers for collision shapes in the Overdone physics API.
use super::{bulletobject, bulletworld};
use crate::{NULL, Ptr, view::shared};

pub(crate) unsafe fn own(dst: Ptr, shape: Ptr) {
    unsafe { shared::adopt_virtual(dst, shape) }
}
pub(crate) unsafe fn reset(p: Ptr, shape: Ptr) {
    let mut tmp = [0usize; 2];
    unsafe {
        own(tmp.as_mut_ptr().cast(), shape);
        shared::transfer(p, tmp.as_mut_ptr().cast());
    }
}
pub(crate) unsafe fn set(object: Ptr, shape: Ptr) {
    unsafe {
        shared::moved(shape, |temp| {
            bulletobject::bullet_object_set_shape(object, temp)
        })
    }
}
pub(crate) unsafe fn body(world: Ptr, shape: Ptr, mass: f32, flags: u8, center: Ptr) -> Ptr {
    unsafe {
        shared::moved(shape, |temp| {
            bulletworld::bullet_world_create_rigid_body(world, temp, mass, flags, center)
        })
    }
}
pub(crate) unsafe fn body_flags(world: Ptr, shape: Ptr, mass: f32, flags: u8) -> Ptr {
    unsafe { body(world, shape, mass, flags, NULL) }
}
pub(crate) unsafe fn body_default(world: Ptr, shape: Ptr, mass: f32) -> Ptr {
    unsafe { body(world, shape, mass, 0, NULL) }
}
