//! Graphics/animationreader from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: animationreader.cpp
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
#[path = "bindings/animationreader.rs"]
mod ffi;
pub mod timeline;
use crate::{Ptr, Storage, array_element, c_text, view, zero_bytes};

const NORMALIZED_ANIMATION_EVENT_TIME: usize = 40;
const NORMALIZED_ANIMATION_EVENT_ANIM_ID: usize = 44;
const NORMALIZED_ANIMATION_EVENT_EVENT: usize = 0;
const ANIMATION_EVENT_EVENT_STRING: usize = 8;
const ANIM_OUTPUT_MATRICES: usize = 120;
const BONE_TRANSFORM_ORIGIN: usize = 16;
const VEC3_ENTRIES: usize = 0;
const ANIM_OUTPUT_IK_BONES: usize = 168;
const BLENDED_BONE_PATH_TRANSFORM: usize = 60;
const ANIMATION_READER_ANIM: usize = 0;
const ANIMATION_READER_SPEED_MULT: usize = 176;
const ANIMATION_READER_EVENTS: usize = 40;
const ANIMATION_READER_ACTIVE_EVENTS: usize = 72;
const ANIMATION_READER_NEXT_EVENT: usize = 64;
const ANIMATION_READER_NORMALIZED_TIME: usize = 32;
const ANIMATION_READER_SKIP_OFFSET: usize = 172;
const ANIMATION_READER_MIRRORED: usize = 154;
const ANIM_INPUT_MIRRORED: usize = 16;
const ANIM_OUTPUT_OLD_PATH: usize = 240;
const ANIM_OUTPUT_CENTER_OFFSET: usize = 272;
const ANIM_OUTPUT_ROTATION: usize = 284;
const ANIMATION_READER_LAST_OFFSET: usize = 156;
const ANIMATION_READER_LAST_ROTATION: usize = 168;
const ANIM_OUTPUT_DELTA_OFFSET: usize = 360;
const ANIM_OUTPUT_DELTA_ROTATION: usize = 372;
const ANIMATION_READER_BLEND_ANIM: usize = 16;
const ANIM_OUTPUT_WEAPON_MATRICES: usize = 0;
const ANIMATION_READER_ANIMATED_ITEM_IDS: usize = 216;
const ANIM_OUTPUT_WEAP_ANIM_INFO_MAP: usize = 288;
const WEAP_ANIM_INFO_BONE_TRANSFORM: usize = 12;
const ANIM_OUTPUT_WEAPON_WEIGHTS: usize = 48;
const ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS: usize = 24;
const WEAP_ANIM_INFO_WEIGHT: usize = 8;
const ANIM_OUTPUT_WEAPON_RELATIVE_IDS: usize = 96;
const WEAP_ANIM_INFO_RELATIVE_ID: usize = 0;
const ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS: usize = 72;
const WEAP_ANIM_INFO_RELATIVE_WEIGHT: usize = 4;
const ANIM_INPUT_PARENTS: usize = 8;
const ANIMATION_READER_SUPER_MOBILE: usize = 153;
const ANIMATION_READER_MOBILE: usize = 152;
const ANIMATION_READER_CALLBACK_STRING: usize = 184;
const ASSET_PATH: usize = 16;

