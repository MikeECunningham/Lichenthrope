//! GUI/dimgui/modmenu from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: modmenu.cpp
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
#[path = "bindings/modmenu.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view};

const PAIR_SECOND: usize = 8;
const MOD_INSTANCE_MODSOURCE: usize = 256;
const PAIR_SECOND_2: usize = 8;
const PAIR_FIRST: usize = 0;
const MOD_ID_ID: usize = 0;
const MOD_INSTANCE_NAME: usize = 361;
const MOD_INSTANCE_VERSION: usize = 555;
const PARAMETER_NAME: usize = 0;
const PARAMETER_TYPE: usize = 33;
const PARAMETER_VALUE: usize = 50;
const PARAMETER_PARAMETERS: usize = 184;
const MOD_INSTANCE_PATH: usize = 264;
const MOD_INSTANCE_THUMBNAIL: usize = 8717;
const ENGINE_SPAWNER_THUMBNAIL: usize = 128;
const MOD_INSTANCE_ID: usize = 296;
const MOD_INSTANCE_CATEGORY: usize = 490;
const MOD_INSTANCE_AUTHOR: usize = 588;
const MOD_INSTANCE_MOD_DEPENDENCIES: usize = 8968;
const MOD_DEPENDENCY_ID: usize = 0;
const MOD_INSTANCE_SUPPORTED_VERSIONS: usize = 8920;
const MOD_INSTANCE_LEVELS: usize = 9040;
const MOD_INSTANCE_CAMPAIGNS: usize = 9064;
const MOD_INSTANCE_ITEMS: usize = 9016;
const ITEM_TITLE: usize = 0;
const LEVEL_TITLE: usize = 33;
const CAMPAIGN_TITLE: usize = 65;
const CAMPAIGN_LEVELS: usize = 928;
const LEVEL_PARAMETER: usize = 616;
const CAMPAIGN_ID: usize = 0;
const CAMPAIGN_PARAMETER: usize = 952;
const MOD_INSTANCE_MANIFEST: usize = 9136;
const MOD_SOURCE_LOCAL_MOD_FOLDER: u32 = 1u32;
const MOD_SOURCE_STEAMWORKS: u32 = 2u32;
const IM_GUI_TREE_NODE_FLAGS_DEFAULT_OPEN: u32 = 32u32;
const IM_GUI_COL_TEXT: u32 = 0u32;
const IM_GUI_COL_TEXT_DISABLED: u32 = 1u32;
const IM_GUI_WINDOW_FLAGS_HORIZONTAL_SCROLLBAR: u32 = 2048u32;
const IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE: u32 = 64u32;
const IM_GUI_SELECTABLE_FLAGS_SPAN_ALL_COLUMNS: u32 = 2u32;
const IM_GUI_STYLE_VAR_CHILD_ROUNDING: u32 = 7u32;
const K_ABS_PATH: u32 = 8u32;
const PX_NOMIPMAP: u32 = 2u32;
const PX_NOREDUCE: u32 = 16u32;
const PX_NOCONVERT: u32 = 4u32;
const IM_GUI_COND_FIRST_USE_EVER: u32 = 4u32;
const IM_GUI_WINDOW_FLAGS_MENU_BAR: u32 = 1024u32;

