//! Scripting/angelscript/lobby_bindings from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/lobby_bindings.rs"]
mod ffi;

thread_local! {
    static ROLE_CONTROLLER: std::cell::Cell<i32> = const { std::cell::Cell::new(-1) };
    static PREVIOUS_BUTTON: std::cell::Cell<(f32, i32)> = const { std::cell::Cell::new((0., -1)) };
    static WORLD_PRIMARY_DEVICE: std::cell::Cell<i32> = const { std::cell::Cell::new(-1) };
}


// Assign through the owners so self-assignment and short-string pointers
// survive script copies, including vectors of player and option metadata.
unsafe extern "C" fn assign_player(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            dst.copy_from_nonoverlapping(src, 4); // public id
            crate::text::assign(dst.add(8), src.add(8));
            // Local index through team-reservation flags.
            dst.add(40).copy_from_nonoverlapping(src.add(40), 35);
            crate::text::assign(dst.add(80), src.add(80));
            dst.add(112).copy_from_nonoverlapping(src.add(112), 4);
        }
    }
    dst
}
unsafe extern "C" fn assign_setting(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            for offset in [0, 32, 64, 96, 128, 160, 240] {
                crate::text::assign(dst.add(offset), src.add(offset));
            }
            view::records::TEXT.assign(dst.add(192), src.add(192));
            // Choice limit, defaults, live bit, then the trailing trait bit.
            dst.add(216).copy_from_nonoverlapping(src.add(216), 17);
            *dst.add(272) = *src.add(272);
        }
    }
    dst
}
pub(crate) unsafe fn copy_player(dst: Ptr, src: Ptr) {
    unsafe {
        view::initial::lobby_player(dst);
        assign_player(dst, src);
    }
}
pub(crate) unsafe fn copy_setting(dst: Ptr, src: Ptr) {
    unsafe {
        view::initial::lobby_setting(dst);
        assign_setting(dst, src);
    }
}

#[cfg(test)]
#[test]
fn lobby_option_copy_and_drop_on_odd_script_words() {
    // Include an inline choice and a heap-backed one. After the original is
    // released both strings must still belong to the copied script local.
    let mut stack = [0_u64; 72];
    let choices = [b"Off".as_slice(), b"A longer custom difficulty label"];
    unsafe {
        let src = stack.as_mut_ptr().cast::<u8>().add(4);
        let dst = src.add(280);
        view::initial::lobby_setting(src);
        for choice in choices {
            crate::calls::with_text(choice, |s| {
                view::records::TEXT.push(src.add(LOBBY_SETTING_CHOICES), s);
            });
        }
        src.add(216).cast::<u64>().write_unaligned(1);
        copy_setting(dst, src);
        view::release::lobby_setting(src);
        assert_eq!(ffi::lobby_setting_choice_count(dst, false), 1);
        assert_eq!(ffi::lobby_setting_choice_count(dst, true), 2);
        for (i, expected) in choices.iter().enumerate() {
            let item = view::elements::<32>(dst.add(LOBBY_SETTING_CHOICES)).get(i as u64);
            assert_eq!(crate::text::bytes(item), *expected);
        }
        view::release::lobby_setting(dst);
    }
}

use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view, zero_bytes};

const MOD_INSTANCE_SESSION: usize = 0;
const SESSION_CONTRACT_LOBBY_SETTINGS: usize = 120;
const LOBBY_SETTING_KEY: usize = 0;
const LOBBY_SETTING_TRAIT: usize = 272;
const SESSION_CONTRACT_FEATURE: usize = 64;
const LOBBY_SETTING_PLACEMENT: usize = 160;
const LOBBY_SETTING_MODES: usize = 96;
const LOBBY_SETTING_DEPENDS_ON: usize = 128;
const LOBBY_SETTING_PATH: usize = 240;
const LOBBY_SETTING_LABEL: usize = 32;
const LOBBY_SETTING_CHOICES: usize = 192;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const PLAYER_STATE_LOCAL_INDEX: usize = 8;
const PLAYER_STATE_PEER_ID: usize = 4;
const PEER_PEER_ID: usize = 0;
const CONTEXT_LOCAL_INDEX: usize = 4;
const ENGINE_CURRENT_ENGINE_STATE: usize = 368;
const ENGINE_STATE_TYPE: usize = 0;
const ENGINE_CURRENT_MENU_PLAYER: usize = 88;
const ENGINE_USER_PAUSED: usize = 48;
const PLAYER_STATE_IS_BOT: usize = 21;
const LOBBY_SLOT_ID: usize = 0;
const LOBBY_SLOT_NAME: usize = 40;
const PLAYER_STATE_PLAYERNAME: usize = 24;
const PLAYER_STATE_TEAM: usize = 12;
const LOBBY_SLOT_TEAM: usize = 72;
const LOBBY_SLOT_IS_BOT: usize = 89;
const LOBBY_SLOT_ORDER: usize = 4;
const LOBBY_PLAYER_ID: usize = 0;
const LOBBY_PLAYER_SLOT_UID: usize = 80;
const LOBBY_SLOT_UID: usize = 8;
const LOBBY_PLAYER_SLOT_INDEX: usize = 112;
const LOBBY_SLOT_TEAM_RESERVED: usize = 76;
const LOBBY_PLAYER_TEAM_RESERVED: usize = 74;
const LOBBY_PLAYER_NAME: usize = 8;
const LOBBY_PLAYER_LOBBY_TEAM: usize = 60;
const LOBBY_PLAYER_TEAM: usize = 56;
const LOBBY_PLAYER_BOT: usize = 47;
const LOBBY_SLOT_BOT_AI: usize = 92;
const LOBBY_PLAYER_BOT_AI: usize = 48;
const LOBBY_SLOT_BOT_DIFFICULTY: usize = 96;
const LOBBY_PLAYER_BOT_DIFFICULTY: usize = 52;
const LOBBY_SLOT_NEXT_TEAM: usize = 80;
const LOBBY_PLAYER_NEXT_TEAM: usize = 64;
const LOBBY_PLAYER_PLACEHOLDER: usize = 73;
const PLAYER_STATE_CONNECTED: usize = 20;
const LOBBY_PLAYER_CONNECTED: usize = 72;
const LOBBY_PLAYER_LOCAL_INDEX: usize = 40;
const LOBBY_PLAYER_LOCAL: usize = 44;
const LOBBY_PLAYER_HOST: usize = 45;
const LOBBY_PLAYER_LEADER: usize = 46;
const PLAYER_STATE_OBJECT_ID: usize = 56;
const PLAYER_STATE_SCREEN: usize = 16;
const LOBBY_PLAYER_SCREEN: usize = 68;
const ONLINE_MODE_SETTINGS: usize = 5832;
const PAIR_SECOND: usize = 32;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_2: usize = 32;
const PAIR_SECOND_3: usize = 8;
const JOYSTICK_STRUCT_JOYSTICK: usize = 40;
const PAIR_FIRST_2: usize = 0;
const JOYSTICK_STRUCT_SDL_JOYSTICK: usize = 0;
const DEVICE_PROFILE_NAME: usize = 0;
const CONFIG_MAP: usize = 0;
const PAIR_FIRST_3: usize = 0;
const DEVICE_PROFILE_SETTINGS: usize = 32;
const PAIR_SECOND_4: usize = 32;
const CONFIG_VAL_DATA: usize = 0;
const PAIR_SECOND_5: usize = 32;
const PAIR_FIRST_4: usize = 0;
const PAIR_SECOND_6: usize = 32;
const PAIR_SECOND_7: usize = 32;
const PAIR_FIRST_5: usize = 0;
const PAIR_SECOND_8: usize = 8;
const JOINED_DEVICE_LOCAL: usize = 32;
const JOINED_DEVICE_IDENTITY: usize = 0;
const PAIR_FIRST_6: usize = 0;
const ONLINE_ONLINE_SESSION: usize = 2736;
const INPUT_LAST_KEYBOARD_EVENT_TIME: usize = 12;
const INPUT_LAST_MOUSE_EVENT_TIME: usize = 8;
const JOYSTICK_STRUCT_PLAYER_INPUT: usize = 432;
const JOYSTICK_BUTTONS_DOWN: usize = 208;
const SDL_KEYSYM_SYM: usize = 4;
const SDL_KEYSYM_SCANCODE: usize = 0;
const LOBBY_SETTING_DESCRIPTION: usize = 64;
const K_ENGINE_SCRIPTABLE_UI_STATE: u32 = 3u32;
const IM_GUI_INPUT_SOURCE_GAMEPAD: u32 = 3u32;
const K_ENGINE_LEVEL_STATE: u32 = 1u32;
const K_ENGINE_EDITOR_LEVEL_STATE: u32 = 2u32;
const SDLK_RETURN: u32 = 13u32;
const SDLK_KP_ENTER: u32 = 1073741912u32;
const SDL_SCANCODE_RETURN: u32 = 40u32;
const SDL_SCANCODE_KP_ENTER: u32 = 88u32;
const AS_OBJ_VALUE: u32 = 2u32;
const AS_BEHAVE_CONSTRUCT: u32 = 0u32;
const AS_BEHAVE_DESTRUCT: u32 = 2u32;

// (anonymous namespace)::ConstructPlayer
pub(crate) unsafe extern "C" fn anonymous_namespace_construct_player(memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_lobby_player(placement);
            placement
        };
    }
}

// (anonymous namespace)::CopyPlayer
pub(crate) unsafe extern "C" fn anonymous_namespace_copy_player(source: Ptr, memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_lobby_player_2(placement, source);
            placement
        };
    }
}

// (anonymous namespace)::DestroyPlayer
pub(crate) unsafe extern "C" fn anonymous_namespace_destroy_player(memory: Ptr) {
    unsafe {
        ffi::lobby_player_lobby_player(memory);
    }
}

// (anonymous namespace)::ConstructOption
pub(crate) unsafe extern "C" fn anonymous_namespace_construct_option(memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_lobby_setting(placement);
            placement
        };
    }
}

// (anonymous namespace)::CopyOption
pub(crate) unsafe extern "C" fn anonymous_namespace_copy_option(option: Ptr, memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_lobby_setting_2(placement, option);
            placement
        };
    }
}

// (anonymous namespace)::DestroyOption
pub(crate) unsafe extern "C" fn anonymous_namespace_destroy_option(memory: Ptr) {
    unsafe {
        ffi::lobby_setting_lobby_setting(memory);
    }
}

// (anonymous namespace)::LobbyOptionsFor
pub(crate) unsafe extern "C" fn anonymous_namespace_lobby_options_for(placement: Ptr) -> Ptr {
    unsafe {
        let engine: Ptr = ffi::as_i_script_context_get_engine(ffi::as_get_active_context());
        let options: Ptr = ffi::c_script_array_create(
            ffi::as_i_script_engine_get_type_info_by_decl(engine, c_text(c"array<LobbyOption>")),
            0i32 as u32,
        );
        let online: Ptr = ffi::online_instance();
        if ffi::online_is_competitive(online) && view::characters(placement).is_empty() {
            {
                let range2: Ptr = ffi::pv_p_rules_fields(ffi::online_lobby_mode(online));
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<280>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<280>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let opt: Ptr = view::cursor(begin2);
                        {
                            ffi::c_script_array_insert_last(options, opt);
                        }
                    }
                    view::advance_cursor(begin2, 280);
                }
            }
        }
        {
            let range1: Ptr = ffi::mod_loading_get_mods(ffi::mod_loading_instance());
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_2: {
                    let mod_value: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        if !ffi::mod_instance_is_active(mod_value) {
                            break 'body_2;
                        }
                        {
                            let range2_2: Ptr = mod_value
                                .add(MOD_INSTANCE_SESSION)
                                .add(SESSION_CONTRACT_LOBBY_SETTINGS);
                            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_2 = begin2_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<280>(range2_2).first);
                            });
                            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_2 = end2_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<280>(range2_2).last);
                            });
                            while view::cursor(begin2_2) != view::cursor(end2_2) {
                                'body_3: {
                                    let option: Ptr = view::cursor(begin2_2);
                                    {
                                        if ffi::online_single_player_setup(online)
                                            && (ffi::std_equal(
                                                option.add(LOBBY_SETTING_KEY),
                                                c_text(c"progression_local_handicaps"),
                                            ) || (ffi::std_equal(
                                                option.add(LOBBY_SETTING_KEY),
                                                c_text(c"progression_timer"),
                                            ) && !ffi::online_is_survival_mode(online)))
                                        {
                                            break 'body_3;
                                        }
                                        if *option.add(LOBBY_SETTING_TRAIT).cast::<bool>()
                                            || (ffi::online_is_competitive(online)
                                                && (ffi::std_equal(
                                                    mod_value
                                                        .add(MOD_INSTANCE_SESSION)
                                                        .add(SESSION_CONTRACT_FEATURE),
                                                    c_text(c"scaling"),
                                                ) || ffi::std_equal(
                                                    option.add(LOBBY_SETTING_KEY),
                                                    c_text(c"og-online-deathmatch.ffa"),
                                                )))
                                        {
                                            break 'body_3;
                                        }
                                        if ffi::std_different(
                                            option.add(LOBBY_SETTING_PLACEMENT),
                                            placement,
                                        ) || !(ffi::online_mode_setting_available(
                                            online,
                                            option.add(LOBBY_SETTING_MODES),
                                        )) {
                                            break 'body_3;
                                        }
                                        let mut parent: Ptr = option;
                                        let mut depth: u64 = 0i32 as u64;
                                        while !parent.is_null()
                                            && !(view::characters(
                                                parent.add(LOBBY_SETTING_DEPENDS_ON),
                                            )
                                            .is_empty())
                                        {
                                            let settings: Ptr = mod_value
                                                .add(MOD_INSTANCE_SESSION)
                                                .add(SESSION_CONTRACT_LOBBY_SETTINGS);
                                            let found_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let found = {
                                                let tmp = std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                                found_storage.create(|dst| {
                                                    ffi::std_find_if(
                                                        dst,
                                                        tmp.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<280>(settings)
                                                                    .first,
                                                            );
                                                        }),
                                                        tmp_2.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<280>(settings)
                                                                    .last,
                                                            );
                                                        }),
                                                        tmp_3.create(|dst| {
                                                            {
                                                                zero_bytes(dst, 8);
                                                                *dst.add(0).cast::<Ptr>() =
                                                                    (&raw mut parent).cast::<u8>();
                                                            };
                                                        }),
                                                    );
                                                })
                                            };
                                            {
                                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                                parent = if (({
                                                    depth = depth.wrapping_add(1u64);
                                                    depth
                                                } <= view::elements::<280>(settings)
                                                    .len())
                                                    && (view::cursor(found)
                                                        != view::cursor(tmp_4.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<280>(settings)
                                                                    .last,
                                                            );
                                                        }))))
                                                    && (ffi::online_mode_setting(
                                                        online,
                                                        view::cursor(found).add(LOBBY_SETTING_KEY),
                                                    ) != 0i32)
                                                {
                                                    view::cursor(found)
                                                } else {
                                                    NULL
                                                };
                                            }
                                        }
                                        if parent.is_null() {
                                            break 'body_3;
                                        }
                                        // InsertLast copies the value. Scripts only see a copy of the manifest.
                                        let entry_storage = std::pin::pin!(Storage::<280>::new(
                                            Some(ffi::drop_lobby_setting)
                                        ));
                                        let entry = entry_storage.create(|dst| {
                                            ffi::init_lobby_setting_2(dst, option);
                                        });
                                        if ffi::online_is_competitive(online)
                                            && (ffi::std_equal(
                                                mod_value
                                                    .add(MOD_INSTANCE_SESSION)
                                                    .add(SESSION_CONTRACT_FEATURE),
                                                c_text(c"ctf"),
                                            ) || ffi::std_equal(
                                                mod_value
                                                    .add(MOD_INSTANCE_SESSION)
                                                    .add(SESSION_CONTRACT_FEATURE),
                                                c_text(c"deathmatch"),
                                            ))
                                        {
                                            if ffi::basic_string_find(
                                                entry.add(LOBBY_SETTING_KEY),
                                                c_text(c".rounds"),
                                            ) != 18446744073709551615u64
                                            {
                                                ffi::basic_string_assign(
                                                    entry.add(LOBBY_SETTING_PATH),
                                                    c_text(c"General settings"),
                                                );
                                            } else {
                                                if ffi::basic_string_find(
                                                    entry.add(LOBBY_SETTING_KEY),
                                                    c_text(c".lives"),
                                                ) != 18446744073709551615u64
                                                {
                                                    ffi::basic_string_assign(
                                                        entry.add(LOBBY_SETTING_PATH),
                                                        c_text(
                                                            c"General settings/Respawn settings",
                                                        ),
                                                    );
                                                } else {
                                                    if ffi::basic_string_find(
                                                        entry.add(LOBBY_SETTING_KEY),
                                                        c_text(c".limit"),
                                                    ) != 18446744073709551615u64
                                                    {
                                                        if ffi::online_is_deathmatch(online) {
                                                            ffi::basic_string_assign(
                                                                entry.add(LOBBY_SETTING_LABEL),
                                                                c_text(c"Score to win"),
                                                            );
                                                        }
                                                    } else {
                                                        if ffi::std_different_2(
                                                            entry.add(LOBBY_SETTING_KEY),
                                                            c_text(c"og-online-ctf.asymmetric"),
                                                        ) {
                                                            {
                                                                let tmp_5 = std::pin::pin!(
                                                                    Storage::<32>::new(Some(
                                                                        ffi::drop_basic_string
                                                                    ),)
                                                                );
                                                                let tmp_6 = std::pin::pin!(
                                                                    Storage::<32>::new(Some(
                                                                        ffi::drop_basic_string
                                                                    ),)
                                                                );
                                                                ffi::basic_string_assign_2(
                                                                    entry.add(LOBBY_SETTING_PATH),
                                                                     tmp_6.create(|dst|{
                                                                        ffi::std_add(
                                                                            dst,
                                                                             tmp_5.create(|dst|{
                                                                                ffi::pv_p_rules_title(dst, ffi::online_lobby_mode(online));
                                                                            }),
                                                                             c_text(c" settings")
                                                                        );
                                                                    })
                                                                );
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        ffi::c_script_array_insert_last(options, entry);
                                    }
                                }
                                view::advance_cursor(begin2_2, 280);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        options
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_lobby_options_for_callback(
    environment: Ptr,
    candidate: Ptr,
) -> bool {
    unsafe {
        let parent = *environment.add(0).cast::<Ptr>();
        {
            ffi::std_equal_2(
                candidate.add(LOBBY_SETTING_KEY),
                (*parent.cast::<Ptr>()).add(LOBBY_SETTING_DEPENDS_ON),
            )
        }
    }
}

// (anonymous namespace)::LobbyOptions
pub(crate) unsafe extern "C" fn anonymous_namespace_lobby_options() -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::anonymous_namespace_lobby_options_for(tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c""));
            }))
        }
    }
}

