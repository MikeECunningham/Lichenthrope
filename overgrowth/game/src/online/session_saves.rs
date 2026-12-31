//! Online/session_saves from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/session_saves.rs"]
mod ffi;

enum Resume {
    ChooseSeats,
    Continue(Occupants),
}

thread_local! {
    // Match state is advanced and restored by the owner of the simulation.
    static ARENA_ROUND: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
    // Set only by an in-world load. A cold Load or Continue still offers the
    // lobby for editing.
    static LOAD_ON_RETURN: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
    static DIRECT_LOAD: std::cell::Cell<Option<Resume>> = const { std::cell::Cell::new(None) };
    static PENDING_SLOT: std::cell::Cell<i32> = const { std::cell::Cell::new(-1) };
}

pub mod archive;
mod capture;
mod world;
pub(crate) use capture::capture_frame;
pub mod cards;
use super::lobby::party::Occupants;
use crate::{NULL, Ptr, Storage, c_text, view};
use crate::{
    json::jsoncpp::{Value, reader, writer},
    text,
};
use cards::{REQUESTS, Stage, enter, in_stage};

const PAIR_SECOND: usize = 8;
const SCENE_GRAPH_LEVEL: usize = 40;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const MOVEMENT_OBJECT_CONTROLLED: usize = 792;
const MOVEMENT_OBJECT_CONTROLLER_ID: usize = 1208;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const OBJECT_CREATED_ON_THE_FLY: usize = 225;
const SCENE_GRAPH_HOTSPOTS: usize = 13432;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const MOVEMENT_OBJECT_POSITION: usize = 1492;
const OBJECT_ENABLED: usize = 45;
const MOVEMENT_OBJECT_VELOCITY: usize = 1504;
const PLAYER_STATE_IS_BOT: usize = 21;
const BUILD_RECRUITED: usize = 244;
const CAMPAIGN_ID: usize = 0;
const CAMPAIGN_LEVELS: usize = 928;
const LEVEL_ID: usize = 0;
const ENGINE_WAITING_FOR_INPUT: usize = 6648;
const ONLINE_HOST_STARTED_LEVEL: usize = 2728;
const PLAYER_STATE_CONNECTED: usize = 20;
const PLAYER_STATE_OBJECT_ID: usize = 56;
const MOVEMENT_OBJECT_AS_CONTEXT: usize = 1056;
const ONLINE_PENDING_REVIVES: usize = 6376;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const PLAYER_STATE_SCREEN: usize = 16;
const SCENE_GRAPH_LEVEL_NAME: usize = 4824;
const CAMPAIGN_TITLE: usize = 65;
const LEVEL_TITLE: usize = 33;
const K_IN_GAME: u32 = 0u32;
const OBJECT_VALUE: u32 = 7u32;
const SAVE: i32 = 1i32;
const K_ANY_PATH: u32 = 31u32;
const MOVEMENT_OBJECT: u32 = 21u32;

unsafe fn local_card(slot: i32) -> Option<archive::Card> {
    unsafe { archive::Card::new(&super::host_values::write_path(), slot) }
}

// SessionSaves::(anonymous namespace)::MapPath
unsafe fn session_saves_anonymous_namespace_map_path(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        let map = normalized_map(text::bytes(path));
        text::from_bytes(output, map.as_ptr().cast_mut(), map.len() as u64);
    }
    output
}

fn normalized_map(path: &[u8]) -> Vec<u8> {
    let mut result = path.to_owned();
    for c in &mut result {
        if *c == b'\\' {
            *c = b'/';
        }
    }
    if let Some(index) = result
        .windows(b"Data/Levels/".len())
        .position(|w| w == b"Data/Levels/" || w == b"Data/Custom/")
    {
        result.drain(..index);
    }
    result
}

// SessionSaves::(anonymous namespace)::Writable
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_writable() -> bool {
    unsafe {
        let net: Ptr = ffi::online_instance();
        archive::writable(
            ffi::CLIENT_SCENE.get(),
            ffi::online_is_client(net),
            ffi::online_lobby_honour_mode(net),
            ffi::SURVIVAL_FINISHED.get(),
            !session_saves_loading(),
            crate::timeline::access(),
        )
    }
}

// SessionSaves::(anonymous namespace)::ValidMap
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_valid_map(path: Ptr) -> bool {
    unsafe { archive::available_map(text::bytes(path)) }
}

// SessionSaves::(anonymous namespace)::Read
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_read(
    slot_2: i32,
    record: Ptr,
) -> bool {
    unsafe {
        let Some((bytes, _)) = local_card(slot_2).and_then(|card| card.read()) else {
            return false;
        };
        reader::decode(&bytes, &mut *record.cast::<Value>(), false).is_ok()
    }
}

// SessionSaves::(anonymous namespace)::ValidArenaState
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_valid_arena_state(
    v: Ptr,
) -> bool {
    unsafe { archive::validate(&writer::encode(&*v.cast::<Value>(), false), false) }
}

// SessionSaves::(anonymous namespace)::ValidWorld
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_valid_world(world: Ptr) -> bool {
    unsafe {
        let data = &*world.cast::<Value>();
        archive::validate(&writer::encode(data, false), true)
            && super::weapon_inventory::valid_card(data)
    }
}

// SessionSaves::(anonymous namespace)::WorldReady
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_world_ready() -> bool {
    unsafe {
        let engine: Ptr = ffi::engine_instance();
        let graph: Ptr = ffi::engine_get_scene_graph(engine);
        let online: Ptr = ffi::online_instance();
        {
            let tmp = std::pin::pin!(Storage::<4108>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (((((!(ffi::online_is_active(online) && ffi::online_lobby_waiting(online))
                && ffi::engine_is_level_loaded(engine))
                && !graph.is_null())
                && !(*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null())
                && !(*graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).is_null())
                && ((*((*graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE))
                    .cast::<u32>() as i32)
                    == (K_IN_GAME as i32)))
                && ffi::session_saves_anonymous_namespace_valid_map(tmp_3.create(|dst| {
                    session_saves_anonymous_namespace_map_path(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::path_get_original_path_str(
                                dst,
                                tmp.create(|dst| {
                                    ffi::engine_get_latest_level_path(dst, engine);
                                }),
                            );
                        }),
                    );
                }))
        }
    }
}

// SessionSaves::(anonymous namespace)::CurrentMap
unsafe fn session_saves_anonymous_namespace_current_map(output: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4108>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            session_saves_anonymous_namespace_map_path(
                output,
                tmp_2.create(|dst| {
                    ffi::path_get_original_path_str(
                        dst,
                        tmp.create(|dst| {
                            ffi::engine_get_latest_level_path(dst, ffi::engine_instance());
                        }),
                    );
                }),
            );
            output
        }
    }
}