// GetCategorizedMods
pub(crate) unsafe extern "C" fn get_categorized_mods(output: Ptr) -> Ptr {
    unsafe {
        let categorized_mods_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let categorized_mods = categorized_mods_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_pair)));
            ffi::vector_push_back(
                categorized_mods,
                tmp_2.create(|dst| {
                    ffi::init_pair(
                        dst,
                        c_text(c"Local Mods"),
                        tmp.create(|dst| {
                            ffi::init_vector_2(dst);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_pair)));
            ffi::vector_push_back(
                categorized_mods,
                tmp_4.create(|dst| {
                    ffi::init_pair_2(
                        dst,
                        c_text(c"Subscribed Steam Workshop Mods"),
                        tmp_3.create(|dst| {
                            ffi::init_vector_2(dst);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_pair)));
            ffi::vector_push_back(
                categorized_mods,
                tmp_6.create(|dst| {
                    ffi::init_pair_3(
                        dst,
                        c_text(c"Unsubscribed Steam Workshop Mods"),
                        tmp_5.create(|dst| {
                            ffi::init_vector_2(dst);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_pair)));
            ffi::vector_push_back(
                categorized_mods,
                tmp_8.create(|dst| {
                    ffi::init_pair_4(
                        dst,
                        c_text(c"My Steam Workshop Mods"),
                        tmp_7.create(|dst| {
                            ffi::init_vector_2(dst);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_pair)));
            ffi::vector_push_back(
                categorized_mods,
                tmp_10.create(|dst| {
                    ffi::init_pair_5(
                        dst,
                        c_text(c"My Favorites"),
                        tmp_9.create(|dst| {
                            ffi::init_vector_2(dst);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_pair)));
            ffi::vector_push_back(
                categorized_mods,
                tmp_12.create(|dst| {
                    ffi::init_pair_6(
                        dst,
                        c_text(c"Core Packages"),
                        tmp_11.create(|dst| {
                            ffi::init_vector_2(dst);
                        }),
                    );
                }),
            );
        }
        let mods_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let mods = mods_storage.create(|dst| {
            ffi::mod_loading_get_all_mods(dst, ffi::mod_loading_instance());
        });
        {
            let range1: Ptr = mods;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mut mod_value: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        if ffi::mod_instance_is_core(mod_value) {
                            ffi::vector_push_back_2(
                                (view::elements::<32>(categorized_mods).get(5i32 as u64))
                                    .add(PAIR_SECOND),
                                (&raw mut mod_value).cast::<u8>(),
                            );
                        } else {
                            if (*mod_value.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
                                == (MOD_SOURCE_LOCAL_MOD_FOLDER as i32)
                            {
                                ffi::vector_push_back_2(
                                    (view::elements::<32>(categorized_mods).get(0i32 as u64))
                                        .add(PAIR_SECOND),
                                    (&raw mut mod_value).cast::<u8>(),
                                );
                            } else {
                                if (*mod_value.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
                                    == (MOD_SOURCE_STEAMWORKS as i32)
                                {
                                    if ffi::mod_instance_is_owned_by_current_user(mod_value) {
                                        ffi::vector_push_back_2(
                                            (view::elements::<32>(categorized_mods)
                                                .get(3i32 as u64))
                                            .add(PAIR_SECOND),
                                            (&raw mut mod_value).cast::<u8>(),
                                        );
                                    } else {
                                        if ffi::mod_instance_is_favorite(mod_value) {
                                            ffi::vector_push_back_2(
                                                (view::elements::<32>(categorized_mods)
                                                    .get(4i32 as u64))
                                                .add(PAIR_SECOND),
                                                (&raw mut mod_value).cast::<u8>(),
                                            );
                                        } else {
                                            if ffi::mod_instance_is_subscribed(mod_value) {
                                                ffi::vector_push_back_2(
                                                    (view::elements::<32>(categorized_mods)
                                                        .get(1i32 as u64))
                                                    .add(PAIR_SECOND),
                                                    (&raw mut mod_value).cast::<u8>(),
                                                );
                                            } else {
                                                ffi::vector_push_back_2(
                                                    (view::elements::<32>(categorized_mods)
                                                        .get(2i32 as u64))
                                                    .add(PAIR_SECOND),
                                                    (&raw mut mod_value).cast::<u8>(),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::init_vector_3(output, categorized_mods);
        output
    }
}

// GetCachedCategorizedMods
pub(crate) unsafe extern "C" fn get_cached_categorized_mods() -> Ptr {
    unsafe {
        {
            let place = ffi::global_categorized_mods_iterations_until_next_check();
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
        };
        if *ffi::global_categorized_mods_iterations_until_next_check().cast::<i32>() <= 0i32 {
            *ffi::global_categorized_mods_iterations_until_next_check().cast::<i32>() = (30_f32
                + (((crate::random::draw() as f32) * (30i32.wrapping_sub(1i32) as f32))
                    / (2147483647i32 as f32)))
                as i32;
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                ffi::vector_assign(
                    ffi::global_categorized_mods_cache(),
                    tmp.create(|dst| {
                        ffi::get_categorized_mods(dst);
                    }),
                );
            }
        }
        ffi::global_categorized_mods_cache()
    }
}

// CanActivateModInstance
pub(crate) unsafe extern "C" fn can_activate_mod_instance(mut mod_value: Ptr) -> bool {
    unsafe {
        let mut can_activate: bool = false;
        let cached_can_activate_check_iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let cached_can_activate_check_iter = cached_can_activate_check_iter_storage.create(|dst| {
            ffi::sherwood_v3_table_find(
                dst,
                ffi::global_mod_can_activate_check_cache_map(),
                (&raw mut mod_value).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_equal(
                cached_can_activate_check_iter,
                tmp.create(|dst| {
                    ffi::sherwood_v3_table_end(dst, ffi::global_mod_can_activate_check_cache_map());
                }),
            )
        } {
            can_activate = ffi::mod_instance_can_activate(mod_value);
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                tmp_4.create(|dst| {
                    ffi::sherwood_v3_table_insert(
                        dst,
                        ffi::global_mod_can_activate_check_cache_map(),
                        tmp_2.create(|dst| {
                            ffi::templated_iterator_as_templated_iterator(
                                dst,
                                cached_can_activate_check_iter,
                            );
                        }),
                        tmp_3.create(|dst| {
                            ffi::init_pair_7(
                                dst,
                                (&raw mut mod_value).cast::<u8>(),
                                (&raw mut can_activate).cast::<u8>(),
                            );
                        }),
                    );
                });
            }
        } else {
            // TODO: If mod gets activated outside of this menu, need to clear this cache
            can_activate = *ffi::templated_iterator_get(cached_can_activate_check_iter)
                .add(PAIR_SECOND_2)
                .cast::<bool>();
        }
        can_activate
    }
}

// DrawSimpleModMenu
pub(crate) unsafe extern "C" fn draw_simple_mod_menu() {
    unsafe {
        let categmods: Ptr = ffi::get_cached_categorized_mods();
        let modcatit_storage = std::pin::pin!(Storage::<8>::new(None));
        let modcatit = modcatit_storage.create(|dst| {
            view::set_pointer(dst, view::elements::<32>(categmods).first);
        });
        while {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(modcatit)
                != view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(categmods).last);
                }))
        } {
            {
                let mods_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let mods = mods_storage.create(|dst| {
                    ffi::init_vector_4(dst, view::cursor(modcatit).add(PAIR_SECOND));
                });
                if (view::elements::<8>(mods).len() > (0i32 as u64))
                    && ffi::im_gui_tree_node_ex(
                        *view::cursor(modcatit).add(PAIR_FIRST).cast::<Ptr>(),
                        IM_GUI_TREE_NODE_FLAGS_DEFAULT_OPEN as i32,
                    )
                {
                    {
                        let range3: Ptr = mods;
                        let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin3 = begin3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range3).first);
                        });
                        let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end3 = end3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range3).last);
                        });
                        while view::cursor(begin3) != view::cursor(end3) {
                            {
                                let mod_value: Ptr = *view::cursor(begin3).cast::<Ptr>();
                                {
                                    let mut active: bool = ffi::mod_instance_is_active(mod_value);
                                    let sid_storage = std::pin::pin!(Storage::<4>::new(None));
                                    let sid = sid_storage.put(ffi::mod_instance_get_sid(mod_value));
                                    ffi::im_gui_push_id(*sid.add(MOD_ID_ID).cast::<i32>());
                                    if ffi::can_activate_mod_instance(mod_value) {
                                        if ffi::im_gui_checkbox(
                                            ffi::fixed_string_as_const_char(
                                                mod_value.add(MOD_INSTANCE_NAME),
                                            ),
                                            (&raw mut active).cast::<u8>(),
                                        ) {
                                            {
                                                let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                                                ffi::mod_instance_activate(
                                                    ffi::mod_loading_get_mod(
                                                        ffi::mod_loading_instance(),
                                                        (tmp_3.put(ffi::mod_instance_get_sid(
                                                            mod_value,
                                                        )))
                                                        .cast::<i32>()
                                                        .read_unaligned(),
                                                    ),
                                                    active,
                                                );
                                            }
                                            ffi::sherwood_v3_table_clear(
                                                ffi::global_mod_can_activate_check_cache_map(),
                                            );
                                        }
                                    } else {
                                        ffi::im_gui_push_style_color(
                                            IM_GUI_COL_TEXT as i32,
                                            crate::gui::controls::with(|ui| {
                                                ui.style.colors[IM_GUI_COL_TEXT_DISABLED as usize]
                                            })
                                            .as_mut_ptr()
                                            .cast(),
                                        );
                                        ffi::im_gui_checkbox(
                                            ffi::fixed_string_as_const_char(
                                                mod_value.add(MOD_INSTANCE_NAME),
                                            ),
                                            (&raw mut active).cast::<u8>(),
                                        );
                                        ffi::im_gui_pop_style_color(1i32);
                                    }
                                    ffi::im_gui_pop_id();
                                    if ffi::im_gui_is_item_hovered() {
                                        ffi::im_gui_begin_tooltip();
                                        ffi::im_gui_push_text_wrap_pos(450.0f32);
                                        let k_buf_size: i32 = 512i32;
                                        let buf_storage = std::pin::pin!(Storage::<512>::new(None));
                                        let buf = buf_storage.zeroed();
                                        if {
                                            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            view::characters(tmp_4.create(|dst| {
                                                ffi::mod_instance_get_validity_errors(
                                                    dst, mod_value,
                                                );
                                            }))
                                            .len()
                                                > (0i32 as u64)
                                        } {
                                            {
                                                let tmp_5 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::format_string(
                                                    buf,
                                                    k_buf_size,
                                                    c_text(c"%s %s\x0aWarnings:\x0a%s"),
                                                    ffi::fixed_string_c_str(
                                                        mod_value.add(MOD_INSTANCE_NAME),
                                                    ),
                                                    ffi::fixed_string_c_str_2(
                                                        mod_value.add(MOD_INSTANCE_VERSION),
                                                    ),
                                                    view::characters(tmp_5.create(|dst| {
                                                        ffi::mod_instance_get_validity_errors(
                                                            dst, mod_value,
                                                        );
                                                    }))
                                                    .first,
                                                );
                                            }
                                        } else {
                                            ffi::format_string_2(
                                                buf,
                                                k_buf_size,
                                                c_text(c"%s %s\x0a"),
                                                ffi::fixed_string_c_str(
                                                    mod_value.add(MOD_INSTANCE_NAME),
                                                ),
                                                ffi::fixed_string_c_str_2(
                                                    mod_value.add(MOD_INSTANCE_VERSION),
                                                ),
                                            );
                                        }
                                        ffi::im_gui_text_unformatted(buf);
                                        ffi::im_gui_pop_text_wrap_pos();
                                        ffi::im_gui_end_tooltip();
                                    }
                                }
                            }
                            view::advance_cursor(begin3, 8);
                        }
                    }
                    ffi::im_gui_tree_pop();
                }
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                tmp.create(|dst| {
                    ffi::normal_iterator_next(dst, modcatit, 0i32);
                });
            }
        }
    }
}

// ImGuiYesNo
pub(crate) unsafe extern "C" fn im_gui_yes_no(v: bool) {
    unsafe {
        crate::gui::dimgui::format::text(crate::gui::controls::string(if v {
            c_text(c"Yes")
        } else {
            c_text(c"No")
        }));
    }
}

// ImguiDrawParameter
pub(crate) unsafe extern "C" fn imgui_draw_parameter(p: Ptr, parent_type: Ptr, parent_index: i32) {
    unsafe {
        let name: Ptr = ffi::fixed_string_c_str_2(p.add(PARAMETER_NAME));
        let type_value: Ptr = ffi::fixed_string_c_str_3(p.add(PARAMETER_TYPE));
        let value: Ptr = ffi::fixed_string_c_str(p.add(PARAMETER_VALUE));
        ffi::im_gui_push_id(parent_index);
        if ffi::strmtch(type_value, c_text(c"array")) || ffi::strmtch(type_value, c_text(c"table"))
        {
            if ffi::strmtch(parent_type, c_text(c"table")) {
                if crate::gui::dimgui::format::tree(
                    c_text(c"p"),
                    format!("[\x22{}\x22]", crate::gui::controls::string(name)),
                ) {
                    {
                        let mut i: u32 = 0i32 as u32;
                        while (i as u64) < view::elements::<208>(p.add(PARAMETER_PARAMETERS)).len()
                        {
                            {
                                ffi::imgui_draw_parameter(
                                    view::elements::<208>(p.add(PARAMETER_PARAMETERS))
                                        .get(i as u64),
                                    type_value,
                                    i as i32,
                                );
                            }
                            i = i.wrapping_add(1u32);
                        }
                    }
                    ffi::im_gui_tree_pop();
                }
            } else {
                if ffi::strmtch(parent_type, c_text(c"array")) {
                    if crate::gui::dimgui::format::tree(c_text(c"p"), format!("[{}]", parent_index))
                    {
                        {
                            let mut i_2: u32 = 0i32 as u32;
                            while (i_2 as u64)
                                < view::elements::<208>(p.add(PARAMETER_PARAMETERS)).len()
                            {
                                {
                                    ffi::imgui_draw_parameter(
                                        view::elements::<208>(p.add(PARAMETER_PARAMETERS))
                                            .get(i_2 as u64),
                                        type_value,
                                        i_2 as i32,
                                    );
                                }
                                i_2 = i_2.wrapping_add(1u32);
                            }
                        }
                        ffi::im_gui_tree_pop();
                    }
                } else {
                    if crate::gui::dimgui::format::tree(c_text(c"p"), "Parameter") {
                        {
                            let mut i_3: u32 = 0i32 as u32;
                            while (i_3 as u64)
                                < view::elements::<208>(p.add(PARAMETER_PARAMETERS)).len()
                            {
                                {
                                    ffi::imgui_draw_parameter(
                                        view::elements::<208>(p.add(PARAMETER_PARAMETERS))
                                            .get(i_3 as u64),
                                        type_value,
                                        i_3 as i32,
                                    );
                                }
                                i_3 = i_3.wrapping_add(1u32);
                            }
                        }
                        ffi::im_gui_tree_pop();
                    }
                }
            }
        } else {
            if ffi::strmtch(parent_type, c_text(c"table")) {
                crate::gui::dimgui::format::bullet(format!(
                    "[\x22{}\x22]: \x22{}\x22",
                    crate::gui::controls::string(name),
                    crate::gui::controls::string(value)
                ));
            } else {
                if ffi::strmtch(parent_type, c_text(c"array")) {
                    crate::gui::dimgui::format::bullet(format!(
                        "[{}]: \x22{}\x22",
                        parent_index,
                        crate::gui::controls::string(value)
                    ));
                } else {
                    crate::gui::dimgui::format::bullet(format!(
                        "\x22{}\x22",
                        crate::gui::controls::string(value)
                    ));
                }
            }
        }
        ffi::im_gui_pop_id();
    }
}

// DrawAdvancedModMenu
pub(crate) unsafe extern "C" fn draw_advanced_mod_menu(engine: Ptr) {
    unsafe {
        let _mods: Ptr = ffi::mod_loading_get_mods(ffi::mod_loading_instance());
        // Automatic size
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_begin_child(
                c_text(c"Sub1"),
                tmp.create(|dst| {
                    ffi::init_im_vec2(dst, 300_f32, 0i32 as f32);
                }),
                false,
                (IM_GUI_WINDOW_FLAGS_HORIZONTAL_SCROLLBAR as i32)
                    & (IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32),
            );
        }
        ffi::im_gui_columns(1i32);
        let categmods: Ptr = ffi::get_cached_categorized_mods();
        let modcatit_storage = std::pin::pin!(Storage::<8>::new(None));
        let modcatit = modcatit_storage.create(|dst| {
            view::set_pointer(dst, view::elements::<32>(categmods).first);
        });
        while {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(modcatit)
                != view::cursor(tmp_3.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(categmods).last);
                }))
        } {
            {
                let mods_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let mods_2 = mods_2_storage.create(|dst| {
                    ffi::init_vector_4(dst, view::cursor(modcatit).add(PAIR_SECOND));
                });
                if (view::elements::<8>(mods_2).len() > (0i32 as u64))
                    && ffi::im_gui_tree_node_ex(
                        *view::cursor(modcatit).add(PAIR_FIRST).cast::<Ptr>(),
                        IM_GUI_TREE_NODE_FLAGS_DEFAULT_OPEN as i32,
                    )
                {
                    {
                        let range3: Ptr = mods_2;
                        let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin3 = begin3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range3).first);
                        });
                        let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end3 = end3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range3).last);
                        });
                        while view::cursor(begin3) != view::cursor(end3) {
                            {
                                let mod_value: Ptr = *view::cursor(begin3).cast::<Ptr>();
                                {
                                    let _active: bool = ffi::mod_instance_is_active(mod_value);
                                    let sid_storage = std::pin::pin!(Storage::<4>::new(None));
                                    let sid = sid_storage.put(ffi::mod_instance_get_sid(mod_value));
                                    ffi::im_gui_push_id(*sid.add(MOD_ID_ID).cast::<i32>());
                                    if ffi::can_activate_mod_instance(mod_value) {
                                        if ffi::mod_instance_is_active(mod_value) {
                                            {
                                                let tmp_4 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                ffi::im_gui_push_style_color(
                                                    IM_GUI_COL_TEXT as i32,
                                                    tmp_4.create(|dst| {
                                                        ffi::init_im_vec4(
                                                            dst, 0.0f32, 1.0f32, 0.0f32, 1.0f32,
                                                        );
                                                    }),
                                                );
                                            }
                                        }
                                        if ffi::im_gui_selectable(
                                            ffi::fixed_string_as_const_char(
                                                mod_value.add(MOD_INSTANCE_NAME),
                                            ),
                                            ffi::global_mod_menu_selected_sid()
                                                .cast::<i32>()
                                                .read()
                                                == sid.cast::<i32>().read(),
                                            IM_GUI_SELECTABLE_FLAGS_SPAN_ALL_COLUMNS as i32,
                                        ) {
                                            ffi::mod_id_assign(
                                                ffi::global_mod_menu_selected_sid(),
                                                sid,
                                            );
                                        }
                                        if ffi::mod_instance_is_active(mod_value) {
                                            ffi::im_gui_pop_style_color(1i32);
                                        }
                                    } else {
                                        if ffi::mod_instance_is_installed(mod_value) {
                                            ffi::im_gui_push_style_color(
                                                IM_GUI_COL_TEXT as i32,
                                                crate::gui::controls::with(|ui| {
                                                    ui.style.colors
                                                        [IM_GUI_COL_TEXT_DISABLED as usize]
                                                })
                                                .as_mut_ptr()
                                                .cast(),
                                            );
                                        } else {
                                            {
                                                let tmp_5 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                ffi::im_gui_push_style_color(
                                                    IM_GUI_COL_TEXT as i32,
                                                    tmp_5.create(|dst| {
                                                        ffi::init_im_vec4(
                                                            dst, 0.6_f32, 0.3_f32, 0.1_f32, 1.0f32,
                                                        );
                                                    }),
                                                );
                                            }
                                        }
                                        if ffi::im_gui_selectable(
                                            ffi::fixed_string_as_const_char(
                                                mod_value.add(MOD_INSTANCE_NAME),
                                            ),
                                            ffi::global_mod_menu_selected_sid()
                                                .cast::<i32>()
                                                .read()
                                                == sid.cast::<i32>().read(),
                                            IM_GUI_SELECTABLE_FLAGS_SPAN_ALL_COLUMNS as i32,
                                        ) {
                                            ffi::mod_id_assign(
                                                ffi::global_mod_menu_selected_sid(),
                                                sid,
                                            );
                                        }
                                        ffi::im_gui_pop_style_color(1i32);
                                    }
                                    ffi::im_gui_pop_id();
                                    if ffi::im_gui_is_item_hovered() {
                                        ffi::im_gui_begin_tooltip();
                                        ffi::im_gui_push_text_wrap_pos(450.0f32);
                                        let k_buf_size: i32 = 512i32;
                                        let buf_storage = std::pin::pin!(Storage::<512>::new(None));
                                        let buf = buf_storage.zeroed();
                                        if {
                                            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            view::characters(tmp_6.create(|dst| {
                                                ffi::mod_instance_get_validity_errors(
                                                    dst, mod_value,
                                                );
                                            }))
                                            .len()
                                                > (0i32 as u64)
                                        } {
                                            {
                                                let tmp_7 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::format_string(
                                                    buf,
                                                    k_buf_size,
                                                    c_text(c"%s %s\x0aWarnings:\x0a%s"),
                                                    ffi::fixed_string_c_str(
                                                        mod_value.add(MOD_INSTANCE_NAME),
                                                    ),
                                                    ffi::fixed_string_c_str_2(
                                                        mod_value.add(MOD_INSTANCE_VERSION),
                                                    ),
                                                    view::characters(tmp_7.create(|dst| {
                                                        ffi::mod_instance_get_validity_errors(
                                                            dst, mod_value,
                                                        );
                                                    }))
                                                    .first,
                                                );
                                            }
                                        } else {
                                            ffi::format_string_2(
                                                buf,
                                                k_buf_size,
                                                c_text(c"%s %s\x0a"),
                                                ffi::fixed_string_c_str(
                                                    mod_value.add(MOD_INSTANCE_NAME),
                                                ),
                                                ffi::fixed_string_c_str_2(
                                                    mod_value.add(MOD_INSTANCE_VERSION),
                                                ),
                                            );
                                        }
                                        ffi::im_gui_text_unformatted(buf);
                                        ffi::im_gui_pop_text_wrap_pos();
                                        ffi::im_gui_end_tooltip();
                                    }
                                }
                            }
                            view::advance_cursor(begin3, 8);
                        }
                    }
                    ffi::im_gui_tree_pop();
                }
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                tmp_2.create(|dst| {
                    ffi::normal_iterator_next(dst, modcatit, 0i32);
                });
            }
        }
        ffi::im_gui_end_child();
        ffi::im_gui_same_line();
        ffi::im_gui_push_style_var(IM_GUI_STYLE_VAR_CHILD_ROUNDING as i32, 5.0f32);
        {
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_begin_child(
                c_text(c"Sub2"),
                tmp_8.create(|dst| {
                    ffi::init_im_vec2(dst, 0i32 as f32, 0i32 as f32);
                }),
                true,
                (IM_GUI_WINDOW_FLAGS_HORIZONTAL_SCROLLBAR as i32)
                    & (IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32),
            );
        }
        let modi: Ptr = {
            let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp_9.create(|dst| {
                    copy_bytes(ffi::global_mod_menu_selected_sid(), dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if modi != NULL {
            let thumbnail_path_storage = std::pin::pin!(Storage::<4108>::new(None));
            let thumbnail_path = {
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                thumbnail_path_storage.create(|dst| {
                    ffi::find_file_path(
                        dst,
                        tmp_10.create(|dst| {
                            ffi::assemble_path(
                                dst,
                                view::characters(modi.add(MOD_INSTANCE_PATH)).first,
                                ffi::fixed_string_as_const_char(modi.add(MOD_INSTANCE_THUMBNAIL)),
                            );
                        }),
                        K_ABS_PATH as i32,
                        false,
                    );
                })
            };
            if (ffi::strlen(ffi::fixed_string_as_const_char(
                modi.add(MOD_INSTANCE_THUMBNAIL),
            )) > (0i32 as u64))
                && ffi::path_is_valid(thumbnail_path)
            {
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_12 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                    ffi::asset_ref_assign(
                        ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL),
                        tmp_12.create(|dst| {
                            ffi::asset_manager_load_sync(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                tmp_11.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        ffi::path_get_full_path(thumbnail_path),
                                    );
                                }),
                                (((PX_NOMIPMAP as i32) | (PX_NOREDUCE as i32))
                                    | (PX_NOCONVERT as i32)) as u32,
                                0i32 as u32,
                            );
                        }),
                    );
                }
                {
                    let tmp_13 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::textures_ensure_in_vram(
                        ffi::textures_instance(),
                        tmp_13.create(|dst| {
                            ffi::texture_asset_get_texture_ref(
                                dst,
                                ffi::asset_ref_get(
                                    ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL),
                                ),
                            );
                        }),
                    );
                }
                {
                    let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_image(
                        ffi::textures_im_gui_texture_id(
                            ffi::textures_instance(),
                            ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL),
                        ),
                        tmp_14.create(|dst| {
                            ffi::init_im_vec2(dst, 400_f32, 225_f32);
                        }),
                        tmp_15.create(|dst| {
                            ffi::init_im_vec2(dst, 0i32 as f32, 0i32 as f32);
                        }),
                        tmp_16.create(|dst| {
                            ffi::init_im_vec2(dst, 1_f32, 1_f32);
                        }),
                    );
                }
                ffi::im_gui_separator();
            }
            ffi::im_gui_columns(2i32);
            crate::gui::dimgui::format::text("ID:");
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text(crate::gui::controls::string(
                ffi::fixed_string_c_str_4(modi.add(MOD_INSTANCE_ID)),
            ));
            ffi::im_gui_next_column();
            if (*modi.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
                == (MOD_SOURCE_STEAMWORKS as i32)
            {}
            crate::gui::dimgui::format::text("Version:");
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text(crate::gui::controls::string(
                ffi::fixed_string_c_str_2(modi.add(MOD_INSTANCE_VERSION)),
            ));
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text("Type:");
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text(crate::gui::controls::string(
                ffi::mod_instance_get_modsource_string(modi),
            ));
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text("Name:");
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text(crate::gui::controls::string(
                ffi::fixed_string_c_str(modi.add(MOD_INSTANCE_NAME)),
            ));
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text("Category:");
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text(crate::gui::controls::string(
                ffi::fixed_string_c_str_4(modi.add(MOD_INSTANCE_CATEGORY)),
            ));
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text("Author:");
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text(crate::gui::controls::string(
                ffi::fixed_string_c_str(modi.add(MOD_INSTANCE_AUTHOR)),
            ));
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text("Tags:");
            ffi::im_gui_next_column();
            {
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                crate::gui::dimgui::format::wrapped(crate::gui::controls::string(
                    view::characters(tmp_17.create(|dst| {
                        ffi::mod_instance_get_tags_list_string(dst, modi);
                    }))
                    .first,
                ));
            }
            ffi::im_gui_next_column();
            if (*modi.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
                == (MOD_SOURCE_STEAMWORKS as i32)
            {}
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("Valid:");
            ffi::im_gui_next_column();
            ffi::im_gui_yes_no(ffi::mod_instance_is_valid(modi));
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text("Activated:");
            ffi::im_gui_next_column();
            ffi::im_gui_yes_no(ffi::mod_instance_is_active(modi));
            ffi::im_gui_next_column();
            if (*modi.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
                == (MOD_SOURCE_STEAMWORKS as i32)
            {
                crate::gui::dimgui::format::text("Game wasn't compiled with Steamworks Support.");
            }
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("Path:");
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::wrapped(crate::gui::controls::string(
                view::characters(modi.add(MOD_INSTANCE_PATH)).first,
            ));
            ffi::im_gui_next_column();
            ffi::im_gui_separator();
            let validity_errors_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let validity_errors = validity_errors_storage.create(|dst| {
                ffi::mod_instance_get_validity_errors_arr(dst, modi);
            });
            crate::gui::dimgui::format::text("Errors:");
            {
                let range2: Ptr = validity_errors;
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
                        let validity_error: Ptr = view::cursor(begin2);
                        {
                            ffi::im_gui_next_column();
                            crate::gui::dimgui::format::text(crate::gui::controls::string(
                                view::characters(validity_error).first,
                            ));
                            ffi::im_gui_next_column();
                        }
                    }
                    view::advance_cursor(begin2, 32);
                }
            }
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("Mod Dependencies:");
            {
                let range2_2: Ptr = modi.add(MOD_INSTANCE_MOD_DEPENDENCIES);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<56>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<56>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let mod_dependencie: Ptr = view::cursor(begin2_2);
                        {
                            ffi::im_gui_next_column();
                            crate::gui::dimgui::format::text(crate::gui::controls::string(
                                view::characters(mod_dependencie.add(MOD_DEPENDENCY_ID)).first,
                            ));
                            ffi::im_gui_next_column();
                        }
                    }
                    view::advance_cursor(begin2_2, 56);
                }
            }
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("Supported Version:");
            {
                let range2_3: Ptr = modi.add(MOD_INSTANCE_SUPPORTED_VERSIONS);
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2_3).first);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2_3).last);
                });
                while view::cursor(begin2_3) != view::cursor(end2_3) {
                    {
                        let supported_version: Ptr = view::cursor(begin2_3);
                        {
                            ffi::im_gui_next_column();
                            crate::gui::dimgui::format::text(crate::gui::controls::string(
                                view::characters(supported_version).first,
                            ));
                            ffi::im_gui_next_column();
                        }
                    }
                    view::advance_cursor(begin2_3, 32);
                }
            }
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("User Control");
            ffi::im_gui_next_column();
            if ffi::mod_instance_can_activate(modi) {
                if ffi::mod_instance_is_active(modi) {
                    if ffi::im_gui_button(c_text(c"Deactivate")) {
                        ffi::mod_instance_activate(modi, false);
                        ffi::sherwood_v3_table_clear(ffi::global_mod_can_activate_check_cache_map());
                    }
                } else {
                    if ffi::im_gui_button(c_text(c"Activate")) {
                        ffi::mod_instance_activate(modi, true);
                        ffi::sherwood_v3_table_clear(ffi::global_mod_can_activate_check_cache_map());
                    }
                }
            }
            ffi::im_gui_next_column();
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("Owner Control");
            ffi::im_gui_next_column();
            if ffi::im_gui_button(c_text(c"Manifest...")) {
                *ffi::global_show_manifest().cast::<bool>() = true;
            }
            if (ffi::mod_instance_is_active(modi)
                && (!(view::elements::<824>(modi.add(MOD_INSTANCE_LEVELS)).is_empty())
                    || !(view::elements::<1168>(modi.add(MOD_INSTANCE_CAMPAIGNS)).is_empty())))
                && ffi::im_gui_button(c_text(c"Generate cache"))
            {
                ffi::engine_generate_level_cache(engine, modi);
            }
            ffi::im_gui_next_column();
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("Items:");
            {
                let range2_4: Ptr = modi.add(MOD_INSTANCE_ITEMS);
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<772>(range2_4).first);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<772>(range2_4).last);
                });
                while view::cursor(begin2_4) != view::cursor(end2_4) {
                    {
                        let item: Ptr = view::cursor(begin2_4);
                        {
                            ffi::im_gui_next_column();
                            crate::gui::dimgui::format::text(crate::gui::controls::string(
                                ffi::fixed_string_c_str(item.add(ITEM_TITLE)),
                            ));
                            ffi::im_gui_next_column();
                        }
                    }
                    view::advance_cursor(begin2_4, 772);
                }
            }
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("Levels:");
            {
                let range2_5: Ptr = modi.add(MOD_INSTANCE_LEVELS);
                let begin2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_5 = begin2_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<824>(range2_5).first);
                });
                let end2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_5 = end2_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<824>(range2_5).last);
                });
                while view::cursor(begin2_5) != view::cursor(end2_5) {
                    {
                        let level: Ptr = view::cursor(begin2_5);
                        {
                            ffi::im_gui_next_column();
                            crate::gui::dimgui::format::text(crate::gui::controls::string(
                                ffi::fixed_string_c_str_4(level.add(LEVEL_TITLE)),
                            ));
                            ffi::im_gui_next_column();
                        }
                    }
                    view::advance_cursor(begin2_5, 824);
                }
            }
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("Campaigns:");
            {
                let range2_6: Ptr = modi.add(MOD_INSTANCE_CAMPAIGNS);
                let begin2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_6 = begin2_6_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<1168>(range2_6).first);
                });
                let end2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_6 = end2_6_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<1168>(range2_6).last);
                });
                while view::cursor(begin2_6) != view::cursor(end2_6) {
                    {
                        let campaign: Ptr = view::cursor(begin2_6);
                        {
                            ffi::im_gui_next_column();
                            crate::gui::dimgui::format::text(crate::gui::controls::string(
                                ffi::fixed_string_c_str_4(campaign.add(CAMPAIGN_TITLE)),
                            ));
                            ffi::im_gui_next_column();
                        }
                    }
                    view::advance_cursor(begin2_6, 1168);
                }
            }
            ffi::im_gui_separator();
            {
                let mut i: u32 = 0i32 as u32;
                while (i as u64) < view::elements::<1168>(modi.add(MOD_INSTANCE_CAMPAIGNS)).len() {
                    {
                        crate::gui::dimgui::format::text(format!(
                            "{} levels:",
                            crate::gui::controls::string(ffi::fixed_string_c_str_4(
                                (view::elements::<1168>(modi.add(MOD_INSTANCE_CAMPAIGNS))
                                    .get(i as u64))
                                .add(CAMPAIGN_TITLE),
                            ))
                        ));
                        {
                            let range3_2: Ptr =
                                (view::elements::<1168>(modi.add(MOD_INSTANCE_CAMPAIGNS))
                                    .get(i as u64))
                                .add(CAMPAIGN_LEVELS);
                            let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_2 = begin3_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<824>(range3_2).first);
                            });
                            let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_2 = end3_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<824>(range3_2).last);
                            });
                            while view::cursor(begin3_2) != view::cursor(end3_2) {
                                {
                                    let level_2: Ptr = view::cursor(begin3_2);
                                    {
                                        ffi::im_gui_next_column();
                                        crate::gui::dimgui::format::text(
                                            crate::gui::controls::string(
                                                ffi::fixed_string_c_str_4(level_2.add(LEVEL_TITLE)),
                                            ),
                                        );
                                        ffi::im_gui_next_column();
                                    }
                                }
                                view::advance_cursor(begin3_2, 824);
                            }
                        }
                        if (i as u64)
                            != (view::elements::<1168>(modi.add(MOD_INSTANCE_CAMPAIGNS)).len())
                                .wrapping_sub(1i32 as u64)
                        {
                            ffi::im_gui_separator();
                        }
                    }
                    i = i.wrapping_add(1u32);
                }
            }
        }
        ffi::im_gui_columns(1i32);
        if modi != NULL {
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("Parameter Data");
            ffi::im_gui_separator();
            {
                let range2_7: Ptr = modi.add(MOD_INSTANCE_LEVELS);
                let begin2_7_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_7 = begin2_7_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<824>(range2_7).first);
                });
                let end2_7_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_7 = end2_7_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<824>(range2_7).last);
                });
                while view::cursor(begin2_7) != view::cursor(end2_7) {
                    {
                        let level_3: Ptr = view::cursor(begin2_7);
                        {
                            if crate::gui::dimgui::format::tree(
                                ffi::fixed_string_c_str_4(level_3.add(LEVEL_TITLE)),
                                format!(
                                    "{} level",
                                    crate::gui::controls::string(ffi::fixed_string_c_str_4(
                                        level_3.add(LEVEL_TITLE)
                                    ))
                                ),
                            ) {
                                ffi::imgui_draw_parameter(
                                    level_3.add(LEVEL_PARAMETER),
                                    c_text(c""),
                                    0i32,
                                );
                                ffi::im_gui_tree_pop();
                            }
                        }
                    }
                    view::advance_cursor(begin2_7, 824);
                }
            }
            {
                let range2_8: Ptr = modi.add(MOD_INSTANCE_CAMPAIGNS);
                let begin2_8_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_8 = begin2_8_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<1168>(range2_8).first);
                });
                let end2_8_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_8 = end2_8_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<1168>(range2_8).last);
                });
                while view::cursor(begin2_8) != view::cursor(end2_8) {
                    {
                        let campaign_2: Ptr = view::cursor(begin2_8);
                        {
                            ffi::im_gui_push_id_2(c_text(c"campaign_params"));
                            if crate::gui::dimgui::format::tree(
                                ffi::fixed_string_c_str_4(campaign_2.add(CAMPAIGN_ID)),
                                format!(
                                    "{} campaign",
                                    crate::gui::controls::string(ffi::fixed_string_c_str_4(
                                        campaign_2.add(CAMPAIGN_TITLE)
                                    ))
                                ),
                            ) {
                                ffi::imgui_draw_parameter(
                                    campaign_2.add(CAMPAIGN_PARAMETER),
                                    c_text(c""),
                                    0i32,
                                );
                                {
                                    let mut j: u32 = 0i32 as u32;
                                    while (j as u64)
                                        < view::elements::<824>(campaign_2.add(CAMPAIGN_LEVELS))
                                            .len()
                                    {
                                        {
                                            if crate::gui::dimgui::format::tree(
                                                ffi::fixed_string_c_str_4(
                                                    (view::elements::<824>(
                                                        campaign_2.add(CAMPAIGN_LEVELS),
                                                    )
                                                    .get(j as u64))
                                                    .add(LEVEL_TITLE),
                                                ),
                                                format!(
                                                    "{} level",
                                                    crate::gui::controls::string(
                                                        ffi::fixed_string_c_str_4(
                                                            (view::elements::<824>(
                                                                campaign_2.add(CAMPAIGN_LEVELS),
                                                            )
                                                            .get(j as u64))
                                                            .add(LEVEL_TITLE),
                                                        )
                                                    )
                                                ),
                                            ) {
                                                ffi::imgui_draw_parameter(
                                                    (view::elements::<824>(
                                                        campaign_2.add(CAMPAIGN_LEVELS),
                                                    )
                                                    .get(j as u64))
                                                    .add(LEVEL_PARAMETER),
                                                    c_text(c""),
                                                    0i32,
                                                );
                                                ffi::im_gui_tree_pop();
                                            }
                                        }
                                        j = j.wrapping_add(1u32);
                                    }
                                }
                                ffi::im_gui_tree_pop();
                            }
                            ffi::im_gui_pop_id();
                        }
                    }
                    view::advance_cursor(begin2_8, 1168);
                }
            }
        }
        ffi::im_gui_end_child();
        ffi::im_gui_pop_style_var();
    }
}

