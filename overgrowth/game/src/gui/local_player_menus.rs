//! GUI/local_player_menus from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/local_player_menus.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view, zero_bytes};

const LOCAL_PLAYER_MENUS_ENGINE: usize = 0;
const ENGINE_NUM_AVATARS: usize = 20568;
const PLAYER_STATE_LOCAL_INDEX: usize = 8;
const PLAYER_STATE_SCREEN: usize = 16;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const MOVEMENT_OBJECT_CONTROLLED: usize = 792;
const MOVEMENT_OBJECT_CONTROLLER_ID: usize = 1208;
const MOVEMENT_OBJECT_CAMERA_ID: usize = 1212;
const CONTEXT_INPUT_ID: usize = 0;
const CONTEXT_LOCAL_INDEX: usize = 4;
const RECT_LEFT: usize = 0;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const CONTEXT_X: usize = 8;
const RECT_BOTTOM: usize = 4;
const CONTEXT_Y: usize = 12;
const RECT_RIGHT: usize = 8;
const CONTEXT_WIDTH: usize = 16;
const RECT_TOP: usize = 12;
const CONTEXT_HEIGHT: usize = 20;
const CONTEXT_MOUSE_ENABLED: usize = 24;
const LOCAL_PLAYER_MENUS_MENUS: usize = 8;
const PAIR_SECOND: usize = 8;
const MENU_UI: usize = 16;
const LOCAL_PLAYER_MENUS_PENDING: usize = 56;
const MENU_MANAGER: usize = 0;
const MENU_LOCAL_INDEX: usize = 8;
const MENU_SHORTCUT_PAUSE: usize = 24;
const AS_DATA_SCENEGRAPH: usize = 0;
const ENGINE_GUI: usize = 320;
const AS_DATA_GUI: usize = 8;
const LOCAL_PLAYER_MENUS_LAST_PAUSE: usize = 80;
const LOCAL_PLAYER_MENUS_RESUME_CHECKS: usize = 88;
const LOCAL_PLAYER_MENUS_NEXT_RESUME_CHECK_MS: usize = 136;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_2: usize = 8;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_3: usize = 8;
const ENGINE_PAUSED: usize = 47;
const ENGINE_USER_PAUSED: usize = 48;
const SCENE_GRAPH_LEVEL: usize = 40;
const ENGINE_MENU_PAUSED: usize = 81;
const ENGINE_WAITING_FOR_INPUT: usize = 6648;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const PAIR_FIRST_3: usize = 0;
const PLAYER_INPUT_ENABLED: usize = 0;
const PLAYER_INPUT_REMOTE_CONTROLLED: usize = 1;
const OBJECT_ENABLED: usize = 45;
const MOVEMENT_OBJECT_VISIBLE: usize = 1216;
const MOVEMENT_OBJECT_STATIC_CHAR: usize = 795;
const MOVEMENT_OBJECT_AS_CONTEXT: usize = 1056;
const RIGGED_OBJECT_ANIMATED: usize = 5896;
const RIGGED_OBJECT_ANIM_CLIENT: usize = 3104;
const AS_CONTEXT_CTX: usize = 32;
const MOVEMENT_OBJECT_NETWORK_PROXY: usize = 1584;
const MOVEMENT_OBJECT_REMOTE: usize = 793;
const MOVEMENT_OBJECT_UPDATE_SCRIPT_PERIOD: usize = 1204;
const MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER: usize = 1200;
const ENGINE_CURRENT_MENU_PLAYER: usize = 88;
const SCRIPTABLE_UI_AS_CONTEXT: usize = 88;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const K_IN_GAME: u32 = 0u32;
const WARNING: u32 = 8u32;
const AS_EXECUTION_SUSPENDED: u32 = 1u32;
const AS_EXECUTION_ACTIVE: u32 = 6u32;
const INFO: u32 = 4u32;

// LocalPlayerMenus::~LocalPlayerMenus
#[unsafe(export_name = "_ZN16LocalPlayerMenusD1Ev")]
pub(crate) unsafe extern "C" fn destroy_local_player_menus_local_player_menus(this: Ptr) {
    unsafe {
        ffi::local_player_menus_clear(this);
        use view::nodes::{Field, Int, Menu, Ordered, Word};
        Ordered::<Int, Word>::release(this.add(LOCAL_PLAYER_MENUS_RESUME_CHECKS));
        crate::sdk::NAMED.free(this.add(LOCAL_PLAYER_MENUS_PENDING));
        Ordered::<Int, Menu>::release(this.add(LOCAL_PLAYER_MENUS_MENUS));
    }
}