// The asset owns the marker strings. Only queueing an active event
// copies its text. Reading the table never invokes game scripts.
unsafe fn markers(reader: Ptr) -> timeline::Events<impl Fn(usize) -> timeline::Event> {
    unsafe {
        let rows = view::elements::<48>(reader.add(ANIMATION_READER_EVENTS));
        timeline::Events {
            count: rows.len() as usize,
            read: move |i| {
                let entry = rows.get(i as u64);
                timeline::Event {
                    time: *entry.add(NORMALIZED_ANIMATION_EVENT_TIME).cast::<f32>(),
                    anim_id: *entry.add(NORMALIZED_ANIMATION_EVENT_ANIM_ID).cast::<u32>(),
                }
            },
        }
    }
}
unsafe fn event_at(reader: Ptr, index: usize) -> Ptr {
    unsafe {
        view::elements::<48>(reader.add(ANIMATION_READER_EVENTS))
            .get(index as u64)
            .add(NORMALIZED_ANIMATION_EVENT_EVENT)
    }
}
unsafe fn enqueue(reader: Ptr, index: usize) {
    unsafe {
        ffi::queue_push(
            reader.add(ANIMATION_READER_ACTIVE_EVENTS),
            event_at(reader, index),
        );
    }
}
unsafe fn named(reader: Ptr, name: Ptr, index: usize) -> bool {
    unsafe {
        ffi::std_equal(
            event_at(reader, index).add(ANIMATION_EVENT_EVENT_STRING),
            name,
        )
    }
}

// AnimationReader::GetSpeedNormalized
pub(crate) unsafe extern "C" fn animation_reader_get_speed_normalized(
    this: Ptr,
    blendmap: Ptr,
) -> f32 {
    unsafe {
        timeline::speed(
            ffi::animation_asset_get_frequency(
                ffi::asset_ref_get(this.add(ANIMATION_READER_ANIM)),
                blendmap,
            ),
            *this.add(ANIMATION_READER_SPEED_MULT).cast::<f32>(),
        )
    }
}

// AnimationReader::IncrementTime
pub(crate) unsafe extern "C" fn animation_reader_increment_time(
    this: Ptr,
    blendmap: Ptr,
    timestep: f32,
) -> bool {
    unsafe {
        if !(ffi::asset_ref_valid(this.add(ANIMATION_READER_ANIM))) {
            ffi::fatal_error(c_text(c"Error"), c_text(c"No animation bound to reader"));
        }
        let speed: f32 = ffi::animation_reader_get_speed_normalized(this, blendmap);
        let mut anim_id: i32 = 0i32;
        let active: i32 = ffi::animation_asset_get_active_id(
            ffi::asset_ref_get(this.add(ANIMATION_READER_ANIM)),
            blendmap,
            (&raw mut anim_id).cast::<u8>(),
        );

        let next = this.add(ANIMATION_READER_NEXT_EVENT).cast::<u32>();
        let time = this.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>();
        let mut cursor = timeline::Cursor {
            next: *next,
            time: *time,
        };
        let looping =
            ffi::animation_asset_is_looping(ffi::asset_ref_get(this.add(ANIMATION_READER_ANIM)));
        let completed = markers(this).advance(&mut cursor, timestep, speed, active, looping, |i| {
            enqueue(this, i)
        });
        *next = cursor.next;
        *time = cursor.time;
        completed
    }
}

// AnimationReader::GetTimeUntilEvent
pub(crate) unsafe extern "C" fn animation_reader_get_time_until_event(
    this: Ptr,
    event: Ptr,
) -> f32 {
    unsafe {
        let clip = ffi::asset_ref_get(this.add(ANIMATION_READER_ANIM));
        markers(this).until(
            *this.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>(),
            |i| named(this, event, i),
            *this.add(ANIMATION_READER_SPEED_MULT).cast::<f32>(),
            |delta| ffi::animation_asset_absolute_time_from_normalized(clip, delta),
        )
    }
}

// AnimationReader::GetAnimationEventTime
pub(crate) unsafe extern "C" fn animation_reader_get_animation_event_time(
    this: Ptr,
    name: Ptr,
    blendmap: Ptr,
) -> f32 {
    unsafe {
        let clip = ffi::asset_ref_get(this.add(ANIMATION_READER_ANIM));
        markers(this).event_time(
            *this.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>(),
            |i| named(this, name, i),
            || ffi::animation_asset_get_frequency(clip, blendmap),
        )
    }
}

// AnimationReader::SetTime
pub(crate) unsafe extern "C" fn animation_reader_set_time(this: Ptr, time: f32) {
    unsafe {
        *this.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>() = time;
        *this.add(ANIMATION_READER_SKIP_OFFSET).cast::<bool>() = true;

        let next = this.add(ANIMATION_READER_NEXT_EVENT).cast::<u32>();
        *next = markers(this).seek(*next, time);
    }
}

