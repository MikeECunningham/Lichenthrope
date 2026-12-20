//! Asset/Asset/animation from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: animation.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/animation.rs"]
mod ffi;
#[path = "animation/file.rs"]
pub mod file;
use super::skeletonasset::{
    SKELETON_FILE_DATA_BONE_ENDS, SKELETON_FILE_DATA_BONE_MATS, SKELETON_FILE_DATA_BONE_PARENTS,
    SKELETON_FILE_DATA_HIER_PARENTS, SKELETON_FILE_DATA_OLD_MODEL_CENTER,
    SKELETON_FILE_DATA_POINTS, SKELETON_FILE_DATA_SIMPLE_IK_BONES, SKELETON_FILE_DATA_SYMMETRY,
};
use crate::blend::retarget::{self, Ik, Rigs, Skeleton, Tracks};
use crate::blend::{self, Frame, Pose, PoseMut};
use crate::movement::BoneTransform;
use crate::movement::Vec3;
use crate::{NULL, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};
pub(crate) use file::animation_read_from_file;

const ANIMATION_SUB_ERROR: usize = 56;
const ANIMATION_KEYFRAMES: usize = 64;
const KEYFRAME_BONE_MATS: usize = 0;
const KEYFRAME_USES_IK: usize = 48;
const KEYFRAME_IK_BONES: usize = 184;
const IK_BONE_BONE_PATH: usize = 0;
const KEYFRAME_TIME: usize = 368;
const KEYFRAME_ROTATION: usize = 336;
const KEYFRAME_CENTER_OFFSET: usize = 324;
const KEYFRAME_USE_MOBILITY: usize = 256;
const KEYFRAME_MOBILITY_MAT: usize = 260;
const KEYFRAME_INVERT_BONE_MATS: usize = 24;
const KEYFRAME_WEIGHTS: usize = 88;
const KEYFRAME_WEAPON_MATS: usize = 112;
const KEYFRAME_WEAPON_RELATIVE_ID: usize = 136;
const KEYFRAME_WEAPON_RELATIVE_WEIGHT: usize = 160;
const KEYFRAME_EVENTS: usize = 344;
const ANIMATION_EVENT_WHICH_BONE: usize = 0;
const ANIMATION_EVENT_EVENT_STRING: usize = 8;
const IK_BONE_LABEL: usize = 24;
const KEYFRAME_SHAPE_KEYS: usize = 208;
const SHAPE_KEY_WEIGHT: usize = 0;
const SHAPE_KEY_LABEL: usize = 8;
const KEYFRAME_STATUS_KEYS: usize = 232;
const STATUS_KEY_WEIGHT: usize = 0;
const STATUS_KEY_LABEL: usize = 8;
const ANIMATION_LENGTH: usize = 60;
const ANIMATION_LOOPING: usize = 88;
const ANIM_OUTPUT_MATRICES: usize = 120;
const ANIM_OUTPUT_PHYSICS_WEIGHTS: usize = 144;
const SIMPLE_IK_BONE_BONE_ID: usize = 0;
const SIMPLE_IK_BONE_CHAIN_LENGTH: usize = 4;
const PAIR_SECOND_2: usize = 32;
const ANIM_INPUT_RETARGET_NEW: usize = 24;
const ANIM_OUTPUT_WEAPON_MATRICES: usize = 0;
const ANIM_OUTPUT_WEAPON_RELATIVE_IDS: usize = 96;
const ANIM_OUTPUT_IK_BONES: usize = 168;
const BLENDED_BONE_PATH_IK_BONE: usize = 0;
const BLENDED_BONE_PATH_TRANSFORM: usize = 60;
const ANIM_INPUT_PARENTS: usize = 8;
const ANIM_INPUT_MIRRORED: usize = 16;
const ANIM_OUTPUT_STATUS_KEYS: usize = 216;
const STATUS_KEY_BLEND_LABEL: usize = 8;
const ANIM_OUTPUT_SHAPE_KEYS: usize = 192;
const SHAPE_KEY_BLEND_LABEL: usize = 8;
const ANIM_OUTPUT_DELTA_ROTATION: usize = 372;
const ANIM_OUTPUT_ROTATION: usize = 284;
const ANIM_OUTPUT_CENTER_OFFSET: usize = 272;
const ANIM_OUTPUT_DELTA_OFFSET: usize = 360;
const ANIM_OUTPUT_WEAPON_WEIGHTS: usize = 48;
const ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS: usize = 24;
const ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS: usize = 72;
const BLENDED_BONE_PATH_WEIGHT: usize = 56;
const PAIR_SECOND_3: usize = 32;
const SHAPE_KEY_BLEND_WEIGHT_WEIGHT: usize = 4;
const SHAPE_KEY_BLEND_WEIGHT: usize = 0;
const PAIR_SECOND_4: usize = 32;
const STATUS_KEY_BLEND_WEIGHT_WEIGHT: usize = 4;
const STATUS_KEY_BLEND_WEIGHT: usize = 0;
const PAIR_SECOND_5: usize = 32;
const ANIM_OUTPUT_WEAP_ANIM_INFO_MAP: usize = 288;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_6: usize = 4;
const WEAP_ANIM_INFO_WEIGHT: usize = 8;
const WEAP_ANIM_INFO_BONE_TRANSFORM: usize = 12;
const WEAP_ANIM_INFO_RELATIVE_ID: usize = 0;
const WEAP_ANIM_INFO_RELATIVE_WEIGHT: usize = 4;
const ANIMATION_CONFIG_K_DISABLE_INTERPOLATION: usize = 3;
const ANIM_OUTPUT_OLD_PATH: usize = 240;
const ASSET_PATH: usize = 16;
const ANIMATION_MODSOURCE: usize = 92;
const NORMALIZED_ANIMATION_EVENT_EVENT: usize = 0;
const NORMALIZED_ANIMATION_EVENT_ANIM_ID: usize = 44;
const NORMALIZED_ANIMATION_EVENT_TIME: usize = 40;
const FATAL: u32 = 32u32;
const WARNING: u32 = 8u32;
const ERROR: u32 = 16u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;

// Animation::Animation
pub(crate) unsafe extern "C" fn initialize_animation_animation(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(ANIMATION_SUB_ERROR).cast::<i32>() = 0i32;
        ffi::animation_clear(this);
    }
}

// SwitchStringRightLeft
pub(crate) unsafe extern "C" fn switch_string_right_left(the_string: Ptr) {
    unsafe {
        let mut index: u64 = 0i32 as u64;
        'cycle_1: while 1i32 != 0i32 {
            let mut left_index: u64 = 0u64;
            let mut right_index: u64 = 0u64;
            right_index = ffi::basic_string_find(the_string, c_text(c"right"), index);
            left_index = ffi::basic_string_find(the_string, c_text(c"left"), index);
            if (left_index == 18446744073709551615u64) && (right_index == 18446744073709551615u64) {
                break 'cycle_1;
            }
            let mut choose_left: bool = false;
            if left_index == 18446744073709551615u64 {
                choose_left = false;
            } else {
                if right_index == 18446744073709551615u64 {
                    choose_left = true;
                } else {
                    choose_left = left_index < right_index;
                }
            }
            if choose_left {
                ffi::basic_string_replace(the_string, left_index, 4i32 as u64, c_text(c"right"));
                index = left_index.wrapping_add(5i32 as u64);
            } else {
                ffi::basic_string_replace(the_string, right_index, 5i32 as u64, c_text(c"left"));
                index = right_index.wrapping_add(4i32 as u64);
            }
        }
    }
}

// SwitchStringRL
pub(crate) unsafe extern "C" fn switch_string_rl(the_string: Ptr) {
    unsafe {
        let end: u64 = view::characters(the_string).len();
        if end < (2i32 as u64) {
            return;
        }
        if ((*(view::characters(the_string).get(end.wrapping_sub(1i32 as u64))).cast::<i8>()
            as i32)
            == (108i8 as i32))
            && ((*(view::characters(the_string).get(end.wrapping_sub(2i32 as u64))).cast::<i8>()
                as i32)
                == (95i8 as i32))
        {
            *(view::characters(the_string).get(end.wrapping_sub(1i32 as u64))).cast::<i8>() = 114i8;
        } else {
            if ((*(view::characters(the_string).get(end.wrapping_sub(1i32 as u64))).cast::<i8>()
                as i32)
                == (114i8 as i32))
                && ((*(view::characters(the_string).get(end.wrapping_sub(2i32 as u64))).cast::<i8>()
                    as i32)
                    == (95i8 as i32))
            {
                *(view::characters(the_string).get(end.wrapping_sub(1i32 as u64))).cast::<i8>() =
                    108i8;
            }
        }
    }
}

// Retargeted poses can run concurrently. Pin each immutable skeleton for
// the *session*, then release its AssetRef before unloading the manager. A
// stable box also keeps AssetRef at its construction address during inserts.
use std::collections::BTreeMap;
use std::sync::RwLock;
type SkeletonCache = BTreeMap<Vec<u8>, std::pin::Pin<Box<Storage<16>>>>;
static SKELETONS: RwLock<SkeletonCache> = RwLock::new(BTreeMap::new());

unsafe fn skeleton_data(asset: &Storage<16>) -> Ptr {
    // Both methods are const. The manager owns the data and retains it
    // while the cache holds its reference, including after unlocking.
    unsafe { ffi::skeleton_asset_get_data(ffi::asset_ref_get(asset.address())) }
}

/// The path borrows a std::string for this call only. A skeleton is prepared
/// on the main thread before the pose tasks need it. Keep the original
/// synchronous fallback for content that references an unprepared rig.
unsafe fn retarget_skeleton(path: Ptr) -> Ptr {
    let name = unsafe { view::characters(path) };
    let key = unsafe { std::slice::from_raw_parts(name.first, name.len() as usize) };
    if let Some(asset) = SKELETONS.read().expect("rig cache").get(key) {
        return unsafe { skeleton_data(asset) };
    }
    let mut cache = SKELETONS.write().expect("rig cache");
    if let Some(asset) = cache.get(key) {
        return unsafe { skeleton_data(asset) };
    }
    let mut asset = Box::pin(Storage::<16>::new(Some(ffi::drop_asset_ref)));
    unsafe {
        let manager = ffi::engine_get_asset_manager(ffi::engine_instance());
        asset
            .as_mut()
            .create(|dst| ffi::asset_manager_load_sync(dst, manager, path));
        let data = skeleton_data(&asset);
        cache.insert(key.to_owned(), asset);
        data
    }
}

/// # Safety
/// Drain pose jobs and dispose all scenes before releasing these references.
pub(crate) unsafe fn release_retarget_cache() {
    let cached = std::mem::take(&mut *SKELETONS.write().expect("rig cache"));
    drop(cached);
}

// PrepareRetargetSkeletons
pub(crate) unsafe extern "C" fn prepare_retarget_skeletons(retarget_new: Ptr) {
    unsafe {
        static mut all_known: bool = false;
        if !all_known {
            all_known = true;
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let range2: Ptr = tmp.create(|dst| {
                    ffi::animation_retargeter_skeleton_files(
                        dst,
                        ffi::animation_retargeter_instance(),
                    );
                });
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let file: Ptr = view::cursor(begin2);
                        {
                            retarget_skeleton(file);
                        }
                    }
                    view::advance_cursor(begin2, 32);
                }
            }
        }
        if !view::characters(retarget_new).is_empty() {
            retarget_skeleton(retarget_new);
            retarget_skeleton(ffi::animation_retargeter_get_skeleton_file(
                ffi::animation_retargeter_instance(),
                retarget_new,
            ));
        }
    }
}

