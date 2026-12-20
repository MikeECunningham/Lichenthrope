// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Positions of wielded, carried and embedded items. Animation can override
//! a grip only with a complete retargeting pair and a valid relative frame.
use super::*;
use crate::rig::draw::{self, Clip};
use crate::view::tree::lookup::Key;

type Matrix = [f32; 16];

unsafe fn frame(skeleton: Ptr, id: i32) -> Option<Matrix> {
    unsafe {
        let bones = view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES));
        if id as u64 >= bones.len() {
            return None;
        }
        let body = bones
            .get(id as u64)
            .add(PHYSICS_BONE_BULLET_OBJECT)
            .cast::<Ptr>()
            .read();
        if body.is_null() {
            return None;
        }
        let mut m = [0.0f32; 16];
        ffi::bullet_object_get_transform(m.as_mut_ptr().cast(), body);
        Some(m)
    }
}

unsafe fn place(item: Ptr, pose: Matrix, ragdoll: bool) {
    unsafe {
        // Initialize both ends of the interpolation window on first use.
        let stamp = || {
            let mut value = pose;
            ffi::item_object_script_reader_set_physics_transform(item, value.as_mut_ptr().cast());
        };
        stamp();
        let fresh = item.add(ITEM_OBJECT_SCRIPT_READER_JUST_CREATED);
        if fresh.read() != 0 {
            stamp();
            fresh.write(0);
        }
        if ragdoll {
            ffi::item_object_script_reader_set_interp_info(item, 1, 1);
        }
    }
}

unsafe fn offset(map: Ptr, mut id: i32) -> Option<Matrix> {
    unsafe {
        let entry = Key::Signed.pair(map, (&raw mut id).cast())?;
        Some(entry.add(PAIR_SECOND_3).cast::<Matrix>().read())
    }
}

pub(super) struct Animation {
    pub scale: f32,
    pub tracks: Ptr,
    pub retarget: Ptr,
}
impl Animation {
    unsafe fn clip(&self, skeleton: Ptr, mut id: i32) -> Option<Clip> {
        unsafe {
            let entry = Key::Signed.pair(self.tracks, (&raw mut id).cast())?;
            let target = offset(self.retarget, id)?;
            let info = entry.add(PAIR_SECOND_4);
            let relative = info.add(WEAP_ANIM_INFO_RELATIVE_ID).cast::<i32>().read();
            let parent = if relative == -1 {
                None
            } else {
                Some(frame(skeleton, relative)?)
            };
            Some(Clip {
                animation: info.add(WEAP_ANIM_INFO_MATRIX).cast::<Matrix>().read(),
                weight: info.add(WEAP_ANIM_INFO_WEIGHT).cast::<f32>().read(),
                parent,
                target,
            })
        }
    }
}

pub(super) unsafe fn held(
    attached: Ptr,
    skeleton: Ptr,
    offsets: Ptr,
    animation: Option<Animation>,
) {
    unsafe {
        let bone = attached.add(ATTACHED_ITEM_BONE_ID).cast::<i32>().read();
        let Some(body) = frame(skeleton, bone) else {
            return;
        };
        let item = attached.add(ATTACHED_ITEM_ITEM);
        let object = ffi::item_object_script_reader_get(item);
        if object.is_null() {
            return;
        }
        let id = ffi::object_get_id(object);
        let Some(offset) = offset(offsets, id) else {
            return;
        };
        let clip = animation.as_ref().and_then(|a| {
            if ffi::item_object_state(object) == K_WIELDED {
                a.clip(skeleton, id)
            } else {
                None
            }
        });
        let scale = animation.as_ref().map_or(1., |a| a.scale);
        let pose = draw::item(&body, offset, scale, true, clip);
        place(item, pose, animation.is_none());
    }
}

pub(super) unsafe fn embedded(attached: Ptr, skeleton: Ptr, animated: bool) {
    unsafe {
        let bone = attached.add(ATTACHED_ITEM_BONE_ID).cast::<i32>().read();
        let Some(body) = frame(skeleton, bone) else {
            return;
        };
        let offset = attached.add(ATTACHED_ITEM_REL_MAT).cast::<Matrix>().read();
        let pose = draw::item(&body, offset, 1., false, None);
        place(attached.add(ATTACHED_ITEM_ITEM), pose, !animated);
    }
}