// LocalPlayerMenus::ContextFor
pub(crate) unsafe extern "C" fn local_player_menus_context_for(
    output: Ptr,
    this: Ptr,
    local_index: u32,
) -> Ptr {
    unsafe {
        let input: Ptr = ffi::input_instance();
        let graphics: Ptr = ffi::graphics_instance();
        let mut camera_id: i32 = local_index as i32;
        let mut count: i32 = {
            crate::math::scalar::maximum::<i32>(
                crate::math::scalar::maximum::<i32>(
                    1i32,
                    ((*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>()).add(ENGINE_NUM_AVATARS))
                        .cast::<i32>()
                        .read(),
                ),
                ffi::input_get_num_local_players(input) as i32,
            )
        };
        if ffi::online_is_active(ffi::online_instance()) {
            {
                count = crate::math::scalar::maximum::<u32>(
                    1u32,
                    ffi::online_local_lobby_player_count(ffi::online_instance()),
                ) as i32;
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let range2: Ptr = tmp_5.create(|dst| {
                    ffi::online_get_local_player_states(dst, ffi::online_instance());
                });
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let player: Ptr = view::cursor(begin2);
                        {
                            if *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() == local_index {
                                {
                                    camera_id = crate::math::scalar::maximum::<i32>(
                                        0i32,
                                        (*player.add(PLAYER_STATE_SCREEN).cast::<i32>())
                                            .wrapping_sub(1i32),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
        } else {
            if ffi::engine_get_scene_graph(*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>())
                != NULL
            {
                {
                    let range3: Ptr = (ffi::engine_get_scene_graph(
                        *this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>(),
                    ))
                    .add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3).last);
                    });
                    'cycle_2: while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let object: Ptr = *view::cursor(begin3).cast::<Ptr>();
                            {
                                let actor: Ptr = object;
                                if *actor.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>()
                                    && (*actor.add(MOVEMENT_OBJECT_CONTROLLER_ID).cast::<i32>()
                                        == ffi::input_get_local_player_input_id(input, local_index))
                                {
                                    camera_id = *actor.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>();
                                    break 'cycle_2;
                                }
                            }
                        }
                        view::advance_cursor(begin3, 8);
                    }
                }
            }
        }
        if !(ffi::engine_get_split_screen(*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>())) {
            camera_id = 0i32;
            count = 1i32;
        }
        let rect_storage = std::pin::pin!(Storage::<16>::new(None));
        let rect = rect_storage.create(|dst| {
            ffi::local_viewports_for_player(dst, camera_id, count);
        });
        let result_2_storage = std::pin::pin!(Storage::<28>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_context(dst);
        });
        *result_2.add(CONTEXT_INPUT_ID).cast::<i32>() =
            ffi::input_get_local_player_input_id(input, local_index);
        *result_2.add(CONTEXT_LOCAL_INDEX).cast::<i32>() = local_index as i32;
        *result_2.add(CONTEXT_X).cast::<i32>() = (*rect.add(RECT_LEFT).cast::<f32>()
            * (*graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32))
            as i32;
        *result_2.add(CONTEXT_Y).cast::<i32>() = (*rect.add(RECT_BOTTOM).cast::<f32>()
            * (*graphics
                .add(GRAPHICS_WINDOW_DIMS)
                .wrapping_add(4)
                .cast::<i32>() as f32)) as i32;
        *result_2.add(CONTEXT_WIDTH).cast::<i32>() = ((*rect.add(RECT_RIGHT).cast::<f32>()
            * (*graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32))
            as i32)
            .wrapping_sub(*result_2.add(CONTEXT_X).cast::<i32>());
        *result_2.add(CONTEXT_HEIGHT).cast::<i32>() = ((*rect.add(RECT_TOP).cast::<f32>()
            * (*graphics
                .add(GRAPHICS_WINDOW_DIMS)
                .wrapping_add(4)
                .cast::<i32>() as f32))
            as i32)
            .wrapping_sub(*result_2.add(CONTEXT_Y).cast::<i32>());
        *result_2.add(CONTEXT_MOUSE_ENABLED).cast::<bool>() =
            ffi::input_local_keyboard_player_index(input) == (local_index as i32);
        copy_bytes(result_2, output, 28);
        output
    }
}

// LocalPlayerMenus::Toggle
pub(crate) unsafe extern "C" fn local_player_menus_toggle(
    this: Ptr,
    input_id: i32,
    pause_with_menu: bool,
) -> bool {
    unsafe {
        let input: Ptr = ffi::input_instance();
        let logical: i32 = ffi::input_local_player_index_for_input_id(input, input_id);
        if (logical < 0i32)
            || !(ffi::engine_is_level_loaded(*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>()))
        {
            return false;
        }
        let existing_storage = std::pin::pin!(Storage::<8>::new(None));
        let existing = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            existing_storage.create(|dst| {
                ffi::map_find(
                    dst,
                    this.add(LOCAL_PLAYER_MENUS_MENUS),
                    tmp.put(logical as u32),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                existing,
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(LOCAL_PLAYER_MENUS_MENUS));
                }),
            )
        } {
            let mut close: bool = false;
            {
                let scope_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_scope)));
                let _scope = {
                    let tmp_3 = std::pin::pin!(Storage::<28>::new(None));
                    scope_storage.create(|dst| {
                        ffi::init_scope(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::local_player_menus_context_for(dst, this, logical as u32);
                            }),
                        );
                    })
                };
                close = ffi::scriptable_ui_can_go_back(ffi::unique_ptr_get_2(
                    (ffi::unique_ptr_get(ffi::rb_tree_iterator_get(existing).add(PAIR_SECOND)))
                        .add(MENU_UI),
                ));
            }
            if close {
                {
                    let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::vector_emplace_back(
                        this.add(LOCAL_PLAYER_MENUS_PENDING),
                        tmp_4.put(logical as u32),
                        c_text(c"close"),
                    );
                }
            }
            ffi::local_player_menus_apply_commands(this);
            return true;
        }
        // A missing custom menu can still use the level's original pause UI.
        let script_storage = std::pin::pin!(Storage::<4108>::new(None));
        let script = script_storage.create(|dst| {
            ffi::find_file_path(
                dst,
                c_text(c"Data/Scripts/local_player_menu.as"),
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                false,
            );
        });
        if !ffi::path_is_valid(script) {
            return false;
        }
        let menu_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_unique_ptr)));
        let menu = menu_storage.create(|dst| {
            ffi::init_unique_ptr_2(dst, {
                let allocation = ffi::allocate_local_player_menus_menu();
                {
                    zero_bytes(allocation, 32);
                    *allocation.add(MENU_MANAGER).cast::<Ptr>() = this;
                    *allocation.add(MENU_LOCAL_INDEX).cast::<u32>() = logical as u32;
                    ffi::init_unique_ptr(allocation.add(MENU_UI), NULL);
                    *allocation.add(MENU_SHORTCUT_PAUSE).cast::<bool>() = false;
                };
                allocation
            });
        });
        ffi::unique_ptr_reset(
            ffi::unique_ptr_get(menu).add(MENU_UI),
            ffi::new_scriptable_ui(
                ffi::unique_ptr_get_3(menu),
                crate::gui::local_player_menus::local_player_menus_callback as *const () as Ptr,
            ),
        );
        let context_storage = std::pin::pin!(Storage::<28>::new(None));
        let context = context_storage.create(|dst| {
            ffi::local_player_menus_context_for(
                dst,
                this,
                *ffi::unique_ptr_get(menu)
                    .add(MENU_LOCAL_INDEX)
                    .cast::<u32>(),
            );
        });
        if (*context.add(CONTEXT_WIDTH).cast::<i32>() <= 0i32)
            || (*context.add(CONTEXT_HEIGHT).cast::<i32>() <= 0i32)
        {
            return false;
        }
        let data_storage = std::pin::pin!(Storage::<16>::new(None));
        let data = data_storage.create(|dst| {
            ffi::init_as_data(dst);
        });
        *data.add(AS_DATA_SCENEGRAPH).cast::<Ptr>() =
            ffi::engine_get_scene_graph(*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>());
        *data.add(AS_DATA_GUI).cast::<Ptr>() =
            (*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>()).add(ENGINE_GUI);
        {
            let scope_2_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_scope)));
            let _scope_2 = scope_2_storage.create(|dst| {
                ffi::init_scope(dst, context);
            });
            ffi::scriptable_ui_initialize(
                ffi::unique_ptr_get_2(ffi::unique_ptr_get(menu).add(MENU_UI)),
                script,
                data,
                false,
                true,
            );
        }
        if !(ffi::scriptable_ui_is_initialized(ffi::unique_ptr_get_2(
            ffi::unique_ptr_get(menu).add(MENU_UI),
        ))) {
            let scope_3_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_scope)));
            let _scope_3 = scope_3_storage.create(|dst| {
                ffi::init_scope(dst, context);
            });
            ffi::unique_ptr_reset_2(ffi::unique_ptr_get(menu).add(MENU_UI));
            return false;
        }
        let mut local_index: u32 = *ffi::unique_ptr_get(menu)
            .add(MENU_LOCAL_INDEX)
            .cast::<u32>();
        if pause_with_menu {
            *ffi::unique_ptr_get(menu)
                .add(MENU_SHORTCUT_PAUSE)
                .cast::<bool>() =
                ffi::online_request_pause(ffi::online_instance(), local_index, true, true);
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
            tmp_5.create(|dst| {
                ffi::map_emplace(
                    dst,
                    this.add(LOCAL_PLAYER_MENUS_MENUS),
                    (&raw mut local_index).cast::<u8>(),
                    ffi::std_move(menu),
                );
            });
        }
        ffi::local_player_menus_refresh_pause(this);
        ffi::local_player_menus_resolve_cursor(this);
        true
    }
}

