//! Game/level from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: level.cpp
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
#[path = "bindings/level.rs"]
mod ffi;
pub(crate) mod lifetime;
use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, Ptr, Storage, array_element, c_text, copy_bytes, view};

const LEVEL_META_DATA_DIRTY: usize = 192;
const LEVEL_SHOWING_RESULTS: usize = 48;
const LEVEL_AS_CONTEXTS: usize = 24;
const HOOKED_AS_CONTEXT_CTX: usize = 4224;
const AS_CONTEXT_CTX: usize = 32;
const LEVEL_OLD_COL_MAP: usize = 1448;
const LEVEL_TEXT_ELEMENTS: usize = 400;
const TEXT_ELEMENT_IN_USE: usize = 0;
const TEXT_ELEMENT_TEXT_CANVAS_TEXTURE: usize = 8;
const HOOKED_AS_CONTEXT_AS_FUNCS: usize = 0;
const START_DIALOGUE: usize = 80;
const REGISTER_MP_CALLBACKS: usize = 76;
const LEVEL_SCENEGRAPH: usize = 8;
const HOOKED_AS_CONTEXT_PATH: usize = 84;
const HOOKED_AS_CONTEXT_CONTEXT_NAME: usize = 4192;
const LEVEL_LEVEL_SPECIFIC_SCRIPT: usize = 256;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const LEVEL_PC_SCRIPT: usize = 288;
const LEVEL_NPC_SCRIPT: usize = 320;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const AS_DATA_SCENEGRAPH: usize = 0;
const AS_DATA_GUI: usize = 8;
const LEVEL_AS_COLLISIONS: usize = 1616;
const LEVEL_HUD_IMAGES: usize = 1496;
const ENGINE_SAVE_FILE: usize = 256;
const LEVEL_CHARACTER_SCRIPT_GETTER: usize = 1360;
const INIT: usize = 0;
const UPDATE: usize = 4;
const UPDATE_DEPRECATED: usize = 8;
const HOTSPOT_EXIT: usize = 12;
const HOTSPOT_ENTER: usize = 16;
const BEFORE_SESSION_SAVE: usize = 48;
const RECEIVE_MESSAGE: usize = 20;
const DRAW_GUI: usize = 24;
const DRAW_GUI2: usize = 28;
const DRAW_GUI3: usize = 32;
const HAS_FOCUS: usize = 36;
const DIALOGUE_CAMERA_CONTROL: usize = 40;
const SAVE_HISTORY_STATE: usize = 44;
const READ_CHUNK: usize = 52;
const SET_WINDOW_DIMENSIONS: usize = 56;
const INCOMING_TCP_DATA: usize = 60;
const PRE_SCRIPT_RELOAD: usize = 64;
const POST_SCRIPT_RELOAD: usize = 68;
const MENU: usize = 72;
const SCENE_GRAPH_LEVEL_NAME: usize = 4824;
const ANGEL_SCRIPT_UPDATE_STATE: usize = 0;
const ANGEL_SCRIPT_UPDATE_DATA: usize = 8;
const ONLINE_HOTSPOT_EVENT_DEPTH: usize = 2152;
const AS_ARG_TYPE: usize = 0;
const AS_ARG_DATA: usize = 8;
const SCENE_GRAPH_SKY: usize = 48;
const LEVEL_OWN_SKY_DOME: usize = 112;
const SKY_DOME_TEXTURE_NAME: usize = 2912;
const SCENE_GRAPH_TERRAIN_OBJECT: usize = 264;
const ONLINE_DELIVERING_NETWORK_LEVEL_MESSAGE: usize = 5793;
const LEVEL_LEVEL_EVENT_RECEIVERS: usize = 376;
const PAIR_SECOND_4: usize = 32;
const LEVEL_SP: usize = 200;
const ENGINE_WAITING_FOR_INPUT: usize = 6648;
const HOOKED_AS_CONTEXT_FLOAT_PARAM_ADAPTERS: usize = 4232;
const PAIR_FIRST_4: usize = 0;
const PAIR_SECOND_5: usize = 32;
const AS_CONTEXT_MODULE: usize = 4488;
const LEVEL_INFO_SCRIPT: usize = 128;
const LEVEL_INFO_PC_SCRIPT: usize = 160;
const LEVEL_INFO_NPC_SCRIPT: usize = 192;
const LEVEL_LEVEL_SCRIPT_PATHS: usize = 1520;
const LEVEL_INFO_SCRIPT_PATHS: usize = 728;
const PAIR_FIRST_5: usize = 0;
const PAIR_SECOND_6: usize = 32;
const LEVEL_RECENTLY_CREATED_ITEMS: usize = 352;
const LEVEL_INFO_RECENTLY_CREATED_ITEMS: usize = 752;
const LEVEL_NAV_MESH_PARAMETERS: usize = 52;
const LEVEL_INFO_NAV_MESH_PARAMETERS: usize = 312;
const LEVEL_LOADING_SCREEN: usize = 80;
const LEVEL_INFO_LOADING_SCREEN: usize = 344;
const LEVEL_CHECKING_SCRIPT_FOCUS: usize = 16;
const PAIR_SECOND_7: usize = 32;
const SAVED_CHUNK_OBJ_ID: usize = 12;
const SAVED_CHUNK_TYPE: usize = 8;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const PLACEHOLDER_OBJECT_UNSAVED_CHANGES: usize = 680;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const INFO: u32 = 4u32;
const OK: u32 = 2u32;
const ERROR: u32 = 16u32;
const OK_CANCEL_RETRY: u32 = 0u32;
const RETRY: u32 = 0u32;
const AS_INT: u32 = 1u32;
const WARNING: u32 = 8u32;
const AS_TYPEID_FLOAT: u32 = 10u32;
const AS_EXECUTION_ACTIVE: u32 = 6u32;
const AS_BOOL: u32 = 7u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const LEVEL: u32 = 0u32;
const PLACEHOLDER_OBJECT: u32 = 35u32;

// (anonymous namespace)::PlanSurvivalWave
pub(crate) unsafe extern "C" fn anonymous_namespace_plan_survival_wave(
    seed: i32,
    battery: i32,
    wave: i32,
    budget: i32,
    options: i32,
    prices: i32,
    rows: Ptr,
) {
    use crate::director::{WaveRequest, survival};
    let roster = survival::plan(WaveRequest {
        seed,
        battery,
        wave,
        budget,
        options,
        prices,
    });
    // Only the VM boundary knows the array layout. Copy the completed
    // roster in one pass without invoking callbacks or indexing VM slots.
    unsafe { ffi::replace_ints(rows, bytemuck::cast_slice(&roster)) };
}

// (anonymous namespace)::AttachSurvival
pub(crate) unsafe extern "C" fn anonymous_namespace_attach_survival(ctx: Ptr) {
    unsafe {
        HostCall::Cdecl(crate::timeline::refresh_survival_hud as *const ()).function(
            ctx,
            c"bool LichRefreshSurvivalHUD()",
            None,
        );
        HostCall::Cdecl(director::scaling as *const ()).function(
            ctx,
            c"bool Online_DifficultyScalingEnabled()",
            None,
        );
        HostCall::Cdecl(crate::director::survival::lich_waves as *const ()).function(
            ctx,
            c"int DirectorWaves(int battery)",
            None,
        );
        HostCall::Cdecl(crate::director::survival::lich_wave_budget as *const ()).function(
            ctx,
            c"int DirectorWaveBudget(int battery, int wave, int total = 0)",
            None,
        );
        HostCall::Cdecl(crate::director::survival::lich_crowding as *const ()).function(
            ctx,
            c"int DirectorCrowding(int planned, int rate = 2, int battery = 1)",
            None,
        );
        HostCall::Cdecl(crate::director::survival::lich_wave_seed as *const ()).function(
            ctx,
            c"uint DirectorWaveSeed(int seed, int battery, int wave)",
            None,
        );
        HostCall::Cdecl(crate::director::survival::unit_price as *const ()).function(
            ctx,
            c"int DirectorUnitPrice(int kind, int weapon = -1, int prices = -1)",
            None,
        );
        HostCall::Cdecl(crate::director::full_rank as *const ()).function(
            ctx,
            c"int DirectorRank(int64 plan, int option)",
            None,
        );
        HostCall::Cdecl(crate::director::with_rank as *const ()).function(
            ctx,
            c"int64 DirectorWithRank(int64 plan, int option, int rank)",
            None,
        );
        HostCall::Cdecl(crate::director::valid as *const ()).function(
            ctx,
            c"bool DirectorValid(int64 plan, int options)",
            None,
        );
        HostCall::Cdecl(anonymous_namespace_plan_survival_wave as *const ()).function(
            ctx,
            c"void DirectorShop(int seed, int battery, int wave, int budget, int options, int prices, array<int> &out rows)",
            None,
        );
        HostCall::Cdecl(crate::director::survival::lich_defeated_clear as *const ()).function(
            ctx,
            c"bool LichDefeatedClear(uint,uint)",
            None,
        );
    }
}

// Level::Level
pub(crate) unsafe fn initialize_level_level(this: Ptr) {
    unsafe {
        lifetime::initialize(this);
        *this.add(LEVEL_META_DATA_DIRTY).cast::<bool>() = false;
    }
}

// Level::~Level
pub(crate) unsafe extern "C" fn destroy_level_level(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(lifetime::VIRTUALS);
        ffi::level_dispose(this);
        lifetime::release(this);
    }
}

