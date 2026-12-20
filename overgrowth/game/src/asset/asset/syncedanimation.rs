//! Asset/Asset/syncedanimation from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: syncedanimation.cpp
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
#[path = "bindings/syncedanimation.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view, zero_bytes};
use crate::{
    pose::{self, Group, Pair, Track},
    view::tree::lookup::Key,
};

const SYNCED_ANIMATION_BLEND_COORD: usize = 16;
const SYNCED_ANIMATION_GROUP_ANIMATIONS: usize = 56;
const SYNCED_ANIMATION_ANIMATION: usize = 0;
const SYNCED_ANIMATION_GROUP_LOOPING: usize = 112;
const SYNCED_ANIMATION_GROUND_SPEED: usize = 20;
const SYNCED_ANIMATION_RUN_BOUNCE: usize = 24;
const SYNCED_ANIMATION_TIME_COORD_LABEL: usize = 32;
const PAIR_SECOND: usize = 32;
const ANIM_OUTPUT_CENTER_OFFSET: usize = 272;
const ANIM_INPUT_BLENDMAP: usize = 0;
const PHYSICS_GRAVITY: usize = 0;
const ANIMATION_CONFIG_K_DISABLE_MODIFIERS: usize = 1;
const ANIMATION_CONFIG_K_DISABLE_ANIMATION_MIX: usize = 5;
const ANIM_OUTPUT_OLD_PATH: usize = 240;
const SYNCED_ANIMATION_GROUP_OVERSHOOT: usize = 113;
const SYNCED_ANIMATION_GROUP_IN_AIR: usize = 114;
const SYNCED_ANIMATION_GROUP_COORD_LABEL: usize = 80;
const ASSET_PATH: usize = 16;
const FATAL: u32 = 32u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const TIXML_NO_ATTRIBUTE: u32 = 1u32;

// BlendCoordSorter::operator()
pub(crate) unsafe extern "C" fn blend_coord_sorter_invoke(_this: Ptr, a: Ptr, b: Ptr) -> bool {
    unsafe {
        *a.add(SYNCED_ANIMATION_BLEND_COORD).cast::<f32>()
            < *b.add(SYNCED_ANIMATION_BLEND_COORD).cast::<f32>()
    }
}

// SyncedAnimationGroup::AddAnimation
pub(crate) unsafe extern "C" fn synced_animation_group_add_animation(
    this: Ptr,
    animation: Ptr,
    blend_coord: f32,
    ground_speed: f32,
    run_bounce: f32,
    time_coord_label: Ptr,
) {
    unsafe {
        // Check if animation has already been added
        let mut already_added: bool = false;
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_normal_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::normal_iterator_assign(
                    iter,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<64>(this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS)).first,
                        );
                    }),
                );
            }
            while {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(iter)
                    != view::cursor(tmp_2.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<64>(this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS)).last,
                        );
                    }))
            } {
                {
                    let synced_anim: Ptr = view::cursor(iter);
                    if ffi::asset_ref_equal(synced_anim.add(SYNCED_ANIMATION_ANIMATION), animation)
                    {
                        already_added = true;
                    }
                }
                view::advance_cursor(iter, 64);
            }
        }
        // If animation is not already there, add it!
        if !already_added {
            ffi::vector_resize(
                this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS),
                (view::elements::<64>(this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS)).len())
                    .wrapping_add(1i32 as u64),
            );
            let new_anim: Ptr =
                view::elements::<64>(this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS)).back();
            ffi::asset_ref_assign(new_anim.add(SYNCED_ANIMATION_ANIMATION), animation);
            *this.add(SYNCED_ANIMATION_GROUP_LOOPING).cast::<bool>() =
                ffi::animation_asset_is_looping(ffi::asset_ref_star(animation));
            *new_anim.add(SYNCED_ANIMATION_BLEND_COORD).cast::<f32>() = blend_coord;
            *new_anim.add(SYNCED_ANIMATION_GROUND_SPEED).cast::<f32>() = ground_speed;
            *new_anim.add(SYNCED_ANIMATION_RUN_BOUNCE).cast::<f32>() = run_bounce;
            ffi::basic_string_assign(
                new_anim.add(SYNCED_ANIMATION_TIME_COORD_LABEL),
                time_coord_label,
            );
            // Make sure animations are sorted by blend_coord
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<1>::new(None));
                ffi::std_sort(
                    tmp_3.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<64>(this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS)).first,
                        );
                    }),
                    tmp_4.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<64>(this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS)).last,
                        );
                    }),
                    tmp_5.create(|dst| {
                        zero_bytes(dst, 1);
                    }),
                );
            }
        }
    }
}