// SessionSaves::(anonymous namespace)::ValidCompetitiveSave
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_valid_competitive_save(
    save: Ptr,
) -> bool {
    unsafe {
        let world: Ptr = ffi::value_at(save, c_text(c"world"));
        if !(ffi::value_is_member(world, c_text(c"match_score"))) {
            return true;
        }
        let score: Ptr = ffi::value_at(world, c_text(c"match_score"));
        let mode: Ptr = ffi::value_at(save, c_text(c"mode"));
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((((!ffi::value_is_string(mode)
                || !(ffi::pv_p_rules_is_mode(tmp.create(|dst| {
                    ffi::value_as_string(dst, mode);
                }))))
                || !(ffi::value_as_bool(ffi::value_at(save, c_text(c"lobby")))))
                || ffi::value_is_null(score))
                || !ffi::match_score_valid_save(score))
                || (ffi::value_as_bool(ffi::value_at(score, c_text(c"final")))
                    && view::characters(tmp_2.create(|dst| {
                        ffi::value_as_string(dst, ffi::value_at(score, c_text(c"winner")));
                    }))
                    .is_empty())
        } {
            return false;
        }
        let saved_seats_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
        let saved_seats = saved_seats_storage.create(|dst| {
            ffi::init_set_2(dst);
        });
        {
            let range2: Ptr =
                ffi::value_at(ffi::value_at(save, c_text(c"slots")), c_text(c"slots"));
            let begin2_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::value_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<16>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::value_end(dst, range2);
            });
            while ffi::value_iterator_base_different(begin2, end2) {
                {
                    let slot_2: Ptr = ffi::value_const_iterator_star(begin2);
                    {
                        {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_4.create(|dst| {
                                ffi::set_insert_2(
                                    dst,
                                    saved_seats,
                                    tmp_3.create(|dst| {
                                        ffi::value_as_string(
                                            dst,
                                            ffi::value_at(slot_2, c_text(c"uid")),
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                ffi::value_const_iterator_next(begin2);
            }
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range2_2: Ptr = tmp_5.create(|dst| {
                ffi::value_get_member_names(dst, ffi::value_at(score, c_text(c"players")));
            });
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                {
                    let uid: Ptr = view::cursor(begin2_2);
                    {
                        if !(ffi::set_count(saved_seats, uid) != 0u64) {
                            return false;
                        }
                    }
                }
                view::advance_cursor(begin2_2, 32);
            }
        }
        let teams_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let teams = teams_storage.create(|dst| {
            ffi::init_set(dst);
        });
        {
            let range2_3: Ptr = ffi::value_at(score, c_text(c"teams"));
            let begin2_3_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin2_3 = begin2_3_storage.create(|dst| {
                ffi::value_begin(dst, range2_3);
            });
            let end2_3_storage = std::pin::pin!(Storage::<16>::new(None));
            let end2_3 = end2_3_storage.create(|dst| {
                ffi::value_end(dst, range2_3);
            });
            while ffi::value_iterator_base_different(begin2_3, end2_3) {
                {
                    let row: Ptr = ffi::value_const_iterator_star(begin2_3);
                    {
                        if {
                            let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                            (ffi::value_as_int(ffi::value_at_2(row, 0i32)) > 4096i32)
                                || !(*((tmp_7.create(|dst| {
                                    ffi::set_insert(
                                        dst,
                                        teams,
                                        tmp_6.put(ffi::value_as_int(ffi::value_at_2(row, 0i32))),
                                    );
                                }))
                                .add(PAIR_SECOND))
                                .cast::<bool>())
                        } {
                            return false;
                        }
                    }
                }
                ffi::value_const_iterator_next(begin2_3);
            }
        }
        true
    }
}

// The mod owns both the stable ID and the choice of actor. These fields
// only carry short argument lists, never paths or executable script.
fn spawn_field(bytes: &[u8], payload: bool) -> bool {
    !bytes.is_empty()
        && bytes.len() <= if payload { 768 } else { 96 }
        && bytes.iter().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(b, b'.' | b'-' | b'_')
                || (payload && matches!(b, b' ' | b'+'))
        })
}

// SessionSaves::(anonymous namespace)::ResetGameRun
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_reset_game_run(net: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let range2: Ptr = tmp.create(|dst| {
                ffi::online_get_player_states(dst, net);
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
                    let seat: Ptr = view::cursor(begin2);
                    {
                        if {
                            let tmp_2 = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
                            *seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                                && *((tmp_2.create(|dst| {
                                    ffi::friendly_progression_get_build(
                                        dst,
                                        *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                    );
                                }))
                                .add(BUILD_RECRUITED))
                                .cast::<bool>()
                        } {
                            ffi::online_remove_lobby_player(
                                net,
                                *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                ffi::online_lobby_host_player_id(net),
                            );
                        }
                    }
                }
                view::advance_cursor(begin2, 72);
            }
        }
        ffi::friendly_progression_new_session(true);
        ffi::online_reset_mode_challenge(net);
        ffi::session_mods_clear();
    }
}

// SessionSaves::Exists
pub(crate) unsafe extern "C" fn session_saves_exists(slot_2: i32) -> bool {
    unsafe {
        let r_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let r = r_storage.create(|dst| {
            ffi::init_value_5(dst);
        });
        ffi::session_saves_anonymous_namespace_read(slot_2, r)
    }
}

pub(crate) unsafe extern "C" fn session_saves_list(output: Ptr) -> Ptr {
    unsafe {
        let ids = archive::manual_slots(&super::host_values::write_path());
        let bytes = serde_json::to_vec(&ids).expect("integer save IDs");
        text::from_bytes(output, bytes.as_ptr().cast_mut(), bytes.len() as u64);
        output
    }
}

pub(crate) unsafe extern "C" fn session_saves_card(output: Ptr, slot: i32, field: Ptr) -> Ptr {
    unsafe {
        let value = std::str::from_utf8(text::bytes(field)).ok()
            .and_then(|name| local_card(slot)?.field(name)).unwrap_or_default();
        text::from_bytes(output, value.as_ptr().cast_mut(), value.len() as u64);
        output
    }
}

pub(crate) unsafe fn save_new() -> i32 {
    unsafe {
        let root = super::host_values::write_path();
        for id in 1..=i32::MAX {
            if REQUESTS.contains(id) {
                continue;
            }
            let Some(card) = archive::Card::new(&root, id) else { break };
            match card.occupied() {
                Ok(true) => continue,
                Ok(false) => return if session_saves_save(id) { id } else { -1 },
                Err(_) => break,
            }
        }
        ffi::basic_string_assign(cards::status(), c_text(c"Could not allocate a new save."));
        -1
    }
}

// SessionSaves::Status
pub(crate) unsafe extern "C" fn session_saves_status(output: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_4(output, cards::status());
        output
    }
}

// SessionSaves::CanWrite
pub(crate) unsafe extern "C" fn session_saves_can_write() -> bool {
    unsafe {
        ffi::session_saves_anonymous_namespace_writable()
            && ffi::session_saves_anonymous_namespace_world_ready()
    }
}

