// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Pose work is split at the last read of shared scene state and the first
//! write to it. Only sample() runs on a worker. Animation events can run
//! user scripts, so read the state and clock *after* handling those events.

use super::*;
use crate::{blend::output, graphics::frame_timers::zone, text};

pub(super) unsafe fn prepare(rig: Ptr, dt: f32) {
    unsafe {
        let blood = rig.add(RIGGED_OBJECT_BLOOD_SURFACE);
        let time = ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>();
        if *time < *blood.add(BLOOD_SURFACE_SLEEP_TIME).cast::<f32>() {
            let _zone = zone(c"Update blood surface");
            ffi::blood_surface_update(blood, *rig.add(OBJECT_SCENEGRAPH).cast::<Ptr>(), dt);
        }
        let player = rig.add(RIGGED_OBJECT_ANIM_CLIENT);
        {
            let _zone = zone(c"Update anim client");
            ffi::animation_client_update(player, dt);
        }
        {
            let _zone = zone(c"HandleAnimationEvents");
            rigged_object_handle_animation_events(rig, player);
        }
        let last_draw = (!crate::timeline::active())
            .then(|| *rig.add(RIGGED_OBJECT_LAST_DRAW_TIME).cast::<f32>());
        let animated = *rig.add(RIGGED_OBJECT_ANIMATED).cast::<bool>();
        let plan = transition::prepare(
            pose_clock(rig),
            animated,
            *rig.add(RIGGED_OBJECT_FIRST_RAGDOLL_FRAME).cast::<bool>(),
            *rig.add(RIGGED_OBJECT_TWIST_DONE).cast::<bool>(),
            *rig.add(RIGGED_OBJECT_STATIC_CHAR).cast::<bool>(),
            !view::elements::<28>(rig.add(RIGGED_OBJECT_CACHED_ANIMATION_FRAME_BONE_MATRICES))
                .is_empty(),
            transition::recent(*time, last_draw),
        );
        if !animated {
            ragdoll_items(rig, plan.twist);
        }
        *rig.add(RIGGED_OBJECT_TWIST_DONE).cast::<bool>() = false;
        set_pose_clock(rig, plan.clock);
        *rig.add(RIGGED_OBJECT_POSE_STEP) = plan.step;
        *rig.add(RIGGED_OBJECT_POSE_COMPUTE).cast::<bool>() = plan.sample;
        *rig.add(RIGGED_OBJECT_POSE_DRAWN_RECENTLY).cast::<bool>() = plan.recent;
        if plan.step == K_POSE_NONE {
            return;
        }
        for target in view::elements::<496>(rig.add(RIGGED_OBJECT_MORPH_TARGETS)).iter() {
            ffi::morph_target_update_for_interpolation(target);
        }
        if plan.step == K_POSE_ANIMATED {
            rigged_object_handle_lip_sync_morph_targets(rig, dt);
        }
        // Populate the shared retarget cache before dispatching any jobs.
        ffi::prepare_retarget_skeletons(ffi::animation_client_get_retarget_new(player));
    }
}
unsafe fn ragdoll_items(rig: Ptr, twist: bool) {
    unsafe {
        let _zone = zone(c"Update ragdoll");
        let skeleton = rig.add(RIGGED_OBJECT_SKELETON);
        if twist {
            ffi::skeleton_update_twist_bones(skeleton, true);
        }
        *rig.add(RIGGED_OBJECT_FIRST_RAGDOLL_FRAME).cast::<bool>() = false;
        let held = rig
            .add(RIGGED_OBJECT_ATTACHED_ITEMS)
            .add(ATTACHED_ITEMS_ITEMS);
        view::list::visit(held, |item| {
            update_attached_item_ragdoll(item, skeleton, rig.add(RIGGED_OBJECT_WEAPON_OFFSET))
        });
        let stuck = rig.add(RIGGED_OBJECT_STUCK_ITEMS).add(ATTACHED_ITEMS_ITEMS);
        if view::list::empty(stuck) {
            return;
        }
        let bones = view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES));
        if let Some(root) = bones.iter().next() {
            let body = *root.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>();
            if body.is_null() {
                return;
            }
            view::list::visit(stuck, |item| {
                if ffi::bullet_object_is_active(body) {
                    let object = ffi::item_object_script_reader_get(item.add(ATTACHED_ITEM_ITEM));
                    if !object.is_null() {
                        ffi::item_object_wake_up_physics(object);
                    }
                }
            });
        }
    }
}