// Animation::LocalFromNormalized
pub(crate) unsafe extern "C" fn animation_local_from_normalized(
    this: Ptr,
    normalized_time: f32,
) -> f32 {
    unsafe { blend::local(normalized_time, *this.add(ANIMATION_LENGTH).cast::<i32>()) }
}

// These views last only until the next resize or callback. A sample never
// copies whole keyframes or constructs an intermediate native pose.
unsafe fn frame_view<'a>(key: Ptr) -> Frame<'a> {
    unsafe {
        Frame {
            bones: view::elements::<28>(key.add(KEYFRAME_BONE_MATS)).read_slice(),
            inverse: view::elements::<28>(key.add(KEYFRAME_INVERT_BONE_MATS)).read_slice(),
            physics: view::elements::<4>(key.add(KEYFRAME_WEIGHTS)).read_slice(),
            center: key
                .add(KEYFRAME_CENTER_OFFSET)
                .cast::<crate::movement::Vec3>()
                .read(),
            rotation: key.add(KEYFRAME_ROTATION).cast::<f32>().read(),
        }
    }
}

unsafe fn pose_view<'a>(out: Ptr) -> Pose<'a> {
    unsafe {
        Pose {
            bones: view::elements::<28>(out.add(ANIM_OUTPUT_MATRICES)).read_slice(),
            physics: view::elements::<4>(out.add(ANIM_OUTPUT_PHYSICS_WEIGHTS)).read_slice(),
        }
    }
}

unsafe fn pose_output<'a>(out: Ptr) -> PoseMut<'a> {
    unsafe {
        PoseMut {
            bones: view::elements::<28>(out.add(ANIM_OUTPUT_MATRICES)).write_slice(),
            physics: view::elements::<4>(out.add(ANIM_OUTPUT_PHYSICS_WEIGHTS)).write_slice(),
        }
    }
}

// BlendSkeleton. Most callers provide independent AnimOutputs, but a
// script can reuse one as the destination. Snapshot only that input
// before resizing, then hold disjoint borrows during interpolation.
unsafe fn blend_skeleton(a: Ptr, b: Ptr, alpha: f32, additive: bool, result: Ptr) {
    unsafe {
        let snapshot = (a == result || b == result).then(|| {
            let p = pose_view(result);
            (p.bones.to_vec(), p.physics.to_vec())
        });
        let input = |ptr| {
            if ptr == result {
                let (bones, physics) = snapshot.as_ref().unwrap();
                Pose { bones, physics }
            } else {
                pose_view(ptr)
            }
        };
        let mut one = 1.0f32;
        let left = input(a);
        let right = input(b);
        ffi::vector_resize_2(result.add(ANIM_OUTPUT_MATRICES), left.bones.len() as u64);
        ffi::vector_resize_3(
            result.add(ANIM_OUTPUT_PHYSICS_WEIGHTS),
            left.physics.len().max(right.physics.len()) as u64,
            (&raw mut one).cast(),
        );
        blend::interpolate(left, right, alpha, additive, pose_output(result));
    }
}

// The immutable cache owns the skeleton and its string table. View the
// actual aligned rig fields checked by skeletonasset, with no copy of the
// source's matrices, chains or parents between samples.
unsafe fn skeleton_view<'a>(data: Ptr) -> Skeleton<'a> {
    unsafe {
        let chain = |name: &[u8]| -> (i32, i32) {
            let map = data.add(SKELETON_FILE_DATA_SIMPLE_IK_BONES);
            let Some(pair) = view::flat::bone_pair(map, name) else {
                return (-1, 0);
            };
            let bone = pair.add(PAIR_SECOND_2);
            (
                bone.add(SIMPLE_IK_BONE_BONE_ID).cast::<i32>().read(),
                bone.add(SIMPLE_IK_BONE_CHAIN_LENGTH).cast::<i32>().read(),
            )
        };
        let (left_leg, leg_depth) = chain(b"left_leg");
        let (tail, tail_depth) = chain(b"tail");
        let ends = view::elements::<4>(data.add(SKELETON_FILE_DATA_BONE_ENDS)).read_slice::<i32>();
        Skeleton {
            bind: view::elements::<64>(data.add(SKELETON_FILE_DATA_BONE_MATS)).read_slice(),
            points: view::elements::<12>(data.add(SKELETON_FILE_DATA_POINTS)).read_slice(),
            ends: ends.as_chunks::<2>().0,
            hierarchy: view::elements::<4>(data.add(SKELETON_FILE_DATA_HIER_PARENTS)).read_slice(),
            bone_parents: view::elements::<4>(data.add(SKELETON_FILE_DATA_BONE_PARENTS))
                .read_slice(),
            symmetry: view::elements::<4>(data.add(SKELETON_FILE_DATA_SYMMETRY)).read_slice(),
            center: data
                .add(SKELETON_FILE_DATA_OLD_MODEL_CENTER)
                .cast::<Vec3>()
                .read(),
            left_leg,
            right_leg: chain(b"right_leg").0,
            leg_depth,
            torso: chain(b"torso").0,
            tail,
            tail_depth,
        }
    }
}

unsafe fn pose_parents<'a>(input: Ptr) -> &'a [i32] {
    unsafe {
        let table = input.add(ANIM_INPUT_PARENTS).cast::<Ptr>().read();
        if table.is_null() {
            &[]
        } else {
            view::elements::<4>(table).read_slice()
        }
    }
}

unsafe fn ik_view<'a>(entry: Ptr) -> Ik<'a> {
    unsafe {
        let bone = entry.add(BLENDED_BONE_PATH_IK_BONE);
        let label = crate::text::bytes(bone.add(IK_BONE_LABEL));
        Ik {
            transform: &mut *entry.add(BLENDED_BONE_PATH_TRANSFORM).cast(),
            path: view::elements::<4>(bone.add(IK_BONE_BONE_PATH)).write_slice(),
            left: label == b"left_leg",
            right: label == b"right_leg",
        }
    }
}

unsafe fn flip_labels(out: Ptr, paths: view::Elements<120>) {
    unsafe {
        let status = view::elements::<40>(out.add(ANIM_OUTPUT_STATUS_KEYS));
        for i in 0..status.len() {
            switch_string_right_left(status.get(i).add(STATUS_KEY_BLEND_LABEL));
        }
        let shapes = view::elements::<40>(out.add(ANIM_OUTPUT_SHAPE_KEYS));
        for i in 0..shapes.len() {
            switch_string_rl(shapes.get(i).add(SHAPE_KEY_BLEND_LABEL));
        }
        for i in 0..paths.len() {
            switch_string_right_left(
                paths
                    .get(i)
                    .add(BLENDED_BONE_PATH_IK_BONE)
                    .add(IK_BONE_LABEL),
            );
        }
        *out.add(ANIM_OUTPUT_DELTA_ROTATION).cast::<f32>() *= -1.0;
        *out.add(ANIM_OUTPUT_ROTATION).cast::<f32>() *= -1.0;
    }
}

// Retarget
pub(crate) unsafe extern "C" fn retarget(in_value: Ptr, out_value: Ptr, old_path: Ptr) {
    unsafe {
        let _scope = crate::graphics::frame_timers::zone(c"Retargeting");
        let new_path = in_value.add(ANIM_INPUT_RETARGET_NEW);
        let source = skeleton_view(retarget_skeleton(old_path));
        let target = skeleton_view(retarget_skeleton(new_path));
        if source.left_leg < 0 || target.left_leg < 0 {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"\"left_leg\" not found in simple ik bones"),
            );
        }
        let count = target.bind.len() as u64;
        ffi::vector_resize_2(out_value.add(ANIM_OUTPUT_MATRICES), count);
        ffi::vector_resize_4(out_value.add(ANIM_OUTPUT_PHYSICS_WEIGHTS), count);
        let paths = view::elements::<120>(out_value.add(ANIM_OUTPUT_IK_BONES));
        let mirror = (*in_value.add(ANIM_INPUT_MIRRORED).cast::<bool>()).then(|| {
            let path = ffi::animation_retargeter_get_skeleton_file(
                ffi::animation_retargeter_instance(),
                new_path,
            );
            let rig = skeleton_view(retarget_skeleton(path));
            // Label changes must precede the left/right test in ik_view.
            flip_labels(out_value, paths);
            rig
        });
        let rigs = Rigs {
            source: &source,
            target: &target,
            mirror: mirror.as_ref(),
            same: crate::text::bytes(new_path) == crate::text::bytes(old_path),
        };
        let tracks = Tracks {
            items: view::elements::<28>(out_value.add(ANIM_OUTPUT_WEAPON_MATRICES)).write_slice(),
            relative: view::elements::<4>(out_value.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS))
                .write_slice(),
            ik: (0..paths.len()).map(|i| ik_view(paths.get(i))),
        };
        retarget::apply(
            rigs,
            pose_parents(in_value),
            pose_output(out_value),
            &mut *out_value.add(ANIM_OUTPUT_CENTER_OFFSET).cast(),
            tracks,
        );
    }
}