// (anonymous namespace)::TeamOptions
pub(crate) unsafe extern "C" fn anonymous_namespace_team_options() -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::anonymous_namespace_lobby_options_for(tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"team"));
            }))
        }
    }
}

// (anonymous namespace)::OptionChoices
pub(crate) unsafe extern "C" fn anonymous_namespace_option_choices(option: Ptr) -> Ptr {
    unsafe {
        let engine: Ptr = ffi::as_i_script_context_get_engine(ffi::as_get_active_context());
        let choices: Ptr = ffi::c_script_array_create(
            ffi::as_i_script_engine_get_type_info_by_decl(engine, c_text(c"array<string>")),
            ffi::lobby_setting_choice_count(
                option,
                ffi::online_is_survival_mode(ffi::online_instance()),
            ) as u32,
        );
        {
            let mut i: u32 = 0i32 as u32;
            while i < ffi::c_script_array_get_size(choices) {
                {
                    ffi::basic_string_assign_3(
                        ffi::c_script_array_at(choices, i),
                        view::elements::<32>(option.add(LOBBY_SETTING_CHOICES)).get(i as u64),
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
        choices
    }
}

// (anonymous namespace)::VariantList
pub(crate) unsafe extern "C" fn anonymous_namespace_variant_list(mode: Ptr) -> Ptr {
    unsafe {
        let engine: Ptr = ffi::as_i_script_context_get_engine(ffi::as_get_active_context());
        let list: Ptr = ffi::c_script_array_create(
            ffi::as_i_script_engine_get_type_info_by_decl(engine, c_text(c"array<string>")),
            0i32 as u32,
        );
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::pv_p_rules_variants(dst, mode);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let name_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let name = name_storage.create(|dst| {
                        ffi::init_basic_string_2(dst, view::cursor(begin1));
                    });
                    {
                        ffi::c_script_array_insert_last(list, name);
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        list
    }
}

// (anonymous namespace)::MenuPlayerID
pub(crate) unsafe extern "C" fn anonymous_namespace_menu_player_id() -> u32 {
    unsafe {
        let local = ffi::anonymous_namespace_menu_local_player();
        // Do not change simulation script answers when viewing other seats.
        let seat = if ffi::player_menu_ui_current().is_null() {
            local
        } else {
            crate::timeline::views::seat(local).unwrap_or(u32::MAX)
        };
        ffi::online_lobby_player_id_for_local_index(ffi::online_instance(), seat)
    }
}

// (anonymous namespace)::ProfileSeatView
pub(crate) unsafe extern "C" fn anonymous_namespace_profile_seat_view(output: Ptr, id: u32) -> Ptr {
    unsafe {
        ffi::local_profiles_lobby_view(output, id, ffi::anonymous_namespace_menu_player_id());
        output
    }
}

// (anonymous namespace)::ProfileSeatEdit
pub(crate) unsafe extern "C" fn anonymous_namespace_profile_seat_edit(
    id: u32,
    op: Ptr,
    key_value: Ptr,
    value: Ptr,
) -> bool {
    unsafe {
        ffi::online_edit_lobby_profile(
            ffi::online_instance(),
            id,
            ffi::anonymous_namespace_menu_player_id(),
            op,
            key_value,
            value,
        )
    }
}

// (anonymous namespace)::CurrentLocalPlayerIndex
pub(crate) unsafe extern "C" fn anonymous_namespace_current_local_player_index() -> i32 {
    unsafe { ffi::anonymous_namespace_menu_local_player() as i32 }
}

// (anonymous namespace)::LeaderInputID
pub(crate) unsafe extern "C" fn anonymous_namespace_leader_input_id() -> i32 {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let leader: u32 = ffi::online_local_lobby_leader_player_id(online);
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_local_player_states(dst, online);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() == leader {
                            return ffi::input_get_local_player_input_id(
                                ffi::input_instance(),
                                *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        ffi::input_get_local_player_input_id(ffi::input_instance(), 0i32 as u32)
    }
}

// (anonymous namespace)::HostInputID
pub(crate) unsafe extern "C" fn anonymous_namespace_host_input_id() -> i32 {
    unsafe {
        let online: Ptr = ffi::online_instance();
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_local_player_states(dst, online);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if ffi::online_is_lobby_host(
                            online,
                            *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                        ) {
                            return ffi::input_get_local_player_input_id(
                                ffi::input_instance(),
                                *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        1i32.wrapping_neg()
    }
}

// (anonymous namespace)::CanManageLocal
pub(crate) unsafe extern "C" fn anonymous_namespace_can_manage_local() -> bool {
    unsafe {
        ffi::online_is_lobby_leader(
            ffi::online_instance(),
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::BeginSinglePlayer
pub(crate) unsafe extern "C" fn anonymous_namespace_begin_single_player() -> bool {
    unsafe { ffi::online_begin_single_player_setup(ffi::online_instance()) }
}

// (anonymous namespace)::CancelSinglePlayer
pub(crate) unsafe extern "C" fn anonymous_namespace_cancel_single_player() {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_single_player_setup(online) {
            ffi::online_clear_single_player(online);
        }
    }
}

// (anonymous namespace)::Active
pub(crate) unsafe extern "C" fn anonymous_namespace_active() -> bool {
    unsafe {
        let online: Ptr = ffi::online_instance();
        (ffi::online_is_active(online) && ffi::online_lobby_waiting(online))
            && (!ffi::online_is_client(online)
                || (ffi::online_lobby_player_id_for_local_index(online, 0i32 as u32)
                    != 4294967295u32))
    }
}

// (anonymous namespace)::LocalOnly
pub(crate) unsafe extern "C" fn anonymous_namespace_local_only() -> bool {
    unsafe { ffi::online_is_local_only_session(ffi::online_instance()) }
}

// (anonymous namespace)::OpenToNetwork
pub(crate) unsafe extern "C" fn anonymous_namespace_open_to_network() -> bool {
    if crate::timeline::views::linked() {
        return false;
    }
    unsafe {
        ffi::online_open_lobby_to_network(
            ffi::online_instance(),
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::IsHost
pub(crate) unsafe extern "C" fn anonymous_namespace_is_host() -> bool {
    unsafe {
        ffi::online_is_lobby_host(
            ffi::online_instance(),
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::LocalCount
pub(crate) unsafe extern "C" fn anonymous_namespace_local_count() -> u32 {
    unsafe {
        {
            crate::math::scalar::maximum::<u32>(
                1u32,
                ffi::input_get_num_local_players(ffi::input_instance()),
            )
        }
    }
}

// (anonymous namespace)::LocalIndex
pub(crate) unsafe extern "C" fn anonymous_namespace_local_index(actual: i32) -> i32 {
    unsafe { ffi::input_local_player_index_for_input_id(ffi::input_instance(), actual) }
}

// (anonymous namespace)::BeginHost
pub(crate) unsafe extern "C" fn anonymous_namespace_begin_host(local_only: bool) -> bool {
    unsafe {
        if !ffi::anonymous_namespace_can_manage_local()
            || !(ffi::online_begin_lobby(ffi::online_instance(), local_only))
        {
            return false;
        }
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"controller_menu_owner")),
            0i32,
        );
        true
    }
}

// (anonymous namespace)::ManageSaves
pub(crate) unsafe extern "C" fn anonymous_namespace_manage_saves() -> bool {
    unsafe {
        !(ffi::online_is_active(ffi::online_instance()))
            || (ffi::online_is_hosting(ffi::online_instance())
                && ffi::anonymous_namespace_is_host())
    }
}

unsafe extern "C" fn save_new_card() -> i32 {
    unsafe {
        if anonymous_namespace_manage_saves() {
            crate::online::session_saves::save_new()
        } else {
            -1
        }
    }
}

// (anonymous namespace)::SaveCard
pub(crate) unsafe extern "C" fn anonymous_namespace_save_card(slot_2: i32) -> bool {
    unsafe { ffi::anonymous_namespace_manage_saves() && ffi::session_saves_save(slot_2) }
}

// (anonymous namespace)::DeleteCard
pub(crate) unsafe extern "C" fn anonymous_namespace_delete_card(slot_2: i32, image: Ptr) -> bool {
    unsafe { ffi::anonymous_namespace_manage_saves() && ffi::session_saves_delete(slot_2, image) }
}

// (anonymous namespace)::LoadCard
pub(crate) unsafe extern "C" fn anonymous_namespace_load_card(slot_2: i32) -> bool {
    unsafe { ffi::anonymous_namespace_manage_saves() && ffi::session_saves_load(slot_2) }
}

// (anonymous namespace)::AddLocal
pub(crate) unsafe extern "C" fn anonymous_namespace_add_local() -> bool {
    unsafe {
        if !ffi::anonymous_namespace_can_manage_local() {
            return false;
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_add_local_lobby_player(
                ffi::online_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c""));
                }),
            ) != (1i32.wrapping_neg() as u32)
        }
    }
}

// (anonymous namespace)::AddBot
pub(crate) unsafe extern "C" fn anonymous_namespace_add_bot() -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_add_lobby_bot(
                ffi::online_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c""));
                }),
                ffi::anonymous_namespace_menu_player_id(),
            ) != 4294967295u32
        }
    }
}

// (anonymous namespace)::OpenSlot
pub(crate) unsafe extern "C" fn anonymous_namespace_open_slot() -> bool {
    unsafe {
        ffi::online_open_lobby_slot(
            ffi::online_instance(),
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::AllowLatecomers
unsafe extern "C" fn last_match(output: Ptr) -> Ptr {
    unsafe { crate::online::lobby::party::last_into(output, ffi::online_instance()) }
}
unsafe extern "C" fn match_result(note: Ptr) {
    unsafe {
        crate::online::lobby::party::result(ffi::online_instance(), crate::text::bytes(note));
    }
}
unsafe extern "C" fn queue_rematch() -> bool {
    unsafe {
        crate::online::lobby::party::rematch(
            ffi::online_instance(),
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}
unsafe extern "C" fn party_view(output: Ptr) -> Ptr {
    unsafe { crate::online::lobby::party::view_into(output, ffi::online_instance()) }
}
unsafe extern "C" fn party_action(op: Ptr, id: u32, value: i32) -> bool {
    unsafe {
        crate::online::lobby::party::action(
            ffi::online_instance(),
            crate::text::bytes(op),
            id,
            value,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}
unsafe extern "C" fn next_round() {
    unsafe {
        crate::online::lobby::party::next_round(ffi::online_instance());
    }
}
unsafe extern "C" fn watcher_input(view: u32) -> i32 {
    unsafe { crate::online::lobby::party::input_for(ffi::online_instance(), view) }
}

pub(crate) unsafe extern "C" fn anonymous_namespace_allow_latecomers() -> bool {
    unsafe { ffi::online_lobby_allow_latecomers(ffi::online_instance()) }
}

// (anonymous namespace)::SetLatecomers
pub(crate) unsafe extern "C" fn anonymous_namespace_set_latecomers(allow: bool) -> bool {
    unsafe {
        ffi::online_set_lobby_allow_latecomers(
            ffi::online_instance(),
            allow,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::CloseHostBrowser
pub(crate) unsafe extern "C" fn anonymous_namespace_close_host_browser() {
    unsafe {
        ffi::online_close_host_browser(ffi::online_instance());
    }
}

// (anonymous namespace)::AutoAdmission
pub(crate) unsafe extern "C" fn anonymous_namespace_auto_admission() -> bool {
    unsafe { ffi::online_lobby_auto_admission(ffi::online_instance()) }
}

// (anonymous namespace)::SetAutoAdmission
pub(crate) unsafe extern "C" fn anonymous_namespace_set_auto_admission(automatic: bool) -> bool {
    unsafe {
        ffi::online_set_lobby_auto_admission(
            ffi::online_instance(),
            automatic,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::SetSlotPlayer
pub(crate) unsafe extern "C" fn anonymous_namespace_set_slot_player(
    slot_2: u32,
    player: bool,
) -> bool {
    unsafe {
        ffi::online_set_lobby_slot_player(
            ffi::online_instance(),
            slot_2,
            player,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::SwapSlots
pub(crate) unsafe extern "C" fn anonymous_namespace_swap_slots(first: u32, second: u32) -> bool {
    unsafe {
        ffi::online_swap_lobby_slots(
            ffi::online_instance(),
            first,
            second,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::CanRename
pub(crate) unsafe extern "C" fn anonymous_namespace_can_rename(id: u32) -> bool {
    unsafe {
        ffi::online_can_rename_lobby_player(
            ffi::online_instance(),
            id,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::CanStart
pub(crate) unsafe extern "C" fn anonymous_namespace_can_start() -> bool {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_single_player_setup(online) {
            return (ffi::online_can_adopt_local_session(online)
                && !(view::characters(ffi::online_lobby_map(online)).is_empty()))
                && !ffi::online_is_competitive(online);
        }
        if ((!ffi::anonymous_namespace_is_host() || !ffi::online_lobby_waiting(online))
            || view::characters(ffi::online_lobby_map(online)).is_empty())
            || ffi::online_lobby_migration_busy(online)
        {
            return false;
        }
        let players_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let players = players_storage.create(|dst| {
            crate::online::online::lobby_players(dst, online);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_peers(dst, online);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let peer: Ptr = view::cursor(begin1);
                    {
                        let mut found: bool = false;
                        {
                            let range2: Ptr = players;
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
                                        found = found
                                            || ((*player.add(PLAYER_STATE_PEER_ID).cast::<u8>()
                                                as i32)
                                                == (*peer.add(PEER_PEER_ID).cast::<u8>() as i32));
                                    }
                                }
                                view::advance_cursor(begin2, 72);
                            }
                        }
                        if !found {
                            return false;
                        }
                    }
                }
                view::advance_cursor(begin1, 152);
            }
        }
        true
    }
}

// (anonymous namespace)::Start
pub(crate) unsafe extern "C" fn anonymous_namespace_start() -> bool {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if !ffi::anonymous_namespace_can_start() {
            return false;
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            if ffi::online_single_player_setup(online) {
                ffi::online_start_single_player(
                    online,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c""));
                    }),
                )
            } else {
                ffi::online_start_lobby_game(
                    online,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c""));
                    }),
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c""));
                    }),
                    false,
                    ffi::anonymous_namespace_menu_player_id(),
                )
            }
        }
    }
}

// (anonymous namespace)::StartRandomMap
pub(crate) unsafe extern "C" fn anonymous_namespace_start_random_map(path: Ptr) -> bool {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if (!ffi::anonymous_namespace_can_start()
            || (ffi::basic_string_compare(
                ffi::online_lobby_map(online),
                0i32 as u64,
                8i32 as u64,
                c_text(c"@random:"),
            ) != 0i32))
            || view::characters(path).is_empty()
        {
            return false;
        }
        if ffi::online_single_player_setup(online) {
            ffi::online_start_single_player(online, path)
        } else {
            ffi::online_start_lobby_game(
                online,
                path,
                ffi::online_lobby_campaign(online),
                ffi::online_lobby_build(online),
                ffi::anonymous_namespace_menu_player_id(),
            )
        }
    }
}

// (anonymous namespace)::CanLeave
pub(crate) unsafe extern "C" fn anonymous_namespace_can_leave() -> bool {
    unsafe {
        let online: Ptr = ffi::online_instance();
        // Admission has not assigned a leader yet. The person trying to connect
        // must still be able to cancel instead of waiting for transport timeout.
        ((!ffi::online_is_active(online) || ffi::anonymous_namespace_is_host())
            || ffi::anonymous_namespace_can_manage_local())
            || (ffi::online_is_client(online)
                && (ffi::online_lobby_player_id_for_local_index(online, 0i32 as u32)
                    == 4294967295u32))
    }
}

// (anonymous namespace)::TryLeave
pub(crate) unsafe extern "C" fn anonymous_namespace_try_leave() -> bool {
    unsafe {
        if !ffi::anonymous_namespace_can_leave() {
            return false;
        }
        // Explicit Leave must also cancel a handoff while it is between sessions.
        ffi::online_queue_stop_multiplayer(ffi::online_instance());
        true
    }
}

// (anonymous namespace)::Leave
pub(crate) unsafe extern "C" fn anonymous_namespace_leave() {
    unsafe {
        ffi::anonymous_namespace_try_leave();
    }
}

// (anonymous namespace)::Mode
unsafe fn anonymous_namespace_mode(output: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, ffi::online_lobby_mode(ffi::online_instance()));
        output
    }
}

// (anonymous namespace)::Campaign
unsafe fn anonymous_namespace_campaign(output: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, ffi::online_lobby_campaign(ffi::online_instance()));
        output
    }
}

// (anonymous namespace)::Map
unsafe fn anonymous_namespace_map(output: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, ffi::online_lobby_map(ffi::online_instance()));
        output
    }
}