// Level::Dispose
pub(crate) unsafe extern "C" fn level_dispose(this: Ptr) {
    unsafe {
        ffi::match_score_reset();
        *this.add(LEVEL_SHOWING_RESULTS).cast::<bool>() = false;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::level_message(
                this,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"dispose_level"));
                }),
            );
        }
        {
            let range1: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let hook: Ptr = view::cursor(begin1);
                    {
                        if !(*hook.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>()).is_null() {
                            ffi::as_i_script_context_set_user_data(
                                *((*hook.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>())
                                    .add(AS_CONTEXT_CTX))
                                .cast::<Ptr>(),
                                NULL,
                                1u64,
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 4280);
            }
        }
        {
            let range1_2: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let as_context: Ptr = view::cursor(begin1_2);
                    {
                        ffi::delete_as_context(
                            *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                        );
                        *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>() = NULL;
                    }
                }
                view::advance_cursor(begin1_2, 4280);
            }
        }
        ffi::vector_clear(this.add(LEVEL_AS_CONTEXTS));
        ffi::as_network_de_register_as_network_callback(
            ffi::engine_get_as_network(ffi::engine_instance()),
            this,
        );
        ffi::map_clear(this.add(LEVEL_OLD_COL_MAP));
        {
            let range1_3: Ptr = this.add(LEVEL_TEXT_ELEMENTS);
            let mut begin1_3: Ptr = range1_3;
            let end1_3: Ptr = range1_3.wrapping_offset((40i64 as isize) * 24);
            while begin1_3 != end1_3 {
                {
                    let text_element: Ptr = begin1_3;
                    {
                        *text_element.add(TEXT_ELEMENT_IN_USE).cast::<bool>() = false;
                        ffi::text_canvas_texture_reset(
                            text_element.add(TEXT_ELEMENT_TEXT_CANVAS_TEXTURE),
                        );
                    }
                }
                begin1_3 = begin1_3.wrapping_offset((1i32 as isize) * 24);
            }
        }
    }
}

// Level::FindScript
pub(crate) unsafe extern "C" fn level_find_script(output: Ptr, _this: Ptr, path: Ptr) -> Ptr {
    unsafe {
        let out_path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let out_path = out_path_storage.create(|dst| {
            ffi::find_file_path(
                dst,
                path,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                false,
            );
        });
        if (ffi::path_is_valid(out_path) as i32) == (false as i32) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<4108>::new(None));
                ffi::path_assign(
                    out_path,
                    tmp_2.create(|dst| {
                        ffi::find_file_path(
                            dst,
                            tmp.create(|dst| {
                                ffi::std_add(dst, ffi::global_script_dir_path(), path);
                            }),
                            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                            false,
                        );
                    }),
                );
            }
        }
        copy_bytes(out_path, output, 4108);
        output
    }
}

// Level::RegisterMPCallbacks
pub(crate) unsafe extern "C" fn level_register_mp_callbacks(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let as_context: Ptr = view::cursor(begin1);
                    {
                        if ffi::as_context_has_function(
                            *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(REGISTER_MP_CALLBACKS)
                                .cast::<i32>(),
                        ) {
                            ffi::as_context_call_script_function(
                                *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                                *as_context
                                    .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                    .add(REGISTER_MP_CALLBACKS)
                                    .cast::<i32>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 4280);
            }
        }
    }
}

