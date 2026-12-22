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
    static DIRECT_LOAD: std::cell::Cell<Option<Resume>> = const { std::cell::Cell::new(None) };
    static PENDING_SLOT: std::cell::Cell<i32> = const { std::cell::Cell::new(-1) };
}

pub mod archive;
pub mod cards;
use super::lobby::party::Occupants;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view, zero_bytes};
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
const SAVED_VITALS_KNOCKED_OUT: usize = 0;
const SAVED_VITALS_TEMP_HEALTH: usize = 4;
const SAVED_VITALS_BLOOD_HEALTH: usize = 8;
const SAVED_VITALS_PERMANENT_HEALTH: usize = 12;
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
const PAIR_FIRST: usize = 0;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const PLAYER_STATE_SCREEN: usize = 16;
const RECT_LEFT: usize = 0;
const RECT_BOTTOM: usize = 4;
const RECT_RIGHT: usize = 8;
const RECT_TOP: usize = 12;
const SCENE_GRAPH_LEVEL_NAME: usize = 4824;
const PAIR_SECOND_2: usize = 32;
const CAMPAIGN_TITLE: usize = 65;
const LEVEL_TITLE: usize = 33;
const K_IN_GAME: u32 = 0u32;
const ARRAY_VALUE: u32 = 6u32;
const OBJECT_VALUE: u32 = 7u32;
const SAVE: i32 = 1i32;
const K_ANY_PATH: u32 = 31u32;
const MOVEMENT_OBJECT: u32 = 21u32;

unsafe fn local_card(slot: i32) -> Option<archive::Card> {
    unsafe { archive::Card::new(&super::host_values::write_path(), slot) }
}

// SessionSaves::(anonymous namespace)::Image
unsafe fn session_saves_anonymous_namespace_image(output: Ptr, slot_2: i32, record: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add_2(
                output,
                tmp_5.create(|dst| {
                    ffi::std_add_3(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp_2.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        c_text(c"Textures/SessionSaves/slot"),
                                        tmp.create(|dst| {
                                            ffi::std_to_string(dst, slot_2);
                                        }),
                                    );
                                }),
                                c_text(c"-"),
                            );
                        }),
                        tmp_4.create(|dst| {
                            ffi::value_as_string(dst, ffi::value_at(record, c_text(c"image_id")));
                        }),
                    );
                }),
                c_text(c".jpg"),
            );
            output
        }
    }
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

// SessionSaves::(anonymous namespace)::Slot
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_slot(slot_2: i32) -> bool {
    cards::slot_bit(slot_2) != 0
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

unsafe fn commit_card(slot: i32, record: &Value, rgb: &[u8]) -> bool {
    let Some(card) = (unsafe { local_card(slot) }) else {
        return false;
    };
    let Some(jpeg) =
        crate::images::raster::jpeg(rgb, archive::WIDTH as u32, archive::HEIGHT as u32, 80)
    else {
        return false;
    };
    card.publish(&writer::encode(record, false), &jpeg).is_ok()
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
        if !archive::validate(&writer::encode(&*world.cast::<Value>(), false), true) {
            return false;
        }
        // Inventory validation resolves the asset handles against active mods.
        let items_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let items = items_storage.create(|dst| {
            ffi::init_set(dst);
        });
        let paths_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
        let paths = paths_storage.create(|dst| {
            ffi::init_set_2(dst);
        });
        {
            let range2: Ptr = ffi::value_at(world, c_text(c"actors"));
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
                    let actor: Ptr = ffi::value_const_iterator_star(begin2);
                    {
                        if ffi::value_is_member(actor, c_text(c"inventory")) {
                            if !(ffi::weapon_inventory_valid_save(
                                ffi::value_at(actor, c_text(c"inventory")),
                                paths,
                            )) {
                                return false;
                            }
                            {
                                let range4: Ptr = ffi::value_at(actor, c_text(c"inventory"));
                                let begin4_storage = std::pin::pin!(Storage::<16>::new(None));
                                let begin4 = begin4_storage.create(|dst| {
                                    ffi::value_begin(dst, range4);
                                });
                                let end4_storage = std::pin::pin!(Storage::<16>::new(None));
                                let end4 = end4_storage.create(|dst| {
                                    ffi::value_end(dst, range4);
                                });
                                while ffi::value_iterator_base_different(begin4, end4) {
                                    {
                                        let slot_2: Ptr = ffi::value_const_iterator_star(begin4);
                                        {
                                            if {
                                                let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                                                let tmp_5 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                ffi::value_is_member(slot_2, c_text(c"map_item"))
                                                    && !(*((tmp_5.create(|dst| {
                                                        ffi::set_insert(
                                                            dst,
                                                            items,
                                                            tmp_4.put(ffi::value_as_int(
                                                                ffi::value_at(
                                                                    slot_2,
                                                                    c_text(c"map_item"),
                                                                ),
                                                            )),
                                                        );
                                                    }))
                                                    .add(PAIR_SECOND))
                                                    .cast::<bool>())
                                            } {
                                                return false;
                                            }
                                        }
                                    }
                                    ffi::value_const_iterator_next(begin4);
                                }
                            }
                        }
                    }
                }
                ffi::value_const_iterator_next(begin2);
            }
        }
        ffi::weapon_inventory_valid_floor(
            ffi::value_at(world, c_text(c"survival_floor")),
            paths,
            items,
        )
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