// SessionSaves::Delete
pub(crate) unsafe extern "C" fn session_saves_delete(slot_2: i32, expected_image: Ptr) -> bool {
    unsafe {
        let net: Ptr = ffi::online_instance();
        if ffi::online_is_client(net)
            || ffi::online_lobby_migration_busy(net)
            || in_stage(Stage::OpenLobby)
            || in_stage(Stage::LoadWorld)
            || timeline::slot::pending()
        {
            ffi::basic_string_assign(
                cards::status(),
                c_text(c"A save cannot be deleted during a session transition."),
            );
            return false;
        }
        let result_2 = match (
            local_card(slot_2),
            std::str::from_utf8(text::bytes(expected_image)),
        ) {
            (Some(card), Ok(expected)) => card.delete(expected),
            _ => 0,
        };
        if result_2 != 1i32 {
            ffi::basic_string_assign(
                cards::status(),
                if result_2 == 0i32 {
                    c_text(c"This save has changed. Select it again to delete it.")
                } else {
                    c_text(c"The save could not be deleted.")
                },
            );
            return false;
        }
        REQUESTS.set(slot_2, false);
        if slot_2 == 0i32 {
            INITIAL_SAVE.set(false);
        }
        if (in_stage(Stage::WaitingForStart))
            && (slot_2 == PENDING_SLOT.get())
        {
            ffi::session_saves_leave_lobby();
            ffi::session_saves_anonymous_namespace_reset_game_run(net);
            ffi::online_broadcast_lobby(net);
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign_2(
                cards::status(),
                tmp_7.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        if slot_2 == 0i32 {
                            tmp_4.create(|dst| {
                                ffi::init_basic_string_3(dst, c_text(c"Autosave"));
                            })
                        } else {
                            tmp_6.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c"Slot "),
                                    tmp_5.create(|dst| {
                                        ffi::std_to_string(dst, slot_2);
                                    }),
                                );
                            })
                        },
                        c_text(c" deleted."),
                    );
                }),
            );
        }
        true
    }
}

// SessionSaves::Save
pub(crate) unsafe extern "C" fn session_saves_save(slot_2: i32) -> bool {
    unsafe {
        if slot_2 < 1 {
            return false;
        }
        if !ffi::session_saves_can_write() {
            ffi::basic_string_assign(
                cards::status(),
                if ffi::online_lobby_honour_mode(ffi::online_instance()) {
                    c_text(c"Honour mode disables saving.")
                } else {
                    c_text(c"A save cannot be made right now.")
                },
            );
            return false;
        }
        REQUESTS.set(slot_2, true);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign_2(
                cards::status(),
                tmp_3.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"Saving slot "),
                                tmp.create(|dst| {
                                    ffi::std_to_string(dst, slot_2);
                                }),
                            );
                        }),
                        c_text(c"\xe2\x80\xa6"),
                    );
                }),
            );
        }
        true
    }
}

// SessionSaves::Loading
pub(crate) unsafe extern "C" fn session_saves_loading() -> bool {
    !in_stage(Stage::Idle) || timeline::slot::pending()
}

// SessionSaves::HasSoloRoster
pub(crate) unsafe extern "C" fn session_saves_has_solo_roster() -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ((in_stage(Stage::LoadWorld))
                && ffi::value_equal(
                    ffi::value_at_3(cards::pending(), c_text(c"single_player")),
                    tmp.create(|dst| {
                        ffi::init_value_6(dst, true);
                    }),
                ))
                && ffi::value_is_member(cards::pending(), c_text(c"slots"))
        }
    }
}

// SessionSaves::RestoreSoloRoster
pub(crate) unsafe extern "C" fn session_saves_restore_solo_roster() {
    unsafe {
        if ffi::session_saves_has_solo_roster()
            && !(ffi::online_restore_lobby_slots(
                ffi::online_instance(),
                ffi::value_at_3(cards::pending(), c_text(c"slots")),
            ))
        {
            ffi::basic_string_assign(
                cards::status(),
                c_text(c"Could not restore the saved companions."),
            );
            ffi::session_saves_leave_lobby();
        }
    }
}

// SessionSaves::ResumingGameplay
pub(crate) unsafe extern "C" fn session_saves_resuming_gameplay() -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            (in_stage(Stage::LoadWorld))
                && ffi::value_equal(
                    ffi::value_at_3(
                        ffi::value_at_3(cards::pending(), c_text(c"world")),
                        c_text(c"cinematic"),
                    ),
                    tmp.create(|dst| {
                        ffi::init_value_6(dst, false);
                    }),
                )
        }
    }
}

// SessionSaves::SetCampaignTransition
pub(crate) unsafe extern "C" fn session_saves_set_campaign_transition(
    waiting: bool,
    destination: Ptr,
) {
    unsafe {
        if ((ffi::online_is_client(ffi::online_instance())
            || (view::characters(destination).len() > (4096i32 as u64)))
            || (ffi::basic_string_find_first_of(destination, c_text(c"\x0d\x0a"))
                != 18446744073709551615u64))
            || (ffi::basic_string_find_2(destination, 0i8) != 18446744073709551615u64)
        {
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                cards::campaign_transition(),
                if waiting {
                    tmp.create(|dst| {
                        ffi::init_value_4(dst, destination);
                    })
                } else {
                    tmp_2.create(|dst| {
                        ffi::init_value_5(dst);
                    })
                },
            );
        }
        if waiting {
            ffi::session_saves_autosave();
        }
    }
}

// SessionSaves::CampaignTransition
pub(crate) unsafe extern "C" fn session_saves_campaign_transition(destination: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign_2(
                destination,
                if ffi::value_is_string(cards::campaign_transition()) {
                    tmp.create(|dst| {
                        ffi::value_as_string(dst, cards::campaign_transition());
                    })
                } else {
                    tmp_2.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c""));
                    })
                },
            );
        }
        !(ffi::online_is_client(ffi::online_instance()))
            && ffi::value_is_string(cards::campaign_transition())
    }
}

// SessionSaves::Autosave
pub(crate) unsafe extern "C" fn session_saves_autosave() {
    unsafe {
        if ffi::session_saves_anonymous_namespace_writable() {
            REQUESTS.set(0, true);
        }
    }
}

// SessionSaves::FinishSurvivalRun
pub(crate) unsafe extern "C" fn session_saves_finish_survival_run() {
    unsafe {
        let net: Ptr = ffi::online_instance();
        if ((ffi::SURVIVAL_FINISHED.get() || !ffi::online_is_hosting(net))
            || !ffi::online_is_survival_mode(net))
            || ffi::online_lobby_waiting(net)
        {
            return;
        }
        ffi::SURVIVAL_FINISHED.set(true);
        // A queued save would capture the defeated world. Preserve the last playable checkpoint.
        REQUESTS.clear();
        INITIAL_SAVE.set(false);
        crate::online::friendly_progression::finish_survival_upgrades();
    }
}

// SessionSaves::EndSurvivalRun
pub(crate) unsafe extern "C" fn session_saves_end_survival_run() -> bool {
    unsafe {
        let net: Ptr = ffi::online_instance();
        if ((!(ffi::SURVIVAL_FINISHED.get()) || !ffi::online_is_hosting(net))
            || !ffi::online_is_survival_mode(net))
            || ffi::session_saves_loading()
        {
            return false;
        }
        ffi::online_end_lobby_game(net, ffi::online_lobby_host_player_id(net))
    }
}