// Level::Initialize
pub(crate) unsafe extern "C" fn level_initialize(this: Ptr, scenegraph: Ptr, gui: Ptr) {
    unsafe {
        ffi::level_dispose(this);
        *this.add(LEVEL_SCENEGRAPH).cast::<Ptr>() = scenegraph;
        ffi::as_network_register_as_network_callback(
            ffi::engine_get_as_network(ffi::engine_instance()),
            this,
        );
        let script_path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let script_path = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            script_path_storage.create(|dst| {
                ffi::find_file_path_2(
                    dst,
                    tmp.create(|dst| {
                        ffi::std_add_2(dst, ffi::global_script_dir_path(), c_text(c"level.as"));
                    }),
                    (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                );
            })
        };
        let hasc_storage = std::pin::pin!(Storage::<4280>::new(Some(ffi::drop_hooked_as_context)));
        let hasc = hasc_storage.create(|dst| {
            ffi::init_hooked_as_context(dst);
        });
        ffi::path_assign_2(hasc.add(HOOKED_AS_CONTEXT_PATH), script_path);
        ffi::basic_string_assign(
            hasc.add(HOOKED_AS_CONTEXT_CONTEXT_NAME),
            c_text(c"main_level_script"),
        );
        ffi::vector_push_back(this.add(LEVEL_AS_CONTEXTS), hasc);
        // Overgrowth Online: online the arenas are player against player, no AI
        let level_script_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let level_script = level_script_storage.create(|dst| {
            ffi::init_basic_string_2(dst, this.add(LEVEL_LEVEL_SPECIFIC_SCRIPT));
        });
        // The first initialization precedes map loading and physics creation.
        // Start the map-independent director with the loaded scene.
        if (!(*scenegraph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>()).is_null()
            && ffi::online_is_active(ffi::online_instance()))
            && ffi::online_is_survival_mode(ffi::online_instance())
        {
            ffi::basic_string_assign(level_script, c_text(c"survival.as"));
        } else {
            if ((!(*scenegraph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>()).is_null()
                && ffi::online_is_active(ffi::online_instance()))
                && ffi::online_is_competitive(ffi::online_instance()))
                && !(ffi::online_is_ctf(ffi::online_instance()))
            {
                ffi::basic_string_assign(level_script, c_text(c"deathmatch.as"));
            } else {
                if (!(*scenegraph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>()).is_null()
                    && ffi::online_is_active(ffi::online_instance()))
                    && ffi::online_is_ctf(ffi::online_instance())
                {
                    ffi::basic_string_assign(level_script, c_text(c"capture_the_flag.as"));
                } else {
                    if ffi::online_is_active(ffi::online_instance())
                        && (ffi::std_equal(level_script, c_text(c"multi_arena.as"))
                            || ffi::std_equal(level_script, c_text(c"arena_level.as")))
                    {
                        {
                            crate::logging::Line::new(INFO, b"__", b"level.cpp", 185)
                                .bytes(b"Overgrowth Online: ")
                                .text(level_script)
                                .bytes(b" -> online_arena.as")
                                .newline();
                        }
                        ffi::basic_string_assign(level_script, c_text(c"online_arena.as"));
                    }
                }
            }
        }
        if !view::characters(level_script).is_empty() {
            let level_specific_script_path_storage = std::pin::pin!(Storage::<4108>::new(None));
            let level_specific_script_path = level_specific_script_path_storage.create(|dst| {
                level_find_script(dst, this, level_script);
            });
            if (ffi::path_is_valid(level_specific_script_path) as i32) == (false as i32) {
                let message = match std::str::from_utf8(crate::text::bytes(level_script)) {
                    Ok(name) if !name.chars().any(char::is_control) => {
                        let path = if name.starts_with("Data/") {
                            name.to_owned()
                        } else {
                            format!("Data/Scripts/{name}")
                        };
                        crate::internal::modloading::missing_map_asset(
                            "level script",
                            path.as_bytes(),
                            false,
                        )
                    }
                    _ => "The map contains an invalid level script name.".to_owned(),
                };
                let message = format!("{message} The map will open without its custom rules.");
                crate::logging::Line::new(ERROR, b"__", b"level.cpp", 193)
                    .bytes(message.as_bytes())
                    .newline();
                let body = std::ffi::CString::new(message);
                ffi::display_error(
                    c_text(c"Level script unavailable"),
                    body.as_deref()
                        .unwrap_or(c"The map will open without its custom rules.")
                        .as_ptr()
                        .cast_mut()
                        .cast(),
                    OK,
                );
            }
            if ffi::path_is_valid(level_specific_script_path) {
                let hasc_2_storage =
                    std::pin::pin!(Storage::<4280>::new(Some(ffi::drop_hooked_as_context)));
                let hasc_2 = hasc_2_storage.create(|dst| {
                    ffi::init_hooked_as_context(dst);
                });
                ffi::path_assign_2(
                    hasc_2.add(HOOKED_AS_CONTEXT_PATH),
                    level_specific_script_path,
                );
                ffi::basic_string_assign(
                    hasc_2.add(HOOKED_AS_CONTEXT_CONTEXT_NAME),
                    c_text(c"level_specific"),
                );
                ffi::vector_push_back(this.add(LEVEL_AS_CONTEXTS), hasc_2);
            }
        }
        if !(view::characters(this.add(LEVEL_PC_SCRIPT)).is_empty()) {
            let pc_script_path_storage = std::pin::pin!(Storage::<4108>::new(None));
            let pc_script_path = pc_script_path_storage.create(|dst| {
                level_find_script(dst, this, this.add(LEVEL_PC_SCRIPT));
            });
            while !ffi::path_is_valid(pc_script_path)
                && ((ffi::display_error(
                    c_text(c"Couldn't find file"),
                    c_text(c"Couldn't find player script file, default will be used instead"),
                    OK_CANCEL_RETRY,
                ) as i32)
                    == (RETRY as i32))
            {
                {
                    let tmp_4 = std::pin::pin!(Storage::<4108>::new(None));
                    ffi::path_assign(
                        pc_script_path,
                        tmp_4.create(|dst| {
                            level_find_script(dst, this, this.add(LEVEL_PC_SCRIPT));
                        }),
                    );
                }
                {
                    crate::logging::Line::new(ERROR, b"__", b"level.cpp", 208)
                        .bytes(b"Could not find file specified in <PCScript> in level: ")
                        .text(this.add(LEVEL_PC_SCRIPT))
                        .newline();
                }
            }
            if !ffi::path_is_valid(pc_script_path) {
                ffi::basic_string_assign(this.add(LEVEL_PC_SCRIPT), c_text(c""));
            }
        }
        if !(view::characters(this.add(LEVEL_NPC_SCRIPT)).is_empty()) {
            let npc_script_path_storage = std::pin::pin!(Storage::<4108>::new(None));
            let npc_script_path = npc_script_path_storage.create(|dst| {
                level_find_script(dst, this, this.add(LEVEL_NPC_SCRIPT));
            });
            while !ffi::path_is_valid(npc_script_path)
                && ((ffi::display_error(
                    c_text(c"Couldn't find file"),
                    c_text(c"Couldn't find enemy script file, default will be used instead"),
                    OK_CANCEL_RETRY,
                ) as i32)
                    == (RETRY as i32))
            {
                {
                    let tmp_6 = std::pin::pin!(Storage::<4108>::new(None));
                    ffi::path_assign(
                        npc_script_path,
                        tmp_6.create(|dst| {
                            level_find_script(dst, this, this.add(LEVEL_NPC_SCRIPT));
                        }),
                    );
                }
                {
                    crate::logging::Line::new(ERROR, b"__", b"level.cpp", 219)
                        .bytes(b"Could not find file specified in <NPCScript> in level: ")
                        .text(this.add(LEVEL_NPC_SCRIPT))
                        .newline();
                }
            }
            if !ffi::path_is_valid(npc_script_path) {
                ffi::basic_string_assign(this.add(LEVEL_NPC_SCRIPT), c_text(c""));
            }
        }
        if !(view::characters(this.add(LEVEL_NPC_SCRIPT)).is_empty()) {
            {
                let range2: Ptr = scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let movement_object: Ptr = view::cursor(begin2);
                        {
                            let obj: Ptr = *movement_object.cast::<Ptr>();
                            if view::characters(ffi::movement_object_get_npc_object_script(obj))
                                .is_empty()
                            {
                                ffi::movement_object_change_control_script(
                                    obj,
                                    this.add(LEVEL_NPC_SCRIPT),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
        }
        let mod_level_hooks_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let mod_level_hooks = mod_level_hooks_storage.create(|dst| {
            ffi::mod_loading_active_level_hooks(dst, ffi::mod_loading_instance());
        });
        let modlhit_storage = std::pin::pin!(Storage::<8>::new(None));
        let modlhit = modlhit_storage.create(|dst| {
            view::set_pointer(dst, view::elements::<32>(mod_level_hooks).first);
        });
        while {
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(modlhit)
                != view::cursor(tmp_9.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(mod_level_hooks).last);
                }))
        } {
            {
                let hasc_3_storage =
                    std::pin::pin!(Storage::<4280>::new(Some(ffi::drop_hooked_as_context)));
                let hasc_3 = hasc_3_storage.create(|dst| {
                    ffi::init_hooked_as_context(dst);
                });
                let level_path_storage = std::pin::pin!(Storage::<4108>::new(None));
                let level_path = level_path_storage.create(|dst| {
                    ffi::find_file_path_3(
                        dst,
                        view::characters(view::cursor(modlhit)).first,
                        (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                    );
                });
                if ffi::path_is_valid(level_path) {
                    ffi::path_assign_2(hasc_3.add(HOOKED_AS_CONTEXT_PATH), level_path);
                    ffi::basic_string_assign(
                        hasc_3.add(HOOKED_AS_CONTEXT_CONTEXT_NAME),
                        c_text(c"mod_level_hook"),
                    );
                    ffi::vector_push_back(this.add(LEVEL_AS_CONTEXTS), hasc_3);
                } else {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"level.cpp", 245)
                            .bytes(b"Unable to find level script file: ")
                            .text(view::cursor(modlhit))
                            .newline();
                    }
                }
            }
            {
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                tmp_8.create(|dst| {
                    ffi::normal_iterator_next(dst, modlhit, 0i32);
                });
            }
        }
        let as_data_storage = std::pin::pin!(Storage::<16>::new(None));
        let as_data = as_data_storage.create(|dst| {
            ffi::init_as_data(dst);
        });
        *as_data.add(AS_DATA_SCENEGRAPH).cast::<Ptr>() = scenegraph;
        *as_data.add(AS_DATA_GUI).cast::<Ptr>() = gui;
        ffi::unique_ptr_reset(
            this.add(LEVEL_AS_COLLISIONS),
            ffi::new_as_collisions(scenegraph),
        );
        {
            let range1: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let as_context: Ptr = view::cursor(begin1);
                    {
                        let ctx: Ptr = ffi::new_as_context(
                            view::characters(as_context.add(HOOKED_AS_CONTEXT_CONTEXT_NAME)).first,
                            as_data,
                        );
                        ffi::attach_as_network(ctx);
                        ffi::anonymous_namespace_attach_survival(ctx);
                        ffi::attach_ui_queries(ctx);
                        ffi::attach_active_camera(ctx);
                        ffi::attach_screen_width(ctx);
                        ffi::attach_physics(ctx);
                        ffi::attach_engine(ctx);
                        ffi::attach_scenegraph(ctx, scenegraph);
                        ffi::attach_nav_mesh(ctx);
                        ffi::attach_messages(ctx);
                        ffi::attach_string_convert(ctx);
                        ffi::attach_text_canvas_texture_to_as_context(ctx);
                        ffi::attach_level(ctx);
                        ffi::attach_interlevel_data(ctx);
                        ffi::attach_imui(ctx);
                        ffi::attach_placeholder_object(ctx);
                        ffi::attach_token_iterator(ctx);
                        ffi::attach_simple_file(ctx);
                        ffi::attach_locale(ctx);
                        ffi::attach_undo(ctx);
                        ffi::attach_imgui(ctx);
                        ffi::attach_imgui_modding(ctx);
                        ffi::attach_online(ctx);
                        ffi::hud_images_attach_to_context(this.add(LEVEL_HUD_IMAGES), ctx);
                        ffi::attach_save_file(ctx, ffi::engine_instance().add(ENGINE_SAVE_FILE));
                        {
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::character_script_getter_attach_to_script(
                                this.add(LEVEL_CHARACTER_SCRIPT_GETTER),
                                ctx,
                                tmp_11.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"character_getter"));
                                }),
                            );
                        }
                        ffi::as_collisions_attach_to_context(
                            ffi::unique_ptr_get(this.add(LEVEL_AS_COLLISIONS)),
                            ctx,
                        );
                        {
                            let tmp_12 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(INIT)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_12.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"void Init(string level_name)"),
                                    );
                                }),
                                true,
                            );
                        }
                        {
                            let tmp_13 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(UPDATE)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_13.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"void Update(int is_paused)"),
                                    );
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_14 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(UPDATE_DEPRECATED)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_14.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"void Update()"));
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_15 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(HOTSPOT_EXIT)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_15.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(
                                            c"void HotspotExit(string event, MovementObject @mo)",
                                        ),
                                    );
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_16 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(HOTSPOT_ENTER)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_16.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(
                                            c"void HotspotEnter(string event, MovementObject @mo)",
                                        ),
                                    );
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_17 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(BEFORE_SESSION_SAVE)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_17.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"void BeforeSessionSave()"),
                                    );
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_18 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(RECEIVE_MESSAGE)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_18.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"void ReceiveMessage(string message)"),
                                    );
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_19 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(DRAW_GUI)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_19.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"void DrawGUI()"));
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_20 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(DRAW_GUI2)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_20.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"void DrawGUI2()"));
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_21 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(DRAW_GUI3)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_21.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"void DrawGUI3()"));
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_22 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(HAS_FOCUS)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_22.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"bool HasFocus()"));
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_23 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(DIALOGUE_CAMERA_CONTROL)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_23.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"bool DialogueCameraControl()"),
                                    );
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_24 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(SAVE_HISTORY_STATE)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_24.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"void SaveHistoryState(SavedChunk@ chunk)"),
                                    );
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_25 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(READ_CHUNK)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_25.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"void ReadChunk(SavedChunk@ chunk)"),
                                    );
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_26 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(SET_WINDOW_DIMENSIONS)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_26.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"void SetWindowDimensions(int width, int height)"),
                                    );
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_27 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context.add(HOOKED_AS_CONTEXT_AS_FUNCS).add(INCOMING_TCP_DATA).cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                 tmp_27.create(|dst|{
                                    ffi::init_basic_string(
                                        dst,
                                         c_text(c"void IncomingTCPData(uint socket, array<uint8>@ data)")
                                    );
                                }),
                                 false
                            );
                        }
                        {
                            let tmp_28 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(PRE_SCRIPT_RELOAD)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_28.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"void PreScriptReload()"));
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_29 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(POST_SCRIPT_RELOAD)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_29.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"void PostScriptReload()"));
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_30 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(MENU)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_30.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"void Menu()"));
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_31 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(REGISTER_MP_CALLBACKS)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_31.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"void RegisterMPCallBacks()"),
                                    );
                                }),
                                false,
                            );
                        }
                        {
                            let tmp_32 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(START_DIALOGUE)
                                .cast::<i32>() = ffi::as_context_register_expected_function(
                                ctx,
                                tmp_32.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"void StartDialogue(const string &in name"),
                                    );
                                }),
                                false,
                            );
                        }
                        ffi::as_context_load_script(ctx, as_context.add(HOOKED_AS_CONTEXT_PATH));
                        *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>() = ctx;
                    }
                }
                view::advance_cursor(begin1, 4280);
            }
        }
        {
            let range1_2: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let as_context_2: Ptr = view::cursor(begin1_2);
                    {
                        {
                            crate::logging::Line::new(INFO, b"__", b"level.cpp", 317)
                                .bytes(b"Calling void Init(string level_name) for level hook file.")
                                .newline();
                        }
                        let args_storage =
                            std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
                        let args = args_storage.create(|dst| {
                            ffi::init_as_arglist(dst);
                        });
                        ffi::as_arglist_add_object(args, scenegraph.add(SCENE_GRAPH_LEVEL_NAME));
                        ffi::as_context_call_script_function_2(
                            *as_context_2.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                            *as_context_2
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(INIT)
                                .cast::<i32>(),
                            args,
                        );
                    }
                }
                view::advance_cursor(begin1_2, 4280);
            }
        }
        ffi::level_register_mp_callbacks(this);
        let path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let path = path_storage.zeroed();
        {
            let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::format_string(
                path,
                2048i32,
                c_text(c"%saslevel_docs.h"),
                view::characters(tmp_34.create(|dst| {
                    ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                }))
                .first,
            );
        }
        ffi::as_context_export_docs(
            *((view::elements::<4280>(this.add(LEVEL_AS_CONTEXTS)).get(0i32 as u64))
                .add(HOOKED_AS_CONTEXT_CTX))
            .cast::<Ptr>(),
            path,
        );
    }
}