unsafe fn track(clip: Ptr) -> Track {
    unsafe {
        Track {
            coordinate: *clip.add(SYNCED_ANIMATION_BLEND_COORD).cast(),
            ground_speed: *clip.add(SYNCED_ANIMATION_GROUND_SPEED).cast(),
            run_bounce: *clip.add(SYNCED_ANIMATION_RUN_BOUNCE).cast(),
        }
    }
}

unsafe fn clips(this: Ptr) -> view::Elements<64> {
    unsafe { view::elements(this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS)) }
}

unsafe fn group(this: Ptr) -> Group<impl Fn(usize) -> Track> {
    unsafe {
        let clips = clips(this);
        Group {
            count: clips.len() as usize,
            read: move |i| track(clips.get(i as u64)),
        }
    }
}

unsafe fn asset(clip: Ptr) -> Ptr {
    unsafe { ffi::asset_ref_get(clip.add(SYNCED_ANIMATION_ANIMATION)) }
}

// Missing keys and authored zero are distinct. The literal lookup borrows
// the map key bytes and never constructs a temporary std::string.
unsafe fn value(map: Ptr, label: Ptr) -> Option<f32> {
    unsafe {
        Key::Text
            .pair(map, label)
            .map(|pair| *pair.add(PAIR_SECOND).cast::<f32>())
    }
}

unsafe fn speed(map: Ptr) -> Option<f32> {
    unsafe {
        Key::literal_pair(map, c"ground_speed").map(|pair| *pair.add(PAIR_SECOND).cast::<f32>())
    }
}

unsafe fn coordinate(this: Ptr, map: Ptr) -> f32 {
    unsafe { value(map, this.add(SYNCED_ANIMATION_GROUP_COORD_LABEL)).unwrap_or(0.0) }
}

unsafe fn sample_clip(clip: Ptr, time: f32, output: Ptr, input: Ptr) {
    unsafe {
        let _zone = crate::graphics::frame_timers::zone(c"GetMatricesFromSyncedAnimation");
        let label = clip.add(SYNCED_ANIMATION_TIME_COORD_LABEL);
        let blend_map = || *input.add(ANIM_INPUT_BLENDMAP).cast::<Ptr>();
        let phase = if view::characters(label).is_empty() {
            None
        } else {
            value(blend_map(), label)
        };
        let center_y = output.add(ANIM_OUTPUT_CENTER_OFFSET + 4).cast::<f32>();
        *center_y = pose::read(
            track(clip),
            pose::Playback {
                time,
                override_time: phase,
                disable_modifiers: *ffi::global_animation_config()
                    .add(ANIMATION_CONFIG_K_DISABLE_MODIFIERS)
                    .cast::<bool>(),
            },
            |at| {
                ffi::animation_asset_get_matrices(asset(clip), at, output, input);
                *center_y
            },
            || ffi::animation_asset_get_frequency(asset(clip), blend_map()),
            || speed(blend_map()),
            || {
                *ffi::physics_instance()
                    .add(PHYSICS_GRAVITY + 4)
                    .cast::<f32>()
            },
        );
    }
}

