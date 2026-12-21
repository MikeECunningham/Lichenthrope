// Altered Rust translation of Bullet 2.89 inline operations.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! Keep manifold points and active query arrays in their original storage.
use super::super::{
    bullet_array::Array,
    dbvt::{Node, Volume},
    manifold::{Point, api::Manifold},
};
use super::{Ptr, Raw, method};
use std::{mem::MaybeUninit, ptr};

/// Install the game's material combiner before the first world runs.
///
/// # Safety
/// The callback must be valid for the lifetime of the program, run on
/// arbitrary physics workers and retain no borrowed contacts or wrappers.
pub unsafe fn install_contact_callback(
    callback: unsafe extern "C" fn(Ptr, Ptr, i32, i32, Ptr, i32, i32) -> bool,
) {
    static FIRST_WORLD: std::sync::Once = std::sync::Once::new();
    FIRST_WORLD.call_once(|| super::super::manifold::api::ADDED.store(Some(callback)));
}

address!(Volume; tree_min = lo, tree_max = hi);
address!(Point; contact_a = world_a, contact_b = world_b);
read!(Point; distance = distance -> f32, life = lifetime -> i32, impulse = impulse -> f32);
read!(Manifold; count = count -> i32);

/// # Safety
/// Pass a node belonging to the live broadphase tree.
pub unsafe fn is_leaf(p: Ptr) -> bool {
    unsafe { (*p.cast::<Node>()).child[1].is_null() }
}

/// # Safety
/// Pass a live collision dispatcher. Its parallel implementation may
/// override these operations.
pub unsafe fn manifold_count(p: Ptr) -> i32 {
    unsafe { method::<unsafe extern "C" fn(Raw) -> i32>(p.cast(), 9)(p.cast()) }
}

/// # Safety
/// Pass a live dispatcher and a current manifold index. The result is
/// borrowed until the next dispatch or change to the collision pairs.
pub unsafe fn manifold(p: Ptr, i: i32) -> Ptr {
    unsafe { method::<unsafe extern "C" fn(Raw, i32) -> Raw>(p.cast(), 10)(p.cast(), i).cast() }
}

/// # Safety
/// Pass a live manifold and an occupied slot. Points can move on removal.
pub unsafe fn contact(p: Ptr, i: i32) -> Ptr {
    unsafe {
        let m = p.cast::<Manifold>();
        assert!((0..(*m).count).contains(&i) && i < 4);
        (&raw mut (*m).points[i as usize]).cast()
    }
}

/// # Safety
/// Pass a live manifold. The object remains owned by the scene.
pub unsafe fn body_a(p: Ptr) -> Ptr {
    unsafe { (*p.cast::<Manifold>()).bodies[0].cast() }
}

/// # Safety
/// Pass a live manifold. The object remains owned by the scene.
pub unsafe fn body_b(p: Ptr) -> Ptr {
    unsafe { (*p.cast::<Manifold>()).bodies[1].cast() }
}

/// # Safety
/// Pass a live object whose first vtable entry is the complete object
/// destructor. The caller retains the allocation, but may not reuse it
/// without constructing a new object.
pub unsafe extern "C" fn destroy(p: Ptr) {
    unsafe { method::<unsafe extern "C" fn(Raw)>(p.cast(), 0)(p.cast()) }
}

/// A btQuadWord holds its scalars at offset zero.
pub fn components(p: Ptr) -> Ptr {
    p
}

/// # Safety
/// Copy an initialized vector or quaternion. Its extra lane may be
/// indeterminate. Both addresses must span 16 bytes and may alias.
pub unsafe fn assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { ptr::copy(src, dst, 16) }
    dst
}

// ContactInfo and RayContactInfo have trivial copy constructors and destructors. Their ABI includes
// padding, which must never be read as initialized, hashed or compared.
// Array::reserve uses the same aligned allocator as all other Bullet arrays.
type Entry<const N: usize> = MaybeUninit<[u8; N]>;

/// # Safety
/// Pass storage for an uninitialized btAlignedObjectArray.
pub unsafe fn init_array(p: Ptr) {
    unsafe { p.cast::<Array<u8>>().write(Array::default()) }
}

/// # Safety
/// Pass a live array of trivial values exactly once at destruction.
pub unsafe extern "C" fn drop_array(p: Ptr) {
    unsafe { (*p.cast::<Array<u8>>()).clear() }
}

/// # Safety
/// Pass a live btAlignedObjectArray.
pub unsafe fn array_len(p: Ptr) -> i32 {
    unsafe { (*p.cast::<Array<u8>>()).len }
}

/// # Safety
/// Pass a live array with stride N, and an index within the current length.
/// The address is invalidated by reallocation and destruction.
pub unsafe fn array_at<const N: usize>(p: Ptr, index: i32) -> Ptr {
    unsafe {
        let array = p.cast::<Array<Entry<N>>>();
        assert!((0..(*array).len).contains(&index));
        (*array).data.add(index as usize).cast()
    }
}

/// # Safety
/// Pass a writable array of trivially copyable N-byte values. The entry
/// must be readable before the array grows and may belong to the array.
pub unsafe fn array_push<const N: usize>(p: Ptr, value: Ptr) {
    unsafe {
        let item = value.cast::<Entry<N>>().read();
        (*p.cast::<Array<Entry<N>>>()).push(item)
    }
}