mod director;
mod events;
mod update;

struct Hook {
    context: Ptr,
    functions: Ptr,
}
impl Hook {
    unsafe fn function(&self, field: usize) -> i32 {
        unsafe { self.functions.add(field).cast::<i32>().read() }
    }
}

unsafe fn hook_count(level: Ptr) -> u64 {
    unsafe { view::elements::<4280>(level.add(LEVEL_AS_CONTEXTS)).len() }
}

// Fetch the slot for this invocation only. Hook registration or script
// teardown can change the vector while a script is running.
unsafe fn script_hook(level: Ptr, index: u64) -> Option<Hook> {
    unsafe {
        let hooks = view::elements::<4280>(level.add(LEVEL_AS_CONTEXTS));
        if index >= hooks.len() {
            return None;
        }
        let item = hooks.get(index);
        let context = item.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>().read();
        (!context.is_null()).then(|| Hook {
            context,
            functions: item.add(HOOKED_AS_CONTEXT_AS_FUNCS),
        })
    }
}

// Level::Update
pub(crate) unsafe extern "C" fn level_update(this: Ptr, paused: bool) {
    unsafe { update::tick(this, paused) }
}

// Level::LiveUpdateCheck
pub(crate) unsafe extern "C" fn level_live_update_check(this: Ptr) {
    unsafe {
        let cit_storage = std::pin::pin!(Storage::<8>::new(None));
        let cit = cit_storage.create(|dst| {
            view::set_pointer(
                dst,
                view::elements::<4280>(this.add(LEVEL_AS_CONTEXTS)).first,
            );
        });
        while {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(cit)
                != view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<4280>(this.add(LEVEL_AS_CONTEXTS)).last,
                    );
                }))
        } {
            {
                ffi::as_context_call_script_function(
                    *view::cursor(cit).add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                    *view::cursor(cit)
                        .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                        .add(PRE_SCRIPT_RELOAD)
                        .cast::<i32>(),
                );
                ffi::as_context_reload(*view::cursor(cit).add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>());
                ffi::as_context_call_script_function(
                    *view::cursor(cit).add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                    *view::cursor(cit)
                        .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                        .add(POST_SCRIPT_RELOAD)
                        .cast::<i32>(),
                );
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                tmp.create(|dst| {
                    ffi::normal_iterator_next_2(dst, cit, 0i32);
                });
            }
        }
    }
}

pub(crate) mod overlap;

// Level::HasFunction
pub(crate) unsafe extern "C" fn level_has_function(this: Ptr, function_definition: Ptr) -> bool {
    unsafe {
        let mut result_2: bool = false;
        if view::elements::<4280>(this.add(LEVEL_AS_CONTEXTS)).len() > (0i32 as u64) {
            result_2 = ffi::as_context_has_function_2(
                *((view::elements::<4280>(this.add(LEVEL_AS_CONTEXTS)).get(0i32 as u64))
                    .add(HOOKED_AS_CONTEXT_CTX))
                .cast::<Ptr>(),
                function_definition,
            );
        }
        result_2
    }
}

// Level::QueryIntFunction
pub(crate) unsafe extern "C" fn level_query_int_function(this: Ptr, func: Ptr) -> i32 {
    unsafe {
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        let mut val: i32 = 0i32;
        let return_val_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
        let return_val = return_val_storage.create(|dst| {
            ffi::init_as_arg(dst);
        });
        *return_val.add(AS_ARG_TYPE).cast::<u32>() = AS_INT;
        *return_val.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut val).cast::<u8>();
        if view::elements::<4280>(this.add(LEVEL_AS_CONTEXTS)).len() > (0i32 as u64) {
            ffi::as_context_call_script_function_3(
                *((view::elements::<4280>(this.add(LEVEL_AS_CONTEXTS)).get(0i32 as u64))
                    .add(HOOKED_AS_CONTEXT_CTX))
                .cast::<Ptr>(),
                func,
                args,
                return_val,
            );
        }
        val
    }
}

// Level::Execute
pub(crate) unsafe extern "C" fn level_execute(this: Ptr, code: Ptr) {
    unsafe {
        if view::elements::<4280>(this.add(LEVEL_AS_CONTEXTS)).len() > (0i32 as u64) {
            ffi::as_context_execute(
                *((view::elements::<4280>(this.add(LEVEL_AS_CONTEXTS)).get(0i32 as u64))
                    .add(HOOKED_AS_CONTEXT_CTX))
                .cast::<Ptr>(),
                code,
            );
        }
    }
}

// Level::SetWeatherSky

// Overgrowth Online: "oo_sky <dome texture>" (or "oo_sky own": the level's
// own) from the mod's weather, on this machine only, as the sky editor changes
// it; answered "oo_sky_set <dome>", so the mod knows this build swaps skies
// (the stock game ignores the message)
pub(crate) unsafe extern "C" fn level_set_weather_sky(this: Ptr, dome: Ptr) {
    unsafe {
        let sky: Ptr = if *this.add(LEVEL_SCENEGRAPH).cast::<Ptr>() != NULL {
            *((*this.add(LEVEL_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY)).cast::<Ptr>()
        } else {
            NULL
        };
        if sky == NULL {
            return;
        }
        if view::characters(this.add(LEVEL_OWN_SKY_DOME)).is_empty() {
            ffi::basic_string_assign_2(
                this.add(LEVEL_OWN_SKY_DOME),
                sky.add(SKY_DOME_TEXTURE_NAME),
            );
        }
        let want_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let want = want_storage.create(|dst| {
            ffi::init_basic_string_2(
                dst,
                if ffi::std_equal(dome, c_text(c"own")) {
                    this.add(LEVEL_OWN_SKY_DOME)
                } else {
                    dome
                },
            );
        });
        if ffi::std_different_6(want, sky.add(SKY_DOME_TEXTURE_NAME)) {
            let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
            let abs_path = abs_path_storage.zeroed();
            if ffi::find_image_path(
                view::characters(want).first,
                abs_path,
                2048i32,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                false,
            ) == 1i32.wrapping_neg()
            {
                {
                    crate::logging::Line::new(WARNING, b"__", b"level.cpp", 602)
                        .bytes(b"Weather sky not found: ")
                        .text(want)
                        .newline();
                }
            } else {
                {
                    crate::logging::Line::new(INFO, b"__", b"level.cpp", 604)
                        .bytes(b"Weather sky: ")
                        .text(want)
                        .newline();
                }
                ffi::basic_string_assign_2(sky.add(SKY_DOME_TEXTURE_NAME), want);
                ffi::sky_lighting_changed(
                    sky,
                    *((*this.add(LEVEL_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_TERRAIN_OBJECT))
                        .cast::<Ptr>()
                        != NULL,
                );
            }
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::level_message(
                this,
                tmp_3.create(|dst| {
                    ffi::std_add_3(dst, c_text(c"oo_sky_set "), sky.add(SKY_DOME_TEXTURE_NAME));
                }),
            );
        }
    }
}

// Level::BeforeSessionSave
pub(crate) unsafe extern "C" fn level_before_session_save(this: Ptr) {
    unsafe {
        let scripts = view::elements::<4280>(this.add(LEVEL_AS_CONTEXTS));
        for idx in 0..scripts.len() {
            let script = scripts.get(idx);
            let context = *script.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>();
            let id = *script
                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                .add(BEFORE_SESSION_SAVE)
                .cast::<i32>();
            if ffi::as_context_has_function(context, id) {
                crate::timeline::persistence::before_save(
                    context,
                    id,
                    ffi::as_context_call_script_function,
                );
            }
        }
    }
}

// Level::Message
pub(crate) unsafe extern "C" fn level_message(this: Ptr, msg: Ptr) {
    unsafe { events::dispatch(this, msg) }
}

// GetNumParamElements
pub(crate) unsafe extern "C" fn get_num_param_elements(sp: Ptr, name: Ptr) -> i32 {
    unsafe {
        let spm: Ptr = ffi::script_params_get_parameter_map(sp);
        let spm_iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let spm_iter = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            spm_iter_storage.create(|dst| {
                ffi::map_find(
                    dst,
                    spm,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, name);
                    }),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_2(
                spm_iter,
                tmp_2.create(|dst| {
                    ffi::map_end_3(dst, spm);
                }),
            )
        } {
            return 0i32;
        }
        let list: Ptr = ffi::script_param_get_string(
            ffi::rb_tree_const_iterator_get_2(spm_iter).add(PAIR_SECOND_4),
        );
        events::field_count(crate::text::bytes(list))
    }
}

// Level::GetNumObjectives
pub(crate) unsafe extern "C" fn level_get_num_objectives(this: Ptr) -> i32 {
    unsafe { ffi::get_num_param_elements(this.add(LEVEL_SP), c_text(c"Objectives")) }
}

// Level::GetNumAchievements
pub(crate) unsafe extern "C" fn level_get_num_achievements(this: Ptr) -> i32 {
    unsafe { ffi::get_num_param_elements(this.add(LEVEL_SP), c_text(c"Achievements")) }
}

// GetParamElement
pub(crate) unsafe extern "C" fn get_param_element(sp: Ptr, name: Ptr, which: i32, str_value: Ptr) {
    unsafe {
        if which >= 0i32 {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let list: Ptr = ffi::script_params_get_string_val(
                sp,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, name);
                }),
            );
            if let Some((offset, len)) = events::field(crate::text::bytes(list), which) {
                ffi::basic_string_assign_3(str_value, list, offset, len);
                return;
            }
        }
        ffi::fatal_error(
            c_text(c"Error"),
            c_text(c"There is no \x22%s\x22 id: %d"),
            name,
            which,
        );
    }
}