// mix
pub(crate) unsafe extern "C" fn mix(output: Ptr, a: Ptr, b: Ptr, alpha: f32) -> Ptr {
    unsafe {
        if !(view::elements::<28>(a.add(ANIM_OUTPUT_MATRICES)).len()
            == view::elements::<28>(b.add(ANIM_OUTPUT_MATRICES)).len())
        {
            {
                crate::logging::Line::new(FATAL, b"__", b"blend.cpp", 538)
                    .bytes(b"Failed assert \x22a.matrices.size() == b.matrices.size()\x22")
                    .newline();
            }
        }
        let result_2_storage = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_anim_output)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_anim_output(dst);
        });
        blend_skeleton(a, b, alpha, false, result_2);
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_4.create(|dst| {
                ffi::mix(
                    dst,
                    tmp_2.create(|dst| {
                        copy_bytes(a.add(ANIM_OUTPUT_CENTER_OFFSET), dst, 12);
                    }),
                    tmp_3.create(|dst| {
                        copy_bytes(b.add(ANIM_OUTPUT_CENTER_OFFSET), dst, 12);
                    }),
                    alpha,
                );
            }))
            .store(result_2.add(ANIM_OUTPUT_CENTER_OFFSET));
        }
        *result_2.add(ANIM_OUTPUT_ROTATION).cast::<f32>() = ffi::mix_2(
            *a.add(ANIM_OUTPUT_ROTATION).cast::<f32>(),
            *b.add(ANIM_OUTPUT_ROTATION).cast::<f32>(),
            alpha,
        );
        {
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_7.create(|dst| {
                ffi::mix(
                    dst,
                    tmp_5.create(|dst| {
                        copy_bytes(a.add(ANIM_OUTPUT_DELTA_OFFSET), dst, 12);
                    }),
                    tmp_6.create(|dst| {
                        copy_bytes(b.add(ANIM_OUTPUT_DELTA_OFFSET), dst, 12);
                    }),
                    alpha,
                );
            }))
            .store(result_2.add(ANIM_OUTPUT_DELTA_OFFSET));
        }
        *result_2.add(ANIM_OUTPUT_DELTA_ROTATION).cast::<f32>() = ffi::mix_2(
            *a.add(ANIM_OUTPUT_DELTA_ROTATION).cast::<f32>(),
            *b.add(ANIM_OUTPUT_DELTA_ROTATION).cast::<f32>(),
            alpha,
        );
        let num_weapon_bones: u64 = {
            crate::math::scalar::maximum::<u64>(
                view::elements::<28>(a.add(ANIM_OUTPUT_WEAPON_MATRICES)).len(),
                view::elements::<28>(b.add(ANIM_OUTPUT_WEAPON_MATRICES)).len(),
            )
        };
        ffi::vector_resize_2(result_2.add(ANIM_OUTPUT_WEAPON_MATRICES), num_weapon_bones);
        ffi::vector_resize_4(result_2.add(ANIM_OUTPUT_WEAPON_WEIGHTS), num_weapon_bones);
        ffi::vector_resize_4(
            result_2.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
            num_weapon_bones,
        );
        ffi::vector_resize_5(
            result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS),
            num_weapon_bones,
        );
        ffi::vector_resize_4(
            result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS),
            num_weapon_bones,
        );
        {
            let mut i: u64 = 0i32 as u64;
            while i < num_weapon_bones {
                {
                    if i >= view::elements::<28>(b.add(ANIM_OUTPUT_WEAPON_MATRICES)).len() {
                        ffi::bone_transform_assign(
                            view::elements::<28>(result_2.add(ANIM_OUTPUT_WEAPON_MATRICES)).get(i),
                            view::elements::<28>(a.add(ANIM_OUTPUT_WEAPON_MATRICES)).get(i),
                        );
                        *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_WEIGHTS)).get(i))
                            .cast::<f32>() =
                            *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_WEIGHTS)).get(i))
                                .cast::<f32>()
                                * (1.0f32 - alpha);
                        *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS))
                            .get(i))
                        .cast::<f32>() =
                            *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS)).get(i))
                                .cast::<f32>()
                                * (1.0f32 - alpha);
                        *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS))
                            .get(i))
                        .cast::<i32>() =
                            *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS)).get(i))
                                .cast::<i32>();
                        *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS))
                            .get(i))
                        .cast::<f32>() =
                            *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS))
                                .get(i))
                            .cast::<f32>();
                    } else {
                        if i >= view::elements::<28>(a.add(ANIM_OUTPUT_WEAPON_MATRICES)).len() {
                            ffi::bone_transform_assign(
                                view::elements::<28>(result_2.add(ANIM_OUTPUT_WEAPON_MATRICES))
                                    .get(i),
                                view::elements::<28>(b.add(ANIM_OUTPUT_WEAPON_MATRICES)).get(i),
                            );
                            *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_WEIGHTS))
                                .get(i))
                            .cast::<f32>() =
                                *(view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_WEIGHTS)).get(i))
                                    .cast::<f32>()
                                    * alpha;
                            *(view::elements::<4>(
                                result_2.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
                            )
                            .get(i))
                            .cast::<f32>() =
                                *(view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS))
                                    .get(i))
                                .cast::<f32>()
                                    * alpha;
                            *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS))
                                .get(i))
                            .cast::<i32>() =
                                *(view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS))
                                    .get(i))
                                .cast::<i32>();
                            *(view::elements::<4>(
                                result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS),
                            )
                            .get(i))
                            .cast::<f32>() =
                                *(view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS))
                                    .get(i))
                                .cast::<f32>();
                        } else {
                            {
                                let tmp_10 = std::pin::pin!(Storage::<28>::new(None));
                                ffi::bone_transform_assign_2(
                                    view::elements::<28>(result_2.add(ANIM_OUTPUT_WEAPON_MATRICES))
                                        .get(i),
                                    tmp_10.create(|dst| {
                                        ffi::mix_3(
                                            dst,
                                            view::elements::<28>(
                                                a.add(ANIM_OUTPUT_WEAPON_MATRICES),
                                            )
                                            .get(i),
                                            view::elements::<28>(
                                                b.add(ANIM_OUTPUT_WEAPON_MATRICES),
                                            )
                                            .get(i),
                                            alpha,
                                        );
                                    }),
                                );
                            }
                            *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_WEIGHTS))
                                .get(i))
                            .cast::<f32>() = ffi::mix_2(
                                *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_WEIGHTS)).get(i))
                                    .cast::<f32>(),
                                *(view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_WEIGHTS)).get(i))
                                    .cast::<f32>(),
                                alpha,
                            );
                            *(view::elements::<4>(
                                result_2.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
                            )
                            .get(i))
                            .cast::<f32>() = ffi::mix_2(
                                *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS))
                                    .get(i))
                                .cast::<f32>(),
                                *(view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS))
                                    .get(i))
                                .cast::<f32>(),
                                alpha,
                            );
                            *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS))
                                .get(i))
                            .cast::<i32>() = *(ffi::std_max_2(
                                view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS)).get(i),
                                view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS)).get(i),
                            ))
                            .cast::<i32>();
                            *(view::elements::<4>(
                                result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS),
                            )
                            .get(i))
                            .cast::<f32>() =
                                *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS))
                                    .get(i))
                                .cast::<f32>();
                        }
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        // Add ik bone paths from both sources, and adjust their weights
        {
            let ik_bones_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
            let ik_bones = ik_bones_storage.create(|dst| {
                ffi::init_map(dst);
            });
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::init_rb_tree_iterator(dst);
            });
            {
                let range1: Ptr = a.add(ANIM_OUTPUT_IK_BONES);
                let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1 = begin1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<120>(range1).first);
                });
                let end1_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1 = end1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<120>(range1).last);
                });
                while view::cursor(begin1) != view::cursor(end1) {
                    {
                        let ik_bone: Ptr = view::cursor(begin1);
                        {
                            let label: Ptr =
                                ik_bone.add(BLENDED_BONE_PATH_IK_BONE).add(IK_BONE_LABEL);
                            ffi::blended_bone_path_assign(ffi::map_at(ik_bones, label), ik_bone);
                            {
                                let place =
                                    ffi::map_at(ik_bones, label).add(BLENDED_BONE_PATH_WEIGHT);
                                *place.cast::<f32>() = *place.cast::<f32>() * (1.0f32 - alpha);
                            };
                        }
                    }
                    view::advance_cursor(begin1, 120);
                }
            }
            {
                let range1_2: Ptr = b.add(ANIM_OUTPUT_IK_BONES);
                let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_2 = begin1_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<120>(range1_2).first);
                });
                let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_2 = end1_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<120>(range1_2).last);
                });
                while view::cursor(begin1_2) != view::cursor(end1_2) {
                    {
                        let ik_bone_2: Ptr = view::cursor(begin1_2);
                        {
                            let label_2: Ptr =
                                ik_bone_2.add(BLENDED_BONE_PATH_IK_BONE).add(IK_BONE_LABEL);
                            {
                                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::rb_tree_iterator_assign(
                                    iter,
                                    tmp_11.create(|dst| {
                                        ffi::map_find(dst, ik_bones, label_2);
                                    }),
                                );
                            }
                            if {
                                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_equal_3(
                                    iter,
                                    tmp_12.create(|dst| {
                                        ffi::map_end(dst, ik_bones);
                                    }),
                                )
                            } {
                                ffi::blended_bone_path_assign(
                                    ffi::map_at(ik_bones, label_2),
                                    ik_bone_2,
                                );
                                {
                                    let place = ffi::map_at(ik_bones, label_2)
                                        .add(BLENDED_BONE_PATH_WEIGHT);
                                    *place.cast::<f32>() = *place.cast::<f32>() * alpha;
                                };
                            } else {
                                *ffi::map_at(ik_bones, label_2)
                                    .add(BLENDED_BONE_PATH_WEIGHT)
                                    .cast::<f32>() = *ffi::map_at(ik_bones, label_2)
                                    .add(BLENDED_BONE_PATH_WEIGHT)
                                    .cast::<f32>()
                                    + (*ik_bone_2.add(BLENDED_BONE_PATH_WEIGHT).cast::<f32>()
                                        * alpha);
                                {
                                    let tmp_13 = std::pin::pin!(Storage::<28>::new(None));
                                    ffi::bone_transform_assign_2(
                                        ffi::map_at(ik_bones, label_2)
                                            .add(BLENDED_BONE_PATH_TRANSFORM),
                                        tmp_13.create(|dst| {
                                            ffi::mix_3(
                                                dst,
                                                ffi::map_at(ik_bones, label_2)
                                                    .add(BLENDED_BONE_PATH_TRANSFORM),
                                                ik_bone_2.add(BLENDED_BONE_PATH_TRANSFORM),
                                                alpha,
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin1_2, 120);
                }
            }
            ffi::vector_resize_6(result_2.add(ANIM_OUTPUT_IK_BONES), ffi::map_size(ik_bones));
            {
                let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign(
                    iter,
                    tmp_14.create(|dst| {
                        ffi::map_begin(dst, ik_bones);
                    }),
                );
            }
            let mut index: i32 = 0i32;
            while {
                let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp_15.create(|dst| {
                        ffi::map_end(dst, ik_bones);
                    }),
                )
            } {
                {
                    ffi::blended_bone_path_assign(
                        view::elements::<120>(result_2.add(ANIM_OUTPUT_IK_BONES)).get(
                            ({
                                let previous = index;
                                index = index.wrapping_add(1i32);
                                previous
                            } as u64),
                        ),
                        ffi::rb_tree_iterator_star(iter).add(PAIR_SECOND_3),
                    );
                }
                ffi::rb_tree_iterator_next(iter);
            }
        }
        // Add shape keys from both sources, and adjust their weights
        {
            let shape_keys_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
            let shape_keys = shape_keys_storage.create(|dst| {
                ffi::init_map_2(dst);
            });
            let iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_2 = iter_2_storage.create(|dst| {
                ffi::init_rb_tree_iterator_2(dst);
            });
            // Add shape keys from A
            {
                let range1_3: Ptr = a.add(ANIM_OUTPUT_SHAPE_KEYS);
                let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_3 = begin1_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_3).first);
                });
                let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_3 = end1_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_3).last);
                });
                while view::cursor(begin1_3) != view::cursor(end1_3) {
                    {
                        let shape_key: Ptr = view::cursor(begin1_3);
                        {
                            let label_3: Ptr = shape_key.add(SHAPE_KEY_BLEND_LABEL);
                            ffi::shape_key_blend_assign(
                                ffi::map_at_2(shape_keys, label_3),
                                shape_key,
                            );
                            {
                                let place = ffi::map_at_2(shape_keys, label_3)
                                    .add(SHAPE_KEY_BLEND_WEIGHT_WEIGHT);
                                *place.cast::<f32>() = *place.cast::<f32>() * (1.0f32 - alpha);
                            };
                        }
                    }
                    view::advance_cursor(begin1_3, 40);
                }
            }
            // Merge shape keys from B
            {
                let range1_4: Ptr = b.add(ANIM_OUTPUT_SHAPE_KEYS);
                let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_4 = begin1_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_4).first);
                });
                let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_4 = end1_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_4).last);
                });
                while view::cursor(begin1_4) != view::cursor(end1_4) {
                    {
                        let shape_key_2: Ptr = view::cursor(begin1_4);
                        {
                            let label_4: Ptr = shape_key_2.add(SHAPE_KEY_BLEND_LABEL);
                            {
                                let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::rb_tree_iterator_assign_2(
                                    iter_2,
                                    tmp_16.create(|dst| {
                                        ffi::map_find_2(dst, shape_keys, label_4);
                                    }),
                                );
                            }
                            if {
                                let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_equal_4(
                                    iter_2,
                                    tmp_17.create(|dst| {
                                        ffi::map_end_2(dst, shape_keys);
                                    }),
                                )
                            } {
                                ffi::shape_key_blend_assign(
                                    ffi::map_at_2(shape_keys, label_4),
                                    shape_key_2,
                                );
                                {
                                    let place = ffi::map_at_2(shape_keys, label_4)
                                        .add(SHAPE_KEY_BLEND_WEIGHT_WEIGHT);
                                    *place.cast::<f32>() = *place.cast::<f32>() * alpha;
                                };
                            } else {
                                *ffi::map_at_2(shape_keys, label_4)
                                    .add(SHAPE_KEY_BLEND_WEIGHT)
                                    .cast::<f32>() = ffi::mix_2(
                                    *ffi::map_at_2(shape_keys, label_4)
                                        .add(SHAPE_KEY_BLEND_WEIGHT)
                                        .cast::<f32>(),
                                    *shape_key_2.add(SHAPE_KEY_BLEND_WEIGHT).cast::<f32>(),
                                    alpha,
                                );
                                *ffi::map_at_2(shape_keys, label_4)
                                    .add(SHAPE_KEY_BLEND_WEIGHT_WEIGHT)
                                    .cast::<f32>() = *ffi::map_at_2(shape_keys, label_4)
                                    .add(SHAPE_KEY_BLEND_WEIGHT_WEIGHT)
                                    .cast::<f32>()
                                    + (*shape_key_2
                                        .add(SHAPE_KEY_BLEND_WEIGHT_WEIGHT)
                                        .cast::<f32>()
                                        * alpha);
                            }
                        }
                    }
                    view::advance_cursor(begin1_4, 40);
                }
            }
            // Add shape keys from merging map into result array
            ffi::vector_resize_7(
                result_2.add(ANIM_OUTPUT_SHAPE_KEYS),
                ffi::map_size_2(shape_keys),
            );
            {
                let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign_2(
                    iter_2,
                    tmp_18.create(|dst| {
                        ffi::map_begin_2(dst, shape_keys);
                    }),
                );
            }
            let mut index_2: i32 = 0i32;
            while {
                let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    iter_2,
                    tmp_19.create(|dst| {
                        ffi::map_end_2(dst, shape_keys);
                    }),
                )
            } {
                {
                    ffi::shape_key_blend_assign(
                        view::elements::<40>(result_2.add(ANIM_OUTPUT_SHAPE_KEYS)).get(
                            ({
                                let previous = index_2;
                                index_2 = index_2.wrapping_add(1i32);
                                previous
                            } as u64),
                        ),
                        ffi::rb_tree_iterator_star_2(iter_2).add(PAIR_SECOND_4),
                    );
                }
                ffi::rb_tree_iterator_next_2(iter_2);
            }
        }
        // Add status keys from both sources, and adjust their weights
        {
            let status_keys_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_3)));
            let status_keys = status_keys_storage.create(|dst| {
                ffi::init_map_3(dst);
            });
            let iter_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_3 = iter_3_storage.create(|dst| {
                ffi::init_rb_tree_iterator_3(dst);
            });
            {
                let range1_5: Ptr = a.add(ANIM_OUTPUT_STATUS_KEYS);
                let begin1_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_5 = begin1_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_5).first);
                });
                let end1_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_5 = end1_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_5).last);
                });
                while view::cursor(begin1_5) != view::cursor(end1_5) {
                    {
                        let status_key: Ptr = view::cursor(begin1_5);
                        {
                            let label_5: Ptr = status_key.add(STATUS_KEY_BLEND_LABEL);
                            ffi::status_key_blend_assign(
                                ffi::map_at_3(status_keys, label_5),
                                status_key,
                            );
                            {
                                let place = ffi::map_at_3(status_keys, label_5)
                                    .add(STATUS_KEY_BLEND_WEIGHT_WEIGHT);
                                *place.cast::<f32>() = *place.cast::<f32>() * (1.0f32 - alpha);
                            };
                        }
                    }
                    view::advance_cursor(begin1_5, 40);
                }
            }
            {
                let range1_6: Ptr = b.add(ANIM_OUTPUT_STATUS_KEYS);
                let begin1_6_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_6 = begin1_6_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_6).first);
                });
                let end1_6_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_6 = end1_6_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_6).last);
                });
                while view::cursor(begin1_6) != view::cursor(end1_6) {
                    {
                        let status_key_2: Ptr = view::cursor(begin1_6);
                        {
                            let label_6: Ptr = status_key_2.add(STATUS_KEY_BLEND_LABEL);
                            {
                                let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::rb_tree_iterator_assign_3(
                                    iter_3,
                                    tmp_20.create(|dst| {
                                        ffi::map_find_3(dst, status_keys, label_6);
                                    }),
                                );
                            }
                            if {
                                let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_equal_5(
                                    iter_3,
                                    tmp_21.create(|dst| {
                                        ffi::map_end_3(dst, status_keys);
                                    }),
                                )
                            } {
                                ffi::status_key_blend_assign(
                                    ffi::map_at_3(status_keys, label_6),
                                    status_key_2,
                                );
                                {
                                    let place = ffi::map_at_3(status_keys, label_6)
                                        .add(STATUS_KEY_BLEND_WEIGHT_WEIGHT);
                                    *place.cast::<f32>() = *place.cast::<f32>() * alpha;
                                };
                            } else {
                                *ffi::map_at_3(status_keys, label_6)
                                    .add(STATUS_KEY_BLEND_WEIGHT)
                                    .cast::<f32>() = ffi::mix_2(
                                    *ffi::map_at_3(status_keys, label_6)
                                        .add(STATUS_KEY_BLEND_WEIGHT)
                                        .cast::<f32>(),
                                    *status_key_2.add(STATUS_KEY_BLEND_WEIGHT).cast::<f32>(),
                                    alpha,
                                );
                                *ffi::map_at_3(status_keys, label_6)
                                    .add(STATUS_KEY_BLEND_WEIGHT_WEIGHT)
                                    .cast::<f32>() = *ffi::map_at_3(status_keys, label_6)
                                    .add(STATUS_KEY_BLEND_WEIGHT_WEIGHT)
                                    .cast::<f32>()
                                    + (*status_key_2
                                        .add(STATUS_KEY_BLEND_WEIGHT_WEIGHT)
                                        .cast::<f32>()
                                        * alpha);
                            }
                        }
                    }
                    view::advance_cursor(begin1_6, 40);
                }
            }
            ffi::vector_resize_8(
                result_2.add(ANIM_OUTPUT_STATUS_KEYS),
                ffi::map_size_3(status_keys),
            );
            {
                let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign_3(
                    iter_3,
                    tmp_22.create(|dst| {
                        ffi::map_begin_3(dst, status_keys);
                    }),
                );
            }
            let mut index_3: i32 = 0i32;
            while {
                let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_3(
                    iter_3,
                    tmp_23.create(|dst| {
                        ffi::map_end_3(dst, status_keys);
                    }),
                )
            } {
                {
                    ffi::status_key_blend_assign(
                        view::elements::<40>(result_2.add(ANIM_OUTPUT_STATUS_KEYS)).get(
                            ({
                                let previous = index_3;
                                index_3 = index_3.wrapping_add(1i32);
                                previous
                            } as u64),
                        ),
                        ffi::rb_tree_iterator_star_3(iter_3).add(PAIR_SECOND_5),
                    );
                }
                ffi::rb_tree_iterator_next_3(iter_3);
            }
            if view::elements::<40>(result_2.add(ANIM_OUTPUT_STATUS_KEYS)).is_empty()
                && (!(view::elements::<40>(a.add(ANIM_OUTPUT_STATUS_KEYS)).is_empty())
                    || !(view::elements::<40>(b.add(ANIM_OUTPUT_STATUS_KEYS)).is_empty()))
            {
            }
        }
        let iter_a_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter_a = iter_a_storage.create(|dst| {
            ffi::map_begin_4(dst, a.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
        });
        let iter_b_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter_b = iter_b_storage.create(|dst| {
            ffi::map_begin_4(dst, b.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
        });
        while {
            let tmp_25 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_26 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_4(
                iter_a,
                tmp_25.create(|dst| {
                    ffi::map_end_4(dst, a.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
                }),
            ) || ffi::std_different_4(
                iter_b,
                tmp_26.create(|dst| {
                    ffi::map_end_4(dst, b.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
                }),
            )
        } {
            let mut iter_a_id: i32 = 1i32.wrapping_neg();
            let mut iter_b_id: i32 = 1i32.wrapping_neg();
            if {
                let tmp_27 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_4(
                    iter_a,
                    tmp_27.create(|dst| {
                        ffi::map_end_4(dst, a.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
                    }),
                )
            } {
                iter_a_id = *ffi::rb_tree_const_iterator_get(iter_a)
                    .add(PAIR_FIRST_2)
                    .cast::<i32>();
            }
            if {
                let tmp_28 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_4(
                    iter_b,
                    tmp_28.create(|dst| {
                        ffi::map_end_4(dst, b.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
                    }),
                )
            } {
                iter_b_id = *ffi::rb_tree_const_iterator_get(iter_b)
                    .add(PAIR_FIRST_2)
                    .cast::<i32>();
            }
            if (iter_b_id != 1i32.wrapping_neg())
                && ((iter_a_id == 1i32.wrapping_neg()) || (iter_a_id > iter_b_id))
            {
                ffi::weap_anim_info_assign(
                    ffi::map_at_4(
                        result_2.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP),
                        (&raw mut iter_b_id).cast::<u8>(),
                    ),
                    ffi::rb_tree_const_iterator_get(iter_b).add(PAIR_SECOND_6),
                );
                {
                    let place = (ffi::map_at_4(
                        result_2.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP),
                        (&raw mut iter_b_id).cast::<u8>(),
                    ))
                    .add(WEAP_ANIM_INFO_WEIGHT);
                    *place.cast::<f32>() = *place.cast::<f32>() * alpha;
                };
                ffi::rb_tree_const_iterator_next(iter_b);
            } else {
                if (iter_b_id == 1i32.wrapping_neg()) || (iter_b_id > iter_a_id) {
                    ffi::weap_anim_info_assign(
                        ffi::map_at_4(
                            result_2.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP),
                            (&raw mut iter_a_id).cast::<u8>(),
                        ),
                        ffi::rb_tree_const_iterator_get(iter_a).add(PAIR_SECOND_6),
                    );
                    {
                        let place = (ffi::map_at_4(
                            result_2.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP),
                            (&raw mut iter_a_id).cast::<u8>(),
                        ))
                        .add(WEAP_ANIM_INFO_WEIGHT);
                        *place.cast::<f32>() = *place.cast::<f32>() * (1.0f32 - alpha);
                    };
                    ffi::rb_tree_const_iterator_next(iter_a);
                } else {
                    {
                        let tmp_29 =
                            std::pin::pin!(Storage::<104>::new(Some(ffi::drop_weap_anim_info)));
                        ffi::weap_anim_info_assign_2(
                            ffi::map_at_4(
                                result_2.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP),
                                (&raw mut iter_a_id).cast::<u8>(),
                            ),
                            tmp_29.create(|dst| {
                                ffi::mix_4(
                                    dst,
                                    ffi::rb_tree_const_iterator_get(iter_a).add(PAIR_SECOND_6),
                                    ffi::rb_tree_const_iterator_get(iter_b).add(PAIR_SECOND_6),
                                    alpha,
                                );
                            }),
                        );
                    }
                    ffi::rb_tree_const_iterator_next(iter_a);
                    ffi::rb_tree_const_iterator_next(iter_b);
                }
            }
        }
        ffi::init_anim_output_2(output, result_2);
        output
    }
}