// SyncedAnimationGroup::GetMatrices
pub(crate) unsafe extern "C" fn synced_animation_group_get_matrices(
    this: Ptr,
    first: i32,
    second: i32,
    weight: f32,
    time: f32,
    output_2: Ptr,
    input: Ptr,
) {
    unsafe {
        let a_storage = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_anim_output)));
        let a = a_storage.create(|dst| {
            ffi::init_anim_output(dst);
        });
        let b_storage = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_anim_output)));
        let b = b_storage.create(|dst| {
            ffi::init_anim_output(dst);
        });
        sample_clip(
            view::elements::<64>(this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS)).get(first as u64),
            time,
            a,
            input,
        );
        sample_clip(
            view::elements::<64>(this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS)).get(second as u64),
            time,
            b,
            input,
        );
        let mode = pose::merge(
            weight,
            *ffi::global_animation_config()
                .add(ANIMATION_CONFIG_K_DISABLE_ANIMATION_MIX)
                .cast::<bool>(),
            ffi::std_equal_2(a.add(ANIM_OUTPUT_OLD_PATH), b.add(ANIM_OUTPUT_OLD_PATH)),
            ffi::std_equal_3(a.add(ANIM_OUTPUT_OLD_PATH), c_text(c"retargeted")),
            ffi::std_equal_3(b.add(ANIM_OUTPUT_OLD_PATH), c_text(c"retargeted")),
        );
        if mode.retarget_first {
            ffi::retarget(input, a, a.add(ANIM_OUTPUT_OLD_PATH));
        }
        if mode.retarget_second {
            ffi::retarget(input, b, b.add(ANIM_OUTPUT_OLD_PATH));
        }
        {
            let tmp = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_anim_output)));
            ffi::anim_output_assign(
                output_2,
                tmp.create(|dst| {
                    ffi::mix(dst, a, b, mode.weight);
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign_2(
                output_2.add(ANIM_OUTPUT_OLD_PATH),
                if mode.retargeted {
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"retargeted"));
                    })
                } else {
                    tmp_3.create(|dst| {
                        ffi::init_basic_string_2(dst, a.add(ANIM_OUTPUT_OLD_PATH));
                    })
                },
            );
        }
    }
}

// SyncedAnimationGroup::GetMatrices
pub(crate) unsafe extern "C" fn synced_animation_group_get_matrices_2(
    this: Ptr,
    time: f32,
    output_2: Ptr,
    input: Ptr,
    coordinate: f32,
) {
    unsafe {
        if clips(this).is_empty() {
            {
                crate::logging::Line::new(FATAL, b"__", b"syncedanimation.rs", line!() as i32)
                    .bytes(b"Failed assert \x22!animations.empty()\x22")
                    .newline();
            }
            return;
        }
        let sample = group(this).sample(
            coordinate,
            *this.add(SYNCED_ANIMATION_GROUP_OVERSHOOT).cast::<bool>(),
            *this.add(SYNCED_ANIMATION_GROUP_IN_AIR).cast::<bool>(),
        );
        let Pair { first, second } = sample.pair;
        if first == second {
            sample_clip(clips(this).get(first as u64), time, output_2, input);
        } else {
            synced_animation_group_get_matrices(
                this,
                first,
                second,
                sample.weight,
                time,
                output_2,
                input,
            );
        }
        if sample.clear_center {
            view::Components::<3>::splat(0.).store(output_2.add(ANIM_OUTPUT_CENTER_OFFSET));
        }
    }
}

// SyncedAnimationGroup::GetMatrices
pub(crate) unsafe extern "C" fn synced_animation_group_get_matrices_3(
    this: Ptr,
    time: f32,
    output_2: Ptr,
    input: Ptr,
) {
    unsafe {
        let map = *input.add(ANIM_INPUT_BLENDMAP).cast::<Ptr>();
        synced_animation_group_get_matrices_2(this, time, output_2, input, coordinate(this, map));
    }
}

// SyncedAnimationGroup::GetFrequency
pub(crate) unsafe extern "C" fn synced_animation_group_get_frequency(this: Ptr, map: Ptr) -> f32 {
    unsafe {
        let child = |index| asset(clips(this).get(index as u64));
        group(this).frequency(
            coordinate(this, map),
            speed(map),
            |i| ffi::animation_asset_get_ground_speed(child(i), map),
            |i| ffi::animation_asset_get_frequency(child(i), map),
        )
    }
}