// Level::GetObjective
pub(crate) unsafe extern "C" fn level_get_objective(output: Ptr, this: Ptr, which: i32) -> Ptr {
    unsafe {
        let str_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let str_value = str_value_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        ffi::get_param_element(this.add(LEVEL_SP), c_text(c"Objectives"), which, str_value);
        ffi::init_basic_string_4(output, str_value);
        output
    }
}

// Level::GetAchievement
pub(crate) unsafe extern "C" fn level_get_achievement(output: Ptr, this: Ptr, which: i32) -> Ptr {
    unsafe {
        let str_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let str_value = str_value_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        ffi::get_param_element(
            this.add(LEVEL_SP),
            c_text(c"Achievements"),
            which,
            str_value,
        );
        ffi::init_basic_string_4(output, str_value);
        output
    }
}

// Level::SetLevelSpecificScript

// Set's the script for this level (no path)
pub(crate) unsafe extern "C" fn level_set_level_specific_script(this: Ptr, script_name: Ptr) {
    unsafe {
        *this.add(LEVEL_META_DATA_DIRTY).cast::<bool>() = true;
        ffi::basic_string_assign_2(this.add(LEVEL_LEVEL_SPECIFIC_SCRIPT), script_name);
    }
}

// Level::SetPCScript
pub(crate) unsafe extern "C" fn level_set_pc_script(this: Ptr, script_name: Ptr) {
    unsafe {
        *this.add(LEVEL_META_DATA_DIRTY).cast::<bool>() = true;
        ffi::basic_string_assign_2(this.add(LEVEL_PC_SCRIPT), script_name);
    }
}

// Level::SetNPCScript
pub(crate) unsafe extern "C" fn level_set_npc_script(this: Ptr, script_name: Ptr) {
    unsafe {
        *this.add(LEVEL_META_DATA_DIRTY).cast::<bool>() = true;
        ffi::basic_string_assign_2(this.add(LEVEL_NPC_SCRIPT), script_name);
    }
}

// Level::ClearNPCScript
pub(crate) unsafe extern "C" fn level_clear_npc_script(this: Ptr) {
    unsafe {
        *this.add(LEVEL_META_DATA_DIRTY).cast::<bool>() = true;
        ffi::basic_string_assign(this.add(LEVEL_NPC_SCRIPT), c_text(c""));
    }
}

// Level::ClearPCScript
pub(crate) unsafe extern "C" fn level_clear_pc_script(this: Ptr) {
    unsafe {
        *this.add(LEVEL_META_DATA_DIRTY).cast::<bool>() = true;
        ffi::basic_string_assign(this.add(LEVEL_PC_SCRIPT), c_text(c""));
    }
}

// Level::GetLevelSpecificScript
pub(crate) unsafe extern "C" fn level_get_level_specific_script(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, this.add(LEVEL_LEVEL_SPECIFIC_SCRIPT));
        output
    }
}

// Level::GetPCScript
pub(crate) unsafe extern "C" fn level_get_pc_script(output: Ptr, this: Ptr, object: Ptr) -> Ptr {
    unsafe {
        if !object.is_null() {
            if !(view::characters(ffi::movement_object_get_pc_object_script(object)).is_empty()) {
                ffi::init_basic_string_2(output, ffi::movement_object_get_pc_object_script(object));
                output
            } else {
                if !(view::characters(this.add(LEVEL_PC_SCRIPT)).is_empty()) {
                    ffi::init_basic_string_2(output, this.add(LEVEL_PC_SCRIPT));
                    output
                } else {
                    ffi::init_basic_string(output, c_text(c"playercontrol.as"));
                    output
                }
            }
        } else {
            (if view::characters(this.add(LEVEL_PC_SCRIPT)).is_empty() {
                ffi::init_basic_string(output, crate::c_text(crate::globals::DEFAULT_PLAYER_SCRIPT))
            } else {
                ffi::init_basic_string_2(output, this.add(LEVEL_PC_SCRIPT))
            });
            output
        }
    }
}

// Level::GetNPCScript
pub(crate) unsafe extern "C" fn level_get_npc_script(output: Ptr, this: Ptr, object: Ptr) -> Ptr {
    unsafe {
        if !object.is_null() {
            if !(view::characters(ffi::movement_object_get_npc_object_script(object)).is_empty()) {
                ffi::init_basic_string_2(
                    output,
                    ffi::movement_object_get_npc_object_script(object),
                );
                output
            } else {
                if !(view::characters(this.add(LEVEL_NPC_SCRIPT)).is_empty()) {
                    ffi::init_basic_string_2(output, this.add(LEVEL_NPC_SCRIPT));
                    output
                } else {
                    if !(view::characters(ffi::movement_object_get_actor_script(object)).is_empty())
                    {
                        ffi::init_basic_string_2(
                            output,
                            ffi::movement_object_get_actor_script(object),
                        );
                        output
                    } else {
                        ffi::init_basic_string(output, c_text(c"enemycontrol.as"));
                        output
                    }
                }
            }
        } else {
            (if view::characters(this.add(LEVEL_NPC_SCRIPT)).is_empty() {
                ffi::init_basic_string(output, crate::c_text(crate::globals::DEFAULT_ENEMY_SCRIPT))
            } else {
                ffi::init_basic_string_2(output, this.add(LEVEL_NPC_SCRIPT))
            });
            output
        }
    }
}

// Level::CreateTextElement

// Return the id of an unused text element, or -1 if can't find one
pub(crate) unsafe extern "C" fn level_create_text_element(this: Ptr) -> i32 {
    unsafe {
        // Return first unused text element, and mark it as in use
        {
            let mut i: i32 = 0i32;
            while i < 40i32 {
                {
                    if !(*((array_element::<24>(this.add(LEVEL_TEXT_ELEMENTS), i as isize))
                        .add(TEXT_ELEMENT_IN_USE))
                    .cast::<bool>())
                    {
                        *((array_element::<24>(this.add(LEVEL_TEXT_ELEMENTS), i as isize))
                            .add(TEXT_ELEMENT_IN_USE))
                        .cast::<bool>() = true;
                        return i;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::fatal_error_2(
            c_text(c"Error"),
            c_text(c"Too many level text elements allocated"),
        );
        1i32.wrapping_neg()
    }
}

// Level::DeleteTextElement

// Free a text element so someone else can use it, and dispose of its resources
pub(crate) unsafe extern "C" fn level_delete_text_element(this: Ptr, which: i32) {
    unsafe {
        *((array_element::<24>(this.add(LEVEL_TEXT_ELEMENTS), which as isize))
            .add(TEXT_ELEMENT_IN_USE))
        .cast::<bool>() = false;
        ffi::text_canvas_texture_reset(
            (array_element::<24>(this.add(LEVEL_TEXT_ELEMENTS), which as isize))
                .add(TEXT_ELEMENT_TEXT_CANVAS_TEXTURE),
        );
    }
}

// Level::GetTextElement

// Get a pointer to a given text element canvas texture
pub(crate) unsafe extern "C" fn level_get_text_element(this: Ptr, which: i32) -> Ptr {
    unsafe {
        (array_element::<24>(this.add(LEVEL_TEXT_ELEMENTS), which as isize))
            .add(TEXT_ELEMENT_TEXT_CANVAS_TEXTURE)
    }
}

// (anonymous namespace)::GetLevelBoundaries
pub(crate) unsafe extern "C" fn anonymous_namespace_get_level_boundaries(level: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_get_int(
                ffi::level_script_params(level),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Level Boundaries"));
                }),
            ) == 1i32
        }
    }
}

// ASGetScriptParams
pub(crate) unsafe extern "C" fn as_get_script_params(level: Ptr) -> Ptr {
    unsafe { ffi::level_script_params(level) }
}

// ASHasVar
pub(crate) unsafe extern "C" fn as_has_var(level: Ptr, name: Ptr) -> bool {
    unsafe {
        let mut result_2: bool = false;
        if view::elements::<4280>(level.add(LEVEL_AS_CONTEXTS)).len() > (0i32 as u64) {
            result_2 = ffi::as_context_get_var_ptr(
                *((view::elements::<4280>(level.add(LEVEL_AS_CONTEXTS)).get(0i32 as u64))
                    .add(HOOKED_AS_CONTEXT_CTX))
                .cast::<Ptr>(),
                view::characters(name).first,
            ) != NULL;
        }
        result_2
    }
}

unsafe fn level_context(level: Ptr) -> Ptr {
    unsafe {
        let contexts = view::elements::<4280>(level.add(LEVEL_AS_CONTEXTS));
        if contexts.is_empty() {
            return NULL;
        }
        *contexts.get(0).add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>()
    }
}

pub(crate) unsafe extern "C" fn as_get_int_var(level: Ptr, name: Ptr) -> i32 {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(level_context(level), name)
            .int()
    }
}
pub(crate) unsafe extern "C" fn as_set_int_var(level: Ptr, name: Ptr, value: i32) {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(level_context(level), name)
            .set_int(value)
    }
}

pub(crate) unsafe extern "C" fn as_get_float_var(level: Ptr, name: Ptr) -> f32 {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(level_context(level), name)
            .float()
    }
}
pub(crate) unsafe extern "C" fn as_set_float_var(level: Ptr, name: Ptr, value: f32) {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(level_context(level), name)
            .set_float(value)
    }
}

pub(crate) unsafe extern "C" fn as_get_bool_var(level: Ptr, name: Ptr) -> bool {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(level_context(level), name)
            .boolean()
    }
}
pub(crate) unsafe extern "C" fn as_set_bool_var(level: Ptr, name: Ptr, value: bool) {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(level_context(level), name)
            .set_boolean(value)
    }
}