// SessionSaves::RetrySurvivalRun
pub(crate) unsafe extern "C" fn session_saves_retry_survival_run() -> bool {
    unsafe {
        let net: Ptr = ffi::online_instance();
        if (((!ffi::online_is_hosting(net) || !ffi::online_is_survival_mode(net))
            || ffi::online_lobby_waiting(net))
            || ffi::session_saves_loading())
            || !ffi::session_saves_anonymous_namespace_world_ready()
        {
            return false;
        }
        if !(ffi::SURVIVAL_RETRY.get()) {
            ffi::SURVIVAL_RETRY.set(true);
            ffi::online_roll_survival_retry_seed(net);
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::engine_scriptable_ui_callback(
                    ffi::engine_instance(),
                    tmp.create(|dst| {
                        session_saves_anonymous_namespace_current_map(dst);
                    }),
                );
            }
        }
        true
    }
}

// SessionSaves::OnReturnToLobby
pub(crate) unsafe extern "C" fn session_saves_on_return_to_lobby() {
    unsafe {
        // Loading a card intentionally queues a replacement after the old scene closes.
        if !in_stage(Stage::OpenLobby) {
            ffi::session_saves_leave_lobby();
        }
        ffi::SURVIVAL_RETRY.set(false);
        REQUESTS.clear();
        INITIAL_SAVE.set(false);
        ffi::session_saves_anonymous_namespace_reset_game_run(ffi::online_instance());
    }
}

// SessionSaves::SceneLoaded
pub(crate) unsafe extern "C" fn session_saves_scene_loaded() {
    unsafe {
        ffi::CLIENT_SCENE.set(ffi::online_is_client(ffi::online_instance()));
        // A saved map already has its original shared unlock pool. Fresh maps
        // sample the participating profiles once, before the first game tick.
        if !in_stage(Stage::LoadWorld) {
            ffi::friendly_progression_capture_map_upgrades();
        }
        // Survival saves only after the director has published a playable battery.
        let net: Ptr = ffi::online_instance();
        INITIAL_SAVE.set(
            !ffi::CLIENT_SCENE.get()
                && !(ffi::online_is_hosting(net) && ffi::online_is_survival_mode(net)),
        );
        SCENE_READY.set(Some(std::time::Instant::now()));
    }
}

// SessionSaves::SceneClosed
pub(crate) unsafe extern "C" fn session_saves_scene_closed() {
    unsafe {
        // The old director can publish or award XP up to its last simulation tick.
        // Reset here, before the new map deploys its roster or reads the director.
        if ffi::SURVIVAL_RETRY.get() {
            ffi::SURVIVAL_RETRY.set(false);
            ffi::session_saves_anonymous_namespace_reset_game_run(ffi::online_instance());
        }
        REQUESTS.clear();
        INITIAL_SAVE.set(false);
        ffi::SURVIVAL_FINISHED.set(false);
        ARENA_ROUND.set(0i32);
        ffi::value_clear(cards::arena_points());
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                cards::arena_state(),
                tmp.create(|dst| {
                    ffi::init_value_5(dst);
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                cards::campaign_transition(),
                tmp_2.create(|dst| {
                    ffi::init_value_5(dst);
                }),
            );
        }
    }
}

// SessionSaves::LeaveLobby
pub(crate) unsafe extern "C" fn session_saves_leave_lobby() {
    unsafe {
        enter(Stage::Idle);
        DIRECT_LOAD.set(None);
        PENDING_SLOT.set(1i32.wrapping_neg());
        ffi::value_clear(cards::pending());
        ffi::LEDGER_APPLIED.set(false);
        ffi::ARENA_ARMED.set(false);
        ffi::WORLD_APPLIED.set(false);
        ffi::value_clear(cards::arena_restore());
    }
}

// SessionSaves::LobbySlot
pub(crate) unsafe extern "C" fn session_saves_lobby_slot(
    mode: Ptr,
    campaign: Ptr,
    map: Ptr,
    build: bool,
) -> i32 {
    unsafe {
        if !in_stage(Stage::WaitingForStart) {
            return -1;
        }
        let pending = &*cards::pending().cast::<Value>();
        let level = normalized_map(text::bytes(map));
        let saved = archive::Selection {
            mode: pending.field_bytes(b"mode"),
            campaign: pending.field_bytes(b"campaign"),
            map: pending.field_bytes(b"map"),
            build: pending
                .lookup(b"rules")
                .is_some_and(|v| v.field_bool(b"build")),
            layout: pending.field_int(b"layout"),
        };
        let current = archive::Selection {
            mode: text::bytes(mode),
            campaign: text::bytes(campaign),
            map: &level,
            build,
            layout: ffi::online_lobby_layout(ffi::online_instance()) as i32,
        };
        archive::matching_slot(PENDING_SLOT.get(), saved, current)
    }
}

// SessionSaves::ResumeLobby
pub(crate) unsafe extern "C" fn session_saves_resume_lobby(
    mode: Ptr,
    campaign: Ptr,
    map: Ptr,
    build: bool,
) -> bool {
    unsafe {
        if !in_stage(Stage::WaitingForStart) {
            return false;
        }
        let net: Ptr = ffi::online_instance();
        if (ffi::session_saves_lobby_slot(mode, campaign, map, build) < 0i32)
            || (ffi::session_saves_lobby_slot(
                ffi::online_lobby_mode(net),
                ffi::online_lobby_campaign(net),
                ffi::online_lobby_map(net),
                ffi::online_lobby_build(net),
            ) < 0i32)
        {
            ffi::session_saves_leave_lobby();
            ffi::session_saves_anonymous_namespace_reset_game_run(ffi::online_instance());
            return false;
        }
        // Keep roster edits made in the restored lobby, including removal of a unit.
        ffi::session_mods_keep_lobby_edits(ffi::value_at_3(
            cards::pending(),
            c_text(c"session_mods"),
        ));
        enter(Stage::LoadWorld);
        ffi::value_assign(
            cards::arena_restore(),
            ffi::value_at_3(cards::pending(), c_text(c"world")),
        );
        true
    }
}

// SessionSaves::Load
pub(crate) unsafe extern "C" fn session_saves_load(slot_2: i32) -> bool {
    unsafe { load_card(slot_2, false) }
}

unsafe fn queue_recording(slot_2: i32, r: Ptr) -> bool {
    unsafe {
        if let Err(reason) =
            timeline::slot::queue(slot_2, (&*r.cast::<Value>()).field_bytes(b"map"))
        {
            eprintln!("Cannot resume slot {slot_2}: {reason}");
            text::assign_n(
                cards::status(),
                reason.as_ptr().cast_mut(),
                reason.len() as u64,
            );
            return false;
        }
        REQUESTS.clear();
        session_saves_leave_lobby();
        SCENE_READY.set(None);
        let map = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        ffi::engine_scriptable_ui_callback(
            ffi::engine_instance(),
            map.create(|dst| ffi::value_as_string(dst, ffi::value_at_3(r, c_text(c"map")))),
        );
        ffi::basic_string_clear(cards::status());
        true
    }
}