// SyncedAnimationGroup::GetPeriod
pub(crate) unsafe extern "C" fn synced_animation_group_get_period(this: Ptr, map: Ptr) -> f32 {
    unsafe { pose::period(ffi::synced_animation_group_get_frequency(this, map)) }
}

// SyncedAnimationGroup::GetGroundSpeed
pub(crate) unsafe extern "C" fn synced_animation_group_get_ground_speed(
    _this: Ptr,
    map: Ptr,
) -> f32 {
    unsafe { pose::ground_speed(speed(map)) }
}

// SyncedAnimationGroup::GetActiveID
pub(crate) unsafe extern "C" fn synced_animation_group_get_active_id(
    this: Ptr,
    map: Ptr,
    id: Ptr,
) -> i32 {
    unsafe {
        group(this).active(coordinate(this, map), |i| {
            ffi::animation_asset_get_active_id(asset(clips(this).get(i as u64)), map, id)
        })
    }
}

// SyncedAnimationGroup::Load
pub(crate) unsafe extern "C" fn synced_animation_group_load(
    this: Ptr,
    rel_path: Ptr,
    _load_flags: u32,
) -> i32 {
    unsafe {
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if ffi::find_file_path(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        ) == 1i32.wrapping_neg()
        {
            return 2i32;
        }
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst, abs_path);
        });
        if !ffi::ti_xml_document_load_file(doc) {
            return 6i32;
        }
        ffi::synced_animation_group_clear(this);
        let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
        let h_doc = h_doc_storage.create(|dst| {
            ffi::init_ti_xml_handle(dst, doc);
        });
        let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
        let h_root = h_root_storage.create(|dst| {
            ffi::ti_xml_handle_first_child_element(dst, h_doc);
        });
        let coord_label_element: Ptr = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp.create(|dst| {
                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"CoordLabel"));
            }))
        };
        ffi::basic_string_assign_3(
            this.add(SYNCED_ANIMATION_GROUP_COORD_LABEL),
            ffi::ti_xml_element_get_text(coord_label_element),
        );
        let overshoot_element: Ptr = {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp_2.create(|dst| {
                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Overshoot"));
            }))
        };
        if !overshoot_element.is_null()
            && !(ffi::strcmp(
                ffi::ti_xml_element_get_text(overshoot_element),
                c_text(c"true"),
            ) != 0i32)
        {
            *this.add(SYNCED_ANIMATION_GROUP_OVERSHOOT).cast::<bool>() = true;
        }
        let in_air_element: Ptr = {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp_3.create(|dst| {
                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"InAir"));
            }))
        };
        if !in_air_element.is_null()
            && !(ffi::strcmp(
                ffi::ti_xml_element_get_text(in_air_element),
                c_text(c"true"),
            ) != 0i32)
        {
            *this.add(SYNCED_ANIMATION_GROUP_IN_AIR).cast::<bool>() = true;
        }
        let mut animation_element: Ptr = {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp_5.create(|dst| {
                ffi::ti_xml_handle_first_child_2(
                    dst,
                    tmp_4.create(|dst| {
                        ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Animations"));
                    }),
                );
            }))
        };
        while animation_element != NULL {
            let anim_path_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let anim_path = anim_path_storage.create(|dst| {
                ffi::init_basic_string(
                    dst,
                    ffi::ti_xml_element_attribute(animation_element, c_text(c"path")),
                );
            });
            let mut weight_coord: f32 = 0.0f32;
            ffi::ti_xml_element_query_float_attribute(
                animation_element,
                c_text(c"coord"),
                (&raw mut weight_coord).cast::<u8>(),
            );
            let time_coord_label_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let time_coord_label = time_coord_label_storage.create(|dst| {
                ffi::init_basic_string_3(dst);
            });
            if !(ffi::ti_xml_element_attribute(animation_element, c_text(c"time_coord_label")))
                .is_null()
            {
                ffi::basic_string_assign_3(
                    time_coord_label,
                    ffi::ti_xml_element_attribute(animation_element, c_text(c"time_coord_label")),
                );
            }
            let mut ground_speed: f32 = 0.0f32;
            if ffi::ti_xml_element_query_float_attribute(
                animation_element,
                c_text(c"ground_speed"),
                (&raw mut ground_speed).cast::<u8>(),
            ) == (TIXML_NO_ATTRIBUTE as i32)
            {
                ground_speed = NO_GROUND_SPEED;
            }
            let mut run_bounce: f32 = 0.0f32;
            if ffi::ti_xml_element_query_float_attribute(
                animation_element,
                c_text(c"run_bounce"),
                (&raw mut run_bounce).cast::<u8>(),
            ) == (TIXML_NO_ATTRIBUTE as i32)
            {
                run_bounce = NO_GROUND_SPEED;
            }
            let new_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            let new_ref = new_ref_storage.create(|dst| {
                ffi::init_asset_ref(dst);
            });
            if {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_equal_3(
                    tmp_6.create(|dst| {
                        ffi::extension(dst, anim_path);
                    }),
                    c_text(c"xml"),
                )
            } {
                let ref_value_storage =
                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                let ref_value = ref_value_storage.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        anim_path,
                    );
                });
                {
                    let tmp_7 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                    ffi::asset_ref_assign(
                        new_ref,
                        tmp_7.create(|dst| {
                            ffi::init_asset_ref_2(dst, ffi::asset_ref_star_2(ref_value));
                        }),
                    );
                }
            } else {
                if {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::std_equal_3(
                        tmp_8.create(|dst| {
                            ffi::extension(dst, anim_path);
                        }),
                        c_text(c"anm"),
                    )
                } {
                    let ref_value_2_storage =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                    let ref_value_2 = ref_value_2_storage.create(|dst| {
                        ffi::asset_manager_load_sync_2(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            anim_path,
                        );
                    });
                    {
                        let tmp_9 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                        ffi::asset_ref_assign(
                            new_ref,
                            tmp_9.create(|dst| {
                                ffi::init_asset_ref_2(dst, ffi::asset_ref_star_3(ref_value_2));
                            }),
                        );
                    }
                }
            }
            {
                let tmp_10 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::synced_animation_group_add_animation(
                    this,
                    tmp_10.create(|dst| {
                        ffi::init_asset_ref_3(dst, new_ref);
                    }),
                    weight_coord,
                    ground_speed,
                    run_bounce,
                    time_coord_label,
                );
            }
            animation_element = ffi::ti_xml_node_next_sibling_element(animation_element);
        }
        0i32
    }
}

