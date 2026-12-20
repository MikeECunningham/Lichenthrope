//! GUI/dimgui/settings_screen from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: settings_screen.cpp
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
#[path = "bindings/settings_screen.rs"]
mod ffi;
use crate::{OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const CONTEXT_LOCAL_INDEX: usize = 4;
const ENGINE_CURRENT_ENGINE_STATE: usize = 368;
const ENGINE_STATE_TYPE: usize = 0;
const ENGINE_CURRENT_MENU_PLAYER: usize = 88;
const GRAPHICS_CONFIG: usize = 100;
const SCENE_GRAPH_LIGHT_PROBE_COLLECTION: usize = 272;
const LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED: usize = 291;
const LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED: usize = 292;
const GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT: usize = 4;
const RESOLUTION_W: usize = 0;
const RESOLUTION_H: usize = 4;
const GRAPHICS_RENDER_DIMS: usize = 1756;
const CONFIG_MAP: usize = 0;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 32;
const CONFIG_VAL_DATA: usize = 0;
const INPUT_DEBUG_KEYS: usize = 1;
const GRAPHICS_CONFIG_DYNAMIC_CHARACTER_CUBEMAP: usize = 0;
const DEBUG_DRAW_AUX_VISIBLE_SOUND_SPHERES: usize = 0;
const ANIMATION_CONFIG_K_DISABLE_IK: usize = 0;
const ANIMATION_CONFIG_K_DISABLE_MODIFIERS: usize = 1;
const ANIMATION_CONFIG_K_DISABLE_SOFT_ANIMATION: usize = 2;
const ANIMATION_CONFIG_K_DISABLE_INTERPOLATION: usize = 3;
const ANIMATION_CONFIG_K_DISABLE_ANIMATION_LAYERS: usize = 4;
const ANIMATION_CONFIG_K_DISABLE_ANIMATION_MIX: usize = 5;
const ANIMATION_CONFIG_K_DISABLE_ANIMATION_TRANSITION: usize = 6;
const ANIMATION_CONFIG_K_DISABLE_PHYSICS_INTERPOLATION: usize = 7;
const ANIMATION_CONFIG_K_FORCE_IDLE_ANIM: usize = 8;
const ENGINE_SAVE_FILE: usize = 256;
const CAMPAIGN_ID: usize = 0;
const CAMPAIGN_LEVELS: usize = 928;
const LEVEL_ID: usize = 0;
const CAMPAIGN_TITLE: usize = 65;
const LEVEL_TITLE: usize = 33;
const K_ENGINE_SCRIPTABLE_UI_STATE: u32 = 3u32;
const INFO: u32 = 4u32;
const IM_GUI_COL_BUTTON: u32 = 21u32;
const IM_GUI_COL_TEXT: u32 = 0u32;
const SDLK_Z: u32 = 122u32;
const SDLK_CAPSLOCK: u32 = 1073741881u32;

// MatchSettingsActor
pub(crate) unsafe extern "C" fn match_settings_actor() -> u32 {
    unsafe {
        let mut local: u32 = 0i32 as u32;
        {
            let menu: Ptr = ffi::player_menu_ui_current();
            if !menu.is_null() {
                {
                    local = crate::math::scalar::maximum::<i32>(
                        0i32,
                        (menu.add(CONTEXT_LOCAL_INDEX)).cast::<i32>().read(),
                    ) as u32;
                }
            } else {
                let engine: Ptr = ffi::engine_instance();
                let input_owner: i32 = if (*engine
                    .add(ENGINE_CURRENT_ENGINE_STATE)
                    .add(ENGINE_STATE_TYPE)
                    .cast::<u32>() as i32)
                    != (K_ENGINE_SCRIPTABLE_UI_STATE as i32)
                {
                    *engine.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>()
                } else {
                    1i32.wrapping_neg()
                };
                let logical: i32 = if input_owner >= 0i32 {
                    ffi::input_local_player_index_for_input_id(ffi::input_instance(), input_owner)
                } else {
                    1i32.wrapping_neg()
                };
                let count: i32 = {
                    crate::math::scalar::maximum::<u32>(
                        1u32,
                        ffi::input_get_num_local_players(ffi::input_instance()),
                    ) as i32
                };
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    local = (if logical >= 0i32 {
                        logical
                    } else {
                        crate::math::scalar::maximum::<i32>(
                            0i32,
                            crate::math::scalar::minimum::<i32>(
                                count.wrapping_sub(1i32),
                                ffi::string_variant_to_number(ffi::config_at(
                                    ffi::global_config(),
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"controller_menu_owner"),
                                        );
                                    }),
                                )),
                            ),
                        )
                    }) as u32;
                }
            }
        }
        ffi::online_lobby_player_id_for_local_index(ffi::online_instance(), local)
    }
}

// SetMatchSetting
pub(crate) unsafe extern "C" fn set_match_setting(key_value: Ptr, value: Ptr) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_is_active(online) {
            ffi::online_set_campaign_match_setting(
                online,
                key_value,
                value,
                ffi::match_settings_actor(),
            );
        } else {
            if ffi::std_equal(key_value, c_text(c"difficulty_preset")) {
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::config_set_difficulty_preset(
                        ffi::global_config(),
                        tmp.create(|dst| {
                            ffi::init_basic_string_2(dst, value);
                        }),
                    );
                }
            } else {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::string_variant_assign(
                        ffi::config_get_ref(
                            ffi::global_config(),
                            tmp_2.create(|dst| {
                                ffi::init_basic_string_2(dst, key_value);
                            }),
                        ),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string_2(dst, value);
                        }),
                    );
                }
            }
            ffi::config_reload_dynamic_settings(ffi::global_config());
        }
    }
}

// UpdateFullscreenMode
pub(crate) unsafe extern "C" fn update_fullscreen_mode(val: u32) {
    unsafe {
        ffi::string_variant_assign_2(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"fullscreen")),
            val as i32,
        );
        {
            ffi::graphics_set_fullscreen(
                ffi::graphics_instance(),
                crate::internal::config::lookup::integer("fullscreen") as u32,
            );
        }
    }
}

// UpdateMultisampleSetting
pub(crate) unsafe extern "C" fn update_multisample_setting(val: i32) {
    unsafe {
        ffi::string_variant_assign_2(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"multisample")),
            val,
        );
        {
            ffi::graphics_set_fsaa(
                ffi::graphics_instance(),
                crate::internal::config::lookup::integer("multisample"),
            );
        }
    }
}

// UpdateAnisotropy
pub(crate) unsafe extern "C" fn update_anisotropy(val: i32) {
    unsafe {
        ffi::string_variant_assign_2(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"anisotropy")),
            val,
        );
        if {
            (crate::internal::config::lookup::integer("anisotropy") as f32)
                != ffi::graphics_config_anisotropy(ffi::graphics_instance().add(GRAPHICS_CONFIG))
        } {
            {
                ffi::graphics_set_anisotropy(
                    ffi::graphics_instance(),
                    crate::internal::config::lookup::integer("anisotropy") as f32,
                );
            }
            ffi::textures_apply_anisotropy(ffi::textures_instance());
        }
    }
}

// UpdateSimpleFog
pub(crate) unsafe extern "C" fn update_simple_fog(val: bool) {
    unsafe {
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"simple_fog")),
            val,
        );
        ffi::graphics_set_simple_fog(ffi::graphics_instance(), val);
    }
}

// UpdateDepthOfField
pub(crate) unsafe extern "C" fn update_depth_of_field(val: bool) {
    unsafe {
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"depth_of_field")),
            val,
        );
        ffi::graphics_set_depth_of_field(ffi::graphics_instance(), val);
    }
}

// UpdateDepthOfFieldReduced
pub(crate) unsafe extern "C" fn update_depth_of_field_reduced(val: bool) {
    unsafe {
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"depth_of_field_reduced")),
            val,
        );
        ffi::graphics_set_depth_of_field_reduced(ffi::graphics_instance(), val);
    }
}

// UpdateDetailObjects
pub(crate) unsafe extern "C" fn update_detail_objects(val: bool) {
    unsafe {
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"detail_objects")),
            val,
        );
        ffi::graphics_set_detail_objects(ffi::graphics_instance(), val);
    }
}

// UpdateDetailObjectDecals
pub(crate) unsafe extern "C" fn update_detail_object_decals(val: bool) {
    unsafe {
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"detail_object_decals")),
            val,
        );
        ffi::graphics_set_detail_object_decals(ffi::graphics_instance(), val);
    }
}

// UpdateDetailObjectLowres
pub(crate) unsafe extern "C" fn update_detail_object_lowres(val: bool) {
    unsafe {
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"detail_object_lowres")),
            val,
        );
        ffi::graphics_set_detail_object_lowres(ffi::graphics_instance(), val);
    }
}

// UpdateDetailObjectShadows
pub(crate) unsafe extern "C" fn update_detail_object_shadows(val: bool) {
    unsafe {
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(
                ffi::global_config(),
                c_text(c"detail_object_disable_shadows"),
            ),
            !val,
        );
        ffi::graphics_set_detail_object_shadows(ffi::graphics_instance(), val);
    }
}

// UpdateDetailObjectsReduced
pub(crate) unsafe extern "C" fn update_detail_objects_reduced(val: bool) {
    unsafe {
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"detail_objects_reduced")),
            val,
        );
        ffi::graphics_set_detail_objects_reduced(ffi::graphics_instance(), val);
    }
}

// UpdateSimpleShadows
pub(crate) unsafe extern "C" fn update_simple_shadows(val: bool) {
    unsafe {
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"simple_shadows")),
            val,
        );
        ffi::graphics_set_simple_shadows(ffi::graphics_instance(), val);
    }
}

// UpdateSimpleWater
pub(crate) unsafe extern "C" fn update_simple_water(val: bool) {
    unsafe {
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"simple_water")),
            val,
        );
        {
            ffi::graphics_set_simple_water(
                ffi::graphics_instance(),
                crate::internal::config::lookup::boolean("simple_water"),
            );
        }
    }
}

// UpdateAttribEnvObjInstancing
pub(crate) unsafe extern "C" fn update_attrib_env_obj_instancing(val: bool) {
    unsafe {
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"attrib_envobj_instancing")),
            val,
        );
        ffi::graphics_set_attrib_env_obj_instancing(ffi::graphics_instance(), val);
    }
}

// UpdateTetMeshLighting
pub(crate) unsafe extern "C" fn update_tet_mesh_lighting(scenegraph: Ptr, val: bool) {
    unsafe {
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_string_variant)));
            ffi::string_variant_different(
                crate::internal::config::lookup::global_value("tet_mesh_lighting"),
                tmp_2.create(|dst| {
                    ffi::init_string_variant(dst, val);
                }),
            )
        } {
            ffi::string_variant_assign_3(
                ffi::config_get_ref_2(ffi::global_config(), c_text(c"tet_mesh_lighting")),
                val,
            );
        }
        if !scenegraph.is_null() {
            *scenegraph
                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                .add(LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED)
                .cast::<bool>() = val;
        }
    }
}

// UpdateLightVolumes
pub(crate) unsafe extern "C" fn update_light_volumes(scenegraph: Ptr, val: bool) {
    unsafe {
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_string_variant)));
            ffi::string_variant_different(
                crate::internal::config::lookup::global_value("light_volume_lighting"),
                tmp_2.create(|dst| {
                    ffi::init_string_variant(dst, val);
                }),
            )
        } {
            ffi::string_variant_assign_3(
                ffi::config_get_ref_2(ffi::global_config(), c_text(c"light_volume_lighting")),
                val,
            );
        }
        if !scenegraph.is_null() {
            *scenegraph
                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                .add(LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED)
                .cast::<bool>() = val;
        }
    }
}

// UpdateMotionBlur
pub(crate) unsafe extern "C" fn update_motion_blur(val: f32) {
    unsafe {
        ffi::string_variant_assign_4(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"motion_blur_amount")),
            val,
        );
        *ffi::graphics_instance()
            .add(GRAPHICS_CONFIG)
            .add(GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT)
            .cast::<f32>() = val;
    }
}

// UpdateNoReflectionCapture
pub(crate) unsafe extern "C" fn update_no_reflection_capture(val: bool) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"settings_screen.cpp", 219)
                .bytes(b"Setting no reflection capture to ")
                .number((val) as u8)
                .newline();
        }
        *ffi::global_g_no_reflection_capture().cast::<bool>() = val;
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"no_reflection_capture")),
            val,
        );
    }
}