// LocalPlayerMenus::IsOpen
pub(crate) unsafe extern "C" fn local_player_menus_is_open(this: Ptr, input_id: i32) -> bool {
    unsafe {
        let local: i32 =
            ffi::input_local_player_index_for_input_id(ffi::input_instance(), input_id);
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            (local >= 0i32)
                && (ffi::map_count(this.add(LOCAL_PLAYER_MENUS_MENUS), tmp.put(local as u32))
                    != (0i32 as u64))
        }
    }
}

// LocalPlayerMenus::AnyOpen
pub(crate) unsafe extern "C" fn local_player_menus_any_open(this: Ptr) -> bool {
    unsafe { !(ffi::map_empty(this.add(LOCAL_PLAYER_MENUS_MENUS))) }
}

// LocalPlayerMenus::PausesWorld
pub(crate) unsafe extern "C" fn local_player_menus_pauses_world(this: Ptr) -> bool {
    unsafe {
        let online: Ptr = ffi::online_instance();
        (ffi::local_player_menus_any_open(this)
            && (!ffi::online_is_active(online)
                || (ffi::online_is_hosting(online)
                    && !ffi::online_has_multiple_lobby_humans(online))))
            && (ffi::input_get_num_local_players(ffi::input_instance()) <= (1i32 as u32))
    }
}

// LocalPlayerMenus::Callback
pub(crate) unsafe extern "C" fn local_player_menus_callback(instance: Ptr, message: Ptr) {
    unsafe {
        let menu: Ptr = instance;
        ffi::vector_emplace_back_2(
            (*menu.add(MENU_MANAGER).cast::<Ptr>()).add(LOCAL_PLAYER_MENUS_PENDING),
            menu.add(MENU_LOCAL_INDEX),
            message,
        );
    }
}

// LocalPlayerMenus::RefreshPause
pub(crate) unsafe extern "C" fn local_player_menus_refresh_pause(this: Ptr) {
    unsafe {
        let pause: bool = ffi::local_player_menus_pauses_world(this);
        if (pause as i32) != (*this.add(LOCAL_PLAYER_MENUS_LAST_PAUSE).cast::<bool>() as i32) {
            *this.add(LOCAL_PLAYER_MENUS_LAST_PAUSE).cast::<bool>() = pause;
            ffi::engine_commit_pause(*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>());
        }
    }
}

// LocalPlayerMenus::Close
pub(crate) unsafe extern "C" fn local_player_menus_close(this: Ptr, mut local_index: u32) {
    unsafe {
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::map_find(
                dst,
                this.add(LOCAL_PLAYER_MENUS_MENUS),
                (&raw mut local_index).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                found,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(LOCAL_PLAYER_MENUS_MENUS));
                }),
            )
        } {
            return;
        }
        {
            let scope_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_scope)));
            let _scope = {
                let tmp_2 = std::pin::pin!(Storage::<28>::new(None));
                scope_storage.create(|dst| {
                    ffi::init_scope(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::local_player_menus_context_for(dst, this, local_index);
                        }),
                    );
                })
            };
            ffi::unique_ptr_reset_2(
                (ffi::unique_ptr_get(ffi::rb_tree_iterator_get(found).add(PAIR_SECOND)))
                    .add(MENU_UI),
            );
        }
        if *((ffi::unique_ptr_get(ffi::rb_tree_iterator_get(found).add(PAIR_SECOND)))
            .add(MENU_SHORTCUT_PAUSE))
        .cast::<bool>()
        {
            ffi::online_request_pause(ffi::online_instance(), local_index, false, true);
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            tmp_4.create(|dst| {
                ffi::map_erase(
                    dst,
                    this.add(LOCAL_PLAYER_MENUS_MENUS),
                    tmp_3.create(|dst| {
                        copy_bytes(found, dst, 8);
                    }),
                );
            });
        }
        *(ffi::map_at(
            this.add(LOCAL_PLAYER_MENUS_RESUME_CHECKS),
            (&raw mut local_index).cast::<u8>(),
        ))
        .cast::<f64>() = 0.0f64;
        *this
            .add(LOCAL_PLAYER_MENUS_NEXT_RESUME_CHECK_MS)
            .cast::<f64>() = 0.0f64;
        ffi::local_player_menus_refresh_pause(this);
        ffi::local_player_menus_resolve_cursor(this);
    }
}