unsafe fn load_card(slot_2: i32, returning: bool) -> bool {
    unsafe {
        if timeline::access().read_only() || LOAD_ON_RETURN.get().is_some() {
            return false;
        }
        let net: Ptr = ffi::online_instance();
        if timeline::slot::pending()
            || ffi::online_is_client(net)
            || ffi::online_lobby_migration_busy(net)
        {
            return false;
        }
        let r_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let r = r_storage.create(|dst| {
            ffi::init_value_5(dst);
        });
        if !ffi::session_saves_anonymous_namespace_read(slot_2, r) {
            ffi::basic_string_assign(cards::status(), c_text(c"The save is unavailable."));
            return false;
        }
        if (&*r.cast::<Value>()).field_int(b"version") == archive::history::RUN_VERSION as i32 {
            // A kept full game has no second world to overlay on the tape.
            if !timeline::active() || ffi::online_is_active(net) {
                ffi::basic_string_assign(
                    cards::status(),
                    c_text(c"Open this full game from Load game on the main menu."),
                );
                return false;
            }
            return queue_recording(slot_2, r);
        }
        ffi::session_mods_migrate_save(r);
        if !(ffi::session_mods_validate(
            ffi::value_at_3(r, c_text(c"session_mods")),
            SAVE,
            cards::status(),
        )) {
            return false;
        }
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<4108>::new(None));
            let map = tmp.create(|dst| {
                ffi::value_as_string(dst, ffi::value_at_3(r, c_text(c"map")));
            });
            !archive::available_map(text::bytes(map))
                || !ffi::path_is_valid(tmp_2.create(|dst| {
                    ffi::find_file_path(dst, map, K_ANY_PATH as i32, false);
                }))
        } {
            ffi::basic_string_assign(
                cards::status(),
                c_text(c"The save or its map is unavailable."),
            );
            return false;
        }
        let arena: Ptr = ffi::value_at_3(ffi::value_at_3(r, c_text(c"world")), c_text(c"arena"));
        if ffi::value_is_object(arena)
            && ffi::value_is_int(ffi::value_at_3(arena, c_text(c"phase")))
        {
            let phase: i32 = ffi::value_as_int(ffi::value_at_3(arena, c_text(c"phase")));
            let migrated: i32 = archive::phase(phase);
            if phase != migrated {
                {
                    let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_3(arena, c_text(c"phase")),
                        tmp_3.create(|dst| {
                            ffi::init_value_7(dst, migrated);
                        }),
                    );
                }
                ffi::session_mods_close_legacy_round_shop(ffi::value_at_3(
                    r,
                    c_text(c"session_mods"),
                ));
            }
        }
        let campaign_id_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let campaign_id = campaign_id_storage.create(|dst| {
            ffi::value_as_string(dst, ffi::value_at_3(r, c_text(c"campaign")));
        });
        if {
            let tmp_4 = std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !view::characters(campaign_id).is_empty()
                && view::characters(tmp_5.create(|dst| {
                    ffi::fixed_string_str(
                        dst,
                        (tmp_4.create(|dst| {
                            ffi::mod_loading_get_campaign(
                                dst,
                                ffi::mod_loading_instance(),
                                campaign_id,
                            );
                        }))
                        .add(CAMPAIGN_ID),
                    );
                }))
                .is_empty()
        } {
            ffi::basic_string_assign(
                cards::status(),
                c_text(c"The saved campaign is unavailable."),
            );
            return false;
        }
        let transition: Ptr = ffi::value_at_3(
            ffi::value_at_3(r, c_text(c"world")),
            c_text(c"campaign_transition"),
        );
        if !ffi::value_is_null(transition) {
            let mut valid: bool = {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                (!view::characters(campaign_id).is_empty() && ffi::value_is_string(transition))
                    && view::characters(tmp_6.create(|dst| {
                        ffi::value_as_string(dst, transition);
                    }))
                    .is_empty()
            };
            if ffi::value_is_string(transition) {
                {
                    let tmp_7 = std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
                    let range3: Ptr = (tmp_7.create(|dst| {
                        ffi::mod_loading_get_campaign(
                            dst,
                            ffi::mod_loading_instance(),
                            campaign_id,
                        );
                    }))
                    .add(CAMPAIGN_LEVELS);
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<824>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<824>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let level: Ptr = view::cursor(begin3);
                            {
                                if {
                                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::std_equal_2(
                                        tmp_8.create(|dst| {
                                            ffi::fixed_string_str_2(dst, level.add(LEVEL_ID));
                                        }),
                                        tmp_9.create(|dst| {
                                            ffi::value_as_string(dst, transition);
                                        }),
                                    )
                                } {
                                    valid = true;
                                }
                            }
                        }
                        view::advance_cursor(begin3, 824);
                    }
                }
            }
            if !valid {
                ffi::basic_string_assign(
                    cards::status(),
                    c_text(c"The saved campaign transition is unavailable."),
                );
                return false;
            }
        }
        let rules: Ptr = ffi::value_at_3(r, c_text(c"rules"));
        if !(ffi::session_saves_anonymous_namespace_valid_world(ffi::value_at_3(
            r,
            c_text(c"world"),
        ))) || !ffi::online_validate_game_rules(net, rules)
        {
            ffi::basic_string_assign(
                cards::status(),
                c_text(c"The save contains invalid game settings or world state."),
            );
            return false;
        }
        let route: i32 = {
            let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            archive::route(
                ffi::value_equal(
                    ffi::value_at_3(r, c_text(c"single_player")),
                    tmp_10.create(|dst| {
                        ffi::init_value_6(dst, true);
                    }),
                ),
                ffi::value_as_bool(ffi::value_at_3(r, c_text(c"lobby"))),
                ffi::pv_p_rules_is_mode(tmp_11.create(|dst| {
                    ffi::value_as_string(dst, ffi::value_at_3(r, c_text(c"mode")));
                })),
                ffi::value_is_member(r, c_text(c"slots")),
                ffi::online_is_active(net) && !ffi::online_is_local_only_session(net),
            )
        };
        if route < 0i32 {
            ffi::basic_string_assign(cards::status(), c_text(c"Invalid single-player mode."));
            return false;
        }
        if ((route & 1i32) != 0i32)
            && !(ffi::online_validate_lobby_slots(net, ffi::value_at_3(r, c_text(c"slots"))))
        {
            ffi::basic_string_assign(
                cards::status(),
                c_text(c"The saved roster cannot accommodate the connected players."),
            );
            return false;
        }
        if !ffi::session_saves_anonymous_namespace_valid_competitive_save(r) {
            ffi::basic_string_assign(
                cards::status(),
                c_text(c"The save contains invalid competitive scores."),
            );
            return false;
        }
        // End the live timeline on the same confirmed tick everywhere.
        // Party membership must be evaluated against the real lobby, not
        // the simulation where all controllers look like local players.
        if crate::screening::playing() {
            if timeline::access() != timeline::Access::Host
                || timeline::views::request_end() != Some(true)
            {
                return false;
            }
            LOAD_ON_RETURN.set(Some(slot_2));
            REQUESTS.clear();
            ffi::basic_string_clear(cards::status());
            return true;
        }
        // The direct-level route has no campaign or roster to reopen. Applying
        // its legacy snapshot *after* Init would reroll the map and duplicate
        // any actors the scripts just created. Resume the verified prefix once.
        let card = &*r.cast::<Value>();
        if route == 0
            && timeline::active()
            && !ffi::online_is_active(net)
            && !card.field_bool(b"single_player")
            && card.field_bytes(b"campaign").is_empty()
            && card.field_bytes(b"mode").is_empty()
            && card.lookup(b"timeline").is_some()
        {
            return queue_recording(slot_2, r);
        }
        REQUESTS.clear();
        ffi::LEDGER_APPLIED.set(false);
        ffi::ARENA_ARMED.set(false);
        ffi::WORLD_APPLIED.set(false);
        ffi::value_assign(cards::pending(), ffi::std_move(r));
        PENDING_SLOT.set(slot_2);
        DIRECT_LOAD.set(
            (route & 2 != 0 && (returning || ffi::engine_is_level_loaded(ffi::engine_instance())))
                .then(|| {
                    let saved = &*cards::pending().cast::<Value>();
                    Occupants::current(net)
                        .filter(|people| people.fits(saved.field(b"slots")))
                        .map_or(Resume::ChooseSeats, Resume::Continue)
                }),
        );
        if (route & 2i32) != 0i32 {
            ffi::online_clear_single_player(net);
            let local_only: bool = {
                let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_bool(tmp_13.create(|dst| {
                    ffi::value_get(
                        dst,
                        cards::pending(),
                        c_text(c"local_only"),
                        tmp_12.create(|dst| {
                            ffi::init_value_6(dst, false);
                        }),
                    );
                }))
            };
            if !ffi::online_is_active(net) && !ffi::online_begin_lobby(net, local_only) {
                ffi::session_saves_leave_lobby();
                ffi::basic_string_assign(
                    cards::status(),
                    c_text(c"Could not open the saved lobby."),
                );
                return false;
            }
            if ((ffi::online_is_local_only_session(net)
                && ffi::value_as_bool(ffi::value_at_3(cards::pending(), c_text(c"lobby"))))
                && !local_only)
                && !(ffi::online_open_lobby_to_network(net, ffi::online_lobby_host_player_id(net)))
            {
                ffi::session_saves_leave_lobby();
                ffi::basic_string_assign(
                    cards::status(),
                    c_text(c"Could not open the saved network lobby."),
                );
                return false;
            }
            enter(Stage::OpenLobby);
            if ffi::online_lobby_waiting(net) {
                ffi::engine_return_to_lobby(ffi::engine_instance());
            } else {
                if !(ffi::online_end_lobby_game(net, ffi::online_lobby_host_player_id(net))) {
                    ffi::session_saves_leave_lobby();
                    ffi::basic_string_assign(
                        cards::status(),
                        c_text(c"Could not leave the current match."),
                    );
                    return false;
                }
            }
        } else {
            enter(Stage::LoadWorld);
            ffi::value_assign(
                cards::arena_restore(),
                ffi::value_at_3(cards::pending(), c_text(c"world")),
            );
            ffi::online_restore_single_player(net, cards::pending());
            ffi::online_restore_game_rules(
                net,
                ffi::value_at_3(cards::pending(), c_text(c"rules")),
            );
            ffi::session_mods_restore(
                ffi::value_at_3(cards::pending(), c_text(c"session_mods")),
                SAVE,
            );
            let campaign_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let campaign = campaign_storage.create(|dst| {
                ffi::value_as_string(dst, ffi::value_at_3(cards::pending(), c_text(c"campaign")));
            });
            if !view::characters(campaign).is_empty() {
                {
                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::engine_scriptable_ui_callback(
                        ffi::engine_instance(),
                        tmp_14.create(|dst| {
                            ffi::std_add_4(dst, c_text(c"set_campaign "), campaign);
                        }),
                    );
                }
            }
            let lookup_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let lookup = lookup_storage.create(|dst| {
                ffi::init_basic_string_4(dst, campaign);
            });
            let level_id_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let level_id = level_id_storage.create(|dst| {
                ffi::init_basic_string_2(dst);
            });
            if !view::characters(lookup).is_empty() {
                {
                    let tmp_15 = std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
                    let range3_2: Ptr = (tmp_15.create(|dst| {
                        ffi::mod_loading_get_campaign(dst, ffi::mod_loading_instance(), lookup);
                    }))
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
                            let entry: Ptr = view::cursor(begin3_2);
                            {
                                if {
                                    let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::std_equal_2(
                                        tmp_16.create(|dst| {
                                            ffi::level_asset_path(dst, entry);
                                        }),
                                        tmp_17.create(|dst| {
                                            ffi::value_as_string(
                                                dst,
                                                ffi::value_at_3(cards::pending(), c_text(c"map")),
                                            );
                                        }),
                                    )
                                } {
                                    {
                                        let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign_2(
                                            level_id,
                                            tmp_18.create(|dst| {
                                                ffi::fixed_string_str_2(dst, entry.add(LEVEL_ID));
                                            }),
                                        );
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin3_2, 824);
                    }
                }
            }
            {
                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::engine_scriptable_ui_callback(
                    ffi::engine_instance(),
                    if view::characters(level_id).is_empty() {
                        tmp_19.create(|dst| {
                            ffi::value_as_string(
                                dst,
                                ffi::value_at_3(cards::pending(), c_text(c"map")),
                            );
                        })
                    } else {
                        tmp_20.create(|dst| {
                            ffi::std_add_4(dst, c_text(c"load_campaign_level "), level_id);
                        })
                    },
                );
            }
            // The old scene may still be live until the queued load runs.
            SCENE_READY.set(None);
        }
        ffi::basic_string_clear(cards::status());
        true
    }
}