pub(crate) unsafe extern "C" fn as_get_array_int_var(level: Ptr, name: Ptr, index: i32) -> i32 {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(level_context(level), name)
            .array_int(index)
    }
}
pub(crate) unsafe extern "C" fn as_set_array_int_var(
    level: Ptr,
    name: Ptr,
    index: i32,
    value: i32,
) {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(level_context(level), name)
            .set_array_int(index, value)
    }
}

// ASWaitingForInput
pub(crate) unsafe extern "C" fn as_waiting_for_input(_level: Ptr) -> bool {
    unsafe {
        *ffi::engine_instance()
            .add(ENGINE_WAITING_FOR_INPUT)
            .cast::<bool>()
    }
}

// (anonymous namespace)::FindLevelHook
pub(crate) unsafe extern "C" fn anonymous_namespace_find_level_hook(level: Ptr, path: Ptr) -> Ptr {
    unsafe {
        {
            let range1: Ptr = level.add(LEVEL_AS_CONTEXTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let hook: Ptr = view::cursor(begin1);
                    {
                        if ffi::std_equal(
                            hook.add(HOOKED_AS_CONTEXT_CONTEXT_NAME),
                            c_text(c"mod_level_hook"),
                        ) && ffi::std_equal(
                            path,
                            ffi::path_get_original_path(hook.add(HOOKED_AS_CONTEXT_PATH)),
                        ) {
                            return hook;
                        }
                    }
                }
                view::advance_cursor(begin1, 4280);
            }
        }
        NULL
    }
}

// (anonymous namespace)::ASAdaptHookParameter
pub(crate) unsafe extern "C" fn anonymous_namespace_as_adapt_hook_parameter(
    level: Ptr,
    path: Ptr,
    key_value: Ptr,
) -> bool {
    unsafe {
        let target: Ptr = ffi::anonymous_namespace_find_level_hook(level, path);
        let active: Ptr = ffi::as_get_active_context();
        let mut provider: Ptr = if !active.is_null() {
            ffi::as_i_script_context_get_user_data(active)
        } else {
            NULL
        };
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (((target.is_null() || (*target.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>()).is_null())
                || provider.is_null())
                || (*target.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>() == provider))
                || !(ffi::as_context_has_function_2(
                    provider,
                    tmp.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"bool AdaptLevelHookFloat(int, const string &in, float &out)"),
                        );
                    }),
                ))
        } {
            return false;
        }
        // Only sibling level hooks have the same lifetime as the registration.
        {
            let range1: Ptr = level.add(LEVEL_AS_CONTEXTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let hook: Ptr = view::cursor(begin1);
                    {
                        if (*hook.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>() == provider)
                            && ffi::std_equal(
                                hook.add(HOOKED_AS_CONTEXT_CONTEXT_NAME),
                                c_text(c"mod_level_hook"),
                            )
                        {
                            let inserted_storage = std::pin::pin!(Storage::<16>::new(None));
                            let inserted = inserted_storage.create(|dst| {
                                ffi::map_emplace(
                                    dst,
                                    target.add(HOOKED_AS_CONTEXT_FLOAT_PARAM_ADAPTERS),
                                    key_value,
                                    (&raw mut provider).cast::<u8>(),
                                );
                            });
                            ffi::as_i_script_context_set_user_data(
                                *((*target.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>())
                                    .add(AS_CONTEXT_CTX))
                                .cast::<Ptr>(),
                                target.add(HOOKED_AS_CONTEXT_FLOAT_PARAM_ADAPTERS),
                                1u64,
                            );
                            return *((ffi::rb_tree_iterator_get(inserted.add(PAIR_FIRST_4)))
                                .add(PAIR_SECOND_5))
                            .cast::<Ptr>()
                                == provider;
                        }
                    }
                }
                view::advance_cursor(begin1, 4280);
            }
        }
        false
    }
}

// (anonymous namespace)::ASGetHookFloat
pub(crate) unsafe extern "C" fn anonymous_namespace_as_get_hook_float(
    level: Ptr,
    path: Ptr,
    name: Ptr,
    value: Ptr,
) -> bool {
    unsafe {
        let hook: Ptr = ffi::anonymous_namespace_find_level_hook(level, path);
        if hook.is_null() || (*hook.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>()).is_null() {
            return false;
        }
        let module: Ptr = ffi::as_module_get_internal_script_module(
            (*hook.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>()).add(AS_CONTEXT_MODULE),
        );
        if module.is_null() {
            return false;
        }
        let index: i32 = ffi::as_i_script_module_get_global_var_index_by_name(
            module,
            view::characters(name).first,
        );
        let mut type_value: i32 = 0i32;
        if ((index < 0i32)
            || (ffi::as_i_script_module_get_global_var(
                module,
                index as u32,
                NULL,
                NULL,
                (&raw mut type_value).cast::<u8>(),
            ) < 0i32))
            || (type_value != (AS_TYPEID_FLOAT as i32))
        {
            return false;
        }
        let address: Ptr = ffi::as_i_script_module_get_address_of_global_var(module, index as u32);
        if address.is_null() {
            return false;
        }
        *value.cast::<f32>() = *address.cast::<f32>();
        true
    }
}

// ReadLevelHookFloatParameter
pub(crate) unsafe extern "C" fn read_level_hook_float_parameter(
    params: Ptr,
    key_value: Ptr,
    result_2: Ptr,
) -> bool {
    unsafe {
        let active: Ptr = ffi::as_get_active_context();
        let providers: Ptr = if !active.is_null() {
            ffi::as_i_script_context_get_user_data_2(active, 1u64)
        } else {
            NULL
        };
        if providers.is_null() {
            return false;
        }
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::map_find_2(dst, providers, key_value);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_3(
                found,
                tmp.create(|dst| {
                    ffi::map_end_4(dst, providers);
                }),
            ) || ((ffi::as_i_script_context_get_state(
                *((*ffi::rb_tree_const_iterator_get_3(found)
                    .add(PAIR_SECOND_5)
                    .cast::<Ptr>())
                .add(AS_CONTEXT_CTX))
                .cast::<Ptr>(),
            ) as i32)
                == (AS_EXECUTION_ACTIVE as i32))
        } {
            return false;
        }
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            ffi::as_arglist_add(
                args,
                tmp_2.put(ffi::script_params_get_object_id(params) as i32),
            );
        }
        ffi::as_arglist_add_address(args, key_value);
        ffi::as_arglist_add_address(args, result_2);
        let mut handled: bool = false;
        let returned_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
        let returned = returned_storage.create(|dst| {
            ffi::init_as_arg(dst);
        });
        *returned.add(AS_ARG_TYPE).cast::<u32>() = AS_BOOL;
        *returned.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut handled).cast::<u8>();
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::as_context_call_script_function_4(
                *ffi::rb_tree_const_iterator_get_3(found)
                    .add(PAIR_SECOND_5)
                    .cast::<Ptr>(),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        c_text(c"bool AdaptLevelHookFloat(int, const string &in, float &out)"),
                    );
                }),
                args,
                returned,
                false,
            ) && handled
        }
    }
}