// SyncedAnimationGroup::GetLoadErrorString
pub(crate) unsafe extern "C" fn synced_animation_group_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// SyncedAnimationGroup::Unload
pub(crate) unsafe extern "C" fn synced_animation_group_unload(_this: Ptr) {
    {}
}

// SyncedAnimationGroup::clear
pub(crate) unsafe extern "C" fn synced_animation_group_clear(this: Ptr) {
    unsafe {
        ffi::vector_clear(this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS));
        *this.add(SYNCED_ANIMATION_GROUP_LOOPING).cast::<bool>() = false;
        *this.add(SYNCED_ANIMATION_GROUP_OVERSHOOT).cast::<bool>() = false;
        *this.add(SYNCED_ANIMATION_GROUP_IN_AIR).cast::<bool>() = false;
    }
}

// SyncedAnimationGroup::IsLooping
pub(crate) unsafe extern "C" fn synced_animation_group_is_looping(this: Ptr) -> bool {
    unsafe { *this.add(SYNCED_ANIMATION_GROUP_LOOPING).cast::<bool>() }
}

// SyncedAnimationGroup::SyncedAnimationGroup
pub(crate) unsafe extern "C" fn initialize_synced_animation_group_synced_animation_group(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        ffi::synced_animation_group_clear(this);
    }
}