// AnimationReader::Finished
pub(crate) unsafe extern "C" fn animation_reader_finished(this: Ptr) -> bool {
    unsafe { timeline::finished(*this.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>()) }
}

// AnimationReader::GetActiveEvents
pub(crate) unsafe extern "C" fn animation_reader_get_active_events(this: Ptr) -> Ptr {
    unsafe { this.add(ANIMATION_READER_ACTIVE_EVENTS) }
}

// AnimationReader::GetMatrices
pub(crate) unsafe extern "C" fn animation_reader_get_matrices(
    this: Ptr,
    anim_output: Ptr,
    anim_input: Ptr,
) {
    unsafe {
        *anim_input.add(ANIM_INPUT_MIRRORED).cast::<bool>() =
            *this.add(ANIMATION_READER_MIRRORED).cast::<bool>();
        ffi::animation_asset_get_matrices(
            ffi::asset_ref_star(this.add(ANIMATION_READER_ANIM)),
            *this.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>(),
            anim_output,
            anim_input,
        );
        if ffi::std_different(anim_output.add(ANIM_OUTPUT_OLD_PATH), c_text(c"retargeted")) {
            ffi::retarget(
                anim_input,
                anim_output,
                anim_output.add(ANIM_OUTPUT_OLD_PATH),
            );
        }

        *anim_output.add(ANIM_OUTPUT_DELTA_ROTATION).cast::<f32>() = timeline::motion(
            &*anim_output
                .add(ANIM_OUTPUT_CENTER_OFFSET)
                .add(VEC3_ENTRIES)
                .cast(),
            *anim_output.add(ANIM_OUTPUT_ROTATION).cast(),
            &mut *this.add(ANIMATION_READER_SKIP_OFFSET).cast(),
            &mut *this
                .add(ANIMATION_READER_LAST_OFFSET)
                .add(VEC3_ENTRIES)
                .cast(),
            &mut *this.add(ANIMATION_READER_LAST_ROTATION).cast(),
            &mut *anim_output
                .add(ANIM_OUTPUT_DELTA_OFFSET)
                .add(VEC3_ENTRIES)
                .cast(),
        );
        if ffi::asset_ref_valid(this.add(ANIMATION_READER_BLEND_ANIM)) {
            let blend_anim_output_storage =
                std::pin::pin!(Storage::<376>::new(Some(ffi::drop_anim_output)));
            let blend_anim_output = blend_anim_output_storage.create(|dst| {
                ffi::init_anim_output(dst);
            });
            ffi::animation_asset_get_matrices(
                ffi::asset_ref_star(this.add(ANIMATION_READER_BLEND_ANIM)),
                *this.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>(),
                blend_anim_output,
                anim_input,
            );
            if ffi::std_different(
                blend_anim_output.add(ANIM_OUTPUT_OLD_PATH),
                c_text(c"retargeted"),
            ) {
                ffi::retarget(
                    anim_input,
                    blend_anim_output,
                    blend_anim_output.add(ANIM_OUTPUT_OLD_PATH),
                );
            }
            {
                let tmp = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_anim_output)));
                ffi::anim_output_assign(
                    anim_output,
                    tmp.create(|dst| {
                        ffi::add_mix(dst, anim_output, blend_anim_output, 1.0f32);
                    }),
                );
            }
        }
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64)
                < view::elements::<28>(anim_output.add(ANIM_OUTPUT_WEAPON_MATRICES)).len()
            {
                {
                    let mut item_id: i32 = *(array_element::<4>(
                        this.add(ANIMATION_READER_ANIMATED_ITEM_IDS),
                        i as isize,
                    ))
                    .cast::<i32>();
                    if item_id != 1i32.wrapping_neg() {
                        let weap_anim_info: Ptr = ffi::map_at(
                            anim_output.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP),
                            (&raw mut item_id).cast::<u8>(),
                        );
                        ffi::bone_transform_assign(
                            weap_anim_info.add(WEAP_ANIM_INFO_BONE_TRANSFORM),
                            view::elements::<28>(anim_output.add(ANIM_OUTPUT_WEAPON_MATRICES))
                                .get(i as u64),
                        );
                        *weap_anim_info.add(WEAP_ANIM_INFO_WEIGHT).cast::<f32>() =
                            *(view::elements::<4>(anim_output.add(ANIM_OUTPUT_WEAPON_WEIGHTS))
                                .get(i as u64))
                            .cast::<f32>()
                                * *(view::elements::<4>(
                                    anim_output.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
                                )
                                .get(i as u64))
                                .cast::<f32>();
                        *weap_anim_info.add(WEAP_ANIM_INFO_RELATIVE_ID).cast::<i32>() =
                            *(view::elements::<4>(
                                anim_output.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS),
                            )
                            .get(i as u64))
                            .cast::<i32>();
                        *weap_anim_info
                            .add(WEAP_ANIM_INFO_RELATIVE_WEIGHT)
                            .cast::<f32>() = *(view::elements::<4>(
                            anim_output.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS),
                        )
                        .get(i as u64))
                        .cast::<f32>();
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }

        let parents = *anim_input.add(ANIM_INPUT_PARENTS).cast::<Ptr>();
        let bones = view::elements::<28>(anim_output.add(ANIM_OUTPUT_MATRICES));
        let ik = view::elements::<120>(anim_output.add(ANIM_OUTPUT_IK_BONES));
        let ids = (!parents.is_null()).then(|| {
            let rows = view::elements::<4>(parents);
            if rows.is_empty() {
                &[][..]
            } else {
                std::slice::from_raw_parts(rows.first.cast::<i32>(), rows.len() as usize)
            }
        });
        // Each offset is a separate writable vec3 in a distinct matrix.
        let roots = timeline::roots(bones.len() as usize, ids).map(|i| bones.get(i as u64));
        let paths = (0..ik.len()).map(|i| ik.get(i).add(BLENDED_BONE_PATH_TRANSFORM));
        let origins = roots.chain(paths).map(|item| {
            &mut *item
                .add(BONE_TRANSFORM_ORIGIN)
                .add(VEC3_ENTRIES)
                .cast::<[f32; 3]>()
        });
        timeline::offsets(
            *this.add(ANIMATION_READER_MOBILE).cast::<bool>(),
            *this.add(ANIMATION_READER_SUPER_MOBILE).cast::<bool>(),
            &mut *anim_output
                .add(ANIM_OUTPUT_CENTER_OFFSET)
                .add(VEC3_ENTRIES)
                .cast(),
            &mut *anim_output
                .add(ANIM_OUTPUT_DELTA_OFFSET)
                .add(VEC3_ENTRIES)
                .cast(),
            origins,
        );
    }
}