// SessionSaves::(anonymous namespace)::Vector
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_vector(
    output: Ptr,
    v: Ptr,
) -> Ptr {
    unsafe {
        let out_value_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let out_value = out_value_storage.create(|dst| {
            ffi::init_value(dst, ARRAY_VALUE);
        });
        {
            let mut i: i32 = 0i32;
            while i < 3i32 {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_append(
                            out_value,
                            tmp.create(|dst| {
                                ffi::init_value_2(
                                    dst,
                                    *(v.wrapping_offset((i as isize).wrapping_mul(4))).cast::<f32>()
                                        as f64,
                                );
                            }),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::init_value_3(output, out_value);
        output
    }
}

// SessionSaves::(anonymous namespace)::ValidVec
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_valid_vec(v: Ptr) -> bool {
    unsafe {
        if !ffi::value_is_array(v) || (ffi::value_size(v) != (3i32 as u32)) {
            return false;
        }
        {
            let range2: Ptr = v;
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
                    let n: Ptr = ffi::value_const_iterator_star(begin2);
                    {
                        if (!ffi::value_is_numeric(n)
                            || !(ffi::std_isfinite(ffi::value_as_double(n))))
                            || (ffi::std_abs(ffi::value_as_double(n)) > 1000000_f64)
                        {
                            return false;
                        }
                    }
                }
                ffi::value_const_iterator_next(begin2);
            }
        }
        true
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

// SessionSaves::(anonymous namespace)::Vec
pub(crate) unsafe fn session_saves_anonymous_namespace_vec(v: Ptr) -> crate::view::Components<3> {
    unsafe {
        view::Components::<3>([
            ffi::value_as_float(ffi::value_at_2(v, 0i32)),
            ffi::value_as_float(ffi::value_at_2(v, 1i32)),
            ffi::value_as_float(ffi::value_at_2(v, 2i32)),
        ])
    }
}

// SessionSaves::(anonymous namespace)::ActorKey
unsafe fn session_saves_anonymous_namespace_actor_key(output: Ptr, actor: Ptr) -> Ptr {
    unsafe {
        let net: Ptr = ffi::online_instance();
        let seat_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let seat = seat_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        if ffi::online_is_active(net)
            && ffi::online_try_get_player_state(net, seat, ffi::object_get_id(actor))
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_add(
                    output,
                    c_text(c"seat"),
                    tmp.create(|dst| {
                        ffi::std_to_string_2(dst, *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>());
                    }),
                );
                return output;
            }
        }
        if !ffi::online_is_active(net) && *actor.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_add(
                    output,
                    c_text(c"solo"),
                    tmp_2.create(|dst| {
                        ffi::std_to_string(
                            dst,
                            *actor.add(MOVEMENT_OBJECT_CONTROLLER_ID).cast::<i32>(),
                        );
                    }),
                );
                return output;
            }
        }
        if *actor.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>()
            || *actor.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>()
        {
            ffi::init_basic_string_2(output);
            return output;
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add(
                output,
                c_text(c"actor"),
                tmp_3.create(|dst| {
                    ffi::std_to_string(
                        dst,
                        if ffi::online_is_active(net) {
                            ffi::online_get_original_id(net, ffi::object_get_id(actor))
                        } else {
                            ffi::object_get_id(actor)
                        },
                    );
                }),
            );
            output
        }
    }
}