thread_local! {
    static INITIAL_SAVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static SCENE_READY: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
}

// Preserve Overdone's strict one-second delay for untaped games. A fixed
// game must run a second of this chapter, even after loading, pausing,
// changing playback speed or rolling speculative inputs back.
fn initial_due(confirmed: Option<u64>, ready: Option<std::time::Instant>) -> bool {
    let Some(start) = ready else { return false };
    match confirmed {
        Some(ticks) => ticks > 120,
        None => start.elapsed() > std::time::Duration::from_secs(1),
    }
}

pub(crate) unsafe fn session_saves_update(confirmed: Option<u64>) {
    unsafe {
        let engine: Ptr = ffi::engine_instance();
        let net: Ptr = ffi::online_instance();
        if !crate::screening::isolated()
            && !ffi::engine_is_level_loaded(engine)
            && let Some(slot) = LOAD_ON_RETURN.take()
        {
            if ffi::online_lobby_waiting(net) && ffi::online_is_hosting(net) {
                load_card(slot, true);
            }
            return;
        }
        if ((in_stage(Stage::OpenLobby)) && ffi::online_lobby_waiting(net))
            && !ffi::engine_is_level_loaded(engine)
        {
            if ffi::value_as_bool(ffi::value_at_3(cards::pending(), c_text(c"lobby")))
                && !(ffi::online_restore_lobby_slots(
                    net,
                    ffi::value_at_3(cards::pending(), c_text(c"slots")),
                ))
            {
                ffi::basic_string_assign(
                    cards::status(),
                    c_text(c"The saved slots could not be restored."),
                );
                ffi::session_saves_leave_lobby();
                return;
            }
            ffi::online_restore_game_rules(
                net,
                ffi::value_at_3(cards::pending(), c_text(c"rules")),
            );
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::online_set_lobby_selection(
                    net,
                    tmp.create(|dst| {
                        ffi::value_as_string(
                            dst,
                            ffi::value_at_3(cards::pending(), c_text(c"mode")),
                        );
                    }),
                    tmp_2.create(|dst| {
                        ffi::value_as_string(
                            dst,
                            ffi::value_at_3(cards::pending(), c_text(c"campaign")),
                        );
                    }),
                    tmp_3.create(|dst| {
                        ffi::value_as_string(
                            dst,
                            ffi::value_at_3(cards::pending(), c_text(c"map")),
                        );
                    }),
                    ffi::value_as_bool(ffi::value_at_3(
                        ffi::value_at_3(cards::pending(), c_text(c"rules")),
                        c_text(c"build"),
                    )),
                    ffi::online_lobby_host_player_id(net),
                    ffi::value_as_int(tmp_5.create(|dst| {
                        ffi::value_get(
                            dst,
                            cards::pending(),
                            c_text(c"layout"),
                            tmp_4.create(|dst| {
                                ffi::init_value_7(dst, 0i32);
                            }),
                        );
                    })),
                );
            }
            ffi::session_mods_restore(
                ffi::value_at_3(cards::pending(), c_text(c"session_mods")),
                SAVE,
            );
            enter(Stage::WaitingForStart);
            ffi::online_broadcast_lobby(net);
            if let Some(before) = DIRECT_LOAD.take() {
                // Let normal teardown release the old scene before launching.
                // Never bypass the saved ready check or start a different map
                // if a mod rejected the saved selection.
                let reason = if !matches!((before, Occupants::current(net)),
                    (Resume::Continue(a), Some(b)) if a.same_party(&b))
                {
                    c"Check the saved player assignments before continuing."
                } else if !super::lobby::party::can_start() {
                    c"Ready up with the other parties to resume."
                } else {
                    let empty = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let blank = empty.create(|dst| text::empty(dst));
                    let host = ffi::online_lobby_host_player_id(net);
                    if super::lobby::online_lobby_save_slot(net) == PENDING_SLOT.get()
                        && super::lobby::online_start_lobby_game(net, blank, blank, false, host)
                    {
                        return;
                    }
                    c"Check the saved map and players before continuing."
                };
                ffi::basic_string_assign(cards::status(), c_text(reason));
            }
        }
        if (!ffi::session_saves_anonymous_namespace_world_ready()
            || *engine.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>())
            || ffi::online_is_client(net)
        {
            return;
        }
        if {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (((in_stage(Stage::LoadWorld)) && SCENE_READY.get().is_some())
                && ffi::std_equal_2(
                    tmp_7.create(|dst| {
                        session_saves_anonymous_namespace_current_map(dst);
                    }),
                    tmp_8.create(|dst| {
                        ffi::value_as_string(
                            dst,
                            ffi::value_at_3(cards::pending(), c_text(c"map")),
                        );
                    }),
                ))
                && (!ffi::online_is_hosting(net)
                    || *net.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>())
        } {
            if !(ffi::LEDGER_APPLIED.get()) {
                // Level entry resets pending XP and shopping time. Restore these once,
                // after deployment, including when Arena is waiting for shoppers.
                if !(ffi::value_as_bool(ffi::value_at_3(cards::pending(), c_text(c"lobby")))) {
                    ffi::online_restore_game_rules(
                        net,
                        ffi::value_at_3(cards::pending(), c_text(c"rules")),
                    );
                }
                ffi::session_mods_restore_gameplay(cards::pending());
                ffi::LEDGER_APPLIED.set(true);
            }
            if {
                let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                (ffi::value_as_int(tmp_10.create(|dst| {
                    ffi::value_get(
                        dst,
                        cards::arena_restore(),
                        c_text(c"round"),
                        tmp_9.create(|dst| {
                            ffi::init_value_7(dst, 0i32);
                        }),
                    );
                })) > 0i32)
                    && (ARENA_ROUND.get() == 0i32)
            } {
                return;
            }
            let graph: Ptr = ffi::engine_get_scene_graph(engine);
            let world: Ptr = ffi::value_at_3(cards::pending(), c_text(c"world"));
            {
                let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                let range2: Ptr = tmp_11.create(|dst| {
                    ffi::online_get_player_states(dst, net);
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
                    'body_1: {
                        let seat: Ptr = view::cursor(begin2);
                        {
                            if {
                                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                (!(*seat.add(PLAYER_STATE_CONNECTED).cast::<bool>())
                                    && !(*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()))
                                    || !(ffi::value_is_member_2(
                                        ffi::value_at(world, c_text(c"actors")),
                                        tmp_13.create(|dst| {
                                            ffi::std_add(
                                                dst,
                                                c_text(c"seat"),
                                                tmp_12.create(|dst| {
                                                    ffi::std_to_string_2(
                                                        dst,
                                                        *seat
                                                            .add(PLAYER_STATE_PLAYER_ID)
                                                            .cast::<u32>(),
                                                    );
                                                }),
                                            );
                                        }),
                                    ))
                            } {
                                break 'body_1;
                            }
                            if (*seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() < 0i32)
                                || !(ffi::scene_graph_does_object_with_id_exist(
                                    graph,
                                    *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                ))
                            {
                                return;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
            if (ARENA_ROUND.get() == 0i32)
                && !(ffi::WORLD_APPLIED.get())
            {
                let level: Ptr = *ffi::engine_get_scene_graph(engine)
                    .add(SCENE_GRAPH_LEVEL)
                    .cast::<Ptr>();
                if {
                    let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_equal(
                        ffi::value_at_3(
                            ffi::value_at_3(cards::pending(), c_text(c"world")),
                            c_text(c"cinematic"),
                        ),
                        tmp_14.create(|dst| {
                            ffi::init_value_6(dst, false);
                        }),
                    ) && ffi::level_dialogue_camera_control(level)
                } {
                    {
                        let tmp_15 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::level_message(
                            level,
                            tmp_15.create(|dst| {
                                ffi::init_basic_string_3(dst, c_text(c"skip_dialogue"));
                            }),
                        );
                    }
                    return;
                }
                let scene = &*world.cast::<Value>();
                world::restore(graph, net, scene);
                // Install only after level entry has reset the campaign locals
                // and the saved shop ledger is in place.
                *cards::campaign_transition().cast::<Value>() = scene.field(b"campaign_transition").clone();
                ffi::WORLD_APPLIED.set(true);
                return;
            }
            let Some(mut inventories) = world::inventories(graph, net, &*world.cast::<Value>()) else {
                return;
            };
            let floor = (ffi::online_is_hosting(net) && ffi::online_is_survival_mode(net))
                .then(|| super::weapon_inventory::floor_plan(&*world.cast::<Value>()));
            super::weapon_inventory::equipment::restore(graph, net, &mut inventories, floor.as_ref());
            if ffi::online_is_hosting(net) {
                if let Some(plan) = floor {
                    plan.restore(graph, net);
                }
                // Competitive respawn timers depend on each restored seat's vitals.
                if ffi::online_is_competitive(net) {
                    ffi::match_score_restore(
                        ffi::value_at(world, c_text(c"match_score")),
                        ffi::value_at(world, c_text(c"actors")),
                    );
                }
                for gear in &inventories {
                    if crate::main::scenegraph::actor_by_id(graph, gear.actor).is_some() {
                        let message = format!("session_inventory_restored {}", gear.actor);
                        let level = graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read();
                        crate::calls::with_text(message.as_bytes(), |s| ffi::level_message(level, s));
                    }
                }
                ffi::online_broadcast_lobby(net);
            }
            ffi::session_saves_leave_lobby();
            INITIAL_SAVE.set(false);
        }
        if in_stage(Stage::Idle) && INITIAL_SAVE.get() && initial_due(confirmed, SCENE_READY.get())
        {
            INITIAL_SAVE.set(false);
            ffi::session_saves_autosave();
        }
    }
}

// SessionSaves::ArenaArmed
pub(crate) extern "C" fn session_saves_arena_armed() {
    ffi::ARENA_ARMED.set(true);
}

// SessionSaves::ArenaRound
pub(crate) unsafe extern "C" fn session_saves_arena_round(mut round: i32) -> i32 {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ((in_stage(Stage::LoadWorld))
                && ffi::value_is_null(ffi::value_at_3(cards::arena_restore(), c_text(c"arena"))))
                && (ffi::value_as_int(tmp_2.create(|dst| {
                    ffi::value_get(
                        dst,
                        cards::arena_restore(),
                        c_text(c"round"),
                        tmp.create(|dst| {
                            ffi::init_value_7(dst, 0i32);
                        }),
                    );
                })) > 0i32)
        } {
            round = ffi::value_as_int(ffi::value_at_3(cards::arena_restore(), c_text(c"round")));
        }
        ARENA_ROUND.set(round);
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                cards::arena_points(),
                tmp_3.create(|dst| {
                    ffi::init_value(dst, OBJECT_VALUE);
                }),
            );
        }
        round
    }
}