pub(super) unsafe fn sample(rig: Ptr) {
    unsafe {
        let step = *rig.add(RIGGED_OBJECT_POSE_STEP);
        if step == K_POSE_NONE || !*rig.add(RIGGED_OBJECT_POSE_COMPUTE).cast::<bool>() {
            return;
        }
        let frame = rig.add(RIGGED_OBJECT_POSE_OUTPUT);
        output::destroy(frame);
        view::initial::anim_output(frame);
        ffi::animation_client_get_matrices(
            rig.add(RIGGED_OBJECT_ANIM_CLIENT),
            frame,
            rig.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS),
        );
        if step != K_POSE_ANIMATED {
            return;
        }
        let weapons = rig.add(RIGGED_OBJECT_WEAP_ANIM_INFO_MAP);
        output::assign_weapons(weapons, frame.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
        ffi::vector_assign_2(
            rig.add(RIGGED_OBJECT_UNMODIFIED_TRANSFORMS),
            frame.add(ANIM_OUTPUT_UNMODIFIED_MATRICES),
        );
        let world = apply_pose(rig, true);
        let scale = *rig.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>();
        for path in view::elements::<120>(frame.add(ANIM_OUTPUT_IK_BONES)).iter() {
            transition::attach(
                &world,
                &mut *path.add(BLENDED_BONE_PATH_TRANSFORM).cast(),
                scale,
                None,
            );
        }
        view::tree::visit(weapons, |entry| {
            let info = entry.add(PAIR_SECOND_4);
            let relative = *info.add(WEAP_ANIM_INFO_RELATIVE_ID).cast::<i32>() != -1;
            transition::attach(
                &world,
                &mut *info.add(WEAP_ANIM_INFO_BONE_TRANSFORM).cast(),
                1.,
                relative.then(|| &mut *info.add(WEAP_ANIM_INFO_MATRIX).cast()),
            );
        });
        morphs(rig, false, 1.);
        let status = rig.add(RIGGED_OBJECT_STATUS_KEYS);
        ffi::map_clear(status);
        for key in view::elements::<40>(frame.add(ANIM_OUTPUT_STATUS_KEYS)).iter() {
            transition::key(
                &mut *ffi::map_at_2(status, key.add(STATUS_KEY_BLEND_LABEL)).cast::<f32>(),
                *key.add(STATUS_KEY_BLEND_WEIGHT).cast::<f32>(),
                *key.add(STATUS_KEY_BLEND_WEIGHT_WEIGHT).cast::<f32>(),
                false,
                1.,
            );
        }
        ffi::vector_assign_3(
            rig.add(RIGGED_OBJECT_BLENDED_BONE_PATHS),
            frame.add(ANIM_OUTPUT_IK_BONES),
        );
        ffi::vector_assign_2(
            rig.add(RIGGED_OBJECT_CACHED_ANIMATION_FRAME_BONE_MATRICES),
            rig.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES),
        );
    }
}

pub(super) unsafe fn morphs(rig: Ptr, ragdoll: bool, strength: f32) {
    unsafe {
        let frame = rig.add(RIGGED_OBJECT_POSE_OUTPUT);
        let keys = view::elements::<40>(frame.add(ANIM_OUTPUT_SHAPE_KEYS));
        if keys.is_empty() {
            return;
        }
        let targets = view::elements::<496>(rig.add(RIGGED_OBJECT_MORPH_TARGETS));
        // As in the source name map, the last target with a given byte
        // label wins. Keep key order for successive weighted updates.
        let mut named = std::collections::BTreeMap::new();
        for target in targets.iter() {
            named.insert(text::bytes(target.add(MORPH_TARGET_NAME)), target);
        }
        for key in keys.iter() {
            if let Some(target) = named.get(text::bytes(key.add(SHAPE_KEY_BLEND_LABEL))) {
                transition::key(
                    &mut *target.add(MORPH_TARGET_ANIM_WEIGHT).cast::<f32>(),
                    *key.add(SHAPE_KEY_BLEND_WEIGHT).cast::<f32>(),
                    *key.add(SHAPE_KEY_BLEND_WEIGHT_WEIGHT).cast::<f32>(),
                    ragdoll,
                    strength,
                );
            }
        }
    }
}