// SessionSaves::(anonymous namespace)::CaptureWorld
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_capture_world(
    output: Ptr,
    graph: Ptr,
) -> Ptr {
    unsafe {
        let world_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let world = world_storage.create(|dst| {
            ffi::init_value(dst, OBJECT_VALUE);
        });
        {
            let range2: Ptr = graph.add(SCENE_GRAPH_HOTSPOTS);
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
                    let obj: Ptr = *view::cursor(begin2).cast::<Ptr>();
                    {
                        let hotspot: Ptr = obj;
                        if {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::hotspot_has_script(hotspot)
                                && ffi::hotspot_has_function(
                                    hotspot,
                                    tmp.create(|dst| {
                                        ffi::init_basic_string_3(
                                            dst,
                                            c_text(c"string SessionCheckpointState()"),
                                        );
                                    }),
                                )
                        } {
                            {
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_5 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_4(
                                        ffi::value_at_3(world, c_text(c"goals")),
                                        tmp_2.create(|dst| {
                                            ffi::std_to_string(dst, ffi::object_get_id(hotspot));
                                        }),
                                    ),
                                    tmp_5.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            tmp_4.create(|dst| {
                                                ffi::hotspot_query_string_function(
                                                    dst,
                                                    hotspot,
                                                    tmp_3.create(|dst| {
                                                        ffi::init_basic_string_3(
                                                            dst,
                                                            c_text(
                                                                c"string SessionCheckpointState()",
                                                            ),
                                                        );
                                                    }),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 8);
            }
        }
        {
            let range2_2: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                'body_2: {
                    let obj_2: Ptr = *view::cursor(begin2_2).cast::<Ptr>();
                    {
                        let actor: Ptr = obj_2;
                        let key_value_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let key_value = key_value_storage.create(|dst| {
                            session_saves_anonymous_namespace_actor_key(dst, actor);
                        });
                        if {
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            view::characters(key_value).is_empty()
                                || !(ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string_3(dst, c_text(c"knocked_out"));
                                    }),
                                ))
                        } {
                            break 'body_2;
                        }
                        let row_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row = row_storage.create(|dst| {
                            ffi::init_value_5(dst);
                        });
                        {
                            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(row, c_text(c"pos")),
                                tmp_7.create(|dst| {
                                    session_saves_anonymous_namespace_vector(
                                        dst,
                                        actor.add(MOVEMENT_OBJECT_POSITION),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(row, c_text(c"facing")),
                                tmp_9.create(|dst| {
                                    session_saves_anonymous_namespace_vector(
                                        dst,
                                        tmp_8.create(|dst| {
                                            ffi::movement_object_get_facing(actor).store(dst);
                                        }),
                                    );
                                }),
                            );
                        }
                        if !(ffi::session_saves_anonymous_namespace_valid_vec(ffi::value_at_3(
                            row,
                            c_text(c"pos"),
                        ))) || !(ffi::session_saves_anonymous_namespace_valid_vec(
                            ffi::value_at_3(row, c_text(c"facing")),
                        )) {
                            break 'body_2;
                        }
                        {
                            let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(row, c_text(c"enabled")),
                                tmp_10.create(|dst| {
                                    ffi::init_value_6(
                                        dst,
                                        *actor.add(OBJECT_ENABLED).cast::<bool>(),
                                    );
                                }),
                            );
                        }
                        let params: Ptr = ffi::object_get_script_params(actor);
                        if {
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::online_is_competitive(ffi::online_instance())
                                && ffi::script_params_has_param(
                                    params,
                                    tmp_11.create(|dst| {
                                        ffi::init_basic_string_3(
                                            dst,
                                            c_text(c"Competitive Spawn Pressure"),
                                        );
                                    }),
                                )
                        } {
                            let snapshot: Ptr = ffi::value_at_3(row, c_text(c"spawn_scaling"));
                            {
                                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_13 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_3(snapshot, c_text(c"pressure")),
                                    tmp_13.create(|dst| {
                                        ffi::init_value_2(
                                            dst,
                                            ffi::script_params_as_get_float(
                                                params,
                                                tmp_12.create(|dst| {
                                                    ffi::init_basic_string_3(
                                                        dst,
                                                        c_text(c"Competitive Spawn Pressure"),
                                                    );
                                                }),
                                            ) as f64,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_15 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_3(snapshot, c_text(c"humans")),
                                    tmp_15.create(|dst| {
                                        ffi::init_value_7(
                                            dst,
                                            ffi::script_params_as_get_int(
                                                params,
                                                tmp_14.create(|dst| {
                                                    ffi::init_basic_string_3(
                                                        dst,
                                                        c_text(c"Competitive Spawn Humans"),
                                                    );
                                                }),
                                            ),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_17 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_3(snapshot, c_text(c"bots")),
                                    tmp_17.create(|dst| {
                                        ffi::init_value_7(
                                            dst,
                                            ffi::script_params_as_get_int(
                                                params,
                                                tmp_16.create(|dst| {
                                                    ffi::init_basic_string_3(
                                                        dst,
                                                        c_text(c"Competitive Spawn Bots"),
                                                    );
                                                }),
                                            ),
                                        );
                                    }),
                                );
                            }
                        }
                        let ko: i32 = {
                            let tmp_18 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_get_int_var(
                                actor,
                                tmp_18.create(|dst| {
                                    ffi::init_basic_string_3(dst, c_text(c"knocked_out"));
                                }),
                            )
                        };
                        // A remote defeat can reach the director ahead of its avatar update.
                        {
                            let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(row, c_text(c"ko")),
                                tmp_19.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        if (ko == 0i32)
                                            && ffi::match_score_confirmed_defeat(
                                                ffi::object_get_id(actor),
                                            )
                                        {
                                            2i32
                                        } else {
                                            ko
                                        },
                                    );
                                }),
                            );
                        }
                        if {
                            let tmp_20 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (((ffi::basic_string_compare(
                                key_value,
                                0i32 as u64,
                                4i32 as u64,
                                c_text(c"seat"),
                            ) == 0i32)
                                || (ffi::basic_string_compare(
                                    key_value,
                                    0i32 as u64,
                                    4i32 as u64,
                                    c_text(c"solo"),
                                ) == 0i32))
                                && !ffi::movement_object_rigged_object(actor).is_null())
                                && ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_20.create(|dst| {
                                        ffi::init_basic_string_3(dst, c_text(c"weapon_slots"));
                                    }),
                                )
                        } {
                            {
                                let tmp_21 = std::pin::pin!(Storage::<32>::new(None));
                                let tmp_22 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_3(row, c_text(c"inventory")),
                                    tmp_22.create(|dst| {
                                        ffi::weapon_inventory_save(
                                            dst,
                                            tmp_21.create(|dst| {
                                                ffi::init_weapon_inventory(dst, graph, actor);
                                            }),
                                        );
                                    }),
                                );
                            }
                            let owed: i32 =
                                ffi::online_pending_weapon_loadout(ffi::online_instance(), actor);
                            if owed != 0i32 {
                                {
                                    let tmp_23 =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                    ffi::value_assign(
                                        ffi::value_at_3(row, c_text(c"pending_sockets")),
                                        tmp_23.create(|dst| {
                                            ffi::init_value_7(dst, owed);
                                        }),
                                    );
                                }
                            }
                        }
                        {
                            let tmp_24 = std::pin::pin!(Storage::<24>::new(None));
                            let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
                            let range3: Ptr = tmp_25.create(|dst| {
                                {
                                    let items = tmp_24.create(|dst| {
                                        {
                                            zero_bytes(dst, 24);
                                            *dst.add(0).cast::<Ptr>() = c_text(c"temp_health");
                                            *dst.add(8).cast::<Ptr>() = c_text(c"blood_health");
                                            *dst.add(16).cast::<Ptr>() =
                                                c_text(c"permanent_health");
                                        };
                                    });
                                    *dst.cast::<Ptr>() = items;
                                    *dst.add(8).cast::<usize>() = 3;
                                };
                            });
                            let mut begin3: Ptr = ffi::initializer_list_begin(range3);
                            let end3: Ptr = ffi::initializer_list_end(range3);
                            while begin3 != end3 {
                                {
                                    let stat: Ptr = *begin3.cast::<Ptr>();
                                    {
                                        if {
                                            let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::movement_object_as_has_var(
                                                actor,
                                                tmp_26.create(|dst| {
                                                    ffi::init_basic_string_3(dst, stat);
                                                }),
                                            )
                                        } {
                                            {
                                                let tmp_27 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_28 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_assign(
                                                    ffi::value_at_3(row, stat),
                                                    tmp_28.create(|dst| {
                                                        ffi::init_value_2(
                                                            dst,
                                                            ffi::movement_object_as_get_float_var(
                                                                actor,
                                                                tmp_27.create(|dst| {
                                                                    ffi::init_basic_string_3(
                                                                        dst, stat,
                                                                    );
                                                                }),
                                                            )
                                                                as f64,
                                                        );
                                                    }),
                                                );
                                            }
                                        }
                                    }
                                }
                                begin3 = begin3.wrapping_offset((1i32 as isize) * 8);
                            }
                        }
                        ffi::value_assign(
                            ffi::value_at_4(ffi::value_at_3(world, c_text(c"actors")), key_value),
                            row,
                        );
                    }
                }
                view::advance_cursor(begin2_2, 8);
            }
        }
        if ffi::online_is_survival_mode(ffi::online_instance()) {
            {
                let tmp_29 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_3(world, c_text(c"survival_floor")),
                    tmp_29.create(|dst| {
                        ffi::weapon_inventory_save_survival_floor(dst, graph);
                    }),
                );
            }
        }
        {
            let tmp_30 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(world, c_text(c"cinematic")),
                tmp_30.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        ffi::level_dialogue_camera_control(
                            *graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                        ),
                    );
                }),
            );
        }
        {
            let tmp_31 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(world, c_text(c"round")),
                tmp_31.create(|dst| {
                    ffi::init_value_7(dst, ARENA_ROUND.get());
                }),
            );
        }
        ffi::value_assign(
            ffi::value_at_3(world, c_text(c"points")),
            cards::arena_points(),
        );
        if !(ffi::value_is_null(cards::arena_state())) {
            ffi::value_assign(
                ffi::value_at_3(world, c_text(c"arena")),
                cards::arena_state(),
            );
        }
        if !(ffi::value_is_null(cards::campaign_transition())) {
            ffi::value_assign(
                ffi::value_at_3(world, c_text(c"campaign_transition")),
                cards::campaign_transition(),
            );
        }
        ffi::init_value_3(output, world);
        output
    }
}