// mix
pub(crate) unsafe extern "C" fn mix_2(output: Ptr, a: Ptr, b: Ptr, b_weight: f32) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<104>::new(Some(ffi::drop_weap_anim_info)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_weap_anim_info(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<28>::new(None));
            ffi::bone_transform_assign_2(
                result_2.add(WEAP_ANIM_INFO_BONE_TRANSFORM),
                tmp.create(|dst| {
                    ffi::mix_3(
                        dst,
                        a.add(WEAP_ANIM_INFO_BONE_TRANSFORM),
                        b.add(WEAP_ANIM_INFO_BONE_TRANSFORM),
                        b_weight,
                    );
                }),
            );
        }
        *result_2.add(WEAP_ANIM_INFO_WEIGHT).cast::<f32>() = ffi::mix_2(
            *a.add(WEAP_ANIM_INFO_WEIGHT).cast::<f32>(),
            *b.add(WEAP_ANIM_INFO_WEIGHT).cast::<f32>(),
            b_weight,
        );
        *result_2.add(WEAP_ANIM_INFO_RELATIVE_ID).cast::<i32>() = crate::math::scalar::maximum::<i32>(
            (a.add(WEAP_ANIM_INFO_RELATIVE_ID)).cast::<i32>().read(),
            (b.add(WEAP_ANIM_INFO_RELATIVE_ID)).cast::<i32>().read(),
        );
        *result_2.add(WEAP_ANIM_INFO_RELATIVE_WEIGHT).cast::<f32>() =
            *a.add(WEAP_ANIM_INFO_RELATIVE_WEIGHT).cast::<f32>();
        ffi::init_weap_anim_info_2(output, result_2);
        output
    }
}