// Level::DefineLevelTypePublic
pub(crate) unsafe extern "C" fn level_define_level_type_public(as_context: Ptr) {
    unsafe {
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"Level"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"Level"),
            c_text(c"bool showing_results"),
            LEVEL_SHOWING_RESULTS as i32,
        );
        HostCall::ObjectFirst(director::hooks as *const ()).method(
            as_context,
            c"Level",
            c"void DirectorHooks(const JSONValue &in request, JSONValue &out replies)",
            Some(c"Collect responses from level hooks implementing void OnDirector(const JSONValue &in, JSONValue &out)."),
        );
        HostCall::ObjectFirst(crate::game::level::anonymous_namespace_as_adapt_hook_parameter as *const ()).method(
            as_context,
            c"Level",
            c"bool AdaptHookFloatParameter(const string &in path, const string &in key)",
            Some(c"Supply a runtime float to another level hook's HasParam/GetFloat reads through bool AdaptLevelHookFloat(int object_id, const string &in key, float &out value)."),
        );
        HostCall::ObjectFirst(
            crate::game::level::anonymous_namespace_as_get_hook_float as *const (),
        )
        .method(
            as_context,
            c"Level",
            c"bool GetHookFloat(const string &in path, const string &in name, float &out value)",
            Some(c"Read a declared float from a loaded level hook."),
        );
        HostCall::Method(crate::game::level::level_has_function as *const ()).method(
            as_context,
            c"Level",
            c"bool HasFunction(const string &in function_definition)",
            None,
        );
        HostCall::Method(crate::game::level::level_query_int_function as *const ()).method(
            as_context,
            c"Level",
            c"int QueryIntFunction(const string &in function)",
            None,
        );
        HostCall::Method(crate::game::level::level_get_num_objectives as *const ()).method(
            as_context,
            c"Level",
            c"int GetNumObjectives()",
            None,
        );
        HostCall::Method(crate::game::level::level_get_num_achievements as *const ()).method(
            as_context,
            c"Level",
            c"int GetNumAchievements()",
            None,
        );
        HostCall::Method(crate::game::level::level_get_objective as *const ()).method(
            as_context,
            c"Level",
            c"string GetObjective(int which)",
            None,
        );
        HostCall::Method(crate::game::level::level_get_achievement as *const ()).method(
            as_context,
            c"Level",
            c"string GetAchievement(int which)",
            None,
        );
        HostCall::Method(crate::game::level::level_message as *const ()).method(
            as_context,
            c"Level",
            c"void SendMessage(const string& in message)",
            None,
        );
        HostCall::Method(crate::game::level::level_execute as *const ()).method(
            as_context,
            c"Level",
            c"void Execute(string code)",
            None,
        );
        HostCall::Method(crate::game::level::level_get_path as *const ()).method(
            as_context,
            c"Level",
            c"const string& GetPath(const string& in key)",
            Some(c"Get path from paths xml file"),
        );
        HostCall::Method(crate::game::level::level_has_focus as *const ()).method(
            as_context,
            c"Level",
            c"bool HasFocus()",
            None,
        );
        HostCall::Method(crate::game::level::level_dialogue_camera_control as *const ()).method(
            as_context,
            c"Level",
            c"bool DialogueCameraControl()",
            None,
        );
        HostCall::ObjectFirst(
            crate::game::level::anonymous_namespace_get_level_boundaries as *const (),
        )
        .method(as_context, c"Level", c"bool LevelBoundaries()", None);
        HostCall::Method(crate::game::level::level_create_text_element as *const ()).method(
            as_context,
            c"Level",
            c"int CreateTextElement()",
            None,
        );
        HostCall::Method(crate::game::level::level_delete_text_element as *const ()).method(
            as_context,
            c"Level",
            c"void DeleteTextElement(int which)",
            None,
        );
        HostCall::Method(crate::game::level::level_get_text_element as *const ()).method(
            as_context,
            c"Level",
            c"TextCanvasTexture@ GetTextElement(int which)",
            None,
        );
        HostCall::Method(crate::game::level::level_get_colliding_objects as *const ()).method(
            as_context,
            c"Level",
            c"void GetCollidingObjects(int id, array<int> @array)",
            None,
        );
        HostCall::Method(crate::game::level::level_receive_level_events as *const ()).method(
            as_context,
            c"Level",
            c"void ReceiveLevelEvents(int id)",
            None,
        );
        HostCall::Method(crate::game::level::level_stop_receiving_level_events as *const ())
            .method(
                as_context,
                c"Level",
                c"void StopReceivingLevelEvents(int id)",
                None,
            );
        HostCall::ObjectFirst(crate::game::level::as_has_var as *const ()).method(
            as_context,
            c"Level",
            c"bool HasVar(const string &in name)",
            None,
        );
        HostCall::ObjectFirst(crate::game::level::as_get_int_var as *const ()).method(
            as_context,
            c"Level",
            c"int GetIntVar(const string &in name)",
            None,
        );
        HostCall::ObjectFirst(crate::game::level::as_get_array_int_var as *const ()).method(
            as_context,
            c"Level",
            c"int GetArrayIntVar(const string &in name, int index)",
            None,
        );
        HostCall::ObjectFirst(crate::game::level::as_get_float_var as *const ()).method(
            as_context,
            c"Level",
            c"float GetFloatVar(const string &in name)",
            None,
        );
        HostCall::ObjectFirst(crate::game::level::as_get_bool_var as *const ()).method(
            as_context,
            c"Level",
            c"bool GetBoolVar(const string &in name)",
            None,
        );
        HostCall::ObjectFirst(crate::game::level::as_set_int_var as *const ()).method(
            as_context,
            c"Level",
            c"void SetIntVar(const string &in name, int value)",
            None,
        );
        HostCall::ObjectFirst(crate::game::level::as_set_array_int_var as *const ()).method(
            as_context,
            c"Level",
            c"void SetArrayIntVar(const string &in name, int index, int value)",
            None,
        );
        HostCall::ObjectFirst(crate::game::level::as_set_float_var as *const ()).method(
            as_context,
            c"Level",
            c"void SetFloatVar(const string &in name, float value)",
            None,
        );
        HostCall::ObjectFirst(crate::game::level::as_set_bool_var as *const ()).method(
            as_context,
            c"Level",
            c"void SetBoolVar(const string &in name, bool value)",
            None,
        );
        HostCall::ObjectFirst(crate::game::level::as_waiting_for_input as *const ()).method(
            as_context,
            c"Level",
            c"bool WaitingForInput()",
            None,
        );
        HostCall::ObjectFirst(crate::game::level::as_get_script_params as *const ()).method(
            as_context,
            c"Level",
            c"ScriptParams@ GetScriptParams()",
            None,
        );
        ffi::as_context_docs_close_brace(as_context);
    }
}

// Level::GetCollidingObjects
pub(crate) unsafe extern "C" fn level_get_colliding_objects(this: Ptr, id: i32, array: Ptr) {
    unsafe {
        let contacts = crate::contacts::Overlaps::snapshot(this.add(LEVEL_OLD_COL_MAP));
        for mut other in contacts.neighbors(id) {
            ffi::c_script_array_insert_last(array, (&raw mut other).cast());
        }
    }
}

// Level::Draw
pub(crate) unsafe extern "C" fn level_draw(this: Ptr) {
    unsafe {
        let _p974 = crate::graphics::frame_timers::gpu_zone(c"Level::Draw");
        {
            let range1: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let as_context: Ptr = view::cursor(begin1);
                    {
                        ffi::as_context_call_script_function(
                            *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(DRAW_GUI)
                                .cast::<i32>(),
                        );
                    }
                }
                view::advance_cursor(begin1, 4280);
            }
        }
        ffi::hud_images_draw(this.add(LEVEL_HUD_IMAGES));
        {
            let range1_2: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let as_context_2: Ptr = view::cursor(begin1_2);
                    {
                        ffi::as_context_call_script_function(
                            *as_context_2.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                            *as_context_2
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(DRAW_GUI2)
                                .cast::<i32>(),
                        );
                    }
                }
                view::advance_cursor(begin1_2, 4280);
            }
        }
        ffi::hud_images_draw(this.add(LEVEL_HUD_IMAGES));
        {
            let range1_3: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let as_context_3: Ptr = view::cursor(begin1_3);
                    {
                        ffi::as_context_call_script_function(
                            *as_context_3.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                            *as_context_3
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(DRAW_GUI3)
                                .cast::<i32>(),
                        );
                    }
                }
                view::advance_cursor(begin1_3, 4280);
            }
        }
        ffi::hud_images_draw(this.add(LEVEL_HUD_IMAGES));
    }
}

// Level::SetFromLevelInfo
pub(crate) unsafe extern "C" fn level_set_from_level_info(this: Ptr, li: Ptr) {
    unsafe {
        ffi::basic_string_assign_2(
            this.add(LEVEL_LEVEL_SPECIFIC_SCRIPT),
            li.add(LEVEL_INFO_SCRIPT),
        );
        ffi::basic_string_assign_2(this.add(LEVEL_PC_SCRIPT), li.add(LEVEL_INFO_PC_SCRIPT));
        ffi::basic_string_assign_2(this.add(LEVEL_NPC_SCRIPT), li.add(LEVEL_INFO_NPC_SCRIPT));
        ffi::map_clear_3(this.add(LEVEL_LEVEL_SCRIPT_PATHS));
        {
            let range1: Ptr = li.add(LEVEL_INFO_SCRIPT_PATHS);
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
                    let script_path: Ptr = view::cursor(begin1);
                    {
                        ffi::basic_string_assign_2(
                            ffi::map_at_3(
                                this.add(LEVEL_LEVEL_SCRIPT_PATHS),
                                script_path.add(PAIR_FIRST_5),
                            ),
                            script_path.add(PAIR_SECOND_6),
                        );
                    }
                }
                view::advance_cursor(begin1, 64);
            }
        }
        ffi::vector_assign(
            this.add(LEVEL_RECENTLY_CREATED_ITEMS),
            li.add(LEVEL_INFO_RECENTLY_CREATED_ITEMS),
        );
        ffi::nav_mesh_parameters_assign(
            this.add(LEVEL_NAV_MESH_PARAMETERS),
            li.add(LEVEL_INFO_NAV_MESH_PARAMETERS),
        );
        ffi::loading_screen_assign(
            this.add(LEVEL_LOADING_SCREEN),
            li.add(LEVEL_INFO_LOADING_SCREEN),
        );
    }
}

// Level::HasFocus
pub(crate) unsafe extern "C" fn level_has_focus(this: Ptr) -> bool {
    unsafe {
        ffi::engine_has_player_menus(ffi::engine_instance()) || ffi::level_has_script_focus(this)
    }
}

// Level::HasScriptFocus
pub(crate) unsafe extern "C" fn level_has_script_focus(this: Ptr) -> bool {
    unsafe {
        // A focus hook may request mouse capture itself. Keep capture with the UI
        // until the outer query returns the hook's answer.
        if *this.add(LEVEL_CHECKING_SCRIPT_FOCUS).cast::<bool>() {
            return true;
        }
        *this.add(LEVEL_CHECKING_SCRIPT_FOCUS).cast::<bool>() = true;
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        let mut has_focus: bool = false;
        let return_arg_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
        let return_arg = return_arg_storage.create(|dst| {
            ffi::init_as_arg(dst);
        });
        *return_arg.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut has_focus).cast::<u8>();
        *return_arg.add(AS_ARG_TYPE).cast::<u32>() = AS_BOOL;
        {
            let range1: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).last);
            });
            'cycle_1: while view::cursor(begin1) != view::cursor(end1) {
                {
                    let as_context: Ptr = view::cursor(begin1);
                    {
                        ffi::as_context_call_script_function_5(
                            *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(HAS_FOCUS)
                                .cast::<i32>(),
                            args,
                            return_arg,
                        );
                        if has_focus {
                            break 'cycle_1;
                        }
                    }
                }
                view::advance_cursor(begin1, 4280);
            }
        }
        *this.add(LEVEL_CHECKING_SCRIPT_FOCUS).cast::<bool>() = false;
        has_focus
    }
}

