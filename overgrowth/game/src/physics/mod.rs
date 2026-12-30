pub(crate) use lichenthrope_physics::physics::game as body;
pub(crate) use lichenthrope_physics::physics::scalar;
pub(crate) mod bulletcollision;
pub(crate) mod bulletobject;
pub(crate) mod bulletworld;

// Only for synchronous calls that copy the value before returning.
#[inline]
fn input<T>(value: &mut T) -> crate::Ptr {
    std::ptr::from_mut(value).cast()
}

/// Restore whether a live body belongs to the collision world.
///
/// # Safety
/// Both objects must be valid and owned by the visiting scene. The physics
/// thread is stopped and the requested membership must differ from the current one.
pub unsafe fn restore_membership(
    world: *mut std::ffi::c_void,
    body: *mut std::ffi::c_void,
    link: bool,
) {
    unsafe {
        if link {
            bulletworld::bullet_world_link_object(world.cast(), body.cast());
        } else {
            bulletworld::bullet_world_unlink_object(world.cast(), body.cast());
        }
    }
}

/// Resize a BulletWorld list of (object, joint) entries without changing the
/// lifetime of either pointer target.
///
/// # Safety
/// The argument must be the exclusive owner of a live SDK vector of pointer
/// pairs. The caller is responsible for releasing any discarded joints.
pub unsafe fn resize_joint_pairs(list: *mut std::ffi::c_void, count: usize) {
    unsafe {
        crate::view::vector::Ops::plain(2 * size_of::<crate::Ptr>())
            .resize(list.cast(), count as u64)
    }
}

pub(crate) mod shapes;
