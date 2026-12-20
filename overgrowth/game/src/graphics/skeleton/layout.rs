// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Physical mass and skin visibility are resolved from different streams.
//! Keep the unmodified display mass of each bone for animation sampling.
use super::*;
use crate::rig;
use crate::view::vector::bits;

pub(super) unsafe fn load(s: Ptr, data: Ptr) {
    unsafe {
        let bones = view::elements::<24>(s.add(SKELETON_BONES));
        let bodies = view::elements::<112>(s.add(SKELETON_PHYSICS_BONES));
        let count = bones.len();
        let mut root = -1i32;
        let hierarchy = s.add(SKELETON_PARENTS);
        ffi::vector_assign_2(hierarchy, data.add(SKELETON_FILE_DATA_HIER_PARENTS));
        ffi::vector_resize_2(hierarchy, count, (&raw mut root).cast());
        let parents = view::elements::<4>(hierarchy).read_slice::<i32>();
        let tip = |label| assembly::chain(s, label).tip;
        let toes = [tip(c"left_leg"), tip(c"right_leg")];
        let hands = [tip(c"leftarm"), tip(c"rightarm")];
        let ids = view::elements::<16>(data.add(SKELETON_FILE_DATA_MODEL_BONE_IDS))
            .read_slice::<[f32; 4]>();
        let weights = view::elements::<16>(data.add(SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS))
            .read_slice::<[f32; 4]>();
        let visible = rig::visibility(count as usize, ids, weights);

        let source = view::elements::<48>(data.add(SKELETON_FILE_DATA_JOINTS));
        let pairs = (0..source.len()).filter_map(|i| {
            let joint = source.get(i);
            (joint.add(JOINT_DATA_TYPE).cast::<u32>().read() == FIXED_JOINT)
                .then(|| joint.add(JOINT_DATA_BONE_ID).cast::<[i32; 2]>().read())
        });
        let masses: Vec<_> = (0..count)
            .map(|i| bones.get(i).add(BONE_MASS).cast::<f32>().read())
            .collect();
        let (physics, fixed) = rig::body_masses(parents, &masses, toes, hands, pairs);
        for (i, mass) in physics.into_iter().take(bodies.len() as usize).enumerate() {
            bodies
                .get(i as u64)
                .add(PHYSICS_BONE_PHYSICS_MASS)
                .cast::<f32>()
                .write(mass);
        }
        bits::replace(s.add(SKELETON_FIXED_OBJ), &fixed);
        bits::replace(s.add(SKELETON_HAS_VERTS_ASSIGNED), &visible);
    }
}

pub(super) unsafe fn anchor(s: Ptr, selection: Ptr) -> Option<u64> {
    unsafe {
        let selected = view::elements::<4>(selection.add(SELECTED_JOINT_BONES)).read_slice::<i32>();
        let bones = view::elements::<24>(s.add(SKELETON_BONES));
        let ends = |index: i32| {
            let id = index as u64;
            (id < bones.len()).then(|| bones.get(id).add(BONE_POINTS).cast::<[i32; 2]>().read())
        };
        let [first, second, ..] = selected else {
            return None;
        };
        let parents = view::elements::<4>(s.add(SKELETON_PARENTS)).read_slice::<i32>();
        let point = rig::anchor(ends(*first)?, ends(*second)?, parents) as u64;
        (point < view::elements::<12>(s.add(SKELETON_POINTS)).len()).then_some(point)
    }
}