// LocalPlayerMenus::Clear
pub(crate) unsafe extern "C" fn local_player_menus_clear(this: Ptr) {
    unsafe {
        // Dispose scripts while their owning context and live level still exist.
        ffi::vector_clear(this.add(LOCAL_PLAYER_MENUS_PENDING));
        while !(ffi::map_empty(this.add(LOCAL_PLAYER_MENUS_MENUS))) {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::local_player_menus_close(
                    this,
                    *((ffi::rb_tree_iterator_get(tmp.create(|dst| {
                        ffi::map_begin(dst, this.add(LOCAL_PLAYER_MENUS_MENUS));
                    })))
                    .add(PAIR_FIRST))
                    .cast::<u32>(),
                );
            }
        }
        ffi::vector_clear(this.add(LOCAL_PLAYER_MENUS_PENDING));
        {
            let range1: Ptr = this.add(LOCAL_PLAYER_MENUS_RESUME_CHECKS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_2(dst, range1);
            });
            while ffi::std_different_2(begin1, end1) {
                {
                    let check: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        *check.add(PAIR_SECOND_2).cast::<f64>() = 0.0f64;
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        *this
            .add(LOCAL_PLAYER_MENUS_NEXT_RESUME_CHECK_MS)
            .cast::<f64>() = 0.0f64;
    }
}

// LocalPlayerMenus::ApplyCommands
pub(crate) unsafe extern "C" fn local_player_menus_apply_commands(this: Ptr) {
    unsafe {
        let commands_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let commands = commands_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_swap(commands, this.add(LOCAL_PLAYER_MENUS_PENDING));
        {
            let range1: Ptr = commands;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let command: Ptr = view::cursor(begin1);
                    {
                        let mut local: u32 = *command.add(PAIR_FIRST_2).cast::<u32>();
                        let action: Ptr = command.add(PAIR_SECOND_3);
                        if ffi::map_count(
                            this.add(LOCAL_PLAYER_MENUS_MENUS),
                            (&raw mut local).cast::<u8>(),
                        ) == (0i32 as u64)
                        {
                            break 'body_1;
                        }
                        let online: Ptr = ffi::online_instance();
                        let Some(seat) = crate::timeline::views::seat(local) else {
                            break 'body_1;
                        };
                        let player = ffi::online_lobby_player_id_for_local_index(online, seat);
                        let leader: bool = ffi::online_is_lobby_leader(online, player);
                        let host: bool = ffi::online_is_lobby_host(online, player);
                        if ffi::std_equal_2(action, c_text(c"close")) {
                            ffi::local_player_menus_close(this, local);
                        } else {
                            if ffi::std_equal_2(action, c_text(c"toggle_pause")) {
                                if ffi::online_is_active(online) {
                                    ffi::online_request_pause_2(
                                        online,
                                        local,
                                        !(*((*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>())
                                            .add(ENGINE_PAUSED))
                                        .cast::<bool>()),
                                    );
                                } else {
                                    if leader {
                                        *((*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>())
                                            .add(ENGINE_USER_PAUSED))
                                        .cast::<bool>() = !(*((*this
                                            .add(LOCAL_PLAYER_MENUS_ENGINE)
                                            .cast::<Ptr>())
                                        .add(ENGINE_PAUSED))
                                        .cast::<bool>());
                                        ffi::engine_commit_pause(
                                            *this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>(),
                                        );
                                    }
                                }
                            } else {
                                if (host && ffi::std_equal_2(action, c_text(c"end_game")))
                                    && ffi::online_is_hosting(online)
                                {
                                    if ffi::online_end_lobby_game(online, player) {
                                        ffi::local_player_menus_clear(this);
                                    }
                                } else {
                                    if leader && ffi::std_equal_2(action, c_text(c"main_menu")) {
                                        ffi::local_player_menus_clear(this);
                                        {
                                            let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::engine_scriptable_ui_callback(
                                                *this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>(),
                                                tmp.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(c"back_to_main_menu"),
                                                    );
                                                }),
                                            );
                                        }
                                    } else {
                                        if leader && ffi::std_equal_2(action, c_text(c"media_mode"))
                                        {
                                            ffi::graphics_set_media_mode(
                                                ffi::graphics_instance(),
                                                true,
                                            );
                                            ffi::local_player_menus_close(this, local);
                                        } else {
                                            if (host
                                                && ffi::std_equal_2(
                                                    action,
                                                    c_text(c"debug_kill_bots"),
                                                ))
                                                && !ffi::online_is_client(online)
                                            {
                                                if lich_timeline_menu(WorldAction::ClearBots as i32)
                                                {
                                                    ffi::local_player_menus_close(this, local);
                                                } else {
                                                    let engine = *this
                                                        .add(LOCAL_PLAYER_MENUS_ENGINE)
                                                        .cast::<Ptr>();
                                                    perform_world_action(
                                                        engine,
                                                        WorldAction::ClearBots,
                                                    );
                                                }
                                            } else {
                                                if (host
                                                    && ffi::std_equal_2(action, c_text(c"retry")))
                                                    && !ffi::online_is_client(online)
                                                {
                                                    ffi::local_player_menus_clear(this);
                                                    // Retry is the host starting a new attempt. Continue deliberately
                                                    // preserves an explicit world pause; Retry resumes the new one.
                                                    if crate::timeline::views::held() {
                                                        crate::timeline::views::pause(local, false);
                                                    } else if ffi::online_is_hosting(online) {
                                                        ffi::online_set_time_frozen(online, false);
                                                    }
                                                    *((*this
                                                        .add(LOCAL_PLAYER_MENUS_ENGINE)
                                                        .cast::<Ptr>())
                                                    .add(ENGINE_USER_PAUSED))
                                                    .cast::<bool>() = {
                                                        let place = (*this
                                                            .add(LOCAL_PLAYER_MENUS_ENGINE)
                                                            .cast::<Ptr>())
                                                        .add(ENGINE_MENU_PAUSED);
                                                        *place.cast::<bool>() = false;
                                                        *place.cast::<bool>()
                                                    };
                                                    ffi::engine_commit_pause(
                                                        *this
                                                            .add(LOCAL_PLAYER_MENUS_ENGINE)
                                                            .cast::<Ptr>(),
                                                    );
                                                    let engine = *this
                                                        .add(LOCAL_PLAYER_MENUS_ENGINE)
                                                        .cast::<Ptr>();
                                                    if !lich_timeline_menu(
                                                        WorldAction::Restart as i32,
                                                    ) {
                                                        perform_world_action(
                                                            engine,
                                                            WorldAction::Restart,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
    }
}

// LocalPlayerMenus::Update
pub(crate) unsafe extern "C" fn local_player_menus_update(this: Ptr) {
    unsafe {
        let gone_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let gone = gone_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        {
            let range1: Ptr = this.add(LOCAL_PLAYER_MENUS_MENUS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                'body_1: {
                    let menu: Ptr = ffi::rb_tree_iterator_star_2(begin1);
                    {
                        if *menu.add(PAIR_FIRST).cast::<u32>()
                            >= ffi::input_get_num_local_players(ffi::input_instance())
                        {
                            ffi::vector_push_back(gone, menu.add(PAIR_FIRST));
                            break 'body_1;
                        }
                        let scope_storage =
                            std::pin::pin!(Storage::<40>::new(Some(ffi::drop_scope)));
                        let _scope = {
                            let tmp = std::pin::pin!(Storage::<28>::new(None));
                            scope_storage.create(|dst| {
                                ffi::init_scope(
                                    dst,
                                    tmp.create(|dst| {
                                        ffi::local_player_menus_context_for(
                                            dst,
                                            this,
                                            *menu.add(PAIR_FIRST).cast::<u32>(),
                                        );
                                    }),
                                );
                            })
                        };
                        ffi::scriptable_ui_update(ffi::unique_ptr_get_2(
                            (ffi::unique_ptr_get(menu.add(PAIR_SECOND))).add(MENU_UI),
                        ));
                        if ffi::scriptable_ui_is_delete_scheduled(ffi::unique_ptr_get_2(
                            (ffi::unique_ptr_get(menu.add(PAIR_SECOND))).add(MENU_UI),
                        )) {
                            ffi::vector_emplace_back_3(
                                this.add(LOCAL_PLAYER_MENUS_PENDING),
                                menu.add(PAIR_FIRST),
                                c_text(c"close"),
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1);
            }
        }
        {
            let range1_2: Ptr = gone;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let local: u32 = *view::cursor(begin1_2).cast::<u32>();
                    {
                        ffi::local_player_menus_close(this, local);
                    }
                }
                view::advance_cursor(begin1_2, 4);
            }
        }
        ffi::local_player_menus_apply_commands(this);
        ffi::local_player_menus_refresh_pause(this);
        ffi::local_player_menus_resolve_cursor(this);
        ffi::local_player_menus_update_resume_checks(this);
    }
}

// LocalPlayerMenus::UpdateResumeChecks
pub(crate) unsafe extern "C" fn local_player_menus_update_resume_checks(this: Ptr) {
    unsafe {
        if ffi::map_empty_2(this.add(LOCAL_PLAYER_MENUS_RESUME_CHECKS)) {
            return;
        }
        let online: Ptr = ffi::online_instance();
        let scene: Ptr =
            ffi::engine_get_scene_graph(*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>());
        if ((((((((((!(ffi::engine_is_level_loaded(
            *this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>(),
        )) || *((*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>())
            .add(ENGINE_WAITING_FOR_INPUT))
        .cast::<bool>())
            || *((*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>()).add(ENGINE_PAUSED))
                .cast::<bool>())
            || scene.is_null())
            || (*scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null())
            || (*scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).is_null())
            || ((*((*scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE))
                .cast::<u32>() as i32)
                != (K_IN_GAME as i32)))
            || (ffi::online_is_active(online)
                && (((ffi::online_lobby_waiting(online) || ffi::online_lobby_build(online))
                    || ffi::online_build_session(online))
                    || ffi::online_time_frozen(online))))
            || ffi::online_coop_cutscene(online))
            || ffi::online_remote_cutscene_active(online))
            || ffi::level_dialogue_camera_control(*scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()))
            || ffi::level_has_script_focus(*scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
        {
            {
                let range2: Ptr = this.add(LOCAL_PLAYER_MENUS_RESUME_CHECKS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end_2(dst, range2);
                });
                while ffi::std_different_2(begin2, end2) {
                    {
                        let check: Ptr = ffi::rb_tree_iterator_star(begin2);
                        {
                            *check.add(PAIR_SECOND_2).cast::<f64>() = 0.0f64;
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2);
                }
            }
            return;
        }
        let now: f64 = ffi::online_clock_ms();
        if now
            < *this
                .add(LOCAL_PLAYER_MENUS_NEXT_RESUME_CHECK_MS)
                .cast::<f64>()
        {
            return;
        }
        *this
            .add(LOCAL_PLAYER_MENUS_NEXT_RESUME_CHECK_MS)
            .cast::<f64>() = now + 100.0f64;
        let input: Ptr = ffi::input_instance();
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::map_begin_2(dst, this.add(LOCAL_PLAYER_MENUS_RESUME_CHECKS));
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    it,
                    tmp.create(|dst| {
                        ffi::map_end_2(dst, this.add(LOCAL_PLAYER_MENUS_RESUME_CHECKS));
                    }),
                )
            } {
                'body_2: {
                    let mut local: u32 = *ffi::rb_tree_iterator_get_2(it)
                        .add(PAIR_FIRST_3)
                        .cast::<u32>();
                    if local >= ffi::input_get_num_local_players(input) {
                        {
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::rb_tree_iterator_assign(
                                it,
                                tmp_3.create(|dst| {
                                    ffi::map_erase_2(
                                        dst,
                                        this.add(LOCAL_PLAYER_MENUS_RESUME_CHECKS),
                                        tmp_2.create(|dst| {
                                            copy_bytes(it, dst, 8);
                                        }),
                                    );
                                }),
                            );
                        }
                        break 'body_2;
                    }
                    if ffi::map_count(
                        this.add(LOCAL_PLAYER_MENUS_MENUS),
                        (&raw mut local).cast::<u8>(),
                    ) != 0u64
                    {
                        *ffi::rb_tree_iterator_get_2(it)
                            .add(PAIR_SECOND_2)
                            .cast::<f64>() = 0.0f64;
                        ffi::rb_tree_iterator_next(it);
                        break 'body_2;
                    }
                    if *ffi::rb_tree_iterator_get_2(it)
                        .add(PAIR_SECOND_2)
                        .cast::<f64>()
                        == 0.0f64
                    {
                        *ffi::rb_tree_iterator_get_2(it)
                            .add(PAIR_SECOND_2)
                            .cast::<f64>() = now + 3000.0f64;
                    }
                    if now
                        > *ffi::rb_tree_iterator_get_2(it)
                            .add(PAIR_SECOND_2)
                            .cast::<f64>()
                    {
                        {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::rb_tree_iterator_assign(
                                it,
                                tmp_5.create(|dst| {
                                    ffi::map_erase_2(
                                        dst,
                                        this.add(LOCAL_PLAYER_MENUS_RESUME_CHECKS),
                                        tmp_4.create(|dst| {
                                            copy_bytes(it, dst, 8);
                                        }),
                                    );
                                }),
                            );
                        }
                        break 'body_2;
                    }
                    let actual: i32 = ffi::input_get_local_player_input_id(input, local);
                    let controller: Ptr = ffi::input_get_controller(input, actual);
                    if (controller.is_null()
                        || !(*controller.add(PLAYER_INPUT_ENABLED).cast::<bool>()))
                        || *controller
                            .add(PLAYER_INPUT_REMOTE_CONTROLLED)
                            .cast::<bool>()
                    {
                        ffi::rb_tree_iterator_next(it);
                        break 'body_2;
                    }
                    let mut actor: Ptr = NULL;
                    {
                        let range2_2: Ptr = scene.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                        let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2_2 = begin2_2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range2_2).first);
                        });
                        let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2_2 = end2_2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range2_2).last);
                        });
                        'cycle_3: while view::cursor(begin2_2) != view::cursor(end2_2) {
                            {
                                let object: Ptr = *view::cursor(begin2_2).cast::<Ptr>();
                                {
                                    let candidate: Ptr = object;
                                    if (*candidate.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>()
                                        && (*candidate
                                            .add(MOVEMENT_OBJECT_CONTROLLER_ID)
                                            .cast::<i32>()
                                            == actual))
                                        && (!ffi::online_is_active(online)
                                            || ffi::online_own_player_character(
                                                online,
                                                ffi::object_get_id(candidate),
                                            ))
                                    {
                                        actor = candidate;
                                        break 'cycle_3;
                                    }
                                }
                            }
                            view::advance_cursor(begin2_2, 8);
                        }
                    }
                    // Temporary ragdoll ownership, staged opponents and authored static or
                    // dialogue poses are intentionally untouched, as are healthy animations.
                    if {
                        let tmp_6 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_7 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_8 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_9 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_10 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_11 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_12 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_13 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        (((((((((((((actor.is_null()
                            || !(*actor.add(OBJECT_ENABLED).cast::<bool>()))
                            || !(*actor.add(MOVEMENT_OBJECT_VISIBLE).cast::<bool>()))
                            || *actor.add(MOVEMENT_OBJECT_STATIC_CHAR).cast::<bool>())
                            || !(ffi::unique_ptr_as_bool(
                                actor.add(MOVEMENT_OBJECT_AS_CONTEXT),
                            )))
                            || ffi::movement_object_rigged_object(actor).is_null())
                            || !(*ffi::movement_object_rigged_object(actor)
                                .add(RIGGED_OBJECT_ANIMATED)
                                .cast::<bool>()))
                            || !(ffi::online_is_local_avatar(
                                online,
                                ffi::object_get_id(actor),
                            )))
                            || !(ffi::movement_object_as_has_var(
                                actor,
                                tmp_6.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"knocked_out"));
                                }),
                            )))
                            || (ffi::movement_object_as_get_int_var(
                                actor,
                                tmp_7.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"knocked_out"));
                                }),
                            ) != *ffi::global_awake().cast::<i32>()))
                            || !(ffi::movement_object_as_has_var(
                                actor,
                                tmp_8.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"state"));
                                }),
                            )))
                            || (ffi::movement_object_as_get_int_var(
                                actor,
                                tmp_9.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"state"));
                                }),
                            ) != 0i32))
                            || (ffi::movement_object_as_has_var(
                                actor,
                                tmp_10.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"dialogue_control"));
                                }),
                            ) && ffi::movement_object_as_get_bool_var(
                                actor,
                                tmp_11.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"dialogue_control"));
                                }),
                            )))
                            || (ffi::movement_object_as_has_var(
                                actor,
                                tmp_12.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"coop_cutscene_hold"));
                                }),
                            ) && ffi::movement_object_as_get_bool_var(
                                actor,
                                tmp_13.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"coop_cutscene_hold"));
                                }),
                            )))
                            || !(view::characters(ffi::animation_client_get_curr_anim(
                                ffi::movement_object_rigged_object(actor)
                                    .add(RIGGED_OBJECT_ANIM_CLIENT),
                            ))
                            .is_empty())
                    } {
                        ffi::rb_tree_iterator_next(it);
                        break 'body_2;
                    }
                    let update: bool = {
                        let tmp_14 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::movement_object_has_function(
                            actor,
                            tmp_14.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"void Update(int)"));
                            }),
                        )
                    };
                    let idle: bool = {
                        let tmp_15 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_16 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::movement_object_has_function(
                            actor,
                            tmp_15.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"void ApplyIdle(float, bool)"));
                            }),
                        ) && ffi::movement_object_has_function(
                            actor,
                            tmp_16.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"void FixDiscontinuity()"));
                            }),
                        )
                    };
                    let as_state: i32 =
                        if !(*((ffi::unique_ptr_get_4(actor.add(MOVEMENT_OBJECT_AS_CONTEXT)))
                            .add(AS_CONTEXT_CTX))
                        .cast::<Ptr>())
                        .is_null()
                        {
                            ffi::as_i_script_context_get_state(
                                *((ffi::unique_ptr_get_4(actor.add(MOVEMENT_OBJECT_AS_CONTEXT)))
                                    .add(AS_CONTEXT_CTX))
                                .cast::<Ptr>(),
                            ) as i32
                        } else {
                            1i32.wrapping_neg()
                        };
                    {
                        let tmp_18 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_19 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_20 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_21 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_23 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_25 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_26 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_27 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_28 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_29 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_30 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_32 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_33 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        crate::logging::Line::new(WARNING, b"__", b"local_player_menus.cpp", 269)
                            .bytes(b"Overgrowth Online: empty local player pose after menu/retry: actor ")
                            .number((tmp_18.put(ffi::object_get_id(actor))).cast::<i32>().read())
                            .bytes(b", local ")
                            .number((local) as u32)
                            .bytes(b", input ")
                            .number((actual) as i32)
                            .bytes(b", camera ")
                            .number((actor.add(MOVEMENT_OBJECT_CAMERA_ID)).cast::<i32>().read())
                            .bytes(b", owner ")
                            .number((tmp_19.put(ffi::online_get_avatar_owner(online, ffi::object_get_id(actor)) as i32)).cast::<i32>().read())
                            .bytes(b", local peer ")
                            .number((tmp_20.put(ffi::online_local_peer_id(online) as i32)).cast::<i32>().read())
                            .bytes(b", proxy ")
                            .number((actor.add(MOVEMENT_OBJECT_NETWORK_PROXY)).cast::<u8>().read())
                            .bytes(b", controlled ")
                            .number((actor.add(MOVEMENT_OBJECT_CONTROLLED)).cast::<u8>().read())
                            .bytes(b", remote ")
                            .number((actor.add(MOVEMENT_OBJECT_REMOTE)).cast::<u8>().read())
                            .bytes(b", enabled ")
                            .number((actor.add(OBJECT_ENABLED)).cast::<u8>().read())
                            .bytes(b", visible ")
                            .number((actor.add(MOVEMENT_OBJECT_VISIBLE)).cast::<u8>().read())
                            .bytes(b", static ")
                            .number((actor.add(MOVEMENT_OBJECT_STATIC_CHAR)).cast::<u8>().read())
                            .bytes(b", knocked out ")
                            .number((ffi::movement_object_as_get_int_var(
                                actor,
                                 tmp_21.create(|dst|{ffi::init_basic_string(dst, c_text(c"knocked_out"));})
                            )) as i32)
                            .bytes(b", state ")
                            .number((ffi::movement_object_as_get_int_var(
                                actor,
                                 tmp_23.create(|dst|{ffi::init_basic_string(dst, c_text(c"state"));})
                            )) as i32)
                            .bytes(b", updated ")
                            .number((if ffi::movement_object_as_has_var(
                                actor,
                                 tmp_25.create(|dst|{ffi::init_basic_string(dst, c_text(c"updated"));})
                            ) {
                                tmp_27.put(ffi::movement_object_as_get_int_var(
                                    actor,
                                     tmp_26.create(|dst|{ffi::init_basic_string(dst, c_text(c"updated"));})
                                ))
                            } else {tmp_28.put(1i32.wrapping_neg())}).cast::<i32>().read())
                            .bytes(b", script period/counter ")
                            .number((actor.add(MOVEMENT_OBJECT_UPDATE_SCRIPT_PERIOD)).cast::<i32>().read())
                            .bytes(b"/")
                            .number((actor.add(MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER)).cast::<i32>().read())
                            .bytes(b", AS state ")
                            .number((as_state) as i32)
                            .bytes(b", Update/idle functions ")
                            .number((update) as u8)
                            .bytes(b"/")
                            .number((idle) as u8)
                            .bytes(b", control script ")
                            .text(ffi::movement_object_get_current_control_script(actor))
                            .bytes(b", paused/ready ")
                            .number(((*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>()).add(ENGINE_PAUSED)).cast::<u8>().read())
                            .bytes(b"/")
                            .number(((*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>()).add(ENGINE_WAITING_FOR_INPUT)).cast::<u8>().read())
                            .bytes(b", dialogue/hold ")
                            .number((ffi::movement_object_as_has_var(
                                actor,
                                 tmp_29.create(|dst|{
                                    ffi::init_basic_string(dst, c_text(c"dialogue_control"));
                                })
                            ) && ffi::movement_object_as_get_bool_var(
                                actor,
                                 tmp_30.create(|dst|{
                                    ffi::init_basic_string(dst, c_text(c"dialogue_control"));
                                })
                            )) as u8)
                            .bytes(b"/")
                            .number((ffi::movement_object_as_has_var(
                                actor,
                                 tmp_32.create(|dst|{
                                    ffi::init_basic_string(dst, c_text(c"coop_cutscene_hold"));
                                })
                            ) && ffi::movement_object_as_get_bool_var(
                                actor,
                                 tmp_33.create(|dst|{
                                    ffi::init_basic_string(dst, c_text(c"coop_cutscene_hold"));
                                })
                            )) as u8)
                            .bytes(b", cutscene/focus ")
                            .number((ffi::online_coop_cutscene(online)) as u8)
                            .bytes(b"/")
                            .number((ffi::level_has_script_focus(*scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())) as u8)
                            .bytes(b", menu owner ")
                            .number(((*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>()).add(ENGINE_CURRENT_MENU_PLAYER)).cast::<i32>().read())
                            .bytes(b", open menus ")
                            .number((ffi::map_size(this.add(LOCAL_PLAYER_MENUS_MENUS))) as u64)
                            .newline();
                    }
                    if ((update && idle) && (as_state != (AS_EXECUTION_SUSPENDED as i32)))
                        && (as_state != (AS_EXECUTION_ACTIVE as i32))
                    {
                        // The same non-simulating pose seed used for newly created bots.
                        // Ownership is checked above; a peer's carried body cannot be taken.
                        if *actor.add(MOVEMENT_OBJECT_NETWORK_PROXY).cast::<bool>() {
                            ffi::movement_object_set_network_proxy(actor, false);
                        }
                        {
                            let tmp_38 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_execute(
                                actor,
                                tmp_38.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"ApplyIdle(5.0f, true); FixDiscontinuity();"),
                                    );
                                }),
                            );
                        }
                        {
                            crate::logging::Line::new(INFO, b"__", b"local_player_menus.cpp", 292)
                                .bytes(b"Overgrowth Online: local player ")
                                .number((ffi::object_get_id(actor)) as i32)
                                .bytes(b" resume pose ")
                                .c_string(
                                    if view::characters(ffi::animation_client_get_curr_anim(
                                        ffi::movement_object_rigged_object(actor)
                                            .add(RIGGED_OBJECT_ANIM_CLIENT),
                                    ))
                                    .is_empty()
                                    {
                                        c_text(c"still uninitialized")
                                    } else {
                                        c_text(c"initialized")
                                    },
                                )
                                .newline();
                        }
                    }
                    {
                        let tmp_41 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_42 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign(
                            it,
                            tmp_42.create(|dst| {
                                ffi::map_erase_2(
                                    dst,
                                    this.add(LOCAL_PLAYER_MENUS_RESUME_CHECKS),
                                    tmp_41.create(|dst| {
                                        copy_bytes(it, dst, 8);
                                    }),
                                );
                            }),
                        );
                    }
                }
            }
        }
    }
}