// SessionSaves::(anonymous namespace)::RestoreWorld
pub(crate) unsafe extern "C" fn session_saves_anonymous_namespace_restore_world(world: Ptr) {
    unsafe {
        let net: Ptr = ffi::online_instance();
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        {
            let range2: Ptr = graph.add(SCENE_GRAPH_HOTSPOTS);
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
                    let obj: Ptr = *view::cursor(begin2).cast::<Ptr>();
                    {
                        let h: Ptr = obj;
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let saved: Ptr = ffi::value_at_5(
                            ffi::value_at(world, c_text(c"goals")),
                            tmp.create(|dst| {
                                ffi::std_to_string(dst, ffi::object_get_id(h));
                            }),
                        );
                        if {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (ffi::value_is_string(saved) && ffi::hotspot_has_script(h))
                                && ffi::hotspot_has_function(
                                    h,
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string_3(
                                            dst,
                                            c_text(c"string SessionCheckpointState()"),
                                        );
                                    }),
                                )
                        } {
                            let value_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let value = value_storage.create(|dst| {
                                ffi::value_as_string(dst, saved);
                            });
                            if ffi::basic_string_find_first_not_of(value, c_text(c"0123456789 -"))
                                == 18446744073709551615u64
                            {
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::object_receive_script_message(
                                        h,
                                        tmp_3.create(|dst| {
                                            ffi::std_add_4(dst, c_text(c"session_restore "), value);
                                        }),
                                    );
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 8);
            }
        }
        {
            let range2_2: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                'body_2: {
                    let obj_2: Ptr = *view::cursor(begin2_2).cast::<Ptr>();
                    {
                        let actor: Ptr = obj_2;
                        let key_value_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let key_value = key_value_storage.create(|dst| {
                            session_saves_anonymous_namespace_actor_key(dst, actor);
                        });
                        let actors: Ptr = ffi::value_at(world, c_text(c"actors"));
                        if (!ffi::value_is_member_2(actors, key_value)
                            && ffi::online_is_hosting(net))
                            && (ffi::object_get_id(actor)
                                == ffi::online_campaign_main_avatar_id(net))
                        {
                            ffi::basic_string_assign(key_value, c_text(c"solo0"));
                        }
                        let row: Ptr = ffi::value_at_5(actors, key_value);
                        if {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ((((!ffi::value_is_object(row)
                                || !(ffi::value_is_bool(ffi::value_at(row, c_text(c"enabled")))))
                                || !(ffi::value_is_int(ffi::value_at(row, c_text(c"ko")))))
                                || !(ffi::session_saves_anonymous_namespace_valid_vec(
                                    ffi::value_at(row, c_text(c"pos")),
                                )))
                                || !(ffi::session_saves_anonymous_namespace_valid_vec(
                                    ffi::value_at(row, c_text(c"facing")),
                                )))
                                || !(ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_4.create(|dst| {
                                        ffi::init_basic_string_3(dst, c_text(c"knocked_out"));
                                    }),
                                ))
                        } {
                            break 'body_2;
                        }
                        let position_storage = std::pin::pin!(Storage::<12>::new(None));
                        let position = position_storage.create(|dst| {
                            ffi::session_saves_anonymous_namespace_vec(ffi::value_at(
                                row,
                                c_text(c"pos"),
                            ))
                            .store(dst);
                        });
                        let facing_storage = std::pin::pin!(Storage::<12>::new(None));
                        let facing = facing_storage.create(|dst| {
                            ffi::session_saves_anonymous_namespace_vec(ffi::value_at(
                                row,
                                c_text(c"facing"),
                            ))
                            .store(dst);
                        });
                        if ffi::online_is_competitive(net)
                            && ffi::value_is_member(row, c_text(c"spawn_scaling"))
                        {
                            let snapshot: Ptr = ffi::value_at(row, c_text(c"spawn_scaling"));
                            let params: Ptr = ffi::object_get_script_params(actor);
                            {
                                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_params_as_set_float(
                                    params,
                                    tmp_5.create(|dst| {
                                        ffi::init_basic_string_3(
                                            dst,
                                            c_text(c"Competitive Spawn Pressure"),
                                        );
                                    }),
                                    ffi::value_as_float(ffi::value_at(
                                        snapshot,
                                        c_text(c"pressure"),
                                    )),
                                );
                            }
                            {
                                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_params_as_set_int(
                                    params,
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string_3(
                                            dst,
                                            c_text(c"Competitive Spawn Humans"),
                                        );
                                    }),
                                    ffi::value_as_int(ffi::value_at(snapshot, c_text(c"humans"))),
                                );
                            }
                            {
                                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_params_as_set_int(
                                    params,
                                    tmp_7.create(|dst| {
                                        ffi::init_basic_string_3(
                                            dst,
                                            c_text(c"Competitive Spawn Bots"),
                                        );
                                    }),
                                    ffi::value_as_int(ffi::value_at(snapshot, c_text(c"bots"))),
                                );
                            }
                        }
                        if (ffi::online_is_hosting(net)
                            && ffi::online_is_player_character(net, ffi::object_get_id(actor)))
                            && ffi::value_as_bool(ffi::value_at(row, c_text(c"enabled")))
                        {
                            let vitals_storage = std::pin::pin!(Storage::<16>::new(None));
                            let vitals = vitals_storage.create(|dst| {
                                ffi::init_saved_vitals(dst);
                            });
                            *vitals.add(SAVED_VITALS_KNOCKED_OUT).cast::<i32>() =
                                ffi::value_as_int(ffi::value_at(row, c_text(c"ko")));
                            {
                                let tmp_8 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_9 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *vitals.add(SAVED_VITALS_TEMP_HEALTH).cast::<f32>() =
                                    ffi::value_as_float(tmp_9.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            row,
                                            c_text(c"temp_health"),
                                            tmp_8.create(|dst| {
                                                ffi::init_value_2(dst, 1.0f32 as f64);
                                            }),
                                        );
                                    }));
                            }
                            {
                                let tmp_10 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_11 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *vitals.add(SAVED_VITALS_BLOOD_HEALTH).cast::<f32>() =
                                    ffi::value_as_float(tmp_11.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            row,
                                            c_text(c"blood_health"),
                                            tmp_10.create(|dst| {
                                                ffi::init_value_2(dst, 1.0f32 as f64);
                                            }),
                                        );
                                    }));
                            }
                            {
                                let tmp_12 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_13 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *vitals.add(SAVED_VITALS_PERMANENT_HEALTH).cast::<f32>() =
                                    ffi::value_as_float(tmp_13.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            row,
                                            c_text(c"permanent_health"),
                                            tmp_12.create(|dst| {
                                                ffi::init_value_2(dst, 1.0f32 as f64);
                                            }),
                                        );
                                    }));
                            }
                            ffi::online_place_avatar(
                                net,
                                ffi::object_get_id(actor),
                                position,
                                facing,
                                1i32.wrapping_neg(),
                                vitals,
                            );
                        }
                        view::Components::<3>::load(position)
                            .store(actor.add(MOVEMENT_OBJECT_POSITION));
                        {
                            let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_14.create(|dst| {
                                (view::Components::<3>::splat(0i32 as f32)).store(dst);
                            }))
                            .store(actor.add(MOVEMENT_OBJECT_VELOCITY));
                        }
                        if view::Components::<3>::load(facing).length_squared() > 0.001_f32 {
                            {
                                let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                                ffi::movement_object_set_rotation_from_facing(
                                    actor,
                                    crate::view::Components::<3>::load(tmp_15.create(|dst| {
                                        copy_bytes(facing, dst, 12);
                                    })),
                                );
                            }
                        }
                        if {
                            let tmp_16 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_has_function(
                                actor,
                                tmp_16.create(|dst| {
                                    ffi::init_basic_string_3(
                                        dst,
                                        c_text(c"void FixDiscontinuity()"),
                                    );
                                }),
                            )
                        } {
                            {
                                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_execute(
                                    actor,
                                    tmp_17.create(|dst| {
                                        ffi::init_basic_string_3(
                                            dst,
                                            c_text(c"FixDiscontinuity();"),
                                        );
                                    }),
                                );
                            }
                        }
                        ffi::object_set_enabled(
                            obj_2,
                            ffi::value_as_bool(ffi::value_at(row, c_text(c"enabled"))),
                        );
                        if ffi::online_is_hosting(net) {
                            ffi::online_send(
                                net,
                                ffi::object_get_id(actor),
                                *actor.add(OBJECT_ENABLED).cast::<bool>(),
                            );
                        }
                        let ko: i32 = ffi::value_as_int(ffi::value_at(row, c_text(c"ko")));
                        if {
                            let tmp_18 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ((ko > 0i32) && (ko <= 2i32))
                                && ffi::movement_object_has_function(
                                    actor,
                                    tmp_18.create(|dst| {
                                        ffi::init_basic_string_3(
                                            dst,
                                            c_text(c"void Ragdoll(RagdollType)"),
                                        );
                                    }),
                                )
                        } {
                            {
                                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_execute(
                                    actor,
                                    tmp_19.create(|dst| {
                                        ffi::init_basic_string_3(
                                            dst,
                                            c_text(c"Ragdoll(_RGDL_LIMP);"),
                                        );
                                    }),
                                );
                            }
                        }
                        {
                            let tmp_20 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_set_int_var(
                                actor,
                                tmp_20.create(|dst| {
                                    ffi::init_basic_string_3(dst, c_text(c"knocked_out"));
                                }),
                                ko,
                            );
                        }
                        {
                            let tmp_21 = std::pin::pin!(Storage::<24>::new(None));
                            let tmp_22 = std::pin::pin!(Storage::<16>::new(None));
                            let range3: Ptr = tmp_22.create(|dst| {
                                {
                                    let items = tmp_21.create(|dst| {
                                        {
                                            zero_bytes(dst, 24);
                                            *dst.add(0).cast::<Ptr>() = c_text(c"temp_health");
                                            *dst.add(8).cast::<Ptr>() = c_text(c"blood_health");
                                            *dst.add(16).cast::<Ptr>() =
                                                c_text(c"permanent_health");
                                        };
                                    });
                                    *dst.cast::<Ptr>() = items;
                                    *dst.add(8).cast::<usize>() = 3;
                                };
                            });
                            let mut begin3: Ptr = ffi::initializer_list_begin(range3);
                            let end3: Ptr = ffi::initializer_list_end(range3);
                            while begin3 != end3 {
                                {
                                    let stat: Ptr = *begin3.cast::<Ptr>();
                                    {
                                        if {
                                            let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            (ffi::value_is_numeric(ffi::value_at(row, stat))
                                                && ffi::std_isfinite(ffi::value_as_double(
                                                    ffi::value_at(row, stat),
                                                )))
                                                && ffi::movement_object_as_has_var(
                                                    actor,
                                                    tmp_23.create(|dst| {
                                                        ffi::init_basic_string_3(dst, stat);
                                                    }),
                                                )
                                        } {
                                            {
                                                let tmp_24 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::movement_object_as_set_float_var(
                                                    actor,
                                                    tmp_24.create(|dst| {
                                                        ffi::init_basic_string_3(dst, stat);
                                                    }),
                                                    ffi::value_as_float(ffi::value_at(row, stat)),
                                                );
                                            }
                                        }
                                    }
                                }
                                begin3 = begin3.wrapping_offset((1i32 as isize) * 8);
                            }
                        }
                    }
                }
                view::advance_cursor(begin2_2, 8);
            }
        }
    }
}