pub(super) unsafe fn commit(rig: Ptr) {
    unsafe {
        let step = *rig.add(RIGGED_OBJECT_POSE_STEP);
        if step != K_POSE_NONE {
            // Another character's script can enter or leave ragdoll after
            // preparation. Never drive the new bodies with the old sample.
            match transition::commit(step, *rig.add(RIGGED_OBJECT_ANIMATED).cast::<bool>()) {
                K_POSE_RAGDOLL => commit_ragdoll(rig),
                K_POSE_ANIMATED => commit_animation(rig),
                _ => {}
            }
            // FinalAnimationMatrixUpdate is allowed to change the interval.
            let current = *rig.add(RIGGED_OBJECT_CURR_ANIM_UPDATE_TIME).cast::<i32>();
            let period = *rig.add(RIGGED_OBJECT_ANIM_UPDATE_PERIOD).cast::<i32>();
            set_pose_clock(rig, transition::finish(current, period));
            rigged_object_update_collision_objects(rig);
            rigged_object_store_network_bones(rig);
            *rig.add(RIGGED_OBJECT_POSE_STEP) = K_POSE_NONE;
        }
        if *rig.add(RIGGED_OBJECT_ANIMATED).cast::<bool>() {
            let elapsed = rigged_object_get_time_since_last_anim_update(rig);
            let period = rigged_object_get_time_between_last_two_anim_updates(rig);
            for offset in [RIGGED_OBJECT_ATTACHED_ITEMS, RIGGED_OBJECT_STUCK_ITEMS] {
                let list = rig.add(offset).add(ATTACHED_ITEMS_ITEMS);
                view::list::visit(list, |item| {
                    ffi::item_object_script_reader_set_interp_info(
                        item.add(ATTACHED_ITEM_ITEM),
                        elapsed,
                        period,
                    );
                });
            }
        }
    }
}
unsafe fn commit_ragdoll(rig: Ptr) {
    unsafe {
        let _zone = zone(c"Update ragdoll animation");
        let frame = rig.add(RIGGED_OBJECT_POSE_OUTPUT);
        if view::elements::<28>(frame.add(ANIM_OUTPUT_MATRICES)).is_empty() {
            return;
        }
        apply_pose(rig, false);
        let strength = *rig.add(RIGGED_OBJECT_RAGDOLL_STRENGTH).cast::<f32>();
        measure::joints(rig, strength);
        ffi::skeleton_refresh_fixed_joints(
            rig.add(RIGGED_OBJECT_SKELETON),
            rig.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES),
        );
        morphs(rig, true, strength);
    }
}
unsafe fn commit_animation(rig: Ptr) {
    unsafe {
        let _zone = zone(c"Update animation");
        if !*rig.add(RIGGED_OBJECT_POSE_COMPUTE).cast::<bool>() {
            ffi::vector_assign_2(
                rig.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES),
                rig.add(RIGGED_OBJECT_CACHED_ANIMATION_FRAME_BONE_MATRICES),
            );
        }
        trace_pose(rig, "animation");
        let mut period = *rig.add(RIGGED_OBJECT_ANIM_UPDATE_PERIOD).cast::<i32>();
        if !*rig.add(RIGGED_OBJECT_POSE_DRAWN_RECENTLY).cast::<bool>() {
            period = period.wrapping_neg();
        }
        let storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = storage.create(|dst| ffi::init_as_arglist(dst));
        ffi::as_arglist_add(args, (&raw mut period).cast());
        let callback = |method: usize| {
            ffi::as_context_call_script_function_2(
                *rig.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                *rig.add(RIGGED_OBJECT_AS_FUNCS).add(method).cast::<i32>(),
                args,
            );
        };
        {
            let _zone = zone(c"Angelscript FinalAnimationMatrixUpdate()");
            callback(FINAL_ANIMATION_MATRIX_UPDATE);
        }
        trace_pose(rig, "final");
        dynamics::drive(rig);
        rigged_object_update_attached_items(rig);
        let _zone = zone(c"Angelscript FinalAttachedItemUpdate()");
        callback(FINAL_ATTACHED_ITEM_UPDATE);
    }
}