// AnimationReader::GetTime
pub(crate) unsafe extern "C" fn animation_reader_get_time(this: Ptr) -> f32 {
    unsafe { *this.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>() }
}

// AnimationReader::AttachTo
pub(crate) unsafe extern "C" fn animation_reader_attach_to(this: Ptr, ref_value: Ptr) {
    unsafe {
        ffi::asset_ref_assign(this.add(ANIMATION_READER_ANIM), ref_value);
        *this.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>() = 0.0f32;
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(0.0f32)).store(dst);
            }))
            .store(this.add(ANIMATION_READER_LAST_OFFSET));
        }
        *this.add(ANIMATION_READER_LAST_ROTATION).cast::<f32>() = 0.0f32;
        *this.add(ANIMATION_READER_SKIP_OFFSET).cast::<bool>() = false;
        ffi::basic_string_clear(this.add(ANIMATION_READER_CALLBACK_STRING));
        {
            let range1: Ptr = this.add(ANIMATION_READER_ANIMATED_ITEM_IDS);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((4i64 as isize) * 4);
            while begin1 != end1 {
                {
                    let animated_item_id: Ptr = begin1;
                    {
                        *animated_item_id.cast::<i32>() = 1i32.wrapping_neg();
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
        let anim: Ptr = ffi::asset_ref_star_2(ref_value);
        let mut anim_id: i32 = 0i32;
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            ffi::vector_assign(
                this.add(ANIMATION_READER_EVENTS),
                tmp_2.create(|dst| {
                    ffi::animation_asset_get_events(
                        dst,
                        anim,
                        (&raw mut anim_id).cast::<u8>(),
                        *this.add(ANIMATION_READER_MIRRORED).cast::<bool>(),
                    );
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_sort(
                tmp_3.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<48>(this.add(ANIMATION_READER_EVENTS)).first,
                    );
                }),
                tmp_4.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<48>(this.add(ANIMATION_READER_EVENTS)).last,
                    );
                }),
                tmp_5.create(|dst| {
                    zero_bytes(dst, 1);
                }),
            );
        }
        *this.add(ANIMATION_READER_NEXT_EVENT).cast::<u32>() = markers(this).attach();
    }
}