// add_mix
pub(crate) unsafe extern "C" fn add_mix(output: Ptr, a: Ptr, b: Ptr, alpha: f32) -> Ptr {
    unsafe {
        if !(view::elements::<28>(a.add(ANIM_OUTPUT_MATRICES)).len()
            == view::elements::<28>(b.add(ANIM_OUTPUT_MATRICES)).len())
        {
            {
                crate::logging::Line::new(FATAL, b"__", b"blend.cpp", 720)
                    .bytes(b"Failed assert \x22a.matrices.size() == b.matrices.size()\x22")
                    .newline();
            }
        }
        let result_2_storage = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_anim_output)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_anim_output_3(dst, a);
        });
        blend_skeleton(a, b, alpha, true, result_2);
        let clamped_alpha: f32 = crate::math::scalar::clamp(alpha, 0.0f32, 1.0f32);
        // Add shape keys from both sources, and adjust their weights
        {
            let shape_keys_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
            let shape_keys = shape_keys_storage.create(|dst| {
                ffi::init_map_2(dst);
            });
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::init_rb_tree_iterator_2(dst);
            });
            // Add shape keys from A
            {
                let range1: Ptr = a.add(ANIM_OUTPUT_SHAPE_KEYS);
                let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1 = begin1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1).first);
                });
                let end1_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1 = end1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1).last);
                });
                while view::cursor(begin1) != view::cursor(end1) {
                    {
                        let shape_key: Ptr = view::cursor(begin1);
                        {
                            let label: Ptr = shape_key.add(SHAPE_KEY_BLEND_LABEL);
                            ffi::shape_key_blend_assign(
                                ffi::map_at_2(shape_keys, label),
                                shape_key,
                            );
                        }
                    }
                    view::advance_cursor(begin1, 40);
                }
            }
            // Merge shape keys from B
            {
                let range1_2: Ptr = b.add(ANIM_OUTPUT_SHAPE_KEYS);
                let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_2 = begin1_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_2).first);
                });
                let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_2 = end1_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_2).last);
                });
                while view::cursor(begin1_2) != view::cursor(end1_2) {
                    {
                        let shape_key_2: Ptr = view::cursor(begin1_2);
                        {
                            let label_2: Ptr = shape_key_2.add(SHAPE_KEY_BLEND_LABEL);
                            {
                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::rb_tree_iterator_assign_2(
                                    iter,
                                    tmp_2.create(|dst| {
                                        ffi::map_find_2(dst, shape_keys, label_2);
                                    }),
                                );
                            }
                            if {
                                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_equal_4(
                                    iter,
                                    tmp_3.create(|dst| {
                                        ffi::map_end_2(dst, shape_keys);
                                    }),
                                )
                            } {
                                ffi::shape_key_blend_assign(
                                    ffi::map_at_2(shape_keys, label_2),
                                    shape_key_2,
                                );
                                {
                                    let place = ffi::map_at_2(shape_keys, label_2)
                                        .add(SHAPE_KEY_BLEND_WEIGHT_WEIGHT);
                                    *place.cast::<f32>() = *place.cast::<f32>() * clamped_alpha;
                                };
                            } else {
                                let a_key: Ptr = ffi::map_at_2(shape_keys, label_2);
                                let b_key: Ptr = shape_key_2;
                                *a_key.add(SHAPE_KEY_BLEND_WEIGHT).cast::<f32>() = ffi::mix_2(
                                    *a_key.add(SHAPE_KEY_BLEND_WEIGHT).cast::<f32>(),
                                    *b_key.add(SHAPE_KEY_BLEND_WEIGHT).cast::<f32>(),
                                    *b_key.add(SHAPE_KEY_BLEND_WEIGHT_WEIGHT).cast::<f32>()
                                        * clamped_alpha,
                                );
                                {
                                    *a_key.add(SHAPE_KEY_BLEND_WEIGHT_WEIGHT).cast::<f32>() =
                                        crate::math::scalar::maximum::<f32>(
                                            (a_key.add(SHAPE_KEY_BLEND_WEIGHT_WEIGHT))
                                                .cast::<f32>()
                                                .read(),
                                            *b_key.add(SHAPE_KEY_BLEND_WEIGHT_WEIGHT).cast::<f32>()
                                                * clamped_alpha,
                                        );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin1_2, 40);
                }
            }
            // Add shape keys from merging map into result array
            ffi::vector_resize_7(
                result_2.add(ANIM_OUTPUT_SHAPE_KEYS),
                ffi::map_size_2(shape_keys),
            );
            {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign_2(
                    iter,
                    tmp_5.create(|dst| {
                        ffi::map_begin_2(dst, shape_keys);
                    }),
                );
            }
            let mut index: i32 = 0i32;
            while {
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    iter,
                    tmp_6.create(|dst| {
                        ffi::map_end_2(dst, shape_keys);
                    }),
                )
            } {
                {
                    ffi::shape_key_blend_assign(
                        view::elements::<40>(result_2.add(ANIM_OUTPUT_SHAPE_KEYS)).get(
                            ({
                                let previous = index;
                                index = index.wrapping_add(1i32);
                                previous
                            } as u64),
                        ),
                        ffi::rb_tree_iterator_star_2(iter).add(PAIR_SECOND_4),
                    );
                }
                ffi::rb_tree_iterator_next_2(iter);
            }
        }
        // Add status keys from both sources, and adjust their weights
        {
            let status_keys_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_3)));
            let status_keys = status_keys_storage.create(|dst| {
                ffi::init_map_3(dst);
            });
            let iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_2 = iter_2_storage.create(|dst| {
                ffi::init_rb_tree_iterator_3(dst);
            });
            {
                let range1_3: Ptr = a.add(ANIM_OUTPUT_STATUS_KEYS);
                let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_3 = begin1_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_3).first);
                });
                let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_3 = end1_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_3).last);
                });
                while view::cursor(begin1_3) != view::cursor(end1_3) {
                    {
                        let status_key: Ptr = view::cursor(begin1_3);
                        {
                            let label_3: Ptr = status_key.add(STATUS_KEY_BLEND_LABEL);
                            ffi::status_key_blend_assign(
                                ffi::map_at_3(status_keys, label_3),
                                status_key,
                            );
                        }
                    }
                    view::advance_cursor(begin1_3, 40);
                }
            }
            {
                let range1_4: Ptr = b.add(ANIM_OUTPUT_STATUS_KEYS);
                let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_4 = begin1_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_4).first);
                });
                let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_4 = end1_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_4).last);
                });
                while view::cursor(begin1_4) != view::cursor(end1_4) {
                    {
                        let status_key_2: Ptr = view::cursor(begin1_4);
                        {
                            let label_4: Ptr = status_key_2.add(STATUS_KEY_BLEND_LABEL);
                            {
                                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::rb_tree_iterator_assign_3(
                                    iter_2,
                                    tmp_7.create(|dst| {
                                        ffi::map_find_3(dst, status_keys, label_4);
                                    }),
                                );
                            }
                            if {
                                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_equal_5(
                                    iter_2,
                                    tmp_8.create(|dst| {
                                        ffi::map_end_3(dst, status_keys);
                                    }),
                                )
                            } {
                                ffi::status_key_blend_assign(
                                    ffi::map_at_3(status_keys, label_4),
                                    status_key_2,
                                );
                                {
                                    let place = ffi::map_at_3(status_keys, label_4)
                                        .add(STATUS_KEY_BLEND_WEIGHT_WEIGHT);
                                    *place.cast::<f32>() = *place.cast::<f32>() * clamped_alpha;
                                };
                            } else {
                                let a_key_2: Ptr = ffi::map_at_3(status_keys, label_4);
                                let b_key_2: Ptr = status_key_2;
                                *a_key_2.add(STATUS_KEY_BLEND_WEIGHT).cast::<f32>() = ffi::mix_2(
                                    *a_key_2.add(STATUS_KEY_BLEND_WEIGHT).cast::<f32>(),
                                    *b_key_2.add(STATUS_KEY_BLEND_WEIGHT).cast::<f32>(),
                                    *b_key_2.add(STATUS_KEY_BLEND_WEIGHT_WEIGHT).cast::<f32>()
                                        * clamped_alpha,
                                );
                                {
                                    *a_key_2.add(STATUS_KEY_BLEND_WEIGHT_WEIGHT).cast::<f32>() =
                                        crate::math::scalar::maximum::<f32>(
                                            (a_key_2.add(STATUS_KEY_BLEND_WEIGHT_WEIGHT))
                                                .cast::<f32>()
                                                .read(),
                                            *b_key_2
                                                .add(STATUS_KEY_BLEND_WEIGHT_WEIGHT)
                                                .cast::<f32>()
                                                * clamped_alpha,
                                        );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin1_4, 40);
                }
            }
            ffi::vector_resize_8(
                result_2.add(ANIM_OUTPUT_STATUS_KEYS),
                ffi::map_size_3(status_keys),
            );
            {
                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign_3(
                    iter_2,
                    tmp_10.create(|dst| {
                        ffi::map_begin_3(dst, status_keys);
                    }),
                );
            }
            let mut index_2: i32 = 0i32;
            while {
                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_3(
                    iter_2,
                    tmp_11.create(|dst| {
                        ffi::map_end_3(dst, status_keys);
                    }),
                )
            } {
                {
                    ffi::status_key_blend_assign(
                        view::elements::<40>(result_2.add(ANIM_OUTPUT_STATUS_KEYS)).get(
                            ({
                                let previous = index_2;
                                index_2 = index_2.wrapping_add(1i32);
                                previous
                            } as u64),
                        ),
                        ffi::rb_tree_iterator_star_3(iter_2).add(PAIR_SECOND_5),
                    );
                }
                ffi::rb_tree_iterator_next_3(iter_2);
            }
        }
        let num_weapon_bones: u64 = {
            crate::math::scalar::maximum::<u64>(
                view::elements::<28>(a.add(ANIM_OUTPUT_WEAPON_MATRICES)).len(),
                view::elements::<28>(b.add(ANIM_OUTPUT_WEAPON_MATRICES)).len(),
            )
        };
        ffi::vector_resize_2(result_2.add(ANIM_OUTPUT_WEAPON_MATRICES), num_weapon_bones);
        ffi::vector_resize_4(result_2.add(ANIM_OUTPUT_WEAPON_WEIGHTS), num_weapon_bones);
        ffi::vector_resize_4(
            result_2.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
            num_weapon_bones,
        );
        ffi::vector_resize_5(
            result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS),
            num_weapon_bones,
        );
        ffi::vector_resize_4(
            result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS),
            num_weapon_bones,
        );
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < num_weapon_bones {
                {
                    if (i as u64) >= view::elements::<28>(b.add(ANIM_OUTPUT_WEAPON_MATRICES)).len()
                    {
                        ffi::bone_transform_assign(
                            view::elements::<28>(result_2.add(ANIM_OUTPUT_WEAPON_MATRICES))
                                .get(i as u64),
                            view::elements::<28>(a.add(ANIM_OUTPUT_WEAPON_MATRICES)).get(i as u64),
                        );
                        *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_WEIGHTS))
                            .get(i as u64))
                        .cast::<f32>() = *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_WEIGHTS))
                            .get(i as u64))
                        .cast::<f32>();
                        *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS))
                            .get(i as u64))
                        .cast::<f32>() =
                            *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS))
                                .get(i as u64))
                            .cast::<f32>();
                        *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS))
                            .get(i as u64))
                        .cast::<i32>() =
                            *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS))
                                .get(i as u64))
                            .cast::<i32>();
                        *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS))
                            .get(i as u64))
                        .cast::<f32>() =
                            *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS))
                                .get(i as u64))
                            .cast::<f32>();
                    } else {
                        if (i as u64)
                            >= view::elements::<28>(a.add(ANIM_OUTPUT_WEAPON_MATRICES)).len()
                        {
                            ffi::bone_transform_assign(
                                view::elements::<28>(result_2.add(ANIM_OUTPUT_WEAPON_MATRICES))
                                    .get(i as u64),
                                view::elements::<28>(b.add(ANIM_OUTPUT_WEAPON_MATRICES))
                                    .get(i as u64),
                            );
                            *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_WEIGHTS))
                                .get(i as u64))
                            .cast::<f32>() =
                                *(view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_WEIGHTS))
                                    .get(i as u64))
                                .cast::<f32>()
                                    * clamped_alpha;
                            *(view::elements::<4>(
                                result_2.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
                            )
                            .get(i as u64))
                            .cast::<f32>() =
                                *(view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS))
                                    .get(i as u64))
                                .cast::<f32>()
                                    * clamped_alpha;
                            *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS))
                                .get(i as u64))
                            .cast::<i32>() =
                                *(view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS))
                                    .get(i as u64))
                                .cast::<i32>();
                            *(view::elements::<4>(
                                result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS),
                            )
                            .get(i as u64))
                            .cast::<f32>() =
                                *(view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS))
                                    .get(i as u64))
                                .cast::<f32>();
                        } else {
                            {
                                let tmp_14 = std::pin::pin!(Storage::<28>::new(None));
                                ffi::bone_transform_assign_2(
                                    view::elements::<28>(result_2.add(ANIM_OUTPUT_WEAPON_MATRICES))
                                        .get(i as u64),
                                    tmp_14.create(|dst| {
                                        ffi::mix_3(
                                            dst,
                                            view::elements::<28>(
                                                a.add(ANIM_OUTPUT_WEAPON_MATRICES),
                                            )
                                            .get(i as u64),
                                            view::elements::<28>(
                                                b.add(ANIM_OUTPUT_WEAPON_MATRICES),
                                            )
                                            .get(i as u64),
                                            alpha
                                                * *(view::elements::<4>(
                                                    b.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
                                                )
                                                .get(i as u64))
                                                .cast::<f32>(),
                                        );
                                    }),
                                );
                            }
                            *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_WEIGHTS))
                                .get(i as u64))
                            .cast::<f32>() = ffi::mix_2(
                                *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_WEIGHTS))
                                    .get(i as u64))
                                .cast::<f32>(),
                                *(view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_WEIGHTS))
                                    .get(i as u64))
                                .cast::<f32>(),
                                clamped_alpha
                                    * *(view::elements::<4>(
                                        b.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
                                    )
                                    .get(i as u64))
                                    .cast::<f32>(),
                            );
                            {
                                let tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                                *(view::elements::<4>(
                                    result_2.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
                                )
                                .get(i as u64))
                                .cast::<f32>() = *(ffi::std_max_3(
                                    view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS))
                                        .get(i as u64),
                                    tmp_15.put(
                                        *(view::elements::<4>(
                                            b.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
                                        )
                                        .get(i as u64))
                                        .cast::<f32>()
                                            * clamped_alpha,
                                    ),
                                ))
                                .cast::<f32>();
                            }
                            *(view::elements::<4>(result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS))
                                .get(i as u64))
                            .cast::<i32>() = *(ffi::std_max_2(
                                view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS))
                                    .get(i as u64),
                                view::elements::<4>(b.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS))
                                    .get(i as u64),
                            ))
                            .cast::<i32>();
                            *(view::elements::<4>(
                                result_2.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS),
                            )
                            .get(i as u64))
                            .cast::<f32>() =
                                *(view::elements::<4>(a.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS))
                                    .get(i as u64))
                                .cast::<f32>();
                        }
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        let iter_a_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter_a = iter_a_storage.create(|dst| {
            ffi::map_begin_4(dst, a.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
        });
        let iter_b_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter_b = iter_b_storage.create(|dst| {
            ffi::map_begin_4(dst, b.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
        });
        while {
            let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_4(
                iter_a,
                tmp_16.create(|dst| {
                    ffi::map_end_4(dst, a.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
                }),
            ) || ffi::std_different_4(
                iter_b,
                tmp_17.create(|dst| {
                    ffi::map_end_4(dst, b.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
                }),
            )
        } {
            let mut iter_a_id: i32 = 1i32.wrapping_neg();
            let mut iter_b_id: i32 = 1i32.wrapping_neg();
            if {
                let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_4(
                    iter_a,
                    tmp_18.create(|dst| {
                        ffi::map_end_4(dst, a.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
                    }),
                )
            } {
                iter_a_id = *ffi::rb_tree_const_iterator_get(iter_a)
                    .add(PAIR_FIRST_2)
                    .cast::<i32>();
            }
            if {
                let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_4(
                    iter_b,
                    tmp_19.create(|dst| {
                        ffi::map_end_4(dst, b.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
                    }),
                )
            } {
                iter_b_id = *ffi::rb_tree_const_iterator_get(iter_b)
                    .add(PAIR_FIRST_2)
                    .cast::<i32>();
            }
            if (iter_b_id != 1i32.wrapping_neg())
                && ((iter_a_id == 1i32.wrapping_neg()) || (iter_a_id > iter_b_id))
            {
                ffi::weap_anim_info_assign(
                    ffi::map_at_4(
                        result_2.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP),
                        (&raw mut iter_b_id).cast::<u8>(),
                    ),
                    ffi::rb_tree_const_iterator_get(iter_b).add(PAIR_SECOND_6),
                );
                {
                    let place = (ffi::map_at_4(
                        result_2.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP),
                        (&raw mut iter_b_id).cast::<u8>(),
                    ))
                    .add(WEAP_ANIM_INFO_WEIGHT);
                    *place.cast::<f32>() = *place.cast::<f32>() * clamped_alpha;
                };
                ffi::rb_tree_const_iterator_next(iter_b);
            } else {
                if (iter_b_id == 1i32.wrapping_neg()) || (iter_b_id > iter_a_id) {
                    ffi::weap_anim_info_assign(
                        ffi::map_at_4(
                            result_2.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP),
                            (&raw mut iter_a_id).cast::<u8>(),
                        ),
                        ffi::rb_tree_const_iterator_get(iter_a).add(PAIR_SECOND_6),
                    );
                    ffi::rb_tree_const_iterator_next(iter_a);
                } else {
                    {
                        let tmp_20 =
                            std::pin::pin!(Storage::<104>::new(Some(ffi::drop_weap_anim_info)));
                        ffi::weap_anim_info_assign_2(
                            ffi::map_at_4(
                                result_2.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP),
                                (&raw mut iter_a_id).cast::<u8>(),
                            ),
                            tmp_20.create(|dst| {
                                ffi::mix_4(
                                    dst,
                                    ffi::rb_tree_const_iterator_get(iter_a).add(PAIR_SECOND_6),
                                    ffi::rb_tree_const_iterator_get(iter_b).add(PAIR_SECOND_6),
                                    clamped_alpha,
                                );
                            }),
                        );
                    }
                    ffi::rb_tree_const_iterator_next(iter_a);
                    ffi::rb_tree_const_iterator_next(iter_b);
                }
            }
        }
        ffi::init_anim_output_2(output, result_2);
        output
    }
}