// (anonymous namespace)::LobbySaveSlot
pub(crate) unsafe extern "C" fn anonymous_namespace_lobby_save_slot() -> i32 {
    unsafe { ffi::online_lobby_save_slot(ffi::online_instance()) }
}

// (anonymous namespace)::ModeSetting
pub(crate) unsafe extern "C" fn anonymous_namespace_mode_setting(key_value: Ptr) -> i32 {
    unsafe { ffi::online_mode_setting(ffi::online_instance(), key_value) }
}

// (anonymous namespace)::TeamModeSetting
pub(crate) unsafe extern "C" fn anonymous_namespace_team_mode_setting(
    key_value: Ptr,
    team: i32,
) -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_mode_setting(
                ffi::online_instance(),
                tmp_3.create(|dst| {
                    ffi::std_add_3(
                        dst,
                        tmp.create(|dst| {
                            ffi::std_add_2(dst, key_value, c_text(c"@"));
                        }),
                        tmp_2.create(|dst| {
                            ffi::std_to_string(dst, team);
                        }),
                    );
                }),
            )
        }
    }
}

// (anonymous namespace)::SetTeamModeSetting
pub(crate) unsafe extern "C" fn anonymous_namespace_set_team_mode_setting(
    key_value: Ptr,
    team: i32,
    value: i32,
) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_set_mode_setting(
                ffi::online_instance(),
                tmp_3.create(|dst| {
                    ffi::std_add_3(
                        dst,
                        tmp.create(|dst| {
                            ffi::std_add_2(dst, key_value, c_text(c"@"));
                        }),
                        tmp_2.create(|dst| {
                            ffi::std_to_string(dst, team);
                        }),
                    );
                }),
                value,
                ffi::anonymous_namespace_menu_player_id(),
            )
        }
    }
}