// ImGuiModMenuLoadingCallback::ModActivationChange
pub(crate) unsafe extern "C" fn im_gui_mod_menu_loading_callback_mod_activation_change(
    _this: Ptr,
    mod_value: Ptr,
) {
    unsafe {
        ffi::mod_activation_changed(mod_value);
    }
}

// InitializeModMenu
pub(crate) unsafe extern "C" fn initialize_mod_menu() {
    unsafe {
        {
            *ffi::global_advanced_menu().cast::<bool>() =
                crate::internal::config::lookup::boolean("advanced_mod_menu");
        }
        ffi::mod_loading_register_callback(
            ffi::mod_loading_instance(),
            ffi::global_imgui_mod_loading_callback(),
        );
    }
}

// DrawModMenu
pub(crate) unsafe extern "C" fn draw_mod_menu(engine: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_set_next_window_size(
                tmp.create(|dst| {
                    ffi::init_im_vec2(dst, 1024.0f32, 768.0f32);
                }),
                IM_GUI_COND_FIRST_USE_EVER as i32,
            );
        }
        ffi::im_gui_begin_2(
            c_text(c"Mods"),
            ffi::global_show_mod_menu(),
            IM_GUI_WINDOW_FLAGS_MENU_BAR as i32,
        );
        if ffi::im_gui_begin_menu_bar() {
            if ffi::im_gui_begin_menu(c_text(c"Menu")) {
                if ffi::im_gui_menu_item(c_text(c"Advanced"), NULL, ffi::global_advanced_menu()) {
                    ffi::string_variant_assign(
                        ffi::config_get_ref(ffi::global_config(), c_text(c"advanced_mod_menu")),
                        *ffi::global_advanced_menu().cast::<bool>(),
                    );
                }
                ffi::im_gui_end_menu();
            }
            ffi::im_gui_end_menu_bar();
        }
        if *ffi::global_advanced_menu().cast::<bool>() {
            ffi::draw_advanced_mod_menu(engine);
        } else {
            ffi::draw_simple_mod_menu();
        }
        ffi::im_gui_end();
        if *ffi::global_show_manifest().cast::<bool>() {
            let modi: Ptr = {
                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                ffi::mod_loading_get_mod(
                    ffi::mod_loading_instance(),
                    (tmp_2.create(|dst| {
                        copy_bytes(ffi::global_mod_menu_selected_sid(), dst, 4);
                    }))
                    .cast::<i32>()
                    .read_unaligned(),
                )
            };
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp_3.create(|dst| {
                        ffi::init_im_vec2(dst, 1024.0f32, 768.0f32);
                    }),
                    IM_GUI_COND_FIRST_USE_EVER as i32,
                );
            }
            ffi::im_gui_begin(c_text(c"Manifest"), ffi::global_show_manifest());
            if !modi.is_null() {
                {
                    let range3: Ptr = modi.add(MOD_INSTANCE_MANIFEST);
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<32>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<32>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let i: Ptr = view::cursor(begin3);
                            {
                                crate::gui::dimgui::format::text(crate::gui::controls::string(
                                    view::characters(i).first,
                                ));
                            }
                        }
                        view::advance_cursor(begin3, 32);
                    }
                }
            }
            ffi::im_gui_end();
        }
    }
}

// CleanupModMenu
pub(crate) unsafe extern "C" fn cleanup_mod_menu() {
    unsafe {
        ffi::sherwood_v3_table_clear(ffi::global_mod_can_activate_check_cache_map());
        ffi::vector_clear(ffi::global_categorized_mods_cache());
        *ffi::global_categorized_mods_iterations_until_next_check().cast::<i32>() = 0i32;
    }
}

// ModActivationChanged
pub(crate) unsafe extern "C" fn mod_activation_changed(_mod_value: Ptr) {
    unsafe {
        // TODO: Can mods get added or removed during runtime?
        ffi::sherwood_v3_table_clear(ffi::global_mod_can_activate_check_cache_map());
    }
}