// Animation::GetMatrices
pub(crate) unsafe extern "C" fn animation_get_matrices(
    this: Ptr,
    normalized_time: f32,
    anim_output: Ptr,
    anim_input: Ptr,
) {
    unsafe {
        let _p892 = crate::graphics::frame_timers::zone(c"Animation::GetMatrices");
        let local_time: f32 = animation_local_from_normalized(this, normalized_time);
        ffi::map_clear(anim_output.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP));
        let keys = view::elements::<376>(this.add(ANIMATION_KEYFRAMES));
        if !keys.is_empty() {
            let sample = blend::window(
                keys.len() as usize,
                |i| keys.get(i as u64).add(KEYFRAME_TIME).cast::<i32>().read(),
                local_time,
                *this.add(ANIMATION_LENGTH).cast(),
                *this.add(ANIMATION_LOOPING).cast(),
                *ffi::global_animation_config()
                    .add(ANIMATION_CONFIG_K_DISABLE_INTERPOLATION)
                    .cast(),
            );
            let interp = sample.interp;
            let frames = sample.frames.map(|i| keys.get(i as u64));
            {
                let _scope = crate::graphics::frame_timers::zone(c"Getting bone transforms");
                ffi::vector_resize_2(
                    anim_output.add(ANIM_OUTPUT_MATRICES),
                    view::elements::<28>(
                        (view::elements::<376>(this.add(ANIMATION_KEYFRAMES)).get(0i32 as u64))
                            .add(KEYFRAME_BONE_MATS),
                    )
                    .len(),
                );
                ffi::vector_resize_4(
                    anim_output.add(ANIM_OUTPUT_PHYSICS_WEIGHTS),
                    view::elements::<4>(
                        (view::elements::<376>(this.add(ANIMATION_KEYFRAMES)).get(0i32 as u64))
                            .add(KEYFRAME_WEIGHTS),
                    )
                    .len(),
                );
                let parent_table = *anim_input.add(ANIM_INPUT_PARENTS).cast::<Ptr>();
                let parents = pose_parents(anim_input);
                let output = pose_output(anim_output);
                if !parent_table.is_null() && parents.len() < output.bones.len() {
                    static WARNING_ONCE: std::sync::Once = std::sync::Once::new();
                    WARNING_ONCE.call_once(|| {
                        crate::logging::Line::new(WARNING, b"__", b"animation.rs", line!() as i32)
                            .bytes(b"Incompatible animation")
                            .newline();
                    });
                }
                // Retarget and mixed samples may see delta_rotation before the reader
                // computes the actual delta. Never mirror an uninitialized value.
                *anim_output.add(ANIM_OUTPUT_DELTA_ROTATION).cast::<f32>() = 0.0f32;
                *anim_output.add(ANIM_OUTPUT_ROTATION).cast::<f32>() = blend::evaluate(
                    &sample,
                    &frames.map(|frame| frame_view(frame)),
                    parents,
                    output,
                    &mut *anim_output.add(ANIM_OUTPUT_CENTER_OFFSET).cast(),
                );
            }
            // Get per-weapon info
            let num_weapon_matrices: u64 = view::elements::<28>(
                (view::elements::<376>(this.add(ANIMATION_KEYFRAMES)).get(0i32 as u64))
                    .add(KEYFRAME_WEAPON_MATS),
            )
            .len();
            ffi::vector_resize_4(
                anim_output.add(ANIM_OUTPUT_WEAPON_WEIGHTS),
                num_weapon_matrices,
            );
            ffi::vector_resize_4(
                anim_output.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
                num_weapon_matrices,
            );
            {
                let mut i_2: i32 = 0i32;
                while (i_2 as u64) < num_weapon_matrices {
                    {
                        *(view::elements::<4>(anim_output.add(ANIM_OUTPUT_WEAPON_WEIGHTS))
                            .get(i_2 as u64))
                        .cast::<f32>() = 1.0f32;
                        *(view::elements::<4>(
                            anim_output.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
                        )
                        .get(i_2 as u64))
                        .cast::<f32>() = 1.0f32;
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
            ffi::vector_assign_2(
                anim_output.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS),
                (view::elements::<376>(this.add(ANIMATION_KEYFRAMES)).get(0i32 as u64))
                    .add(KEYFRAME_WEAPON_RELATIVE_ID),
            );
            ffi::vector_assign_3(
                anim_output.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS),
                (view::elements::<376>(this.add(ANIMATION_KEYFRAMES)).get(0i32 as u64))
                    .add(KEYFRAME_WEAPON_RELATIVE_WEIGHT),
            );
            ffi::vector_resize_2(
                anim_output.add(ANIM_OUTPUT_WEAPON_MATRICES),
                num_weapon_matrices,
            );
            {
                let mut i_3: u64 = 0i32 as u64;
                while i_3 < num_weapon_matrices {
                    {
                        let bone_transforms_storage = std::pin::pin!(Storage::<112>::new(None));
                        let bone_transforms = bone_transforms_storage
                            .create(|dst| ffi::init_array_bone_transform(dst));
                        {
                            let mut j: i32 = 0i32;
                            while j < 4i32 {
                                {
                                    ffi::bone_transform_assign(
                                        array_element::<28>(bone_transforms, j as isize),
                                        view::elements::<28>(
                                            frames[j as usize].add(KEYFRAME_WEAPON_MATS),
                                        )
                                        .get(i_3),
                                    );
                                    if *(view::elements::<4>(
                                        frames[j as usize].add(KEYFRAME_WEAPON_RELATIVE_WEIGHT),
                                    )
                                    .get(i_3))
                                    .cast::<f32>()
                                        > 0.0f32
                                    {
                                        {
                                            let tmp_3 = std::pin::pin!(Storage::<28>::new(None));
                                            let tmp_4 = std::pin::pin!(Storage::<28>::new(None));
                                            ffi::bone_transform_assign_2(
                                                array_element::<28>(bone_transforms, j as isize),
                                                 tmp_4.create(|dst|{
                                                    ffi::star(
                                                        dst,
                                                         tmp_3.create(|dst|{
                                                            ffi::invert(
                                                                dst,
                                                                 view::elements::<28>(
                                                                    frames[j as usize].add(KEYFRAME_BONE_MATS)
                                                                ).get(*(view::elements::<4>(
                                                                    frames[j as usize].add(KEYFRAME_WEAPON_RELATIVE_ID)
                                                                ).get(i_3)).cast::<i32>() as u64)
                                                            );
                                                        }),
                                                         array_element::<28>(bone_transforms, j as isize)
                                                    );
                                                })
                                            );
                                        }
                                    }
                                }
                                j = j.wrapping_add(1i32);
                            }
                        }
                        let transform_storage = std::pin::pin!(Storage::<28>::new(None));
                        let transform = transform_storage.create(|dst| {
                            dst.cast::<BoneTransform>()
                                .write(blend::four(&*bone_transforms.cast(), &sample.weights));
                        });
                        ffi::bone_transform_assign(
                            view::elements::<28>(anim_output.add(ANIM_OUTPUT_WEAPON_MATRICES))
                                .get(i_3),
                            transform,
                        );
                    }
                    i_3 = i_3.wrapping_add(1u64);
                }
            }
            let ik_bone_weights_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
            let ik_bone_weights = ik_bone_weights_storage.create(|dst| {
                ffi::init_map(dst);
            });
            {
                let mut j_2: i32 = 0i32;
                while j_2 < 4i32 {
                    {
                        {
                            let mut i_4: u32 = 0i32 as u32;
                            while (i_4 as u64)
                                < view::elements::<56>(frames[j_2 as usize].add(KEYFRAME_IK_BONES))
                                    .len()
                            {
                                {
                                    let weighted_ik_bone: Ptr = ffi::map_at(
                                        ik_bone_weights,
                                        (view::elements::<56>(
                                            frames[j_2 as usize].add(KEYFRAME_IK_BONES),
                                        )
                                        .get(i_4 as u64))
                                        .add(IK_BONE_LABEL),
                                    );
                                    {
                                        let place = weighted_ik_bone.add(BLENDED_BONE_PATH_WEIGHT);
                                        *place.cast::<f32>() =
                                            *place.cast::<f32>() + sample.weights[j_2 as usize];
                                    };
                                    ffi::ik_bone_assign(
                                        weighted_ik_bone.add(BLENDED_BONE_PATH_IK_BONE),
                                        view::elements::<56>(
                                            frames[j_2 as usize].add(KEYFRAME_IK_BONES),
                                        )
                                        .get(i_4 as u64),
                                    );
                                }
                                i_4 = i_4.wrapping_add(1u32);
                            }
                        }
                    }
                    j_2 = j_2.wrapping_add(1i32);
                }
            }
            {
                let range2: Ptr = ik_bone_weights;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end(dst, range2);
                });
                while ffi::std_different(begin2, end2) {
                    {
                        let ik_bone_weight: Ptr = ffi::rb_tree_iterator_star(begin2);
                        {
                            let blended_bone_path: Ptr = ik_bone_weight.add(PAIR_SECOND_3);
                            let bone: i32 = *(view::elements::<4>(
                                blended_bone_path
                                    .add(BLENDED_BONE_PATH_IK_BONE)
                                    .add(IK_BONE_BONE_PATH),
                            )
                            .back())
                            .cast::<i32>();
                            ffi::mix_3(
                                blended_bone_path.add(BLENDED_BONE_PATH_TRANSFORM),
                                view::elements::<28>(frames[1].add(KEYFRAME_BONE_MATS))
                                    .get(bone as u64),
                                view::elements::<28>(frames[2].add(KEYFRAME_BONE_MATS))
                                    .get(bone as u64),
                                interp,
                            );
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2);
                }
            }
            ffi::vector_resize_6(
                anim_output.add(ANIM_OUTPUT_IK_BONES),
                ffi::map_size(ik_bone_weights),
            );
            let mut index: i32 = 0i32;
            {
                let range2_2: Ptr = ik_bone_weights;
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::map_begin(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::map_end(dst, range2_2);
                });
                while ffi::std_different(begin2_2, end2_2) {
                    {
                        let ik_bone_weight_2: Ptr = ffi::rb_tree_iterator_star(begin2_2);
                        {
                            ffi::blended_bone_path_assign(
                                view::elements::<120>(anim_output.add(ANIM_OUTPUT_IK_BONES))
                                    .get(index as u64),
                                ik_bone_weight_2.add(PAIR_SECOND_3),
                            );
                            index = index.wrapping_add(1i32);
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2_2);
                }
            }
            ffi::vector_resize_7(
                anim_output.add(ANIM_OUTPUT_SHAPE_KEYS),
                view::elements::<40>(frames[0].add(KEYFRAME_SHAPE_KEYS)).len(),
            );
            {
                let mut i_5: u32 = 0i32 as u32;
                while (i_5 as u64)
                    < view::elements::<40>(anim_output.add(ANIM_OUTPUT_SHAPE_KEYS)).len()
                {
                    {
                        *((view::elements::<40>(anim_output.add(ANIM_OUTPUT_SHAPE_KEYS))
                            .get(i_5 as u64))
                        .add(SHAPE_KEY_BLEND_WEIGHT))
                        .cast::<f32>() = 0.0f32;
                        *((view::elements::<40>(anim_output.add(ANIM_OUTPUT_SHAPE_KEYS))
                            .get(i_5 as u64))
                        .add(SHAPE_KEY_BLEND_WEIGHT_WEIGHT))
                        .cast::<f32>() = 1.0f32;
                        {
                            let mut j_3: i32 = 0i32;
                            while j_3 < 4i32 {
                                {
                                    {
                                        let place = (view::elements::<40>(
                                            anim_output.add(ANIM_OUTPUT_SHAPE_KEYS),
                                        )
                                        .get(i_5 as u64))
                                        .add(SHAPE_KEY_BLEND_WEIGHT);
                                        *place.cast::<f32>() = *place.cast::<f32>()
                                            + (*((view::elements::<40>(
                                                frames[j_3 as usize].add(KEYFRAME_SHAPE_KEYS),
                                            )
                                            .get(i_5 as u64))
                                            .add(SHAPE_KEY_WEIGHT))
                                            .cast::<f32>()
                                                * sample.weights[j_3 as usize]);
                                    };
                                }
                                j_3 = j_3.wrapping_add(1i32);
                            }
                        }
                        ffi::basic_string_assign_2(
                            (view::elements::<40>(anim_output.add(ANIM_OUTPUT_SHAPE_KEYS))
                                .get(i_5 as u64))
                            .add(SHAPE_KEY_BLEND_LABEL),
                            (view::elements::<40>(frames[0].add(KEYFRAME_SHAPE_KEYS))
                                .get(i_5 as u64))
                            .add(SHAPE_KEY_LABEL),
                        );
                    }
                    i_5 = i_5.wrapping_add(1u32);
                }
            }
            ffi::vector_resize_8(
                anim_output.add(ANIM_OUTPUT_STATUS_KEYS),
                view::elements::<40>(frames[1].add(KEYFRAME_STATUS_KEYS)).len(),
            );
            {
                let mut i_6: u32 = 0i32 as u32;
                while (i_6 as u64)
                    < view::elements::<40>(anim_output.add(ANIM_OUTPUT_STATUS_KEYS)).len()
                {
                    {
                        *((view::elements::<40>(anim_output.add(ANIM_OUTPUT_STATUS_KEYS))
                            .get(i_6 as u64))
                        .add(STATUS_KEY_BLEND_WEIGHT))
                        .cast::<f32>() =
                            (*((view::elements::<40>(frames[1].add(KEYFRAME_STATUS_KEYS))
                                .get(i_6 as u64))
                            .add(STATUS_KEY_WEIGHT))
                            .cast::<f32>()
                                * (1.0f32 - interp))
                                + (*((view::elements::<40>(frames[2].add(KEYFRAME_STATUS_KEYS))
                                    .get(i_6 as u64))
                                .add(STATUS_KEY_WEIGHT))
                                .cast::<f32>()
                                    * interp);
                        *((view::elements::<40>(anim_output.add(ANIM_OUTPUT_STATUS_KEYS))
                            .get(i_6 as u64))
                        .add(STATUS_KEY_BLEND_WEIGHT_WEIGHT))
                        .cast::<f32>() = 1.0f32;
                        ffi::basic_string_assign_2(
                            (view::elements::<40>(anim_output.add(ANIM_OUTPUT_STATUS_KEYS))
                                .get(i_6 as u64))
                            .add(STATUS_KEY_BLEND_LABEL),
                            (view::elements::<40>(frames[1].add(KEYFRAME_STATUS_KEYS))
                                .get(i_6 as u64))
                            .add(STATUS_KEY_LABEL),
                        );
                    }
                    i_6 = i_6.wrapping_add(1u32);
                }
            }
            ffi::basic_string_assign_2(
                anim_output.add(ANIM_OUTPUT_OLD_PATH),
                ffi::animation_retargeter_get_skeleton_file(
                    ffi::animation_retargeter_instance(),
                    this.add(ASSET_PATH),
                ),
            );
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"blend.cpp", 997)
                    .bytes(b"There are no keyframes in this animation")
                    .newline();
            }
        }
    }
}
// Animation::Load
pub(crate) unsafe extern "C" fn animation_load(this: Ptr, rel_path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        *this.add(ANIMATION_SUB_ERROR).cast::<i32>() = 0i32;
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        let modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let modsource = modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        if ffi::find_file_path(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            true,
            NULL,
            modsource,
        ) == 1i32.wrapping_neg()
        {
            return 2i32;
        }
        let file: Ptr = ffi::my_fopen(abs_path, c_text(c"rb"));
        if file == NULL {
            return 3i32;
        }
        ffi::mod_id_assign(this.add(ANIMATION_MODSOURCE), modsource);
        let error: i32 = ffi::animation_read_from_file(this, file);
        ffi::fclose(file);
        error
    }
}