// AddResolution
pub(crate) unsafe extern "C" fn add_resolution(resolutions: Ptr, w: i32, h: i32) {
    unsafe {
        if (w < 640i32) || (h < 480i32) {
            return;
        }
        // Check if resolution is already there
        let num_res: i32 = view::elements::<8>(resolutions).len() as i32;
        {
            let mut i: i32 = 0i32;
            while i < num_res {
                {
                    if (*((view::elements::<8>(resolutions).get(i as u64)).add(RESOLUTION_W))
                        .cast::<i32>()
                        == w)
                        && (*((view::elements::<8>(resolutions).get(i as u64)).add(RESOLUTION_H))
                            .cast::<i32>()
                            == h)
                    {
                        return;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        // Add resolution
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::vector_push_back(
                resolutions,
                tmp.create(|dst| {
                    ffi::init_resolution(dst, w, h);
                }),
            );
        }
    }
}

// UpdateEnableLayeredSoundtrackLimiter
pub(crate) unsafe extern "C" fn update_enable_layered_soundtrack_limiter(val: bool) {
    unsafe {
        ffi::threaded_sound_enable_layered_soundtrack_limiter(
            ffi::engine_get_sound(ffi::engine_instance()),
            val,
        );
        ffi::string_variant_assign_3(
            ffi::config_get_ref_2(ffi::global_config(), c_text(c"use_soundtrack_limiter")),
            val,
        );
    }
}

// AddResolutionDropdownImGui
pub(crate) unsafe extern "C" fn add_resolution_dropdown_im_gui() {
    unsafe {
        let resolutions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let resolutions = resolutions_storage.create(|dst| {
            ffi::config_get_possible_resolutions(dst, ffi::global_config());
        });
        // Add current resolution
        let render_dims: Ptr = ffi::graphics_instance().add(GRAPHICS_RENDER_DIMS);
        ffi::add_resolution(
            resolutions,
            *render_dims.cast::<i32>(),
            *render_dims.wrapping_add(4).cast::<i32>(),
        );
        // Sort resolutions
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_sort(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(resolutions).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(resolutions).last);
                }),
                tmp_3.create(|dst| {
                    zero_bytes(dst, 1);
                }),
            );
        }
        // Add dropdown list
        static mut item: i32 = 0i32;
        {
            let mut i: i32 = 0i32;
            let len: i32 = view::elements::<8>(resolutions).len() as i32;
            while i < len {
                {
                    if (*render_dims.cast::<i32>()
                        == *((view::elements::<8>(resolutions).get(i as u64)).add(RESOLUTION_W))
                            .cast::<i32>())
                        && (*render_dims.wrapping_add(4).cast::<i32>()
                            == *((view::elements::<8>(resolutions).get(i as u64))
                                .add(RESOLUTION_H))
                            .cast::<i32>())
                    {
                        item = i.wrapping_add(1i32);
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        let k_max_resolutions: i32 = 30i32;
        let k_max_resolution_len: i32 = 30i32;
        let _k_max_str_len: i32 = k_max_resolutions.wrapping_mul(k_max_resolution_len);
        let resolution_items_storage = std::pin::pin!(Storage::<900>::new(None));
        let resolution_items = resolution_items_storage.zeroed();
        let temp_2_storage = std::pin::pin!(Storage::<30>::new(None));
        let temp_2 = temp_2_storage.zeroed();
        let num_resolutions: i32 = {
            crate::math::scalar::minimum::<i32>(
                view::elements::<8>(resolutions).len() as i32,
                k_max_resolutions,
            )
        };
        let mut index: i32 = 0i32;
        ffi::format_string(temp_2, k_max_resolution_len, c_text(c"Custom"));
        {
            let mut j: i32 = 0i32;
            let len_2: i32 = ffi::strlen(temp_2) as i32;
            while j < len_2 {
                {
                    *(array_element::<1>(resolution_items, index as isize)).cast::<i8>() =
                        *(array_element::<1>(temp_2, j as isize)).cast::<i8>();
                    index = index.wrapping_add(1i32);
                }
                j = j.wrapping_add(1i32);
            }
        }
        *(array_element::<1>(resolution_items, index as isize)).cast::<i8>() = 0i8;
        index = index.wrapping_add(1i32);
        {
            let mut i_2: i32 = 0i32;
            while i_2 < num_resolutions {
                {
                    ffi::format_string_2(
                        temp_2,
                        k_max_resolution_len,
                        c_text(c"%dx%d"),
                        *((view::elements::<8>(resolutions).get(i_2 as u64)).add(RESOLUTION_W))
                            .cast::<i32>(),
                        *((view::elements::<8>(resolutions).get(i_2 as u64)).add(RESOLUTION_H))
                            .cast::<i32>(),
                    );
                    {
                        let mut j_2: i32 = 0i32;
                        let len_3: i32 = ffi::strlen(temp_2) as i32;
                        while j_2 < len_3 {
                            {
                                *(array_element::<1>(resolution_items, index as isize))
                                    .cast::<i8>() =
                                    *(array_element::<1>(temp_2, j_2 as isize)).cast::<i8>();
                                index = index.wrapping_add(1i32);
                            }
                            j_2 = j_2.wrapping_add(1i32);
                        }
                    }
                    *(array_element::<1>(resolution_items, index as isize)).cast::<i8>() = 0i8;
                    index = index.wrapping_add(1i32);
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        *(array_element::<1>(resolution_items, index as isize)).cast::<i8>() = 0i8;
        index = index.wrapping_add(1i32);
        static ONCE_CUSTOM_RES: OnceValue<8> = OnceValue::new(None);
        let custom_res = ONCE_CUSTOM_RES.get(|_dst| {});
        let set_new_res_storage = std::pin::pin!(Storage::<8>::new(None));
        let set_new_res = set_new_res_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<i32>() = 1i32.wrapping_neg();
                *dst.add(4).cast::<i32>() = 1i32.wrapping_neg();
            };
        });
        if ffi::im_gui_combo(
            c_text(c"Resolution"),
            (&raw mut item).cast::<u8>(),
            resolution_items,
        ) {
            if item == 0i32 {
                ffi::im_gui_open_popup(c_text(c"custom_resolution"));
                *custom_res.cast::<i32>() = *render_dims.cast::<i32>();
                *custom_res.wrapping_add(4).cast::<i32>() =
                    *render_dims.wrapping_add(4).cast::<i32>();
            } else {
                *set_new_res.cast::<i32>() = *((view::elements::<8>(resolutions)
                    .get(item.wrapping_sub(1i32) as u64))
                .add(RESOLUTION_W))
                .cast::<i32>();
                *set_new_res.wrapping_add(4).cast::<i32>() = *((view::elements::<8>(resolutions)
                    .get(item.wrapping_sub(1i32) as u64))
                .add(RESOLUTION_H))
                .cast::<i32>();
            }
        }
        if ffi::im_gui_begin_popup(c_text(c"custom_resolution")) {
            crate::gui::dimgui::format::text("Set custom resolution:");
            ffi::im_gui_input_int(c_text(c"Width"), custom_res, 0i32);
            ffi::im_gui_input_int(c_text(c"Height"), custom_res.wrapping_add(4), 0i32);
            if ffi::im_gui_button(c_text(c"Apply")) {
                *set_new_res.cast::<i32>() = *custom_res.cast::<i32>();
                *set_new_res.wrapping_add(4).cast::<i32>() =
                    *custom_res.wrapping_add(4).cast::<i32>();
                ffi::im_gui_close_current_popup();
            }
            ffi::im_gui_end_popup();
        }
        if *set_new_res.cast::<i32>() != 1i32.wrapping_neg() {
            {
                *set_new_res.cast::<i32>() =
                    crate::math::scalar::maximum::<i32>((set_new_res).cast::<i32>().read(), 640i32);
            }
            {
                *set_new_res.wrapping_add(4).cast::<i32>() = crate::math::scalar::maximum::<i32>(
                    (set_new_res.wrapping_add(4)).cast::<i32>().read(),
                    480i32,
                );
            }
            ffi::string_variant_assign_2(
                ffi::config_get_ref_2(ffi::global_config(), c_text(c"screenwidth")),
                *set_new_res.cast::<i32>(),
            );
            ffi::string_variant_assign_2(
                ffi::config_get_ref_2(ffi::global_config(), c_text(c"screenheight")),
                *set_new_res.wrapping_add(4).cast::<i32>(),
            );
            ffi::graphics_set_resolution(
                ffi::graphics_instance(),
                *set_new_res.cast::<i32>(),
                *set_new_res.wrapping_add(4).cast::<i32>(),
                false,
            );
        }
    }
}

// DrawSettingsImGui
pub(crate) unsafe extern "C" fn draw_settings_im_gui(scenegraph: Ptr, _type_value: u32) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        static ONCE_GLOBAL_SETTINGS: OnceValue<8> = OnceValue::new(None);
        let global_settings = ONCE_GLOBAL_SETTINGS.get(|dst| {
            *dst.cast::<Ptr>() = ffi::config_get_presets();
        });
        if ffi::im_gui_begin_menu(c_text(c"Graphics")) {
            let mut checkbox_val: bool = false;
            let mut dropdown_item: i32 = 0i32;
            // Determine if we match any of the global_settings presets
            dropdown_item = 0i32;
            {
                let mut i: i32 = 0i32;
                'cycle_1: while i < 3i32 {
                    {
                        let map: Ptr =
                            (array_element::<168>(*global_settings.cast::<Ptr>(), i as isize))
                                .add(CONFIG_MAP);
                        {
                            let range3: Ptr = map;
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                ffi::map_begin(dst, range3);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                ffi::map_end(dst, range3);
                            });
                            'cycle_2: while ffi::std_different(begin3, end3) {
                                {
                                    let iter: Ptr = ffi::rb_tree_iterator_star(begin3);
                                    {
                                        if {
                                            let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::string_variant_different(
                                                ffi::config_get_ref(
                                                    ffi::global_config(),
                                                    tmp.create(|dst| {
                                                        ffi::init_basic_string_2(
                                                            dst,
                                                            iter.add(PAIR_FIRST),
                                                        );
                                                    }),
                                                ),
                                                iter.add(PAIR_SECOND).add(CONFIG_VAL_DATA),
                                            )
                                        } {
                                            dropdown_item = i.wrapping_add(1i32);
                                            break 'cycle_2;
                                        }
                                    }
                                }
                                ffi::rb_tree_iterator_next(begin3);
                            }
                        }
                        if dropdown_item == i {
                            break 'cycle_1;
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            if dropdown_item == 3i32 {
                dropdown_item = 0i32;
            } else {
                dropdown_item = dropdown_item.wrapping_add(1i32);
            }
            if ffi::im_gui_combo(
                c_text(c"Overall"),
                (&raw mut dropdown_item).cast::<u8>(),
                b"Custom\x00Low\x00Medium\x00High\x00\x00\x00"
                    .as_ptr()
                    .cast_mut(),
            ) {
                if dropdown_item != 0i32 {
                    let curr_global_setting: i32 = dropdown_item.wrapping_sub(1i32);
                    let map_2: Ptr = (array_element::<168>(
                        *global_settings.cast::<Ptr>(),
                        curr_global_setting as isize,
                    ))
                    .add(CONFIG_MAP);
                    {
                        let range4: Ptr = map_2;
                        let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4 = begin4_storage.create(|dst| {
                            ffi::map_begin(dst, range4);
                        });
                        let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4 = end4_storage.create(|dst| {
                            ffi::map_end(dst, range4);
                        });
                        while ffi::std_different(begin4, end4) {
                            {
                                let iter_2: Ptr = ffi::rb_tree_iterator_star(begin4);
                                {
                                    {
                                        let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::string_variant_assign_5(
                                            ffi::config_get_ref(
                                                ffi::global_config(),
                                                tmp_2.create(|dst| {
                                                    ffi::init_basic_string_2(
                                                        dst,
                                                        iter_2.add(PAIR_FIRST),
                                                    );
                                                }),
                                            ),
                                            iter_2.add(PAIR_SECOND).add(CONFIG_VAL_DATA),
                                        );
                                    }
                                }
                            }
                            ffi::rb_tree_iterator_next(begin4);
                        }
                    }
                    ffi::update_multisample_setting(ffi::string_variant_to_number(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"multisample")),
                    ));
                    ffi::update_anisotropy(ffi::string_variant_to_number(ffi::config_get_ref_2(
                        ffi::global_config(),
                        c_text(c"anisotropy"),
                    )));
                    ffi::update_simple_fog(ffi::string_variant_to_number_2(ffi::config_get_ref_2(
                        ffi::global_config(),
                        c_text(c"simple_fog"),
                    )));
                    ffi::update_depth_of_field(ffi::string_variant_to_number_2(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"depth_of_field")),
                    ));
                    ffi::update_depth_of_field_reduced(ffi::string_variant_to_number_2(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"depth_of_field_reduced"),
                        ),
                    ));
                    ffi::update_detail_objects(ffi::string_variant_to_number_2(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"detail_objects")),
                    ));
                    ffi::update_detail_object_decals(ffi::string_variant_to_number_2(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"detail_object_decals"),
                        ),
                    ));
                    ffi::update_detail_object_lowres(ffi::string_variant_to_number_2(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"detail_object_lowres"),
                        ),
                    ));
                    ffi::update_detail_object_shadows(
                        !(ffi::string_variant_to_number_2(ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"detail_object_disable_shadows"),
                        ))),
                    );
                    ffi::update_simple_shadows(ffi::string_variant_to_number_2(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"simple_shadows")),
                    ));
                    ffi::update_simple_water(ffi::string_variant_to_number_2(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"simple_water")),
                    ));
                    ffi::update_attrib_env_obj_instancing(ffi::string_variant_to_number_2(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"attrib_envobj_instancing"),
                        ),
                    ));
                    ffi::update_tet_mesh_lighting(
                        scenegraph,
                        ffi::string_variant_to_number_2(ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"tet_mesh_lighting"),
                        )),
                    );
                    ffi::update_motion_blur(ffi::string_variant_to_number_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"motion_blur_amount")),
                    ));
                    ffi::update_no_reflection_capture(ffi::string_variant_to_bool(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"no_reflection_capture"),
                        ),
                    ));
                }
            }
            ffi::add_resolution_dropdown_im_gui();
            dropdown_item = ffi::graphics_config_full_screen(graphics.add(GRAPHICS_CONFIG)) as i32;
            let fullscreen_choices_storage = std::pin::pin!(Storage::<32>::new(None));
            let fullscreen_choices = fullscreen_choices_storage.create(|dst| {
                {
                    zero_bytes(dst, 32);
                    *dst.add(0).cast::<Ptr>() = c_text(c"Windowed");
                    *dst.add(8).cast::<Ptr>() = c_text(c"Fullscreen");
                    *dst.add(16).cast::<Ptr>() = c_text(c"Windowed borderless");
                    *dst.add(24).cast::<Ptr>() = c_text(c"Fullscreen borderless");
                };
            });
            if ffi::im_gui_combo_2(
                c_text(c"Fullscreen mode"),
                (&raw mut dropdown_item).cast::<u8>(),
                fullscreen_choices,
                32u64.wrapping_div(8u64) as i32,
            ) {
                ffi::update_fullscreen_mode(dropdown_item as u32);
            }
            {
                match ffi::graphics_config_fsaa_samples(graphics.add(GRAPHICS_CONFIG)) {
                    2i32 => {
                        dropdown_item = 1i32;
                    }
                    4i32 => {
                        dropdown_item = 2i32;
                    }
                    8i32 => {
                        dropdown_item = 3i32;
                    }
                    _ => {
                        dropdown_item = 0i32;
                    }
                }
            }
            let aa_choices_storage = std::pin::pin!(Storage::<32>::new(None));
            let aa_choices = aa_choices_storage.create(|dst| {
                {
                    zero_bytes(dst, 32);
                    *dst.add(0).cast::<Ptr>() = c_text(c"None");
                    *dst.add(8).cast::<Ptr>() = c_text(c"2x");
                    *dst.add(16).cast::<Ptr>() = c_text(c"4x");
                    *dst.add(24).cast::<Ptr>() = c_text(c"8x");
                };
            });
            if ffi::im_gui_combo_2(
                c_text(c"Anti-aliasing"),
                (&raw mut dropdown_item).cast::<u8>(),
                aa_choices,
                32u64.wrapping_div(8u64) as i32,
            ) {
                {
                    match dropdown_item {
                        0i32 => {
                            ffi::update_multisample_setting(1i32);
                        }
                        1i32 => {
                            ffi::update_multisample_setting(2i32);
                        }
                        2i32 => {
                            ffi::update_multisample_setting(4i32);
                        }
                        3i32 => {
                            ffi::update_multisample_setting(8i32);
                        }
                        _ => {}
                    }
                }
            }
            {
                match { crate::internal::config::lookup::integer("anisotropy") } {
                    2i32 => {
                        dropdown_item = 1i32;
                    }
                    4i32 => {
                        dropdown_item = 2i32;
                    }
                    8i32 => {
                        dropdown_item = 3i32;
                    }
                    _ => {
                        dropdown_item = 0i32;
                    }
                }
            }
            if ffi::im_gui_combo_2(
                c_text(c"Anisotropy"),
                (&raw mut dropdown_item).cast::<u8>(),
                aa_choices,
                32u64.wrapping_div(8u64) as i32,
            ) {
                {
                    match dropdown_item {
                        0i32 => {
                            ffi::update_anisotropy(1i32);
                        }
                        1i32 => {
                            ffi::update_anisotropy(2i32);
                        }
                        2i32 => {
                            ffi::update_anisotropy(4i32);
                        }
                        3i32 => {
                            ffi::update_anisotropy(8i32);
                        }
                        _ => {}
                    }
                }
            }
            dropdown_item = ffi::string_variant_to_number(ffi::config_get_ref_2(
                ffi::global_config(),
                c_text(c"texture_reduce"),
            ));
            let texture_detail_choices_storage = std::pin::pin!(Storage::<32>::new(None));
            let texture_detail_choices = texture_detail_choices_storage.create(|dst| {
                {
                    zero_bytes(dst, 32);
                    *dst.add(0).cast::<Ptr>() = c_text(c"Full");
                    *dst.add(8).cast::<Ptr>() = c_text(c"1/2");
                    *dst.add(16).cast::<Ptr>() = c_text(c"1/4");
                    *dst.add(24).cast::<Ptr>() = c_text(c"1/8");
                };
            });
            if ffi::im_gui_combo_2(
                c_text(c"Texture Detail (requires restart)"),
                (&raw mut dropdown_item).cast::<u8>(),
                texture_detail_choices,
                32u64.wrapping_div(8u64) as i32,
            ) {
                ffi::string_variant_assign_2(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"texture_reduce")),
                    dropdown_item,
                );
            }
            dropdown_item = ffi::string_variant_to_number(ffi::config_get_ref_2(
                ffi::global_config(),
                c_text(c"imgui_scale"),
            ));
            let imgui_scale_choices_storage = std::pin::pin!(Storage::<72>::new(None));
            let imgui_scale_choices = imgui_scale_choices_storage.create(|dst| {
                {
                    zero_bytes(dst, 72);
                    *dst.add(0).cast::<Ptr>() = c_text(c"100%");
                    *dst.add(8).cast::<Ptr>() = c_text(c"125%");
                    *dst.add(16).cast::<Ptr>() = c_text(c"150%");
                    *dst.add(24).cast::<Ptr>() = c_text(c"175%");
                    *dst.add(32).cast::<Ptr>() = c_text(c"200%");
                    *dst.add(40).cast::<Ptr>() = c_text(c"225%");
                    *dst.add(48).cast::<Ptr>() = c_text(c"250%");
                    *dst.add(56).cast::<Ptr>() = c_text(c"275%");
                    *dst.add(64).cast::<Ptr>() = c_text(c"300%");
                };
            });
            if ffi::im_gui_combo_2(
                c_text(c"Debug Menu Scale"),
                (&raw mut dropdown_item).cast::<u8>(),
                imgui_scale_choices,
                72u64.wrapping_div(8u64) as i32,
            ) {
                ffi::string_variant_assign_2(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"imgui_scale")),
                    dropdown_item,
                );
                *ffi::global_imgui_scale().cast::<f32>() =
                    1.0f32 + ((dropdown_item as f32) / 4.0f32);
            }
            checkbox_val = ffi::graphics_config_v_sync(graphics.add(GRAPHICS_CONFIG));
            if ffi::im_gui_checkbox(c_text(c"VSync"), (&raw mut checkbox_val).cast::<u8>()) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"vsync")),
                    checkbox_val,
                );
                ffi::graphics_set_vsync(graphics, checkbox_val);
            }
            checkbox_val = ffi::graphics_config_limit_fps_in_game(graphics.add(GRAPHICS_CONFIG));
            if ffi::im_gui_checkbox(
                c_text(c"Limit FPS In Game"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"limit_fps_in_game")),
                    checkbox_val,
                );
                ffi::graphics_set_limit_fps_in_game(graphics, checkbox_val);
            }
            {
                let mut max_fps_val: i32 =
                    ffi::graphics_config_max_frame_rate(graphics.add(GRAPHICS_CONFIG));
                if ffi::im_gui_drag_int(
                    c_text(c"Max FPS"),
                    (&raw mut max_fps_val).cast::<u8>(),
                    5.0f32,
                    15i32,
                    300i32,
                ) {
                    if max_fps_val < 15i32 {
                        max_fps_val = 15i32;
                    }
                    if max_fps_val > 500i32 {
                        max_fps_val = 500i32;
                    }
                    ffi::string_variant_assign_2(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"max_frame_rate")),
                        max_fps_val,
                    );
                    ffi::graphics_set_max_frame_rate(graphics, max_fps_val);
                }
            }
            checkbox_val = *ffi::global_g_simple_shadows().cast::<bool>();
            if ffi::im_gui_checkbox(
                c_text(c"Simple shadows"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::update_simple_shadows(checkbox_val);
            }
            {
                checkbox_val = crate::internal::config::lookup::boolean("simple_fog");
            }
            if ffi::im_gui_checkbox(c_text(c"Simple fog"), (&raw mut checkbox_val).cast::<u8>()) {
                ffi::update_simple_fog(checkbox_val);
            }
            {
                checkbox_val = crate::internal::config::lookup::boolean("simple_water");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Simple Water"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::update_simple_water(checkbox_val);
            }
            let mut depth_of_field: bool =
                { crate::internal::config::lookup::boolean("depth_of_field") };
            if ffi::im_gui_checkbox(
                c_text(c"Depth of field"),
                (&raw mut depth_of_field).cast::<u8>(),
            ) {
                ffi::update_depth_of_field(depth_of_field);
            }
            ffi::im_gui_begin_disabled(!depth_of_field);
            {
                checkbox_val = crate::internal::config::lookup::boolean("depth_of_field_reduced");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Depth of field reduce amount"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::update_depth_of_field_reduced(checkbox_val);
            }
            ffi::im_gui_end_disabled();
            ffi::im_gui_begin_disabled(
                !(*ffi::global_g_attrib_envobj_instancing_support().cast::<bool>()),
            );
            checkbox_val = *ffi::global_g_attrib_envobj_instancing_enabled().cast::<bool>();
            if ffi::im_gui_checkbox(
                c_text(c"Vertex Attrib Instancing"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::update_attrib_env_obj_instancing(checkbox_val);
            }
            ffi::im_gui_end_disabled();
            checkbox_val = ffi::string_variant_to_number_2(ffi::config_get_ref_2(
                ffi::global_config(),
                c_text(c"tet_mesh_lighting"),
            ));
            if ffi::im_gui_checkbox(
                c_text(c"Use tet mesh lighting"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::update_tet_mesh_lighting(scenegraph, checkbox_val);
            }
            {
                checkbox_val = crate::internal::config::lookup::boolean("light_volume_lighting");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Use ambient light volumes"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::update_light_volumes(scenegraph, checkbox_val);
            }
            let mut detail_objects: bool =
                ffi::graphics_config_detail_objects(graphics.add(GRAPHICS_CONFIG));
            if ffi::im_gui_checkbox(
                c_text(c"Detail objects"),
                (&raw mut detail_objects).cast::<u8>(),
            ) {
                ffi::update_detail_objects(detail_objects);
            }
            ffi::im_gui_begin_disabled(!detail_objects);
            {
                checkbox_val = crate::internal::config::lookup::boolean("detail_objects_reduced");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Detail objects reduce count"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::update_detail_objects_reduced(checkbox_val);
            }
            {
                checkbox_val = crate::internal::config::lookup::boolean("detail_object_decals");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Detail object decals"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::update_detail_object_decals(checkbox_val);
            }
            {
                checkbox_val = crate::internal::config::lookup::boolean("detail_object_lowres");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Lowres detail objects (needs restart)"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::update_detail_object_lowres(checkbox_val);
            }
            {
                checkbox_val =
                    !(crate::internal::config::lookup::boolean("detail_object_disable_shadows"));
            }
            if ffi::im_gui_checkbox(
                c_text(c"Detail object shadows"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::update_detail_object_shadows(checkbox_val);
            }
            ffi::im_gui_end_disabled();
            checkbox_val = ffi::string_variant_to_number_2(ffi::config_get_ref_2(
                ffi::global_config(),
                c_text(c"particle_field"),
            ));
            if ffi::im_gui_checkbox(
                c_text(c"GPU particle field"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"particle_field")),
                    checkbox_val,
                );
            }
            checkbox_val = ffi::string_variant_to_number_2(ffi::config_get_ref_2(
                ffi::global_config(),
                c_text(c"particle_field_simple"),
            ));
            if ffi::im_gui_checkbox(
                c_text(c"GPU particle field (simplify)"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"particle_field_simple")),
                    checkbox_val,
                );
            }
            checkbox_val = ffi::string_variant_to_number_2(ffi::config_get_ref_2(
                ffi::global_config(),
                c_text(c"custom_level_shaders"),
            ));
            if ffi::im_gui_checkbox(
                c_text(c"Custom level shaders"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"custom_level_shaders")),
                    checkbox_val,
                );
            }
            {
                checkbox_val = crate::internal::config::lookup::boolean("no_reflection_capture");
            }
            if ffi::im_gui_checkbox(
                c_text(c"No reflection capture"),
                (&raw mut checkbox_val).cast::<u8>(),
            ) {
                ffi::update_no_reflection_capture(checkbox_val);
            }
            let mut slider_val: i32 = ((*graphics
                .add(GRAPHICS_CONFIG)
                .add(GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT)
                .cast::<f32>()
                * 100.0f32)
                + 0.5f32) as i32;
            if ffi::im_gui_slider_int(
                c_text(c"Motion blur"),
                (&raw mut slider_val).cast::<u8>(),
                0i32,
                100i32,
                c_text(c"%.0f%%"),
            ) {
                ffi::update_motion_blur((slider_val as f32) * 0.01_f32);
            }
            {
                let mut slider_val_2: i32 = ((ffi::string_variant_to_number_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"brightness")),
                ) * 100.0f32)
                    + 0.5f32) as i32;
                if ffi::im_gui_slider_int(
                    c_text(c"Brightness"),
                    (&raw mut slider_val_2).cast::<u8>(),
                    10i32,
                    200i32,
                    c_text(c"%.0f%%"),
                ) {
                    ffi::string_variant_assign_4(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"brightness")),
                        (slider_val_2 as f32) * 0.01_f32,
                    );
                }
            }
            ffi::im_gui_end_menu();
        }
        if ffi::im_gui_begin_menu(c_text(c"Audio")) {
            let mut slider_val_3: i32 = ((ffi::string_variant_to_number_3(ffi::config_get_ref_2(
                ffi::global_config(),
                c_text(c"music_volume"),
            )) * 100.0f32)
                + 0.5f32) as i32;
            if ffi::im_gui_slider_int(
                c_text(c"Music Volume"),
                (&raw mut slider_val_3).cast::<u8>(),
                0i32,
                100i32,
                c_text(c"%.0f%%"),
            ) {
                let val: f32 = (slider_val_3 as f32) / 100.0f32;
                ffi::string_variant_assign_4(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"music_volume")),
                    val,
                );
                ffi::threaded_sound_set_music_volume(
                    ffi::engine_get_sound(ffi::engine_instance()),
                    val,
                );
            }
            slider_val_3 = ((ffi::string_variant_to_number_3(ffi::config_get_ref_2(
                ffi::global_config(),
                c_text(c"master_volume"),
            )) * 100.0f32)
                + 0.5f32) as i32;
            if ffi::im_gui_slider_int(
                c_text(c"Master Volume"),
                (&raw mut slider_val_3).cast::<u8>(),
                0i32,
                100i32,
                c_text(c"%.0f%%"),
            ) {
                let val_2: f32 = (slider_val_3 as f32) / 100.0f32;
                ffi::string_variant_assign_4(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"master_volume")),
                    val_2,
                );
                ffi::threaded_sound_set_master_volume(
                    ffi::engine_get_sound(ffi::engine_instance()),
                    val_2,
                );
            }
            static ONCE_DEVICE_SELECTION: OnceValue<4> = OnceValue::new(None);
            let device_selection = ONCE_DEVICE_SELECTION.get(|dst| {
                *dst.cast::<i32>() = 1i32.wrapping_neg();
            });
            let available_devices_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let available_devices = available_devices_storage.create(|dst| {
                ffi::threaded_sound_get_available_devices(
                    dst,
                    ffi::engine_get_sound(ffi::engine_instance()),
                );
            });
            if *device_selection.cast::<i32>() == 1i32.wrapping_neg() {
                {
                    let mut i_2: u32 = 0i32 as u32;
                    while (i_2 as u64) < view::elements::<32>(available_devices).len() {
                        {
                            if {
                                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::strmtch(
                                    view::elements::<32>(available_devices).get(i_2 as u64),
                                    tmp_15.create(|dst| {
                                        ffi::string_variant_str(
                                            dst,
                                            ffi::config_at(
                                                ffi::global_config(),
                                                tmp_14.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(c"preferred_audio_device"),
                                                    );
                                                }),
                                            ),
                                        );
                                    }),
                                )
                            } {
                                *device_selection.cast::<i32>() = i_2 as i32;
                            }
                        }
                        i_2 = i_2.wrapping_add(1u32);
                    }
                }
            }
            let used_device_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let used_device = used_device_storage.create(|dst| {
                ffi::threaded_sound_get_used_device(
                    dst,
                    ffi::engine_get_sound(ffi::engine_instance()),
                );
            });
            let devices_storage = std::pin::pin!(Storage::<128>::new(None));
            let devices = devices_storage.zeroed();
            let mut audio_device_count: i32 = 0i32;
            {
                let mut i_3: u32 = 0i32 as u32;
                while (i_3 < (16i32 as u32))
                    && ((i_3 as u64) < view::elements::<32>(available_devices).len())
                {
                    {
                        *(array_element::<8>(devices, i_3 as isize)).cast::<Ptr>() =
                            view::characters(
                                view::elements::<32>(available_devices).get(i_3 as u64),
                            )
                            .first;
                        if *device_selection.cast::<i32>() == 1i32.wrapping_neg() {
                            if ffi::strmtch(
                                used_device,
                                view::elements::<32>(available_devices).get(i_3 as u64),
                            ) {
                                *device_selection.cast::<i32>() = i_3 as i32;
                            }
                        }
                        audio_device_count = audio_device_count.wrapping_add(1i32);
                    }
                    i_3 = i_3.wrapping_add(1u32);
                }
            }
            if *device_selection.cast::<i32>() == 1i32.wrapping_neg() {
                *device_selection.cast::<i32>() = 0i32;
            }
            crate::gui::dimgui::format::text(format!(
                "Used Device: {}",
                crate::gui::controls::string(view::characters(used_device).first)
            ));
            crate::gui::dimgui::format::text(
                "You will need to restart to apply new audio device usage.",
            );
            if ffi::im_gui_combo_2(
                c_text(c"Preferred Audio Device"),
                device_selection,
                devices,
                audio_device_count,
            ) {
                if *device_selection.cast::<i32>() < audio_device_count {
                    {
                        crate::logging::Line::new(INFO, b"__", b"settings_screen.cpp", 651)
                            .bytes(b"Setting new preferred audio device: ")
                            .c_string(
                                *(array_element::<8>(
                                    devices,
                                    *device_selection.cast::<i32>() as isize,
                                ))
                                .cast::<Ptr>(),
                            )
                            .newline();
                    }
                    ffi::string_variant_assign_6(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"preferred_audio_device"),
                        ),
                        *(array_element::<8>(devices, *device_selection.cast::<i32>() as isize))
                            .cast::<Ptr>(),
                    );
                }
            }
            ffi::im_gui_end_menu();
        }
        if ffi::im_gui_begin_menu(c_text(c"Game")) {
            let mut dropdown_val: i32 = 0i32;
            dropdown_val = 2i32.wrapping_sub(ffi::string_variant_to_number(ffi::config_get_ref_2(
                ffi::global_config(),
                c_text(c"blood"),
            )));
            if ffi::im_gui_combo(
                c_text(c"Blood amount"),
                (&raw mut dropdown_val).cast::<u8>(),
                b"Full\x00No dripping\x00None\x00\x00\x00"
                    .as_ptr()
                    .cast_mut(),
            ) {
                let val_3: i32 = 2i32.wrapping_sub(dropdown_val);
                ffi::string_variant_assign_2(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"blood")),
                    val_3,
                );
                ffi::graphics_config_set_blood(
                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                    val_3,
                );
            }
            const BLOOD_COLORS: [view::Components<3>; 4] = [
                view::Components([0.4, 0., 0.]),
                view::Components([0., 0.4, 0.]),
                view::Components([0., 0.4, 0.4]),
                view::Components([0.1, 0.1, 0.1]),
            ];
            let blood_color_storage = std::pin::pin!(Storage::<12>::new(None));
            let blood_color = {
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                blood_color_storage.create(|dst| {
                    ffi::graphics_config_blood_color_from_string(tmp_18.create(|dst| {
                        ffi::string_variant_str(
                            dst,
                            crate::internal::config::lookup::global_value("blood_color"),
                        );
                    }))
                    .store(dst);
                })
            };
            // A custom color stays intact until the dropdown changes.
            let tint = view::Components::<3>::load(blood_color);
            dropdown_val = (1..BLOOD_COLORS.len())
                .find(|&index| tint.sub(BLOOD_COLORS[index]).length_squared() < 0.01)
                .unwrap_or(0) as i32;
            if ffi::im_gui_combo(
                c_text(c"Blood color"),
                (&raw mut dropdown_val).cast::<u8>(),
                b"Red\x00Green\x00Cyan\x00Black\x00\x00\x00"
                    .as_ptr()
                    .cast_mut(),
            ) {
                let mut value = BLOOD_COLORS
                    .get(dropdown_val as usize)
                    .copied()
                    .unwrap_or(view::Components::splat(0.0));
                let col: Ptr = (&raw mut value).cast();
                let oss_storage =
                    std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
                let oss = oss_storage.create(|dst| {
                    ffi::init_basic_ostringstream(dst);
                });
                ffi::basic_ostream_append(
                    ffi::std_append(
                        ffi::basic_ostream_append(
                            ffi::std_append(
                                ffi::basic_ostream_append(
                                    oss,
                                    *(col.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>(),
                                ),
                                c_text(c" "),
                            ),
                            *(col.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        ),
                        c_text(c" "),
                    ),
                    *(col.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
                );
                {
                    let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::string_variant_assign(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"blood_color")),
                        tmp_19.create(|dst| {
                            ffi::basic_ostringstream_str(dst, oss);
                        }),
                    );
                }
                ffi::graphics_config_set_blood_color(
                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                    col,
                );
            }
            let mut checkbox_val_2: bool =
                { crate::internal::config::lookup::boolean("split_screen") };
            if ffi::im_gui_checkbox(
                c_text(c"Split screen"),
                (&raw mut checkbox_val_2).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"split_screen")),
                    checkbox_val_2,
                );
                ffi::graphics_config_set_split_screen(
                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                    checkbox_val_2,
                );
            }
            let can_edit_match: bool = !(ffi::online_is_active(ffi::online_instance()))
                || ffi::online_is_lobby_host(ffi::online_instance(), ffi::match_settings_actor());
            let mut difficulty_hud: bool =
                { crate::internal::config::lookup::boolean("show_difficulty_readout") };
            if ffi::im_gui_checkbox(
                c_text(c"Show difficulty scaling HUD"),
                (&raw mut difficulty_hud).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"show_difficulty_readout")),
                    difficulty_hud,
                );
            }
            ffi::im_gui_same_line();
            let mut stats_hud: bool =
                { crate::internal::config::lookup::boolean("show_stats_readout") };
            if ffi::im_gui_checkbox(
                c_text(c"Show progression stats HUD"),
                (&raw mut stats_hud).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"show_stats_readout")),
                    stats_hud,
                );
            }
            let mut ledges: bool = { crate::internal::config::lookup::boolean("auto_ledge_grab") };
            ffi::im_gui_begin_disabled(
                ffi::online_is_active(ffi::online_instance())
                    && !(ffi::online_is_lobby_leader(
                        ffi::online_instance(),
                        ffi::match_settings_actor(),
                    )),
            );
            if ffi::im_gui_checkbox(
                c_text(c"Automatic ledge grab"),
                (&raw mut ledges).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"auto_ledge_grab")),
                    ledges,
                );
            }
            ffi::im_gui_end_disabled();
            if !can_edit_match {
                crate::gui::dimgui::format::disabled("The host controls match difficulty.");
            }
            ffi::im_gui_begin_disabled(!can_edit_match);
            let session: Ptr = ffi::online_instance();
            let scaling_available: bool = {
                let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::mod_loading_has_session_feature(
                    ffi::mod_loading_instance(),
                    tmp_24.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"scaling"));
                    }),
                ) && (((!ffi::online_is_active(session)
                    || ffi::online_is_campaign_play_mode(session))
                    || ffi::online_is_survival_mode(session))
                    || ffi::std_equal(
                        ffi::online_lobby_mode(session),
                        c_text(c"com-wolfire-arena"),
                    ))
            };
            if ffi::im_gui_begin_menu(c_text(c"Difficulty")) {
                let mut difficulty_mode: i32 = {
                    if crate::internal::config::lookup::boolean("difficulty_scaling") {
                        1i32
                    } else {
                        0i32
                    }
                };
                let difficulty_modes_storage = std::pin::pin!(Storage::<16>::new(None));
                let difficulty_modes = difficulty_modes_storage.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(0).cast::<Ptr>() = c_text(c"Traditional");
                        *dst.add(8).cast::<Ptr>() = c_text(c"Scaling");
                    };
                });
                if scaling_available
                    && ffi::im_gui_combo_2(
                        c_text(c"Difficulty mode"),
                        (&raw mut difficulty_mode).cast::<u8>(),
                        difficulty_modes,
                        2i32,
                    )
                {
                    {
                        let tmp_26 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_27 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::set_match_setting(
                            tmp_26.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"difficulty_scaling"));
                            }),
                            tmp_27.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    if difficulty_mode != 0i32 {
                                        c_text(c"true")
                                    } else {
                                        c_text(c"false")
                                    },
                                );
                            }),
                        );
                    }
                }
                let presets_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let presets = presets_storage.create(|dst| {
                    ffi::config_get_difficulty_presets(dst, ffi::global_config());
                });
                let choices_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                let choices = choices_storage.create(|dst| {
                    ffi::init_vector(dst);
                });
                let mut selected: i32 = 1i32.wrapping_neg();
                let current_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let current = current_storage.create(|dst| {
                    ffi::config_get_difficulty_preset(
                        dst,
                        ffi::global_config(),
                        !(ffi::online_is_active(ffi::online_instance())),
                    );
                });
                {
                    let mut i_4: u64 = 0i32 as u64;
                    while i_4 < view::elements::<32>(presets).len() {
                        {
                            {
                                let tmp_28 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::vector_push_back_2(
                                    choices,
                                    tmp_28.put(
                                        view::characters(view::elements::<32>(presets).get(i_4))
                                            .first,
                                    ),
                                );
                            }
                            if ffi::std_equal_2(current, view::elements::<32>(presets).get(i_4)) {
                                selected = i_4 as i32;
                            }
                        }
                        i_4 = i_4.wrapping_add(1u64);
                    }
                }
                if selected < 0i32 {
                    selected = view::elements::<8>(choices).len() as i32;
                    {
                        let tmp_29 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::vector_push_back_2(choices, tmp_29.put(c_text(c"Custom")));
                    }
                }
                if ffi::im_gui_combo_2(
                    c_text(c"Starting preset"),
                    (&raw mut selected).cast::<u8>(),
                    view::elements::<8>(choices).first,
                    view::elements::<8>(choices).len() as i32,
                ) && (selected < (view::elements::<32>(presets).len() as i32))
                {
                    {
                        let tmp_30 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::set_match_setting(
                            tmp_30.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"difficulty_preset"));
                            }),
                            view::elements::<32>(presets).get(selected as u64),
                        );
                    }
                }
                let models_storage = std::pin::pin!(Storage::<24>::new(None));
                let models = models_storage.create(|dst| {
                    {
                        zero_bytes(dst, 24);
                        *dst.add(0).cast::<Ptr>() = c_text(c"Legacy");
                        *dst.add(8).cast::<Ptr>() = c_text(c"Weighted");
                        *dst.add(16).cast::<Ptr>() = c_text(c"Localized");
                    };
                });
                let rule: i32 = { crate::internal::config::lookup::integer("armor_localized") };
                let mut armor_choice: i32 = if rule == 2i32 {
                    1i32
                } else {
                    if rule == 1i32 { 2i32 } else { 0i32 }
                };
                if ffi::im_gui_combo_2(
                    c_text(c"Armor protection"),
                    (&raw mut armor_choice).cast::<u8>(),
                    models,
                    3i32,
                ) {
                    {
                        let tmp_32 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_33 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::set_match_setting(
                            tmp_32.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"armor_localized"));
                            }),
                            tmp_33.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    if armor_choice == 1i32 {
                                        c_text(c"2")
                                    } else {
                                        if armor_choice == 2i32 {
                                            c_text(c"1")
                                        } else {
                                            c_text(c"0")
                                        }
                                    },
                                );
                            }),
                        );
                    }
                }
                if {
                    scaling_available
                        && crate::internal::config::lookup::boolean("difficulty_scaling")
                } {
                    let factor_storage = std::pin::pin!(Storage::<1>::new(None));
                    let factor = factor_storage.create(|dst| {
                        {
                            zero_bytes(dst, 1);
                        };
                    });
                    ffi::im_gui_separator();
                    draw_settings_im_gui_factor(
                        factor,
                        c_text(c"Party stats and reinforcements"),
                        c_text(c"campaign_mp_scaling"),
                    );
                    draw_settings_im_gui_factor(
                        factor,
                        c_text(c"Physical armor"),
                        c_text(c"campaign_armor_scaling"),
                    );
                    draw_settings_im_gui_factor(
                        factor,
                        c_text(c"Weapons for extra enemies"),
                        c_text(c"campaign_weapon_scaling"),
                    );
                    let rates_storage = std::pin::pin!(Storage::<40>::new(None));
                    let rates = rates_storage.create(|dst| {
                        {
                            zero_bytes(dst, 40);
                            *dst.add(0).cast::<Ptr>() = c_text(c"Off");
                            *dst.add(8).cast::<Ptr>() = c_text(c"Gentle");
                            *dst.add(16).cast::<Ptr>() = c_text(c"Standard");
                            *dst.add(24).cast::<Ptr>() = c_text(c"Brisk");
                            *dst.add(32).cast::<Ptr>() = c_text(c"Nightmare");
                        };
                    });
                    let colors_storage = std::pin::pin!(Storage::<80>::new(None));
                    let colors = colors_storage.create(|dst| {
                        {
                            zero_bytes(dst, 80);
                            ffi::init_im_vec4(dst.add(0), 0.45_f32, 0.45_f32, 0.45_f32, 1_f32);
                            ffi::init_im_vec4(dst.add(16), 0.29_f32, 0.92_f32, 0.53_f32, 1_f32);
                            ffi::init_im_vec4(dst.add(32), 1_f32, 0.84_f32, 0.24_f32, 1_f32);
                            ffi::init_im_vec4(
                                dst.add(48),
                                0.75f32,
                                0i32 as f32,
                                0i32 as f32,
                                1_f32,
                            );
                            ffi::init_im_vec4(dst.add(64), 0.58_f32, 0.29_f32, 0.91_f32, 1_f32);
                        };
                    });
                    let rate_buttons_storage = std::pin::pin!(Storage::<16>::new(None));
                    let rate_buttons = rate_buttons_storage.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(0).cast::<Ptr>() = colors;
                            *dst.add(8).cast::<Ptr>() = rates;
                        };
                    });
                    draw_settings_im_gui_rate_buttons(
                        rate_buttons,
                        c_text(c"AI scaling"),
                        c_text(c"campaign_ai_scaling_rate"),
                        true,
                    );
                    if ffi::online_is_active(ffi::online_instance()) {
                        let progression_storage = std::pin::pin!(Storage::<8>::new(None));
                        let progression = progression_storage.create(|dst| {
                            {
                                zero_bytes(dst, 8);
                                *dst.add(0).cast::<Ptr>() = rate_buttons;
                            };
                        });
                        ffi::im_gui_separator();
                        draw_settings_im_gui_progression(
                            progression,
                            c_text(c"Active time"),
                            c_text(c"challenge_time"),
                        );
                        if !(view::characters(ffi::online_lobby_campaign(ffi::online_instance()))
                            .is_empty())
                            && ffi::std_different_2(
                                ffi::online_lobby_campaign(ffi::online_instance()),
                                c_text(c"com-wolfire-sandbox-levels"),
                            )
                        {
                            draw_settings_im_gui_progression(
                                progression,
                                c_text(c"Level / match completion"),
                                c_text(c"challenge_round"),
                            );
                        }
                        let performance_modes_storage = std::pin::pin!(Storage::<32>::new(None));
                        let performance_modes = performance_modes_storage.create(|dst| {
                            {
                                zero_bytes(dst, 32);
                                *dst.add(0).cast::<Ptr>() = c_text(c"Off");
                                *dst.add(8).cast::<Ptr>() = c_text(c"On win");
                                *dst.add(16).cast::<Ptr>() = c_text(c"On loss");
                                *dst.add(24).cast::<Ptr>() = c_text(c"Forced-50");
                            };
                        });
                        let mut performance: i32 = {
                            let tmp_35 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::online_mode_setting(
                                ffi::online_instance(),
                                tmp_35.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"challenge_performance"));
                                }),
                            )
                        };
                        if ffi::im_gui_combo_2(
                            c_text(c"Performance scaling"),
                            (&raw mut performance).cast::<u8>(),
                            performance_modes,
                            4i32,
                        ) {
                            {
                                let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::online_set_mode_setting(
                                    ffi::online_instance(),
                                    tmp_36.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"challenge_performance"),
                                        );
                                    }),
                                    performance,
                                    ffi::match_settings_actor(),
                                );
                            }
                        }
                        if performance != 0i32 {
                            draw_settings_im_gui_progression(
                                progression,
                                c_text(c"Performance strength"),
                                c_text(c"challenge_performance_rate"),
                            );
                        }
                        crate::gui::dimgui::format::disabled("Loss = all human teammates down.");
                    }
                }
                let mut speed: f32 =
                    { crate::internal::config::lookup::float("global_time_scale_mult") };
                if ffi::im_gui_slider_float(
                    c_text(c"Game speed"),
                    (&raw mut speed).cast::<u8>(),
                    0.5f32,
                    1.0f32,
                ) {
                    {
                        let tmp_38 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_39 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::set_match_setting(
                            tmp_38.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"global_time_scale_mult"));
                            }),
                            tmp_39.create(|dst| {
                                ffi::std_to_string_2(dst, speed);
                            }),
                        );
                    }
                }
                let mut difficulty: f32 =
                    { crate::internal::config::lookup::float("game_difficulty") };
                if ffi::im_gui_slider_float(
                    c_text(c"Game difficulty"),
                    (&raw mut difficulty).cast::<u8>(),
                    0.0f32,
                    1.0f32,
                ) {
                    {
                        let tmp_41 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_42 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::set_match_setting(
                            tmp_41.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"game_difficulty"));
                            }),
                            tmp_42.create(|dst| {
                                ffi::std_to_string_2(dst, difficulty);
                            }),
                        );
                    }
                }
                let mut tutorials: bool = { crate::internal::config::lookup::boolean("tutorials") };
                if ffi::im_gui_checkbox(c_text(c"Tutorials"), (&raw mut tutorials).cast::<u8>()) {
                    {
                        let tmp_44 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_45 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::set_match_setting(
                            tmp_44.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"tutorials"));
                            }),
                            tmp_45.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    if tutorials {
                                        c_text(c"true")
                                    } else {
                                        c_text(c"false")
                                    },
                                );
                            }),
                        );
                    }
                }
                ffi::im_gui_end_menu();
            }
            ffi::im_gui_end_disabled();
            ffi::im_gui_end_menu();
        }
        if ffi::im_gui_begin_menu(c_text(c"Controls")) {
            let mut slider_val_4: i32 = 0i32;
            {
                slider_val_4 = ((crate::internal::config::lookup::float("mouse_sensitivity")
                    * 40.0f32)
                    + 0.5f32) as i32;
            }
            if ffi::im_gui_slider_int(
                c_text(c"Mouse sensitivity"),
                (&raw mut slider_val_4).cast::<u8>(),
                0i32,
                100i32,
                c_text(c"%.0f%%"),
            ) {
                let val_4: f32 = (slider_val_4 as f32) / 40.0f32;
                ffi::string_variant_assign_4(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"mouse_sensitivity")),
                    val_4,
                );
                ffi::input_set_mouse_sensitivity(ffi::input_instance(), val_4);
            }
            let mut checkbox_val_3: bool = false;
            {
                checkbox_val_3 = crate::internal::config::lookup::boolean("invert_x_mouse_look");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Invert mouse X"),
                (&raw mut checkbox_val_3).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"invert_x_mouse_look")),
                    checkbox_val_3,
                );
                ffi::input_set_invert_x_mouse_look(ffi::input_instance(), checkbox_val_3);
            }
            {
                checkbox_val_3 = crate::internal::config::lookup::boolean("invert_y_mouse_look");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Invert mouse Y"),
                (&raw mut checkbox_val_3).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"invert_y_mouse_look")),
                    checkbox_val_3,
                );
                ffi::input_set_invert_y_mouse_look(ffi::input_instance(), checkbox_val_3);
            }
            {
                checkbox_val_3 = crate::internal::config::lookup::boolean("use_raw_input");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Raw mouse input"),
                (&raw mut checkbox_val_3).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"use_raw_input")),
                    checkbox_val_3,
                );
                ffi::input_use_raw_input(ffi::input_instance(), checkbox_val_3);
            }
            {
                checkbox_val_3 = crate::internal::config::lookup::boolean("auto_camera");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Automatic camera"),
                (&raw mut checkbox_val_3).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"auto_camera")),
                    checkbox_val_3,
                );
                let num_cameras: i32 = ffi::active_cameras_num_cameras();
                let curr_id: i32 = ffi::active_cameras_get_id();
                {
                    let mut i_5: i32 = 0i32;
                    while i_5 < num_cameras {
                        {
                            ffi::active_cameras_set(i_5);
                            ffi::camera_set_auto_camera(ffi::active_cameras_get(), checkbox_val_3);
                        }
                        i_5 = i_5.wrapping_add(1i32);
                    }
                }
                ffi::active_cameras_set(curr_id);
            }
            static ONCE_KEY_SELECTED: OnceValue<4> = OnceValue::new(None);
            let key_selected = ONCE_KEY_SELECTED.get(|dst| {
                *dst.cast::<i32>() = 1i32.wrapping_neg();
            });
            let commands_storage = std::pin::pin!(Storage::<152>::new(None));
            let commands = commands_storage.create(|dst| {
                {
                    zero_bytes(dst, 152);
                    *dst.add(0).cast::<Ptr>() = c_text(c"Forwards");
                    *dst.add(8).cast::<Ptr>() = c_text(c"key[up]");
                    *dst.add(16).cast::<Ptr>() = c_text(c"Backwards");
                    *dst.add(24).cast::<Ptr>() = c_text(c"key[down]");
                    *dst.add(32).cast::<Ptr>() = c_text(c"Left");
                    *dst.add(40).cast::<Ptr>() = c_text(c"key[left]");
                    *dst.add(48).cast::<Ptr>() = c_text(c"Right");
                    *dst.add(56).cast::<Ptr>() = c_text(c"key[right]");
                    *dst.add(64).cast::<Ptr>() = c_text(c"Jump");
                    *dst.add(72).cast::<Ptr>() = c_text(c"key[jump]");
                    *dst.add(80).cast::<Ptr>() = c_text(c"Crouch");
                    *dst.add(88).cast::<Ptr>() = c_text(c"key[crouch]");
                    *dst.add(96).cast::<Ptr>() = c_text(c"Slow motion");
                    *dst.add(104).cast::<Ptr>() = c_text(c"key[slow]");
                    *dst.add(112).cast::<Ptr>() = c_text(c"Equip/sheathe item");
                    *dst.add(120).cast::<Ptr>() = c_text(c"key[item]");
                    *dst.add(128).cast::<Ptr>() = c_text(c"Throw/pick-up item");
                    *dst.add(136).cast::<Ptr>() = c_text(c"key[drop]");
                    *dst.add(144).cast::<Ptr>() = b"\x00\x00".as_ptr().cast_mut();
                };
            });
            ffi::im_gui_columns(2i32);
            let mut id: i32 = 0i32;
            {
                let mut i_6: i32 = 0i32;
                while (*(*(array_element::<8>(commands, i_6 as isize)).cast::<Ptr>()).cast::<i8>()
                    as i32)
                    != (0i8 as i32)
                {
                    {
                        ffi::im_gui_push_item_width(1i32.wrapping_neg() as f32);
                        if i_6 == *key_selected.cast::<i32>() {
                            crate::gui::dimgui::format::text("Enter input");
                        } else {
                            ffi::im_gui_push_id_2(id);
                            if {
                                let tmp_51 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_52 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::im_gui_button(
                                    view::characters(tmp_52.create(|dst| {
                                        ffi::string_variant_str(
                                            dst,
                                            ffi::config_at(
                                                ffi::global_config(),
                                                tmp_51.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        *(array_element::<8>(
                                                            commands,
                                                            i_6.wrapping_add(1i32) as isize,
                                                        ))
                                                        .cast::<Ptr>(),
                                                    );
                                                }),
                                            ),
                                        );
                                    }))
                                    .first,
                                )
                            } {
                                *key_selected.cast::<i32>() = i_6;
                            }
                            ffi::im_gui_pop_id();
                            id = id.wrapping_add(1i32);
                        }
                        ffi::im_gui_pop_item_width();
                        ffi::im_gui_next_column();
                        ffi::im_gui_push_id_2(id);
                        crate::gui::dimgui::format::text(crate::gui::controls::string(
                            *(array_element::<8>(commands, i_6 as isize)).cast::<Ptr>(),
                        ));
                        ffi::im_gui_pop_id();
                        id = id.wrapping_add(1i32);
                        ffi::im_gui_next_column();
                    }
                    i_6 = i_6.wrapping_add(2i32);
                }
            }
            if *key_selected.cast::<i32>() != 1i32.wrapping_neg() {
                ffi::im_gui_capture_keyboard_from_app();
                ffi::im_gui_capture_mouse_from_app();
                {
                    let mut i_7: i32 = 0i32;
                    while i_7 < 512i32 {
                        {
                            if ffi::im_gui_is_key_down(i_7) {
                                let mut val_5: i32 = i_7;
                                if val_5 > (SDLK_Z as i32) {
                                    val_5 = ((val_5.wrapping_add(SDLK_CAPSLOCK as i32))
                                        .wrapping_sub(1i32))
                                    .wrapping_sub(SDLK_Z as i32);
                                }
                                ffi::string_variant_assign_6(
                                    ffi::config_get_ref_2(
                                        ffi::global_config(),
                                        *(array_element::<8>(
                                            commands,
                                            (*key_selected.cast::<i32>()).wrapping_add(1i32)
                                                as isize,
                                        ))
                                        .cast::<Ptr>(),
                                    ),
                                    ffi::sdl_keycode_to_string(val_5),
                                );
                                ffi::input_set_from_config(
                                    ffi::input_instance(),
                                    ffi::global_config(),
                                );
                                *key_selected.cast::<i32>() = 1i32.wrapping_neg();
                            }
                        }
                        i_7 = i_7.wrapping_add(1i32);
                    }
                }
            }
            ffi::im_gui_columns(1i32);
            ffi::im_gui_end_menu();
        }
        if ffi::im_gui_begin_menu(c_text(c"Camera")) {
            let mut slider_val_5: i32 = 0i32;
            {
                slider_val_5 = crate::internal::config::lookup::float("chase_camera_fov") as i32;
            }
            if slider_val_5 == 0i32 {
                slider_val_5 = 90i32;
            }
            if ffi::im_gui_slider_int(
                c_text(c"Chase Camera FOV"),
                (&raw mut slider_val_5).cast::<u8>(),
                1i32,
                180i32,
                c_text(c"%.0f degrees"),
            ) {
                ffi::string_variant_assign_4(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"chase_camera_fov")),
                    slider_val_5 as f32,
                );
            }
            {
                slider_val_5 = crate::internal::config::lookup::float("editor_camera_fov") as i32;
            }
            if slider_val_5 == 0i32 {
                slider_val_5 = 90i32;
            }
            if ffi::im_gui_slider_int(
                c_text(c"Editor Camera FOV"),
                (&raw mut slider_val_5).cast::<u8>(),
                1i32,
                180i32,
                c_text(c"%.0f degrees"),
            ) {
                ffi::string_variant_assign_4(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"editor_camera_fov")),
                    slider_val_5 as f32,
                );
            }
            crate::gui::dimgui::format::text("+/- key to change current FOV");
            crate::gui::dimgui::format::text("0 to reset to 90");
            ffi::im_gui_end_menu();
        }
        if ffi::im_gui_begin_menu(c_text(c"Debug")) {
            let mut checkbox_val_4: bool = false;
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("debug_keys");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Debug keys"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"debug_keys")),
                    checkbox_val_4,
                );
                *ffi::input_instance().add(INPUT_DEBUG_KEYS).cast::<bool>() = checkbox_val_4;
            }
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("skip_loading_pause");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Skip Loading Pause 'press any key'"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"skip_loading_pause")),
                    checkbox_val_4,
                );
            }
            ffi::im_gui_checkbox(
                c_text(c"Dynamic Character Cubemap"),
                ffi::graphics_instance()
                    .add(GRAPHICS_CONFIG)
                    .add(GRAPHICS_CONFIG_DYNAMIC_CHARACTER_CUBEMAP),
            );
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("decal_normals");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Decal normal maps"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"decal_normals")),
                    checkbox_val_4,
                );
            }
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("visible_raycasts");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Visible Raycasts"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"visible_raycasts")),
                    checkbox_val_4,
                );
            }
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("visible_sound_spheres");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Visible Sound Spheres"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"visible_sound_spheres")),
                    checkbox_val_4,
                );
                *ffi::debug_draw_aux_instance()
                    .add(DEBUG_DRAW_AUX_VISIBLE_SOUND_SPHERES)
                    .cast::<bool>() = checkbox_val_4;
            }
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("sound_label");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Sound Display"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"sound_label")),
                    checkbox_val_4,
                );
            }
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("fps_label");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Performance HUD (FPS and network)"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"fps_label")),
                    checkbox_val_4,
                );
            }
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("editor_mode");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Start Level In Editor"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"editor_mode")),
                    checkbox_val_4,
                );
            }
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("main_menu");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Start In Main Menu"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"main_menu")),
                    checkbox_val_4,
                );
            }
            let k_buf_size: i32 = 256i32;
            let buf_storage = std::pin::pin!(Storage::<256>::new(None));
            let buf = buf_storage.zeroed();
            {
                let tmp_65 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_3(
                    buf,
                    k_buf_size,
                    c_text(c"%s"),
                    view::characters(tmp_65.create(|dst| {
                        ffi::string_variant_str(
                            dst,
                            crate::internal::config::lookup::global_value("debug_load_level"),
                        );
                    }))
                    .first,
                );
            }
            if ffi::im_gui_input_text(c_text(c"Level to load"), buf, k_buf_size as u64) {
                ffi::string_variant_assign_7(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"debug_load_level")),
                    buf,
                );
            }
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("seamless_cubemaps");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Seamless Cubemaps"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"seamless_cubemaps")),
                    checkbox_val_4,
                );
                ffi::graphics_set_seamless_cubemaps(ffi::graphics_instance(), checkbox_val_4);
            }
            if ffi::im_gui_begin_menu(c_text(c"Animation")) {
                ffi::im_gui_checkbox(
                    c_text(c"Disable IK"),
                    ffi::global_animation_config().add(ANIMATION_CONFIG_K_DISABLE_IK),
                );
                ffi::im_gui_checkbox(
                    c_text(c"Disable Modifiers"),
                    ffi::global_animation_config().add(ANIMATION_CONFIG_K_DISABLE_MODIFIERS),
                );
                ffi::im_gui_checkbox(
                    c_text(c"Disable Soft Animation"),
                    ffi::global_animation_config().add(ANIMATION_CONFIG_K_DISABLE_SOFT_ANIMATION),
                );
                ffi::im_gui_checkbox(
                    c_text(c"Disable Interpolation"),
                    ffi::global_animation_config().add(ANIMATION_CONFIG_K_DISABLE_INTERPOLATION),
                );
                ffi::im_gui_checkbox(
                    c_text(c"Disable Animation Layers"),
                    ffi::global_animation_config().add(ANIMATION_CONFIG_K_DISABLE_ANIMATION_LAYERS),
                );
                ffi::im_gui_checkbox(
                    c_text(c"Disable Animation Mix"),
                    ffi::global_animation_config().add(ANIMATION_CONFIG_K_DISABLE_ANIMATION_MIX),
                );
                ffi::im_gui_checkbox(
                    c_text(c"Disable Animation Transition"),
                    ffi::global_animation_config()
                        .add(ANIMATION_CONFIG_K_DISABLE_ANIMATION_TRANSITION),
                );
                ffi::im_gui_checkbox(
                    c_text(c"Disable Physics Interpolation"),
                    ffi::global_animation_config()
                        .add(ANIMATION_CONFIG_K_DISABLE_PHYSICS_INTERPOLATION),
                );
                ffi::im_gui_checkbox(
                    c_text(c"Force Idle Anim"),
                    ffi::global_animation_config().add(ANIMATION_CONFIG_K_FORCE_IDLE_ANIM),
                );
                ffi::im_gui_end_menu();
            }
            if ffi::im_gui_begin_menu(c_text(c"Movement")) {
                {
                    checkbox_val_4 =
                        crate::internal::config::lookup::boolean("debug_draw_collision_spheres");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Show Collision Spheres"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"debug_draw_collision_spheres"),
                        ),
                        checkbox_val_4,
                    );
                }
                {
                    checkbox_val_4 =
                        crate::internal::config::lookup::boolean("debug_draw_combat_debug");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Show Combat State"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"debug_draw_combat_debug"),
                        ),
                        checkbox_val_4,
                    );
                }
                {
                    checkbox_val_4 =
                        crate::internal::config::lookup::boolean("debug_draw_vis_lines");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Draw Vis Lines"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"debug_draw_vis_lines"),
                        ),
                        checkbox_val_4,
                    );
                }
                {
                    checkbox_val_4 = crate::internal::config::lookup::boolean("debug_draw_bones");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Draw Bones"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"debug_draw_bones")),
                        checkbox_val_4,
                    );
                }
                ffi::im_gui_end_menu();
            }
            if ffi::im_gui_begin_menu(c_text(c"AI")) {
                {
                    checkbox_val_4 =
                        crate::internal::config::lookup::boolean("debug_show_ai_state");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Show AI State"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"debug_show_ai_state")),
                        checkbox_val_4,
                    );
                }
                {
                    checkbox_val_4 =
                        crate::internal::config::lookup::boolean("debug_draw_stealth_debug");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Show AI Awareness State"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"debug_draw_stealth_debug"),
                        ),
                        checkbox_val_4,
                    );
                }
                {
                    checkbox_val_4 = crate::internal::config::lookup::boolean("debug_show_ai_path");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Show AI Path"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"debug_show_ai_path")),
                        checkbox_val_4,
                    );
                }
                {
                    checkbox_val_4 = crate::internal::config::lookup::boolean("debug_show_ai_jump");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Show AI Jump"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"debug_show_ai_jump")),
                        checkbox_val_4,
                    );
                }
                {
                    checkbox_val_4 =
                        crate::internal::config::lookup::boolean("debug_show_ai_investigate");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Show AI Investigate"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"debug_show_ai_investigate"),
                        ),
                        checkbox_val_4,
                    );
                }
                {
                    checkbox_val_4 =
                        crate::internal::config::lookup::boolean("debug_mouse_path_test");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"AI Mouse Path Testing"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"debug_mouse_path_test"),
                        ),
                        checkbox_val_4,
                    );
                }
                ffi::im_gui_end_menu();
            }
            if ffi::im_gui_begin_menu(c_text(c"Graphics")) {
                {
                    checkbox_val_4 = crate::internal::config::lookup::boolean("albedo_only");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Albedo Only"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"albedo_only")),
                        checkbox_val_4,
                    );
                    *ffi::global_g_albedo_only().cast::<bool>() = checkbox_val_4;
                }
                {
                    checkbox_val_4 = crate::internal::config::lookup::boolean("no_decals");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"No Light/Decal system"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"no_decals")),
                        checkbox_val_4,
                    );
                    *ffi::global_g_no_decals().cast::<bool>() = checkbox_val_4;
                }
                {
                    checkbox_val_4 = crate::internal::config::lookup::boolean("no_decal_elements");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"No Lights or Decals"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"no_decal_elements")),
                        checkbox_val_4,
                    );
                    *ffi::global_g_no_decal_elements().cast::<bool>() = checkbox_val_4;
                }
                {
                    checkbox_val_4 = crate::internal::config::lookup::boolean("occlusion_query");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Occlusion Queries"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"occlusion_query")),
                        checkbox_val_4,
                    );
                    *ffi::global_g_perform_occlusion_query().cast::<bool>() = checkbox_val_4;
                }
                {
                    checkbox_val_4 =
                        crate::internal::config::lookup::boolean("gamma_correct_final_output");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Gamma Correct Final Output"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"gamma_correct_final_output"),
                        ),
                        checkbox_val_4,
                    );
                    *ffi::global_g_gamma_correct_final_output().cast::<bool>() = checkbox_val_4;
                }
                if ffi::global_gl_version_4_0() {
                    {
                        checkbox_val_4 =
                            crate::internal::config::lookup::boolean("single_pass_shadow_cascade");
                    }
                    if ffi::im_gui_checkbox(
                        c_text(c"Single-Pass Shadow Cascade"),
                        (&raw mut checkbox_val_4).cast::<u8>(),
                    ) {
                        ffi::string_variant_assign_3(
                            ffi::config_get_ref_2(
                                ffi::global_config(),
                                c_text(c"single_pass_shadow_cascade"),
                            ),
                            checkbox_val_4,
                        );
                        *ffi::global_g_single_pass_shadow_cascade().cast::<bool>() = checkbox_val_4;
                    }
                }
                {
                    checkbox_val_4 = crate::internal::config::lookup::boolean("no_detailmaps");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Disable detail maps"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"no_detailmaps")),
                        checkbox_val_4,
                    );
                    *ffi::global_g_no_detailmaps().cast::<bool>() = checkbox_val_4;
                }
                checkbox_val_4 = *ffi::global_g_ubo_batch_multiplier_force_1x().cast::<bool>();
                if ffi::im_gui_checkbox(
                    c_text(c"Disable UBO Batch Multiplier"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    // Not saved to config (at least for now)
                    *ffi::global_g_ubo_batch_multiplier_force_1x().cast::<bool>() = checkbox_val_4;
                }
                {
                    checkbox_val_4 = crate::internal::config::lookup::boolean("volume_shadows");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Volume Shadows"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"volume_shadows")),
                        checkbox_val_4,
                    );
                }
                {
                    checkbox_val_4 = crate::internal::config::lookup::boolean("ssao");
                }
                if ffi::im_gui_checkbox(c_text(c"SSAO"), (&raw mut checkbox_val_4).cast::<u8>()) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"ssao")),
                        checkbox_val_4,
                    );
                }
                {
                    checkbox_val_4 = crate::internal::config::lookup::boolean("disable_fog");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Disable Fog"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(ffi::global_config(), c_text(c"disable_fog")),
                        checkbox_val_4,
                    );
                    {
                        *ffi::global_g_disable_fog().cast::<bool>() =
                            crate::internal::config::lookup::boolean("disable_fog");
                    }
                }
                {
                    checkbox_val_4 =
                        crate::internal::config::lookup::boolean("opengl_callback_errors");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"OpenGL Callbacks Errors"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"opengl_callback_errors"),
                        ),
                        checkbox_val_4,
                    );
                }
                {
                    checkbox_val_4 =
                        crate::internal::config::lookup::boolean("opengl_callback_error_dialog");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Dialog on OpenGL error"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"opengl_callback_error_dialog"),
                        ),
                        checkbox_val_4,
                    );
                }
                ffi::im_gui_end_menu();
            }
            if ffi::im_gui_begin_menu(c_text(c"Sound")) {
                {
                    checkbox_val_4 =
                        crate::internal::config::lookup::boolean("use_soundtrack_limiter");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Use Soundtrack Limiter"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::update_enable_layered_soundtrack_limiter(checkbox_val_4);
                }
                ffi::im_gui_end_menu();
            }
            if ffi::im_gui_begin_menu(c_text(c"Game")) {
                {
                    checkbox_val_4 =
                        crate::internal::config::lookup::boolean("block_cheating_progress");
                }
                if ffi::im_gui_checkbox(
                    c_text(c"Block Cheating Progress"),
                    (&raw mut checkbox_val_4).cast::<u8>(),
                ) {
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref_2(
                            ffi::global_config(),
                            c_text(c"block_cheating_progress"),
                        ),
                        checkbox_val_4,
                    );
                }
                ffi::im_gui_end_menu();
            }
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("allow_game_dir_save");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Allow Game Directory Save"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"allow_game_dir_save")),
                    checkbox_val_4,
                );
            }
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("no_auto_nav_mesh");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Disable Auto Navmesh Regen"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"no_auto_nav_mesh")),
                    checkbox_val_4,
                );
            }
            {
                checkbox_val_4 = crate::internal::config::lookup::boolean("no_texture_convert");
            }
            if ffi::im_gui_checkbox(
                c_text(c"Disable Auto Texture Conversion"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"no_texture_convert")),
                    checkbox_val_4,
                );
            }
            {
                let tmp_95 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                checkbox_val_4 = if ffi::config_has_key(
                    ffi::global_config(),
                    c_text(c"list_include_files_when_logging_mod_errors"),
                ) {
                    ffi::string_variant_to_number_2(ffi::config_at(
                        ffi::global_config(),
                        tmp_95.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"list_include_files_when_logging_mod_errors"),
                            );
                        }),
                    ))
                } else {
                    true
                };
            }
            if ffi::im_gui_checkbox(
                c_text(c"List Include Files When Logging Mod Errors"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(
                        ffi::global_config(),
                        c_text(c"list_include_files_when_logging_mod_errors"),
                    ),
                    checkbox_val_4,
                );
            }
            ffi::im_gui_separator();
            if ffi::im_gui_button(c_text(c"Clear local write cache (dangerous)")) {
                ffi::clear_cache(false);
            }
            if ffi::im_gui_button(c_text(c"List files that would be cleared from cache")) {
                ffi::clear_cache(true);
            }
            ffi::im_gui_separator();
            if ffi::im_gui_button(c_text(c"Show test error message")) {
                ffi::display_error(c_text(c"Error test title"), c_text(c"Error test body"));
            }
            if ffi::im_gui_button(c_text(c"Dump state")) {
                let s: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
                if !s.is_null() {
                    ffi::scene_graph_dump_state(s);
                }
                ffi::dump_angelscript_states();
                ffi::log_system_flush();
            }
            ffi::im_gui_separator();
            if ffi::im_gui_begin_menu(c_text(c"Campaign Progress (Dangerous)")) {
                if ffi::im_gui_button(c_text(c"Unlock all campaign levels")) {
                    let campaigns_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                    let campaigns = campaigns_storage.create(|dst| {
                        ffi::mod_loading_get_campaigns(dst, ffi::mod_loading_instance());
                    });
                    {
                        let range4_2: Ptr = campaigns;
                        let begin4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_2 = begin4_2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<1168>(range4_2).first);
                        });
                        let end4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_2 = end4_2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<1168>(range4_2).last);
                        });
                        while view::cursor(begin4_2) != view::cursor(end4_2) {
                            {
                                let camp_storage =
                                    std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
                                let camp = camp_storage.create(|dst| {
                                    ffi::init_campaign(dst, view::cursor(begin4_2));
                                });
                                {
                                    let tmp_96 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_97 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_98 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let s_2: Ptr = ffi::save_file_get_save(
                                        ffi::engine_instance().add(ENGINE_SAVE_FILE),
                                        tmp_96.create(|dst| {
                                            ffi::fixed_string_str(dst, camp.add(CAMPAIGN_ID));
                                        }),
                                        tmp_97.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"linear_campaign"));
                                        }),
                                        tmp_98.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c""));
                                        }),
                                    );
                                    {
                                        let mut k: u64 = 0i32 as u64;
                                        while k < view::elements::<824>(camp.add(CAMPAIGN_LEVELS))
                                            .len()
                                        {
                                            {
                                                {
                                                    let tmp_99 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    let tmp_100 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    ffi::saved_level_set_array_value(
                                                        s_2,
                                                        tmp_99.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                c_text(c"unlocked_levels"),
                                                            );
                                                        }),
                                                        k as i32,
                                                        tmp_100.create(|dst| {
                                                            ffi::fixed_string_str_2(
                                                                dst,
                                                                (view::elements::<824>(
                                                                    camp.add(CAMPAIGN_LEVELS),
                                                                )
                                                                .get(k))
                                                                .add(LEVEL_ID),
                                                            );
                                                        }),
                                                    );
                                                }
                                            }
                                            k = k.wrapping_add(1u64);
                                        }
                                    }
                                }
                            }
                            view::advance_cursor(begin4_2, 1168);
                        }
                    }
                    ffi::save_file_queue_write_in_place(
                        ffi::engine_instance().add(ENGINE_SAVE_FILE),
                    );
                }
                if ffi::im_gui_begin_menu(c_text(c"Unlock level in campaign")) {
                    let campaigns_2_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                    let campaigns_2 = campaigns_2_storage.create(|dst| {
                        ffi::mod_loading_get_campaigns(dst, ffi::mod_loading_instance());
                    });
                    {
                        let range4_3: Ptr = campaigns_2;
                        let begin4_3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_3 = begin4_3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<1168>(range4_3).first);
                        });
                        let end4_3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_3 = end4_3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<1168>(range4_3).last);
                        });
                        while view::cursor(begin4_3) != view::cursor(end4_3) {
                            {
                                let camp_2_storage =
                                    std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
                                let camp_2 = camp_2_storage.create(|dst| {
                                    ffi::init_campaign(dst, view::cursor(begin4_3));
                                });
                                {
                                    if ffi::im_gui_begin_menu(ffi::fixed_string_c_str(
                                        camp_2.add(CAMPAIGN_TITLE),
                                    )) {
                                        {
                                            let mut k_2: u64 = 0i32 as u64;
                                            while k_2
                                                < view::elements::<824>(camp_2.add(CAMPAIGN_LEVELS))
                                                    .len()
                                            {
                                                {
                                                    if ffi::im_gui_button(ffi::fixed_string_c_str(
                                                        (view::elements::<824>(
                                                            camp_2.add(CAMPAIGN_LEVELS),
                                                        )
                                                        .get(k_2))
                                                        .add(LEVEL_TITLE),
                                                    )) {
                                                        let tmp_101 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        let tmp_102 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        let tmp_103 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        let s_3: Ptr = ffi::save_file_get_save(
                                                            ffi::engine_instance()
                                                                .add(ENGINE_SAVE_FILE),
                                                            tmp_101.create(|dst| {
                                                                ffi::fixed_string_str(
                                                                    dst,
                                                                    camp_2.add(CAMPAIGN_ID),
                                                                );
                                                            }),
                                                            tmp_102.create(|dst| {
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                    c_text(c"linear_campaign"),
                                                                );
                                                            }),
                                                            tmp_103.create(|dst| {
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                    c_text(c""),
                                                                );
                                                            }),
                                                        );
                                                        {
                                                            let tmp_104 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            let tmp_105 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            ffi::saved_level_append_array_value_if_unique(
                                                                s_3,
                                                                 tmp_104.create(|dst|{ffi::init_basic_string(dst, c_text(c"unlocked_levels"));}),
                                                                 tmp_105.create(|dst|{
                                                                    ffi::fixed_string_str_2(
                                                                        dst,
                                                                         (view::elements::<824>(camp_2.add(CAMPAIGN_LEVELS)).get(k_2)).add(LEVEL_ID)
                                                                    );
                                                                })
                                                            );
                                                        }
                                                        ffi::save_file_queue_write_in_place(
                                                            ffi::engine_instance()
                                                                .add(ENGINE_SAVE_FILE),
                                                        );
                                                    }
                                                }
                                                k_2 = k_2.wrapping_add(1u64);
                                            }
                                        }
                                        ffi::im_gui_end_menu();
                                    }
                                }
                            }
                            view::advance_cursor(begin4_3, 1168);
                        }
                    }
                    ffi::im_gui_end_menu();
                }
                if ffi::im_gui_button(c_text(c"Clear all campaign progress")) {
                    let campaigns_3_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                    let campaigns_3 = campaigns_3_storage.create(|dst| {
                        ffi::mod_loading_get_campaigns(dst, ffi::mod_loading_instance());
                    });
                    {
                        let range4_4: Ptr = campaigns_3;
                        let begin4_4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_4 = begin4_4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<1168>(range4_4).first);
                        });
                        let end4_4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_4 = end4_4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<1168>(range4_4).last);
                        });
                        while view::cursor(begin4_4) != view::cursor(end4_4) {
                            {
                                let camp_3_storage =
                                    std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
                                let camp_3 = camp_3_storage.create(|dst| {
                                    ffi::init_campaign(dst, view::cursor(begin4_4));
                                });
                                {
                                    let tmp_106 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_107 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_108 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let s_4: Ptr = ffi::save_file_get_save(
                                        ffi::engine_instance().add(ENGINE_SAVE_FILE),
                                        tmp_106.create(|dst| {
                                            ffi::fixed_string_str(dst, camp_3.add(CAMPAIGN_ID));
                                        }),
                                        tmp_107.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"linear_campaign"));
                                        }),
                                        tmp_108.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c""));
                                        }),
                                    );
                                    ffi::saved_level_clear_data(s_4);
                                }
                            }
                            view::advance_cursor(begin4_4, 1168);
                        }
                    }
                    ffi::save_file_queue_write_in_place(
                        ffi::engine_instance().add(ENGINE_SAVE_FILE),
                    );
                }
                let difficulties_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let difficulties = difficulties_storage.create(|dst| {
                    ffi::config_get_difficulty_presets(dst, ffi::global_config());
                });
                if ffi::im_gui_begin_menu(c_text(c"Finish All Levels On Difficulty")) {
                    {
                        let range4_5: Ptr = difficulties;
                        let begin4_5_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_5 = begin4_5_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<32>(range4_5).first);
                        });
                        let end4_5_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_5 = end4_5_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<32>(range4_5).last);
                        });
                        while view::cursor(begin4_5) != view::cursor(end4_5) {
                            {
                                let difficulty_2: Ptr = view::cursor(begin4_5);
                                {
                                    if ffi::im_gui_button(view::characters(difficulty_2).first) {
                                        let campaigns_4_storage = std::pin::pin!(
                                            Storage::<24>::new(Some(ffi::drop_vector_4))
                                        );
                                        let campaigns_4 = campaigns_4_storage.create(|dst| {
                                            ffi::mod_loading_get_campaigns(
                                                dst,
                                                ffi::mod_loading_instance(),
                                            );
                                        });
                                        {
                                            let range6: Ptr = campaigns_4;
                                            let begin6_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin6 = begin6_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<1168>(range6).first,
                                                );
                                            });
                                            let end6_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end6 = end6_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<1168>(range6).last,
                                                );
                                            });
                                            while view::cursor(begin6) != view::cursor(end6) {
                                                {
                                                    let camp_4_storage =
                                                        std::pin::pin!(Storage::<1168>::new(Some(
                                                            ffi::drop_campaign
                                                        ),));
                                                    let camp_4 = camp_4_storage.create(|dst| {
                                                        ffi::init_campaign(
                                                            dst,
                                                            view::cursor(begin6),
                                                        );
                                                    });
                                                    {
                                                        {
                                                            let mut j: u64 = 0i32 as u64;
                                                            while j < view::elements::<824>(
                                                                camp_4.add(CAMPAIGN_LEVELS),
                                                            )
                                                            .len()
                                                            {
                                                                {
                                                                    let tmp_109 = std::pin::pin!(
                                                                        Storage::<32>::new(Some(
                                                                            ffi::drop_basic_string,
                                                                        ))
                                                                    );
                                                                    let tmp_110 = std::pin::pin!(
                                                                        Storage::<32>::new(Some(
                                                                            ffi::drop_basic_string,
                                                                        ))
                                                                    );
                                                                    let tmp_111 = std::pin::pin!(
                                                                        Storage::<32>::new(Some(
                                                                            ffi::drop_basic_string,
                                                                        ))
                                                                    );
                                                                    let s_5:Ptr=ffi::save_file_get_save(
                                                                        ffi::engine_instance().add(ENGINE_SAVE_FILE),
                                                                         tmp_109.create(|dst|{ffi::fixed_string_str(dst, camp_4.add(CAMPAIGN_ID));}),
                                                                         tmp_110.create(|dst|{ffi::init_basic_string(dst, c_text(c"linear_campaign"));}),
                                                                         tmp_111.create(|dst|{
                                                                            ffi::fixed_string_str_2(
                                                                                dst,
                                                                                 (view::elements::<824>(camp_4.add(CAMPAIGN_LEVELS)).get(j)).add(LEVEL_ID)
                                                                            );
                                                                        })
                                                                    );
                                                                    if {
                                                                        let tmp_112=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                        (false as i32) == (ffi::saved_level_array_contains_value(
                                                                            s_5,
                                                                             tmp_112.create(|dst|{
                                                                                ffi::init_basic_string(dst, c_text(c"finished_difficulties"));
                                                                            }),
                                                                             difficulty_2
                                                                        ) as i32)
                                                                    } {
                                                                        {
                                                                            let tmp_113=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            ffi::saved_level_append_array_value(
                                                                                s_5,
                                                                                 tmp_113.create(|dst|{
                                                                                    ffi::init_basic_string(dst, c_text(c"finished_difficulties"));
                                                                                }),
                                                                                 difficulty_2
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                                j = j.wrapping_add(1u64);
                                                            }
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin6, 1168);
                                            }
                                        }
                                        ffi::save_file_queue_write_in_place(
                                            ffi::engine_instance().add(ENGINE_SAVE_FILE),
                                        );
                                    }
                                }
                            }
                            view::advance_cursor(begin4_5, 32);
                        }
                    }
                    ffi::im_gui_end_menu();
                }
                if ffi::im_gui_begin_menu(c_text(c"Finish Level On Difficulty")) {
                    let campaigns_5_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                    let campaigns_5 = campaigns_5_storage.create(|dst| {
                        ffi::mod_loading_get_campaigns(dst, ffi::mod_loading_instance());
                    });
                    {
                        let range4_6: Ptr = campaigns_5;
                        let begin4_6_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_6 = begin4_6_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<1168>(range4_6).first);
                        });
                        let end4_6_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_6 = end4_6_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<1168>(range4_6).last);
                        });
                        while view::cursor(begin4_6) != view::cursor(end4_6) {
                            {
                                let camp_5_storage =
                                    std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
                                let camp_5 = camp_5_storage.create(|dst| {
                                    ffi::init_campaign(dst, view::cursor(begin4_6));
                                });
                                {
                                    if ffi::im_gui_begin_menu(ffi::fixed_string_as_const_char(
                                        camp_5.add(CAMPAIGN_TITLE),
                                    )) {
                                        {
                                            let mut j_2: u64 = 0i32 as u64;
                                            while j_2
                                                < view::elements::<824>(camp_5.add(CAMPAIGN_LEVELS))
                                                    .len()
                                            {
                                                {
                                                    let level_storage =
                                                        std::pin::pin!(Storage::<824>::new(Some(
                                                            ffi::drop_level
                                                        )));
                                                    let level = level_storage.create(|dst| {
                                                        ffi::init_level(
                                                            dst,
                                                            view::elements::<824>(
                                                                camp_5.add(CAMPAIGN_LEVELS),
                                                            )
                                                            .get(j_2),
                                                        );
                                                    });
                                                    if ffi::im_gui_begin_menu(
                                                        ffi::fixed_string_as_const_char(
                                                            level.add(LEVEL_TITLE),
                                                        ),
                                                    ) {
                                                        {
                                                            let range8: Ptr = difficulties;
                                                            let begin8_storage = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            let begin8 =
                                                                begin8_storage.create(|dst| {
                                                                    view::set_pointer(
                                                                        dst,
                                                                        view::elements::<32>(
                                                                            range8,
                                                                        )
                                                                        .first,
                                                                    );
                                                                });
                                                            let end8_storage = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            let end8 = end8_storage.create(|dst| {
                                                                view::set_pointer(
                                                                    dst,
                                                                    view::elements::<32>(range8)
                                                                        .last,
                                                                );
                                                            });
                                                            while view::cursor(begin8)
                                                                != view::cursor(end8)
                                                            {
                                                                {
                                                                    let difficulty_3: Ptr =
                                                                        view::cursor(begin8);
                                                                    {
                                                                        if ffi::im_gui_button(
                                                                            view::characters(
                                                                                difficulty_3,
                                                                            )
                                                                            .first,
                                                                        ) {
                                                                            let tmp_114=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            let tmp_115=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            let tmp_116=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            let s_6:Ptr=ffi::save_file_get_save(
                                                                                ffi::engine_instance().add(ENGINE_SAVE_FILE),
                                                                                 tmp_114.create(|dst|{ffi::fixed_string_str(dst, camp_5.add(CAMPAIGN_ID));}),
                                                                                 tmp_115.create(|dst|{ffi::init_basic_string(dst, c_text(c"linear_campaign"));}),
                                                                                 tmp_116.create(|dst|{ffi::fixed_string_str_2(dst, level.add(LEVEL_ID));})
                                                                            );
                                                                            if {
                                                                                let tmp_117=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                                (false as i32) == (ffi::saved_level_array_contains_value(
                                                                                    s_6,
                                                                                     tmp_117.create(|dst|{
                                                                                        ffi::init_basic_string(dst, c_text(c"finished_difficulties"));
                                                                                    }),
                                                                                     difficulty_3
                                                                                ) as i32)
                                                                            } {
                                                                                {
                                                                                    let tmp_118=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                                    ffi::saved_level_append_array_value(
                                                                                        s_6,
                                                                                         tmp_118.create(|dst|{
                                                                                            ffi::init_basic_string(dst, c_text(c"finished_difficulties"));
                                                                                        }),
                                                                                         difficulty_3
                                                                                    );
                                                                                }
                                                                            }
                                                                            ffi::save_file_queue_write_in_place(ffi::engine_instance().add(ENGINE_SAVE_FILE));
                                                                        }
                                                                    }
                                                                }
                                                                view::advance_cursor(begin8, 32);
                                                            }
                                                        }
                                                        ffi::im_gui_end_menu();
                                                    }
                                                }
                                                j_2 = j_2.wrapping_add(1u64);
                                            }
                                        }
                                        ffi::im_gui_end_menu();
                                    }
                                }
                            }
                            view::advance_cursor(begin4_6, 1168);
                        }
                    }
                    ffi::im_gui_end_menu();
                }
                if ffi::im_gui_button(c_text(c"Clear All Linear Level Data")) {
                    let campaigns_6_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                    let campaigns_6 = campaigns_6_storage.create(|dst| {
                        ffi::mod_loading_get_campaigns(dst, ffi::mod_loading_instance());
                    });
                    {
                        let range4_7: Ptr = campaigns_6;
                        let begin4_7_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_7 = begin4_7_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<1168>(range4_7).first);
                        });
                        let end4_7_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_7 = end4_7_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<1168>(range4_7).last);
                        });
                        while view::cursor(begin4_7) != view::cursor(end4_7) {
                            {
                                let camp_6_storage =
                                    std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
                                let camp_6 = camp_6_storage.create(|dst| {
                                    ffi::init_campaign(dst, view::cursor(begin4_7));
                                });
                                {
                                    {
                                        let mut j_3: u64 = 0i32 as u64;
                                        while j_3
                                            < view::elements::<824>(camp_6.add(CAMPAIGN_LEVELS))
                                                .len()
                                        {
                                            {
                                                let tmp_119 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_120 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_121 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let s_7: Ptr = ffi::save_file_get_save(
                                                    ffi::engine_instance().add(ENGINE_SAVE_FILE),
                                                    tmp_119.create(|dst| {
                                                        ffi::fixed_string_str(
                                                            dst,
                                                            camp_6.add(CAMPAIGN_ID),
                                                        );
                                                    }),
                                                    tmp_120.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"linear_campaign"),
                                                        );
                                                    }),
                                                    tmp_121.create(|dst| {
                                                        ffi::fixed_string_str_2(
                                                            dst,
                                                            (view::elements::<824>(
                                                                camp_6.add(CAMPAIGN_LEVELS),
                                                            )
                                                            .get(j_3))
                                                            .add(LEVEL_ID),
                                                        );
                                                    }),
                                                );
                                                ffi::saved_level_clear_data(s_7);
                                            }
                                            j_3 = j_3.wrapping_add(1u64);
                                        }
                                    }
                                }
                            }
                            view::advance_cursor(begin4_7, 1168);
                        }
                    }
                    ffi::save_file_queue_write_in_place(
                        ffi::engine_instance().add(ENGINE_SAVE_FILE),
                    );
                }
                if ffi::im_gui_begin_menu(c_text(c"Clear Save Data For Level")) {
                    let campaigns_7_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                    let campaigns_7 = campaigns_7_storage.create(|dst| {
                        ffi::mod_loading_get_campaigns(dst, ffi::mod_loading_instance());
                    });
                    {
                        let range4_8: Ptr = campaigns_7;
                        let begin4_8_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_8 = begin4_8_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<1168>(range4_8).first);
                        });
                        let end4_8_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_8 = end4_8_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<1168>(range4_8).last);
                        });
                        while view::cursor(begin4_8) != view::cursor(end4_8) {
                            {
                                let camp_7_storage =
                                    std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
                                let camp_7 = camp_7_storage.create(|dst| {
                                    ffi::init_campaign(dst, view::cursor(begin4_8));
                                });
                                {
                                    if ffi::im_gui_begin_menu(ffi::fixed_string_as_const_char(
                                        camp_7.add(CAMPAIGN_TITLE),
                                    )) {
                                        {
                                            let mut j_4: u64 = 0i32 as u64;
                                            while j_4
                                                < view::elements::<824>(camp_7.add(CAMPAIGN_LEVELS))
                                                    .len()
                                            {
                                                {
                                                    let level_2_storage = std::pin::pin!(
                                                        Storage::<824>::new(Some(ffi::drop_level))
                                                    );
                                                    let level_2 = level_2_storage.create(|dst| {
                                                        ffi::init_level(
                                                            dst,
                                                            view::elements::<824>(
                                                                camp_7.add(CAMPAIGN_LEVELS),
                                                            )
                                                            .get(j_4),
                                                        );
                                                    });
                                                    if ffi::im_gui_button(
                                                        ffi::fixed_string_as_const_char(
                                                            level_2.add(LEVEL_TITLE),
                                                        ),
                                                    ) {
                                                        let tmp_122 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        let tmp_123 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        let tmp_124 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        let s_8: Ptr = ffi::save_file_get_save(
                                                            ffi::engine_instance()
                                                                .add(ENGINE_SAVE_FILE),
                                                            tmp_122.create(|dst| {
                                                                ffi::fixed_string_str(
                                                                    dst,
                                                                    camp_7.add(CAMPAIGN_ID),
                                                                );
                                                            }),
                                                            tmp_123.create(|dst| {
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                    c_text(c"linear_campaign"),
                                                                );
                                                            }),
                                                            tmp_124.create(|dst| {
                                                                ffi::fixed_string_str_2(
                                                                    dst,
                                                                    level_2.add(LEVEL_ID),
                                                                );
                                                            }),
                                                        );
                                                        ffi::saved_level_clear_data(s_8);
                                                        ffi::save_file_queue_write_in_place(
                                                            ffi::engine_instance()
                                                                .add(ENGINE_SAVE_FILE),
                                                        );
                                                    }
                                                }
                                                j_4 = j_4.wrapping_add(1u64);
                                            }
                                        }
                                        ffi::im_gui_end_menu();
                                    }
                                }
                            }
                            view::advance_cursor(begin4_8, 1168);
                        }
                    }
                    ffi::im_gui_end_menu();
                }
                ffi::im_gui_end_menu();
            }
            checkbox_val_4 = ffi::string_variant_to_number_2(ffi::config_get_ref_2(
                ffi::global_config(),
                c_text(c"player_invincible"),
            ));
            if ffi::im_gui_checkbox(
                c_text(c"Make player invincible"),
                (&raw mut checkbox_val_4).cast::<u8>(),
            ) {
                ffi::string_variant_assign_3(
                    ffi::config_get_ref_2(ffi::global_config(), c_text(c"player_invincible")),
                    checkbox_val_4,
                );
            }
            ffi::im_gui_end_menu();
        }
    }
}
pub(crate) unsafe extern "C" fn draw_settings_im_gui_factor(
    _environment: Ptr,
    label: Ptr,
    key_value: Ptr,
) {
    unsafe {
        {
            let mut enabled: bool = {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::string_variant_to_bool(ffi::config_at(
                    ffi::global_config(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, key_value);
                    }),
                ))
            };
            if ffi::im_gui_checkbox(label, (&raw mut enabled).cast::<u8>()) {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::set_match_setting(
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, key_value);
                        }),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                if enabled {
                                    c_text(c"true")
                                } else {
                                    c_text(c"false")
                                },
                            );
                        }),
                    );
                }
            }
        }
    }
}
pub(crate) unsafe extern "C" fn draw_settings_im_gui_rate_buttons(
    environment: Ptr,
    label: Ptr,
    key_value: Ptr,
    ai: bool,
) {
    unsafe {
        let colors = *environment.add(0).cast::<Ptr>();
        let rates = *environment.add(8).cast::<Ptr>();
        {
            ffi::im_gui_text_unformatted(label);
            let selected: i32 = {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                if ai {
                    if crate::internal::config::lookup::boolean("campaign_ai_scaling") {
                        ffi::string_variant_to_number(ffi::config_at(
                            ffi::global_config(),
                            tmp_2.create(|dst| {
                                ffi::init_basic_string(dst, key_value);
                            }),
                        ))
                    } else {
                        0i32
                    }
                } else {
                    ffi::online_mode_setting(
                        ffi::online_instance(),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, key_value);
                        }),
                    )
                }
            };
            ffi::im_gui_push_id(key_value);
            {
                let mut i: i32 = 0i32;
                while i < 5i32 {
                    {
                        if i != 0i32 {
                            ffi::im_gui_same_line();
                        }
                        {
                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::im_gui_push_style_color(
                                IM_GUI_COL_BUTTON as i32,
                                if i == selected {
                                    tmp_4.create(|dst| {
                                        copy_bytes(
                                            array_element::<16>(colors, i as isize),
                                            dst,
                                            16,
                                        );
                                    })
                                } else {
                                    tmp_5.create(|dst| {
                                        ffi::init_im_vec4(dst, 0.1_f32, 0.1_f32, 0.1_f32, 1_f32);
                                    })
                                },
                            );
                        }
                        {
                            let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::im_gui_push_style_color(
                                IM_GUI_COL_TEXT as i32,
                                if (i == selected) && (i < 3i32) {
                                    tmp_6.create(|dst| {
                                        ffi::init_im_vec4(dst, 0.05_f32, 0.05_f32, 0.05_f32, 1_f32);
                                    })
                                } else {
                                    tmp_7.create(|dst| {
                                        ffi::init_im_vec4(dst, 1_f32, 1_f32, 1_f32, 1_f32);
                                    })
                                },
                            );
                        }
                        if ffi::im_gui_button(
                            *(array_element::<8>(rates, i as isize)).cast::<Ptr>(),
                        ) {
                            if ai {
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::set_match_setting(
                                        tmp_8.create(|dst| {
                                            ffi::init_basic_string(dst, key_value);
                                        }),
                                        tmp_9.create(|dst| {
                                            ffi::std_to_string(dst, i);
                                        }),
                                    );
                                }
                                {
                                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::set_match_setting(
                                        tmp_10.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"campaign_ai_scaling"),
                                            );
                                        }),
                                        tmp_11.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                if i != 0i32 {
                                                    c_text(c"true")
                                                } else {
                                                    c_text(c"false")
                                                },
                                            );
                                        }),
                                    );
                                }
                            } else {
                                {
                                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::online_set_mode_setting(
                                        ffi::online_instance(),
                                        tmp_12.create(|dst| {
                                            ffi::init_basic_string(dst, key_value);
                                        }),
                                        i,
                                        ffi::match_settings_actor(),
                                    );
                                }
                            }
                        }
                        ffi::im_gui_pop_style_color(2i32);
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            ffi::im_gui_pop_id();
        }
    }
}
pub(crate) unsafe extern "C" fn draw_settings_im_gui_progression(
    environment: Ptr,
    label: Ptr,
    key_value: Ptr,
) {
    unsafe {
        let rate_buttons = *environment.add(0).cast::<Ptr>();
        {
            draw_settings_im_gui_rate_buttons(rate_buttons, label, key_value, false);
        }
    }
}