// AnimationReader::valid
pub(crate) unsafe extern "C" fn animation_reader_valid(this: Ptr) -> bool {
    unsafe { ffi::asset_ref_valid(this.add(ANIMATION_READER_ANIM)) }
}

// AnimationReader::operator=
pub(crate) unsafe extern "C" fn animation_reader_assign(this: Ptr, other: Ptr) -> Ptr {
    unsafe {
        ffi::asset_ref_assign(
            this.add(ANIMATION_READER_ANIM),
            other.add(ANIMATION_READER_ANIM),
        );
        ffi::asset_ref_assign(
            this.add(ANIMATION_READER_BLEND_ANIM),
            other.add(ANIMATION_READER_BLEND_ANIM),
        );
        *this.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>() =
            *other.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>();
        ffi::vector_assign_2(
            this.add(ANIMATION_READER_EVENTS),
            other.add(ANIMATION_READER_EVENTS),
        );
        *this.add(ANIMATION_READER_NEXT_EVENT).cast::<u32>() =
            *other.add(ANIMATION_READER_NEXT_EVENT).cast::<u32>();
        ffi::queue_assign(
            this.add(ANIMATION_READER_ACTIVE_EVENTS),
            other.add(ANIMATION_READER_ACTIVE_EVENTS),
        );
        *this.add(ANIMATION_READER_MOBILE).cast::<bool>() =
            *other.add(ANIMATION_READER_MOBILE).cast::<bool>();
        *this.add(ANIMATION_READER_SUPER_MOBILE).cast::<bool>() =
            *other.add(ANIMATION_READER_SUPER_MOBILE).cast::<bool>();
        *this.add(ANIMATION_READER_MIRRORED).cast::<bool>() =
            *other.add(ANIMATION_READER_MIRRORED).cast::<bool>();
        view::Components::<3>::load(other.add(ANIMATION_READER_LAST_OFFSET))
            .store(this.add(ANIMATION_READER_LAST_OFFSET));
        *this.add(ANIMATION_READER_LAST_ROTATION).cast::<f32>() =
            *other.add(ANIMATION_READER_LAST_ROTATION).cast::<f32>();
        *this.add(ANIMATION_READER_SKIP_OFFSET).cast::<bool>() =
            *other.add(ANIMATION_READER_SKIP_OFFSET).cast::<bool>();
        *this.add(ANIMATION_READER_SPEED_MULT).cast::<f32>() =
            *other.add(ANIMATION_READER_SPEED_MULT).cast::<f32>();
        ffi::basic_string_assign(
            this.add(ANIMATION_READER_CALLBACK_STRING),
            other.add(ANIMATION_READER_CALLBACK_STRING),
        );
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    *(array_element::<4>(
                        this.add(ANIMATION_READER_ANIMATED_ITEM_IDS),
                        i as isize,
                    ))
                    .cast::<i32>() = *(array_element::<4>(
                        other.add(ANIMATION_READER_ANIMATED_ITEM_IDS),
                        i as isize,
                    ))
                    .cast::<i32>();
                }
                i = i.wrapping_add(1i32);
            }
        }
        this
    }
}