// Animation::Unload
pub(crate) unsafe extern "C" fn animation_unload(_this: Ptr) {
    {}
}

// Animation::GetLoadErrorString
pub(crate) unsafe extern "C" fn animation_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(ANIMATION_SUB_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                1i32 => c_text(c"Animation data has a negative number of keyframes."),
                _ => c_text(c"Undefined error"),
            }
        }
    }
}

// Animation::clear
pub(crate) unsafe extern "C" fn animation_clear(this: Ptr) {
    unsafe {
        *this.add(ANIMATION_LOOPING).cast::<bool>() = false;
        ffi::vector_clear_4(this.add(ANIMATION_KEYFRAMES));
    }
}

// Animation::GetFrequency
pub(crate) unsafe extern "C" fn animation_get_frequency(this: Ptr, _blendmap: Ptr) -> f32 {
    unsafe { blend::frequency(*this.add(ANIMATION_LENGTH).cast::<i32>()) }
}

// Animation::GetPeriod
pub(crate) unsafe extern "C" fn animation_get_period(this: Ptr, _blendmap: Ptr) -> f32 {
    unsafe { blend::period(*this.add(ANIMATION_LENGTH).cast::<i32>()) }
}

// Animation::NormalizedFromLocal
pub(crate) unsafe extern "C" fn animation_normalized_from_local(this: Ptr, local_time: f32) -> f32 {
    unsafe { blend::normalized(local_time, *this.add(ANIMATION_LENGTH).cast::<i32>()) }
}