// Level::DialogueCameraControl
pub(crate) unsafe extern "C" fn level_dialogue_camera_control(this: Ptr) -> bool {
    unsafe {
        let mut dialogue_control: bool = false;
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        let return_arg_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
        let return_arg = return_arg_storage.create(|dst| {
            ffi::init_as_arg(dst);
        });
        *return_arg.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut dialogue_control).cast::<u8>();
        *return_arg.add(AS_ARG_TYPE).cast::<u32>() = AS_BOOL;
        {
            let range1: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let as_context: Ptr = view::cursor(begin1);
                    {
                        ffi::as_context_call_script_function_5(
                            *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(DIALOGUE_CAMERA_CONTROL)
                                .cast::<i32>(),
                            args,
                            return_arg,
                        );
                        if dialogue_control {
                            return true;
                        }
                    }
                }
                view::advance_cursor(begin1, 4280);
            }
        }
        false
    }
}

// Level::script_params
pub(crate) unsafe extern "C" fn level_script_params(this: Ptr) -> Ptr {
    unsafe { this.add(LEVEL_SP) }
}

// Level::SetScriptParams
pub(crate) unsafe extern "C" fn level_set_script_params(this: Ptr, spm: Ptr) {
    unsafe {
        ffi::script_params_set_parameter_map(this.add(LEVEL_SP), spm);
    }
}

// Level::GetPath
pub(crate) unsafe extern "C" fn level_get_path(this: Ptr, key_value: Ptr) -> Ptr {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find_3(dst, this.add(LEVEL_LEVEL_SCRIPT_PATHS), key_value);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_4(
                iter,
                tmp.create(|dst| {
                    ffi::map_end_5(dst, this.add(LEVEL_LEVEL_SCRIPT_PATHS));
                }),
            )
        } {
            ffi::fatal_error_3(
                c_text(c"Error"),
                c_text(c"No path found with key: %s"),
                view::characters(key_value).first,
            );
        }
        ffi::rb_tree_const_iterator_get_4(iter).add(PAIR_SECOND_7)
    }
}

// Level::SaveHistoryState
pub(crate) unsafe extern "C" fn level_save_history_state(this: Ptr, chunks: Ptr, state_id: i32) {
    unsafe {
        let saved_chunk_storage = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_saved_chunk)));
        let saved_chunk = saved_chunk_storage.create(|dst| {
            ffi::init_saved_chunk(dst);
        });
        *saved_chunk.add(SAVED_CHUNK_OBJ_ID).cast::<i32>() = 0i32;
        *saved_chunk.add(SAVED_CHUNK_TYPE).cast::<u32>() = LEVEL;
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        ffi::as_arglist_add_address(args, saved_chunk);
        {
            let range1: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let as_context: Ptr = view::cursor(begin1);
                    {
                        ffi::as_context_call_script_function_2(
                            *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(SAVE_HISTORY_STATE)
                                .cast::<i32>(),
                            args,
                        );
                    }
                }
                view::advance_cursor(begin1, 4280);
            }
        }
        ffi::add_chunk_to_history(chunks, state_id, saved_chunk);
    }
}

// Level::ReadChunk
pub(crate) unsafe extern "C" fn level_read_chunk(this: Ptr, the_chunk: Ptr) {
    unsafe {
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        ffi::as_arglist_add_address(args, the_chunk);
        {
            let range1: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let as_context: Ptr = view::cursor(begin1);
                    {
                        ffi::as_context_call_script_function_2(
                            *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(READ_CHUNK)
                                .cast::<i32>(),
                            args,
                        );
                    }
                }
                view::advance_cursor(begin1, 4280);
            }
        }
    }
}

// Level::isMetaDataDirty
pub(crate) unsafe extern "C" fn level_is_meta_data_dirty(this: Ptr) -> bool {
    unsafe {
        if *this.add(LEVEL_META_DATA_DIRTY).cast::<bool>() {
            return true;
        }
        {
            let range1: Ptr = (*this.add(LEVEL_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                    let object: Ptr = view::cursor(begin1);
                    {
                        if (ffi::object_get_type(*object.cast::<Ptr>()) as i32)
                            == (PLACEHOLDER_OBJECT as i32)
                        {
                            let obj: Ptr = *object.cast::<Ptr>();
                            if {
                                let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_params_has_param(
                                    ffi::object_get_script_params(obj),
                                    tmp.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Dialogue"));
                                    }),
                                )
                            } {
                                if *obj.add(PLACEHOLDER_OBJECT_UNSAVED_CHANGES).cast::<bool>() {
                                    return true;
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        false
    }
}

// Level::setMetaDataClean
pub(crate) unsafe extern "C" fn level_set_meta_data_clean(this: Ptr) {
    unsafe {
        *this.add(LEVEL_META_DATA_DIRTY).cast::<bool>() = false;
        {
            let range1: Ptr = (*this.add(LEVEL_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                    let object: Ptr = view::cursor(begin1);
                    {
                        if (ffi::object_get_type(*object.cast::<Ptr>()) as i32)
                            == (PLACEHOLDER_OBJECT as i32)
                        {
                            *((*object.cast::<Ptr>()).add(PLACEHOLDER_OBJECT_UNSAVED_CHANGES))
                                .cast::<bool>() = false;
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// Level::setMetaDataDirty
pub(crate) unsafe extern "C" fn level_set_meta_data_dirty(this: Ptr) {
    unsafe {
        *this.add(LEVEL_META_DATA_DIRTY).cast::<bool>() = true;
    }
}

// Level::ReceiveLevelEvents
pub(crate) unsafe extern "C" fn level_receive_level_events(this: Ptr, mut id: i32) {
    unsafe {
        ffi::vector_push_back_2(
            this.add(LEVEL_LEVEL_EVENT_RECEIVERS),
            (&raw mut id).cast::<u8>(),
        );
    }
}

// Level::StopReceivingLevelEvents
pub(crate) unsafe extern "C" fn level_stop_receiving_level_events(this: Ptr, id: i32) {
    unsafe {
        let receivers = this.add(LEVEL_LEVEL_EVENT_RECEIVERS);
        let len = events::remove_receivers(view::elements::<4>(receivers).write_slice::<i32>(), id);
        ffi::vector_resize(receivers, len as u64);
    }
}

// Level::WindowResized
pub(crate) unsafe extern "C" fn level_window_resized(
    this: Ptr,
    mut value: crate::view::WindowSize,
) {
    let value = (&raw mut value).cast::<u8>();
    unsafe {
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        ffi::as_arglist_add(args, ffi::ivec2_at(value, 0i32));
        ffi::as_arglist_add(args, ffi::ivec2_at(value, 1i32));
        {
            let range1: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let as_context: Ptr = view::cursor(begin1);
                    {
                        ffi::as_context_call_script_function_2(
                            *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(SET_WINDOW_DIMENSIONS)
                                .cast::<i32>(),
                            args,
                        );
                    }
                }
                view::advance_cursor(begin1, 4280);
            }
        }
    }
}

// Level::PushSpawnerItemRecent
pub(crate) unsafe extern "C" fn level_push_spawner_item_recent(this: Ptr, item: Ptr) {
    unsafe {
        let spawner_it_storage = std::pin::pin!(Storage::<8>::new(None));
        let spawner_it = spawner_it_storage.create(|dst| {
            view::set_pointer(
                dst,
                view::elements::<128>(this.add(LEVEL_RECENTLY_CREATED_ITEMS)).first,
            );
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(spawner_it)
                != view::cursor(tmp.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<128>(this.add(LEVEL_RECENTLY_CREATED_ITEMS)).last,
                    );
                }))
        } {
            if crate::view::records::editor::same_spawner(view::cursor(spawner_it), item) {
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_3.create(|dst| {
                        ffi::vector_erase(
                            dst,
                            this.add(LEVEL_RECENTLY_CREATED_ITEMS),
                            tmp_2.create(|dst| {
                                ffi::init_normal_iterator(dst, spawner_it);
                            }),
                        );
                    });
                }
                {
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::normal_iterator_assign(
                        spawner_it,
                        tmp_4.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<128>(this.add(LEVEL_RECENTLY_CREATED_ITEMS)).first,
                            );
                        }),
                    );
                }
            } else {
                view::advance_cursor(spawner_it, 128);
            }
        }
        ffi::vector_push_back_3(this.add(LEVEL_RECENTLY_CREATED_ITEMS), item);
    }
}

// Level::GetRecentlyCreatedItems
pub(crate) unsafe extern "C" fn level_get_recently_created_items(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_vector(output, this.add(LEVEL_RECENTLY_CREATED_ITEMS));
        output
    }
}

// Level::IncomingTCPData
pub(crate) unsafe extern "C" fn level_incoming_tcp_data(
    this: Ptr,
    mut socket: u32,
    data: Ptr,
    len: u64,
) {
    unsafe {
        {
            let range1: Ptr = this.add(LEVEL_AS_CONTEXTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4280>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let as_context: Ptr = view::cursor(begin1);
                    {
                        let engine: Ptr = ffi::as_context_get_engine(
                            *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                        );
                        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_decl(
                            engine,
                            c_text(c"array<uint8>"),
                        );
                        let array: Ptr = ffi::c_script_array_create(array_type);
                        ffi::c_script_array_reserve(array, len as u32);
                        {
                            let mut i: u32 = 0i32 as u32;
                            while (i as u64) < len {
                                {
                                    ffi::c_script_array_insert_last(
                                        array,
                                        array_element::<1>(data, i as isize),
                                    );
                                }
                                i = i.wrapping_add(1u32);
                            }
                        }
                        let args_storage =
                            std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
                        let args = args_storage.create(|dst| {
                            ffi::init_as_arglist(dst);
                        });
                        ffi::as_arglist_add_2(args, (&raw mut socket).cast::<u8>());
                        ffi::as_arglist_add_address(args, array);
                        ffi::as_context_call_script_function_5(
                            *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                            *as_context
                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                .add(INCOMING_TCP_DATA)
                                .cast::<i32>(),
                            args,
                            NULL,
                        );
                        ffi::c_script_array_release(array);
                    }
                }
                view::advance_cursor(begin1, 4280);
            }
        }
    }
}