// AnimationReader::clear
pub(crate) unsafe extern "C" fn animation_reader_clear(this: Ptr) {
    unsafe {
        ffi::asset_ref_clear(this.add(ANIMATION_READER_ANIM));
    }
}

// AnimationReader::GetAbsoluteTime
pub(crate) unsafe extern "C" fn animation_reader_get_absolute_time(this: Ptr) -> f32 {
    unsafe {
        ffi::animation_asset_absolute_time_from_normalized(
            ffi::asset_ref_star(this.add(ANIMATION_READER_ANIM)),
            *this.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>(),
        )
    }
}

// AnimationReader::SetAbsoluteTime
pub(crate) unsafe extern "C" fn animation_reader_set_absolute_time(this: Ptr, time: f32) {
    unsafe {
        let anm: Ptr = ffi::asset_ref_star(this.add(ANIMATION_READER_ANIM));
        ffi::animation_reader_set_time(this, ffi::animation_normalized_from_local(anm, time));
    }
}

// AnimationReader::GetMobile
pub(crate) unsafe extern "C" fn animation_reader_get_mobile(this: Ptr) -> bool {
    unsafe { *this.add(ANIMATION_READER_MOBILE).cast::<bool>() }
}

// AnimationReader::GetMirrored
pub(crate) unsafe extern "C" fn animation_reader_get_mirrored(this: Ptr) -> bool {
    unsafe { *this.add(ANIMATION_READER_MIRRORED).cast::<bool>() }
}

// AnimationReader::SetMobile
pub(crate) unsafe extern "C" fn animation_reader_set_mobile(this: Ptr, mobile: bool) {
    unsafe {
        *this.add(ANIMATION_READER_MOBILE).cast::<bool>() = mobile;
    }
}

// AnimationReader::AnimationReader
pub(crate) unsafe extern "C" fn initialize_animation_reader_animation_reader(this: Ptr) {
    unsafe {
        ffi::init_asset_ref(this.add(ANIMATION_READER_ANIM));
        ffi::init_asset_ref(this.add(ANIMATION_READER_BLEND_ANIM));
        *this.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>() = 0.0f32;
        ffi::init_vector(this.add(ANIMATION_READER_EVENTS));
        *this.add(ANIMATION_READER_NEXT_EVENT).cast::<u32>() = 0i32 as u32;
        ffi::init_queue(this.add(ANIMATION_READER_ACTIVE_EVENTS));
        *this.add(ANIMATION_READER_MOBILE).cast::<bool>() = false;
        *this.add(ANIMATION_READER_SUPER_MOBILE).cast::<bool>() = false;
        *this.add(ANIMATION_READER_MIRRORED).cast::<bool>() = false;
        (view::Components::<3>::splat(0.0)).store(this.add(ANIMATION_READER_LAST_OFFSET));
        *this.add(ANIMATION_READER_LAST_ROTATION).cast::<f32>() = 0.0f32;
        *this.add(ANIMATION_READER_SKIP_OFFSET).cast::<bool>() = false;
        *this.add(ANIMATION_READER_SPEED_MULT).cast::<f32>() = 1.0f32;
        ffi::init_basic_string(this.add(ANIMATION_READER_CALLBACK_STRING));
        {
            let range1: Ptr = this.add(ANIMATION_READER_ANIMATED_ITEM_IDS);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((4i64 as isize) * 4);
            while begin1 != end1 {
                {
                    let animated_item_id: Ptr = begin1;
                    {
                        *animated_item_id.cast::<i32>() = 1i32.wrapping_neg();
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
    }
}

// AnimationReader::SetMirrored
pub(crate) unsafe extern "C" fn animation_reader_set_mirrored(this: Ptr, mirrored: bool) {
    unsafe {
        *this.add(ANIMATION_READER_MIRRORED).cast::<bool>() = mirrored;
        let mut anim_id: i32 = 0i32;
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            ffi::vector_assign(
                this.add(ANIMATION_READER_EVENTS),
                tmp.create(|dst| {
                    ffi::animation_asset_get_events(
                        dst,
                        ffi::asset_ref_get(this.add(ANIMATION_READER_ANIM)),
                        (&raw mut anim_id).cast::<u8>(),
                        *this.add(ANIMATION_READER_MIRRORED).cast::<bool>(),
                    );
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_sort(
                tmp_2.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<48>(this.add(ANIMATION_READER_EVENTS)).first,
                    );
                }),
                tmp_3.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<48>(this.add(ANIMATION_READER_EVENTS)).last,
                    );
                }),
                tmp_4.create(|dst| {
                    zero_bytes(dst, 1);
                }),
            );
        }
    }
}