// LocalPlayerMenus::Draw
pub(crate) unsafe extern "C" fn local_player_menus_draw(this: Ptr) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        {
            let range1: Ptr = this.add(LOCAL_PLAYER_MENUS_MENUS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                'body_1: {
                    let menu: Ptr = ffi::rb_tree_iterator_star_2(begin1);
                    {
                        let context_storage = std::pin::pin!(Storage::<28>::new(None));
                        let context = context_storage.create(|dst| {
                            ffi::local_player_menus_context_for(
                                dst,
                                this,
                                *menu.add(PAIR_FIRST).cast::<u32>(),
                            );
                        });
                        if (*context.add(CONTEXT_WIDTH).cast::<i32>() <= 0i32)
                            || (*context.add(CONTEXT_HEIGHT).cast::<i32>() <= 0i32)
                        {
                            break 'body_1;
                        }
                        ffi::graphics_push_viewport(graphics);
                        ffi::graphics_set_viewport(
                            graphics,
                            *context.add(CONTEXT_X).cast::<i32>(),
                            *context.add(CONTEXT_Y).cast::<i32>(),
                            (*context.add(CONTEXT_X).cast::<i32>())
                                .wrapping_add(*context.add(CONTEXT_WIDTH).cast::<i32>()),
                            (*context.add(CONTEXT_Y).cast::<i32>())
                                .wrapping_add(*context.add(CONTEXT_HEIGHT).cast::<i32>()),
                        );
                        {
                            let scope_storage =
                                std::pin::pin!(Storage::<40>::new(Some(ffi::drop_scope)));
                            let _scope = scope_storage.create(|dst| {
                                ffi::init_scope(dst, context);
                            });
                            ffi::scriptable_ui_draw(ffi::unique_ptr_get_2(
                                (ffi::unique_ptr_get(menu.add(PAIR_SECOND))).add(MENU_UI),
                            ));
                        }
                        ffi::graphics_pop_viewport(graphics);
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1);
            }
        }
        ffi::local_player_menus_apply_commands(this);
    }
}

