// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Body handles and script arguments are borrowed for one call. Always
//! copy input transforms and endpoints before editing an animation pose.
//! Scripts may pass a reference to a field of that same pose.
use super::*;
use crate::graphics::skeleton::find_chain;
use crate::movement::{Vec3, affine::IDENTITY};
use crate::rig::{Chain, ik};

struct ChainView<'a> {
    parents: &'a [i32],
    bones: view::Elements<112>,
    chain: Chain,
}

unsafe fn chain<'a>(s: Ptr, label: &[u8]) -> Option<ChainView<'a>> {
    unsafe {
        Some(ChainView {
            chain: find_chain(s, label)?,
            parents: view::elements::<4>(s.add(SKELETON_PARENTS)).read_slice::<i32>(),
            bones: view::elements(s.add(SKELETON_PHYSICS_BONES)),
        })
    }
}
impl ChainView<'_> {
    fn member(&self, depth: i32) -> Option<usize> {
        crate::rig::chain_member(self.parents, self.chain.tip, depth)
    }
    fn body(&self, i: usize) -> Option<Ptr> {
        if i >= self.bones.len() as usize {
            return None;
        }
        let b = unsafe {
            self.bones
                .get(i as u64)
                .add(PHYSICS_BONE_BULLET_OBJECT)
                .cast::<Ptr>()
                .read()
        };
        (!b.is_null()).then_some(b)
    }
    fn matrix(&self, i: usize) -> Option<[f32; 16]> {
        let mut result = [0.0f32; 16];
        unsafe {
            ffi::bullet_object_get_transform(result.as_mut_ptr().cast(), self.body(i)?);
        }
        Some(result)
    }
    fn point(&self, i: usize) -> Option<Vec3> {
        let mut result = Vec3::ZERO;
        unsafe {
            ffi::bullet_object_get_position(self.body(i)?).store((&raw mut result).cast());
        }
        Some(result)
    }
}

pub(super) unsafe fn member(s: Ptr, label: &[u8], depth: i32) -> i32 {
    unsafe {
        chain(s, label)
            .and_then(|c| c.member(depth))
            .map_or(-1, |i| i as i32)
    }
}

pub(super) unsafe fn matrix(rig: Ptr, label: Ptr, which: Option<i32>) -> [f32; 16] {
    unsafe {
        let target = chain(
            rig.add(RIGGED_OBJECT_SKELETON),
            view::tree::lookup::bytes(label),
        );
        if let Some(which) = which {
            return target
                .and_then(|c| c.matrix(c.member(which)?))
                .unwrap_or(IDENTITY);
        }
        let Some(c) = target else { return [0.0; 16] };
        ik::average_matrix(c.parents, c.chain, |i| c.matrix(i))
    }
}

pub(super) unsafe fn point(rig: Ptr, label: Ptr, which: Option<i32>) -> Vec3 {
    unsafe {
        let Some(c) = chain(
            rig.add(RIGGED_OBJECT_SKELETON),
            view::tree::lookup::bytes(label),
        ) else {
            return Vec3::ZERO;
        };
        if let Some(which) = which {
            return c
                .member(which)
                .and_then(|i| c.point(i))
                .unwrap_or(Vec3::ZERO);
        }
        ik::average_point(c.parents, c.chain, |i| c.point(i))
    }
}

pub(super) unsafe fn rotate(rig: Ptr, a: Ptr, b: Ptr, first: i32, second: i32, weight: f32) {
    unsafe {
        let pose = view::elements::<28>(rig.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES));
        if pose.is_empty() {
            return;
        }
        let (a, b) = (a.cast::<Vec3>().read(), b.cast::<Vec3>().read());
        ik::match_limb(
            pose.write_slice::<BoneTransform>(),
            a,
            b,
            first,
            second,
            weight,
        );
    }
}

pub(super) unsafe fn transform(rig: Ptr, transform: Ptr) {
    unsafe {
        let pose = view::elements::<28>(rig.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES));
        if pose.is_empty() {
            return;
        }
        let input = transform.cast::<BoneTransform>().read();
        for bone in pose.write_slice::<BoneTransform>() {
            *bone = input.compose(*bone);
        }
    }
}