// (anonymous namespace)::SetModeSetting
pub(crate) unsafe extern "C" fn anonymous_namespace_set_mode_setting(
    key_value: Ptr,
    value: i32,
) -> bool {
    unsafe {
        ffi::online_set_mode_setting(
            ffi::online_instance(),
            key_value,
            value,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::Build
pub(crate) unsafe extern "C" fn anonymous_namespace_build() -> bool {
    unsafe { ffi::online_lobby_build(ffi::online_instance()) }
}

// (anonymous namespace)::HonourMode
pub(crate) unsafe extern "C" fn anonymous_namespace_honour_mode() -> bool {
    unsafe { ffi::online_lobby_honour_mode(ffi::online_instance()) }
}

// (anonymous namespace)::SetHonourMode
pub(crate) unsafe extern "C" fn anonymous_namespace_set_honour_mode(enabled: bool) -> bool {
    unsafe {
        ffi::online_set_lobby_honour_mode(
            ffi::online_instance(),
            enabled,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::AllowAllPause
pub(crate) unsafe extern "C" fn anonymous_namespace_allow_all_pause() -> bool {
    unsafe { ffi::online_lobby_allow_all_pause(ffi::online_instance()) }
}

// (anonymous namespace)::ForceTeams
pub(crate) unsafe extern "C" fn anonymous_namespace_force_teams() -> bool {
    unsafe { ffi::online_lobby_force_teams(ffi::online_instance()) }
}

// (anonymous namespace)::CampaignTeamAffiliation
pub(crate) unsafe extern "C" fn anonymous_namespace_campaign_team_affiliation(
    output: Ptr,
    team: i32,
) -> Ptr {
    unsafe {
        ffi::online_campaign_team_affiliation(output, ffi::online_instance(), team);
        output
    }
}

// (anonymous namespace)::SetForceTeams
pub(crate) unsafe extern "C" fn anonymous_namespace_set_force_teams(force: bool) -> bool {
    unsafe {
        ffi::online_set_lobby_force_teams(
            ffi::online_instance(),
            force,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::HostControlsTeams
pub(crate) unsafe extern "C" fn anonymous_namespace_host_controls_teams() -> bool {
    unsafe { ffi::online_lobby_host_controls_teams(ffi::online_instance()) }
}

// (anonymous namespace)::SetHostControlsTeams
pub(crate) unsafe extern "C" fn anonymous_namespace_set_host_controls_teams(
    controls: bool,
) -> bool {
    unsafe {
        ffi::online_set_lobby_host_controls_teams(
            ffi::online_instance(),
            controls,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::CanSetTeam
pub(crate) unsafe extern "C" fn anonymous_namespace_can_set_team(id: u32) -> bool {
    unsafe {
        if let Some(result) = crate::online::lobby::team_changes::menu(
            ffi::online_instance(),
            ffi::anonymous_namespace_menu_local_player(),
            id,
            None,
        ) {
            return result;
        }
        ffi::online_can_set_lobby_team(
            ffi::online_instance(),
            id,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::CanSetHandicap
pub(crate) unsafe extern "C" fn anonymous_namespace_can_set_handicap(id: u32) -> bool {
    unsafe {
        ffi::friendly_progression_can_set_handicap(ffi::anonymous_namespace_menu_player_id(), id)
    }
}

// (anonymous namespace)::SetHandicap
pub(crate) unsafe extern "C" fn anonymous_namespace_set_handicap(id: u32, enabled: bool) -> bool {
    unsafe {
        ffi::friendly_progression_set_handicap(
            ffi::anonymous_namespace_menu_player_id(),
            id,
            enabled,
        )
    }
}

// (anonymous namespace)::CanPromoteHost
pub(crate) unsafe extern "C" fn anonymous_namespace_can_promote_host(id: u32) -> bool {
    unsafe {
        ffi::online_can_promote_lobby_host(
            ffi::online_instance(),
            id,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::PromoteHost
pub(crate) unsafe extern "C" fn anonymous_namespace_promote_host(id: u32) -> bool {
    unsafe {
        ffi::online_promote_lobby_host(
            ffi::online_instance(),
            id,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::CanPromoteLeader
pub(crate) unsafe extern "C" fn anonymous_namespace_can_promote_leader(id: u32) -> bool {
    unsafe {
        ffi::online_can_promote_lobby_leader(
            ffi::online_instance(),
            id,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::PromoteLeader
pub(crate) unsafe extern "C" fn anonymous_namespace_promote_leader(id: u32) -> bool {
    unsafe {
        ffi::online_promote_lobby_leader(
            ffi::online_instance(),
            id,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::MigrationStatus
unsafe fn anonymous_namespace_migration_status(output: Ptr) -> Ptr {
    unsafe {
        ffi::online_lobby_migration_status(output, ffi::online_instance());
        output
    }
}

// (anonymous namespace)::MigrationBusy
pub(crate) unsafe extern "C" fn anonymous_namespace_migration_busy() -> bool {
    unsafe { ffi::online_lobby_migration_busy(ffi::online_instance()) }
}

// (anonymous namespace)::AssignedTeam
pub(crate) unsafe extern "C" fn anonymous_namespace_assigned_team(avatar: i32) -> i32 {
    unsafe { ffi::online_assigned_mode_team(ffi::online_instance(), avatar) }
}

// (anonymous namespace)::ApplyRespawnTeam
pub(crate) unsafe extern "C" fn anonymous_namespace_apply_respawn_team(avatar: i32) -> i32 {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let seat_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let seat = seat_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        if ((avatar >= 0i32) && ffi::online_is_hosting(online))
            && ffi::online_try_get_player_state(online, seat, avatar)
        {
            ffi::online_commit_respawn_team(
                online,
                *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
            );
        }
        ffi::online_assigned_mode_team(online, avatar)
    }
}

// (anonymous namespace)::AssignTeams
pub(crate) unsafe extern "C" fn anonymous_namespace_assign_teams(avatars: Ptr, teams: Ptr) -> bool {
    unsafe {
        if !(ffi::online_is_hosting(ffi::online_instance()))
            || (ffi::c_script_array_get_size(avatars) != ffi::c_script_array_get_size(teams))
        {
            return false;
        }
        let assignments_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let assignments = assignments_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let mut i: u32 = 0i32 as u32;
            while i < ffi::c_script_array_get_size(avatars) {
                {
                    ffi::vector_emplace_back(
                        assignments,
                        ffi::c_script_array_at_2(avatars, i),
                        ffi::c_script_array_at_2(teams, i),
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
        ffi::online_assign_mode_teams(ffi::online_instance(), assignments)
    }
}

// (anonymous namespace)::Layout
pub(crate) unsafe extern "C" fn anonymous_namespace_layout() -> i32 {
    unsafe { ffi::online_lobby_layout(ffi::online_instance()) as i32 }
}

// (anonymous namespace)::SetSelection
pub(crate) unsafe extern "C" fn anonymous_namespace_set_selection(
    mode: Ptr,
    campaign: Ptr,
    map: Ptr,
    build: bool,
    layout: i32,
) -> bool {
    unsafe {
        ffi::online_set_lobby_selection(
            ffi::online_instance(),
            mode,
            campaign,
            map,
            build,
            ffi::anonymous_namespace_menu_player_id(),
            layout,
        )
    }
}

// (anonymous namespace)::SetName
pub(crate) unsafe extern "C" fn anonymous_namespace_set_name(id: u32, name: Ptr) -> bool {
    unsafe {
        if !(ffi::online_rename_lobby_player(
            ffi::online_instance(),
            id,
            name,
            ffi::anonymous_namespace_menu_player_id(),
        )) {
            return false;
        }
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_local_player_states(dst, ffi::online_instance());
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let p: Ptr = view::cursor(begin1);
                    {
                        if (*p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() == id)
                            && (*p.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() == (0i32 as u32))
                        {
                            {
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::string_variant_assign_2(
                                    ffi::config_get_ref(
                                        ffi::global_config(),
                                        c_text(c"playername"),
                                    ),
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string_2(dst, name);
                                    }),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        true
    }
}

// (anonymous namespace)::SetRespawnTeam
pub(crate) unsafe extern "C" fn anonymous_namespace_set_respawn_team(id: u32, team: i32) -> bool {
    unsafe {
        if let Some(result) = crate::online::lobby::team_changes::menu(
            ffi::online_instance(),
            ffi::anonymous_namespace_menu_local_player(),
            id,
            Some(team),
        ) {
            return result;
        }
        ffi::online_set_lobby_team(
            ffi::online_instance(),
            id,
            team,
            ffi::anonymous_namespace_menu_player_id(),
            true,
        )
    }
}

// (anonymous namespace)::SetTeam
pub(crate) unsafe extern "C" fn anonymous_namespace_set_team(id: u32, team: i32) -> bool {
    unsafe {
        ffi::online_set_lobby_team_2(
            ffi::online_instance(),
            id,
            team,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::AIStyle
pub(crate) unsafe extern "C" fn anonymous_namespace_ai_style() -> i32 {
    unsafe { ffi::online_lobby_ai_style(ffi::online_instance()) }
}

// (anonymous namespace)::SetAIStyle
pub(crate) unsafe extern "C" fn anonymous_namespace_set_ai_style(choice: i32) -> bool {
    unsafe {
        ffi::online_set_lobby_ai_style(
            ffi::online_instance(),
            4294967295u32,
            choice,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::SetBotAIStyle
pub(crate) unsafe extern "C" fn anonymous_namespace_set_bot_ai_style(id: u32, choice: i32) -> bool {
    unsafe {
        (id != 4294967295u32)
            && ffi::online_set_lobby_ai_style(
                ffi::online_instance(),
                id,
                choice,
                ffi::anonymous_namespace_menu_player_id(),
            )
    }
}

// (anonymous namespace)::BotUsesPvP
pub(crate) unsafe extern "C" fn anonymous_namespace_bot_uses_pv_p(id: u32) -> bool {
    unsafe { ffi::online_lobby_bot_uses_pv_p(ffi::online_instance(), id) }
}

// (anonymous namespace)::SetBotDifficulty
pub(crate) unsafe extern "C" fn anonymous_namespace_set_bot_difficulty(
    id: u32,
    choice: i32,
) -> bool {
    unsafe {
        ffi::online_set_lobby_bot_difficulty(
            ffi::online_instance(),
            id,
            choice,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::SetScreen
pub(crate) unsafe extern "C" fn anonymous_namespace_set_screen(id: u32, screen: i32) -> bool {
    unsafe {
        ffi::anonymous_namespace_can_manage_local()
            && ffi::online_set_lobby_screen(
                ffi::online_instance(),
                id,
                screen,
                ffi::anonymous_namespace_menu_player_id(),
            )
    }
}

// (anonymous namespace)::SetAllowAllPause
pub(crate) unsafe extern "C" fn anonymous_namespace_set_allow_all_pause(allowed: bool) -> bool {
    unsafe {
        ffi::online_set_lobby_allow_all_pause(
            ffi::online_instance(),
            allowed,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::CanRemove
pub(crate) unsafe extern "C" fn anonymous_namespace_can_remove(id: u32) -> bool {
    unsafe {
        ffi::online_can_remove_lobby_player(
            ffi::online_instance(),
            id,
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::Remove
pub(crate) unsafe extern "C" fn anonymous_namespace_remove(id: u32) -> bool {
    unsafe {
        ffi::anonymous_namespace_can_remove(id)
            && ffi::online_remove_lobby_player(
                ffi::online_instance(),
                id,
                ffi::anonymous_namespace_menu_player_id(),
            )
    }
}

// (anonymous namespace)::EndGame
pub(crate) unsafe extern "C" fn anonymous_namespace_end_game() -> bool {
    if let Some(result) = crate::timeline::views::request_end() {
        return result;
    }
    unsafe {
        ffi::online_end_lobby_game(
            ffi::online_instance(),
            ffi::anonymous_namespace_menu_player_id(),
        )
    }
}

// (anonymous namespace)::SetJoinInputEnabled
pub(crate) extern "C" fn anonymous_namespace_set_join_input_enabled(enabled: bool) {
    ffi::JOIN_INPUT_ENABLED.set(enabled);
}

// (anonymous namespace)::MenuLocalPlayer
pub(crate) unsafe extern "C" fn anonymous_namespace_menu_local_player() -> u32 {
    unsafe {
        {
            let menu: Ptr = ffi::player_menu_ui_current();
            if !menu.is_null() {
                {
                    return crate::math::scalar::maximum::<i32>(
                        0i32,
                        (menu.add(CONTEXT_LOCAL_INDEX)).cast::<i32>().read(),
                    ) as u32;
                }
            }
        }
        let engine: Ptr = ffi::engine_instance();
        if ((*engine
            .add(ENGINE_CURRENT_ENGINE_STATE)
            .add(ENGINE_STATE_TYPE)
            .cast::<u32>() as i32)
            != (K_ENGINE_SCRIPTABLE_UI_STATE as i32))
            && (*engine.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() >= 0i32)
        {
            let logical: i32 = ffi::input_local_player_index_for_input_id(
                ffi::input_instance(),
                *engine.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>(),
            );
            if logical >= 0i32 {
                return logical as u32;
            }
        }
        // controller.as stores the logical owner, unlike the engine's actual
        // input ID. These differ after removing a seat or allocating remote slots.
        let count: i32 = {
            crate::math::scalar::maximum::<u32>(
                1u32,
                ffi::input_get_num_local_players(ffi::input_instance()),
            ) as i32
        };
        {
            crate::math::scalar::maximum::<i32>(
                0i32,
                crate::math::scalar::minimum::<i32>(
                    count.wrapping_sub(1i32),
                    crate::internal::config::lookup::integer("controller_menu_owner"),
                ),
            ) as u32
        }
    }
}

// (anonymous namespace)::CurrentInputID
pub(crate) unsafe extern "C" fn anonymous_namespace_current_input_id() -> i32 {
    unsafe {
        ffi::input_get_local_player_input_id(
            ffi::input_instance(),
            ffi::anonymous_namespace_menu_local_player(),
        )
    }
}

// (anonymous namespace)::MultipleHumans
pub(crate) unsafe extern "C" fn anonymous_namespace_multiple_humans() -> bool {
    unsafe { ffi::online_has_multiple_lobby_humans(ffi::online_instance()) }
}

// (anonymous namespace)::CanPause
pub(crate) unsafe extern "C" fn anonymous_namespace_can_pause() -> bool {
    unsafe {
        let local: u32 = ffi::anonymous_namespace_menu_local_player();
        if crate::timeline::views::linked() && !ffi::player_menu_ui_current().is_null() {
            return crate::timeline::views::can_pause(local);
        }
        let online: Ptr = ffi::online_instance();
        if ffi::online_is_active(online) {
            ffi::online_lobby_allow_all_pause(online)
                || ffi::online_is_lobby_host(
                    online,
                    ffi::online_lobby_player_id_for_local_index(online, local),
                )
        } else {
            local == (0i32 as u32)
        }
    }
}

// (anonymous namespace)::SetPaused
pub(crate) unsafe extern "C" fn anonymous_namespace_set_paused(paused: bool) -> bool {
    unsafe {
        if !ffi::anonymous_namespace_can_pause() {
            return false;
        }
        if ffi::online_is_active(ffi::online_instance()) {
            return ffi::online_request_pause(
                ffi::online_instance(),
                ffi::anonymous_namespace_menu_local_player(),
                paused,
            );
        }
        *ffi::engine_instance()
            .add(ENGINE_USER_PAUSED)
            .cast::<bool>() = paused;
        ffi::engine_commit_pause(ffi::engine_instance());
        true
    }
}

// (anonymous namespace)::Players
pub(crate) unsafe extern "C" fn anonymous_namespace_players(output: Ptr) -> Ptr {
    unsafe {
        let players_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let players = players_storage.create(|dst| {
            (if ffi::online_is_active(ffi::online_instance()) {
                crate::online::online::lobby_players(dst, ffi::online_instance())
            } else {
                ffi::online_get_local_player_states(dst, ffi::online_instance())
            });
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_sort(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(players).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(players).last);
                }),
                tmp_3.create(|dst| {
                    {
                        zero_bytes(dst, 1);
                    };
                }),
            );
        }
        ffi::init_vector_2(output, players);
        output
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_players_callback(
    _environment: Ptr,
    a: Ptr,
    b: Ptr,
) -> bool {
    unsafe {
        {
            if (*a.add(PLAYER_STATE_IS_BOT).cast::<bool>() as i32)
                != (*b.add(PLAYER_STATE_IS_BOT).cast::<bool>() as i32)
            {
                return !(*a.add(PLAYER_STATE_IS_BOT).cast::<bool>());
            }
            if *a.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                return *a.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                    < *b.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
            }
            if (*a.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                != (*b.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
            {
                return ((*a.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32) == 255i32)
                    || (((*b.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32) != 255i32)
                        && ((*a.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                            < (*b.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)));
            }
            *a.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
                < *b.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
        }
    }
}

// (anonymous namespace)::PlayerArray
pub(crate) unsafe extern "C" fn anonymous_namespace_player_array() -> Ptr {
    unsafe {
        let engine: Ptr = ffi::as_i_script_context_get_engine(ffi::as_get_active_context());
        let array: Ptr = ffi::c_script_array_create(
            ffi::as_i_script_engine_get_type_info_by_decl(engine, c_text(c"array<LobbyPlayer>")),
            0i32 as u32,
        );
        let online: Ptr = ffi::online_instance();
        let players_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let players = players_storage.create(|dst| {
            ffi::anonymous_namespace_players(dst);
        });
        let slots_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let slots = slots_storage.create(|dst| {
            (if ffi::online_is_active(online) {
                {
                    ffi::online_get_lobby_slots(dst, online);
                }
            } else {
                ffi::init_vector_3(dst)
            });
        });
        if view::elements::<104>(slots).is_empty() {
            {
                let range2: Ptr = players;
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
                            let slot_2_storage =
                                std::pin::pin!(Storage::<104>::new(Some(ffi::drop_lobby_slot)));
                            let slot_2 = slot_2_storage.create(|dst| {
                                ffi::init_lobby_slot(dst);
                            });
                            *slot_2.add(LOBBY_SLOT_ID).cast::<u32>() =
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
                            ffi::basic_string_assign_3(
                                slot_2.add(LOBBY_SLOT_NAME),
                                player.add(PLAYER_STATE_PLAYERNAME),
                            );
                            *slot_2.add(LOBBY_SLOT_TEAM).cast::<i32>() =
                                *player.add(PLAYER_STATE_TEAM).cast::<i32>();
                            *slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>() =
                                *player.add(PLAYER_STATE_IS_BOT).cast::<bool>();
                            *slot_2.add(LOBBY_SLOT_ORDER).cast::<u32>() =
                                (view::elements::<104>(slots).len()).wrapping_add(1i32 as u64)
                                    as u32;
                            ffi::vector_push_back(slots, slot_2);
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
        }
        {
            let range1: Ptr = slots;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<104>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<104>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let slot_3: Ptr = view::cursor(begin1);
                    {
                        let row_storage =
                            std::pin::pin!(Storage::<120>::new(Some(ffi::drop_lobby_player)));
                        let row = row_storage.create(|dst| {
                            ffi::init_lobby_player(dst);
                        });
                        *row.add(LOBBY_PLAYER_ID).cast::<u32>() =
                            *slot_3.add(LOBBY_SLOT_ID).cast::<u32>();
                        ffi::basic_string_assign_3(
                            row.add(LOBBY_PLAYER_SLOT_UID),
                            slot_3.add(LOBBY_SLOT_UID),
                        );
                        *row.add(LOBBY_PLAYER_SLOT_INDEX).cast::<i32>() =
                            *slot_3.add(LOBBY_SLOT_ORDER).cast::<u32>() as i32;
                        *row.add(LOBBY_PLAYER_TEAM_RESERVED).cast::<bool>() =
                            *slot_3.add(LOBBY_SLOT_TEAM_RESERVED).cast::<bool>();
                        ffi::basic_string_assign_3(
                            row.add(LOBBY_PLAYER_NAME),
                            slot_3.add(LOBBY_SLOT_NAME),
                        );
                        *row.add(LOBBY_PLAYER_TEAM).cast::<i32>() = {
                            let place = row.add(LOBBY_PLAYER_LOBBY_TEAM);
                            *place.cast::<i32>() = *slot_3.add(LOBBY_SLOT_TEAM).cast::<i32>();
                            *place.cast::<i32>()
                        };
                        *row.add(LOBBY_PLAYER_BOT).cast::<bool>() =
                            *slot_3.add(LOBBY_SLOT_IS_BOT).cast::<bool>();
                        *row.add(LOBBY_PLAYER_BOT_AI).cast::<i32>() =
                            *slot_3.add(LOBBY_SLOT_BOT_AI).cast::<i32>();
                        *row.add(LOBBY_PLAYER_BOT_DIFFICULTY).cast::<i32>() =
                            *slot_3.add(LOBBY_SLOT_BOT_DIFFICULTY).cast::<i32>();
                        *row.add(LOBBY_PLAYER_NEXT_TEAM).cast::<i32>() =
                            *slot_3.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>();
                        let occupied_storage = std::pin::pin!(Storage::<8>::new(None));
                        let occupied = {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            occupied_storage.create(|dst| {
                                ffi::std_find_if_2(
                                    dst,
                                    tmp.create(|dst| {
                                        view::set_pointer(dst, view::elements::<72>(players).first);
                                    }),
                                    tmp_2.create(|dst| {
                                        view::set_pointer(dst, view::elements::<72>(players).last);
                                    }),
                                    tmp_3.create(|dst| {
                                        {
                                            zero_bytes(dst, 8);
                                            *dst.add(0).cast::<Ptr>() = slot_3;
                                        };
                                    }),
                                );
                            })
                        };
                        {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            *row.add(LOBBY_PLAYER_PLACEHOLDER).cast::<bool>() =
                                view::cursor(occupied)
                                    == view::cursor(tmp_4.create(|dst| {
                                        view::set_pointer(dst, view::elements::<72>(players).last);
                                    }));
                        }
                        *row.add(LOBBY_PLAYER_CONNECTED).cast::<bool>() =
                            !(*row.add(LOBBY_PLAYER_PLACEHOLDER).cast::<bool>())
                                && *view::cursor(occupied)
                                    .add(PLAYER_STATE_CONNECTED)
                                    .cast::<bool>();
                        *row.add(LOBBY_PLAYER_LOCAL_INDEX).cast::<i32>() = 1i32.wrapping_neg();
                        if !(*row.add(LOBBY_PLAYER_PLACEHOLDER).cast::<bool>()) {
                            let player_2: Ptr = view::cursor(occupied);
                            ffi::basic_string_assign_3(
                                row.add(LOBBY_PLAYER_NAME),
                                player_2.add(PLAYER_STATE_PLAYERNAME),
                            );
                            *row.add(LOBBY_PLAYER_LOCAL_INDEX).cast::<i32>() =
                                if *player_2.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                                    1i32.wrapping_neg()
                                } else {
                                    *player_2.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as i32
                                };
                            *row.add(LOBBY_PLAYER_LOCAL).cast::<bool>() =
                                !(*player_2.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                    && ((*player_2.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                                        == (ffi::online_local_peer_id(online) as i32));
                            *row.add(LOBBY_PLAYER_HOST).cast::<bool>() =
                                !(*player_2.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                    && ffi::online_is_lobby_host(
                                        online,
                                        *player_2.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                    );
                            *row.add(LOBBY_PLAYER_LEADER).cast::<bool>() =
                                !(*player_2.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                    && ffi::online_is_lobby_leader(
                                        online,
                                        *player_2.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                    );
                            let assigned: i32 = ffi::online_assigned_mode_team(
                                online,
                                *player_2.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            );
                            *row.add(LOBBY_PLAYER_TEAM).cast::<i32>() =
                                if !ffi::online_lobby_waiting(online) {
                                    if assigned > 0i32 {
                                        assigned
                                    } else {
                                        if ffi::online_uses_lobby_teams(online) {
                                            *player_2.add(PLAYER_STATE_TEAM).cast::<i32>()
                                        } else {
                                            1i32
                                        }
                                    }
                                } else {
                                    *player_2.add(PLAYER_STATE_TEAM).cast::<i32>()
                                };
                            *row.add(LOBBY_PLAYER_SCREEN).cast::<i32>() =
                                if *row.add(LOBBY_PLAYER_LOCAL).cast::<bool>() {
                                    *player_2.add(PLAYER_STATE_SCREEN).cast::<i32>()
                                } else {
                                    0i32
                                };
                        }
                        ffi::c_script_array_insert_last(array, row);
                    }
                }
                view::advance_cursor(begin1, 104);
            }
        }
        array
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_player_array_callback(
    environment: Ptr,
    p: Ptr,
) -> bool {
    unsafe {
        let slot_2 = *environment.add(0).cast::<Ptr>();
        *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() == *slot_2.add(LOBBY_SLOT_ID).cast::<u32>()
    }
}

// (anonymous namespace)::Revision
pub(crate) unsafe extern "C" fn anonymous_namespace_revision() -> u32 {
    unsafe {
        let state_storage =
            std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
        let state = state_storage.create(|dst| {
            ffi::init_basic_ostringstream(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_ostream_append(
                ffi::std_append_2(
                    ffi::basic_ostream_append_2(
                        ffi::std_append_2(
                            ffi::std_append(
                                ffi::std_append_2(
                                    ffi::basic_ostream_append_2(
                                        ffi::std_append_2(
                                            ffi::basic_ostream_append_2(
                                                ffi::std_append_2(
                                                    ffi::basic_ostream_append(
                                                        ffi::std_append_2(
                                                            ffi::basic_ostream_append_2(
                                                                ffi::std_append_2(
                                                                    ffi::basic_ostream_append_2(
                                                                        ffi::std_append_2(
                                                                            ffi::basic_ostream_append_2(
                                                                                ffi::std_append_2(
                                                                                    ffi::basic_ostream_append(
                                                                                        ffi::std_append_2(
                                                                                            ffi::std_append(
                                                                                                ffi::std_append_2(
                                                                                                    ffi::std_append(
                                                                                                        ffi::std_append_2(
                                                                                                            ffi::std_append(state, tmp.create(|dst|{anonymous_namespace_mode(dst);})),
                                                                                                             124i8
                                                                                                        ),
                                                                                                         tmp_2.create(|dst|{anonymous_namespace_campaign(dst);})
                                                                                                    ),
                                                                                                     124i8
                                                                                                ),
                                                                                                 tmp_3.create(|dst|{anonymous_namespace_map(dst);})
                                                                                            ),
                                                                                             124i8
                                                                                        ),
                                                                                         ffi::anonymous_namespace_layout()
                                                                                    ),
                                                                                     124i8
                                                                                ),
                                                                                 ffi::anonymous_namespace_build()
                                                                            ),
                                                                             124i8
                                                                        ),
                                                                         ffi::anonymous_namespace_allow_all_pause()
                                                                    ),
                                                                     124i8
                                                                ),
                                                                 ffi::anonymous_namespace_honour_mode()
                                                            ),
                                                             124i8
                                                        ),
                                                         ffi::anonymous_namespace_ai_style()
                                                    ),
                                                     124i8
                                                ),
                                                 ffi::anonymous_namespace_force_teams()
                                            ),
                                             124i8
                                        ),
                                         ffi::anonymous_namespace_host_controls_teams()
                                    ),
                                     124i8
                                ),
                                 tmp_4.create(|dst|{anonymous_namespace_migration_status(dst);})
                            ),
                             124i8
                        ),
                         ffi::anonymous_namespace_migration_busy()
                    ),
                     124i8
                ),
                 ffi::online_lobby_save_slot(ffi::online_instance())
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp_5.create(|dst| {
                ffi::anonymous_namespace_players(dst);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        ffi::basic_ostream_append_2(
                            ffi::std_append_2(
                                ffi::basic_ostream_append(
                                    ffi::std_append_2(
                                        ffi::basic_ostream_append_2(
                                            ffi::std_append_2(
                                                ffi::basic_ostream_append_2(
                                                    ffi::std_append_2(
                                                        ffi::basic_ostream_append_2(
                                                            ffi::std_append_2(
                                                                ffi::basic_ostream_append(
                                                                    ffi::std_append_2(
                                                                        ffi::basic_ostream_append(
                                                                            ffi::std_append_2(
                                                                                ffi::std_append(
                                                                                    ffi::std_append_2(
                                                                                        ffi::basic_ostream_append_3(
                                                                                            ffi::std_append_2(
                                                                                                ffi::std_append_3(
                                                                                                    ffi::std_append_2(
                                                                                                        ffi::basic_ostream_append_3(
                                                                                                            ffi::std_append_2(state, 124i8),
                                                                                                             *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                                                                                        ),
                                                                                                         58i8
                                                                                                    ),
                                                                                                     *player.add(PLAYER_STATE_PEER_ID).cast::<u8>()
                                                                                                ),
                                                                                                 58i8
                                                                                            ),
                                                                                             *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
                                                                                        ),
                                                                                         58i8
                                                                                    ),
                                                                                     player.add(PLAYER_STATE_PLAYERNAME)
                                                                                ),
                                                                                 58i8
                                                                            ),
                                                                             *player.add(PLAYER_STATE_TEAM).cast::<i32>()
                                                                        ),
                                                                         58i8
                                                                    ),
                                                                     *player.add(PLAYER_STATE_SCREEN).cast::<i32>()
                                                                ),
                                                                 58i8
                                                            ),
                                                             *player.add(PLAYER_STATE_CONNECTED).cast::<bool>()
                                                        ),
                                                         58i8
                                                    ),
                                                     ffi::online_is_lobby_host(
                                                        ffi::online_instance(),
                                                         *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                                    )
                                                ),
                                                 58i8
                                            ),
                                             ffi::online_is_lobby_leader(
                                                ffi::online_instance(),
                                                 *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                            )
                                        ),
                                         58i8
                                    ),
                                     ffi::online_assigned_mode_team(
                                        ffi::online_instance(),
                                         *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
                                    )
                                ),
                                 58i8
                            ),
                             *player.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                        );
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        ffi::basic_ostream_append_2(
            ffi::std_append_2(
                ffi::basic_ostream_append_2(
                    ffi::std_append_2(state, 124i8),
                    ffi::online_lobby_auto_admission(ffi::online_instance()),
                ),
                124i8,
            ),
            ffi::anonymous_namespace_allow_latecomers(),
        );
        let net: Ptr = ffi::online_instance();
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_append(
                ffi::std_append_2(state, 124i8),
                tmp_6.create(|dst| {
                    ffi::pv_p_rules_selected(dst);
                }),
            );
        }
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            found_storage.create(|dst| {
                ffi::map_find(
                    dst,
                    net.add(ONLINE_MODE_SETTINGS),
                    tmp_7.create(|dst| {
                        ffi::online_mode_settings_key(dst, net);
                    }),
                );
            })
        };
        if {
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                found,
                tmp_8.create(|dst| {
                    ffi::map_end(dst, net.add(ONLINE_MODE_SETTINGS));
                }),
            )
        } {
            {
                let range2: Ptr = ffi::rb_tree_const_iterator_get(found).add(PAIR_SECOND);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end_2(dst, range2);
                });
                while ffi::std_different_4(begin2, end2) {
                    {
                        let setting: Ptr = ffi::rb_tree_const_iterator_star(begin2);
                        {
                            ffi::basic_ostream_append(
                                ffi::std_append_2(
                                    ffi::std_append(
                                        ffi::std_append_2(state, 124i8),
                                        setting.add(PAIR_FIRST),
                                    ),
                                    58i8,
                                ),
                                *setting.add(PAIR_SECOND_2).cast::<i32>(),
                            );
                        }
                    }
                    ffi::rb_tree_const_iterator_next(begin2);
                }
            }
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            let range1_2: Ptr = tmp_9.create(|dst| {
                ffi::online_get_lobby_slots(dst, ffi::online_instance());
            });
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<104>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<104>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let slot_2: Ptr = view::cursor(begin1_2);
                    {
                        ffi::basic_ostream_append(
                            ffi::std_append_2(
                                ffi::basic_ostream_append(
                                    ffi::std_append_2(
                                        ffi::basic_ostream_append(
                                            ffi::std_append_2(
                                                ffi::basic_ostream_append_2(
                                                    ffi::std_append_2(
                                                        ffi::basic_ostream_append(
                                                            ffi::std_append_2(
                                                                ffi::std_append(
                                                                    ffi::std_append_2(
                                                                        ffi::std_append(
                                                                            ffi::std_append_2(
                                                                                ffi::basic_ostream_append_3(
                                                                                    ffi::std_append_2(state, 124i8),
                                                                                     *slot_2.add(LOBBY_SLOT_ID).cast::<u32>()
                                                                                ),
                                                                                 58i8
                                                                            ),
                                                                             slot_2.add(LOBBY_SLOT_UID)
                                                                        ),
                                                                         58i8
                                                                    ),
                                                                     slot_2.add(LOBBY_SLOT_NAME)
                                                                ),
                                                                 58i8
                                                            ),
                                                             *slot_2.add(LOBBY_SLOT_TEAM).cast::<i32>()
                                                        ),
                                                         58i8
                                                    ),
                                                     *slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>()
                                                ),
                                                 58i8
                                            ),
                                             *slot_2.add(LOBBY_SLOT_BOT_DIFFICULTY).cast::<i32>()
                                        ),
                                         58i8
                                    ),
                                     *slot_2.add(LOBBY_SLOT_BOT_AI).cast::<i32>()
                                ),
                                 58i8
                            ),
                             *slot_2.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>()
                        );
                    }
                }
                view::advance_cursor(begin1_2, 104);
            }
        }
        {
            let storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let contents = storage.create(|dst| ffi::basic_ostringstream_str(dst, state));
            view::hash::Key::Text.code(contents) as u32
        }
    }
}

// (anonymous namespace)::DeviceIdentity
pub(crate) unsafe extern "C" fn anonymous_namespace_device_identity(
    output: Ptr,
    joystick: Ptr,
) -> Ptr {
    let id = crate::utility::desktop::identity(joystick);
    unsafe { crate::text::from_c(output, id.as_ptr().cast_mut().cast()) };
    output
}

// (anonymous namespace)::CaptureRoleDevice
pub(crate) unsafe extern "C" fn anonymous_namespace_capture_role_device(
    keep_choice: bool,
    keyboard_submit: bool,
) {
    unsafe {
        if ffi::online_is_active(ffi::online_instance())
            || (keep_choice && ffi::ROLE_DEVICE_PENDING.get())
        {
            return;
        }
        let input: Ptr = ffi::input_instance();
        let navigation = crate::gui::controls::inspect(|ui| {
            let state = &ui.state;
            (state.nav_activate_id != 0 && state.nav_activate_id == state.last_item_data)
                .then_some(state.nav_input_source == IM_GUI_INPUT_SOURCE_GAMEPAD as i32)
        })
        .flatten();
        let pad = !keyboard_submit
            && navigation.unwrap_or_else(|| {
                // Script IMGUI buttons are delivered on release.
                crate::user_input::input::input_get_menu_input_source(input, 0) == 2
            });
        ROLE_CONTROLLER.set(1i32.wrapping_neg());
        ffi::basic_string_clear(ffi::global_role_controller_identity());
        if pad {
            let mut newest: u64 = 0i32 as u64;
            {
                let range2: Ptr = ffi::input_get_open_joysticks(input);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end_3(dst, range2);
                });
                while ffi::std_different_5(begin2, end2) {
                    {
                        let entry: Ptr = ffi::rb_tree_iterator_star(begin2);
                        {
                            let joystick: Ptr =
                                (ffi::reference_counter_get_const(entry.add(PAIR_SECOND_3)))
                                    .add(JOYSTICK_STRUCT_JOYSTICK);
                            if ffi::joystick_last_menu_press(joystick) > newest {
                                newest = ffi::joystick_last_menu_press(joystick);
                                ROLE_CONTROLLER.set(*entry.add(PAIR_FIRST_2).cast::<i32>());
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_assign_2(
                                        ffi::global_role_controller_identity(),
                                        tmp_2.create(|dst| {
                                            ffi::anonymous_namespace_device_identity(
                                                dst,
                                                *((ffi::reference_counter_get_const(
                                                    entry.add(PAIR_SECOND_3),
                                                ))
                                                .add(JOYSTICK_STRUCT_SDL_JOYSTICK))
                                                .cast::<Ptr>(),
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2);
                }
            }
        }
        ffi::ROLE_DEVICE_PENDING.set(true);
        ffi::online_reset_local_party_for_role(ffi::online_instance());
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"controller_menu_owner")),
            0i32,
        );
    }
}

// (anonymous namespace)::NotifyDevice
pub(crate) unsafe extern "C" fn anonymous_namespace_notify_device(
    local_index: u32,
    connected: bool,
) {
    // Linked input devices are presentation-local. Reconnecting a pad must
    // not change a simulated player's identity or server connection.
    if crate::timeline::views::linked() {
        return;
    }
    unsafe {
        let online: Ptr = ffi::online_instance();
        if !ffi::online_is_active(online) {
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_local_player_states(dst, online);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if (*player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() != local_index)
                            || ((*player.add(PLAYER_STATE_CONNECTED).cast::<bool>() as i32)
                                == (connected as i32))
                        {
                            break 'body_1;
                        }
                        let request_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let request = request_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at(request, c_text(c"action")),
                                tmp_2.create(|dst| {
                                    ffi::init_value_2(dst, c_text(c"device"));
                                }),
                            );
                        }
                        {
                            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at(request, c_text(c"id")),
                                tmp_3.create(|dst| {
                                    ffi::init_value_3(
                                        dst,
                                        *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at(request, c_text(c"connected")),
                                tmp_4.create(|dst| {
                                    ffi::init_value_4(dst, connected);
                                }),
                            );
                        }
                        let payload_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let payload = {
                            payload_storage.create(|dst| {
                                ffi::fast_writer_write(dst, request);
                            })
                        };
                        if ffi::online_is_hosting(online) {
                            ffi::online_receive_lobby_control(online, 255i32 as u8, payload);
                        } else {
                            {
                                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::online_send(
                                    online,
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string_2(dst, payload);
                                    }),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
    }
}

// (anonymous namespace)::SaveDeviceProfile
unsafe fn anonymous_namespace_save_device_profile(output: Ptr, index: u32) -> Ptr {
    unsafe {
        let profile_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_device_profile)));
        let profile = profile_storage.create(|dst| {
            ffi::init_device_profile(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_local_player_states(dst, ffi::online_instance());
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() == index {
                            ffi::basic_string_assign_3(
                                profile.add(DEVICE_PROFILE_NAME),
                                player.add(PLAYER_STATE_PLAYERNAME),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        let prefix_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let prefix = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            prefix_storage.create(|dst| {
                ffi::std_add_4(
                    dst,
                    c_text(c"gamepad_"),
                    tmp_2.create(|dst| {
                        ffi::std_to_string_2(dst, index);
                    }),
                );
            })
        };
        {
            let range1_2: Ptr = ffi::global_config().add(CONFIG_MAP);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin_3(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_4(dst, range1_2);
            });
            while ffi::std_different_6(begin1_2, end1_2) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star_2(begin1_2);
                    {
                        if ((ffi::basic_string_compare_2(
                            entry.add(PAIR_FIRST_3),
                            0i32 as u64,
                            view::characters(prefix).len(),
                            prefix,
                        ) == 0i32)
                            && (view::characters(entry.add(PAIR_FIRST_3)).len()
                                > view::characters(prefix).len()))
                            && (((*(view::characters(entry.add(PAIR_FIRST_3))
                                .get(view::characters(prefix).len()))
                            .cast::<i8>() as i32)
                                == (95i8 as i32))
                                || ((*(view::characters(entry.add(PAIR_FIRST_3))
                                    .get(view::characters(prefix).len()))
                                .cast::<i8>() as i32)
                                    == (91i8 as i32)))
                        {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign_2(
                                    ffi::map_at(
                                        profile.add(DEVICE_PROFILE_SETTINGS),
                                        tmp_3.create(|dst| {
                                            ffi::basic_string_substr(
                                                dst,
                                                entry.add(PAIR_FIRST_3),
                                                view::characters(prefix).len(),
                                            );
                                        }),
                                    ),
                                    tmp_4.create(|dst| {
                                        ffi::string_variant_str(
                                            dst,
                                            entry.add(PAIR_SECOND_4).add(CONFIG_VAL_DATA),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_2);
            }
        }
        ffi::init_device_profile_2(output, profile);
        output
    }
}

// (anonymous namespace)::RestoreDeviceProfile
pub(crate) unsafe extern "C" fn anonymous_namespace_restore_device_profile(
    identity: Ptr,
    index: u32,
) {
    unsafe {
        let saved_storage = std::pin::pin!(Storage::<8>::new(None));
        let saved = saved_storage.create(|dst| {
            ffi::map_find_2(dst, ffi::global_removed_device_profiles(), identity);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_3(
                saved,
                tmp.create(|dst| {
                    ffi::map_end_5(dst, ffi::global_removed_device_profiles());
                }),
            )
        } {
            return;
        }
        let prefix_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let prefix = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            prefix_storage.create(|dst| {
                ffi::std_add_4(
                    dst,
                    c_text(c"gamepad_"),
                    tmp_2.create(|dst| {
                        ffi::std_to_string_2(dst, index);
                    }),
                );
            })
        };
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::map_begin_3(dst, ffi::global_config().add(CONFIG_MAP));
            });
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_6(
                    it,
                    tmp_3.create(|dst| {
                        ffi::map_end_4(dst, ffi::global_config().add(CONFIG_MAP));
                    }),
                )
            } {
                if ((ffi::basic_string_compare_2(
                    ffi::rb_tree_iterator_get(it).add(PAIR_FIRST_3),
                    0i32 as u64,
                    view::characters(prefix).len(),
                    prefix,
                ) == 0i32)
                    && (view::characters(ffi::rb_tree_iterator_get(it).add(PAIR_FIRST_3)).len()
                        > view::characters(prefix).len()))
                    && (((*(view::characters(ffi::rb_tree_iterator_get(it).add(PAIR_FIRST_3))
                        .get(view::characters(prefix).len()))
                    .cast::<i8>() as i32)
                        == (95i8 as i32))
                        || ((*(view::characters(ffi::rb_tree_iterator_get(it).add(PAIR_FIRST_3))
                            .get(view::characters(prefix).len()))
                        .cast::<i8>() as i32)
                            == (91i8 as i32)))
                {
                    {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign(
                            it,
                            tmp_5.create(|dst| {
                                ffi::map_erase(
                                    dst,
                                    ffi::global_config().add(CONFIG_MAP),
                                    tmp_4.create(|dst| {
                                        copy_bytes(it, dst, 8);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    ffi::rb_tree_iterator_next_2(it);
                }
            }
        }
        {
            let range1: Ptr = ffi::rb_tree_iterator_get_2(saved)
                .add(PAIR_SECOND_5)
                .add(DEVICE_PROFILE_SETTINGS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_4(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_6(dst, range1);
            });
            while ffi::std_different_7(begin1, end1) {
                {
                    let setting: Ptr = ffi::rb_tree_iterator_star_3(begin1);
                    {
                        {
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::string_variant_assign_2(
                                ffi::config_get_ref_2(
                                    ffi::global_config(),
                                    tmp_6.create(|dst| {
                                        ffi::std_add_6(dst, prefix, setting.add(PAIR_FIRST_4));
                                    }),
                                ),
                                tmp_7.create(|dst| {
                                    ffi::init_basic_string_2(dst, setting.add(PAIR_SECOND_6));
                                }),
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next_3(begin1);
            }
        }
        ffi::input_set_from_config(ffi::input_instance(), ffi::global_config());
        ffi::input_update_gamepad_look_sensitivity(ffi::input_instance());
        ffi::input_update_gamepad_deadzone(ffi::input_instance());
    }
}

// LocalLobbyPlayerRemoving
pub(crate) unsafe extern "C" fn local_lobby_player_removing(index: u32) {
    unsafe {
        let profile_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_device_profile)));
        let profile = profile_storage.create(|dst| {
            anonymous_namespace_save_device_profile(dst, index);
        });
        {
            let range1: Ptr = ffi::global_remembered_slots();
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_5(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_7(dst, range1);
            });
            while ffi::std_different_8(begin1, end1) {
                {
                    let memory: Ptr = ffi::rb_tree_iterator_star_4(begin1);
                    {
                        let mut removed: bool = false;
                        {
                            let it_storage = std::pin::pin!(Storage::<8>::new(None));
                            let it = it_storage.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<4>(memory.add(PAIR_SECOND_7)).first,
                                );
                            });
                            while {
                                let tmp = std::pin::pin!(Storage::<8>::new(None));
                                view::cursor(it)
                                    != view::cursor(tmp.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(memory.add(PAIR_SECOND_7)).last,
                                        );
                                    }))
                            } {
                                if *view::cursor(it).cast::<i32>() == (index as i32) {
                                    removed = true;
                                    {
                                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                        ffi::normal_iterator_assign(
                                            it,
                                            tmp_3.create(|dst| {
                                                ffi::vector_erase(
                                                    dst,
                                                    memory.add(PAIR_SECOND_7),
                                                    tmp_2.create(|dst| {
                                                        ffi::init_normal_iterator(dst, it);
                                                    }),
                                                );
                                            }),
                                        );
                                    }
                                } else {
                                    if *view::cursor(it).cast::<i32>() > (index as i32) {
                                        {
                                            let place = view::cursor(it);
                                            *place.cast::<i32>() =
                                                (*place.cast::<i32>()).wrapping_sub(1i32);
                                        };
                                    }
                                    view::advance_cursor(it, 4);
                                }
                            }
                        }
                        if removed {
                            ffi::device_profile_assign(
                                ffi::map_at_2(
                                    ffi::global_removed_device_profiles(),
                                    memory.add(PAIR_FIRST_5),
                                ),
                                profile,
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next_4(begin1);
            }
        }
        {
            let it_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let it_2 = it_2_storage.create(|dst| {
                ffi::map_begin_6(dst, ffi::global_joined_devices());
            });
            while {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_9(
                    it_2,
                    tmp_4.create(|dst| {
                        ffi::map_end_8(dst, ffi::global_joined_devices());
                    }),
                )
            } {
                if *ffi::rb_tree_iterator_get_3(it_2)
                    .add(PAIR_SECOND_8)
                    .add(JOINED_DEVICE_LOCAL)
                    .cast::<i32>()
                    == (index as i32)
                {
                    ffi::device_profile_assign(
                        ffi::map_at_2(
                            ffi::global_removed_device_profiles(),
                            ffi::rb_tree_iterator_get_3(it_2)
                                .add(PAIR_SECOND_8)
                                .add(JOINED_DEVICE_IDENTITY),
                        ),
                        profile,
                    );
                    ffi::input_bind_local_joystick(
                        ffi::input_instance(),
                        *ffi::rb_tree_iterator_get_3(it_2)
                            .add(PAIR_FIRST_6)
                            .cast::<i32>(),
                        1i32.wrapping_neg(),
                    );
                    ffi::set_erase(
                        ffi::global_joining_buttons_held(),
                        ffi::rb_tree_iterator_get_3(it_2).add(PAIR_FIRST_6),
                    );
                    {
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign_2(
                            it_2,
                            tmp_6.create(|dst| {
                                ffi::map_erase_2(
                                    dst,
                                    ffi::global_joined_devices(),
                                    tmp_5.create(|dst| {
                                        copy_bytes(it_2, dst, 8);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    if *ffi::rb_tree_iterator_get_3(it_2)
                        .add(PAIR_SECOND_8)
                        .add(JOINED_DEVICE_LOCAL)
                        .cast::<i32>()
                        > (index as i32)
                    {
                        {
                            let place = ffi::rb_tree_iterator_get_3(it_2)
                                .add(PAIR_SECOND_8)
                                .add(JOINED_DEVICE_LOCAL);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                        };
                    }
                    ffi::rb_tree_iterator_next_5(it_2);
                }
            }
        }
    }
}

// UpdateLocalLobbyInput
pub(crate) unsafe extern "C" fn update_local_lobby_input() {
    // This path polls raw devices too, independently of SDL's event queue.
    // A viewer using a bumper must never join the *recorded* game.
    if crate::spectator::active() {
        return;
    }
    unsafe {
        let online: Ptr = ffi::online_instance();
        let input: Ptr = ffi::input_instance();
        let lobby: bool = ffi::online_is_active(online) && ffi::online_lobby_waiting(online);
        let engine: Ptr = ffi::engine_instance();
        let world: bool = (ffi::engine_is_level_loaded(engine)
            || ((*engine
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_LEVEL_STATE as i32)))
            || ((*engine
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32));
        // Session adoption runs on the input thread only. Keep the two
        // transition flags together and release the borrow before callbacks.
        thread_local! {
            static ADOPTION: std::cell::Cell<(bool, bool)> = const { std::cell::Cell::new((false, false)) };
        }
        let (had_session, previously_blocked) = ADOPTION.get();
        let loaded = ffi::engine_is_level_loaded(engine);
        let blocked = loaded
            && (previously_blocked
                || (had_session && !ffi::online_is_active(online))
                || ffi::online_is_awaiting_shutdown(online));
        ADOPTION.set((had_session, blocked));
        if loaded && !blocked && !ffi::engine_is_state_queued(engine)
            && ffi::online_can_adopt_local_session(online)
            && (ffi::online_difficulty_scaling_enabled(online)
                || (!ffi::online_single_player_run(online) && ffi::local_profiles_has_primary()))
        {
            ffi::online_ensure_local_session(online);
        }
        // Explicit Leave must finish its transition out of this world before the
        // automatic solo fallback is allowed to create another private session.
        if (((had_session || ffi::USED_LOBBY_CONTEXT.get())
            && (*online.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null())
            && !world)
            && !ffi::online_lobby_migration_busy(online)
        {
            ffi::USED_LOBBY_CONTEXT.set(false);
            ffi::map_clear(ffi::global_joined_devices());
            ffi::map_clear_2(ffi::global_remembered_slots());
            ffi::set_clear(ffi::global_joining_buttons_held());
            ffi::online_reset_local_party_for_role(online);
            ffi::input_set_up_for_x_players(input, 0i32 as u32);
            ffi::string_variant_assign(
                ffi::config_get_ref(ffi::global_config(), c_text(c"controller_menu_owner")),
                0i32,
            );
        }
        ADOPTION.set((!(*online.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null(), blocked));
        if world && !ffi::WAS_WORLD.get() {
            let (time, device) = PREVIOUS_BUTTON.get();
            WORLD_PRIMARY_DEVICE.set(
                if time > *input.add(INPUT_LAST_KEYBOARD_EVENT_TIME).cast::<f32>()
                    && time > *input.add(INPUT_LAST_MOUSE_EVENT_TIME).cast::<f32>()
                {
                    device
                } else {
                    -1
                },
            );
        }
        ffi::WAS_WORLD.set(world);
        PREVIOUS_BUTTON.set((
            ffi::input_last_controller_button_time(input),
            ffi::input_last_controller_button_instance(input),
        ));
        let pad_presses_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let pad_presses = pad_presses_storage.create(|dst| {
            ffi::input_take_controller_join_presses(dst, input);
        });
        let keyboard_join: bool = ffi::input_keyboard_join_pressed(input);
        if !ffi::online_is_active(online) && !world {
            return;
        }
        let local_count: u32 = {
            if ffi::online_is_active(online) {
                ffi::online_local_lobby_player_count(online)
            } else {
                crate::math::scalar::maximum::<u32>(1u32, ffi::input_get_num_local_players(input))
            }
        };
        let joysticks: Ptr = ffi::input_get_open_joysticks(input);
        let fixed_party = crate::timeline::views::local_count();
        let local_count = fixed_party.unwrap_or(local_count);
        let claim_role: bool = ffi::ROLE_DEVICE_PENDING.get()
            && (lobby || (world && fixed_party.is_some()));
        if claim_role {
            ffi::ROLE_DEVICE_PENDING.set(false);
            ffi::map_clear(ffi::global_joined_devices());
            ffi::map_clear_2(ffi::global_remembered_slots());
            ffi::set_clear(ffi::global_joining_buttons_held());
            // A pad may reconnect with a new SDL instance while the address form
            // is open. Reserve its seat even if it is still unplugged here.
            let mut device = ROLE_CONTROLLER.get();
            if device >= 0 && ffi::map_count(joysticks, (&raw mut device).cast()) == 0
            {
                {
                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::vector_push_back_2(
                        ffi::map_at_3(
                            ffi::global_remembered_slots(),
                            ffi::global_role_controller_identity(),
                        ),
                        tmp_3.put(0i32),
                    );
                }
            }
            ffi::input_bind_local_keyboard(
                input,
                if ROLE_CONTROLLER.get() >= 0i32 {
                    1i32.wrapping_neg()
                } else {
                    0i32
                },
            );
        }
        ffi::USED_LOBBY_CONTEXT.set(ffi::USED_LOBBY_CONTEXT.get() || ffi::online_is_active(online));
        let present_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let present = present_storage.create(|dst| {
            ffi::init_set(dst);
        });
        let occupied_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let occupied = occupied_storage.create(|dst| {
            ffi::init_set(dst);
        });
        {
            let range1: Ptr = joysticks;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_3(dst, range1);
            });
            while ffi::std_different_5(begin1, end1) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        {
                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_4.create(|dst| {
                                ffi::set_insert(dst, present, entry.add(PAIR_FIRST_2));
                            });
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::map_begin_6(dst, ffi::global_joined_devices());
            });
            while {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_9(
                    it,
                    tmp_5.create(|dst| {
                        ffi::map_end_8(dst, ffi::global_joined_devices());
                    }),
                )
            } {
                if (!(ffi::set_count(present, ffi::rb_tree_iterator_get_3(it).add(PAIR_FIRST_6))
                    != 0u64)
                    || (*ffi::rb_tree_iterator_get_3(it)
                        .add(PAIR_SECOND_8)
                        .add(JOINED_DEVICE_LOCAL)
                        .cast::<i32>()
                        < 0i32))
                    || ((*ffi::rb_tree_iterator_get_3(it)
                        .add(PAIR_SECOND_8)
                        .add(JOINED_DEVICE_LOCAL)
                        .cast::<i32>() as u32)
                        >= local_count)
                {
                    if !(ffi::set_count(present, ffi::rb_tree_iterator_get_3(it).add(PAIR_FIRST_6))
                        != 0u64)
                        && (*ffi::rb_tree_iterator_get_3(it)
                            .add(PAIR_SECOND_8)
                            .add(JOINED_DEVICE_LOCAL)
                            .cast::<i32>()
                            >= 0i32)
                    {
                        ffi::anonymous_namespace_notify_device(
                            *ffi::rb_tree_iterator_get_3(it)
                                .add(PAIR_SECOND_8)
                                .add(JOINED_DEVICE_LOCAL)
                                .cast::<i32>() as u32,
                            false,
                        );
                    }
                    ffi::set_erase(
                        ffi::global_joining_buttons_held(),
                        ffi::rb_tree_iterator_get_3(it).add(PAIR_FIRST_6),
                    );
                    {
                        let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign_2(
                            it,
                            tmp_7.create(|dst| {
                                ffi::map_erase_2(
                                    dst,
                                    ffi::global_joined_devices(),
                                    tmp_6.create(|dst| {
                                        copy_bytes(it, dst, 8);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    {
                        let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                        tmp_8.create(|dst| {
                            ffi::set_insert(
                                dst,
                                occupied,
                                ffi::rb_tree_iterator_get_3(it)
                                    .add(PAIR_SECOND_8)
                                    .add(JOINED_DEVICE_LOCAL),
                            );
                        });
                    }
                    ffi::rb_tree_iterator_next_5(it);
                }
            }
        }
        {
            let range1_2: Ptr = joysticks;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin_2(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_3(dst, range1_2);
            });
            while ffi::std_different_5(begin1_2, end1_2) {
                'body_3: {
                    let entry_2: Ptr = ffi::rb_tree_iterator_star(begin1_2);
                    {
                        let joystick: Ptr =
                            *((ffi::reference_counter_get(entry_2.add(PAIR_SECOND_3)))
                                .add(JOYSTICK_STRUCT_SDL_JOYSTICK))
                            .cast::<Ptr>();
                        if joystick.is_null() || !(ffi::sdl_joystick_get_attached(joystick) != 0u32)
                        {
                            break 'body_3;
                        }
                        let mut instance: i32 = *entry_2.add(PAIR_FIRST_2).cast::<i32>();
                        let mut down: bool = false;
                        {
                            let mut button: i32 = 0i32;
                            while button < ffi::sdl_joystick_num_buttons(joystick) {
                                {
                                    down = down
                                        || ((ffi::sdl_joystick_get_button(joystick, button)
                                            as i32)
                                            != 0i32);
                                }
                                button = button.wrapping_add(1i32);
                            }
                        }
                        let rising: bool = !claim_role
                            && (ffi::set_count(pad_presses, (&raw mut instance).cast::<u8>())
                                != (0i32 as u64));
                        let joined_storage = std::pin::pin!(Storage::<8>::new(None));
                        let joined = joined_storage.create(|dst| {
                            ffi::map_find_3(
                                dst,
                                ffi::global_joined_devices(),
                                (&raw mut instance).cast::<u8>(),
                            );
                        });
                        if {
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_equal_4(
                                joined,
                                tmp_9.create(|dst| {
                                    ffi::map_end_8(dst, ffi::global_joined_devices());
                                }),
                            )
                        } {
                            let identity_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let identity = identity_storage.create(|dst| {
                                ffi::anonymous_namespace_device_identity(dst, joystick);
                            });
                            let mut slot_2: i32 = if claim_role
                                && (instance == ROLE_CONTROLLER.get())
                            {
                                0i32
                            } else {
                                1i32.wrapping_neg()
                            };
                            // Reconnect already joined seats on the same device. Never steal the keyboard seat.
                            if slot_2 < 0i32 {
                                {
                                    let range4: Ptr =
                                        ffi::map_at_3(ffi::global_remembered_slots(), identity);
                                    let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4 = begin4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(range4).first);
                                    });
                                    let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4 = end4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(range4).last);
                                    });
                                    'cycle_6: while view::cursor(begin4) != view::cursor(end4) {
                                        {
                                            let mut remembered: i32 =
                                                *view::cursor(begin4).cast::<i32>();
                                            {
                                                if (!(ffi::set_count(
                                                    occupied,
                                                    (&raw mut remembered).cast::<u8>(),
                                                ) != 0u64)
                                                    && (remembered
                                                        != ffi::input_local_keyboard_player_index(
                                                            input,
                                                        )))
                                                    && ((remembered as u32) < local_count)
                                                {
                                                    slot_2 = remembered;
                                                    break 'cycle_6;
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin4, 4);
                                    }
                                }
                            }
                            if ((slot_2 < 0i32) && !ffi::online_is_active(online))
                                && (instance == WORLD_PRIMARY_DEVICE.get())
                            {
                                let mut assigned: i32 = ffi::input_local_player_index_for_input_id(
                                    input,
                                    *((ffi::reference_counter_get(entry_2.add(PAIR_SECOND_3)))
                                        .add(JOYSTICK_STRUCT_PLAYER_INPUT))
                                    .cast::<i32>(),
                                );
                                if (assigned >= 0i32)
                                    && !(ffi::set_count(occupied, (&raw mut assigned).cast::<u8>())
                                        != 0u64)
                                {
                                    slot_2 = assigned;
                                }
                            }
                            if slot_2 < 0
                                && rising
                                && let Some(seats) = fixed_party
                            {
                                if let Some(index) = crate::timeline::views::vacant(
                                    seats,
                                    ffi::input_local_keyboard_player_index(input),
                                    |mut i| ffi::set_count(occupied, (&raw mut i).cast()) != 0,
                                ) {
                                    slot_2 = index as i32;
                                }
                            } else if ((slot_2 < 0i32) && (lobby || world)) && rising {
                                slot_2 = ffi::online_local_lobby_player_count(online) as i32;
                                let saved_storage = std::pin::pin!(Storage::<8>::new(None));
                                let saved = saved_storage.create(|dst| {
                                    ffi::map_find_2(
                                        dst,
                                        ffi::global_removed_device_profiles(),
                                        identity,
                                    );
                                });
                                let name_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let name = {
                                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                                    name_storage.create(|dst| {
                                        (if ffi::std_different_10(
                                            saved,
                                            tmp_10.create(|dst| {
                                                ffi::map_end_5(
                                                    dst,
                                                    ffi::global_removed_device_profiles(),
                                                );
                                            }),
                                        ) {
                                            ffi::init_basic_string_2(
                                                dst,
                                                ffi::rb_tree_iterator_get_2(saved)
                                                    .add(PAIR_SECOND_5)
                                                    .add(DEVICE_PROFILE_NAME),
                                            )
                                        } else {
                                            ffi::init_basic_string(dst, c_text(c""))
                                        });
                                    })
                                };
                                if ffi::online_add_local_lobby_player(online, name)
                                    == (1i32.wrapping_neg() as u32)
                                {
                                    slot_2 = 1i32.wrapping_neg();
                                } else {
                                    ffi::anonymous_namespace_restore_device_profile(
                                        identity,
                                        slot_2 as u32,
                                    );
                                }
                            }
                            if slot_2 >= 0i32 {
                                {
                                    let tmp_11 = std::pin::pin!(Storage::<40>::new(Some(
                                        ffi::drop_joined_device
                                    )));
                                    ffi::joined_device_assign(
                                        ffi::map_at_4(
                                            ffi::global_joined_devices(),
                                            (&raw mut instance).cast::<u8>(),
                                        ),
                                        tmp_11.create(|dst| {
                                            {
                                                zero_bytes(dst, 40);
                                                ffi::init_basic_string_2(
                                                    dst.add(JOINED_DEVICE_IDENTITY),
                                                    identity,
                                                );
                                                *dst.add(JOINED_DEVICE_LOCAL).cast::<i32>() =
                                                    slot_2;
                                            };
                                        }),
                                    );
                                }
                                if down || rising {
                                    {
                                        let tmp_12 = std::pin::pin!(Storage::<16>::new(None));
                                        tmp_12.create(|dst| {
                                            ffi::set_insert(
                                                dst,
                                                ffi::global_joining_buttons_held(),
                                                (&raw mut instance).cast::<u8>(),
                                            );
                                        });
                                    }
                                }
                                let memory: Ptr =
                                    ffi::map_at_3(ffi::global_remembered_slots(), identity);
                                if {
                                    let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                                    view::cursor(tmp_15.create(|dst| {
                                        ffi::std_find(
                                            dst,
                                            tmp_13.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<4>(memory).first,
                                                );
                                            }),
                                            tmp_14.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<4>(memory).last,
                                                );
                                            }),
                                            (&raw mut slot_2).cast::<u8>(),
                                        );
                                    })) == view::cursor(tmp_16.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(memory).last);
                                    }))
                                } {
                                    ffi::vector_push_back_3(memory, (&raw mut slot_2).cast::<u8>());
                                }
                                {
                                    let tmp_17 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_17.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            occupied,
                                            (&raw mut slot_2).cast::<u8>(),
                                        );
                                    });
                                }
                                ffi::anonymous_namespace_notify_device(slot_2 as u32, true);
                            } else {
                                if (lobby || world)
                                    || (ffi::online_is_active(online)
                                        && ffi::USED_LOBBY_CONTEXT.get())
                                {
                                    ffi::input_bind_local_joystick(
                                        input,
                                        instance,
                                        1i32.wrapping_neg(),
                                    );
                                }
                            }
                        }
                        {
                            let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::rb_tree_iterator_assign_2(
                                joined,
                                tmp_18.create(|dst| {
                                    ffi::map_find_3(
                                        dst,
                                        ffi::global_joined_devices(),
                                        (&raw mut instance).cast::<u8>(),
                                    );
                                }),
                            );
                        }
                        if {
                            let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_9(
                                joined,
                                tmp_19.create(|dst| {
                                    ffi::map_end_8(dst, ffi::global_joined_devices());
                                }),
                            )
                        } {
                            ffi::input_bind_local_joystick(
                                input,
                                instance,
                                *ffi::rb_tree_iterator_get_3(joined)
                                    .add(PAIR_SECOND_8)
                                    .add(JOINED_DEVICE_LOCAL)
                                    .cast::<i32>(),
                            );
                        }
                        // The press that claims/reconnects a controller joins only. A pad
                        // which was already auto-assigned its slot can otherwise also activate
                        // the lobby's focused Rename/Close button. Consume it until release.
                        if ffi::set_count(
                            ffi::global_joining_buttons_held(),
                            (&raw mut instance).cast::<u8>(),
                        ) != 0u64
                        {
                            ffi::map_clear_3(
                                ((ffi::reference_counter_get(entry_2.add(PAIR_SECOND_3)))
                                    .add(JOYSTICK_STRUCT_JOYSTICK))
                                .add(JOYSTICK_BUTTONS_DOWN),
                            );
                            if !down {
                                ffi::set_erase(
                                    ffi::global_joining_buttons_held(),
                                    (&raw mut instance).cast::<u8>(),
                                );
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1_2);
            }
        }
        let text_input: bool = crate::gui::controls::initialized()
            && crate::gui::controls::with(|ui| ui.state.io.want_text_input);
        if ((((lobby || world) && keyboard_join)
            && (!lobby || ffi::JOIN_INPUT_ENABLED.get()))
            && !text_input)
            && (ffi::input_local_keyboard_player_index(input) < 0i32)
        {
            let index = if let Some(seats) = fixed_party {
                let Some(index) = crate::timeline::views::vacant(seats, -1, |mut i| {
                    ffi::set_count(occupied, (&raw mut i).cast()) != 0
                }) else {
                    return;
                };
                index
            } else {
                ffi::online_local_lobby_player_count(online)
            };
            if fixed_party.is_some() || {
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_add_local_lobby_player(
                    online,
                    tmp_20.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Keyboard player"));
                    }),
                ) != (1i32.wrapping_neg() as u32)
            } {
                ffi::input_bind_local_keyboard(input, index as i32);
                crate::gui::controls::clear_return();
                let key_value_storage = std::pin::pin!(Storage::<16>::new(None));
                let key_value = key_value_storage.create(|dst| {
                    zero_bytes(dst, 16);
                });
                *key_value.add(SDL_KEYSYM_SYM).cast::<i32>() = SDLK_RETURN as i32;
                *key_value.add(SDL_KEYSYM_SCANCODE).cast::<u32>() = SDL_SCANCODE_RETURN;
                {
                    let tmp_21 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::keyboard_handle_key_up(
                        ffi::input_get_keyboard(input),
                        (tmp_21.create(|dst| {
                            copy_bytes(key_value, dst, 16);
                        }))
                        .cast::<crate::user_input::keycommands::Keysym>()
                        .read_unaligned(),
                    );
                }
                *key_value.add(SDL_KEYSYM_SYM).cast::<i32>() = SDLK_KP_ENTER as i32;
                *key_value.add(SDL_KEYSYM_SCANCODE).cast::<u32>() = SDL_SCANCODE_KP_ENTER;
                {
                    let tmp_22 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::keyboard_handle_key_up(
                        ffi::input_get_keyboard(input),
                        (tmp_22.create(|dst| {
                            copy_bytes(key_value, dst, 16);
                        }))
                        .cast::<crate::user_input::keycommands::Keysym>()
                        .read_unaligned(),
                    );
                }
            }
        }
    }
}

// Out parameters can refer to the same AngelScript variable. Read the
// request before writing any outputs, then write them in declaration order.
unsafe extern "C" fn lich_session_read(
    name: &crate::text::ScriptText,
    index: u32,
    seat: *mut u32,
    code: *mut i32,
    a: *mut i32,
    b: *mut i32,
) -> bool {
    let event = crate::timeline::events::read(name, index);
    let (owner, [kind, first, second]) = event.unwrap_or_default();
    unsafe {
        if !seat.is_null() {
            seat.write_unaligned(owner)
        }
        if !code.is_null() {
            code.write_unaligned(kind)
        }
        if !a.is_null() {
            a.write_unaligned(first)
        }
        if !b.is_null() {
            b.write_unaligned(second)
        }
    }
    event.is_some()
}

// AttachLobby
pub(crate) unsafe extern "C" fn attach_lobby(context: Ptr) {
    use crate::timeline::events::{lich_session_submit, lich_session_count, lich_timeline_menu};

    unsafe {
        ffi::waypoint_hud_attach(context);
        for (declaration, handler) in [
            (
                c"bool SessionSubmitInput(const string &in, uint, int, int = 0, int = 0)",
                lich_session_submit as *const (),
            ),
            (c"uint SessionInputCount(const string &in)", lich_session_count as *const ()),
            (
                c"bool SessionReadInput(const string &in, uint, uint &out, int &out, int &out, int &out)",
                lich_session_read as *const (),
            ),
            (c"bool LichRequestMenu(int)", lich_timeline_menu as *const ()),
        ] {
            HostCall::Cdecl(handler).function(context, declaration, None);
        }
        ffi::as_context_register_object_type(
            context,
            c_text(c"LobbyOption"),
            280u64 as i32,
            AS_OBJ_VALUE | crate::scripting::angelscript::registration::CLASS_CDAK,
        );
        HostCall::ObjectLast(self::anonymous_namespace_construct_option as *const ()).behaviour(
            context,
            c"LobbyOption",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::anonymous_namespace_copy_option as *const ()).behaviour(
            context,
            c"LobbyOption",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const LobbyOption &in)",
            None,
        );
        HostCall::ObjectLast(self::anonymous_namespace_destroy_option as *const ()).behaviour(
            context,
            c"LobbyOption",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        HostCall::Method(assign_setting as *const ()).method(
            context,
            c"LobbyOption",
            c"LobbyOption &opAssign(const LobbyOption &in)",
            None,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyOption"),
            c_text(c"string key"),
            LOBBY_SETTING_KEY as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyOption"),
            c_text(c"string path"),
            LOBBY_SETTING_PATH as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyOption"),
            c_text(c"string label"),
            LOBBY_SETTING_LABEL as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyOption"),
            c_text(c"string description"),
            LOBBY_SETTING_DESCRIPTION as i32,
        );
        HostCall::ObjectLast(self::anonymous_namespace_option_choices as *const ()).method(
            context,
            c"LobbyOption",
            c"array<string>@ Choices() const",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_lobby_options as *const ()).function(
            context,
            c"array<LobbyOption>@ LobbyModOptions()",
            None,
        );
        ffi::as_context_register_object_type(
            context,
            c_text(c"LobbyPlayer"),
            120u64 as i32,
            AS_OBJ_VALUE | crate::scripting::angelscript::registration::CLASS_CDAK,
        );
        HostCall::ObjectLast(self::anonymous_namespace_construct_player as *const ()).behaviour(
            context,
            c"LobbyPlayer",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::anonymous_namespace_copy_player as *const ()).behaviour(
            context,
            c"LobbyPlayer",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const LobbyPlayer &in)",
            None,
        );
        HostCall::ObjectLast(self::anonymous_namespace_destroy_player as *const ()).behaviour(
            context,
            c"LobbyPlayer",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        HostCall::Method(assign_player as *const ()).method(
            context,
            c"LobbyPlayer",
            c"LobbyPlayer &opAssign(const LobbyPlayer &in)",
            None,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"uint id"),
            LOBBY_PLAYER_ID as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"string name"),
            LOBBY_PLAYER_NAME as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"int local_index"),
            LOBBY_PLAYER_LOCAL_INDEX as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"bool local"),
            LOBBY_PLAYER_LOCAL as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"bool host"),
            LOBBY_PLAYER_HOST as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"bool leader"),
            LOBBY_PLAYER_LEADER as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"bool bot"),
            LOBBY_PLAYER_BOT as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"int team"),
            LOBBY_PLAYER_TEAM as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"int lobby_team"),
            LOBBY_PLAYER_LOBBY_TEAM as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"int screen"),
            LOBBY_PLAYER_SCREEN as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"bool connected"),
            LOBBY_PLAYER_CONNECTED as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"bool placeholder"),
            LOBBY_PLAYER_PLACEHOLDER as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"string slot_uid"),
            LOBBY_PLAYER_SLOT_UID as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"bool team_reserved"),
            LOBBY_PLAYER_TEAM_RESERVED as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"int slot_index"),
            LOBBY_PLAYER_SLOT_INDEX as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"int next_team"),
            LOBBY_PLAYER_NEXT_TEAM as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"int bot_ai"),
            LOBBY_PLAYER_BOT_AI as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"LobbyPlayer"),
            c_text(c"int bot_difficulty"),
            LOBBY_PLAYER_BOT_DIFFICULTY as i32,
        );
        HostCall::Cdecl(self::anonymous_namespace_capture_role_device as *const ()).function(
            context,
            c"void LobbyCaptureRoleDevice(bool keep_choice = false, bool keyboard_submit = false)",
            None,
        );
        HostCall::Cdecl(crate::online::local_profiles::local_profiles_revision as *const ())
            .function(context, c"uint ProfileRevision()", None);
        HostCall::Cdecl(crate::online::local_profiles::local_profiles_settings_view as *const ())
            .function(context, c"string ProfileSettingsView()", None);
        HostCall::Cdecl(crate::online::local_profiles::local_profiles_view as *const ()).function(
            context,
            c"string ProfileView(const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::local_profiles::local_profiles_edit as *const ()).function(
            context,
            c"bool ProfileEdit(const string &in,const string &in,const string &in,const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::local_profiles::local_profiles_set_mod_setting as *const ())
            .function(
                context,
                c"bool ProfileSetModSetting(const string &in,const string &in,int)",
                None,
            );
        HostCall::Cdecl(crate::online::local_profiles::local_profiles_get_mod_setting as *const ())
            .function(
                context,
                c"int ProfileGetModSetting(const string &in,const string &in)",
                None,
            );
        HostCall::Cdecl(crate::online::local_profiles::local_profiles_get_data as *const ())
            .function(
                context,
                c"string ProfileGetModData(const string &in,const string &in,const string &in)",
                None,
            );
        HostCall::Cdecl(crate::online::local_profiles::local_profiles_set_data as *const ()).function(
            context,
            c"bool ProfileSetModData(const string &in,const string &in,const string &in,const string &in)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_profile_seat_view as *const ()).function(
            context,
            c"string LobbyProfileView(uint)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_profile_seat_edit as *const ()).function(
            context,
            c"bool LobbyProfileEdit(uint,const string &in,const string &in,const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::session_mods::session_mods_get_data as *const ()).function(
            context,
            c"string SessionGetModData(const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::session_mods::session_mods_set_data as *const ()).function(
            context,
            c"bool SessionSetModData(const string &in, const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::session_mods::set_stat_modifier as *const ()).function(
            context,
            c"bool SessionSetStatModifier(const string &in, uint slot, const string &in, int ranks)",
            None,
        );
        HostCall::Cdecl(crate::online::session_mods::stat_modifier as *const ()).function(
            context,
            c"int SessionStatModifier(const string &in, uint slot, const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::session_mods::stat_rank as *const ()).function(
            context,
            c"int SessionStatRank(uint slot, const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::session_mods::wallet_balance as *const ()).function(
            context,
            c"double SessionWalletBalance(const string &in, const string &in, const string &in, bool pending = false)",
            None,
        );
        HostCall::Cdecl(crate::online::session_mods::wallet_credit as *const ()).function(
            context,
            c"bool SessionWalletCredit(const string &in, const string &in, const string &in, double amount, bool pending = false)",
            None,
        );
        HostCall::Cdecl(crate::online::session_mods::wallet_spend as *const ()).function(
            context,
            c"bool SessionWalletSpend(const string &in, const string &in, const string &in, double amount)",
            None,
        );
        HostCall::Cdecl(crate::online::session_mods::wallet_lose as *const ()).function(
            context,
            c"bool SessionWalletLose(const string &in, const string &in, const string &in, double amount, bool use_held = false)",
            None,
        );
        HostCall::Cdecl(crate::online::session_mods::wallet_commit as *const ()).function(
            context,
            c"bool SessionWalletCommit(const string &in, const string &in, const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::session_mods::wallet_discard as *const ()).function(
            context,
            c"bool SessionWalletDiscard(const string &in, const string &in, const string &in)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_manage_saves as *const ()).function(
            context,
            c"bool SessionCanManageSaves()",
            None,
        );
        HostCall::Cdecl(crate::online::session_saves::session_saves_can_write as *const ())
            .function(context, c"bool SessionCanSave()", None);
        HostCall::Cdecl(crate::online::session_saves::session_saves_list as *const ())
            .function(context, c"string SessionSaveList()", None);
        HostCall::Cdecl(save_new_card as *const ())
            .function(context, c"int SessionSaveNew()", None);
        HostCall::Cdecl(crate::online::session_saves::session_saves_exists as *const ()).function(
            context,
            c"bool SessionSaveExists(int)",
            None,
        );
        HostCall::Cdecl(crate::online::session_saves::session_saves_card as *const ()).function(
            context,
            c"string SessionSaveCard(int,const string &in)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_delete_card as *const ()).function(
            context,
            c"bool SessionDelete(int,const string &in)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_save_card as *const ()).function(
            context,
            c"bool SessionSave(int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_load_card as *const ()).function(
            context,
            c"bool SessionLoad(int)",
            None,
        );
        HostCall::Cdecl(crate::online::session_saves::session_saves_status as *const ()).function(
            context,
            c"string SessionSaveStatus()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_begin_single_player as *const ()).function(
            context,
            c"bool BeginSinglePlayerSetup()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_cancel_single_player as *const ()).function(
            context,
            c"void CancelSinglePlayerSetup()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_active as *const ()).function(
            context,
            c"bool LobbyActive()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_is_host as *const ()).function(
            context,
            c"bool LobbyIsHost()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_local_only as *const ()).function(
            context,
            c"bool LobbyIsLocalOnly()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_open_to_network as *const ()).function(
            context,
            c"bool LobbyOpenToNetwork()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_can_manage_local as *const ()).function(
            context,
            c"bool LobbyCanManageLocal()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_begin_host as *const ()).function(
            context,
            c"bool LobbyBeginHost(bool local_only = false)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_add_local as *const ()).function(
            context,
            c"bool LobbyAddLocalPlayer()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_can_start as *const ()).function(
            context,
            c"bool LobbyCanStart()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_add_bot as *const ()).function(
            context,
            c"bool LobbyAddBot()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_can_rename as *const ()).function(
            context,
            c"bool LobbyCanRenamePlayer(uint)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_open_slot as *const ()).function(
            context,
            c"bool LobbyAddSlot()",
            None,
        );
        HostCall::Cdecl(last_match as *const ()).function(
            context,
            c"string LobbyLastMatch()",
            None,
        );
        HostCall::Cdecl(match_result as *const ()).function(
            context,
            c"void LobbyMatchResult(const string &in)",
            None,
        );
        HostCall::Cdecl(queue_rematch as *const ()).function(
            context,
            c"bool LobbyQueueRematch()",
            None,
        );
        HostCall::Cdecl(party_view as *const ()).function(
            context,
            c"string LobbyPartyView()",
            None,
        );
        HostCall::Cdecl(party_action as *const ()).function(
            context,
            c"bool LobbyPartyAction(const string &in, uint, int)",
            None,
        );
        HostCall::Cdecl(next_round as *const ()).function(context, c"void LobbyNextRound()", None);
        HostCall::Cdecl(watcher_input as *const ()).function(
            context,
            c"int LobbyWatcherInput(uint)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_allow_latecomers as *const ()).function(
            context,
            c"bool LobbyGetAllowLatecomers()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_latecomers as *const ()).function(
            context,
            c"bool LobbySetAllowLatecomers(bool)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_respawn_team as *const ()).function(
            context,
            c"bool LobbySetRespawnTeam(uint,int)",
            None,
        );
        HostCall::Cdecl(crate::online::host_directory::host_directory_view as *const ()).function(
            context,
            c"string SavedHostList()",
            None,
        );
        HostCall::Cdecl(crate::online::host_directory::host_directory_save as *const ()).function(
            context,
            c"string SaveHost(const string &in,const string &in,const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::host_directory::host_directory_remove as *const ())
            .function(context, c"bool RemoveSavedHost(const string &in)", None);
        HostCall::Cdecl(crate::online::host_directory::host_directory_refresh as *const ())
            .function(context, c"void RefreshSavedHosts()", None);
        HostCall::Cdecl(self::anonymous_namespace_close_host_browser as *const ()).function(
            context,
            c"void CloseSavedHosts()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_auto_admission as *const ()).function(
            context,
            c"bool LobbyGetAutoAdmission()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_auto_admission as *const ()).function(
            context,
            c"bool LobbySetAutoAdmission(bool)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_slot_player as *const ()).function(
            context,
            c"bool LobbySetSlotPlayer(uint, bool)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_swap_slots as *const ()).function(
            context,
            c"bool LobbySwapSlots(uint, uint)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_start_random_map as *const ()).function(
            context,
            c"bool LobbyStartRandomMap(const string &in)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_start as *const ()).function(
            context,
            c"bool LobbyStart()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_leave as *const ()).function(
            context,
            c"void LobbyLeave()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_can_leave as *const ()).function(
            context,
            c"bool LobbyCanLeave()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_try_leave as *const ()).function(
            context,
            c"bool LobbyTryLeave()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_current_input_id as *const ()).function(
            context,
            c"int LobbyGetCurrentInputID()",
            None,
        );
        HostCall::Cdecl(self::update_local_lobby_input as *const ()).function(
            context,
            c"void LobbyUpdate()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_revision as *const ()).function(
            context,
            c"uint LobbySnapshotRevision()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_player_array as *const ()).function(
            context,
            c"array<LobbyPlayer>@ LobbyPlayers()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_mode as *const ()).function(
            context,
            c"string LobbyGetMode()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_campaign as *const ()).function(
            context,
            c"string LobbyGetCampaign()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_map as *const ()).function(
            context,
            c"string LobbyGetMap()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_lobby_save_slot as *const ()).function(
            context,
            c"int LobbyGetSaveSlot()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_team_options as *const ()).function(
            context,
            c"array<LobbyOption>@ LobbyTeamOptions()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_team_mode_setting as *const ()).function(
            context,
            c"int LobbyGetTeamSetting(const string &in, int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_team_mode_setting as *const ()).function(
            context,
            c"bool LobbySetTeamSetting(const string &in, int, int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_variant_list as *const ()).function(
            context,
            c"array<string>@ LobbyVariants(const string &in mode = \x22\x22)",
            None,
        );
        HostCall::Cdecl(crate::online::lobby_variants::pv_p_rules_builtin_count as *const ())
            .function(
                context,
                c"int LobbyBuiltinVariantCount(const string &in)",
                None,
            );
        HostCall::Cdecl(crate::online::lobby_variants::pv_p_rules_selected as *const ()).function(
            context,
            c"string LobbyVariant()",
            None,
        );
        HostCall::Cdecl(crate::online::lobby_variants::pv_p_rules_is_custom as *const ()).function(
            context,
            c"bool LobbyVariantIsCustom(const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::lobby_variants::pv_p_rules_apply as *const ()).function(
            context,
            c"bool LobbyApplyVariant(const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::lobby_variants::pv_p_rules_save as *const ()).function(
            context,
            c"bool LobbySaveVariant(const string &in)",
            None,
        );
        HostCall::Cdecl(
            crate::online::lobby_variants::pv_p_rules_save_with_description as *const (),
        )
        .function(
            context,
            c"bool LobbySaveVariant(const string &in, const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::lobby_variants::pv_p_rules_description as *const ())
            .function(
                context,
                c"string LobbyVariantDescription(const string &in, const string &in)",
                None,
            );
        HostCall::Cdecl(crate::online::lobby_variants::pv_p_rules_delete as *const ()).function(
            context,
            c"bool LobbyDeleteVariant(const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::lobby_variants::delete_mode_variant as *const ()).function(
            context,
            c"bool LobbyDeleteModeVariant(const string &in, const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::lobby_variants::delete_map_variant as *const ()).function(
            context,
            c"bool LobbyDeleteMapVariant(const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::lobby_variants::pv_p_rules_map_parent as *const ())
            .function(context, c"string LobbyMapParent(const string &in)", None);
        HostCall::Cdecl(crate::online::lobby_variants::pv_p_rules_map_name as *const ()).function(
            context,
            c"string LobbyMapName(const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::pvp_settings::pv_p_rules_active as *const ()).function(
            context,
            c"bool PvPActive()",
            None,
        );
        HostCall::Cdecl(crate::online::pvp_settings::pv_p_rules_rule as *const ()).function(
            context,
            c"int PvPRule(const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::pvp_rules::pv_p_rules_trait as *const ()).function(
            context,
            c"int PvPTrait(int actor, const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::pvp_rules::pv_p_rules_set_roles as *const ()).function(
            context,
            c"void PvPSetRoles(int actor, const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::pvp_rules::pv_p_rules_powerup as *const ()).function(
            context,
            c"void PvPPowerup(int actor, const string &in)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_mode_setting as *const ()).function(
            context,
            c"int LobbyGetModeSetting(const string &in)",
            None,
        );
        HostCall::Cdecl(crate::online::player_sight::player_sight_has_seen as *const ()).function(
            context,
            c"bool Online_HasSeen(int viewer, int target)",
            None,
        );
        HostCall::Cdecl(crate::online::player_sight::player_sight_unaware_of as *const ())
            .function(
                context,
                c"bool Online_UnawareOf(int victim, int attacker)",
                None,
            );
        HostCall::Cdecl(crate::online::player_sight::player_sight_direct as *const ()).function(
            context,
            c"bool Online_DirectSight(int viewer, int target)",
            None,
        );
        HostCall::Cdecl(crate::online::player_sight::player_sight_observe_bot_target as *const ())
            .function(
                context,
                c"void Online_ObserveBotTarget(int viewer, int target)",
                None,
            );
        HostCall::Cdecl(self::anonymous_namespace_set_mode_setting as *const ()).function(
            context,
            c"bool LobbySetModeSetting(const string &in, int)",
            None,
        );
        HostCall::Cdecl(crate::online::lobby_settings::online_new_lobby_seed as *const ())
            .function(context, c"int LobbyNewSeed(int previous)", None);
        HostCall::Cdecl(self::anonymous_namespace_build as *const ()).function(
            context,
            c"bool LobbyGetBuildMode()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_allow_all_pause as *const ()).function(
            context,
            c"bool LobbyGetAllowAllPause()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_force_teams as *const ()).function(
            context,
            c"bool LobbyGetForceTeams()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_force_teams as *const ()).function(
            context,
            c"bool LobbySetForceTeams(bool)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_campaign_team_affiliation as *const ()).function(
            context,
            c"string LobbyCampaignTeamAffiliation(int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_host_controls_teams as *const ()).function(
            context,
            c"bool LobbyGetHostControlsTeams()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_host_controls_teams as *const ()).function(
            context,
            c"bool LobbySetHostControlsTeams(bool)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_can_set_team as *const ()).function(
            context,
            c"bool LobbyCanSetPlayerTeam(uint)",
            None,
        );
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_has_handicap as *const (),
        )
        .function(context, c"bool LobbyGetPlayerHandicap(uint)", None);
        HostCall::Cdecl(self::anonymous_namespace_can_set_handicap as *const ()).function(
            context,
            c"bool LobbyCanSetPlayerHandicap(uint)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_handicap as *const ()).function(
            context,
            c"bool LobbySetPlayerHandicap(uint, bool)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_can_promote_host as *const ()).function(
            context,
            c"bool LobbyCanPromoteHost(uint)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_promote_host as *const ()).function(
            context,
            c"bool LobbyPromoteHost(uint)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_can_promote_leader as *const ()).function(
            context,
            c"bool LobbyCanPromoteLeader(uint)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_promote_leader as *const ()).function(
            context,
            c"bool LobbyPromoteLeader(uint)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_menu_player_id as *const ()).function(
            context,
            c"uint LobbyCurrentPlayerID()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_current_local_player_index as *const ())
            .function(context, c"int LobbyCurrentLocalPlayerIndex()", None);
        HostCall::Cdecl(self::anonymous_namespace_leader_input_id as *const ()).function(
            context,
            c"int LobbyGetLocalLeaderInputID()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_host_input_id as *const ()).function(
            context,
            c"int LobbyGetHostInputID()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_can_manage_local as *const ()).function(
            context,
            c"bool LobbyCurrentPlayerIsLeader()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_migration_status as *const ()).function(
            context,
            c"string LobbyGetMigrationStatus()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_migration_busy as *const ()).function(
            context,
            c"bool LobbyMigrationBusy()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_assigned_team as *const ()).function(
            context,
            c"int LobbyGetAssignedTeam(int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_apply_respawn_team as *const ()).function(
            context,
            c"int LobbyApplyRespawnTeam(int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_assign_teams as *const ()).function(
            context,
            c"bool LobbyAssignModeTeams(const array<int> &in, const array<int> &in)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_selection as *const ()).function(
            context,
            c"bool LobbySetSelection(const string &in, const string &in, const string &in, bool, int layout = 0)",
            None,
        );
        HostCall::Cdecl(crate::xml::lobby_layouts::available as *const ()).function(
            context,
            c"bool LobbyLayoutAvailable(int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_layout as *const ()).function(
            context,
            c"int LobbyGetLayout()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_name as *const ()).function(
            context,
            c"bool LobbySetPlayerName(uint, const string &in)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_team as *const ()).function(
            context,
            c"bool LobbySetPlayerTeam(uint, int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_screen as *const ()).function(
            context,
            c"bool LobbySetPlayerScreen(uint, int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_ai_style as *const ()).function(
            context,
            c"int LobbyGetAIStyle()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_ai_style as *const ()).function(
            context,
            c"bool LobbySetAIStyle(int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_bot_ai_style as *const ()).function(
            context,
            c"bool LobbySetBotAIStyle(uint, int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_bot_uses_pv_p as *const ()).function(
            context,
            c"bool LobbyBotUsesPvP(uint)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_bot_difficulty as *const ()).function(
            context,
            c"bool LobbySetBotDifficulty(uint, int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_honour_mode as *const ()).function(
            context,
            c"bool LobbyGetHonourMode()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_honour_mode as *const ()).function(
            context,
            c"bool LobbySetHonourMode(bool)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_allow_all_pause as *const ()).function(
            context,
            c"bool LobbySetAllowAllPause(bool)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_can_remove as *const ()).function(
            context,
            c"bool LobbyCanRemovePlayer(uint)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_remove as *const ()).function(
            context,
            c"bool LobbyRemovePlayer(uint)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_end_game as *const ()).function(
            context,
            c"bool LobbyEndGame()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_join_input_enabled as *const ()).function(
            context,
            c"void LobbySetJoinInputEnabled(bool)",
            None,
        );
        HostCall::Cdecl(crate::online::lobby::online_lobby_team_color as *const ()).function(
            context,
            c"vec3 LobbyTeamColor(int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_local_count as *const ()).function(
            context,
            c"uint GetLocalPlayerCount()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_local_index as *const ()).function(
            context,
            c"int GetLocalPlayerIndexForInputID(int)",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_multiple_humans as *const ()).function(
            context,
            c"bool LobbyHasMultipleHumans()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_can_pause as *const ()).function(
            context,
            c"bool LobbyCanPause()",
            None,
        );
        HostCall::Cdecl(self::anonymous_namespace_set_paused as *const ()).function(
            context,
            c"bool LobbySetPaused(bool)",
            None,
        );
    }
}