// LocalPlayerMenus::Execute
pub(crate) unsafe extern "C" fn local_player_menus_execute(
    this: Ptr,
    mut local_index: u32,
    code: Ptr,
) -> bool {
    unsafe {
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::map_find(
                dst,
                this.add(LOCAL_PLAYER_MENUS_MENUS),
                (&raw mut local_index).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                found,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(LOCAL_PLAYER_MENUS_MENUS));
                }),
            )
        } {
            return false;
        }
        {
            let scope_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_scope)));
            let _scope = {
                let tmp_2 = std::pin::pin!(Storage::<28>::new(None));
                scope_storage.create(|dst| {
                    ffi::init_scope(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::local_player_menus_context_for(dst, this, local_index);
                        }),
                    );
                })
            };
            ffi::as_context_execute(
                *((ffi::unique_ptr_get_2(
                    (ffi::unique_ptr_get(ffi::rb_tree_iterator_get(found).add(PAIR_SECOND)))
                        .add(MENU_UI),
                ))
                .add(SCRIPTABLE_UI_AS_CONTEXT))
                .cast::<Ptr>(),
                code,
            );
        }
        ffi::local_player_menus_apply_commands(this);
        true
    }
}

// LocalPlayerMenus::ResolveCursor
pub(crate) unsafe extern "C" fn local_player_menus_resolve_cursor(this: Ptr) {
    unsafe {
        if !(ffi::engine_is_level_loaded(*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>())) {
            return;
        }
        ffi::input_set_grab_mouse(
            ffi::input_instance(),
            ffi::engine_gameplay_owns_mouse(*this.add(LOCAL_PLAYER_MENUS_ENGINE).cast::<Ptr>()),
        );
    }
}

