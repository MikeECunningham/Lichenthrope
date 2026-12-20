//! Ownership of Graphics/skeleton.h. Game worlds, null constraints and
//! physics bodies are borrowed. Each skeleton owns its collision world,
//! IK index, vertex masks, container storage, and one skeleton reference.
// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
use crate::{
    Ptr,
    asset::assetref,
    view::{
        allocations,
        nodes::{Array, Chains, Entries, Field, Int, Ordered, Word, record},
        records::{
            animation::Flags,
            geometry::{Bone, Joint},
        },
        unique,
    },
};

#[repr(transparent)]
struct CollisionWorld(Ptr);
impl Field for CollisionWorld {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { unique::empty(p) }
    }
    unsafe fn copy(_: Ptr, _: Ptr) {
        unreachable!("collision worlds are not copyable")
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { unique::adopt(p, unique::release(src)) }
    }
    unsafe fn release(p: Ptr) {
        unsafe { allocations::world::destroy(p) }
    }
}

record!(Storage,360,{
    world:Word,phys_id:Ordered<Word,Int>, shapes:Array<8>, collision:CollisionWorld,
    parents:Array<4>, physics_bones:Entries<Bone>, joints:Entries<Joint>, points:Array<12>,
    bones:Array<24>, nulls:Array<8>, has_verts:Flags, chains:Chains, fixed:Flags,
    skeleton:assetref::Skeleton,
});
const _: () = {
    use std::mem::offset_of;
    assert!(offset_of!(Storage, phys_id) == super::SKELETON_PHYS_ID);
    assert!(offset_of!(Storage, collision) == super::SKELETON_COL_BULLET_WORLD);
    assert!(offset_of!(Storage, chains) == super::SKELETON_SIMPLE_IK_BONES);
    assert!(offset_of!(Storage, skeleton) == super::SKELETON_SKELETON_ASSET_REF);
};
pub(crate) unsafe fn init(p: Ptr) {
    unsafe { Storage::init(p) }
}
pub(super) unsafe fn end(p: Ptr) {
    unsafe { Storage::release(p) }
}