// Animation::IsLooping
pub(crate) unsafe extern "C" fn animation_is_looping(this: Ptr) -> bool {
    unsafe { *this.add(ANIMATION_LOOPING).cast::<bool>() }
}

// Animation::GetGroundSpeed
pub(crate) unsafe extern "C" fn animation_get_ground_speed(_this: Ptr, _blendmap: Ptr) -> f32 {
    1.0f32
}

// Animation::GetEvents
pub(crate) unsafe extern "C" fn animation_get_events(
    output: Ptr,
    this: Ptr,
    anim_id: Ptr,
    mirror: bool,
) -> Ptr {
    unsafe {
        let normalized_events_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
        let normalized_events = normalized_events_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        {
            let range1: Ptr = this.add(ANIMATION_KEYFRAMES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<376>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<376>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let keyframe: Ptr = view::cursor(begin1);
                    {
                        {
                            let mut j: u32 = 0i32 as u32;
                            while (j as u64)
                                < view::elements::<40>(keyframe.add(KEYFRAME_EVENTS)).len()
                            {
                                {
                                    let the_event: Ptr =
                                        view::elements::<40>(keyframe.add(KEYFRAME_EVENTS))
                                            .get(j as u64);
                                    ffi::vector_resize_9(
                                        normalized_events,
                                        (view::elements::<48>(normalized_events).len())
                                            .wrapping_add(1i32 as u64),
                                    );
                                    let normalized_event: Ptr =
                                        view::elements::<48>(normalized_events).back();
                                    ffi::animation_event_assign(
                                        normalized_event.add(NORMALIZED_ANIMATION_EVENT_EVENT),
                                        the_event,
                                    );
                                    *normalized_event
                                        .add(NORMALIZED_ANIMATION_EVENT_ANIM_ID)
                                        .cast::<u32>() = *anim_id.cast::<i32>() as u32;
                                    *normalized_event
                                        .add(NORMALIZED_ANIMATION_EVENT_TIME)
                                        .cast::<f32>() = ffi::animation_normalized_from_local(
                                        this,
                                        *keyframe.add(KEYFRAME_TIME).cast::<i32>() as f32,
                                    );
                                }
                                j = j.wrapping_add(1u32);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 376);
            }
        }
        if mirror {
            let skeleton_file_path: Ptr = ffi::animation_retargeter_get_skeleton_file(
                ffi::animation_retargeter_instance(),
                this.add(ASSET_PATH),
            );
            let sar_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            let sar = sar_storage.create(|dst| {
                ffi::asset_manager_load_sync(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    skeleton_file_path,
                );
            });
            let skeleton_file_data: Ptr = ffi::skeleton_asset_get_data(ffi::asset_ref_get(sar));
            let symmetry: Ptr = skeleton_file_data.add(SKELETON_FILE_DATA_SYMMETRY);
            {
                let range2: Ptr = normalized_events;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let normalized_event_2: Ptr = view::cursor(begin2);
                        {
                            let event: Ptr =
                                normalized_event_2.add(NORMALIZED_ANIMATION_EVENT_EVENT);
                            switch_string_right_left(event.add(ANIMATION_EVENT_EVENT_STRING));
                            if *(view::elements::<4>(symmetry)
                                .get(*event.add(ANIMATION_EVENT_WHICH_BONE).cast::<i32>() as u64))
                            .cast::<i32>()
                                != 1i32.wrapping_neg()
                            {
                                *event.add(ANIMATION_EVENT_WHICH_BONE).cast::<i32>() =
                                    *(view::elements::<4>(symmetry)
                                        .get(*event.add(ANIMATION_EVENT_WHICH_BONE).cast::<i32>()
                                            as u64))
                                    .cast::<i32>();
                            }
                        }
                    }
                    view::advance_cursor(begin2, 48);
                }
            }
        }
        {
            let place = anim_id;
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        ffi::init_vector_7(output, normalized_events);
        output
    }
}

// Animation::Reload
pub(crate) unsafe extern "C" fn animation_reload(this: Ptr) {
    unsafe {
        ffi::animation_load(this, this.add(ASSET_PATH), 0i32 as u32);
    }
}

// Animation::ReportLoad
pub(crate) unsafe extern "C" fn animation_report_load(_this: Ptr) {
    {}
}

// extension
pub(crate) unsafe extern "C" fn extension(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        let last_slash_pos: u64 = ffi::basic_string_rfind(path, 46i8);
        ffi::basic_string_substr(output, path, last_slash_pos.wrapping_add(1i32 as u64));
        output
    }
}

// ReturnAnimationAssetRef
pub(crate) unsafe extern "C" fn return_animation_asset_ref(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        let new_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
        let new_ref = new_ref_storage.create(|dst| {
            ffi::init_asset_ref(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_equal(
                tmp.create(|dst| {
                    ffi::extension(dst, path);
                }),
                c_text(c"xml"),
            )
        } {
            let ref_value_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
            let ref_value = ref_value_storage.create(|dst| {
                ffi::asset_manager_load_sync_2(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    path,
                );
            });
            {
                let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                ffi::asset_ref_assign(
                    new_ref,
                    tmp_2.create(|dst| {
                        ffi::init_asset_ref_2(dst, ffi::asset_ref_star(ref_value));
                    }),
                );
            }
        } else {
            if {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_equal(
                    tmp_3.create(|dst| {
                        ffi::extension(dst, path);
                    }),
                    c_text(c"anm"),
                )
            } {
                let ref_value_2_storage =
                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
                let ref_value_2 = ref_value_2_storage.create(|dst| {
                    ffi::asset_manager_load_sync_3(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        path,
                    );
                });
                {
                    let tmp_4 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                    ffi::asset_ref_assign(
                        new_ref,
                        tmp_4.create(|dst| {
                            ffi::init_asset_ref_2(dst, ffi::asset_ref_star_2(ref_value_2));
                        }),
                    );
                }
            }
        }
        ffi::init_asset_ref_3(output, new_ref);
        output
    }
}

// GetAnimationEventTime
pub(crate) unsafe extern "C" fn get_animation_event_time(anim_path: Ptr, event_str: Ptr) -> f32 {
    unsafe {
        let aar_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
        let aar = aar_storage.create(|dst| {
            ffi::return_animation_asset_ref(dst, anim_path);
        });
        let mut anim_id: i32 = 0i32;
        let events_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
        let events = events_storage.create(|dst| {
            ffi::animation_asset_get_events(
                dst,
                ffi::asset_ref_get_2(aar),
                (&raw mut anim_id).cast::<u8>(),
                false,
            );
        });
        {
            let range1: Ptr = events;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let event: Ptr = view::cursor(begin1);
                    {
                        if ffi::std_equal_2(
                            event_str,
                            event
                                .add(NORMALIZED_ANIMATION_EVENT_EVENT)
                                .add(ANIMATION_EVENT_EVENT_STRING),
                        ) {
                            return ffi::animation_asset_absolute_time_from_normalized(
                                ffi::asset_ref_get_2(aar),
                                *event.add(NORMALIZED_ANIMATION_EVENT_TIME).cast::<f32>(),
                            ) * 0.001_f32;
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
        -1.0f32
    }
}

// Animation::ReturnPaths
pub(crate) unsafe extern "C" fn animation_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"animation "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
    }
}

// Animation::GetActiveID
pub(crate) unsafe extern "C" fn animation_get_active_id(
    _this: Ptr,
    _blendmap: Ptr,
    anim_id: Ptr,
) -> i32 {
    unsafe {
        let curr_id: i32 = *anim_id.cast::<i32>();
        {
            let place = anim_id;
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        curr_id
    }
}

// Animation::AbsoluteTimeFromNormalized
pub(crate) unsafe extern "C" fn animation_absolute_time_from_normalized(
    this: Ptr,
    normalized_time: f32,
) -> f32 {
    unsafe { blend::local(normalized_time, *this.add(ANIMATION_LENGTH).cast::<i32>()) }
}

// Animation::NewLoader
pub(crate) unsafe extern "C" fn animation_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::animation() }
}

// All animation switches begin disabled. Scripts can still change
// these settings through the shared configuration object.
#[unsafe(no_mangle)]
static mut animation_config: [u8; 9] = [0; 9];

mod abstract_animation {
    use crate::asset::{assetbase as base, assetinfobase::no_paths};
    use lichenthrope_storage::abstract_method as required;
    crate::class::derived_class!("14AnimationAsset","9AssetInfo";
        base::loaded,base::valid,base::name,std::ptr::null::<()>(),std::ptr::null::<()>(),
        required,base::loaded,base::loaded,no_paths,
        required,required,required,required,required,required,required,required
    );
    base::base_lifetime!("14AnimationAsset");
}

crate::asset::lifetime::asset!(
    "9Animation", "14AnimationAsset", 96;
    super::animation_report_load, super::animation_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::animation_return_paths, super::animation_get_matrices, super::animation_get_frequency, super::animation_get_period, super::animation_get_ground_speed, super::animation_get_active_id, super::animation_get_events, super::animation_is_looping, super::animation_absolute_time_from_normalized;
    members {
        64 => crate::view::nodes::Entries<crate::view::records::animation::Keyframe>,
        92 => crate::view::nodes::Unassigned,
    }
    initialize super::initialize_animation_animation;

);