// SyncedAnimationGroup::Reload
pub(crate) unsafe extern "C" fn synced_animation_group_reload(this: Ptr) {
    unsafe {
        ffi::synced_animation_group_load(this, this.add(ASSET_PATH), 0i32 as u32);
    }
}

// SyncedAnimationGroup::ReportLoad
pub(crate) unsafe extern "C" fn synced_animation_group_report_load(_this: Ptr) {
    {}
}

// SyncedAnimationGroup::GetEvents
pub(crate) unsafe extern "C" fn synced_animation_group_get_events(
    output: Ptr,
    this: Ptr,
    anim_id: Ptr,
    mirrored: bool,
) -> Ptr {
    unsafe {
        let normalized_events_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let normalized_events = normalized_events_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let range1: Ptr = this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        let new_events_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                        let new_events = new_events_storage.create(|dst| {
                            ffi::init_vector(dst);
                        });
                        let animation: Ptr =
                            ffi::asset_ref_star_4(i.add(SYNCED_ANIMATION_ANIMATION));
                        {
                            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                            ffi::vector_assign(
                                new_events,
                                tmp.create(|dst| {
                                    ffi::animation_asset_get_events(
                                        dst, animation, anim_id, mirrored,
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_6.create(|dst| {
                                ffi::vector_insert(
                                    dst,
                                    normalized_events,
                                    tmp_3.create(|dst| {
                                        ffi::init_normal_iterator_2(
                                            dst,
                                            tmp_2.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<48>(normalized_events).last,
                                                );
                                            }),
                                        );
                                    }),
                                    tmp_4.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<48>(new_events).first,
                                        );
                                    }),
                                    tmp_5.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<48>(new_events).last,
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                view::advance_cursor(begin1, 64);
            }
        }
        ffi::init_vector_2(output, normalized_events);
        output
    }
}

// SyncedAnimationGroup::AbsoluteTimeFromNormalized
pub(crate) unsafe extern "C" fn synced_animation_group_absolute_time_from_normalized(
    this: Ptr,
    normalized_time: f32,
) -> f32 {
    unsafe {
        ffi::animation_asset_absolute_time_from_normalized(
            ffi::asset_ref_get(
                (view::elements::<64>(this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS))
                    .get(0i32 as u64))
                .add(SYNCED_ANIMATION_ANIMATION),
            ),
            normalized_time,
        )
    }
}

// SyncedAnimationGroup::ReturnPaths
pub(crate) unsafe extern "C" fn synced_animation_group_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"synced_animation "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        {
            let range1: Ptr = this.add(SYNCED_ANIMATION_GROUP_ANIMATIONS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let animation: Ptr = view::cursor(begin1);
                    {
                        ffi::asset_info_return_paths(
                            ffi::asset_ref_get(animation.add(SYNCED_ANIMATION_ANIMATION)),
                            path_set,
                        );
                    }
                }
                view::advance_cursor(begin1, 64);
            }
        }
    }
}

// SyncedAnimationGroup::NewLoader
pub(crate) unsafe extern "C" fn synced_animation_group_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::syncedanimation() }
}

const NO_GROUND_SPEED: f32 = -1.0;

crate::asset::lifetime::asset!(
    "20SyncedAnimationGroup", "14AnimationAsset", 120;
    super::synced_animation_group_report_load, super::synced_animation_group_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::synced_animation_group_return_paths, super::synced_animation_group_get_matrices_3, super::synced_animation_group_get_frequency, super::synced_animation_group_get_period, super::synced_animation_group_get_ground_speed, super::synced_animation_group_get_active_id, super::synced_animation_group_get_events, super::synced_animation_group_is_looping, super::synced_animation_group_absolute_time_from_normalized;
    members {
        56 => crate::view::nodes::Entries<crate::view::records::assets::Sample>,
        80 => crate::view::nodes::Text,
    }
    initialize super::initialize_synced_animation_group_synced_animation_group;

);