// SessionSaves::ArenaPoints
pub(crate) unsafe extern "C" fn session_saves_arena_points(avatar: i32, mut points: i32) -> i32 {
    unsafe {
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let obj: Ptr = if !graph.is_null() {
            ffi::scene_graph_get_object_from_id(graph, avatar)
        } else {
            NULL
        };
        if obj.is_null() || ((ffi::object_get_type(obj) as i32) != (MOVEMENT_OBJECT as i32)) {
            return points;
        }
        let net = ffi::online_instance();
        if let Some(name) = world::Seats::read(net).key(net, obj) {
            let key = name.as_bytes();
            if in_stage(Stage::LoadWorld) {
                let saved = &*cards::arena_restore().cast::<Value>();
                if saved.field(b"arena").null()
                    && let Some(old) = saved.field(b"points").field(key).int()
                {
                    points = old;
                }
            }
            *(*cards::arena_points().cast::<Value>()).member(key) = Value::integer(points);
        }
        points
    }
}

// SessionSaves::ArenaState
pub(crate) unsafe extern "C" fn session_saves_arena_state(state: Ptr) {
    unsafe {
        if ffi::online_is_client(ffi::online_instance())
            || (view::characters(state).len() > 16777216u64)
        {
            return;
        }
        let value_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let value = value_storage.create(|dst| {
            ffi::init_value_5(dst);
        });
        if {
            !(ffi::reader_parse_2(state, value, false))
                || !ffi::session_saves_anonymous_namespace_valid_arena_state(value)
        } {
            return;
        }
        ffi::value_assign(cards::arena_state(), ffi::std_move(value));
        ARENA_ROUND.set(ffi::value_as_int(ffi::value_at_3(cards::arena_state(), c_text(c"round"))));
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                cards::arena_points(),
                tmp_2.create(|dst| {
                    ffi::init_value(dst, OBJECT_VALUE);
                }),
            );
        }
        {
            let range1: Ptr = ffi::value_at_3(cards::arena_state(), c_text(c"fighters"));
            let begin1_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::value_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::value_end_2(dst, range1);
            });
            while ffi::value_iterator_base_different(begin1, end1) {
                {
                    let fighter: Ptr = ffi::value_iterator_star(begin1);
                    {
                        {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::value_assign(
                                ffi::value_at_4(
                                    cards::arena_points(),
                                    tmp_3.create(|dst| {
                                        ffi::value_as_string(
                                            dst,
                                            ffi::value_at(fighter, c_text(c"key")),
                                        );
                                    }),
                                ),
                                ffi::value_at(fighter, c_text(c"points")),
                            );
                        }
                    }
                }
                ffi::value_iterator_next(begin1);
            }
        }
    }
}