use crate::WorldAction;
unsafe extern "C" {
    fn lich_timeline_menu(code: i32) -> bool;
}

// Menu state and focus are presentation concerns. Run the actual game
// effect here after the requesting seat and tick have been resolved.
pub(crate) unsafe fn perform_world_action(engine: Ptr, action: WorldAction) {
    unsafe {
        let graph = ffi::engine_get_scene_graph(engine);
        if graph.is_null() {
            return;
        }
        let level = *graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>();
        if level.is_null() {
            return;
        }
        let run = |signature: &'static std::ffi::CStr, call: &'static std::ffi::CStr| {
            let text = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            if !ffi::level_has_function(
                level,
                text.create(|dst| ffi::init_basic_string(dst, c_text(signature))),
            ) {
                return false;
            }
            let instruction = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::level_execute(
                level,
                instruction.create(|dst| ffi::init_basic_string(dst, c_text(call))),
            );
            true
        };
        match action {
            WorldAction::ClearBots => {
                run(c"void DebugKillAllBots()", c"DebugKillAllBots();");
            }
            WorldAction::Restart if ffi::online_is_hosting(ffi::online_instance()) => {
                if !run(c"void OnlineRetry()", c"OnlineRetry();") {
                    let path = std::pin::pin!(Storage::<4108>::new(None));
                    let file = path.create(|dst| ffi::engine_get_latest_level_path(dst, engine));
                    let name = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::engine_scriptable_ui_callback(
                        engine,
                        name.create(|dst| {
                            ffi::init_basic_string(dst, ffi::path_get_original_path(file))
                        }),
                    );
                }
            }
            WorldAction::Restart => {
                let message = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::level_message(
                    level,
                    message.create(|dst| ffi::init_basic_string(dst, c_text(c"reset"))),
                );
            }
        }
    }
}

pub(crate) unsafe fn create(this: Ptr, engine: Ptr) {
    unsafe {
        this.write_bytes(0, 144);
        this.add(LOCAL_PLAYER_MENUS_ENGINE)
            .cast::<Ptr>()
            .write(engine);
        view::owners::tree(this.add(LOCAL_PLAYER_MENUS_MENUS));
        view::owners::vector(this.add(LOCAL_PLAYER_MENUS_PENDING));
        view::owners::tree(this.add(LOCAL_PLAYER_MENUS_RESUME_CHECKS));
    }
}