// AnimationReader::SetSuperMobile
pub(crate) unsafe extern "C" fn animation_reader_set_super_mobile(this: Ptr, super_mobile: bool) {
    unsafe {
        *this.add(ANIMATION_READER_SUPER_MOBILE).cast::<bool>() = super_mobile;
    }
}

// AnimationReader::GetSuperMobile
pub(crate) unsafe extern "C" fn animation_reader_get_super_mobile(this: Ptr) -> bool {
    unsafe { *this.add(ANIMATION_READER_SUPER_MOBILE).cast::<bool>() }
}

// AnimationReader::SetBlendAnim
pub(crate) unsafe extern "C" fn animation_reader_set_blend_anim(this: Ptr, anim: Ptr) {
    unsafe {
        ffi::asset_ref_assign(this.add(ANIMATION_READER_BLEND_ANIM), anim);
    }
}

// AnimationReader::ClearBlendAnim
pub(crate) unsafe extern "C" fn animation_reader_clear_blend_anim(this: Ptr) {
    unsafe {
        ffi::asset_ref_clear(this.add(ANIMATION_READER_BLEND_ANIM));
    }
}

// AnimationReader::SetLastRotation
pub(crate) unsafe extern "C" fn animation_reader_set_last_rotation(this: Ptr, val: f32) {
    unsafe {
        *this.add(ANIMATION_READER_LAST_ROTATION).cast::<f32>() = val;
    }
}

// AnimationReader::GetLastRotation
pub(crate) unsafe extern "C" fn animation_reader_get_last_rotation(this: Ptr) -> f32 {
    unsafe { *this.add(ANIMATION_READER_LAST_ROTATION).cast::<f32>() }
}

// AnimationReader::SetSpeedMult
pub(crate) unsafe extern "C" fn animation_reader_set_speed_mult(this: Ptr, speed_mult: f32) {
    unsafe {
        *this.add(ANIMATION_READER_SPEED_MULT).cast::<f32>() = speed_mult;
    }
}

// AnimationReader::SetCallbackString
pub(crate) unsafe extern "C" fn animation_reader_set_callback_string(this: Ptr, str_value: Ptr) {
    unsafe {
        ffi::basic_string_assign(this.add(ANIMATION_READER_CALLBACK_STRING), str_value);
    }
}

// AnimationReader::GetCallbackString
pub(crate) unsafe extern "C" fn animation_reader_get_callback_string(this: Ptr) -> Ptr {
    unsafe { this.add(ANIMATION_READER_CALLBACK_STRING) }
}

// AnimationReader::SetAnimatedItemID
pub(crate) unsafe extern "C" fn animation_reader_set_animated_item_id(
    this: Ptr,
    index: i32,
    id: i32,
) {
    unsafe {
        *(array_element::<4>(this.add(ANIMATION_READER_ANIMATED_ITEM_IDS), index as isize))
            .cast::<i32>() = id;
    }
}

pub(crate) mod checkpoint;
pub(crate) mod witness;