// SessionSaves::ArenaRestore
pub(crate) unsafe extern "C" fn session_saves_arena_restore(output: Ptr) -> Ptr {
    unsafe {
        // Progression includes the remaining shop time. Let native restoration
        // apply that ledger before the Arena decides whether to deploy or shop.
        {
            (if ((in_stage(Stage::LoadWorld)) && ffi::LEDGER_APPLIED.get())
                && ffi::value_is_object(ffi::value_at_3(cards::arena_restore(), c_text(c"arena")))
            {
                ffi::fast_writer_write(
                    output,
                    ffi::value_at_3(cards::arena_restore(), c_text(c"arena")),
                )
            } else {
                ffi::init_basic_string_3(output, c_text(c""))
            });
            output
        }
    }
}
pub mod timeline;

#[cfg(test)]
mod initial_tests {
    use super::*;
    #[test]
    fn autosave_waits_for_this_chapter() {
        let now = std::time::Instant::now();
        assert!(!initial_due(Some(5000), None));
        assert!(!initial_due(None, Some(now)));
        let old = now
            .checked_sub(std::time::Duration::from_secs(60))
            .unwrap_or(now);
        assert!(!initial_due(Some(0), Some(old)));
        assert!(!initial_due(Some(120), Some(old)));
        assert!(initial_due(Some(121), Some(now)));
    }
}