// SessionSaves::(anonymous namespace)::Now
unsafe fn session_saves_anonymous_namespace_now(output: Ptr) -> Ptr {
    unsafe {
        let mut t: i64 = ffi::time(NULL);
        let date_storage = std::pin::pin!(Storage::<40>::new(None));
        let date = date_storage.create(|dst| {
            zero_bytes(dst, 40);
        });
        let local: Ptr = ffi::localtime((&raw mut t).cast::<u8>());
        if !local.is_null() {
            ffi::strftime(date, 40u64, c_text(c"%Y-%m-%d %H:%M:%S"), local);
        }
        ffi::init_basic_string_3(output, date);
        output
    }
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

// SessionSaves::Card
pub(crate) unsafe extern "C" fn session_saves_card(output: Ptr, slot_2: i32, field: Ptr) -> Ptr {
    unsafe {
        let r_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let r = r_storage.create(|dst| {
            ffi::init_value_5(dst);
        });
        if !ffi::session_saves_anonymous_namespace_read(slot_2, r) {
            ffi::init_basic_string_2(output);
            return output;
        }
        if ffi::std_equal(field, c_text(c"image")) {
            session_saves_anonymous_namespace_image(output, slot_2, r);
            return output;
        }
        if ffi::std_equal(field, c_text(c"mode")) {
            let mode_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let mode = mode_storage.create(|dst| {
                ffi::value_as_string(dst, ffi::value_at_3(r, c_text(c"mode")));
            });
            if ffi::pv_p_rules_is_mode(mode) {
                ffi::pv_p_rules_title(output, mode);
                return output;
            }
            let name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let name = name_storage.create(|dst| {
                (if ffi::value_is_string(ffi::value_at_3(r, c_text(c"mode_name"))) {
                    ffi::value_as_string(dst, ffi::value_at_3(r, c_text(c"mode_name")))
                } else {
                    ffi::init_basic_string_4(dst, mode)
                });
            });
            if {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::std_equal(mode, c_text(c"survival"))
                    && ffi::value_equal(
                        ffi::value_at_3(r, c_text(c"finished")),
                        tmp.create(|dst| {
                            ffi::init_value_6(dst, true);
                        }),
                    )
            } {
                ffi::basic_string_add_assign(name, c_text(c" (game over)"));
            }
            ffi::init_basic_string(output, name);
            return output;
        }
        if ffi::std_equal(field, c_text(c"map")) {
            (if ffi::value_is_string(ffi::value_at_3(r, c_text(c"map_name"))) {
                ffi::value_as_string(output, ffi::value_at_3(r, c_text(c"map_name")))
            } else {
                ffi::value_as_string(output, ffi::value_at_3(r, c_text(c"map")))
            });
            return output;
        }
        (if ffi::std_equal(field, c_text(c"date")) {
            ffi::value_as_string(output, ffi::value_at_3(r, c_text(c"date")))
        } else {
            ffi::init_basic_string_3(output, c_text(c""))
        });
        output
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
        if (slot_2 < 1i32) || !ffi::session_saves_anonymous_namespace_slot(slot_2) {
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
        ffi::friendly_progression_close_survival_upgrades();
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
    unsafe {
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
            if let Err(reason) = timeline::slot::queue(slot_2, card.field_bytes(b"map")) {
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
            return true;
        }
        REQUESTS.clear();
        ffi::LEDGER_APPLIED.set(false);
        ffi::ARENA_ARMED.set(false);
        ffi::WORLD_APPLIED.set(false);
        ffi::value_assign(cards::pending(), ffi::std_move(r));
        PENDING_SLOT.set(slot_2);
        DIRECT_LOAD.set(
            (route & 2 != 0 && ffi::engine_is_level_loaded(ffi::engine_instance())).then(|| {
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
                ffi::session_saves_anonymous_namespace_restore_world(ffi::value_at_3(
                    cards::pending(),
                    c_text(c"world"),
                ));
                // Install only after level entry has reset the campaign locals and
                // the saved shop ledger is in place. Finishing it consumes this once.
                ffi::value_assign(
                    cards::campaign_transition(),
                    ffi::value_at_3(
                        ffi::value_at_3(cards::pending(), c_text(c"world")),
                        c_text(c"campaign_transition"),
                    ),
                );
                ffi::WORLD_APPLIED.set(true);
                return;
            }
            let inventories_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            let inventories = inventories_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            {
                let range2_2: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    'body_2: {
                        let object: Ptr = *view::cursor(begin2_2).cast::<Ptr>();
                        {
                            let mut actor: Ptr = object;
                            let key_value_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let key_value = key_value_storage.create(|dst| {
                                session_saves_anonymous_namespace_actor_key(dst, actor);
                            });
                            if (!(ffi::value_is_member_2(
                                ffi::value_at(world, c_text(c"actors")),
                                key_value,
                            )) && ffi::online_is_hosting(net))
                                && (ffi::object_get_id(actor)
                                    == ffi::online_campaign_main_avatar_id(net))
                            {
                                ffi::basic_string_assign(key_value, c_text(c"solo0"));
                            }
                            let slots: Ptr = ffi::value_at(
                                ffi::value_at_5(ffi::value_at(world, c_text(c"actors")), key_value),
                                c_text(c"inventory"),
                            );
                            if !ffi::value_is_array(slots) {
                                break 'body_2;
                            }
                            if ffi::movement_object_rigged_object(actor).is_null()
                                || !(ffi::unique_ptr_as_bool(actor.add(MOVEMENT_OBJECT_AS_CONTEXT)))
                            {
                                return;
                            }
                            ffi::vector_emplace_back(
                                inventories,
                                (&raw mut actor).cast::<u8>(),
                                ffi::value_at_5(ffi::value_at(world, c_text(c"actors")), key_value),
                            );
                        }
                    }
                    view::advance_cursor(begin2_2, 8);
                }
            }
            if !(view::elements::<32>(inventories).is_empty()) {
                // Arena redeploys active rounds and clears its starting weapons before arming.
                if ((ffi::value_is_object(ffi::value_at(world, c_text(c"arena")))
                    && (ffi::value_as_int(ffi::value_at(
                        ffi::value_at(world, c_text(c"arena")),
                        c_text(c"phase"),
                    )) <= 2i32))
                    && !(ffi::ARENA_ARMED.get()))
                    && !ffi::friendly_progression_shop_open()
                {
                    return;
                }
            }
            if !(ffi::value_as_bool(ffi::value_at(world, c_text(c"cinematic"))))
                && !(view::elements::<64>(net.add(ONLINE_PENDING_REVIVES)).is_empty())
            {
                return;
            }
            ffi::weapon_inventory_restore(graph, inventories);
            if ffi::online_is_hosting(net) {
                if ffi::online_is_survival_mode(net) {
                    ffi::weapon_inventory_restore_survival_floor(
                        graph,
                        ffi::value_at(world, c_text(c"survival_floor")),
                    );
                }
                // Competitive respawn timers depend on each restored seat's vitals.
                if ffi::online_is_competitive(net) {
                    ffi::match_score_restore(
                        ffi::value_at(world, c_text(c"match_score")),
                        ffi::value_at(world, c_text(c"actors")),
                    );
                }
                {
                    let range3: Ptr = inventories;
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
                            let seat_2: Ptr = view::cursor(begin3);
                            {
                                {
                                    let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::level_message(
                                        *graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                        tmp_17.create(|dst| {
                                            ffi::std_add(
                                                dst,
                                                c_text(c"session_inventory_restored "),
                                                tmp_16.create(|dst| {
                                                    ffi::std_to_string(
                                                        dst,
                                                        ffi::object_get_id(
                                                            *seat_2.add(PAIR_FIRST).cast::<Ptr>(),
                                                        ),
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                        view::advance_cursor(begin3, 32);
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

// SessionSaves::CaptureFrame
pub(crate) unsafe extern "C" fn session_saves_capture_frame() {
    unsafe {
        if (REQUESTS.is_empty() || !ffi::session_saves_can_write())
            || *ffi::engine_instance()
                .add(ENGINE_WAITING_FOR_INPUT)
                .cast::<bool>()
        {
            return;
        }
        if timeline::persistence::defer() {
            return;
        }
        let engine: Ptr = ffi::engine_instance();
        let net: Ptr = ffi::online_instance();
        let graph: Ptr = ffi::engine_get_scene_graph(engine);
        let g: Ptr = ffi::graphics_instance();
        let w: i32 = *g.add(GRAPHICS_WINDOW_DIMS).cast::<i32>();
        let h: i32 = *g.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>();
        if (w <= 0i32) || (h <= 0i32) {
            return;
        }
        // Read the gameplay image before menus/HUD. Pick the host's viewport in a couch game.
        let mut x: i32 = 0i32;
        let mut y: i32 = 0i32;
        let mut width: i32 = w;
        let mut height: i32 = h;
        if ffi::online_is_hosting(net) {
            let locals_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let locals = locals_storage.create(|dst| {
                ffi::online_get_local_player_states(dst, net);
            });
            let screens: i32 = {
                crate::math::scalar::maximum::<u32>(
                    1u32,
                    ffi::input_get_num_local_players(ffi::input_instance()),
                ) as i32
            };
            {
                let range2: Ptr = locals;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).last);
                });
                'cycle_1: while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let player: Ptr = view::cursor(begin2);
                        {
                            if (ffi::online_is_lobby_host(
                                net,
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            ) && (*player.add(PLAYER_STATE_SCREEN).cast::<i32>() > 0i32))
                                && (*player.add(PLAYER_STATE_SCREEN).cast::<i32>() <= screens)
                            {
                                let viewport_storage = std::pin::pin!(Storage::<16>::new(None));
                                let viewport = viewport_storage.create(|dst| {
                                    ffi::local_viewports_for_player(
                                        dst,
                                        if ffi::engine_get_split_screen(engine) {
                                            (*player.add(PLAYER_STATE_SCREEN).cast::<i32>())
                                                .wrapping_sub(1i32)
                                        } else {
                                            0i32
                                        },
                                        if ffi::engine_get_split_screen(engine) {
                                            screens
                                        } else {
                                            1i32
                                        },
                                    );
                                });
                                x = (*viewport.add(RECT_LEFT).cast::<f32>() * (w as f32)) as i32;
                                y = (*viewport.add(RECT_BOTTOM).cast::<f32>() * (h as f32)) as i32;
                                width = ((*viewport.add(RECT_RIGHT).cast::<f32>() * (w as f32))
                                    as i32)
                                    .wrapping_sub(x);
                                height = ((*viewport.add(RECT_TOP).cast::<f32>() * (h as f32))
                                    as i32)
                                    .wrapping_sub(y);
                                break 'cycle_1;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
        }
        // Crop the viewport around its camera center so wide or vertical splits
        // keep the same proportions on a 16:9 card.
        let crop_width: i32 = {
            crate::math::scalar::minimum::<i32>(
                width,
                height.wrapping_mul(256i32).wrapping_div(144i32),
            )
        };
        let crop_height: i32 = {
            crate::math::scalar::minimum::<i32>(
                height,
                width.wrapping_mul(144i32).wrapping_div(256i32),
            )
        };
        x = x.wrapping_add(width.wrapping_sub(crop_width).wrapping_div(2i32));
        y = y.wrapping_add(height.wrapping_sub(crop_height).wrapping_div(2i32));
        width = crop_width;
        height = crop_height;
        if (width <= 0i32) || (height <= 0i32) {
            return;
        }
        let Some(len) = (width as usize)
            .checked_mul(height as usize)
            .and_then(|n| n.checked_mul(4))
        else {
            return;
        };
        let mut pixels = Vec::<u8>::new();
        if pixels.try_reserve_exact(len).is_err() {
            return;
        }
        pixels.resize(len, 0);
        ffi::graphics_push_render_target(g);
        ffi::graphics_bind_window(g);
        {
            let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
            ffi::graphics_read_pixels(
                g,
                tmp_5.create(|dst| {
                    ffi::init_pixel_rect(dst, x, y, width, height);
                }),
                6408i32 as u32,
                5121i32 as u32,
                pixels.as_mut_ptr(),
            );
        }
        ffi::graphics_pop_render_target(g);
        let Some(rgb) = archive::thumbnail(&pixels, width as usize, height as usize) else {
            return;
        };
        drop(pixels);
        let export = timeline::persistence::export();
        ffi::level_before_session_save(*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>());
        if REQUESTS.is_empty() || !ffi::session_saves_can_write() {
            return;
        }
        let record_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let record = record_storage.create(|dst| {
            ffi::init_value_5(dst);
        });
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"version")),
                tmp_7.create(|dst| {
                    ffi::init_value_7(dst, 2i32);
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"date")),
                tmp_9.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        tmp_8.create(|dst| {
                            session_saves_anonymous_namespace_now(dst);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"map")),
                tmp_11.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        tmp_10.create(|dst| {
                            session_saves_anonymous_namespace_current_map(dst);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"layout")),
                tmp_12.create(|dst| {
                    ffi::init_value_7(dst, ffi::online_lobby_layout(net) as i32);
                }),
            );
        }
        let campaign: Ptr = ffi::engine_get_current_campaign(engine);
        let camp_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let camp = camp_storage.create(|dst| {
            (if !campaign.is_null() {
                {
                    ffi::scriptable_campaign_get_campaign_id(dst, campaign);
                }
            } else {
                ffi::init_basic_string_4(dst, ffi::online_lobby_campaign(net))
            });
        });
        {
            let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"campaign")),
                tmp_13.create(|dst| {
                    ffi::init_value_4(dst, camp);
                }),
            );
        }
        let solo: bool = ffi::online_single_player_run(net)
            && (ffi::online_local_lobby_player_count(net) == (1i32 as u32));
        {
            let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"single_player")),
                tmp_14.create(|dst| {
                    ffi::init_value_6(dst, solo);
                }),
            );
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"mode")),
                tmp_15.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        if ffi::online_is_active(net) || solo {
                            ffi::online_lobby_mode(net)
                        } else {
                            camp
                        },
                    );
                }),
            );
        }
        {
            let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            let tmp_17 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"lobby")),
                tmp_17.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        (!solo && ffi::online_is_hosting(net))
                            && ((!ffi::online_is_local_only_session(net)
                                || !(view::characters(ffi::online_lobby_map(net)).is_empty()))
                                || (view::elements::<104>(tmp_16.create(|dst| {
                                    ffi::online_get_lobby_slots(dst, net);
                                }))
                                .len()
                                    > (1i32 as u64))),
                    );
                }),
            );
        }
        {
            let tmp_18 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"local_only")),
                tmp_18.create(|dst| {
                    ffi::init_value_6(dst, ffi::online_is_local_only_session(net));
                }),
            );
        }
        {
            let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_20 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
            let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_23 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"map_name")),
                tmp_23.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        if view::characters(graph.add(SCENE_GRAPH_LEVEL_NAME)).is_empty() {
                            tmp_21.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    (tmp_20.create(|dst| {
                                        ffi::split_path_file_name(
                                            dst,
                                            tmp_19.create(|dst| {
                                                session_saves_anonymous_namespace_current_map(dst);
                                            }),
                                        );
                                    }))
                                    .add(PAIR_SECOND_2),
                                );
                            })
                        } else {
                            tmp_22.create(|dst| {
                                ffi::init_basic_string_4(dst, graph.add(SCENE_GRAPH_LEVEL_NAME));
                            })
                        },
                    );
                }),
            );
        }
        {
            let tmp_24 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"mode_name")),
                tmp_24.create(|dst| {
                    ffi::init_value_8(
                        dst,
                        if ffi::online_is_survival_mode(net) {
                            c_text(c"Survival")
                        } else {
                            if ffi::std_equal(ffi::online_lobby_mode(net), c_text(c"freeplay")) {
                                c_text(c"Freeplay")
                            } else {
                                if ffi::online_lobby_build(net) {
                                    c_text(c"Build")
                                } else {
                                    c_text(c"Sandbox")
                                }
                            }
                        },
                    );
                }),
            );
        }
        if ffi::online_is_competitive(net) {
            {
                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_26 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_3(record, c_text(c"mode_name")),
                    tmp_26.create(|dst| {
                        ffi::init_value_4(
                            dst,
                            tmp_25.create(|dst| {
                                ffi::pv_p_rules_title(dst, ffi::online_lobby_mode(net));
                            }),
                        );
                    }),
                );
            }
        }
        if ffi::online_is_hosting(net) && ffi::online_is_ctf(net) {
            {
                let tmp_27 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_3(record, c_text(c"mode_name")),
                    tmp_27.create(|dst| {
                        ffi::init_value_8(dst, c_text(c"Capture the Flag"));
                    }),
                );
            }
        }
        if !view::characters(camp).is_empty() {
            let lookup_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let lookup = lookup_storage.create(|dst| {
                ffi::init_basic_string_4(dst, camp);
            });
            let metadata_storage = std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
            let metadata = metadata_storage.create(|dst| {
                ffi::mod_loading_get_campaign(dst, ffi::mod_loading_instance(), lookup);
            });
            {
                let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_31 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_3(record, c_text(c"mode_name")),
                    tmp_31.create(|dst| {
                        ffi::init_value_4(
                            dst,
                            if view::characters(tmp_28.create(|dst| {
                                ffi::fixed_string_str(dst, metadata.add(CAMPAIGN_TITLE));
                            }))
                            .is_empty()
                            {
                                tmp_29.create(|dst| {
                                    ffi::init_basic_string_4(dst, camp);
                                })
                            } else {
                                tmp_30.create(|dst| {
                                    ffi::fixed_string_str(dst, metadata.add(CAMPAIGN_TITLE));
                                })
                            },
                        );
                    }),
                );
            }
            {
                let range2_2: Ptr = metadata.add(CAMPAIGN_LEVELS);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<824>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<824>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let entry: Ptr = view::cursor(begin2_2);
                        {
                            if {
                                let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::std_equal_2(
                                    tmp_32.create(|dst| {
                                        ffi::level_asset_path(dst, entry);
                                    }),
                                    tmp_33.create(|dst| {
                                        session_saves_anonymous_namespace_current_map(dst);
                                    }),
                                ) && !(view::characters(tmp_34.create(|dst| {
                                    ffi::fixed_string_str(dst, entry.add(LEVEL_TITLE));
                                }))
                                .is_empty())
                            } {
                                {
                                    let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_36 =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                    ffi::value_assign(
                                        ffi::value_at_3(record, c_text(c"map_name")),
                                        tmp_36.create(|dst| {
                                            ffi::init_value_4(
                                                dst,
                                                tmp_35.create(|dst| {
                                                    ffi::fixed_string_str(
                                                        dst,
                                                        entry.add(LEVEL_TITLE),
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 824);
                }
            }
        }
        {
            let tmp_37 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"rules")),
                tmp_37.create(|dst| {
                    ffi::online_save_game_rules(dst, net);
                }),
            );
        }
        if ffi::online_is_deathmatch(net) {
            {
                let tmp_38 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_3(
                        ffi::value_at_3(
                            ffi::value_at_3(
                                ffi::value_at_3(record, c_text(c"rules")),
                                c_text(c"mode_settings"),
                            ),
                            c_text(c"deathmatch"),
                        ),
                        c_text(c"og-online-deathmatch.ffa"),
                    ),
                    tmp_38.create(|dst| {
                        ffi::init_value_7(dst, ffi::online_is_free_for_all(net) as i32);
                    }),
                );
            }
        }
        if ffi::value_as_bool(ffi::value_at_3(record, c_text(c"lobby")))
            || (solo && ffi::online_is_local_only_session(net))
        {
            {
                let tmp_39 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_3(record, c_text(c"slots")),
                    tmp_39.create(|dst| {
                        ffi::online_save_lobby_slots(dst, net);
                        if let Some(people) = Occupants::current(net) {
                            people.remember(&mut *dst.cast::<Value>());
                        }
                    }),
                );
            }
        }
        {
            let tmp_40 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"session_mods")),
                tmp_40.create(|dst| {
                    ffi::session_mods_snapshot(dst, SAVE);
                }),
            );
        }
        drop(export);
        {
            let tmp_41 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(record, c_text(c"world")),
                tmp_41.create(|dst| {
                    session_saves_anonymous_namespace_capture_world(dst, graph);
                }),
            );
        }
        if ffi::online_is_hosting(net) && ffi::online_is_competitive(net) {
            {
                let tmp_42 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_3(
                        ffi::value_at_3(record, c_text(c"world")),
                        c_text(c"match_score"),
                    ),
                    tmp_42.create(|dst| {
                        ffi::match_score_save(dst);
                    }),
                );
            }
        }
        for slot in REQUESTS.take() {
            let ok = commit_card(slot, &*record.cast::<Value>(), &rgb);
            if !ok {
                crate::text::assign_c(
                    cards::status(),
                    c_text(c"Could not write the save to disk."),
                );
            } else if slot != 0 {
                let message = format!("Saved slot {slot}.");
                crate::text::assign_n(
                    cards::status(),
                    message.as_ptr().cast_mut(),
                    message.len() as u64,
                );
            }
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
        let key_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let key_value = key_value_storage.create(|dst| {
            session_saves_anonymous_namespace_actor_key(dst, obj);
        });
        if !view::characters(key_value).is_empty() {
            if ((in_stage(Stage::LoadWorld))
                && ffi::value_is_null(ffi::value_at_3(cards::arena_restore(), c_text(c"arena"))))
                && ffi::value_is_int(ffi::value_at_4(
                    ffi::value_at_3(cards::arena_restore(), c_text(c"points")),
                    key_value,
                ))
            {
                points = ffi::value_as_int(ffi::value_at_4(
                    ffi::value_at_3(cards::arena_restore(), c_text(c"points")),
                    key_value,
                ));
            }
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_4(cards::arena_points(), key_value),
                    tmp.create(|dst| {
                        ffi::init_value_7(dst, points);
                    }),
                );
            }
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
