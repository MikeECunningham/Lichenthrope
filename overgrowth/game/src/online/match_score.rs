//! Online/match_score from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[path = "match_score/checkpoint.rs"]
pub(crate) mod checkpoint;
mod lookup;
pub(crate) mod storage;
use crate::objectives::{self, Blade, Defeat, Event, Frame, Zone};
#[rustfmt::skip]
#[path = "bindings/match_score.rs"]
mod ffi;
const BLADE_PATH: &std::ffi::CStr = c"Data/Items/heavenly_blade.xml";
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view, zero_bytes};
use crate::{ai::navmesh, spawn};

const OBJECT_ENABLED: usize = 45;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const ENV_OBJECT_BULLET_OBJECT: usize = 680;
const ENV_OBJECT_NO_NAVMESH: usize = 800;
const OBJECT_BOX: usize = 64;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const MOVEMENT_OBJECT_CONTROLLED: usize = 792;
const MOVEMENT_OBJECT_CONTROLLER_ID: usize = 1208;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const PLAYER_STATE_OBJECT_ID: usize = 56;
const PLAYER_STATE_PLAYERNAME: usize = 24;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const STATE_ROUND: usize = 1064;
const PLAYER_STATE_TEAM: usize = 12;
const STATE_WINNER: usize = 1176;
const STATE_INITIALIZED: usize = 1380;
const STATE_TEAMS_READY: usize = 1072;
const STATE_FINAL: usize = 1074;
const STATE_OBJECTIVE: usize = 1208;
const STATE_GAME: usize = 0;
const OBJECTIVES_MARKERS: usize = 696;
const STATE_FEED: usize = 1240;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 8;
const STATE_ROUND_POINTS: usize = 800;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_2: usize = 4;
const STATE_ROUND_WINS: usize = 848;
const STATE_TEAM_CAPTURES: usize = 896;
const STATE_SCORES: usize = 752;
const PAIR_FIRST_3: usize = 0;
const PAIR_SECOND_3: usize = 4;
const STATS_KILLS: usize = 0;
const STATS_DEATHS: usize = 4;
const STATS_ASSISTS: usize = 8;
const STATE_PING: usize = 1320;
const PAIR_SECOND_4: usize = 4;
const STATS_CAPTURES: usize = 12;
const STATS_RETURNS: usize = 16;
const OBJECTIVES_POINTS: usize = 240;
const STATE_SCORE_CHANGED: usize = 1381;
const STATE_ROUND_WINNER: usize = 1068;
const STATE_FINISHED: usize = 1368;
const STATE_PENDING_FINISH: usize = 1075;
const STATE_ROUND_SHOP_OFFERED: usize = 1076;
const PLAYER_STATE_CONNECTED: usize = 20;
const PLAYER_STATE_IS_BOT: usize = 21;
const PAIR_FIRST_4: usize = 0;
const PAIR_SECOND_5: usize = 8;
const STATE_LIVES: usize = 1080;
const LIFE_DOWN: usize = 8;
const STATE_DEFEATED: usize = 1128;
const OBJECTIVES_RESPAWN_NOW: usize = 576;
const OBJECTIVES_ZONES: usize = 48;
const OBJECTIVES_CURRENT: usize = 24;
const OBJECTIVES_ENTERED: usize = 46;
const OBJECTIVES_VIP_AT_GOAL: usize = 624;
const OBJECTIVES_MOVE: usize = 12;
const OBJECTIVES_JUG: usize = 28;
const OBJECTIVES_JUG_PENDING: usize = 32;
const OBJECTIVES_NEXT_JUG: usize = 20;
const OBJECTIVES_VIP: usize = 96;
const OBJECTIVES_STREAKS: usize = 288;
const STATE_ROUND_DEATHS: usize = 944;
const OBJECTIVES_CARRIERS: usize = 528;
const OBJECTIVES_CONVERSIONS: usize = 144;
const OBJECTIVES_PENALTIES: usize = 336;
const OBJECTIVES_BETRAYALS: usize = 672;
const OBJECTIVES_FIRST_INFECTED: usize = 36;
const OBJECTIVES_VIP_WAIT: usize = 192;
const OBJECTIVES_MOVING: usize = 44;
const STATE_SAVED_ELAPSED: usize = 744;
const STATE_NEXT_ALPHA: usize = 720;
const OBJECTIVES_ALPHAS: usize = 432;
const LOBBY_SLOT_TEAM_RESERVED: usize = 76;
const PLAYER_STATE_LOCAL_INDEX: usize = 8;
const OBJECTIVE_SITES_GRAPH: usize = 0;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const OBJECTIVE_SITES_START: usize = 16;
const OBJECTIVE_SITES_NAV: usize = 8;
const OBJECTIVE_SITES_SAMPLES: usize = 72;
const OBJECTIVE_SITES_MID: usize = 44;
const OBJECTIVE_SITES_EXTENT: usize = 56;
const ZONE_POS: usize = 0;
const ZONE_OWNER: usize = 12;
const ZONE_RADIUS: usize = 24;
const PAIR_SECOND_6: usize = 8;
const ZONE_CLAIMANT: usize = 16;
const ZONE_PROGRESS: usize = 20;
const ZONE_LOCKED: usize = 28;
const OBJECTIVE_SITES_ORIGIN: usize = 32;
const OBJECT_OBJ_FILE: usize = 144;
const BLADE_ID: usize = 24;
const BLADE_CARRIER: usize = 32;
const BLADE_POS: usize = 12;
const BLADE_PLANTED_BY: usize = 40;
const BLADE_TARGET: usize = 36;
const BLADE_DISARMING: usize = 52;
const BLADE_ARMING: usize = 48;
const BLADE_TIMER: usize = 44;
const BLADE_PLANTED: usize = 56;
const BLADE_HOME: usize = 0;
const BLADE_MOVED: usize = 57;
const OBJECT_EXCLUDE_FROM_UNDO: usize = 227;
const OBJECTIVES_STARTED: usize = 0;
const OBJECTIVES_LAST: usize = 4;
const OBJECTIVES_TICK: usize = 8;
const OBJECTIVES_DEFENDER: usize = 40;
const MOVEMENT_OBJECT_POSITION: usize = 1492;
const OBJECTIVES_BLADES: usize = 72;
const STATE_BASES: usize = 992;
const BASE_TEAM: usize = 0;
const BASE_POS: usize = 4;
const BASE_RADIUS: usize = 16;
const BLADE_TEAM: usize = 28;
const OBJECTIVES_OVERTIME: usize = 16;
const OBJECTIVES_PRESSURES: usize = 45;
const OBJECTIVES_CONTROL: usize = 384;
const OBJECTIVES_LAST_BONUS: usize = 480;
const PAIR_SECOND_7: usize = 8;
const STATE_PENDING_DEATHS: usize = 1040;
const PAIR_SECOND_8: usize = 8;
const LOBBY_SLOT_NEXT_TEAM: usize = 80;
const LIFE_AVATAR: usize = 0;
const LIFE_SEARCHES: usize = 12;
const FIELD_POS: usize = 0;
const FIELD_RADIUS: usize = 12;
const FIELD_FRIENDLY: usize = 16;
const FIELD_BASE: usize = 17;
const FIELD_CONTESTED: usize = 18;
const PAIR_SECOND_9: usize = 4;
const LIFE_HELD: usize = 9;
const LIFE_AWAITING_PLACEMENT: usize = 10;
const LIFE_PLACED_AT: usize = 16;
const LIFE_SPAWN: usize = 20;
const STATE_MARKERS: usize = 1016;
const STATE_BASES_READY: usize = 1073;
const PAIR_FIRST_5: usize = 0;
const LOBBY_SLOT_UID: usize = 8;
const LIFE_SPAWN_AT: usize = 4;
const LOBBY_SLOT_ID: usize = 0;
const STATE_NEXT_PUBLISH: usize = 1372;
const STATE_NEXT_UPDATE: usize = 1376;
const PLAYER_STATE_PEER_ID: usize = 4;
const ENGINE_WAITING_FOR_INPUT: usize = 6648;
const ONLINE_HOST_STARTED_LEVEL: usize = 2728;
const PEER_PEER_ID: usize = 0;
const PEER_CURRENT_PING_DELTA: usize = 68;
const IM_VEC2_X: usize = 0;
const IM_VEC2_Y: usize = 4;
const SCORE_LAYOUT_SCALE: usize = 0;
const SCORE_LAYOUT_WIDTH: usize = 4;
const SCORE_LAYOUT_SIDES: usize = 8;
const SCORE_LAYOUT_COLUMNS: usize = 12;
const PAIR_SECOND_10: usize = 4;
const PAIR_FIRST_6: usize = 0;
const ONLINE_LEVEL_NAME: usize = 2624;
const ENV_OBJECT: u32 = 20u32;
const K_IN_GAME: u32 = 0u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const ITEM_OBJECT: u32 = 32u32;
const K_FREE: u32 = 2u32;
const ARRAY_VALUE: u32 = 6u32;
const K_SHEATHED: u32 = 1u32;
const OBJECT_VALUE: u32 = 7u32;
const SPAWN_POINT: u32 = 23u32;
const PLACEHOLDER_OBJECT: u32 = 35u32;
const SDL_SCANCODE_TAB: u32 = 43u32;
const KIMF_PLAYING: u32 = 2u32;
const IM_GUI_COND_ALWAYS: u32 = 1u32;
const IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS: u32 = 256u32;
const IM_GUI_WINDOW_FLAGS_NO_COLLAPSE: u32 = 32u32;
const IM_GUI_WINDOW_FLAGS_NO_RESIZE: u32 = 2u32;
const IM_GUI_STYLE_VAR_CELL_PADDING: u32 = 17u32;
const IM_GUI_TABLE_FLAGS_ROW_BG: u32 = 64u32;
const IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_STRETCH: u32 = 8u32;
const IM_GUI_TABLE_BG_TARGET_ROW_BG0: u32 = 1u32;

// CompetitiveSpawn::HorizontalDistance
pub(crate) unsafe extern "C" fn competitive_spawn_horizontal_distance(a: Ptr, b: Ptr) -> f32 {
    unsafe { spawn::horizontal(&*a.cast(), &*b.cast()) }
}

// CompetitiveSpawn::MarkContestedSquadSpawns
pub(crate) unsafe extern "C" fn competitive_spawn_mark_contested_squad_spawns(f: Ptr) {
    unsafe {
        spawn::mark(view::elements::<20>(f).write_slice());
    }
}

// CompetitiveSpawn::Perimeter
pub(crate) unsafe extern "C" fn competitive_spawn_perimeter(
    output: Ptr,
    graph: Ptr,
    origin: Ptr,
    center: Ptr,
    half_extent: Ptr,
) -> Ptr {
    unsafe {
        view::Components::<3>::load(origin).store(center);
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(0.0f32)).store(dst);
            }))
            .store(half_extent);
        }
        {
            let nav: Ptr = ffi::scene_graph_get_nav_mesh(graph);
            if !nav.is_null() {
                let area_min_storage = std::pin::pin!(Storage::<12>::new(None));
                let area_min = area_min_storage.create(|dst| {
                    copy_bytes(origin, dst, 12);
                });
                let area_max_storage = std::pin::pin!(Storage::<12>::new(None));
                let area_max = area_max_storage.create(|dst| {
                    copy_bytes(origin, dst, 12);
                });
                let mut solid_objects: i32 = 0i32;
                {
                    let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                    let range2: Ptr = tmp_2.create(|dst| {
                        ffi::scene_graph_get_objects_of_type(dst, graph, ENV_OBJECT);
                    });
                    let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin2 = begin2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range2).first);
                    });
                    let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end2 = end2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range2).last);
                    });
                    while view::cursor(begin2) != view::cursor(end2) {
                        'body_1: {
                            let obj: Ptr = *view::cursor(begin2).cast::<Ptr>();
                            {
                                let env: Ptr = obj;
                                if ((!(*obj.add(OBJECT_ENABLED).cast::<bool>())
                                    || *obj.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>())
                                    || (*env.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null())
                                    || *env.add(ENV_OBJECT_NO_NAVMESH).cast::<bool>()
                                {
                                    break 'body_1;
                                }
                                solid_objects = solid_objects.wrapping_add(1i32);
                                {
                                    let mut i: i32 = 0i32;
                                    while i < 8i32 {
                                        {
                                            let corner_storage =
                                                std::pin::pin!(Storage::<12>::new(None));
                                            let corner = {
                                                let tmp_3 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                corner_storage.create(|dst| {
                                                    ffi::mat4_star(
                                                        ffi::object_get_transform(obj),
                                                        tmp_3.create(|dst| {
                                                            ffi::box_get_point(
                                                                obj.add(OBJECT_BOX),
                                                                i,
                                                            )
                                                            .store(dst);
                                                        }),
                                                    )
                                                    .store(dst);
                                                })
                                            };
                                            {
                                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_5 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                let range4: Ptr = tmp_5.create(|dst| {
                                                    {
                                                        let items = tmp_4.create(|dst| {
                                                            {
                                                                zero_bytes(dst, 8);
                                                                *dst.add(0).cast::<i32>() = 0i32;
                                                                *dst.add(4).cast::<i32>() = 2i32;
                                                            };
                                                        });
                                                        *dst.cast::<Ptr>() = items;
                                                        *dst.add(8).cast::<usize>() = 2;
                                                    };
                                                });
                                                let mut begin4: Ptr =
                                                    ffi::initializer_list_begin(range4);
                                                let end4: Ptr = ffi::initializer_list_end(range4);
                                                while begin4 != end4 {
                                                    {
                                                        let axis: i32 = *begin4.cast::<i32>();
                                                        {
                                                            *(area_min.wrapping_offset(
                                                                (axis as isize).wrapping_mul(4),
                                                            ))
                                                            .cast::<f32>() =
                                                                crate::math::scalar::minimum::<f32>(
                                                                    (area_min.wrapping_offset(
                                                                        (axis as isize)
                                                                            .wrapping_mul(4),
                                                                    ))
                                                                    .cast::<f32>()
                                                                    .read(),
                                                                    (corner.wrapping_offset(
                                                                        (axis as isize)
                                                                            .wrapping_mul(4),
                                                                    ))
                                                                    .cast::<f32>()
                                                                    .read(),
                                                                );
                                                            *(area_max.wrapping_offset(
                                                                (axis as isize).wrapping_mul(4),
                                                            ))
                                                            .cast::<f32>() =
                                                                crate::math::scalar::maximum::<f32>(
                                                                    (area_max.wrapping_offset(
                                                                        (axis as isize)
                                                                            .wrapping_mul(4),
                                                                    ))
                                                                    .cast::<f32>()
                                                                    .read(),
                                                                    (corner.wrapping_offset(
                                                                        (axis as isize)
                                                                            .wrapping_mul(4),
                                                                    ))
                                                                    .cast::<f32>()
                                                                    .read(),
                                                                );
                                                        }
                                                    }
                                                    begin4 =
                                                        begin4.wrapping_offset((1i32 as isize) * 4);
                                                }
                                            }
                                        }
                                        i = i.wrapping_add(1i32);
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin2, 8);
                    }
                }
                if solid_objects < 3i32 {
                    view::Components::<3>::load(area_min).store(area_max);
                }
                ffi::nav_mesh_reachable_perimeter(
                    output,
                    nav,
                    origin,
                    area_min,
                    area_max,
                    center,
                    half_extent,
                );
                return output;
            }
        }
        ffi::init_vector(output);
        output
    }
}

// MatchScore::(anonymous namespace)::Net
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_net() -> Ptr {
    unsafe { ffi::online_instance() }
}

// MatchScore::(anonymous namespace)::Playing
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_playing() -> bool {
    unsafe {
        let engine: Ptr = ffi::engine_instance();
        if !ffi::engine_is_level_loaded(engine) {
            return false;
        }
        if ffi::online_is_active(ffi::match_score_anonymous_namespace_net()) {
            return !(ffi::online_lobby_waiting(ffi::match_score_anonymous_namespace_net()))
                && !(ffi::online_lobby_build(ffi::match_score_anonymous_namespace_net()));
        }
        let graph: Ptr = ffi::engine_get_scene_graph(engine);
        (!graph.is_null() && !(*graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).is_null())
            && ((*((*graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE))
                .cast::<u32>() as i32)
                == (K_IN_GAME as i32))
    }
}

// MatchScore::(anonymous namespace)::Actor
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_actor(id: i32) -> Ptr {
    unsafe {
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if (graph.is_null() || (id < 0i32))
            || !ffi::scene_graph_does_object_with_id_exist(graph, id)
        {
            return NULL;
        }
        let obj: Ptr = ffi::scene_graph_get_object_from_id(graph, id);
        if (ffi::object_get_type(obj) as i32) == (MOVEMENT_OBJECT as i32) {
            obj
        } else {
            NULL
        }
    }
}

// MatchScore::(anonymous namespace)::FindSeat
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_find_seat(
    id: i32,
    seat: Ptr,
) -> bool {
    unsafe {
        if id < 0i32 {
            return false;
        }
        if ffi::online_is_active(ffi::match_score_anonymous_namespace_net()) {
            return ffi::online_try_get_player_state(
                ffi::match_score_anonymous_namespace_net(),
                seat,
                id,
            );
        }
        let actor: Ptr = ffi::match_score_anonymous_namespace_actor(id);
        if actor.is_null() || !(*actor.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>()) {
            return false;
        }
        {
            *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() = crate::math::scalar::maximum::<i32>(
                0i32,
                (actor.add(MOVEMENT_OBJECT_CONTROLLER_ID))
                    .cast::<i32>()
                    .read(),
            ) as u32;
        }
        *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() = id;
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                seat.add(PLAYER_STATE_PLAYERNAME),
                tmp_3.create(|dst| {
                    ffi::std_add(
                        dst,
                        c_text(c"Player "),
                        tmp_2.create(|dst| {
                            ffi::std_to_string(
                                dst,
                                (*seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>())
                                    .wrapping_add(1i32 as u32),
                            );
                        }),
                    );
                }),
            );
        }
        true
    }
}

// MatchScore::(anonymous namespace)::Roster
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_roster(output: Ptr) -> Ptr {
    unsafe {
        if ffi::online_is_active(ffi::match_score_anonymous_namespace_net()) {
            ffi::online_get_player_states(output, ffi::match_score_anonymous_namespace_net());
            return output;
        }
        let rows_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let rows = rows_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        {
            let range2: Ptr = (ffi::engine_get_scene_graph(ffi::engine_instance()))
                .add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                        let seat_storage =
                            std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                        let seat = seat_storage.create(|dst| {
                            ffi::init_player_state(dst);
                        });
                        if ffi::match_score_anonymous_namespace_find_seat(
                            ffi::object_get_id(obj),
                            seat,
                        ) {
                            ffi::vector_push_back(rows, seat);
                        }
                    }
                }
                view::advance_cursor(begin2, 8);
            }
        }
        ffi::init_vector_3(output, rows);
        output
    }
}

// MatchScore::(anonymous namespace)::KillLimit
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_kill_limit() -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::pv_p_rules_rule(tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"limit"));
            }))
        }
    }
}

// MatchScore::(anonymous namespace)::RoundCount
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_round_count() -> i32 {
    unsafe {
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            crate::math::scalar::maximum::<i32>(
                1i32,
                ffi::pv_p_rules_rule(tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"rounds"));
                })),
            )
        }
    }
}

// MatchScore::(anonymous namespace)::CaptureLimit
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_capture_limit() -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::pv_p_rules_rule(tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"limit"));
            }))
        }
    }
}

// MatchScore::(anonymous namespace)::Lives
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_lives() -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::pv_p_rules_rule(tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"lives"));
            }))
        }
    }
}

// MatchScore::(anonymous namespace)::Mode
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_mode(id: Ptr) -> bool {
    unsafe {
        ffi::std_equal(
            ffi::online_lobby_mode(ffi::match_score_anonymous_namespace_net()),
            id,
        )
    }
}

// MatchScore::(anonymous namespace)::RoundKey
unsafe fn match_score_anonymous_namespace_round_key(output: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add_3(
                output,
                tmp.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        ffi::online_lobby_mode(ffi::match_score_anonymous_namespace_net()),
                        c_text(c":round:"),
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::std_to_string_2(dst, *ffi::global_state().add(STATE_ROUND).cast::<i32>());
                }),
            );
            output
        }
    }
}

// MatchScore::(anonymous namespace)::Group
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_group(p: Ptr) -> i32 {
    unsafe {
        if ffi::online_is_free_for_all(ffi::match_score_anonymous_namespace_net()) {
            return *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32;
        }
        if !(ffi::online_is_active(ffi::match_score_anonymous_namespace_net())) {
            return *p.add(PLAYER_STATE_TEAM).cast::<i32>();
        }
        let assigned: i32 = ffi::online_assigned_mode_team(
            ffi::match_score_anonymous_namespace_net(),
            *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
        );
        if assigned != 0i32 {
            assigned
        } else {
            *p.add(PLAYER_STATE_TEAM).cast::<i32>()
        }
    }
}

// MatchScore::(anonymous namespace)::Snapshot
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_snapshot(output: Ptr) -> Ptr {
    unsafe {
        let m_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let m = m_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"action")),
                tmp.create(|dst| {
                    ffi::init_value_2(dst, c_text(c"match_scores"));
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"winner")),
                tmp_2.create(|dst| {
                    ffi::init_value_3(dst, ffi::global_state().add(STATE_WINNER));
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"round")),
                tmp_3.create(|dst| {
                    ffi::init_value_4(dst, *ffi::global_state().add(STATE_ROUND).cast::<i32>());
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"live")),
                tmp_4.create(|dst| {
                    ffi::init_value_5(
                        dst,
                        *ffi::global_state().add(STATE_INITIALIZED).cast::<bool>()
                            && view::characters(ffi::global_state().add(STATE_WINNER)).is_empty(),
                    );
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"teams_ready")),
                tmp_5.create(|dst| {
                    ffi::init_value_5(
                        dst,
                        *ffi::global_state().add(STATE_TEAMS_READY).cast::<bool>(),
                    );
                }),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"final")),
                tmp_6.create(|dst| {
                    ffi::init_value_5(dst, *ffi::global_state().add(STATE_FINAL).cast::<bool>());
                }),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"objective")),
                tmp_7.create(|dst| {
                    ffi::init_value_3(dst, ffi::global_state().add(STATE_OBJECTIVE));
                }),
            );
        }
        if ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()) {
            ffi::value_assign(
                ffi::value_at(m, c_text(c"markers")),
                ffi::global_state().add(STATE_GAME).add(OBJECTIVES_MARKERS),
            );
        }
        {
            let range2: Ptr = ffi::global_state().add(STATE_FEED);
            let begin2_storage = std::pin::pin!(Storage::<32>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::deque_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<32>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::deque_end(dst, range2);
            });
            while ffi::std_different(begin2, end2) {
                {
                    let line: Ptr = ffi::deque_iterator_star(begin2);
                    {
                        let age: f32 = crate::internal::timer::GAME.wall_time.get()
                            - *line.add(PAIR_FIRST).cast::<f32>();
                        if age < 5_f32 {
                            let item_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let item = item_storage.create(|dst| {
                                ffi::init_value(dst);
                            });
                            {
                                let tmp_8 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    item,
                                    tmp_8.create(|dst| {
                                        ffi::init_value_6(dst, age as f64);
                                    }),
                                );
                            }
                            {
                                let tmp_9 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    item,
                                    tmp_9.create(|dst| {
                                        ffi::init_value_3(dst, line.add(PAIR_SECOND));
                                    }),
                                );
                            }
                            ffi::value_append(ffi::value_at(m, c_text(c"feed")), item);
                        }
                    }
                }
                ffi::deque_iterator_next(begin2);
            }
        }
        {
            let range2_2: Ptr = ffi::global_state().add(STATE_ROUND_POINTS);
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                ffi::map_begin(dst, range2_2);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                ffi::map_end(dst, range2_2);
            });
            while ffi::std_different_2(begin2_2, end2_2) {
                {
                    let team: Ptr = ffi::rb_tree_iterator_star(begin2_2);
                    {
                        let row_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row = row_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row,
                                tmp_10.create(|dst| {
                                    ffi::init_value_4(dst, *team.add(PAIR_FIRST_2).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row,
                                tmp_11.create(|dst| {
                                    ffi::init_value_4(dst, *team.add(PAIR_SECOND_2).cast::<i32>());
                                }),
                            );
                        }
                        ffi::value_append(ffi::value_at(m, c_text(c"teams")), row);
                    }
                }
                ffi::rb_tree_iterator_next(begin2_2);
            }
        }
        {
            let range2_3: Ptr = ffi::global_state().add(STATE_ROUND_WINS);
            let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_3 = begin2_3_storage.create(|dst| {
                ffi::map_begin(dst, range2_3);
            });
            let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_3 = end2_3_storage.create(|dst| {
                ffi::map_end(dst, range2_3);
            });
            while ffi::std_different_2(begin2_3, end2_3) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star(begin2_3);
                    {
                        let row_2_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row_2 = row_2_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_2,
                                tmp_12.create(|dst| {
                                    ffi::init_value_4(dst, *entry.add(PAIR_FIRST_2).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_2,
                                tmp_13.create(|dst| {
                                    ffi::init_value_4(dst, *entry.add(PAIR_SECOND_2).cast::<i32>());
                                }),
                            );
                        }
                        ffi::value_append(ffi::value_at(m, c_text(c"wins")), row_2);
                    }
                }
                ffi::rb_tree_iterator_next(begin2_3);
            }
        }
        {
            let range2_4: Ptr = ffi::global_state().add(STATE_TEAM_CAPTURES);
            let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_4 = begin2_4_storage.create(|dst| {
                ffi::map_begin(dst, range2_4);
            });
            let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_4 = end2_4_storage.create(|dst| {
                ffi::map_end(dst, range2_4);
            });
            while ffi::std_different_2(begin2_4, end2_4) {
                {
                    let entry_2: Ptr = ffi::rb_tree_iterator_star(begin2_4);
                    {
                        let row_3_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row_3 = row_3_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_3,
                                tmp_14.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        *entry_2.add(PAIR_FIRST_2).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_3,
                                tmp_15.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        *entry_2.add(PAIR_SECOND_2).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        ffi::value_append(ffi::value_at(m, c_text(c"captures")), row_3);
                    }
                }
                ffi::rb_tree_iterator_next(begin2_4);
            }
        }
        {
            let range2_5: Ptr = ffi::global_state().add(STATE_SCORES);
            let begin2_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_5 = begin2_5_storage.create(|dst| {
                ffi::map_begin_2(dst, range2_5);
            });
            let end2_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_5 = end2_5_storage.create(|dst| {
                ffi::map_end_2(dst, range2_5);
            });
            while ffi::std_different_3(begin2_5, end2_5) {
                {
                    let pair: Ptr = ffi::rb_tree_iterator_star_2(begin2_5);
                    {
                        let row_4_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row_4 = row_4_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_4,
                                tmp_16.create(|dst| {
                                    ffi::init_value_7(dst, *pair.add(PAIR_FIRST_3).cast::<u32>());
                                }),
                            );
                        }
                        {
                            let tmp_17 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_4,
                                tmp_17.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        *pair.add(PAIR_SECOND_3).add(STATS_KILLS).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_18 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_4,
                                tmp_18.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        *pair.add(PAIR_SECOND_3).add(STATS_DEATHS).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_4,
                                tmp_19.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        *pair.add(PAIR_SECOND_3).add(STATS_ASSISTS).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        let ping_storage = std::pin::pin!(Storage::<8>::new(None));
                        let ping = ping_storage.create(|dst| {
                            ffi::map_find(
                                dst,
                                ffi::global_state().add(STATE_PING),
                                pair.add(PAIR_FIRST_3),
                            );
                        });
                        {
                            let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_21 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_4,
                                tmp_21.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        if ffi::std_equal_2(
                                            ping,
                                            tmp_20.create(|dst| {
                                                ffi::map_end_3(
                                                    dst,
                                                    ffi::global_state().add(STATE_PING),
                                                );
                                            }),
                                        ) {
                                            0i32
                                        } else {
                                            *ffi::rb_tree_iterator_get(ping)
                                                .add(PAIR_SECOND_4)
                                                .cast::<i32>()
                                        },
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_4,
                                tmp_22.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        *pair.add(PAIR_SECOND_3).add(STATS_CAPTURES).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_23 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_4,
                                tmp_23.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        *pair.add(PAIR_SECOND_3).add(STATS_RETURNS).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_24 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_25 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_4,
                                tmp_25.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        *(lookup::int(
                                            ffi::global_state()
                                                .add(STATE_GAME)
                                                .add(OBJECTIVES_POINTS),
                                            tmp_24
                                                .put(*pair.add(PAIR_FIRST_3).cast::<u32>() as i32),
                                        ))
                                        .cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        ffi::value_append(ffi::value_at(m, c_text(c"rows")), row_4);
                    }
                }
                ffi::rb_tree_iterator_next_2(begin2_5);
            }
        }
        ffi::init_value_8(output, m);
        output
    }
}

// MatchScore::(anonymous namespace)::Publish
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_publish() {
    unsafe {
        *ffi::global_state().add(STATE_SCORE_CHANGED).cast::<bool>() = false;
        if ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net()) {
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send(
                    ffi::match_score_anonymous_namespace_net(),
                    tmp_3.create(|dst| {
                        ffi::fast_writer_write(
                            dst,
                            tmp_2.create(|dst| {
                                match_score_anonymous_namespace_snapshot(dst);
                            }),
                        );
                    }),
                );
            }
        }
    }
}

// MatchScore::(anonymous namespace)::GroupName
unsafe fn match_score_anonymous_namespace_group_name(output: Ptr, team: i32) -> Ptr {
    unsafe {
        if team < 0i32 {
            ffi::init_basic_string(output, c_text(c"Draw"));
            return output;
        }
        if ffi::online_is_free_for_all(ffi::match_score_anonymous_namespace_net()) {
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let range3: Ptr = tmp.create(|dst| {
                    ffi::match_score_anonymous_namespace_roster(dst);
                });
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3).first);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3).last);
                });
                while view::cursor(begin3) != view::cursor(end3) {
                    {
                        let seat: Ptr = view::cursor(begin3);
                        {
                            if (*seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32) == team {
                                ffi::init_basic_string_2(output, seat.add(PLAYER_STATE_PLAYERNAME));
                                return output;
                            }
                        }
                    }
                    view::advance_cursor(begin3, 72);
                }
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_add(
                    output,
                    c_text(c"Player "),
                    tmp_2.create(|dst| {
                        ffi::std_to_string_2(dst, team.wrapping_add(1i32));
                    }),
                );
                return output;
            }
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add(
                output,
                c_text(c"Team "),
                tmp_3.create(|dst| {
                    ffi::std_to_string_2(dst, team);
                }),
            );
            output
        }
    }
}

// MatchScore::(anonymous namespace)::MatchWinner
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_match_winner() -> i32 {
    unsafe {
        let mut best: i32 = 1i32.wrapping_neg();
        let mut wins: i32 = 0i32;
        {
            let range2: Ptr = ffi::global_state().add(STATE_ROUND_WINS);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end(dst, range2);
            });
            while ffi::std_different_2(begin2, end2) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star(begin2);
                    {
                        if *entry.add(PAIR_SECOND_2).cast::<i32>() > wins {
                            best = *entry.add(PAIR_FIRST_2).cast::<i32>();
                            wins = *entry.add(PAIR_SECOND_2).cast::<i32>();
                        } else {
                            if *entry.add(PAIR_SECOND_2).cast::<i32>() == wins {
                                best = 1i32.wrapping_neg();
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin2);
            }
        }
        best
    }
}

// MatchScore::(anonymous namespace)::Finish
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_finish(mut team: i32) {
    unsafe {
        if !(view::characters(ffi::global_state().add(STATE_WINNER)).is_empty()) {
            return;
        }
        *ffi::global_state().add(STATE_ROUND_WINNER).cast::<i32>() = team;
        if team >= 0i32 {
            {
                let place = ffi::map_at_2(
                    ffi::global_state().add(STATE_ROUND_WINS),
                    (&raw mut team).cast::<u8>(),
                );
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
        *ffi::global_state().add(STATE_FINAL).cast::<bool>() =
            *ffi::global_state().add(STATE_ROUND).cast::<i32>()
                >= ffi::match_score_anonymous_namespace_round_count();
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                ffi::global_state().add(STATE_WINNER),
                tmp.create(|dst| {
                    match_score_anonymous_namespace_group_name(
                        dst,
                        if *ffi::global_state().add(STATE_FINAL).cast::<bool>() {
                            ffi::match_score_anonymous_namespace_match_winner()
                        } else {
                            team
                        },
                    );
                }),
            );
        }
        *ffi::global_state().add(STATE_FINISHED).cast::<f32>() =
            crate::internal::timer::GAME.wall_time.get();
        *ffi::global_state().add(STATE_PENDING_FINISH).cast::<bool>() = true;
        *ffi::global_state()
            .add(STATE_ROUND_SHOP_OFFERED)
            .cast::<bool>() = false;
    }
}

// MatchScore::(anonymous namespace)::Present
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_present(p: Ptr) -> bool {
    unsafe {
        (*p.add(PLAYER_STATE_CONNECTED).cast::<bool>()
            || *p.add(PLAYER_STATE_IS_BOT).cast::<bool>())
            && !(ffi::match_score_anonymous_namespace_actor(
                *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
            ))
            .is_null()
    }
}

// MatchScore::(anonymous namespace)::Seat
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_seat(rows: Ptr, id: i32) -> Ptr {
    unsafe {
        {
            let range2: Ptr = rows;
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
                    let row: Ptr = view::cursor(begin2);
                    {
                        if ((*row.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32) == id)
                            && ffi::match_score_anonymous_namespace_present(row)
                        {
                            return row;
                        }
                    }
                }
                view::advance_cursor(begin2, 72);
            }
        }
        NULL
    }
}

// MatchScore::(anonymous namespace)::Teams
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_teams(
    output: Ptr,
    rows: Ptr,
) -> Ptr {
    unsafe {
        let groups_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let groups = groups_storage.create(|dst| {
            ffi::init_map(dst);
        });
        {
            let range2: Ptr = rows;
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
                    let row: Ptr = view::cursor(begin2);
                    {
                        if ffi::match_score_anonymous_namespace_present(row) {
                            {
                                let tmp = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_2(
                                    ffi::map_at_3(
                                        groups,
                                        tmp.put(ffi::match_score_anonymous_namespace_group(row)),
                                    ),
                                    tmp_2
                                        .put(*row.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 72);
            }
        }
        ffi::init_map_2(output, groups);
        output
    }
}

// MatchScore::(anonymous namespace)::Pick
unsafe fn pick(roster: Ptr, except: i32) -> i32 {
    let ids = unsafe { view::elements::<4>(roster).read_slice::<i32>() };
    crate::random::games::pick_other(ids, except)
}

// MatchScore::(anonymous namespace)::Best
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_best(
    scores: Ptr,
    tie_break: bool,
) -> i32 {
    unsafe {
        let mut leader: i32 = 1i32.wrapping_neg();
        let mut best: i32 = i32::MIN;
        {
            let range2: Ptr = scores;
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin_3(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end_4(dst, range2);
            });
            while ffi::std_different_4(begin2, end2) {
                {
                    let row: Ptr = ffi::rb_tree_const_iterator_star(begin2);
                    {
                        if *row.add(PAIR_SECOND_2).cast::<i32>() > best {
                            leader = *row.add(PAIR_FIRST_2).cast::<i32>();
                            best = *row.add(PAIR_SECOND_2).cast::<i32>();
                        } else {
                            if !tie_break && (*row.add(PAIR_SECOND_2).cast::<i32>() == best) {
                                leader = 1i32.wrapping_neg();
                            }
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next(begin2);
            }
        }
        leader
    }
}

// MatchScore::(anonymous namespace)::AddPoints
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_add_points(
    mut seat: i32,
    mut team: i32,
    amount: i32,
) {
    unsafe {
        {
            let place = ffi::map_at_2(
                ffi::global_state().add(STATE_GAME).add(OBJECTIVES_POINTS),
                (&raw mut seat).cast::<u8>(),
            );
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(amount);
        };
        {
            let place = ffi::map_at_2(
                ffi::global_state().add(STATE_ROUND_POINTS),
                (&raw mut team).cast::<u8>(),
            );
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(amount);
        };
        if amount != 0i32 {
            *ffi::global_state().add(STATE_SCORE_CHANGED).cast::<bool>() = true;
        }
    }
}

// MatchScore::(anonymous namespace)::CheckScores
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_check_scores(teams: Ptr) {
    unsafe {
        let scoring: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::pv_p_rules_rule(tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"scoring"));
            }))
        };
        {
            let range2: Ptr = teams;
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin_4(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end_5(dst, range2);
            });
            while ffi::std_different_5(begin2, end2) {
                {
                    let team: Ptr = ffi::rb_tree_const_iterator_star_2(begin2);
                    {
                        let points: Ptr = ffi::map_at_2(
                            ffi::global_state().add(STATE_ROUND_POINTS),
                            team.add(PAIR_FIRST_4),
                        );
                        if (scoring == 1i32) || (scoring == 2i32) {
                            *points.cast::<i32>() = *(ffi::map_at_2(
                                ffi::global_state().add(STATE_GAME).add(OBJECTIVES_POINTS),
                                view::elements::<4>(team.add(PAIR_SECOND_5)).first,
                            ))
                            .cast::<i32>();
                            {
                                let range4: Ptr = team.add(PAIR_SECOND_5);
                                let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4 = begin4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range4).first);
                                });
                                let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4 = end4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range4).last);
                                });
                                while view::cursor(begin4) != view::cursor(end4) {
                                    {
                                        let mut id: i32 = *view::cursor(begin4).cast::<i32>();
                                        {
                                            let score: i32 = *(ffi::map_at_2(
                                                ffi::global_state()
                                                    .add(STATE_GAME)
                                                    .add(OBJECTIVES_POINTS),
                                                (&raw mut id).cast::<u8>(),
                                            ))
                                            .cast::<i32>();
                                            *points.cast::<i32>() = if scoring == 1i32 {
                                                crate::math::scalar::minimum::<i32>(
                                                    (points).cast::<i32>().read(),
                                                    score,
                                                )
                                            } else {
                                                crate::math::scalar::maximum::<i32>(
                                                    (points).cast::<i32>().read(),
                                                    score,
                                                )
                                            };
                                        }
                                    }
                                    view::advance_cursor(begin4, 4);
                                }
                            }
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next_2(begin2);
            }
        }
        let mut best: i32 =
            ffi::match_score_anonymous_namespace_best(ffi::global_state().add(STATE_ROUND_POINTS));
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((best >= 0i32)
                && (ffi::pv_p_rules_rule(tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"limit"));
                })) > 0i32))
                && (*(ffi::map_at_2(
                    ffi::global_state().add(STATE_ROUND_POINTS),
                    (&raw mut best).cast::<u8>(),
                ))
                .cast::<i32>()
                    >= ffi::pv_p_rules_rule(tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"limit"));
                    })))
        } {
            ffi::match_score_anonymous_namespace_finish(best);
        }
    }
}

// MatchScore::(anonymous namespace)::WakeTeam
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_wake_team(team: i32) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range2: Ptr = tmp.create(|dst| {
                ffi::match_score_anonymous_namespace_roster(dst);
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
                    let p: Ptr = view::cursor(begin2);
                    {
                        if (ffi::match_score_anonymous_namespace_group(p) == team)
                            && (*((ffi::map_at_4(
                                ffi::global_state().add(STATE_LIVES),
                                p.add(PLAYER_STATE_PLAYER_ID),
                            ))
                            .add(LIFE_DOWN))
                            .cast::<bool>()
                                || (ffi::set_count(
                                    ffi::global_state().add(STATE_DEFEATED),
                                    p.add(PLAYER_STATE_OBJECT_ID),
                                ) != 0u64))
                        {
                            {
                                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_3.create(|dst| {
                                    ffi::set_insert(
                                        dst,
                                        ffi::global_state()
                                            .add(STATE_GAME)
                                            .add(OBJECTIVES_RESPAWN_NOW),
                                        tmp_2.put(
                                            *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32
                                        ),
                                    );
                                });
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 72);
            }
        }
    }
}

// MatchScore::(anonymous namespace)::MoveZone
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_move_zone() {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        if view::elements::<32>(g.add(OBJECTIVES_ZONES)).is_empty() {
            return;
        }
        let candidates_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let candidates = candidates_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        {
            let mut i: i32 = 0i32;
            while i < (view::elements::<32>(g.add(OBJECTIVES_ZONES)).len() as i32) {
                {
                    ffi::vector_push_back_3(candidates, (&raw mut i).cast::<u8>());
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *g.add(OBJECTIVES_CURRENT).cast::<i32>() = if ffi::pv_p_rules_rule(tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"random_order"));
            })) != 0i32
            {
                pick(candidates, *g.add(OBJECTIVES_CURRENT).cast::<i32>())
            } else {
                ((*g.add(OBJECTIVES_CURRENT).cast::<i32>()).wrapping_add(1i32))
                    .wrapping_rem(view::elements::<32>(g.add(OBJECTIVES_ZONES)).len() as i32)
            };
        }
        *g.add(OBJECTIVES_ENTERED).cast::<bool>() = false;
        ffi::set_clear(g.add(OBJECTIVES_VIP_AT_GOAL));
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *g.add(OBJECTIVES_MOVE).cast::<f32>() =
                crate::internal::timer::GAME.time.get()
                    + (ffi::pv_p_rules_rule(tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"move_time"));
                    })) as f32);
        }
    }
}

// MatchScore::(anonymous namespace)::NewJuggernaut
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_new_juggernaut(
    seat: i32,
    immediate: bool,
) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        *g.add(OBJECTIVES_JUG).cast::<i32>() = 1i32.wrapping_neg();
        *g.add(OBJECTIVES_JUG_PENDING).cast::<i32>() = seat;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *g.add(OBJECTIVES_NEXT_JUG).cast::<f32>() =
                crate::internal::timer::GAME.time.get()
                    + ((if immediate {
                        0i32
                    } else {
                        ffi::pv_p_rules_rule(tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"next_delay"));
                        }))
                    }) as f32);
        }
    }
}

// MatchScore::(anonymous namespace)::ScoreDefeat
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_score_defeat(
    victim: Ptr,
    killer: Ptr,
    enemy: bool,
    assists: Ptr,
    kind: i32,
) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        let mut v: i32 = *victim.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32;
        let mut team: i32 = ffi::match_score_anonymous_namespace_group(victim);
        let mut k: i32 = if !killer.is_null() {
            *killer.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32
        } else {
            1i32.wrapping_neg()
        };
        let mut attacker_team: i32 = if !killer.is_null() {
            ffi::match_score_anonymous_namespace_group(killer)
        } else {
            1i32.wrapping_neg()
        };
        let _betrayal: bool = (!killer.is_null() && !enemy) && (k != v);
        let kill: bool = !killer.is_null() && enemy;
        let roster_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let roster = roster_storage.create(|dst| {
            ffi::match_score_anonymous_namespace_roster(dst);
        });
        let teams_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let teams = teams_storage.create(|dst| {
            ffi::match_score_anonymous_namespace_teams(dst, roster);
        });
        let vip_death: bool = (ffi::map_count(g.add(OBJECTIVES_VIP), (&raw mut team).cast::<u8>())
            != 0u64)
            && (*(ffi::map_at_2(g.add(OBJECTIVES_VIP), (&raw mut team).cast::<u8>()))
                .cast::<i32>()
                == v);
        let victim_jug: bool = v == *g.add(OBJECTIVES_JUG).cast::<i32>();
        let leader: i32 = ffi::match_score_anonymous_namespace_best(g.add(OBJECTIVES_POINTS));
        *(ffi::map_at_2(g.add(OBJECTIVES_STREAKS), (&raw mut v).cast::<u8>())).cast::<i32>() = 0i32;
        let spree = if kill {
            let streak =
                ffi::map_at_2(g.add(OBJECTIVES_STREAKS), (&raw mut k).cast()).cast::<i32>();
            *streak = (*streak).wrapping_add(1);
            *streak
        } else {
            0
        };
        let mut d = Defeat {
            killer: k,
            victim: v,
            kind,
            spree,
            enemy,
            vip: vip_death,
            leader: leader == v,
            ..Defeat::default()
        };
        if kill {
            if ffi::online_is_deathmatch(ffi::match_score_anonymous_namespace_net()) {
                {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<1>::new(None));
                    d.elimination = (ffi::match_score_anonymous_namespace_lives() != 0i32)
                        && ffi::std_all_of(
                            tmp.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<4>(ffi::map_at_5(
                                        teams,
                                        (&raw mut team).cast::<u8>(),
                                    ))
                                    .first,
                                );
                            }),
                            tmp_2.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<4>(ffi::map_at_5(
                                        teams,
                                        (&raw mut team).cast::<u8>(),
                                    ))
                                    .last,
                                );
                            }),
                            tmp_3.create(|dst| {
                                {
                                    zero_bytes(dst, 1);
                                };
                            }),
                        );
                }
            } else {
                if ffi::match_score_anonymous_namespace_mode(c_text(c"blade")) {
                    d.carrier =
                        ffi::set_count(g.add(OBJECTIVES_CARRIERS), (&raw mut k).cast::<u8>())
                            != 0u64;
                    d.takedown =
                        ffi::set_count(g.add(OBJECTIVES_CARRIERS), (&raw mut v).cast::<u8>())
                            != 0u64;
                } else {
                    if ffi::match_score_anonymous_namespace_mode(c_text(c"juggernaut")) {
                        d.carrier = k == *g.add(OBJECTIVES_JUG).cast::<i32>();
                        d.takedown = victim_jug;
                    } else {
                        if ffi::match_score_anonymous_namespace_mode(c_text(c"vip")) {
                            d.carrier = (ffi::map_count(
                                g.add(OBJECTIVES_VIP),
                                (&raw mut attacker_team).cast::<u8>(),
                            ) != 0u64)
                                && (*(ffi::map_at_2(
                                    g.add(OBJECTIVES_VIP),
                                    (&raw mut attacker_team).cast::<u8>(),
                                ))
                                .cast::<i32>()
                                    == k);
                            d.takedown = vip_death;
                        } else {
                            if ffi::match_score_anonymous_namespace_mode(c_text(c"infection")) {
                                d.zombie = attacker_team == 2i32;
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    d.symmetric = ffi::pv_p_rules_rule(tmp_4.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"symmetric"));
                                    })) != 0i32;
                                }
                                {
                                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                                    d.last = ffi::std_none_of(
                                        tmp_5.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(ffi::map_at_5(
                                                    teams,
                                                    (&raw mut team).cast::<u8>(),
                                                ))
                                                .first,
                                            );
                                        }),
                                        tmp_6.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(ffi::map_at_5(
                                                    teams,
                                                    (&raw mut team).cast::<u8>(),
                                                ))
                                                .last,
                                            );
                                        }),
                                        tmp_7.create(|dst| {
                                            {
                                                zero_bytes(dst, 8);
                                                *dst.add(0).cast::<Ptr>() =
                                                    (&raw mut v).cast::<u8>();
                                            };
                                        }),
                                    );
                                }
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    d.can_convert = ffi::pv_p_rules_trait(
                                        *killer.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                        tmp_8.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"convert"));
                                        }),
                                    ) != 0i32;
                                }
                                {
                                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    d.convertible = ffi::pv_p_rules_trait(
                                        *victim.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                        tmp_9.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"convertible"));
                                        }),
                                    ) != 0i32;
                                }
                            }
                        }
                    }
                }
            }
        }
        let mode = crate::text::bytes(ffi::online_lobby_mode(
            ffi::match_score_anonymous_namespace_net(),
        ));
        let award = objectives::award(&d, std::str::from_utf8(mode).unwrap_or_default(), |rule| {
            objective_rule(rule)
        });
        if !kill {
            {
                let place = ffi::map_at_2(
                    g.add(OBJECTIVES_PENALTIES),
                    (&raw const award.seat).cast_mut().cast(),
                );
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(award.penalty);
            };
        }
        if award.betrayal && !(*killer.add(PLAYER_STATE_IS_BOT).cast::<bool>()) {
            ffi::vector_push_back_3(
                g.add(OBJECTIVES_BETRAYALS),
                killer.add(PLAYER_STATE_OBJECT_ID),
            );
        }
        if award.convert {
            *(ffi::map_at_2(g.add(OBJECTIVES_CONVERSIONS), (&raw mut v).cast::<u8>()))
                .cast::<i32>() = attacker_team;
            if *g.add(OBJECTIVES_FIRST_INFECTED).cast::<i32>() < 0i32 {
                *g.add(OBJECTIVES_FIRST_INFECTED).cast::<i32>() = v;
            }
        }
        ffi::match_score_anonymous_namespace_add_points(
            award.seat,
            if award.seat == v { team } else { attacker_team },
            award.points,
        );
        if award.wake {
            ffi::match_score_anonymous_namespace_wake_team(attacker_team);
        }
        {
            let range2: Ptr = assists;
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::set_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::set_end(dst, range2);
            });
            while ffi::std_different_6(begin2, end2) {
                {
                    let id: i32 = *ffi::rb_tree_const_iterator_star_3(begin2).cast::<u32>() as i32;
                    {
                        {
                            let seat: Ptr = ffi::match_score_anonymous_namespace_seat(roster, id);
                            if !seat.is_null() {
                                {
                                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::match_score_anonymous_namespace_add_points(
                                        id,
                                        ffi::match_score_anonymous_namespace_group(seat),
                                        ffi::pv_p_rules_rule(tmp_11.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"assist"));
                                        })),
                                    );
                                }
                            }
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next_3(begin2);
            }
        }
        if ffi::match_score_anonymous_namespace_mode(c_text(c"juggernaut")) {
            if victim_jug {
                if {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::pv_p_rules_rule(tmp_12.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"revive"));
                    })) != 0i32
                } {
                    ffi::map_clear(ffi::global_state().add(STATE_ROUND_DEATHS));
                    {
                        let range5: Ptr = roster;
                        let begin5_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin5 = begin5_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<72>(range5).first);
                        });
                        let end5_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end5 = end5_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<72>(range5).last);
                        });
                        while view::cursor(begin5) != view::cursor(end5) {
                            {
                                let p: Ptr = view::cursor(begin5);
                                {
                                    if *((ffi::map_at_4(
                                        ffi::global_state().add(STATE_LIVES),
                                        p.add(PLAYER_STATE_PLAYER_ID),
                                    ))
                                    .add(LIFE_DOWN))
                                    .cast::<bool>()
                                    {
                                        {
                                            let tmp_13 = std::pin::pin!(Storage::<4>::new(None));
                                            let tmp_14 = std::pin::pin!(Storage::<16>::new(None));
                                            tmp_14.create(|dst| {
                                                ffi::set_insert(
                                                    dst,
                                                    g.add(OBJECTIVES_RESPAWN_NOW),
                                                    tmp_13.put(
                                                        *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                                            as i32,
                                                    ),
                                                );
                                            });
                                        }
                                    }
                                }
                            }
                            view::advance_cursor(begin5, 72);
                        }
                    }
                }
                let next: i32 = {
                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::pv_p_rules_rule(tmp_15.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"next"));
                    }))
                };
                if (next == 0i32) && kill {
                    ffi::match_score_anonymous_namespace_new_juggernaut(k);
                } else {
                    if (next == 1i32) || (next == 2i32) {
                        ffi::match_score_anonymous_namespace_new_juggernaut(v);
                    } else {
                        let choices_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                        let choices = choices_storage.create(|dst| {
                            ffi::init_vector_4(dst);
                        });
                        {
                            let range6: Ptr = roster;
                            let begin6_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin6 = begin6_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<72>(range6).first);
                            });
                            let end6_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end6 = end6_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<72>(range6).last);
                            });
                            while view::cursor(begin6) != view::cursor(end6) {
                                {
                                    let p_2: Ptr = view::cursor(begin6);
                                    {
                                        if ffi::match_score_anonymous_namespace_present(p_2) {
                                            {
                                                let tmp_16 =
                                                    std::pin::pin!(Storage::<4>::new(None));
                                                ffi::vector_push_back_2(
                                                    choices,
                                                    tmp_16.put(
                                                        *p_2.add(PLAYER_STATE_PLAYER_ID)
                                                            .cast::<u32>()
                                                            as i32,
                                                    ),
                                                );
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin6, 72);
                            }
                        }
                        {
                            ffi::match_score_anonymous_namespace_new_juggernaut(pick(choices, v));
                        }
                    }
                }
            } else {
                if (*g.add(OBJECTIVES_JUG).cast::<i32>() < 0i32)
                    && (*g.add(OBJECTIVES_JUG_PENDING).cast::<i32>() < 0i32)
                {
                    if {
                        let tmp_18 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        (ffi::pv_p_rules_rule(tmp_18.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"first"));
                        })) == 1i32)
                            && kill
                    } {
                        ffi::match_score_anonymous_namespace_new_juggernaut_2(k, true);
                    }
                    if {
                        let tmp_19 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::pv_p_rules_rule(tmp_19.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"first"));
                        })) == 2i32
                    } {
                        ffi::match_score_anonymous_namespace_new_juggernaut_2(v, true);
                    }
                } else {
                    if {
                        let tmp_20 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        (kill && (*g.add(OBJECTIVES_JUG).cast::<i32>() == k))
                            && (ffi::pv_p_rules_rule(tmp_20.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"next"));
                            })) == 1i32)
                    } {
                        ffi::match_score_anonymous_namespace_new_juggernaut_2(v, true);
                    }
                }
            }
        }
        if vip_death {
            {
                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::match_score_anonymous_namespace_add_points(
                    v,
                    team,
                    ffi::pv_p_rules_rule(tmp_21.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"vip_death"));
                    })),
                );
            }
            if {
                let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::pv_p_rules_rule(tmp_22.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"end_on_death"));
                })) != 0i32
            } {
                if kill {
                    ffi::match_score_anonymous_namespace_finish(attacker_team);
                } else {
                    let rivals_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
                    let rivals = rivals_storage.create(|dst| {
                        ffi::init_map_3(dst, ffi::global_state().add(STATE_ROUND_POINTS));
                    });
                    ffi::map_erase(rivals, (&raw mut team).cast::<u8>());
                    ffi::match_score_anonymous_namespace_finish(
                        ffi::match_score_anonymous_namespace_best(rivals),
                    );
                }
            }
            if {
                let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::pv_p_rules_rule(tmp_23.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"next"));
                })) != 1i32
            } {
                ffi::map_erase(g.add(OBJECTIVES_VIP), (&raw mut team).cast::<u8>());
                if {
                    let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::pv_p_rules_rule(tmp_24.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"next"));
                    })) == 0i32
                } {
                    *(ffi::map_at_2(g.add(OBJECTIVES_VIP_WAIT), (&raw mut team).cast::<u8>()))
                        .cast::<i32>() = v;
                } else {
                    {
                        *(ffi::map_at_2(g.add(OBJECTIVES_VIP), (&raw mut team).cast::<u8>()))
                            .cast::<i32>() =
                            pick(ffi::map_at_5(teams, (&raw mut team).cast::<u8>()), v);
                    }
                }
                if {
                    let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::pv_p_rules_rule(tmp_26.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"move_time"));
                    })) == 2i32.wrapping_neg()
                } {
                    *g.add(OBJECTIVES_MOVING).cast::<bool>() = true;
                }
            }
        } else {
            if ffi::map_count(g.add(OBJECTIVES_VIP_WAIT), (&raw mut team).cast::<u8>()) != 0u64 {
                ffi::map_erase(g.add(OBJECTIVES_VIP_WAIT), (&raw mut team).cast::<u8>());
                *(ffi::map_at_2(g.add(OBJECTIVES_VIP), (&raw mut team).cast::<u8>()))
                    .cast::<i32>() = v;
                if {
                    let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::pv_p_rules_rule(tmp_27.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"move_time"));
                    })) == 2i32.wrapping_neg()
                } {
                    *g.add(OBJECTIVES_MOVING).cast::<bool>() = true;
                }
            }
        }
        if !(ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())) {
            ffi::match_score_anonymous_namespace_check_scores(teams);
        }
    }
}
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_score_defeat_callback(
    _environment: Ptr,
    id: i32,
) -> bool {
    unsafe {
        {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                *(ffi::map_at_6(
                    ffi::global_state().add(STATE_ROUND_DEATHS),
                    tmp.put(id as u32),
                ))
                .cast::<i32>()
                    >= ffi::match_score_anonymous_namespace_lives()
            }
        }
    }
}
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_score_defeat_callback_2(
    environment: Ptr,
    mut id: i32,
) -> bool {
    unsafe {
        let v = *environment.add(0).cast::<Ptr>();
        {
            (id != *v.cast::<i32>())
                && !(ffi::map_count(
                    ffi::global_state()
                        .add(STATE_GAME)
                        .add(OBJECTIVES_CONVERSIONS),
                    (&raw mut id).cast::<u8>(),
                ) != 0u64)
        }
    }
}
use super::pvp_settings::rule as objective_rule;

// MatchScore::(anonymous namespace)::CommitTeams
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_commit_teams(rows: Ptr) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        if ffi::map_empty(g.add(OBJECTIVES_CONVERSIONS)) {
            return;
        }
        let assignments_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let assignments = assignments_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        {
            let range2: Ptr = rows;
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
                    let p: Ptr = view::cursor(begin2);
                    {
                        if ffi::match_score_anonymous_namespace_present(p) {
                            let it_storage = std::pin::pin!(Storage::<8>::new(None));
                            let it = {
                                let tmp = std::pin::pin!(Storage::<4>::new(None));
                                it_storage.create(|dst| {
                                    ffi::map_find_2(
                                        dst,
                                        g.add(OBJECTIVES_CONVERSIONS),
                                        tmp.put(
                                            *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
                                        ),
                                    );
                                })
                            };
                            {
                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_emplace_back(
                                    assignments,
                                    p.add(PLAYER_STATE_OBJECT_ID),
                                    if ffi::std_equal_3(
                                        it,
                                        tmp_2.create(|dst| {
                                            ffi::map_end(dst, g.add(OBJECTIVES_CONVERSIONS));
                                        }),
                                    ) {
                                        tmp_3.put(ffi::match_score_anonymous_namespace_group(p))
                                    } else {
                                        ffi::rb_tree_iterator_get_2(it).add(PAIR_SECOND_2)
                                    },
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 72);
            }
        }
        if ffi::online_assign_mode_teams(ffi::match_score_anonymous_namespace_net(), assignments) {
            ffi::map_clear_2(g.add(OBJECTIVES_CONVERSIONS));
        }
    }
}

// MatchScore::(anonymous namespace)::SetUpTeams
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_set_up_teams(rows: Ptr) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        let assignments_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let assignments = assignments_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::match_score_anonymous_namespace_mode(c_text(c"juggernaut"))
                && (ffi::pv_p_rules_rule(tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"allies"));
                })) != 0i32)
        } {
            let mut changed: bool = false;
            {
                let range3: Ptr = rows;
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3).first);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3).last);
                });
                while view::cursor(begin3) != view::cursor(end3) {
                    {
                        let p: Ptr = view::cursor(begin3);
                        {
                            if ffi::match_score_anonymous_namespace_present(p) {
                                // There is no alliance yet when the first kill selects the title.
                                let mut team: i32 = if *g.add(OBJECTIVES_JUG).cast::<i32>() < 0i32 {
                                    (*p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32)
                                        .wrapping_add(1i32)
                                } else {
                                    if (*p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32)
                                        == *g.add(OBJECTIVES_JUG).cast::<i32>()
                                    {
                                        2i32
                                    } else {
                                        1i32
                                    }
                                };
                                changed = ((changed as i32)
                                    | ((ffi::online_assigned_mode_team(
                                        ffi::match_score_anonymous_namespace_net(),
                                        *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                    ) != team) as i32))
                                    != 0i32;
                                ffi::vector_emplace_back_2(
                                    assignments,
                                    p.add(PLAYER_STATE_OBJECT_ID),
                                    (&raw mut team).cast::<u8>(),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin3, 72);
                }
            }
            if changed {
                ffi::online_assign_mode_teams(
                    ffi::match_score_anonymous_namespace_net(),
                    assignments,
                );
            }
            return;
        }
        if ffi::online_is_free_for_all(ffi::match_score_anonymous_namespace_net()) {
            return;
        }
        let mut changed_2: bool = false;
        let outbreak: bool = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::match_score_anonymous_namespace_mode(c_text(c"infection"))
                && !(ffi::pv_p_rules_rule(tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"symmetric"));
                })) != 0i32)
        };
        if (outbreak && !(*ffi::global_state().add(STATE_TEAMS_READY).cast::<bool>()))
            && !(*ffi::global_state().add(STATE_SAVED_ELAPSED).cast::<f32>() != 0.0f32)
        {
            let seats_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let seats = seats_storage.create(|dst| {
                ffi::init_vector_4(dst);
            });
            {
                let range3_2: Ptr = rows;
                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3_2 = begin3_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3_2).first);
                });
                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3_2 = end3_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3_2).last);
                });
                while view::cursor(begin3_2) != view::cursor(end3_2) {
                    {
                        let p_2: Ptr = view::cursor(begin3_2);
                        {
                            if ffi::match_score_anonymous_namespace_present(p_2) {
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_2(
                                        seats,
                                        tmp_3
                                            .put(*p_2.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                                as i32),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin3_2, 72);
                }
            }
            let entries = view::elements::<4>(seats);
            crate::random::games::shuffle_seats(entries.write_slice::<i32>());
            let mut n: i32 = {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::pv_p_rules_rule(tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"zombies"));
                }))
            };
            if n < 0i32 {
                n = ((n
                    .wrapping_neg()
                    .wrapping_mul(view::elements::<4>(seats).len() as i32))
                .wrapping_add(99i32))
                .wrapping_div(100i32);
            }
            {
                n = crate::math::scalar::minimum::<i32>(
                    (view::elements::<4>(seats).len() as i32).wrapping_sub(1i32),
                    crate::math::scalar::maximum::<i32>(1i32, n),
                );
            }
            {
                let range3_3: Ptr = ffi::global_state().add(STATE_NEXT_ALPHA);
                let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3_3 = begin3_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range3_3).first);
                });
                let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3_3 = end3_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range3_3).last);
                });
                while view::cursor(begin3_3) != view::cursor(end3_3) {
                    {
                        let mut id: i32 = *view::cursor(begin3_3).cast::<i32>();
                        {
                            if ((ffi::set_size(g.add(OBJECTIVES_ALPHAS)) as i32) < n)
                                && !ffi::match_score_anonymous_namespace_seat(rows, id).is_null()
                            {
                                {
                                    let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_7.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            g.add(OBJECTIVES_ALPHAS),
                                            (&raw mut id).cast::<u8>(),
                                        );
                                    });
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin3_3, 4);
                }
            }
            {
                let range3_4: Ptr = seats;
                let begin3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3_4 = begin3_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range3_4).first);
                });
                let end3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3_4 = end3_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range3_4).last);
                });
                while view::cursor(begin3_4) != view::cursor(end3_4) {
                    {
                        let mut id_2: i32 = *view::cursor(begin3_4).cast::<i32>();
                        {
                            if (ffi::set_size(g.add(OBJECTIVES_ALPHAS)) as i32) < n {
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_8.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            g.add(OBJECTIVES_ALPHAS),
                                            (&raw mut id_2).cast::<u8>(),
                                        );
                                    });
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin3_4, 4);
                }
            }
            {
                let range3_5: Ptr = rows;
                let begin3_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3_5 = begin3_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3_5).first);
                });
                let end3_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3_5 = end3_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3_5).last);
                });
                while view::cursor(begin3_5) != view::cursor(end3_5) {
                    {
                        let p_3: Ptr = view::cursor(begin3_5);
                        {
                            if ffi::match_score_anonymous_namespace_present(p_3) {
                                {
                                    let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_emplace_back(
                                        assignments,
                                        p_3.add(PLAYER_STATE_OBJECT_ID),
                                        if ffi::set_count(
                                            g.add(OBJECTIVES_ALPHAS),
                                            tmp_9.put(
                                                *p_3.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                                    as i32,
                                            ),
                                        ) != 0u64
                                        {
                                            tmp_10.put(2i32)
                                        } else {
                                            tmp_11.put(1i32)
                                        },
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin3_5, 72);
                }
            }
            ffi::online_assign_mode_teams(ffi::match_score_anonymous_namespace_net(), assignments);
            return;
        }
        let selected: i32 = {
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::pv_p_rules_rule(tmp_12.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"teams"));
            }))
        };
        let count: i32 = {
            if selected < 2i32 {
                2i32
            } else {
                crate::math::scalar::minimum::<i32>(8i32, selected)
            }
        };
        let population_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let population = population_storage.create(|dst| {
            ffi::init_vector_7(dst, count as u64);
        });
        let unassigned_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let unassigned = unassigned_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        {
            let range2: Ptr = rows;
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                'body_6: {
                    let p_4: Ptr = view::cursor(begin2);
                    {
                        if !ffi::match_score_anonymous_namespace_present(p_4) {
                            break 'body_6;
                        }
                        let mut team_2: i32 = ffi::online_assigned_mode_team(
                            ffi::match_score_anonymous_namespace_net(),
                            *p_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if (!(*ffi::global_state().add(STATE_TEAMS_READY).cast::<bool>())
                            && !(*ffi::global_state().add(STATE_SAVED_ELAPSED).cast::<f32>()
                                != 0.0f32))
                            && ((selected >= 2i32)
                                || ffi::match_score_anonymous_namespace_mode(c_text(c"infection")))
                        {
                            team_2 = 0i32;
                        }
                        let slot_2: Ptr = ffi::online_get_lobby_slot(
                            ffi::match_score_anonymous_namespace_net(),
                            *p_4.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                        );
                        if (((!(team_2 != 0i32) && (selected < 2i32)) && !slot_2.is_null())
                            && *slot_2.add(LOBBY_SLOT_TEAM_RESERVED).cast::<bool>())
                            && !outbreak
                        {
                            team_2 = *p_4.add(PLAYER_STATE_TEAM).cast::<i32>();
                            changed_2 = true;
                        }
                        if !(team_2 != 0i32) {
                            ffi::vector_push_back(unassigned, p_4);
                        } else {
                            ffi::vector_emplace_back_2(
                                assignments,
                                p_4.add(PLAYER_STATE_OBJECT_ID),
                                (&raw mut team_2).cast::<u8>(),
                            );
                            if team_2 <= count {
                                {
                                    let place = view::elements::<4>(population)
                                        .get(team_2.wrapping_sub(1i32) as u64);
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(1i32);
                                };
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 72);
            }
        }
        {
            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_16 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_sort(
                tmp_14.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(unassigned).first);
                }),
                tmp_15.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(unassigned).last);
                }),
                tmp_16.create(|dst| {
                    {
                        zero_bytes(dst, 1);
                    };
                }),
            );
        }
        {
            let range2_2: Ptr = unassigned;
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                {
                    let seat: Ptr = view::cursor(begin2_2);
                    {
                        let mut index: i32 = {
                            let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::gnu_cxx_sub(
                                tmp_19.create(|dst| {
                                    ffi::std_min_element(
                                        dst,
                                        tmp_17.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(population).first,
                                            );
                                        }),
                                        tmp_18.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(population).last,
                                            );
                                        }),
                                    );
                                }),
                                tmp_20.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(population).first);
                                }),
                            ) as i32
                        };
                        if outbreak {
                            index = if *(view::elements::<4>(population).get(1i32 as u64))
                                .cast::<i32>()
                                == 0i32
                            {
                                1i32
                            } else {
                                0i32
                            };
                        }
                        {
                            let place = view::elements::<4>(population).get(index as u64);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                        };
                        {
                            let tmp_21 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::vector_emplace_back(
                                assignments,
                                seat.add(PLAYER_STATE_OBJECT_ID),
                                tmp_21.put(index.wrapping_add(1i32)),
                            );
                        }
                    }
                }
                view::advance_cursor(begin2_2, 72);
            }
        }
        if changed_2 || !(view::elements::<72>(unassigned).is_empty()) {
            ffi::online_assign_mode_teams(ffi::match_score_anonymous_namespace_net(), assignments);
        }
    }
}
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_set_up_teams_callback(
    _environment: Ptr,
    a: Ptr,
    b: Ptr,
) -> bool {
    unsafe {
        let online = ffi::match_score_anonymous_namespace_net();
        let order = |player: Ptr| {
            let id = player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>().read();
            (
                !ffi::online_is_lobby_host(online, id),
                player.add(PLAYER_STATE_IS_BOT).cast::<bool>().read(),
                player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>().read(),
                id,
            )
        };
        order(a) < order(b)
    }
}

// MatchScore::(anonymous namespace)::ObjectiveSites::Reachable
pub(crate) unsafe extern "C" fn objective_sites_reachable(
    this: Ptr,
    point: Ptr,
    ground: Ptr,
) -> bool {
    unsafe {
        let standing_storage = std::pin::pin!(Storage::<12>::new(None));
        let standing = standing_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            !(ffi::online_find_safe_spot(
                ffi::match_score_anonymous_namespace_net(),
                tmp_2.create(|dst| {
                    view::Components::<3>::load(point)
                        .add(view::Components::<3>::load(tmp.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), 0.9_f32, (0i32 as f32)]))
                                .store(dst);
                        })))
                        .store(dst);
                }),
                tmp_3.create(|dst| {
                    (view::Components::<3>([(0i32 as f32), (0i32 as f32), 1_f32])).store(dst);
                }),
                0i32,
                standing,
            )) || (ffi::bullet_world_check_ray_collision(
                *((*this.add(OBJECTIVE_SITES_GRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                    .cast::<Ptr>(),
                standing,
                tmp_5.create(|dst| {
                    view::Components::<3>::load(standing)
                        .sub(view::Components::<3>::load(tmp_4.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), 2_f32, (0i32 as f32)]))
                                .store(dst);
                        })))
                        .store(dst);
                }),
                ground,
            ))
            .is_null()
        } {
            return false;
        }
        if !(ffi::nav_point_is_success(this.add(OBJECTIVE_SITES_START))) {
            return true;
        }
        let dest_storage = std::pin::pin!(Storage::<16>::new(None));
        let dest = dest_storage.create(|dst| {
            ffi::nav_mesh_get_nav_point(dst, *this.add(OBJECTIVE_SITES_NAV).cast::<Ptr>(), ground);
        });
        if {
            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
            !ffi::nav_point_is_success(dest)
                || (view::Components::<3>::load(tmp_6.create(|dst| {
                    ffi::nav_point_get_point(dst, dest);
                }))
                .sub(view::Components::<3>::load(ground))
                .length_squared()
                    > 3.0f32)
        } {
            return false;
        }
        let route_storage = std::pin::pin!(Storage::<8>::new(None));
        let route = route_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = this;
            };
        });
        {
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
            objective_sites_reachable_route(
                route,
                tmp_7.create(|dst| {
                    ffi::nav_point_get_point(dst, this.add(OBJECTIVE_SITES_START));
                }),
                tmp_8.create(|dst| {
                    ffi::nav_point_get_point(dst, dest);
                }),
            ) && objective_sites_reachable_route(
                route,
                tmp_9.create(|dst| {
                    ffi::nav_point_get_point(dst, dest);
                }),
                tmp_10.create(|dst| {
                    ffi::nav_point_get_point(dst, this.add(OBJECTIVE_SITES_START));
                }),
            )
        }
    }
}
pub(crate) unsafe extern "C" fn objective_sites_reachable_route(
    environment: Ptr,
    from: Ptr,
    to: Ptr,
) -> bool {
    unsafe {
        let this = *environment.cast::<Ptr>();
        navmesh::path_gap_sq(
            *this.add(OBJECTIVE_SITES_NAV).cast::<Ptr>(),
            from.cast::<spawn::Point>().read(),
            to.cast::<spawn::Point>().read(),
        ) < 4.
    }
}

// MatchScore::(anonymous namespace)::ObjectiveSites::Project
pub(crate) unsafe extern "C" fn objective_sites_project(this: Ptr, p: Ptr, height: f32) {
    unsafe {
        let ground_storage = std::pin::pin!(Storage::<12>::new(None));
        let ground = ground_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            !(ffi::bullet_world_check_ray_collision(
                *((*this.add(OBJECTIVE_SITES_GRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                    .cast::<Ptr>(),
                tmp_2.create(|dst| {
                    view::Components::<3>::load(p)
                        .add(view::Components::<3>::load(tmp.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), height, (0i32 as f32)]))
                                .store(dst);
                        })))
                        .store(dst);
                }),
                tmp_4.create(|dst| {
                    view::Components::<3>::load(p)
                        .sub(view::Components::<3>::load(tmp_3.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), height, (0i32 as f32)]))
                                .store(dst);
                        })))
                        .store(dst);
                }),
                ground,
            ))
            .is_null()
        } {
            ffi::vector_push_back_4(this.add(OBJECTIVE_SITES_SAMPLES), ground);
        }
    }
}

// MatchScore::(anonymous namespace)::ObjectiveSites::ObjectiveSites
pub(crate) unsafe extern "C" fn initialize_objective_sites_objective_sites(
    this: Ptr,
    scene: Ptr,
    entry: Ptr,
) {
    unsafe {
        // No navmesh is legal on a number of the original maps. Begin
        // with an invalid NavPoint and an empty sample vector.
        this.write_bytes(0, 96);
        ffi::init_nav_point(this.add(OBJECTIVE_SITES_START));
        copy_bytes(entry, this.add(OBJECTIVE_SITES_ORIGIN), 12);
        *this.add(OBJECTIVE_SITES_GRAPH).cast::<Ptr>() = scene;
        *this.add(OBJECTIVE_SITES_NAV).cast::<Ptr>() = ffi::scene_graph_get_nav_mesh(scene);
        if !(*this.add(OBJECTIVE_SITES_NAV).cast::<Ptr>()).is_null() {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                ffi::nav_point_assign(
                    this.add(OBJECTIVE_SITES_START),
                    tmp.create(|dst| {
                        ffi::nav_mesh_get_nav_point(
                            dst,
                            *this.add(OBJECTIVE_SITES_NAV).cast::<Ptr>(),
                            entry,
                        );
                    }),
                );
            }
        }
        let edge_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let edge = edge_storage.create(|dst| {
            ffi::competitive_spawn_perimeter(
                dst,
                *this.add(OBJECTIVE_SITES_GRAPH).cast::<Ptr>(),
                entry,
                this.add(OBJECTIVE_SITES_MID),
                this.add(OBJECTIVE_SITES_EXTENT),
            );
        });
        if view::elements::<12>(edge).is_empty() {
            // For maps without navigation, sample several radial bands so a
            // failed distant probe can fall back to a closer, safer landing.
            view::Components::<3>::load(entry).store(this.add(OBJECTIVE_SITES_MID));
            {
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_2.create(|dst| {
                    (view::Components::<3>([100.0f32, 0.0f32, 100.0f32])).store(dst);
                }))
                .store(this.add(OBJECTIVE_SITES_EXTENT));
            }
            {
                let mut i: i32 = 0i32;
                while i < 32i32 {
                    {
                        let angle: f32 = ((i as f32) * 6.283_185_5_f32) / 32_f32;
                        let axis_storage = std::pin::pin!(Storage::<12>::new(None));
                        let axis = axis_storage.create(|dst| {
                            (view::Components::<3>([
                                ffi::std_cos(angle),
                                (0i32 as f32),
                                ffi::std_sin(angle),
                            ]))
                            .store(dst);
                        });
                        {
                            let tmp_3 = std::pin::pin!(Storage::<24>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                            let range4: Ptr = tmp_4.create(|dst| {
                                {
                                    let items = tmp_3.create(|dst| {
                                        {
                                            zero_bytes(dst, 24);
                                            *dst.add(0).cast::<f32>() = 90.0f32;
                                            *dst.add(4).cast::<f32>() = 64.0f32;
                                            *dst.add(8).cast::<f32>() = 40.0f32;
                                            *dst.add(12).cast::<f32>() = 24.0f32;
                                            *dst.add(16).cast::<f32>() = 12.0f32;
                                            *dst.add(20).cast::<f32>() = 6.0f32;
                                        };
                                    });
                                    *dst.cast::<Ptr>() = items;
                                    *dst.add(8).cast::<usize>() = 6;
                                };
                            });
                            let mut begin4: Ptr = ffi::initializer_list_begin_2(range4);
                            let end4: Ptr = ffi::initializer_list_end_2(range4);
                            while begin4 != end4 {
                                {
                                    let radius: f32 = *begin4.cast::<f32>();
                                    {
                                        {
                                            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                            ffi::objective_sites_project(
                                                this,
                                                 tmp_6.create(|dst|{
                                                    view::Components::<3>::load(entry).add(view::Components::<3>::load(
                                                        tmp_5.create(|dst|{
                                                            view::Components::<3>::load(axis).mul(view::Components::<3>::splat(radius)).store(dst);
                                                        })
                                                    )).store(dst);
                                                }),
                                                 crate::math::scalar::minimum::<f32>(24.0f32, radius)
                                            );
                                        }
                                    }
                                }
                                begin4 = begin4.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        } else {
            {
                let range3: Ptr = edge;
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<12>(range3).first);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<12>(range3).last);
                });
                while view::cursor(begin3) != view::cursor(end3) {
                    {
                        let p_storage = std::pin::pin!(Storage::<12>::new(None));
                        let p = p_storage.create(|dst| {
                            copy_bytes(view::cursor(begin3), dst, 12);
                        });
                        {
                            ffi::vector_push_back_4(this.add(OBJECTIVE_SITES_SAMPLES), p);
                            {
                                let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                                let range4_2: Ptr = tmp_9.create(|dst| {
                                    {
                                        let items = tmp_8.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(0).cast::<f32>() = 0.75f32;
                                                *dst.add(4).cast::<f32>() = 0.5f32;
                                                *dst.add(8).cast::<f32>() = 0.25f32;
                                                *dst.add(12).cast::<f32>() = 0.1_f32;
                                            };
                                        });
                                        *dst.cast::<Ptr>() = items;
                                        *dst.add(8).cast::<usize>() = 4;
                                    };
                                });
                                let mut begin4_2: Ptr = ffi::initializer_list_begin_2(range4_2);
                                let end4_2: Ptr = ffi::initializer_list_end_2(range4_2);
                                while begin4_2 != end4_2 {
                                    {
                                        let t: f32 = *begin4_2.cast::<f32>();
                                        {
                                            {
                                                let tmp_10 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let tmp_11 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let tmp_12 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                ffi::objective_sites_project(
                                                    this,
                                                     tmp_12.create(|dst|{
                                                        view::Components::<3>::load(this.add(OBJECTIVE_SITES_MID)).add(view::Components::<3>::load(
                                                            tmp_11.create(|dst|{
                                                                ffi::star(
                                                                    dst,
                                                                     tmp_10.create(|dst|{
                                                                        view::Components::<3>::load(p).sub(view::Components::<3>::load(this.add(OBJECTIVE_SITES_MID))).store(dst);
                                                                    }),
                                                                     t
                                                                );
                                                            })
                                                        )).store(dst);
                                                    }),
                                                     *this.add(OBJECTIVE_SITES_EXTENT).wrapping_add(4).cast::<f32>() + 4.0f32
                                                );
                                            }
                                        }
                                    }
                                    begin4_2 = begin4_2.wrapping_offset((1i32 as isize) * 4);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin3, 12);
                }
            }
            {
                let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                ffi::objective_sites_project(
                    this,
                    tmp_13.create(|dst| {
                        copy_bytes(this.add(OBJECTIVE_SITES_MID), dst, 12);
                    }),
                    *this
                        .add(OBJECTIVE_SITES_EXTENT)
                        .wrapping_add(4)
                        .cast::<f32>()
                        + 4.0f32,
                );
            }
        }
        {
            let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
            ffi::objective_sites_project(
                this,
                tmp_14.create(|dst| {
                    copy_bytes(entry, dst, 12);
                }),
                4.0f32,
            );
        }
    }
}

// No zones reserved yet. Borrow a read-only, empty zone range for this
// call, just as for the alternate path that supplies explicit exclusions.
unsafe fn unrestricted_locations(output: Ptr, sites: Ptr, count: i32, center: bool, bases: bool) {
    let mut empty = [NULL; 3];
    unsafe {
        objective_sites_locations(
            output,
            sites,
            count,
            center,
            bases,
            empty.as_mut_ptr().cast(),
        );
    }
}

// MatchScore::(anonymous namespace)::ObjectiveSites::Locations
pub(crate) unsafe extern "C" fn objective_sites_locations(
    output: Ptr,
    this: Ptr,
    count: i32,
    center: bool,
    bases: bool,
    keep_clear: Ptr,
) -> Ptr {
    unsafe {
        let points_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let points = points_storage.create(|dst| {
            ffi::init_vector_8(dst);
        });
        if if !(ffi::match_score_anonymous_namespace_mode(c_text(c"assault"))) {
            center
        } else {
            bases
        } {
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let range3: Ptr = tmp.create(|dst| {
                    ffi::scene_graph_get_objects_of_type(
                        dst,
                        *this.add(OBJECTIVE_SITES_GRAPH).cast::<Ptr>(),
                        HOTSPOT_OBJECT,
                    );
                });
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range3).first);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range3).last);
                });
                'cycle_1: while view::cursor(begin3) != view::cursor(end3) {
                    'body_1: {
                        let marker: Ptr = *view::cursor(begin3).cast::<Ptr>();
                        {
                            let params: Ptr = ffi::object_get_script_params(marker);
                            if {
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                !(*marker.add(OBJECT_ENABLED).cast::<bool>())
                                    || !(ffi::script_params_has_param(
                                        params,
                                        tmp_2.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"PvP zone radius"));
                                        }),
                                    ))
                            } {
                                break 'body_1;
                            }
                            let zone_storage = std::pin::pin!(Storage::<32>::new(None));
                            let zone = zone_storage.create(|dst| {
                                ffi::init_zone(dst);
                            });
                            view::Components::<3>::load(ffi::object_get_translation(marker))
                                .store(zone.add(ZONE_POS));
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                *zone.add(ZONE_OWNER).cast::<i32>() = ffi::script_params_as_get_int(
                                    params,
                                    tmp_3.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Team"));
                                    }),
                                );
                            }
                            {
                                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                *zone.add(ZONE_RADIUS).cast::<f32>() =
                                    crate::math::scalar::minimum::<f32>(
                                        20.0f32,
                                        crate::math::scalar::maximum::<f32>(
                                            0.5f32,
                                            ffi::script_params_as_get_float(
                                                params,
                                                tmp_6.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(c"PvP zone radius"),
                                                    );
                                                }),
                                            ),
                                        ),
                                    );
                            }
                            ffi::vector_push_back_5(points, zone);
                            if view::elements::<32>(points).len() >= (32i32 as u64) {
                                break 'cycle_1;
                            }
                        }
                    }
                    view::advance_cursor(begin3, 8);
                }
            }
        }
        if !(view::elements::<32>(points).is_empty())
            && !(ffi::match_score_anonymous_namespace_mode(c_text(c"assault")))
        {
            ffi::init_vector_9(output, points);
            return output;
        }
        let clearance_storage = std::pin::pin!(Storage::<16>::new(None));
        let clearance = clearance_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<Ptr>() = points;
                *dst.add(8).cast::<Ptr>() = keep_clear;
            };
        });
        // Lay the two approaches perpendicular to the line of control points.
        // Offset staging locations between hills on a four-hill circuit.
        let mut bearing: f32 = if *this
            .add(OBJECTIVE_SITES_EXTENT)
            .wrapping_add(0)
            .cast::<f32>()
            >= *this
                .add(OBJECTIVE_SITES_EXTENT)
                .wrapping_add(8)
                .cast::<f32>()
        {
            0.0f32
        } else {
            1.570_796_3_f32
        };
        if bases && (view::elements::<32>(keep_clear).len() >= (3i32 as u64)) {
            bearing = bearing
                + (if view::elements::<32>(keep_clear).len() == (3i32 as u64) {
                    1.570_796_3_f32
                } else {
                    0.785_398_2_f32
                });
        }
        {
            let mut n: i32 = if center { 1i32.wrapping_neg() } else { 0i32 };
            while n < count {
                {
                    let angle: f32 = {
                        bearing
                            + (((crate::math::scalar::maximum::<i32>(0i32, n) as f32)
                                * 6.283_185_5_f32)
                                / (crate::math::scalar::maximum::<i32>(1i32, count) as f32))
                    };
                    let scale: f32 = if n < 0i32 {
                        0.0f32
                    } else {
                        if bases { 0.86_f32 } else { 0.63_f32 }
                    };
                    let target_storage = std::pin::pin!(Storage::<12>::new(None));
                    let target = {
                        let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                        target_storage.create(|dst| {
                            view::Components::<3>::load(this.add(OBJECTIVE_SITES_MID))
                                .add(view::Components::<3>::load(tmp_11.create(|dst| {
                                    ffi::star(
                                        dst,
                                        tmp_10.create(|dst| {
                                            (view::Components::<3>([
                                                (*this
                                                    .add(OBJECTIVE_SITES_EXTENT)
                                                    .wrapping_add(0)
                                                    .cast::<f32>()
                                                    * ffi::std_cos(angle)),
                                                (0i32 as f32),
                                                (*this
                                                    .add(OBJECTIVE_SITES_EXTENT)
                                                    .wrapping_add(8)
                                                    .cast::<f32>()
                                                    * ffi::std_sin(angle)),
                                            ]))
                                            .store(dst);
                                        }),
                                        scale,
                                    );
                                })))
                                .store(dst);
                        })
                    };
                    let ranked_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
                    let ranked = ranked_storage.create(|dst| {
                        ffi::init_vector_10(dst);
                    });
                    {
                        let mut i: u64 = 0i32 as u64;
                        while i < view::elements::<12>(this.add(OBJECTIVE_SITES_SAMPLES)).len() {
                            {
                                let p: Ptr =
                                    view::elements::<12>(this.add(OBJECTIVE_SITES_SAMPLES)).get(i);
                                let separation: f32 = {
                                    let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                                    objective_sites_locations_clearance(
                                        clearance,
                                        tmp_12.create(|dst| {
                                            copy_bytes(p, dst, 12);
                                        }),
                                    )
                                };
                                let mut cost: f32 = {
                                    ffi::competitive_spawn_horizontal_distance(p, target)
                                        + (3.0f32
                                            * crate::math::scalar::maximum::<f32>(
                                                0.0f32,
                                                16.0f32 - separation,
                                            ))
                                };
                                ffi::vector_emplace_back_3(
                                    ranked,
                                    (&raw mut cost).cast::<u8>(),
                                    (&raw mut i).cast::<u8>(),
                                );
                            }
                            i = i.wrapping_add(1u64);
                        }
                    }
                    {
                        let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_sort_2(
                            tmp_15.create(|dst| {
                                view::set_pointer(dst, view::elements::<16>(ranked).first);
                            }),
                            tmp_16.create(|dst| {
                                view::set_pointer(dst, view::elements::<16>(ranked).last);
                            }),
                        );
                    }
                    {
                        let range3_2: Ptr = ranked;
                        let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin3_2 = begin3_2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<16>(range3_2).first);
                        });
                        let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end3_2 = end3_2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<16>(range3_2).last);
                        });
                        'cycle_4: while view::cursor(begin3_2) != view::cursor(end3_2) {
                            'body_4: {
                                let pick: Ptr = view::cursor(begin3_2);
                                {
                                    let ground_storage = std::pin::pin!(Storage::<12>::new(None));
                                    let ground = ground_storage.create(|dst| {
                                        (view::Components::<3>::splat(0.0)).store(dst);
                                    });
                                    if {
                                        let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                                        !(ffi::objective_sites_reachable(
                                            this,
                                            tmp_17.create(|dst| {
                                                copy_bytes(
                                                    view::elements::<12>(
                                                        this.add(OBJECTIVE_SITES_SAMPLES),
                                                    )
                                                    .get(*pick.add(PAIR_SECOND_6).cast::<u64>()),
                                                    dst,
                                                    12,
                                                );
                                            }),
                                            ground,
                                        )) || (objective_sites_locations_clearance(
                                            clearance,
                                            tmp_18.create(|dst| {
                                                copy_bytes(ground, dst, 12);
                                            }),
                                        ) < 8.0f32)
                                    } {
                                        break 'body_4;
                                    }
                                    {
                                        let tmp_19 = std::pin::pin!(Storage::<32>::new(None));
                                        ffi::vector_push_back_6(
                                            points,
                                            tmp_19.create(|dst| {
                                                {
                                                    zero_bytes(dst, 32);
                                                    copy_bytes(ground, dst.add(ZONE_POS), 12);
                                                    *dst.add(ZONE_OWNER).cast::<i32>() = 0i32;
                                                    *dst.add(ZONE_CLAIMANT).cast::<i32>() = 0i32;
                                                    *dst.add(ZONE_PROGRESS).cast::<f32>() =
                                                        0i32 as f32;
                                                    *dst.add(ZONE_RADIUS).cast::<f32>() = 4_f32;
                                                    *dst.add(ZONE_LOCKED).cast::<bool>() = false;
                                                };
                                            }),
                                        );
                                    }
                                    break 'cycle_4;
                                }
                            }
                            view::advance_cursor(begin3_2, 16);
                        }
                    }
                }
                n = n.wrapping_add(1i32);
            }
        }
        if view::elements::<32>(points).is_empty() && center {
            {
                let tmp_20 = std::pin::pin!(Storage::<32>::new(None));
                ffi::vector_push_back_6(
                    points,
                    tmp_20.create(|dst| {
                        {
                            zero_bytes(dst, 32);
                            copy_bytes(this.add(OBJECTIVE_SITES_ORIGIN), dst.add(ZONE_POS), 12);
                            *dst.add(ZONE_OWNER).cast::<i32>() = 0i32;
                            *dst.add(ZONE_CLAIMANT).cast::<i32>() = 0i32;
                            *dst.add(ZONE_PROGRESS).cast::<f32>() = 0i32 as f32;
                            *dst.add(ZONE_RADIUS).cast::<f32>() = 4_f32;
                            *dst.add(ZONE_LOCKED).cast::<bool>() = false;
                        };
                    }),
                );
            }
        }
        ffi::init_vector_9(output, points);
        output
    }
}
pub(crate) unsafe extern "C" fn objective_sites_locations_clearance(
    environment: Ptr,
    p: Ptr,
) -> f32 {
    unsafe {
        let points = *environment.add(0).cast::<Ptr>();
        let keep_clear = *environment.add(8).cast::<Ptr>();
        {
            let mut nearest: f32 = 1.0E+9f32;
            {
                let range3: Ptr = points;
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
                        let zone: Ptr = view::cursor(begin3);
                        {
                            {
                                let tmp = std::pin::pin!(Storage::<4>::new(None));
                                nearest = *(ffi::std_min(
                                    (&raw mut nearest).cast::<u8>(),
                                    tmp.put(ffi::competitive_spawn_horizontal_distance(
                                        p,
                                        zone.add(ZONE_POS),
                                    )),
                                ))
                                .cast::<f32>();
                            }
                        }
                    }
                    view::advance_cursor(begin3, 32);
                }
            }
            {
                let range3_2: Ptr = keep_clear;
                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3_2 = begin3_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range3_2).first);
                });
                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3_2 = end3_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range3_2).last);
                });
                while view::cursor(begin3_2) != view::cursor(end3_2) {
                    {
                        let zone_2: Ptr = view::cursor(begin3_2);
                        {
                            {
                                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                                nearest = *(ffi::std_min(
                                    (&raw mut nearest).cast::<u8>(),
                                    tmp_2.put(ffi::competitive_spawn_horizontal_distance(
                                        p,
                                        zone_2.add(ZONE_POS),
                                    )),
                                ))
                                .cast::<f32>();
                            }
                        }
                    }
                    view::advance_cursor(begin3_2, 32);
                }
            }
            nearest
        }
    }
}

// MatchScore::(anonymous namespace)::BladeItem
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_blade_item(
    graph: Ptr,
    id: i32,
) -> Ptr {
    unsafe {
        let object: Ptr = if (id >= 0i32) && ffi::scene_graph_does_object_with_id_exist(graph, id) {
            ffi::scene_graph_get_object_from_id(graph, id)
        } else {
            NULL
        };
        if (!object.is_null() && ((ffi::object_get_type(object) as i32) == (ITEM_OBJECT as i32)))
            && ffi::std_equal(
                object.add(OBJECT_OBJ_FILE),
                crate::c_text(BLADE_PATH),
            )
        {
            object
        } else {
            NULL
        }
    }
}

// MatchScore::(anonymous namespace)::RemoveBlade
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_remove_blade(
    graph: Ptr,
    blade: Ptr,
) {
    unsafe {
        let item: Ptr = ffi::match_score_anonymous_namespace_blade_item(
            graph,
            *blade.add(BLADE_ID).cast::<i32>(),
        );
        if !item.is_null() {
            {
                let holder: Ptr =
                    ffi::match_score_anonymous_namespace_actor(ffi::item_object_held_by_whom(item));
                if !holder.is_null() {
                    ffi::movement_object_network_detach_item(
                        holder,
                        *blade.add(BLADE_ID).cast::<i32>(),
                    );
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::movement_object_execute(
                            holder,
                            tmp_3.create(|dst| {
                                ffi::std_add_4(
                                    dst,
                                    tmp_2.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"NotifyItemDetach("),
                                            tmp.create(|dst| {
                                                ffi::std_to_string_2(
                                                    dst,
                                                    *blade.add(BLADE_ID).cast::<i32>(),
                                                );
                                            }),
                                        );
                                    }),
                                    c_text(c");"),
                                );
                            }),
                        );
                    }
                    ffi::object_set_parent(item, NULL);
                    {
                        let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::online_send_2(
                            ffi::match_score_anonymous_namespace_net(),
                            ffi::object_get_id(holder),
                            *blade.add(BLADE_ID).cast::<i32>(),
                            0i32,
                            false,
                            false,
                            NULL,
                            tmp_4.create(|dst| {
                                (view::Components::<3>::splat(1_f32)).store(dst);
                            }),
                            0i32,
                            true,
                        );
                    }
                }
            }
            ffi::map_editor_delete_id(
                *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                *blade.add(BLADE_ID).cast::<i32>(),
            );
        }
        *blade.add(BLADE_ID).cast::<i32>() = 1i32.wrapping_neg();
        *blade.add(BLADE_CARRIER).cast::<i32>() = 1i32.wrapping_neg();
    }
}

// MatchScore::(anonymous namespace)::SpawnBlade
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_spawn_blade(
    graph: Ptr,
    blade: Ptr,
    point: Ptr,
) {
    unsafe {
        ffi::match_score_anonymous_namespace_remove_blade(graph, blade);
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                view::Components::<3>::load(point)
                    .add(view::Components::<3>::load(tmp.create(|dst| {
                        (view::Components::<3>([(0i32 as f32), 0.7_f32, (0i32 as f32)])).store(dst);
                    })))
                    .store(dst);
            }))
            .store(blade.add(BLADE_POS));
        }
        *blade.add(BLADE_TARGET).cast::<i32>() = {
            let place = blade.add(BLADE_PLANTED_BY);
            *place.cast::<i32>() = 1i32.wrapping_neg();
            *place.cast::<i32>()
        };
        *blade.add(BLADE_TIMER).cast::<f32>() = {
            let place = blade.add(BLADE_ARMING);
            *place.cast::<f32>() = {
                let place = blade.add(BLADE_DISARMING);
                *place.cast::<f32>() = 0i32 as f32;
                *place.cast::<f32>()
            };
            *place.cast::<f32>()
        };
        *blade.add(BLADE_PLANTED).cast::<bool>() = false;
        *blade.add(BLADE_MOVED).cast::<bool>() = view::Components::<3>::load(blade.add(BLADE_HOME))
            .sub(view::Components::<3>::load(point))
            .length_squared()
            > 4_f32;
        let id: i32 = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::map_editor_create_object(
                *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, crate::c_text(BLADE_PATH));
                }),
            )
        };
        let item: Ptr = ffi::match_score_anonymous_namespace_blade_item(graph, id);
        if item.is_null() {
            return;
        }
        *blade.add(BLADE_ID).cast::<i32>() = id;
        *item.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = {
            let place = item.add(OBJECT_EXCLUDE_FROM_UNDO);
            *place.cast::<bool>() = true;
            *place.cast::<bool>()
        };
        ffi::item_object_set_state(item, K_FREE);
        ffi::object_set_translation(item, blade.add(BLADE_POS));
        ffi::item_object_set_position(item, blade.add(BLADE_POS));
        ffi::item_object_activate_physics(item);
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::online_send_3(
                ffi::match_score_anonymous_namespace_net(),
                crate::c_text(BLADE_PATH),
                tmp_4.create(|dst| {
                    copy_bytes(blade.add(BLADE_POS), dst, 12);
                }),
                id,
            );
        }
    }
}

// MatchScore::(anonymous namespace)::StartObjectives
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_start_objectives(
    graph: Ptr,
    rows: Ptr,
    now: f32,
) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        let teams_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let teams = teams_storage.create(|dst| {
            ffi::match_score_anonymous_namespace_teams(dst, rows);
        });
        if ffi::map_empty_2(teams) {
            return;
        }
        let restored: bool =
            *ffi::global_state().add(STATE_SAVED_ELAPSED).cast::<f32>() > (0i32 as f32);
        *g.add(OBJECTIVES_STARTED).cast::<f32>() =
            now - *ffi::global_state().add(STATE_SAVED_ELAPSED).cast::<f32>();
        *ffi::global_state().add(STATE_SAVED_ELAPSED).cast::<f32>() = 0i32 as f32;
        *g.add(OBJECTIVES_LAST).cast::<f32>() = now;
        *g.add(OBJECTIVES_TICK).cast::<f32>() = now + 1_f32;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *g.add(OBJECTIVES_MOVE).cast::<f32>() = now
                + (if restored {
                    *g.add(OBJECTIVES_MOVE).cast::<f32>()
                } else {
                    ffi::pv_p_rules_rule(tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"move_time"));
                    })) as f32
                });
        }
        {
            let range2: Ptr = teams;
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin_5(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end_6(dst, range2);
            });
            while ffi::std_different_7(begin2, end2) {
                {
                    let team: Ptr = ffi::rb_tree_iterator_star_3(begin2);
                    {
                        {
                            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_3.create(|dst| {
                                ffi::map_emplace(
                                    dst,
                                    ffi::global_state().add(STATE_ROUND_POINTS),
                                    team.add(PAIR_FIRST_4),
                                    tmp_2.put(0i32),
                                );
                            });
                        }
                        {
                            let range3: Ptr = team.add(PAIR_SECOND_5);
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3).first);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3).last);
                            });
                            while view::cursor(begin3) != view::cursor(end3) {
                                {
                                    let mut seat: i32 = *view::cursor(begin3).cast::<i32>();
                                    {
                                        {
                                            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                                            let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                                            tmp_5.create(|dst| {
                                                ffi::map_emplace_2(
                                                    dst,
                                                    g.add(OBJECTIVES_POINTS),
                                                    (&raw mut seat).cast::<u8>(),
                                                    tmp_4.put(0i32),
                                                );
                                            });
                                        }
                                    }
                                }
                                view::advance_cursor(begin3, 4);
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_3(begin2);
            }
        }
        let defender_storage = std::pin::pin!(Storage::<8>::new(None));
        let defender = defender_storage.create(|dst| {
            ffi::map_begin_5(dst, teams);
        });
        let round = ffi::global_state().add(STATE_ROUND).cast::<i32>().read();
        let steps = (round.wrapping_sub(1) as u64) % ffi::map_size(teams);
        for _ in 0..steps {
            view::tree::next(defender);
        }
        *g.add(OBJECTIVES_DEFENDER).cast::<i32>() = *ffi::rb_tree_iterator_get_3(defender)
            .add(PAIR_FIRST_4)
            .cast::<i32>();
        if {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::match_score_anonymous_namespace_mode(c_text(c"juggernaut"))
                && !(ffi::pv_p_rules_rule(tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"first"));
                })) != 0i32))
                && (*g.add(OBJECTIVES_JUG).cast::<i32>() < 0i32)
        } {
            let seats_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let seats = seats_storage.create(|dst| {
                ffi::init_vector_4(dst);
            });
            {
                let range3_2: Ptr = rows;
                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3_2 = begin3_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3_2).first);
                });
                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3_2 = end3_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3_2).last);
                });
                while view::cursor(begin3_2) != view::cursor(end3_2) {
                    {
                        let row: Ptr = view::cursor(begin3_2);
                        {
                            if ffi::match_score_anonymous_namespace_present(row) {
                                {
                                    let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_2(
                                        seats,
                                        tmp_7
                                            .put(*row.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                                as i32),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin3_2, 72);
                }
            }
            {
                *g.add(OBJECTIVES_JUG).cast::<i32>() = pick(seats, -1);
            }
        }
        if {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((ffi::online_is_deathmatch(ffi::match_score_anonymous_namespace_net())
                || ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net()))
                || ffi::match_score_anonymous_namespace_mode(c_text(c"infection")))
                || ((ffi::match_score_anonymous_namespace_mode(c_text(c"vip"))
                    || ffi::match_score_anonymous_namespace_mode(c_text(c"juggernaut")))
                    && !(ffi::pv_p_rules_rule(tmp_9.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"goals"));
                    })) != 0i32))
        } {
            return;
        }
        let first: Ptr = {
            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
            ffi::match_score_anonymous_namespace_actor(
                *((ffi::match_score_anonymous_namespace_seat(
                    rows,
                    *(view::elements::<4>(
                        (ffi::rb_tree_iterator_get_3(tmp_10.create(|dst| {
                            ffi::map_begin_5(dst, teams);
                        })))
                        .add(PAIR_SECOND_5),
                    )
                    .first)
                        .cast::<i32>(),
                ))
                .add(PLAYER_STATE_OBJECT_ID))
                .cast::<i32>(),
            )
        };
        let origin_storage = std::pin::pin!(Storage::<12>::new(None));
        let origin = origin_storage.create(|dst| {
            copy_bytes(first.add(MOVEMENT_OBJECT_POSITION), dst, 12);
        });
        let sites_storage = std::pin::pin!(Storage::<96>::new(Some(ffi::drop_objective_sites)));
        let sites = {
            let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
            sites_storage.create(|dst| {
                ffi::init_objective_sites(
                    dst,
                    graph,
                    tmp_11.create(|dst| {
                        copy_bytes(origin, dst, 12);
                    }),
                );
            })
        };
        if restored
            && (!(view::elements::<32>(g.add(OBJECTIVES_ZONES)).is_empty())
                || !(view::elements::<60>(g.add(OBJECTIVES_BLADES)).is_empty()))
        {
        } else {
            if ffi::match_score_anonymous_namespace_mode(c_text(c"assault")) {
                let count: i32 = ffi::map_size(teams) as i32;
                let spots_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
                let spots = spots_storage.create(|dst| {
                    unrestricted_locations(dst, sites, count, false, true);
                });
                // Reserve explicit team markers first, then distribute remaining bases
                // across the perimeter. Also gives attackers a spawn in one-sided play.
                {
                    let range4: Ptr = teams;
                    let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin4 = begin4_storage.create(|dst| {
                        ffi::map_begin_5(dst, range4);
                    });
                    let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end4 = end4_storage.create(|dst| {
                        ffi::map_end_6(dst, range4);
                    });
                    while ffi::std_different_7(begin4, end4) {
                        {
                            let team_2: Ptr = ffi::rb_tree_iterator_star_3(begin4);
                            {
                                let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                                let iter = {
                                    let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                                    iter_storage.create(|dst| {
                                        ffi::std_find_if(
                                            dst,
                                            tmp_12.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<32>(spots).first,
                                                );
                                            }),
                                            tmp_13.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<32>(spots).last,
                                                );
                                            }),
                                            tmp_14.create(|dst| {
                                                {
                                                    zero_bytes(dst, 8);
                                                    *dst.add(0).cast::<Ptr>() = team_2;
                                                };
                                            }),
                                        );
                                    })
                                };
                                if {
                                    let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                                    view::cursor(iter)
                                        == view::cursor(tmp_15.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<32>(spots).last,
                                            );
                                        }))
                                } {
                                    {
                                        let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                                        let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                                        let tmp_18 = std::pin::pin!(Storage::<1>::new(None));
                                        let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                                        ffi::normal_iterator_assign(
                                            iter,
                                            tmp_19.create(|dst| {
                                                ffi::std_find_if_2(
                                                    dst,
                                                    tmp_16.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<32>(spots).first,
                                                        );
                                                    }),
                                                    tmp_17.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<32>(spots).last,
                                                        );
                                                    }),
                                                    tmp_18.create(|dst| {
                                                        {
                                                            zero_bytes(dst, 1);
                                                        };
                                                    }),
                                                );
                                            }),
                                        );
                                    }
                                }
                                let zone_storage = std::pin::pin!(Storage::<32>::new(None));
                                let zone = zone_storage.create(|dst| {
                                    ffi::init_zone(dst);
                                });
                                if {
                                    let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                                    view::cursor(iter)
                                        != view::cursor(tmp_20.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<32>(spots).last,
                                            );
                                        }))
                                } {
                                    std::ptr::copy(view::cursor(iter), zone, 32);
                                    {
                                        let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                                        let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                                        tmp_22.create(|dst| {
                                            ffi::vector_erase_2(
                                                dst,
                                                spots,
                                                tmp_21.create(|dst| {
                                                    ffi::init_normal_iterator_2(dst, iter);
                                                }),
                                            );
                                        });
                                    }
                                } else {
                                    {
                                        let tmp_23 = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_24 = std::pin::pin!(Storage::<12>::new(None));
                                        view::Components::<3>::load(tmp_24.create(|dst| {
                                            view::Components::<3>::load(
                                                (ffi::match_score_anonymous_namespace_actor(
                                                    *((ffi::match_score_anonymous_namespace_seat(
                                                        rows,
                                                        *(view::elements::<4>(
                                                            team_2.add(PAIR_SECOND_5),
                                                        )
                                                        .first)
                                                            .cast::<i32>(),
                                                    ))
                                                    .add(PLAYER_STATE_OBJECT_ID))
                                                    .cast::<i32>(),
                                                ))
                                                .add(MOVEMENT_OBJECT_POSITION),
                                            )
                                            .sub(view::Components::<3>::load(tmp_23.create(
                                                |dst| {
                                                    (view::Components::<3>([
                                                        (0i32 as f32),
                                                        0.8_f32,
                                                        (0i32 as f32),
                                                    ]))
                                                    .store(dst);
                                                },
                                            )))
                                            .store(dst);
                                        }))
                                        .store(zone.add(ZONE_POS));
                                    }
                                }
                                *zone.add(ZONE_OWNER).cast::<i32>() =
                                    *team_2.add(PAIR_FIRST_4).cast::<i32>();
                                {
                                    let tmp_25 = std::pin::pin!(Storage::<20>::new(None));
                                    ffi::vector_push_back_7(
                                        ffi::global_state().add(STATE_BASES),
                                        tmp_25.create(|dst| {
                                            {
                                                zero_bytes(dst, 20);
                                                *dst.add(BASE_TEAM).cast::<i32>() =
                                                    *zone.add(ZONE_OWNER).cast::<i32>();
                                                copy_bytes(
                                                    zone.add(ZONE_POS),
                                                    dst.add(BASE_POS),
                                                    12,
                                                );
                                                *dst.add(BASE_RADIUS).cast::<f32>() = 9_f32;
                                            };
                                        }),
                                    );
                                }
                                if {
                                    let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    (ffi::pv_p_rules_rule(tmp_26.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"bomb_mode"));
                                    })) != 1i32)
                                        || (*team_2.add(PAIR_FIRST_4).cast::<i32>()
                                            == *g.add(OBJECTIVES_DEFENDER).cast::<i32>())
                                } {
                                    ffi::vector_push_back_5(g.add(OBJECTIVES_ZONES), zone);
                                }
                                if {
                                    let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    !(ffi::pv_p_rules_rule(tmp_27.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"bomb_mode"));
                                    })) != 0i32)
                                        || ((ffi::pv_p_rules_rule(tmp_28.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"bomb_mode"));
                                        })) == 1i32)
                                            && (*team_2.add(PAIR_FIRST_4).cast::<i32>()
                                                != *g.add(OBJECTIVES_DEFENDER).cast::<i32>()))
                                } {
                                    let blade_storage = std::pin::pin!(Storage::<60>::new(None));
                                    let blade = blade_storage.create(|dst| {
                                        ffi::init_blade(dst);
                                    });
                                    view::Components::<3>::load(zone.add(ZONE_POS))
                                        .store(blade.add(BLADE_HOME));
                                    *blade.add(BLADE_TEAM).cast::<i32>() =
                                        *team_2.add(PAIR_FIRST_4).cast::<i32>();
                                    ffi::vector_push_back_8(g.add(OBJECTIVES_BLADES), blade);
                                }
                            }
                        }
                        ffi::rb_tree_iterator_next_3(begin4);
                    }
                }
                if {
                    let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::pv_p_rules_rule(tmp_29.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"bomb_mode"));
                    })) == 2i32
                } {
                    let neutral_storage = std::pin::pin!(Storage::<60>::new(None));
                    let neutral = neutral_storage.create(|dst| {
                        ffi::init_blade(dst);
                    });
                    {
                        let tmp_30 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
                        view::Components::<3>::load(
                            (view::elements::<32>(tmp_30.create(|dst| {
                                unrestricted_locations(dst, sites, 0i32, true, false);
                            }))
                            .first)
                                .add(ZONE_POS),
                        )
                        .store(neutral.add(BLADE_HOME));
                    }
                    ffi::vector_push_back_8(g.add(OBJECTIVES_BLADES), neutral);
                }
            } else {
                if ffi::match_score_anonymous_namespace_mode(c_text(c"blade")) {
                    let neutral_2_storage = std::pin::pin!(Storage::<60>::new(None));
                    let neutral_2 = neutral_2_storage.create(|dst| {
                        ffi::init_blade(dst);
                    });
                    {
                        let tmp_31 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
                        view::Components::<3>::load(
                            (view::elements::<32>(tmp_31.create(|dst| {
                                unrestricted_locations(dst, sites, 0i32, true, false);
                            }))
                            .first)
                                .add(ZONE_POS),
                        )
                        .store(neutral_2.add(BLADE_HOME));
                    }
                    ffi::vector_push_back_8(g.add(OBJECTIVES_BLADES), neutral_2);
                } else {
                    if {
                        let tmp_32 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        (ffi::match_score_anonymous_namespace_mode(c_text(c"territories"))
                            || ffi::match_score_anonymous_namespace_mode(c_text(c"hill")))
                            || (ffi::pv_p_rules_rule(tmp_32.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"goals"));
                            })) != 0i32)
                    } {
                        {
                            let tmp_33 =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
                            ffi::vector_assign(
                                g.add(OBJECTIVES_ZONES),
                                tmp_33.create(|dst| {
                                    unrestricted_locations(
                                        dst,
                                        sites,
                                        if ffi::match_score_anonymous_namespace_mode(c_text(
                                            c"territories",
                                        )) {
                                            2i32
                                        } else {
                                            4i32
                                        },
                                        true,
                                        false,
                                    );
                                }),
                            );
                        }
                        {
                            let range6: Ptr = g.add(OBJECTIVES_ZONES);
                            let begin6_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin6 = begin6_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<32>(range6).first);
                            });
                            let end6_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end6 = end6_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<32>(range6).last);
                            });
                            while view::cursor(begin6) != view::cursor(end6) {
                                {
                                    let zone_2: Ptr = view::cursor(begin6);
                                    {
                                        if {
                                            let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::match_score_anonymous_namespace_mode(c_text(
                                                c"territories",
                                            )) && (ffi::pv_p_rules_rule(tmp_34.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"asymmetric"));
                                            })) != 0i32)
                                        } {
                                            *zone_2.add(ZONE_OWNER).cast::<i32>() =
                                                *g.add(OBJECTIVES_DEFENDER).cast::<i32>();
                                        } else {
                                            if !(ffi::match_score_anonymous_namespace_mode(c_text(
                                                c"territories",
                                            ))) {
                                                *zone_2.add(ZONE_OWNER).cast::<i32>() = 0i32;
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin6, 32);
                            }
                        }
                        if {
                            let tmp_35 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::pv_p_rules_rule(tmp_35.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"random_order"));
                            })) != 0i32
                        } {
                            ffi::match_score_anonymous_namespace_move_zone();
                        }
                    }
                }
            }
        }
        // Without staging points the first seat starts on top of the neutral
        // objective. Survey opposing approaches for the opening deployment only.
        if ((!restored && !(ffi::match_score_anonymous_namespace_mode(c_text(c"assault"))))
            && (ffi::map_size(teams) > (1i32 as u64)))
            && (ffi::map_size(teams) <= (12i32 as u64))
        {
            let avoid_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
            let avoid = avoid_storage.create(|dst| {
                ffi::init_vector_11(dst, g.add(OBJECTIVES_ZONES));
            });
            if ffi::match_score_anonymous_namespace_mode(c_text(c"blade")) {
                {
                    let tmp_36 = std::pin::pin!(Storage::<32>::new(None));
                    ffi::vector_push_back_6(
                        avoid,
                        tmp_36.create(|dst| {
                            {
                                zero_bytes(dst, 32);
                                copy_bytes(
                                    (view::elements::<60>(g.add(OBJECTIVES_BLADES)).first)
                                        .add(BLADE_HOME),
                                    dst.add(ZONE_POS),
                                    12,
                                );
                                *dst.add(ZONE_OWNER).cast::<i32>() = 0i32;
                                *dst.add(ZONE_CLAIMANT).cast::<i32>() = 0i32;
                                *dst.add(ZONE_PROGRESS).cast::<f32>() = 0i32 as f32;
                                *dst.add(ZONE_RADIUS).cast::<f32>() = 4_f32;
                                *dst.add(ZONE_LOCKED).cast::<bool>() = false;
                            };
                        }),
                    );
                }
            }
            let positions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
            let positions = positions_storage.create(|dst| {
                ffi::objective_sites_locations_2(
                    dst,
                    sites,
                    ffi::map_size(teams) as i32,
                    false,
                    true,
                    avoid,
                );
            });
            if view::elements::<32>(positions).len() == ffi::map_size(teams) {
                let mut index: u64 = 0i32 as u64;
                {
                    let range4_2: Ptr = teams;
                    let begin4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin4_2 = begin4_2_storage.create(|dst| {
                        ffi::map_begin_5(dst, range4_2);
                    });
                    let end4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end4_2 = end4_2_storage.create(|dst| {
                        ffi::map_end_6(dst, range4_2);
                    });
                    while ffi::std_different_7(begin4_2, end4_2) {
                        {
                            let team_3: Ptr = ffi::rb_tree_iterator_star_3(begin4_2);
                            {
                                {
                                    let tmp_37 = std::pin::pin!(Storage::<20>::new(None));
                                    ffi::vector_push_back_7(
                                        ffi::global_state().add(STATE_BASES),
                                        tmp_37.create(|dst| {
                                            {
                                                zero_bytes(dst, 20);
                                                *dst.add(BASE_TEAM).cast::<i32>() =
                                                    *team_3.add(PAIR_FIRST_4).cast::<i32>();
                                                copy_bytes(
                                                    (view::elements::<32>(positions).get({
                                                        let previous = index;
                                                        index = index.wrapping_add(1u64);
                                                        previous
                                                    }))
                                                    .add(ZONE_POS),
                                                    dst.add(BASE_POS),
                                                    12,
                                                );
                                                *dst.add(BASE_RADIUS).cast::<f32>() = 3.0f32;
                                            };
                                        }),
                                    );
                                }
                            }
                        }
                        ffi::rb_tree_iterator_next_3(begin4_2);
                    }
                }
            }
        }
        let claimed_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let claimed = claimed_storage.create(|dst| {
            ffi::init_set(dst);
        });
        {
            let range2_2: Ptr = g.add(OBJECTIVES_BLADES);
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<60>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<60>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                'body_7: {
                    let blade_2: Ptr = view::cursor(begin2_2);
                    {
                        if *blade_2.add(BLADE_PLANTED).cast::<bool>() {
                            break 'body_7;
                        }
                        // An inventory restored from a game save already has the held blade.
                        {
                            let tmp_38 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                            let range3_3: Ptr = tmp_38.create(|dst| {
                                ffi::scene_graph_get_objects_of_type(dst, graph, ITEM_OBJECT);
                            });
                            let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_3 = begin3_3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range3_3).first);
                            });
                            let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_3 = end3_3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range3_3).last);
                            });
                            'cycle_8: while view::cursor(begin3_3) != view::cursor(end3_3) {
                                'body_8: {
                                    let item: Ptr = *view::cursor(begin3_3).cast::<Ptr>();
                                    {
                                        if {
                                            let tmp_39 = std::pin::pin!(Storage::<4>::new(None));
                                            ffi::std_different_8(
                                                item.add(OBJECT_OBJ_FILE),
                                                crate::c_text(BLADE_PATH),
                                            ) || (ffi::set_count(
                                                claimed,
                                                tmp_39.put(ffi::object_get_id(item)),
                                            ) != 0u64)
                                        } {
                                            break 'body_8;
                                        }
                                        *blade_2.add(BLADE_ID).cast::<i32>() =
                                            ffi::object_get_id(item);
                                        {
                                            let tmp_40 = std::pin::pin!(Storage::<16>::new(None));
                                            tmp_40.create(|dst| {
                                                ffi::set_insert_2(
                                                    dst,
                                                    claimed,
                                                    blade_2.add(BLADE_ID),
                                                );
                                            });
                                        }
                                        break 'cycle_8;
                                    }
                                }
                                view::advance_cursor(begin3_3, 8);
                            }
                        }
                        if *blade_2.add(BLADE_ID).cast::<i32>() < 0i32 {
                            if restored && *blade_2.add(BLADE_MOVED).cast::<bool>() {
                                let elapsed: f32 = *blade_2.add(BLADE_TIMER).cast::<f32>();
                                {
                                    let tmp_41 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_42 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::match_score_anonymous_namespace_spawn_blade(
                                        graph,
                                        blade_2,
                                        tmp_42.create(|dst| {
                                            view::Components::<3>::load(blade_2.add(BLADE_POS))
                                                .sub(view::Components::<3>::load(tmp_41.create(
                                                    |dst| {
                                                        (view::Components::<3>([
                                                            (0i32 as f32),
                                                            0.7_f32,
                                                            (0i32 as f32),
                                                        ]))
                                                        .store(dst);
                                                    },
                                                )))
                                                .store(dst);
                                        }),
                                    );
                                }
                                *blade_2.add(BLADE_TIMER).cast::<f32>() = elapsed;
                            } else {
                                ffi::match_score_anonymous_namespace_spawn_blade(
                                    graph,
                                    blade_2,
                                    blade_2.add(BLADE_HOME),
                                );
                            }
                        }
                        {
                            let tmp_43 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_43.create(|dst| {
                                ffi::set_insert_2(dst, claimed, blade_2.add(BLADE_ID));
                            });
                        }
                    }
                }
                view::advance_cursor(begin2_2, 60);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_start_objectives_callback(
    environment: Ptr,
    zone: Ptr,
) -> bool {
    unsafe {
        let team = *environment.add(0).cast::<Ptr>();
        *zone.add(ZONE_OWNER).cast::<i32>() == *team.add(PAIR_FIRST_4).cast::<i32>()
    }
}
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_start_objectives_callback_2(
    _environment: Ptr,
    z: Ptr,
) -> bool {
    unsafe { !(*z.add(ZONE_OWNER).cast::<i32>() != 0i32) }
}

// MatchScore::(anonymous namespace)::EndObjectives
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_end_objectives(
    graph: Ptr,
    rows: Ptr,
) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        ffi::vector_clear(ffi::global_state().add(STATE_NEXT_ALPHA));
        if ffi::match_score_anonymous_namespace_mode(c_text(c"infection")) {
            if {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::pv_p_rules_rule(tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"next"));
                })) == 0i32
            } {
                {
                    let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::vector_push_back_2(
                        ffi::global_state().add(STATE_NEXT_ALPHA),
                        tmp_2.put(ffi::match_score_anonymous_namespace_best_2(
                            g.add(OBJECTIVES_POINTS),
                            true,
                        )),
                    );
                }
            }
            if {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::pv_p_rules_rule(tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"next"));
                })) == 1i32
            } {
                ffi::vector_push_back_3(
                    ffi::global_state().add(STATE_NEXT_ALPHA),
                    g.add(OBJECTIVES_FIRST_INFECTED),
                );
            }
            if {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::pv_p_rules_rule(tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"next"));
                })) == 2i32
            } {
                {
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::vector_assign_2(
                        ffi::global_state().add(STATE_NEXT_ALPHA),
                        tmp_5.create(|dst| {
                            ffi::set_begin_2(dst, g.add(OBJECTIVES_ALPHAS));
                        }),
                        tmp_6.create(|dst| {
                            ffi::set_end_2(dst, g.add(OBJECTIVES_ALPHAS));
                        }),
                    );
                }
            }
        }
        {
            let range2: Ptr = g.add(OBJECTIVES_BLADES);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<60>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<60>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                {
                    let blade: Ptr = view::cursor(begin2);
                    {
                        ffi::match_score_anonymous_namespace_remove_blade(graph, blade);
                    }
                }
                view::advance_cursor(begin2, 60);
            }
        }
        {
            let range2_2: Ptr = rows;
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                {
                    let p: Ptr = view::cursor(begin2_2);
                    {
                        if ffi::match_score_anonymous_namespace_present(p) {
                            {
                                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::pv_p_rules_set_roles(
                                    *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                    tmp_7.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c""));
                                    }),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin2_2, 72);
            }
        }
        storage::reset_objectives(g);
        ffi::basic_string_clear(ffi::global_state().add(STATE_OBJECTIVE));
    }
}

// MatchScore::(anonymous namespace)::Marker
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_marker(
    p: Ptr,
    caption: Ptr,
    team: i32,
    radius: f32,
    amount: f32,
    shape: i32,
    follow: i32,
    claimant: i32,
) {
    unsafe {
        let row_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let row = row_storage.create(|dst| {
            ffi::init_value_9(dst, ARRAY_VALUE);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                row,
                tmp.create(|dst| {
                    ffi::init_value_6(dst, *p.wrapping_add(0).cast::<f32>() as f64);
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                row,
                tmp_2.create(|dst| {
                    ffi::init_value_6(dst, *p.wrapping_add(4).cast::<f32>() as f64);
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                row,
                tmp_3.create(|dst| {
                    ffi::init_value_6(dst, *p.wrapping_add(8).cast::<f32>() as f64);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                row,
                tmp_4.create(|dst| {
                    ffi::init_value_3(dst, caption);
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                row,
                tmp_5.create(|dst| {
                    ffi::init_value_4(dst, team);
                }),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                row,
                tmp_6.create(|dst| {
                    ffi::init_value_6(dst, radius as f64);
                }),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                row,
                tmp_7.create(|dst| {
                    ffi::init_value_6(dst, amount as f64);
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                row,
                tmp_8.create(|dst| {
                    ffi::init_value_4(dst, shape);
                }),
            );
        }
        if (follow >= 0i32) || (claimant != 0i32) {
            {
                let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_append(
                    row,
                    tmp_9.create(|dst| {
                        ffi::init_value_4(dst, follow);
                    }),
                );
            }
        }
        if claimant != 0i32 {
            {
                let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_append(
                    row,
                    tmp_10.create(|dst| {
                        ffi::init_value_4(dst, claimant);
                    }),
                );
            }
        }
        ffi::value_append(
            ffi::global_state().add(STATE_GAME).add(OBJECTIVES_MARKERS),
            row,
        );
    }
}

// MatchScore::(anonymous namespace)::InZone
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_in_zone(
    player: Ptr,
    zone: Ptr,
) -> bool {
    unsafe {
        if !(ffi::match_score_competitive_seat_alive(
            *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
        )) {
            return false;
        }
        let pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let pos = pos_storage.create(|dst| {
            copy_bytes(
                (ffi::match_score_anonymous_namespace_actor(
                    *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                ))
                .add(MOVEMENT_OBJECT_POSITION),
                dst,
                12,
            );
        });
        (ffi::std_abs(
            *pos.wrapping_add(4).cast::<f32>() - *zone.add(ZONE_POS).wrapping_add(4).cast::<f32>(),
        ) < 2.8_f32)
            && (ffi::competitive_spawn_horizontal_distance(pos, zone.add(ZONE_POS))
                <= *zone.add(ZONE_RADIUS).cast::<f32>())
    }
}

// MatchScore::(anonymous namespace)::Occupants
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_occupants(
    output: Ptr,
    rows: Ptr,
    zone: Ptr,
) -> Ptr {
    unsafe {
        let groups_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let groups = groups_storage.create(|dst| {
            ffi::init_map(dst);
        });
        {
            let range2: Ptr = rows;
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
                    let p: Ptr = view::cursor(begin2);
                    {
                        if ffi::match_score_anonymous_namespace_present(p)
                            && ffi::match_score_anonymous_namespace_in_zone(p, zone)
                        {
                            {
                                let tmp = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_2(
                                    ffi::map_at_3(
                                        groups,
                                        tmp.put(ffi::match_score_anonymous_namespace_group(p)),
                                    ),
                                    tmp_2.put(*p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 72);
            }
        }
        ffi::init_map_2(output, groups);
        output
    }
}

// MatchScore::(anonymous namespace)::Role
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_role(seat: Ptr, roles: Ptr) {
    unsafe {
        ffi::pv_p_rules_set_roles(*seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(), roles);
    }
}

// MatchScore::(anonymous namespace)::OrderBot
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_order_bot(
    seat: Ptr,
    dest: Ptr,
    rush: bool,
) {
    unsafe {
        if !(*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>())
            || !(ffi::match_score_competitive_seat_alive(
                *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
            ))
        {
            return;
        }
        let a: Ptr = ffi::match_score_anonymous_namespace_actor(
            *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
        );
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            a.is_null()
                || !(ffi::movement_object_as_has_var(
                    a,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"ctf_has_goal"));
                    }),
                ))
        } {
            return;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_as_set_bool_var(
                a,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"ctf_has_goal"));
                }),
                true,
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_as_set_float_var(
                a,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"ctf_goal_x"));
                }),
                *dest.wrapping_add(0).cast::<f32>(),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_as_set_float_var(
                a,
                tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"ctf_goal_y"));
                }),
                *dest.wrapping_add(4).cast::<f32>(),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_as_set_float_var(
                a,
                tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"ctf_goal_z"));
                }),
                *dest.wrapping_add(8).cast::<f32>(),
            );
        }
        if {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_as_has_var(
                a,
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"pvp_prioritize_goal"));
                }),
            )
        } {
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_as_set_bool_var(
                    a,
                    tmp_7.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"pvp_prioritize_goal"));
                    }),
                    rush,
                );
            }
        }
    }
}

// MatchScore::(anonymous namespace)::Hill
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_hill(rows: Ptr, tick: bool) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        let hill: Ptr = view::elements::<32>(g.add(OBJECTIVES_ZONES))
            .get(*g.add(OBJECTIVES_CURRENT).cast::<i32>() as u64);
        let inside_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let inside = inside_storage.create(|dst| {
            ffi::match_score_anonymous_namespace_occupants(dst, rows, hill);
        });
        let control: bool = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::pv_p_rules_rule(tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"scoring"));
            })) == 3i32)
                && !(ffi::online_is_free_for_all(ffi::match_score_anonymous_namespace_net()))
        };
        {
            let range2: Ptr = rows;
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
                    let p: Ptr = view::cursor(begin2);
                    {
                        if !ffi::match_score_anonymous_namespace_present(p) {
                            break 'body_1;
                        }
                        let in_value: bool = ffi::match_score_anonymous_namespace_in_zone(p, hill);
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::match_score_anonymous_namespace_role(
                                p,
                                tmp_2.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        if in_value {
                                            c_text(c"hill")
                                        } else {
                                            c_text(c"")
                                        },
                                    );
                                }),
                            );
                        }
                        if !in_value {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                                ffi::match_score_anonymous_namespace_order_bot(
                                    p,
                                    tmp_3.create(|dst| {
                                        copy_bytes(hill.add(ZONE_POS), dst, 12);
                                    }),
                                );
                            }
                        }
                        if !tick
                            || !(ffi::match_score_competitive_seat_alive(
                                *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
                            ))
                        {
                            break 'body_1;
                        }
                        if !in_value {
                            {
                                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::match_score_anonymous_namespace_add_points(
                                    *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
                                    ffi::match_score_anonymous_namespace_group(p),
                                    ffi::pv_p_rules_rule(tmp_4.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"off_hill"));
                                    })),
                                );
                            }
                        } else {
                            if !control {
                                {
                                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::match_score_anonymous_namespace_add_points(
                                        *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
                                        ffi::match_score_anonymous_namespace_group(p),
                                        (ffi::pv_p_rules_rule(tmp_5.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"hill_points"));
                                        })))
                                        .wrapping_add(
                                            if ffi::map_size(inside) == (1i32 as u64) {
                                                ffi::pv_p_rules_rule(tmp_6.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(c"uncontested"),
                                                    );
                                                }))
                                            } else {
                                                0i32
                                            },
                                        ),
                                    );
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 72);
            }
        }
        if tick && control {
            {
                let range3: Ptr = inside;
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    ffi::map_begin_5(dst, range3);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    ffi::map_end_6(dst, range3);
                });
                while ffi::std_different_7(begin3, end3) {
                    {
                        let pair: Ptr = ffi::rb_tree_iterator_star_3(begin3);
                        {
                            let seats: Ptr = pair.add(PAIR_SECOND_5);
                            let id: i32 = *(view::elements::<4>(seats).get(
                                ({
                                    let place = ffi::map_at_2(
                                        g.add(OBJECTIVES_CONTROL),
                                        pair.add(PAIR_FIRST_4),
                                    );
                                    let previous = *place.cast::<i32>();
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(1i32);
                                    previous
                                } as u64)
                                    .wrapping_rem(view::elements::<4>(seats).len()),
                            ))
                            .cast::<i32>();
                            {
                                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::match_score_anonymous_namespace_add_points(
                                    id,
                                    *pair.add(PAIR_FIRST_4).cast::<i32>(),
                                    (ffi::pv_p_rules_rule(tmp_7.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"hill_points"));
                                    })))
                                    .wrapping_add(
                                        if ffi::map_size(inside) == (1i32 as u64) {
                                            ffi::pv_p_rules_rule(tmp_8.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"uncontested"));
                                            }))
                                        } else {
                                            0i32
                                        },
                                    ),
                                );
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next_3(begin3);
                }
            }
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
            ffi::match_score_anonymous_namespace_marker(
                hill.add(ZONE_POS),
                tmp_9.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        if ffi::map_size(inside) > (1i32 as u64) {
                            c_text(c"Contested")
                        } else {
                            c_text(c"Hill")
                        },
                    );
                }),
                if ffi::map_size(inside) == (1i32 as u64) {
                    *((ffi::rb_tree_iterator_get_3(tmp_10.create(|dst| {
                        ffi::map_begin_5(dst, inside);
                    })))
                    .add(PAIR_FIRST_4))
                    .cast::<i32>()
                } else {
                    0i32
                },
                *hill.add(ZONE_RADIUS).cast::<f32>(),
            );
        }
    }
}

// MatchScore::(anonymous namespace)::Territories
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_territories(
    rows: Ptr,
    dt: f32,
    tick: bool,
) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        let mut locked: i32 = 0i32;
        let mut changed: bool = false;
        let was_claiming: bool = *g.add(OBJECTIVES_PRESSURES).cast::<bool>();
        *g.add(OBJECTIVES_PRESSURES).cast::<bool>() = false;
        let attackers_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let attackers = attackers_storage.create(|dst| {
            ffi::init_set(dst);
        });
        let defenders_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let defenders = defenders_storage.create(|dst| {
            ffi::init_set(dst);
        });
        {
            let range2: Ptr = g.add(OBJECTIVES_ZONES);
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
                    let area: Ptr = view::cursor(begin2);
                    {
                        let inside_storage =
                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                        let inside = inside_storage.create(|dst| {
                            ffi::match_score_anonymous_namespace_occupants(dst, rows, area);
                        });
                        let hold: i32 = {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::pv_p_rules_rule(tmp.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"hold_points"));
                            }))
                        };
                        let control = match ffi::map_size(inside) {
                            0 => objectives::Control::Vacant,
                            1 => {
                                let it = std::pin::pin!(Storage::<8>::new(None));
                                let first = it.create(|dst| ffi::map_begin_5(dst, inside));
                                let team = *ffi::rb_tree_iterator_get_3(first)
                                    .add(PAIR_FIRST_4)
                                    .cast::<i32>();
                                objectives::Control::Team(team)
                            }
                            _ => objectives::Control::Contested,
                        };
                        let event = objectives::territory(
                            &mut *area.cast::<Zone>(),
                            control,
                            dt,
                            objective_rule("capture_time"),
                            objective_rule("lock") != 0,
                            tick,
                            hold,
                        );
                        if (event & objectives::PRESSURE) != 0 {
                            *g.add(OBJECTIVES_PRESSURES).cast::<bool>() = true;
                        }
                        if (event & objectives::CAPTURE) != 0 {
                            changed = true;
                            if !(hold != 0i32) {
                                {
                                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::match_score_anonymous_namespace_add_points(
                                        *(view::elements::<4>(
                                            (ffi::rb_tree_iterator_get_3(tmp_5.create(|dst| {
                                                ffi::map_begin_5(dst, inside);
                                            })))
                                            .add(PAIR_SECOND_5),
                                        )
                                        .first)
                                            .cast::<i32>(),
                                        *area.add(ZONE_OWNER).cast::<i32>(),
                                        1i32,
                                    );
                                }
                            }
                        }
                        if *area.add(ZONE_LOCKED).cast::<bool>() {
                            locked = locked.wrapping_add(1i32);
                        }
                        {
                            let range3: Ptr = inside;
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                ffi::map_begin_5(dst, range3);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                ffi::map_end_6(dst, range3);
                            });
                            while ffi::std_different_7(begin3, end3) {
                                {
                                    let team: Ptr = ffi::rb_tree_iterator_star_3(begin3);
                                    {
                                        let tag: Ptr = if *area.add(ZONE_OWNER).cast::<i32>()
                                            == *team.add(PAIR_FIRST_4).cast::<i32>()
                                        {
                                            defenders
                                        } else {
                                            attackers
                                        };
                                        {
                                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                                            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                                            ffi::set_insert_3(
                                                tag,
                                                tmp_6.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<4>(
                                                            team.add(PAIR_SECOND_5),
                                                        )
                                                        .first,
                                                    );
                                                }),
                                                tmp_7.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<4>(
                                                            team.add(PAIR_SECOND_5),
                                                        )
                                                        .last,
                                                    );
                                                }),
                                            );
                                        }
                                    }
                                }
                                ffi::rb_tree_iterator_next_3(begin3);
                            }
                        }
                        if (event & objectives::HOLD) != 0 {
                            {
                                let place = ffi::map_at_2(
                                    ffi::global_state().add(STATE_ROUND_POINTS),
                                    area.add(ZONE_OWNER),
                                );
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(hold);
                            };
                            changed = true;
                        }
                        // The claimant and current owner differ during a takeover. Keep both
                        // on the wire so the HUD can show who is advancing and who still scores.
                        {
                            let tmp_8 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::match_score_anonymous_namespace_marker_2(
                                area.add(ZONE_POS),
                                tmp_8.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        if *area.add(ZONE_LOCKED).cast::<bool>() {
                                            c_text(c"Secured")
                                        } else {
                                            if ffi::map_size(inside) > (1i32 as u64) {
                                                c_text(c"Contested")
                                            } else {
                                                if *area.add(ZONE_PROGRESS).cast::<f32>()
                                                    > (0i32 as f32)
                                                {
                                                    c_text(c"Capturing")
                                                } else {
                                                    c_text(c"Territory")
                                                }
                                            }
                                        },
                                    );
                                }),
                                *area.add(ZONE_OWNER).cast::<i32>(),
                                *area.add(ZONE_RADIUS).cast::<f32>(),
                                *area.add(ZONE_PROGRESS).cast::<f32>(),
                                0i32,
                                1i32.wrapping_neg(),
                                if *area.add(ZONE_PROGRESS).cast::<f32>() > (0i32 as f32) {
                                    *area.add(ZONE_CLAIMANT).cast::<i32>()
                                } else {
                                    0i32
                                },
                            );
                        }
                    }
                }
                view::advance_cursor(begin2, 32);
            }
        }
        // Replicate short claims at the objective update rate, including cancellation.
        if (changed || *g.add(OBJECTIVES_PRESSURES).cast::<bool>()) || was_claiming {
            *ffi::global_state().add(STATE_SCORE_CHANGED).cast::<bool>() = true;
        }
        if locked == (view::elements::<32>(g.add(OBJECTIVES_ZONES)).len() as i32) {
            ffi::match_score_anonymous_namespace_finish(ffi::match_score_anonymous_namespace_best(
                ffi::global_state().add(STATE_ROUND_POINTS),
            ));
        }
        {
            let range2_2: Ptr = rows;
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                'body_3: {
                    let p: Ptr = view::cursor(begin2_2);
                    {
                        if ffi::match_score_anonymous_namespace_present(p) {
                            if {
                                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::pv_p_rules_rule(tmp_9.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"asymmetric"));
                                })) != 0i32
                            } {
                                {
                                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::match_score_anonymous_namespace_role(
                                        p,
                                        tmp_10.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                if ffi::match_score_anonymous_namespace_group(p)
                                                    == *g.add(OBJECTIVES_DEFENDER).cast::<i32>()
                                                {
                                                    c_text(c"defender")
                                                } else {
                                                    c_text(c"attacker")
                                                },
                                            );
                                        }),
                                    );
                                }
                            } else {
                                {
                                    let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_12 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::match_score_anonymous_namespace_role(
                                        p,
                                        tmp_13.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                if ffi::set_count(
                                                    defenders,
                                                    tmp_11.put(
                                                        *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                                            as i32,
                                                    ),
                                                ) != 0u64
                                                {
                                                    c_text(c"defender")
                                                } else {
                                                    if ffi::set_count(
                                                        attackers,
                                                        tmp_12.put(
                                                            *p.add(PLAYER_STATE_PLAYER_ID)
                                                                .cast::<u32>()
                                                                as i32,
                                                        ),
                                                    ) != 0u64
                                                    {
                                                        c_text(c"attacker")
                                                    } else {
                                                        c_text(c"")
                                                    }
                                                },
                                            );
                                        }),
                                    );
                                }
                            }
                            if !(*p.add(PLAYER_STATE_IS_BOT).cast::<bool>()) {
                                break 'body_3;
                            }
                            let goal = objectives::zone_goal(
                                view::elements::<32>(g.add(OBJECTIVES_ZONES)).read_slice::<Zone>(),
                                ffi::match_score_anonymous_namespace_group(p),
                                &*ffi::match_score_anonymous_namespace_actor(
                                    *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                )
                                .add(MOVEMENT_OBJECT_POSITION)
                                .cast(),
                            );
                            if goal >= 0i32 {
                                {
                                    let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::match_score_anonymous_namespace_order_bot(
                                        p,
                                        tmp_14.create(|dst| {
                                            copy_bytes(
                                                (view::elements::<32>(g.add(OBJECTIVES_ZONES))
                                                    .get(goal as u64))
                                                .add(ZONE_POS),
                                                dst,
                                                12,
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin2_2, 72);
            }
        }
    }
}

// MatchScore::(anonymous namespace)::Infection
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_infection(rows: Ptr, teams: Ptr) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        let symmetric: bool = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::pv_p_rules_rule(tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"symmetric"));
            })) != 0i32
        };
        {
            let range2: Ptr = teams;
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin_4(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end_5(dst, range2);
            });
            while ffi::std_different_5(begin2, end2) {
                {
                    let team: Ptr = ffi::rb_tree_const_iterator_star_2(begin2);
                    {
                        let zombie: bool =
                            !symmetric && (*team.add(PAIR_FIRST_4).cast::<i32>() == 2i32);
                        let last: bool = (view::elements::<4>(team.add(PAIR_SECOND_5)).len()
                            == (1i32 as u64))
                            && (symmetric || !zombie);
                        {
                            let range3: Ptr = team.add(PAIR_SECOND_5);
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3).first);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3).last);
                            });
                            while view::cursor(begin3) != view::cursor(end3) {
                                {
                                    let mut seat: i32 = *view::cursor(begin3).cast::<i32>();
                                    {
                                        let p: Ptr =
                                            ffi::match_score_anonymous_namespace_seat(rows, seat);
                                        let role_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let role = role_storage.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                if zombie {
                                                    if ffi::set_count(
                                                        g.add(OBJECTIVES_ALPHAS),
                                                        (&raw mut seat).cast::<u8>(),
                                                    ) != 0u64
                                                    {
                                                        c_text(c"zombie,alpha")
                                                    } else {
                                                        c_text(c"zombie")
                                                    }
                                                } else {
                                                    c_text(c"")
                                                },
                                            );
                                        });
                                        if last {
                                            ffi::basic_string_add_assign(
                                                role,
                                                if view::characters(role).is_empty() {
                                                    c_text(c"last")
                                                } else {
                                                    c_text(c",last")
                                                },
                                            );
                                            if {
                                                let tmp_2 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                (ffi::map_size(teams) > (1i32 as u64))
                                                    && *((tmp_2.create(|dst| {
                                                        ffi::set_insert_2(
                                                            dst,
                                                            g.add(OBJECTIVES_LAST_BONUS),
                                                            (&raw mut seat).cast::<u8>(),
                                                        );
                                                    }))
                                                    .add(PAIR_SECOND_7))
                                                    .cast::<bool>()
                                            } {
                                                {
                                                    let tmp_3 = std::pin::pin!(Storage::<32>::new(
                                                        Some(ffi::drop_basic_string,)
                                                    ));
                                                    ffi::match_score_anonymous_namespace_add_points(
                                                        seat,
                                                        *team.add(PAIR_FIRST_4).cast::<i32>(),
                                                        ffi::pv_p_rules_rule(tmp_3.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                c_text(c"last_bonus"),
                                                            );
                                                        })),
                                                    );
                                                }
                                            }
                                        }
                                        ffi::match_score_anonymous_namespace_role(p, role);
                                    }
                                }
                                view::advance_cursor(begin3, 4);
                            }
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next_2(begin2);
            }
        }
        if {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((ffi::map_size(teams) == (1i32 as u64))
                && (view::elements::<4>(
                    (ffi::rb_tree_const_iterator_get(tmp_4.create(|dst| {
                        ffi::map_begin_4(dst, teams);
                    })))
                    .add(PAIR_SECOND_5),
                )
                .len()
                    > (1i32 as u64)))
                && ((ffi::pv_p_rules_rule(tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"conversion_win"));
                })) != 0i32)
                    || !symmetric)
        } {
            {
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                ffi::match_score_anonymous_namespace_finish(
                    *((ffi::rb_tree_const_iterator_get(tmp_6.create(|dst| {
                        ffi::map_begin_4(dst, teams);
                    })))
                    .add(PAIR_FIRST_4))
                    .cast::<i32>(),
                );
            }
        }
    }
}

// MatchScore::(anonymous namespace)::Juggernaut
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_juggernaut(rows: Ptr, now: f32) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        if (*g.add(OBJECTIVES_JUG_PENDING).cast::<i32>() >= 0i32)
            && (now >= *g.add(OBJECTIVES_NEXT_JUG).cast::<f32>())
        {
            *g.add(OBJECTIVES_JUG).cast::<i32>() = *g.add(OBJECTIVES_JUG_PENDING).cast::<i32>();
            *g.add(OBJECTIVES_JUG_PENDING).cast::<i32>() = 1i32.wrapping_neg();
            if {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::pv_p_rules_rule(tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"move_time"));
                })) == 2i32.wrapping_neg()
            } {
                ffi::match_score_anonymous_namespace_move_zone();
            }
        }
        if (*g.add(OBJECTIVES_JUG).cast::<i32>() >= 0i32)
            && (ffi::match_score_anonymous_namespace_seat(
                rows,
                *g.add(OBJECTIVES_JUG).cast::<i32>(),
            ))
            .is_null()
        {
            let choices_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let choices = choices_storage.create(|dst| {
                ffi::init_vector_4(dst);
            });
            {
                let range3: Ptr = rows;
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3).first);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3).last);
                });
                while view::cursor(begin3) != view::cursor(end3) {
                    {
                        let p: Ptr = view::cursor(begin3);
                        {
                            if ffi::match_score_anonymous_namespace_present(p) {
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_2(
                                        choices,
                                        tmp_2.put(
                                            *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32
                                        ),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin3, 72);
                }
            }
            {
                *g.add(OBJECTIVES_JUG).cast::<i32>() = pick(choices, -1);
            }
        }
        let jug: Ptr =
            ffi::match_score_anonymous_namespace_seat(rows, *g.add(OBJECTIVES_JUG).cast::<i32>());
        let goals: bool = {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::pv_p_rules_rule(tmp_4.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"goals"));
            })) != 0i32)
                && !(view::elements::<32>(g.add(OBJECTIVES_ZONES)).is_empty())
        };
        if goals {
            let zone: Ptr = view::elements::<32>(g.add(OBJECTIVES_ZONES))
                .get(*g.add(OBJECTIVES_CURRENT).cast::<i32>() as u64);
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::match_score_anonymous_namespace_marker(
                    zone.add(ZONE_POS),
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Destination"));
                    }),
                    0i32,
                    *zone.add(ZONE_RADIUS).cast::<f32>(),
                );
            }
            let at: bool =
                !jug.is_null() && ffi::match_score_anonymous_namespace_in_zone(jug, zone);
            if at && !(*g.add(OBJECTIVES_ENTERED).cast::<bool>()) {
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::match_score_anonymous_namespace_add_points(
                        *g.add(OBJECTIVES_JUG).cast::<i32>(),
                        ffi::match_score_anonymous_namespace_group(jug),
                        ffi::pv_p_rules_rule(tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"arrival"));
                        })),
                    );
                }
                if {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::pv_p_rules_rule(tmp_7.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"move_time"));
                    })) == 1i32.wrapping_neg()
                } {
                    ffi::match_score_anonymous_namespace_move_zone();
                }
            }
            *g.add(OBJECTIVES_ENTERED).cast::<bool>() = at;
        }
        if !jug.is_null()
            && ffi::match_score_competitive_seat_alive(*g.add(OBJECTIVES_JUG).cast::<i32>())
        {
            {
                let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::match_score_anonymous_namespace_marker_3(
                    tmp_9.create(|dst| {
                        view::Components::<3>::load(
                            (ffi::match_score_anonymous_namespace_actor(
                                *jug.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            ))
                            .add(MOVEMENT_OBJECT_POSITION),
                        )
                        .add(view::Components::<3>::load(tmp_8.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), 1_f32, (0i32 as f32)]))
                                .store(dst);
                        })))
                        .store(dst);
                    }),
                    tmp_11.create(|dst| {
                        ffi::pv_p_rules_title(
                            dst,
                            tmp_10.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"juggernaut"));
                            }),
                        );
                    }),
                    *g.add(OBJECTIVES_JUG).cast::<i32>(),
                    0i32 as f32,
                    0i32 as f32,
                    0i32,
                    *g.add(OBJECTIVES_JUG).cast::<i32>(),
                );
            }
        }
        {
            let range2: Ptr = rows;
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
                    let p_2: Ptr = view::cursor(begin2);
                    {
                        if ffi::match_score_anonymous_namespace_present(p_2) {
                            let special: bool = *g.add(OBJECTIVES_JUG).cast::<i32>()
                                == (*p_2.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32);
                            {
                                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::match_score_anonymous_namespace_role(
                                    p_2,
                                    tmp_12.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            if special {
                                                c_text(c"juggernaut")
                                            } else {
                                                c_text(c"")
                                            },
                                        );
                                    }),
                                );
                            }
                            if !special && !jug.is_null() {
                                {
                                    let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::match_score_anonymous_namespace_order_bot(
                                        p_2,
                                        tmp_13.create(|dst| {
                                            copy_bytes(
                                                (ffi::match_score_anonymous_namespace_actor(
                                                    *jug.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                                ))
                                                .add(MOVEMENT_OBJECT_POSITION),
                                                dst,
                                                12,
                                            );
                                        }),
                                    );
                                }
                            }
                            if special && goals {
                                {
                                    let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::match_score_anonymous_namespace_order_bot(
                                        p_2,
                                        tmp_14.create(|dst| {
                                            copy_bytes(
                                                (view::elements::<32>(g.add(OBJECTIVES_ZONES))
                                                    .get(*g.add(OBJECTIVES_CURRENT).cast::<i32>()
                                                        as u64))
                                                .add(ZONE_POS),
                                                dst,
                                                12,
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 72);
            }
        }
    }
}

// MatchScore::(anonymous namespace)::Vip
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_vip(rows: Ptr, teams: Ptr) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        let goals: bool = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::pv_p_rules_rule(tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"goals"));
            })) != 0i32)
                && !(view::elements::<32>(g.add(OBJECTIVES_ZONES)).is_empty())
        };
        if goals {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::match_score_anonymous_namespace_marker(
                    (view::elements::<32>(g.add(OBJECTIVES_ZONES))
                        .get(*g.add(OBJECTIVES_CURRENT).cast::<i32>() as u64))
                    .add(ZONE_POS),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Destination"));
                    }),
                    0i32,
                    *((view::elements::<32>(g.add(OBJECTIVES_ZONES))
                        .get(*g.add(OBJECTIVES_CURRENT).cast::<i32>() as u64))
                    .add(ZONE_RADIUS))
                    .cast::<f32>(),
                );
            }
        }
        let arrived_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let arrived = arrived_storage.create(|dst| {
            ffi::init_set(dst);
        });
        let mut advance: bool = false;
        {
            let range2: Ptr = teams;
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin_4(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end_5(dst, range2);
            });
            while ffi::std_different_5(begin2, end2) {
                'body_1: {
                    let team: Ptr = ffi::rb_tree_const_iterator_star_2(begin2);
                    {
                        if {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (ffi::pv_p_rules_rule(tmp_3.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"asymmetric"));
                            })) != 0i32)
                                && (*team.add(PAIR_FIRST_4).cast::<i32>()
                                    != *g.add(OBJECTIVES_DEFENDER).cast::<i32>())
                        } {
                            break 'body_1;
                        }
                        let ids: Ptr = team.add(PAIR_SECOND_5);
                        if (ffi::map_count(g.add(OBJECTIVES_VIP_WAIT), team.add(PAIR_FIRST_4))
                            != 0u64)
                            && (view::elements::<4>(ids).len() > (1i32 as u64))
                        {
                            break 'body_1;
                        }
                        if {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            !(ffi::map_count(g.add(OBJECTIVES_VIP), team.add(PAIR_FIRST_4)) != 0u64)
                                || (view::cursor(tmp_6.create(|dst| {
                                    ffi::std_find(
                                        dst,
                                        tmp_4.create(|dst| {
                                            view::set_pointer(dst, view::elements::<4>(ids).first);
                                        }),
                                        tmp_5.create(|dst| {
                                            view::set_pointer(dst, view::elements::<4>(ids).last);
                                        }),
                                        ffi::map_at_2(
                                            g.add(OBJECTIVES_VIP),
                                            team.add(PAIR_FIRST_4),
                                        ),
                                    );
                                })) == view::cursor(tmp_7.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(ids).last);
                                })))
                        } {
                            {
                                *(ffi::map_at_2(g.add(OBJECTIVES_VIP), team.add(PAIR_FIRST_4)))
                                    .cast::<i32>() = pick(ids, -1);
                            }
                        }
                        let vip: Ptr = ffi::match_score_anonymous_namespace_seat(
                            rows,
                            *(ffi::map_at_2(g.add(OBJECTIVES_VIP), team.add(PAIR_FIRST_4)))
                                .cast::<i32>(),
                        );
                        if vip.is_null()
                            || !(ffi::match_score_competitive_seat_alive(
                                *vip.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
                            ))
                        {
                            break 'body_1;
                        }
                        {
                            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::match_score_anonymous_namespace_marker_3(
                                tmp_10.create(|dst| {
                                    view::Components::<3>::load(
                                        (ffi::match_score_anonymous_namespace_actor(
                                            *vip.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                        ))
                                        .add(MOVEMENT_OBJECT_POSITION),
                                    )
                                    .add(view::Components::<3>::load(tmp_9.create(|dst| {
                                        (view::Components::<3>([
                                            (0i32 as f32),
                                            1_f32,
                                            (0i32 as f32),
                                        ]))
                                        .store(dst);
                                    })))
                                    .store(dst);
                                }),
                                tmp_11.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"VIP"));
                                }),
                                *team.add(PAIR_FIRST_4).cast::<i32>(),
                                0i32 as f32,
                                0i32 as f32,
                                0i32,
                                *vip.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
                            );
                        }
                        if goals
                            && ffi::match_score_anonymous_namespace_in_zone(
                                vip,
                                view::elements::<32>(g.add(OBJECTIVES_ZONES))
                                    .get(*g.add(OBJECTIVES_CURRENT).cast::<i32>() as u64),
                            )
                        {
                            if {
                                let tmp_12 = std::pin::pin!(Storage::<4>::new(None));
                                !(ffi::set_count(
                                    g.add(OBJECTIVES_VIP_AT_GOAL),
                                    tmp_12
                                        .put(*vip.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32),
                                ) != 0u64)
                            } {
                                {
                                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::match_score_anonymous_namespace_add_points(
                                        *vip.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
                                        *team.add(PAIR_FIRST_4).cast::<i32>(),
                                        ffi::pv_p_rules_rule(tmp_13.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"arrival"));
                                        })),
                                    );
                                }
                                advance = true;
                            }
                            {
                                let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_15 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_15.create(|dst| {
                                    ffi::set_insert(
                                        dst,
                                        arrived,
                                        tmp_14
                                            .put(*vip.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                                as i32),
                                    );
                                });
                            }
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next_2(begin2);
            }
        }
        ffi::set_swap(g.add(OBJECTIVES_VIP_AT_GOAL), arrived);
        if {
            let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (advance
                && (ffi::pv_p_rules_rule(tmp_16.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"move_time"));
                })) == 1i32.wrapping_neg()))
                && (view::elements::<32>(g.add(OBJECTIVES_ZONES)).len() > (1i32 as u64))
        } {
            ffi::match_score_anonymous_namespace_move_zone();
        }
        {
            let range2_2: Ptr = rows;
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                {
                    let p: Ptr = view::cursor(begin2_2);
                    {
                        if ffi::match_score_anonymous_namespace_present(p) {
                            let mut team_2: i32 = ffi::match_score_anonymous_namespace_group(p);
                            let own: bool = (ffi::map_count(
                                g.add(OBJECTIVES_VIP),
                                (&raw mut team_2).cast::<u8>(),
                            ) != 0u64)
                                && (*(ffi::map_at_2(
                                    g.add(OBJECTIVES_VIP),
                                    (&raw mut team_2).cast::<u8>(),
                                ))
                                .cast::<i32>()
                                    == (*p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32));
                            let protect: bool = ffi::map_count(
                                g.add(OBJECTIVES_VIP),
                                (&raw mut team_2).cast::<u8>(),
                            ) != 0u64;
                            let vip_2: Ptr = if protect {
                                ffi::match_score_anonymous_namespace_seat(
                                    rows,
                                    *(ffi::map_at_2(
                                        g.add(OBJECTIVES_VIP),
                                        (&raw mut team_2).cast::<u8>(),
                                    ))
                                    .cast::<i32>(),
                                )
                            } else {
                                NULL
                            };
                            let roles_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let roles = roles_storage.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    if protect {
                                        c_text(c"vip_team")
                                    } else {
                                        c_text(c"")
                                    },
                                );
                            });
                            if own {
                                ffi::basic_string_add_assign(roles, c_text(c",vip"));
                            } else {
                                if {
                                    let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ((!vip_2.is_null()
                                        && ffi::match_score_competitive_seat_alive(
                                            *vip_2.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
                                        ))
                                        && (ffi::pv_p_rules_rule(tmp_17.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"influence"));
                                        })) > 0i32))
                                        && (ffi::distance(
                                            (ffi::match_score_anonymous_namespace_actor(
                                                *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                            ))
                                            .add(MOVEMENT_OBJECT_POSITION),
                                            (ffi::match_score_anonymous_namespace_actor(
                                                *vip_2.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                            ))
                                            .add(MOVEMENT_OBJECT_POSITION),
                                        ) <= (ffi::pv_p_rules_rule(tmp_18.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"influence"));
                                        }))
                                            as f32))
                                } {
                                    ffi::basic_string_add_assign(roles, c_text(c",proximity"));
                                }
                            }
                            ffi::match_score_anonymous_namespace_role(p, roles);
                            if own && goals {
                                {
                                    let tmp_19 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::match_score_anonymous_namespace_order_bot(
                                        p,
                                        tmp_19.create(|dst| {
                                            copy_bytes(
                                                (view::elements::<32>(g.add(OBJECTIVES_ZONES))
                                                    .get(*g.add(OBJECTIVES_CURRENT).cast::<i32>()
                                                        as u64))
                                                .add(ZONE_POS),
                                                dst,
                                                12,
                                            );
                                        }),
                                    );
                                }
                            } else {
                                if {
                                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    (!own && !vip_2.is_null())
                                        && (((*p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>())
                                            .wrapping_rem(2i32 as u32)
                                            != 0u32)
                                            || (ffi::pv_p_rules_rule(tmp_20.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"asymmetric"));
                                            })) != 0i32))
                                } {
                                    {
                                        let tmp_21 = std::pin::pin!(Storage::<12>::new(None));
                                        ffi::match_score_anonymous_namespace_order_bot(
                                            p,
                                            tmp_21.create(|dst| {
                                                copy_bytes(
                                                    (ffi::match_score_anonymous_namespace_actor(
                                                        *vip_2
                                                            .add(PLAYER_STATE_OBJECT_ID)
                                                            .cast::<i32>(),
                                                    ))
                                                    .add(MOVEMENT_OBJECT_POSITION),
                                                    dst,
                                                    12,
                                                );
                                            }),
                                        );
                                    }
                                } else {
                                    {
                                        let range6: Ptr = g.add(OBJECTIVES_VIP);
                                        let begin6_storage =
                                            std::pin::pin!(Storage::<8>::new(None));
                                        let begin6 = begin6_storage.create(|dst| {
                                            ffi::map_begin(dst, range6);
                                        });
                                        let end6_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let end6 = end6_storage.create(|dst| {
                                            ffi::map_end(dst, range6);
                                        });
                                        'cycle_3: while ffi::std_different_2(begin6, end6) {
                                            {
                                                let rival: Ptr = ffi::rb_tree_iterator_star(begin6);
                                                {
                                                    let target: Ptr =
                                                        ffi::match_score_anonymous_namespace_seat(
                                                            rows,
                                                            *rival.add(PAIR_SECOND_2).cast::<i32>(),
                                                        );
                                                    if (*rival.add(PAIR_FIRST_2).cast::<i32>()
                                                        != team_2)
                                                        && !target.is_null()
                                                    {
                                                        {
                                                            let tmp_22 =
                                                                std::pin::pin!(Storage::<12>::new(
                                                                    None
                                                                ));
                                                            ffi::match_score_anonymous_namespace_order_bot(
                                                                p,
                                                                 tmp_22.create(|dst|{
                                                                    copy_bytes(
                                                                        (ffi::match_score_anonymous_namespace_actor(
                                                                            *target.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
                                                                        )).add(MOVEMENT_OBJECT_POSITION),
                                                                         dst,
                                                                         12
                                                                    );
                                                                })
                                                            );
                                                        }
                                                        break 'cycle_3;
                                                    }
                                                }
                                            }
                                            ffi::rb_tree_iterator_next(begin6);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin2_2, 72);
            }
        }
    }
}

// MatchScore::(anonymous namespace)::AdvanceBlade

// Pickup and drop use the game's normal item ownership protocol. Only the
// host advances an arm/disarm timer, accepts a carrier or removes the item.
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_advance_blade(
    graph: Ptr,
    b: Ptr,
    rows: Ptr,
    dt: f32,
    tick: bool,
) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        let mut input = Frame {
            dt,
            holder: -1,
            target: -1,
            reset: objective_rule("reset_time"),
            arm: objective_rule("arm_time"),
            fuse: objective_rule("fuse"),
            disarm: objective_rule("disarm_time"),
            carry: ffi::match_score_anonymous_namespace_mode(c_text(c"blade")),
            ..Frame::default()
        };
        if *b.add(BLADE_PLANTED).cast::<bool>() {
            let area: Ptr = view::elements::<32>(g.add(OBJECTIVES_ZONES))
                .get(*b.add(BLADE_TARGET).cast::<i32>() as u64);
            let inside_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
            let inside = inside_storage.create(|dst| {
                ffi::match_score_anonymous_namespace_occupants(dst, rows, area);
            });
            input.defended = (ffi::map_size(inside) == (1i32 as u64))
                && (ffi::map_count_2(inside, area.add(ZONE_OWNER)) != 0u64);
            *g.add(OBJECTIVES_PRESSURES).cast::<bool>() = true;
            let event = objectives::blade(&mut *b.cast::<Blade>(), &input);
            if (event == Event::Disarm) || (event == Event::Detonate) {
                if event == Event::Detonate {
                    ffi::match_score_anonymous_namespace_add_points(
                        *b.add(BLADE_PLANTED_BY).cast::<i32>(),
                        *b.add(BLADE_TEAM).cast::<i32>(),
                        1i32,
                    );
                    {
                        let tmp_5 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_6 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::deque_emplace_back(
                            ffi::global_state().add(STATE_FEED),
                            crate::internal::timer::GAME.wall_time.get(),
                            tmp_6.create(|dst| {
                                ffi::std_add_4(
                                    dst,
                                    tmp_5.create(|dst| {
                                        match_score_anonymous_namespace_group_name(
                                            dst,
                                            *b.add(BLADE_TEAM).cast::<i32>(),
                                        );
                                    }),
                                    c_text(c" detonated the blade"),
                                );
                            }),
                        );
                    }
                    if ffi::deque_size(ffi::global_state().add(STATE_FEED)) > (4i32 as u64) {
                        ffi::deque_pop_front(ffi::global_state().add(STATE_FEED));
                    }
                }
                if {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::pv_p_rules_rule(tmp_7.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"bomb_mode"));
                    })) == 2i32
                } {
                    *b.add(BLADE_TEAM).cast::<i32>() = 0i32;
                }
                {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::match_score_anonymous_namespace_spawn_blade(
                        graph,
                        b,
                        if (event == Event::Detonate)
                            || (ffi::pv_p_rules_rule(tmp_8.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"reset_disarm"));
                            })) != 0i32)
                        {
                            b.add(BLADE_HOME)
                        } else {
                            area.add(ZONE_POS)
                        },
                    );
                }
            } else {
                {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::match_score_anonymous_namespace_marker_4(
                        area.add(ZONE_POS),
                        tmp_10.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"Detonation "),
                                tmp_9.create(|dst| {
                                    ffi::std_to_string_2(
                                        dst,
                                        ffi::std_ceil(*b.add(BLADE_TIMER).cast::<f32>()) as i32,
                                    );
                                }),
                            );
                        }),
                        *b.add(BLADE_TEAM).cast::<i32>(),
                        *area.add(ZONE_RADIUS).cast::<f32>(),
                        if input.defended {
                            *b.add(BLADE_DISARMING).cast::<f32>() / (input.disarm.max(1) as f32)
                        } else {
                            *b.add(BLADE_TIMER).cast::<f32>() / (input.fuse.max(1) as f32)
                        },
                        2i32,
                    );
                }
            }
            return;
        }
        let item: Ptr =
            ffi::match_score_anonymous_namespace_blade_item(graph, *b.add(BLADE_ID).cast::<i32>());
        if item.is_null() {
            ffi::match_score_anonymous_namespace_spawn_blade(graph, b, b.add(BLADE_HOME));
            return;
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_13.create(|dst| {
                ffi::item_object_get_physics_position(item).store(dst);
            }))
            .store(b.add(BLADE_POS));
        }
        let holder_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let holder = holder_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        if (ffi::match_score_anonymous_namespace_find_seat(
            ffi::item_object_held_by_whom(item),
            holder,
        ) && ffi::match_score_competitive_seat_alive(
            *holder.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
        )) && ((ffi::item_object_state(item) as i32) != (K_SHEATHED as i32))
        {
            view::Components::<3>::load(
                (ffi::match_score_anonymous_namespace_actor(
                    *holder.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                ))
                .add(MOVEMENT_OBJECT_POSITION),
            )
            .store(b.add(BLADE_POS));
            input.holder = *holder.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32;
            input.team = ffi::match_score_anonymous_namespace_group(holder);
            if !(input.carry)
                && (!(*b.add(BLADE_TEAM).cast::<i32>() != 0i32)
                    || (*b.add(BLADE_TEAM).cast::<i32>() == input.team))
            {
                {
                    let mut i: i32 = 0i32;
                    'cycle_1: while i < (view::elements::<32>(g.add(OBJECTIVES_ZONES)).len() as i32)
                    {
                        {
                            if (*((view::elements::<32>(g.add(OBJECTIVES_ZONES)).get(i as u64))
                                .add(ZONE_OWNER))
                            .cast::<i32>()
                                != input.team)
                                && ffi::match_score_anonymous_namespace_in_zone(
                                    holder,
                                    view::elements::<32>(g.add(OBJECTIVES_ZONES)).get(i as u64),
                                )
                            {
                                input.target = i;
                                break 'cycle_1;
                            }
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
            }
        }
        let event_2 = objectives::blade(&mut *b.cast::<Blade>(), &input);
        if event_2 == Event::Reset {
            ffi::match_score_anonymous_namespace_spawn_blade(graph, b, b.add(BLADE_HOME));
        }
        if input.holder < 0i32 {
            {
                let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::match_score_anonymous_namespace_marker_5(
                    tmp_15.create(|dst| {
                        view::Components::<3>::load(b.add(BLADE_POS))
                            .add(view::Components::<3>::load(tmp_14.create(|dst| {
                                (view::Components::<3>([(0i32 as f32), 0.5f32, (0i32 as f32)]))
                                    .store(dst);
                            })))
                            .store(dst);
                    }),
                    tmp_16.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            if input.carry {
                                c_text(c"Heavenly Blade")
                            } else {
                                c_text(c"Take blade")
                            },
                        );
                    }),
                    *b.add(BLADE_TEAM).cast::<i32>(),
                );
            }
            return;
        }
        if event_2 == Event::Reset {
            return;
        }
        if input.carry && tick {
            {
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::match_score_anonymous_namespace_add_points(
                    *b.add(BLADE_CARRIER).cast::<i32>(),
                    input.team,
                    ffi::pv_p_rules_rule(tmp_17.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"carry_points"));
                    })),
                );
            }
        }
        if (event_2 == Event::Arm) || (event_2 == Event::Planted) {
            *g.add(OBJECTIVES_PRESSURES).cast::<bool>() = true;
        }
        if event_2 == Event::Planted {
            view::Components::<3>::load(
                (view::elements::<32>(g.add(OBJECTIVES_ZONES))
                    .get(*b.add(BLADE_TARGET).cast::<i32>() as u64))
                .add(ZONE_POS),
            )
            .store(b.add(BLADE_POS));
            ffi::match_score_anonymous_namespace_remove_blade(graph, b);
            if *b.add(BLADE_TIMER).cast::<f32>() <= (0i32 as f32) {
                ffi::match_score_anonymous_namespace_advance_blade(
                    graph,
                    b,
                    rows,
                    0i32 as f32,
                    false,
                );
            }
            return;
        }
        {
            let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_19 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::match_score_anonymous_namespace_marker_3(
                tmp_19.create(|dst| {
                    view::Components::<3>::load(b.add(BLADE_POS))
                        .add(view::Components::<3>::load(tmp_18.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), 1_f32, (0i32 as f32)]))
                                .store(dst);
                        })))
                        .store(dst);
                }),
                tmp_20.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        if *b.add(BLADE_ARMING).cast::<f32>() > (0i32 as f32) {
                            c_text(c"Arming")
                        } else {
                            c_text(c"Carrier")
                        },
                    );
                }),
                input.team,
                0i32 as f32,
                *b.add(BLADE_ARMING).cast::<f32>() / (input.arm.max(1) as f32),
                0i32,
                *b.add(BLADE_CARRIER).cast::<i32>(),
            );
        }
        {
            let tmp_22 = std::pin::pin!(Storage::<16>::new(None));
            tmp_22.create(|dst| {
                ffi::set_insert_2(dst, g.add(OBJECTIVES_CARRIERS), b.add(BLADE_CARRIER));
            });
        }
    }
}

// MatchScore::(anonymous namespace)::Blades
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_blades(
    graph: Ptr,
    rows: Ptr,
    dt: f32,
    tick: bool,
) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        ffi::set_clear(g.add(OBJECTIVES_CARRIERS));
        *g.add(OBJECTIVES_PRESSURES).cast::<bool>() = false;
        {
            let range2: Ptr = g.add(OBJECTIVES_BLADES);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<60>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<60>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                {
                    let b: Ptr = view::cursor(begin2);
                    {
                        let before: i32 = *b.add(BLADE_CARRIER).cast::<i32>();
                        ffi::match_score_anonymous_namespace_advance_blade(
                            graph, b, rows, dt, tick,
                        );
                        if *b.add(BLADE_CARRIER).cast::<i32>() != before {
                            *ffi::global_state().add(STATE_SCORE_CHANGED).cast::<bool>() = true;
                        }
                    }
                }
                view::advance_cursor(begin2, 60);
            }
        }
        {
            let mut i: i32 = 0i32;
            while i < (view::elements::<32>(g.add(OBJECTIVES_ZONES)).len() as i32) {
                {
                    let planted: bool = {
                        let tmp = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::std_any_of(
                            tmp.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<60>(g.add(OBJECTIVES_BLADES)).first,
                                );
                            }),
                            tmp_2.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<60>(g.add(OBJECTIVES_BLADES)).last,
                                );
                            }),
                            tmp_3.create(|dst| {
                                {
                                    zero_bytes(dst, 4);
                                    *dst.add(0).cast::<i32>() = i;
                                };
                            }),
                        )
                    };
                    {
                        let tmp_4 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::match_score_anonymous_namespace_marker_4(
                            (view::elements::<32>(g.add(OBJECTIVES_ZONES)).get(i as u64))
                                .add(ZONE_POS),
                            tmp_4.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"Pedestal"));
                            }),
                            *((view::elements::<32>(g.add(OBJECTIVES_ZONES)).get(i as u64))
                                .add(ZONE_OWNER))
                            .cast::<i32>(),
                            if planted {
                                0i32 as f32
                            } else {
                                *((view::elements::<32>(g.add(OBJECTIVES_ZONES)).get(i as u64))
                                    .add(ZONE_RADIUS))
                                .cast::<f32>()
                            },
                            0i32 as f32,
                            if planted { 0i32 } else { 1i32 },
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let range2_2: Ptr = ffi::global_state().add(STATE_BASES);
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<20>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<20>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                {
                    let base: Ptr = view::cursor(begin2_2);
                    {
                        if {
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_none_of_2(
                                tmp_5.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<32>(g.add(OBJECTIVES_ZONES)).first,
                                    );
                                }),
                                tmp_6.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<32>(g.add(OBJECTIVES_ZONES)).last,
                                    );
                                }),
                                tmp_7.create(|dst| {
                                    {
                                        zero_bytes(dst, 8);
                                        *dst.add(0).cast::<Ptr>() = base;
                                    };
                                }),
                            )
                        } {
                            {
                                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::match_score_anonymous_namespace_marker_5(
                                    base.add(BASE_POS),
                                    tmp_8.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Base"));
                                    }),
                                    *base.add(BASE_TEAM).cast::<i32>(),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin2_2, 20);
            }
        }
        {
            let range2_3: Ptr = rows;
            let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_3 = begin2_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2_3).first);
            });
            let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_3 = end2_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2_3).last);
            });
            while view::cursor(begin2_3) != view::cursor(end2_3) {
                'body_4: {
                    let p: Ptr = view::cursor(begin2_3);
                    {
                        if ffi::match_score_anonymous_namespace_present(p) {
                            let carried: bool = {
                                let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::set_count(
                                    g.add(OBJECTIVES_CARRIERS),
                                    tmp_9.put(*p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32),
                                ) != 0u64
                            };
                            {
                                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::match_score_anonymous_namespace_role(
                                    p,
                                    tmp_10.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            if carried {
                                                c_text(c"carrier")
                                            } else {
                                                c_text(c"")
                                            },
                                        );
                                    }),
                                );
                            }
                            if !(*p.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                || !(ffi::match_score_competitive_seat_alive(
                                    *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
                                ))
                            {
                                break 'body_4;
                            }
                            let team: i32 = ffi::match_score_anonymous_namespace_group(p);
                            if carried {
                                {
                                    let range5: Ptr = g.add(OBJECTIVES_ZONES);
                                    let begin5_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin5 = begin5_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<32>(range5).first);
                                    });
                                    let end5_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end5 = end5_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<32>(range5).last);
                                    });
                                    'cycle_5: while view::cursor(begin5) != view::cursor(end5) {
                                        {
                                            let zone: Ptr = view::cursor(begin5);
                                            {
                                                if *zone.add(ZONE_OWNER).cast::<i32>() != team {
                                                    {
                                                        let tmp_11 = std::pin::pin!(
                                                            Storage::<12>::new(None)
                                                        );
                                                        ffi::match_score_anonymous_namespace_order_bot_2(
                                                            p,
                                                             tmp_11.create(|dst|{copy_bytes(zone.add(ZONE_POS), dst, 12);}),
                                                             true
                                                        );
                                                    }
                                                    break 'cycle_5;
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin5, 32);
                                    }
                                }
                                break 'body_4;
                            }
                            let mut best: f32 = 1E12_f32;
                            let mut selected: Ptr = NULL;
                            {
                                let range4: Ptr = g.add(OBJECTIVES_BLADES);
                                let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4 = begin4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<60>(range4).first);
                                });
                                let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4 = end4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<60>(range4).last);
                                });
                                while view::cursor(begin4) != view::cursor(end4) {
                                    {
                                        let b_2: Ptr = view::cursor(begin4);
                                        {
                                            let mut cost: f32 = view::Components::<3>::load(
                                                (ffi::match_score_anonymous_namespace_actor(
                                                    *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                                ))
                                                .add(MOVEMENT_OBJECT_POSITION),
                                            )
                                            .sub(view::Components::<3>::load(b_2.add(BLADE_POS)))
                                            .length_squared();
                                            if *b_2.add(BLADE_PLANTED).cast::<bool>() {
                                                cost = cost - 5000_f32;
                                            } else {
                                                if ((*b_2.add(BLADE_TEAM).cast::<i32>() != 0i32)
                                                    && (*b_2.add(BLADE_TEAM).cast::<i32>() != team))
                                                    && (*b_2.add(BLADE_CARRIER).cast::<i32>()
                                                        < 0i32)
                                                {
                                                    cost = cost + 5000_f32;
                                                }
                                            }
                                            if cost < best {
                                                best = cost;
                                                selected = b_2;
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin4, 60);
                                }
                            }
                            if !selected.is_null() {
                                {
                                    let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::match_score_anonymous_namespace_order_bot_2(
                                        p,
                                        tmp_12.create(|dst| {
                                            copy_bytes(selected.add(BLADE_POS), dst, 12);
                                        }),
                                        *selected.add(BLADE_PLANTED).cast::<bool>()
                                            && (*selected.add(BLADE_TEAM).cast::<i32>() != team),
                                    );
                                }
                                let item: Ptr = ffi::match_score_anonymous_namespace_blade_item(
                                    graph,
                                    *selected.add(BLADE_ID).cast::<i32>(),
                                );
                                let actor: Ptr = ffi::match_score_anonymous_namespace_actor(
                                    *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                );
                                if {
                                    let tmp_13 = std::pin::pin!(Storage::<32>::new(None));
                                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    (((((((!item.is_null()
                                        && (*selected.add(BLADE_CARRIER).cast::<i32>()
                                            < 0i32))
                                        && !ffi::item_object_is_held(item))
                                        && !ffi::item_object_is_in_flight(item))
                                        && (!(*selected.add(BLADE_TEAM).cast::<i32>() != 0i32)
                                            || (*selected.add(BLADE_TEAM).cast::<i32>()
                                                == team)))
                                        && (view::Components::<3>::load(
                                            actor.add(MOVEMENT_OBJECT_POSITION),
                                        )
                                        .sub(view::Components::<3>::load(selected.add(BLADE_POS)))
                                        .length_squared()
                                            < 2.25f32))
                                        && (ffi::weapon_inventory_free_hands(tmp_13.create(
                                            |dst| {
                                                ffi::init_weapon_inventory(dst, graph, actor);
                                            },
                                        )) == 2i32))
                                        && ffi::movement_object_has_function(
                                            actor,
                                            tmp_14.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"void AttachWeapon(int)"),
                                                );
                                            }),
                                        ))
                                        && (ffi::bullet_world_check_ray_collision_2(
                                            *graph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(),
                                            actor.add(MOVEMENT_OBJECT_POSITION),
                                            selected.add(BLADE_POS),
                                        ))
                                        .is_null()
                                } {
                                    {
                                        let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::movement_object_execute(
                                            actor,
                                            tmp_17.create(|dst| {
                                                ffi::std_add_4(
                                                    dst,
                                                    tmp_16.create(|dst| {
                                                        ffi::std_add(
                                                            dst,
                                                            c_text(c"AttachWeapon("),
                                                            tmp_15.create(|dst| {
                                                                ffi::std_to_string_2(
                                                                    dst,
                                                                    *selected
                                                                        .add(BLADE_ID)
                                                                        .cast::<i32>(),
                                                                );
                                                            }),
                                                        );
                                                    }),
                                                    c_text(c");"),
                                                );
                                            }),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin2_3, 72);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_blades_callback(
    environment: Ptr,
    b: Ptr,
) -> bool {
    unsafe {
        let i = environment.add(0);
        {
            *b.add(BLADE_PLANTED).cast::<bool>()
                && (*b.add(BLADE_TARGET).cast::<i32>() == *i.cast::<i32>())
        }
    }
}
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_blades_callback_2(
    environment: Ptr,
    z: Ptr,
) -> bool {
    unsafe {
        let base = *environment.add(0).cast::<Ptr>();
        *z.add(ZONE_OWNER).cast::<i32>() == *base.add(BASE_TEAM).cast::<i32>()
    }
}

// MatchScore::(anonymous namespace)::UpdateObjectives
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_update_objectives(
    graph: Ptr,
    rows: Ptr,
    now: f32,
) {
    unsafe {
        let g: Ptr = ffi::global_state().add(STATE_GAME);
        let teams_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let teams = teams_storage.create(|dst| {
            ffi::match_score_anonymous_namespace_teams(dst, rows);
        });
        let mut dt: f32 = 0.0f32;
        let tick = objectives::match_tick(
            now,
            &mut *g.add(OBJECTIVES_LAST).cast(),
            &mut *g.add(OBJECTIVES_TICK).cast(),
            &mut dt,
        );
        // Orders expire if a bot changes roles (for example, after planting).
        // Without this a former carrier keeps sprinting to its previous target.
        if !(ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())) {
            {
                let range3: Ptr = rows;
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3).first);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3).last);
                });
                while view::cursor(begin3) != view::cursor(end3) {
                    {
                        let p: Ptr = view::cursor(begin3);
                        {
                            if *p.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                                && ffi::match_score_anonymous_namespace_present(p)
                            {
                                let bot: Ptr = ffi::match_score_anonymous_namespace_actor(
                                    *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                );
                                if {
                                    let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_has_var(
                                        bot,
                                        tmp.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"ctf_has_goal"));
                                        }),
                                    )
                                } {
                                    {
                                        let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::movement_object_as_set_bool_var(
                                            bot,
                                            tmp_2.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"ctf_has_goal"),
                                                );
                                            }),
                                            false,
                                        );
                                    }
                                }
                                if {
                                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_has_var(
                                        bot,
                                        tmp_3.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"pvp_prioritize_goal"),
                                            );
                                        }),
                                    )
                                } {
                                    {
                                        let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::movement_object_as_set_bool_var(
                                            bot,
                                            tmp_4.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"pvp_prioritize_goal"),
                                                );
                                            }),
                                            false,
                                        );
                                    }
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin3, 72);
                }
            }
        }
        if {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *g.add(OBJECTIVES_MOVING).cast::<bool>()
                || ((ffi::pv_p_rules_rule(tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"move_time"));
                })) > 0i32)
                    && (now >= *g.add(OBJECTIVES_MOVE).cast::<f32>()))
        } {
            ffi::match_score_anonymous_namespace_move_zone();
            *g.add(OBJECTIVES_MOVING).cast::<bool>() = false;
        }
        let title_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let title = title_storage.create(|dst| {
            ffi::init_basic_string_4(dst);
        });
        {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                g.add(OBJECTIVES_MARKERS),
                tmp_6.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        if ffi::online_is_deathmatch(ffi::match_score_anonymous_namespace_net()) {
            let leader: i32 = ffi::match_score_anonymous_namespace_best(g.add(OBJECTIVES_POINTS));
            {
                let range3_2: Ptr = rows;
                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3_2 = begin3_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3_2).first);
                });
                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3_2 = end3_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3_2).last);
                });
                while view::cursor(begin3_2) != view::cursor(end3_2) {
                    {
                        let player: Ptr = view::cursor(begin3_2);
                        {
                            if ffi::match_score_anonymous_namespace_present(player) {
                                {
                                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::match_score_anonymous_namespace_role(
                                        player,
                                        tmp_7.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                if (*player
                                                    .add(PLAYER_STATE_PLAYER_ID)
                                                    .cast::<u32>()
                                                    as i32)
                                                    == leader
                                                {
                                                    c_text(c"leader")
                                                } else {
                                                    c_text(c"")
                                                },
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin3_2, 72);
                }
            }
            {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    title,
                    tmp_9.create(|dst| {
                        ffi::pv_p_rules_title(
                            dst,
                            tmp_8.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"deathmatch"));
                            }),
                        );
                    }),
                );
            }
        } else {
            if ffi::match_score_anonymous_namespace_mode(c_text(c"blade"))
                || ffi::match_score_anonymous_namespace_mode(c_text(c"assault"))
            {
                ffi::match_score_anonymous_namespace_blades(graph, rows, dt, tick);
                ffi::basic_string_assign_2(
                    title,
                    if ffi::match_score_anonymous_namespace_mode(c_text(c"blade")) {
                        c_text(c"Heavenly Blade")
                    } else {
                        c_text(c"Assault")
                    },
                );
            } else {
                if ffi::match_score_anonymous_namespace_mode(c_text(c"hill"))
                    && !(view::elements::<32>(g.add(OBJECTIVES_ZONES)).is_empty())
                {
                    ffi::match_score_anonymous_namespace_hill(rows, tick);
                    ffi::basic_string_assign_2(title, c_text(c"King of the Hill"));
                } else {
                    if ffi::match_score_anonymous_namespace_mode(c_text(c"territories")) {
                        ffi::match_score_anonymous_namespace_territories(rows, dt, tick);
                        ffi::basic_string_assign_2(title, c_text(c"Territories"));
                    } else {
                        if ffi::match_score_anonymous_namespace_mode(c_text(c"infection")) {
                            ffi::match_score_anonymous_namespace_infection(rows, teams);
                            ffi::basic_string_assign_2(title, c_text(c"Infection"));
                        } else {
                            if ffi::match_score_anonymous_namespace_mode(c_text(c"vip")) {
                                ffi::match_score_anonymous_namespace_vip(rows, teams);
                                ffi::basic_string_assign_2(title, c_text(c"VIP"));
                            } else {
                                if ffi::match_score_anonymous_namespace_mode(c_text(c"juggernaut"))
                                {
                                    ffi::match_score_anonymous_namespace_juggernaut(rows, now);
                                    {
                                        let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            title,
                                            tmp_11.create(|dst| {
                                                ffi::pv_p_rules_title(
                                                    dst,
                                                    tmp_10.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"juggernaut"),
                                                        );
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
            }
        }
        if !(ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())) {
            ffi::match_score_anonymous_namespace_check_scores(teams);
        }
        let defense_timer: bool = {
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())
                && (ffi::online_mode_setting(
                    ffi::match_score_anonymous_namespace_net(),
                    tmp_12.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"og-online-ctf.asymmetric"));
                    }),
                ) != 0i32)
        };
        let timer: i32 = {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            objectives::overtime(
                now,
                *g.add(OBJECTIVES_STARTED).cast::<f32>(),
                ffi::pv_p_rules_rule(tmp_13.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"time"));
                })),
                ffi::pv_p_rules_rule(tmp_14.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"sudden_death"));
                })),
                defense_timer,
                *g.add(OBJECTIVES_PRESSURES).cast::<bool>(),
                &mut *g.add(OBJECTIVES_OVERTIME).cast(),
            )
        };
        if timer <= 2i32.wrapping_neg() {
            if timer == 3i32.wrapping_neg() {
                let mut winner: i32 = ffi::match_score_anonymous_namespace_best(
                    ffi::global_state().add(STATE_ROUND_POINTS),
                );
                if {
                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_18 = std::pin::pin!(Storage::<1>::new(None));
                    (ffi::match_score_anonymous_namespace_mode(c_text(c"territories"))
                        && (ffi::pv_p_rules_rule(tmp_15.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"asymmetric"));
                        })) != 0i32))
                        && ffi::std_any_of_2(
                            tmp_16.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<32>(g.add(OBJECTIVES_ZONES)).first,
                                );
                            }),
                            tmp_17.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<32>(g.add(OBJECTIVES_ZONES)).last,
                                );
                            }),
                            tmp_18.create(|dst| {
                                {
                                    zero_bytes(dst, 1);
                                };
                            }),
                        )
                } {
                    winner = *g.add(OBJECTIVES_DEFENDER).cast::<i32>();
                }
                if {
                    let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    (ffi::match_score_anonymous_namespace_mode(c_text(c"assault"))
                        && (ffi::pv_p_rules_rule(tmp_19.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"bomb_mode"));
                        })) == 1i32))
                        && (winner < 0i32)
                } {
                    winner = *g.add(OBJECTIVES_DEFENDER).cast::<i32>();
                }
                ffi::match_score_anonymous_namespace_finish(winner);
            }
            ffi::basic_string_add_assign(title, c_text(c"   Overtime"));
        } else {
            if timer > 0i32 {
                {
                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_add_assign_2(
                        title,
                        tmp_24.create(|dst| {
                            ffi::std_add_3(
                                dst,
                                tmp_22.create(|dst| {
                                    ffi::std_add_4(
                                        dst,
                                        tmp_21.create(|dst| {
                                            ffi::std_add(
                                                dst,
                                                c_text(c"   "),
                                                tmp_20.create(|dst| {
                                                    ffi::std_to_string_2(
                                                        dst,
                                                        timer.wrapping_div(60i32),
                                                    );
                                                }),
                                            );
                                        }),
                                        if timer.wrapping_rem(60i32) < 10i32 {
                                            c_text(c":0")
                                        } else {
                                            c_text(c":")
                                        },
                                    );
                                }),
                                tmp_23.create(|dst| {
                                    ffi::std_to_string_2(dst, timer.wrapping_rem(60i32));
                                }),
                            );
                        }),
                    );
                }
            }
        }
        if !(ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())) {
            ffi::basic_string_assign_3(ffi::global_state().add(STATE_OBJECTIVE), title);
        }
        if *ffi::global_state().add(STATE_PENDING_FINISH).cast::<bool>() {
            *ffi::global_state().add(STATE_SCORE_CHANGED).cast::<bool>() = true;
        }
    }
}
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_update_objectives_callback(
    _environment: Ptr,
    z: Ptr,
) -> bool {
    unsafe {
        {
            *z.add(ZONE_OWNER).cast::<i32>()
                == *ffi::global_state()
                    .add(STATE_GAME)
                    .add(OBJECTIVES_DEFENDER)
                    .cast::<i32>()
        }
    }
}

// MatchScore::(anonymous namespace)::Apply
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_apply(
    mut victim: i32,
    source: i32,
    contributors: Ptr,
    kind: i32,
) {
    unsafe {
        let body: Ptr = ffi::match_score_anonymous_namespace_actor(victim);
        if {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ((body.is_null()
                || (ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net())
                    && !ffi::match_score_competitive_round_live()))
                || !(view::characters(ffi::global_state().add(STATE_WINNER)).is_empty()))
                || !(*((tmp.create(|dst| {
                    ffi::set_insert_2(
                        dst,
                        ffi::global_state().add(STATE_DEFEATED),
                        (&raw mut victim).cast::<u8>(),
                    );
                }))
                .add(PAIR_SECOND_7))
                .cast::<bool>())
        } {
            return;
        }
        let v_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let v = v_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        let k_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let k = k_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        let player: bool = ffi::match_score_anonymous_namespace_find_seat(victim, v);
        if ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()) && !player {
            return;
        }
        let credited: bool = ffi::match_score_anonymous_namespace_find_seat(source, k);
        let attacker: Ptr = ffi::match_score_anonymous_namespace_actor(source);
        let enemy: bool = (!attacker.is_null() && (attacker != body))
            && !ffi::movement_object_as_on_same_team(body, attacker);
        let name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let name = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            name_storage.create(|dst| {
                (if player {
                    ffi::init_basic_string_2(dst, v.add(PLAYER_STATE_PLAYERNAME))
                } else {
                    if view::characters(tmp_2.create(|dst| {
                        ffi::object_get_name(dst, body);
                    }))
                    .is_empty()
                    {
                        ffi::init_basic_string(dst, c_text(c"NPC"))
                    } else {
                        ffi::object_get_name(dst, body)
                    }
                });
            })
        };
        if player {
            {
                let place = (ffi::map_at_7(
                    ffi::global_state().add(STATE_SCORES),
                    v.add(PLAYER_STATE_PLAYER_ID),
                ))
                .add(STATS_DEATHS);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
            if ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()) {
                {
                    let place = ffi::map_at_8(
                        ffi::global_state().add(STATE_ROUND_DEATHS),
                        v.add(PLAYER_STATE_PLAYER_ID),
                    );
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                };
                ffi::vector_push_back_9(
                    ffi::global_state().add(STATE_PENDING_DEATHS),
                    v.add(PLAYER_STATE_PLAYER_ID),
                );
            }
        }
        if enemy && credited {
            {
                let place = (ffi::map_at_7(
                    ffi::global_state().add(STATE_SCORES),
                    k.add(PLAYER_STATE_PLAYER_ID),
                ))
                .add(STATS_KILLS);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
        let assists_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
        let assists = assists_storage.create(|dst| {
            ffi::init_set_2(dst);
        });
        {
            let range2: Ptr = contributors;
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                {
                    let id: i32 = *view::cursor(begin2).cast::<i32>();
                    {
                        let a_storage =
                            std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                        let a = a_storage.create(|dst| {
                            ffi::init_player_state(dst);
                        });
                        if {
                            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                            (((((id != source) && (id != victim))
                                && ffi::match_score_anonymous_namespace_find_seat(id, a))
                                && !ffi::match_score_anonymous_namespace_actor(id).is_null())
                                && !(ffi::movement_object_as_on_same_team(
                                    body,
                                    ffi::match_score_anonymous_namespace_actor(id),
                                )))
                                && *((tmp_3.create(|dst| {
                                    ffi::set_insert_4(dst, assists, a.add(PLAYER_STATE_PLAYER_ID));
                                }))
                                .add(PAIR_SECOND_8))
                                .cast::<bool>()
                        } {
                            {
                                let place = (ffi::map_at_7(
                                    ffi::global_state().add(STATE_SCORES),
                                    a.add(PLAYER_STATE_PLAYER_ID),
                                ))
                                .add(STATS_ASSISTS);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                        }
                    }
                }
                view::advance_cursor(begin2, 4);
            }
        }
        let feed_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let feed = feed_storage.create(|dst| {
            ffi::init_basic_string_4(dst);
        });
        if source == victim {
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    feed,
                    tmp_4.create(|dst| {
                        ffi::std_add_2(dst, name, c_text(c" died by suicide"));
                    }),
                );
            }
        } else {
            if attacker.is_null() {
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        feed,
                        tmp_5.create(|dst| {
                            ffi::std_add_2(dst, name, c_text(c" fell to the environment"));
                        }),
                    );
                }
            } else {
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        feed,
                        tmp_10.create(|dst| {
                            ffi::std_add_4(
                                dst,
                                tmp_9.create(|dst| {
                                    ffi::std_add_5(
                                        dst,
                                        tmp_8.create(|dst| {
                                            ffi::std_add_4(
                                                dst,
                                                if credited {
                                                    tmp_6.create(|dst| {
                                                        ffi::init_basic_string_2(
                                                            dst,
                                                            k.add(PLAYER_STATE_PLAYERNAME),
                                                        );
                                                    })
                                                } else {
                                                    tmp_7.create(|dst| {
                                                        ffi::init_basic_string(dst, c_text(c"NPC"));
                                                    })
                                                },
                                                c_text(c" defeated "),
                                            );
                                        }),
                                        name,
                                    );
                                }),
                                if enemy {
                                    c_text(c"")
                                } else {
                                    c_text(c" (friendly fire)")
                                },
                            );
                        }),
                    );
                }
            }
        }
        ffi::deque_emplace_back_2(
            ffi::global_state().add(STATE_FEED),
            crate::internal::timer::GAME.wall_time.get(),
            feed,
        );
        if ffi::deque_size(ffi::global_state().add(STATE_FEED)) > (4i32 as u64) {
            ffi::deque_pop_front(ffi::global_state().add(STATE_FEED));
        }
        if ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()) {
            ffi::match_score_anonymous_namespace_score_defeat(
                v,
                if credited { k } else { NULL },
                enemy,
                assists,
                kind,
            );
        }
        ffi::match_score_anonymous_namespace_publish();
    }
}

// MatchScore::(anonymous namespace)::Spawn
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_spawn(
    seat: Ptr,
    roster: Ptr,
    origin: Ptr,
    life: Ptr,
    result_2: Ptr,
) -> bool {
    unsafe {
        let own_slot: Ptr = ffi::online_get_lobby_slot(
            ffi::match_score_anonymous_namespace_net(),
            *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
        );
        let team: i32 =
            if (!(ffi::online_is_free_for_all(ffi::match_score_anonymous_namespace_net()))
                && !own_slot.is_null())
                && (*own_slot.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>() != 0i32)
            {
                *own_slot.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>()
            } else {
                ffi::match_score_anonymous_namespace_group(seat)
            };
        let fields_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
        let fields = fields_storage.create(|dst| {
            ffi::init_vector_13(dst);
        });
        let anchors_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let anchors = anchors_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        let temporary: bool = !(ffi::match_score_anonymous_namespace_mode(c_text(c"assault")))
            && !(ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net()));
        {
            let range2: Ptr = ffi::global_state().add(STATE_BASES);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<20>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<20>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                'body_1: {
                    let base: Ptr = view::cursor(begin2);
                    {
                        if temporary
                            && ((*life.add(LIFE_AVATAR).cast::<i32>() >= 0i32)
                                || (*life.add(LIFE_SEARCHES).cast::<i32>() > 2i32))
                        {
                            break 'body_1;
                        }
                        if *base.add(BASE_RADIUS).cast::<f32>() > (0i32 as f32) {
                            {
                                let tmp = std::pin::pin!(Storage::<20>::new(None));
                                ffi::vector_push_back_10(
                                    fields,
                                    tmp.create(|dst| {
                                        {
                                            zero_bytes(dst, 20);
                                            copy_bytes(base.add(BASE_POS), dst.add(FIELD_POS), 12);
                                            *dst.add(FIELD_RADIUS).cast::<f32>() =
                                                *base.add(BASE_RADIUS).cast::<f32>();
                                            *dst.add(FIELD_FRIENDLY).cast::<bool>() =
                                                *base.add(BASE_TEAM).cast::<i32>() == team;
                                            *dst.add(FIELD_BASE).cast::<bool>() = true;
                                            *dst.add(FIELD_CONTESTED).cast::<bool>() = false;
                                        };
                                    }),
                                );
                            }
                        }
                        if *base.add(BASE_TEAM).cast::<i32>() == team {
                            ffi::vector_push_back_4(anchors, base.add(BASE_POS));
                            // An attacker-only capture point is a muster, without an exclusion field.
                            if (*base.add(BASE_RADIUS).cast::<f32>() == (0i32 as f32))
                                && (*life.add(LIFE_AVATAR).cast::<i32>() < 0i32)
                            {
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<20>::new(None));
                                    ffi::vector_push_back_10(
                                        fields,
                                        tmp_2.create(|dst| {
                                            {
                                                zero_bytes(dst, 20);
                                                copy_bytes(
                                                    base.add(BASE_POS),
                                                    dst.add(FIELD_POS),
                                                    12,
                                                );
                                                *dst.add(FIELD_RADIUS).cast::<f32>() = 7.0f32;
                                                *dst.add(FIELD_FRIENDLY).cast::<bool>() = true;
                                                *dst.add(FIELD_BASE).cast::<bool>() = true;
                                                *dst.add(FIELD_CONTESTED).cast::<bool>() = false;
                                            };
                                        }),
                                    );
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 20);
            }
        }
        let base_count: u64 = view::elements::<12>(anchors).len();
        let now: f32 = crate::internal::timer::GAME.time.get();
        {
            let range2_2: Ptr = roster;
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                'body_2: {
                    let other: Ptr = view::cursor(begin2_2);
                    {
                        let it_storage = std::pin::pin!(Storage::<8>::new(None));
                        let it = it_storage.create(|dst| {
                            ffi::map_find_3(
                                dst,
                                ffi::global_state().add(STATE_LIVES),
                                other.add(PLAYER_STATE_PLAYER_ID),
                            );
                        });
                        if {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            ((((*other.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                == *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>())
                                || ffi::std_equal_4(
                                    it,
                                    tmp_3.create(|dst| {
                                        ffi::map_end_7(dst, ffi::global_state().add(STATE_LIVES));
                                    }),
                                ))
                                || (*ffi::rb_tree_iterator_get_4(it)
                                    .add(PAIR_SECOND_9)
                                    .add(LIFE_AVATAR)
                                    .cast::<i32>()
                                    != *other.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()))
                                || *ffi::rb_tree_iterator_get_4(it)
                                    .add(PAIR_SECOND_9)
                                    .add(LIFE_DOWN)
                                    .cast::<bool>())
                                || *ffi::rb_tree_iterator_get_4(it)
                                    .add(PAIR_SECOND_9)
                                    .add(LIFE_HELD)
                                    .cast::<bool>()
                        } {
                            break 'body_2;
                        }
                        let body: Ptr = ffi::match_score_anonymous_namespace_actor(
                            *other.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if body.is_null() || !(*body.add(OBJECT_ENABLED).cast::<bool>()) {
                            break 'body_2;
                        }
                        // Positions on owning peers may catch up one or more ticks after deployment.
                        let just_placed: bool = *ffi::rb_tree_iterator_get_4(it)
                            .add(PAIR_SECOND_9)
                            .add(LIFE_AWAITING_PLACEMENT)
                            .cast::<bool>()
                            || ((now
                                - *ffi::rb_tree_iterator_get_4(it)
                                    .add(PAIR_SECOND_9)
                                    .add(LIFE_PLACED_AT)
                                    .cast::<f32>())
                                < 0.75f32);
                        if {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            !just_placed
                                && (ffi::movement_object_as_get_int_var(
                                    body,
                                    tmp_4.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"knocked_out"));
                                    }),
                                ) != 0i32)
                        } {
                            break 'body_2;
                        }
                        let pos_storage = std::pin::pin!(Storage::<12>::new(None));
                        let pos = pos_storage.create(|dst| {
                            copy_bytes(
                                if just_placed {
                                    ffi::rb_tree_iterator_get_4(it)
                                        .add(PAIR_SECOND_9)
                                        .add(LIFE_SPAWN)
                                } else {
                                    body.add(MOVEMENT_OBJECT_POSITION)
                                },
                                dst,
                                12,
                            );
                        });
                        let ally: bool = ffi::match_score_anonymous_namespace_group(other) == team;
                        {
                            let tmp_5 = std::pin::pin!(Storage::<20>::new(None));
                            ffi::vector_push_back_10(
                                fields,
                                tmp_5.create(|dst| {
                                    {
                                        zero_bytes(dst, 20);
                                        copy_bytes(pos, dst.add(FIELD_POS), 12);
                                        *dst.add(FIELD_RADIUS).cast::<f32>() = 7.0f32;
                                        *dst.add(FIELD_FRIENDLY).cast::<bool>() = ally;
                                        *dst.add(FIELD_BASE).cast::<bool>() = false;
                                        *dst.add(FIELD_CONTESTED).cast::<bool>() = false;
                                    };
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin2_2, 72);
            }
        }
        // Initial deployment still gathers the team. On a respawn, keep hot
        // squad slots out of the search and veto them even for other anchors.
        if *ffi::global_state().add(STATE_INITIALIZED).cast::<bool>()
            || (*life.add(LIFE_AVATAR).cast::<i32>() >= 0i32)
        {
            ffi::competitive_spawn_mark_contested_squad_spawns(fields);
        }
        {
            let range2_3: Ptr = fields;
            let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_3 = begin2_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<20>(range2_3).first);
            });
            let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_3 = end2_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<20>(range2_3).last);
            });
            while view::cursor(begin2_3) != view::cursor(end2_3) {
                {
                    let field: Ptr = view::cursor(begin2_3);
                    {
                        if (*field.add(FIELD_FRIENDLY).cast::<bool>()
                            && !(*field.add(FIELD_BASE).cast::<bool>()))
                            && !(*field.add(FIELD_CONTESTED).cast::<bool>())
                        {
                            ffi::vector_push_back_4(anchors, field.add(FIELD_POS));
                        }
                    }
                }
                view::advance_cursor(begin2_3, 20);
            }
        }
        ffi::vector_push_back_4(anchors, origin);
        {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
            tmp_10.create(|dst| {
                ffi::vector_insert(
                    dst,
                    anchors,
                    tmp_7.create(|dst| {
                        ffi::init_normal_iterator_3(
                            dst,
                            tmp_6.create(|dst| {
                                view::set_pointer(dst, view::elements::<12>(anchors).last);
                            }),
                        );
                    }),
                    tmp_8.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<12>(ffi::global_state().add(STATE_MARKERS)).first,
                        );
                    }),
                    tmp_9.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<12>(ffi::global_state().add(STATE_MARKERS)).last,
                        );
                    }),
                );
            });
        }
        let nav: Ptr =
            ffi::scene_graph_get_nav_mesh(ffi::engine_get_scene_graph(ffi::engine_instance()));
        let anchor_nav_storage = std::pin::pin!(Storage::<16>::new(None));
        let anchor_nav = anchor_nav_storage.create(|dst| {
            ffi::init_nav_point(dst);
        });
        if !nav.is_null() {
            {
                let mut i: u64 = 0i32 as u64;
                'cycle_4: while i
                    < (if base_count != 0u64 {
                        base_count
                    } else {
                        view::elements::<12>(anchors).len()
                    })
                {
                    {
                        let a: Ptr = view::elements::<12>(anchors).get(i);
                        let point_storage = std::pin::pin!(Storage::<16>::new(None));
                        let point = point_storage.create(|dst| {
                            ffi::nav_mesh_get_nav_point(dst, nav, a);
                        });
                        if {
                            let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::nav_point_is_success(point)
                                && (view::Components::<3>::load(a)
                                    .sub(view::Components::<3>::load(tmp_11.create(|dst| {
                                        ffi::nav_point_get_point(dst, point);
                                    })))
                                    .length_squared()
                                    < 4.0f32)
                        } {
                            ffi::nav_point_assign(anchor_nav, point);
                            break 'cycle_4;
                        }
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        let search = spawn::Search {
            origin: origin.cast::<spawn::Point>().read(),
            anchors: view::elements::<12>(anchors).read_slice(),
            bases: base_count as usize,
            fields: view::elements::<20>(fields).read_slice(),
            seat: *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
            searches: *life.add(LIFE_SEARCHES).cast::<i32>(),
        };
        let start = navmesh::nav_position(anchor_nav);
        let actor = *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
        let candidate = search.find(
            |mut p| {
                let mut forward = [0f32, 0., 1.];
                let mut hit = [0f32; 3];
                ffi::online_find_safe_spot_2(
                    ffi::match_score_anonymous_namespace_net(),
                    p.as_mut_ptr().cast(),
                    forward.as_mut_ptr().cast(),
                    0,
                    hit.as_mut_ptr().cast(),
                    actor,
                )
                .then_some(hit)
            },
            |p| {
                let Some(from) = start else {
                    return true;
                };
                navmesh::projected(nav, p).is_some_and(|dest| {
                    spawn::distance_sq(dest, p) < 4. && navmesh::path_gap_sq(nav, from, dest) <= 4.
                })
            },
        );
        if let Some(landing) = candidate {
            result_2.cast::<spawn::Point>().write(landing);
            true
        } else {
            false
        }
    }
}

// MatchScore::Inspect
pub(crate) unsafe extern "C" fn match_score_inspect(output: Ptr) -> Ptr {
    unsafe {
        match_score_anonymous_namespace_snapshot(output);
        output
    }
}

// MatchScore::Markers
pub(crate) unsafe extern "C" fn match_score_markers(output: Ptr) -> Ptr {
    unsafe {
        {
            ffi::fast_writer_write(
                output,
                ffi::global_state().add(STATE_GAME).add(OBJECTIVES_MARKERS),
            );
            output
        }
    }
}

// MatchScore::FlagAway
pub(crate) unsafe extern "C" fn match_score_flag_away(away: bool) {
    unsafe {
        if ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net())
            && ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())
        {
            *ffi::global_state()
                .add(STATE_GAME)
                .add(OBJECTIVES_PRESSURES)
                .cast::<bool>() = away;
        }
    }
}

// MatchScore::CompetitiveRound
pub(crate) unsafe extern "C" fn match_score_competitive_round() -> i32 {
    unsafe { *ffi::global_state().add(STATE_ROUND).cast::<i32>() }
}

// MatchScore::CompetitiveRoundLive
pub(crate) unsafe extern "C" fn match_score_competitive_round_live() -> bool {
    unsafe {
        (((ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net())
            && *ffi::global_state().add(STATE_INITIALIZED).cast::<bool>())
            && view::characters(ffi::global_state().add(STATE_WINNER)).is_empty())
            && !ffi::session_saves_resuming_gameplay())
            && !ffi::friendly_progression_competitive_intermission_open()
    }
}

// MatchScore::CompetitiveTeamsReady
pub(crate) unsafe extern "C" fn match_score_competitive_teams_ready() -> bool {
    unsafe {
        ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net())
            && *ffi::global_state().add(STATE_TEAMS_READY).cast::<bool>()
    }
}

// MatchScore::ConfirmedDefeat
pub(crate) unsafe extern "C" fn match_score_confirmed_defeat(mut avatar: i32) -> bool {
    unsafe {
        (ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net())
            && ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()))
            && (ffi::set_count(
                ffi::global_state().add(STATE_DEFEATED),
                (&raw mut avatar).cast::<u8>(),
            ) != 0u64)
    }
}

// Borrow only the live score row, never create a seat on a revive request.
unsafe fn life_for(seat: i32) -> Option<Ptr> {
    unsafe {
        let entry_storage = std::pin::pin!(Storage::<8>::new(None));
        let entry = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            entry_storage.create(|dst| {
                ffi::map_find_3(
                    dst,
                    ffi::global_state().add(STATE_LIVES),
                    tmp.put(seat as u32),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_4(
                entry,
                tmp_2.create(|dst| {
                    ffi::map_end_7(dst, ffi::global_state().add(STATE_LIVES));
                }),
            )
        } {
            return None;
        }
        let life: Ptr = ffi::rb_tree_iterator_get_4(entry).add(PAIR_SECOND_9);
        Some(life)
    }
}

pub(crate) unsafe extern "C" fn revive_seat(seat: i32) -> bool {
    unsafe {
        if seat < 0
            || !ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net())
            || !match_score_competitive_round_live()
        {
            return false;
        }
        let Some(life) = life_for(seat) else {
            return false;
        };
        if !*life.add(LIFE_DOWN).cast::<bool>()
            || *life.add(LIFE_HELD).cast::<bool>()
            || *life.add(LIFE_AWAITING_PLACEMENT).cast::<bool>()
        {
            return false;
        }
        let budget = match_score_anonymous_namespace_lives();
        if budget > 0 {
            let mut key = seat as u32;
            let deaths = ffi::map_at_8(
                ffi::global_state().add(STATE_ROUND_DEATHS),
                (&raw mut key).cast(),
            );
            if *deaths.cast::<i32>() >= budget {
                return false;
            }
        }
        // Only shorten the delay. Respect team changes, conversions and normal deployment.
        *life.add(LIFE_SPAWN_AT).cast::<f32>() = 0.;
        true
    }
}

// MatchScore::CompetitiveSeatAlive
pub(crate) unsafe extern "C" fn match_score_competitive_seat_alive(seat: i32) -> bool {
    unsafe {
        if ((seat < 0i32) || !(ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net())))
            || !(ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()))
        {
            return false;
        }
        let Some(life) = life_for(seat) else {
            return false;
        };
        if ((*life.add(LIFE_DOWN).cast::<bool>() || *life.add(LIFE_HELD).cast::<bool>())
            || *life.add(LIFE_AWAITING_PLACEMENT).cast::<bool>())
            || (ffi::set_count(
                ffi::global_state().add(STATE_DEFEATED),
                life.add(LIFE_AVATAR),
            ) != 0u64)
        {
            return false;
        }
        let actor: Ptr =
            ffi::match_score_anonymous_namespace_actor(*life.add(LIFE_AVATAR).cast::<i32>());
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((!actor.is_null() && *actor.add(OBJECT_ENABLED).cast::<bool>())
                && ffi::movement_object_as_has_var(
                    actor,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"knocked_out"));
                    }),
                ))
                && !(ffi::movement_object_as_get_int_var(
                    actor,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"knocked_out"));
                    }),
                ) != 0i32)
        }
    }
}

// MatchScore::SetCTFSpawnBase
pub(crate) unsafe extern "C" fn match_score_set_ctf_spawn_base(team: i32, pos: Ptr, radius: f32) {
    unsafe {
        if ((((((!(ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net()))
            || !(ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())))
            || (team < 1i32))
            || !(ffi::std_isfinite(*pos.wrapping_add(0).cast::<f32>())))
            || !(ffi::std_isfinite(*pos.wrapping_add(4).cast::<f32>())))
            || !(ffi::std_isfinite(*pos.wrapping_add(8).cast::<f32>())))
            || !ffi::std_isfinite(radius))
            || (radius < (0i32 as f32))
        {
            return;
        }
        {
            let range1: Ptr = ffi::global_state().add(STATE_BASES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<20>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<20>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let base: Ptr = view::cursor(begin1);
                    {
                        if (*base.add(BASE_TEAM).cast::<i32>() == team)
                            && (view::Components::<3>::load(base.add(BASE_POS))
                                .sub(view::Components::<3>::load(pos))
                                .length_squared()
                                < 0.001_f32)
                        {
                            *base.add(BASE_RADIUS).cast::<f32>() =
                                crate::math::scalar::maximum::<f32>(
                                    (base.add(BASE_RADIUS)).cast::<f32>().read(),
                                    radius,
                                );
                            return;
                        }
                    }
                }
                view::advance_cursor(begin1, 20);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<20>::new(None));
            ffi::vector_push_back_7(
                ffi::global_state().add(STATE_BASES),
                tmp.create(|dst| {
                    {
                        zero_bytes(dst, 20);
                        *dst.add(BASE_TEAM).cast::<i32>() = team;
                        copy_bytes(pos, dst.add(BASE_POS), 12);
                        *dst.add(BASE_RADIUS).cast::<f32>() = radius;
                    };
                }),
            );
        }
    }
}

// MatchScore::CTFBasesReady
pub(crate) unsafe extern "C" fn match_score_ctf_bases_ready() {
    unsafe {
        if ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net())
            && ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())
        {
            *ffi::global_state().add(STATE_BASES_READY).cast::<bool>() = true;
        }
    }
}

// MatchScore::CreditCTFCapture
pub(crate) unsafe extern "C" fn match_score_credit_ctf_capture(mut team: i32, mut seat: i32) {
    unsafe {
        if ((!(ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net()))
            || !(ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())))
            || !ffi::match_score_competitive_round_live())
            || (team < 1i32)
        {
            return;
        }
        if seat >= 0i32 {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                {
                    let place = (ffi::map_at_9(
                        ffi::global_state().add(STATE_SCORES),
                        tmp.put(seat as u32),
                    ))
                    .add(STATS_CAPTURES);
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                };
            }
        }
        {
            let place = ffi::map_at_2(
                ffi::global_state().add(STATE_TEAM_CAPTURES),
                (&raw mut team).cast::<u8>(),
            );
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        if seat >= 0i32 {
            {
                let place = ffi::map_at_2(
                    ffi::global_state().add(STATE_GAME).add(OBJECTIVES_POINTS),
                    (&raw mut seat).cast::<u8>(),
                );
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::pv_p_rules_rule(tmp_2.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"respawn_cap"));
            })) != 0i32
        } {
            ffi::match_score_anonymous_namespace_wake_team(team);
        }
        {
            let place = ffi::map_at_2(
                ffi::global_state().add(STATE_ROUND_POINTS),
                (&raw mut team).cast::<u8>(),
            );
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        if (ffi::match_score_anonymous_namespace_capture_limit() > 0i32)
            && (*(ffi::map_at_2(
                ffi::global_state().add(STATE_ROUND_POINTS),
                (&raw mut team).cast::<u8>(),
            ))
            .cast::<i32>()
                >= ffi::match_score_anonymous_namespace_capture_limit())
        {
            ffi::match_score_anonymous_namespace_finish(team);
        }
        ffi::match_score_anonymous_namespace_publish();
    }
}

// MatchScore::CreditCTFReturn
pub(crate) unsafe extern "C" fn match_score_credit_ctf_return(seat: i32) {
    unsafe {
        if ((!(ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net()))
            || !(ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())))
            || !ffi::match_score_competitive_round_live())
            || (seat < 0i32)
        {
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            {
                let place =
                    (ffi::map_at_9(ffi::global_state().add(STATE_SCORES), tmp.put(seat as u32)))
                        .add(STATS_RETURNS);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
        ffi::match_score_anonymous_namespace_publish();
    }
}

// MatchScore::EndCTFDefenseRound
pub(crate) unsafe extern "C" fn match_score_end_ctf_defense_round(team: i32) {
    unsafe {
        if ((!(ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net()))
            || !(ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())))
            || !ffi::match_score_competitive_round_live())
            || (team < 0i32)
        {
            return;
        }
        ffi::match_score_anonymous_namespace_finish(if team == 0i32 {
            1i32.wrapping_neg()
        } else {
            team
        });
        ffi::match_score_anonymous_namespace_publish();
    }
}

// MatchScore::SetObjective
pub(crate) unsafe extern "C" fn match_score_set_objective(description: Ptr) {
    unsafe {
        if !(ffi::online_is_client(ffi::match_score_anonymous_namespace_net())) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    ffi::global_state().add(STATE_OBJECTIVE),
                    tmp.create(|dst| {
                        ffi::basic_string_substr(dst, description, 0i32 as u64, 256i32 as u64);
                    }),
                );
            }
        }
    }
}

// MatchScore::Save
pub(crate) unsafe extern "C" fn match_score_save(output: Ptr) -> Ptr {
    unsafe {
        if !(ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net()))
            || !(ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()))
        {
            ffi::init_value(output);
            return output;
        }
        let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let data = data_storage.create(|dst| {
            ffi::init_value_9(dst, OBJECT_VALUE);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(data, c_text(c"timers")),
                tmp.create(|dst| {
                    ffi::pv_p_rules_save_timers(dst);
                }),
            );
        }
        {
            let range1: Ptr = ffi::global_state().add(STATE_LIVES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_6(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_7(dst, range1);
            });
            while ffi::std_different_9(begin1, end1) {
                {
                    let life: Ptr = ffi::rb_tree_iterator_star_4(begin1);
                    {
                        let slot_2: Ptr = ffi::online_get_lobby_slot(
                            ffi::match_score_anonymous_namespace_net(),
                            *life.add(PAIR_FIRST_5).cast::<u32>(),
                        );
                        if !slot_2.is_null()
                            && *life.add(PAIR_SECOND_9).add(LIFE_DOWN).cast::<bool>()
                        {
                            {
                                let tmp_4 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(
                                        ffi::value_at(data, c_text(c"respawn_in")),
                                        slot_2.add(LOBBY_SLOT_UID),
                                    ),
                                    tmp_4.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            crate::math::scalar::maximum::<f32>(
                                                0.0f32,
                                                *life
                                                    .add(PAIR_SECOND_9)
                                                    .add(LIFE_SPAWN_AT)
                                                    .cast::<f32>()
                                                    - crate::internal::timer::GAME.time.get(),
                                            ) as f64,
                                        );
                                    }),
                                );
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_4(begin1);
            }
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(data, c_text(c"round")),
                tmp_5.create(|dst| {
                    ffi::init_value_4(dst, *ffi::global_state().add(STATE_ROUND).cast::<i32>());
                }),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(data, c_text(c"winner")),
                tmp_6.create(|dst| {
                    ffi::init_value_3(dst, ffi::global_state().add(STATE_WINNER));
                }),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(data, c_text(c"final")),
                tmp_7.create(|dst| {
                    ffi::init_value_5(dst, *ffi::global_state().add(STATE_FINAL).cast::<bool>());
                }),
            );
        }
        if !(view::characters(ffi::global_state().add(STATE_WINNER)).is_empty()) {
            {
                let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(data, c_text(c"recap_elapsed")),
                    tmp_10.create(|dst| {
                        ffi::init_value_6(
                            dst,
                            *(ffi::std_max(
                                tmp_8.put(0.0f32),
                                ffi::std_min(
                                    {
                                        static CONSTANT: f32 = 9.0f32;
                                        (&raw const CONSTANT).cast_mut().cast::<u8>()
                                    },
                                    tmp_9.put(
                                        crate::internal::timer::GAME.wall_time.get()
                                            - *ffi::global_state()
                                                .add(STATE_FINISHED)
                                                .cast::<f32>(),
                                    ),
                                ),
                            ))
                            .cast::<f32>() as f64,
                        );
                    }),
                );
            }
            {
                let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(data, c_text(c"round_shop_offered")),
                    tmp_11.create(|dst| {
                        ffi::init_value_5(
                            dst,
                            *ffi::global_state()
                                .add(STATE_ROUND_SHOP_OFFERED)
                                .cast::<bool>(),
                        );
                    }),
                );
            }
            if *ffi::global_state().add(STATE_PENDING_FINISH).cast::<bool>() {
                {
                    let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at(data, c_text(c"pending_round_winner")),
                        tmp_12.create(|dst| {
                            ffi::init_value_4(
                                dst,
                                if ffi::online_is_free_for_all(
                                    ffi::match_score_anonymous_namespace_net(),
                                ) {
                                    1i32.wrapping_neg()
                                } else {
                                    *ffi::global_state().add(STATE_ROUND_WINNER).cast::<i32>()
                                },
                            );
                        }),
                    );
                }
                if ffi::online_is_free_for_all(ffi::match_score_anonymous_namespace_net())
                    && (*ffi::global_state().add(STATE_ROUND_WINNER).cast::<i32>() >= 0i32)
                {
                    let slot_3: Ptr = ffi::online_get_lobby_slot(
                        ffi::match_score_anonymous_namespace_net(),
                        *ffi::global_state().add(STATE_ROUND_WINNER).cast::<i32>() as u32,
                    );
                    if !slot_3.is_null() {
                        {
                            let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at(data, c_text(c"pending_winning_slot")),
                                tmp_13.create(|dst| {
                                    ffi::init_value_3(dst, slot_3.add(LOBBY_SLOT_UID));
                                }),
                            );
                        }
                    }
                }
            }
        }
        let game: Ptr = ffi::global_state().add(STATE_GAME);
        if *game.add(OBJECTIVES_STARTED).cast::<f32>() >= (0i32 as f32) {
            let obj: Ptr = ffi::value_at(data, c_text(c"objectives"));
            {
                let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(obj, c_text(c"elapsed")),
                    tmp_16.create(|dst| {
                        ffi::init_value_6(
                            dst,
                            crate::math::scalar::maximum::<f32>(
                                0.001_f32,
                                crate::internal::timer::GAME.time.get()
                                    - *game.add(OBJECTIVES_STARTED).cast::<f32>(),
                            ) as f64,
                        );
                    }),
                );
            }
            {
                let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(obj, c_text(c"move")),
                    tmp_19.create(|dst| {
                        ffi::init_value_6(
                            dst,
                            crate::math::scalar::maximum::<f32>(
                                0.0f32,
                                *game.add(OBJECTIVES_MOVE).cast::<f32>()
                                    - crate::internal::timer::GAME.time.get(),
                            ) as f64,
                        );
                    }),
                );
            }
            {
                let tmp_20 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(obj, c_text(c"current")),
                    tmp_20.create(|dst| {
                        ffi::init_value_4(dst, *game.add(OBJECTIVES_CURRENT).cast::<i32>());
                    }),
                );
            }
            {
                let tmp_21 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(obj, c_text(c"zones")),
                    tmp_21.create(|dst| {
                        ffi::init_value_9(dst, ARRAY_VALUE);
                    }),
                );
            }
            {
                let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(obj, c_text(c"blades")),
                    tmp_22.create(|dst| {
                        ffi::init_value_9(dst, ARRAY_VALUE);
                    }),
                );
            }
            {
                let tmp_23 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(obj, c_text(c"bases")),
                    tmp_23.create(|dst| {
                        ffi::init_value_9(dst, ARRAY_VALUE);
                    }),
                );
            }
            {
                let tmp_24 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(obj, c_text(c"players")),
                    tmp_24.create(|dst| {
                        ffi::init_value_9(dst, OBJECT_VALUE);
                    }),
                );
            }
            {
                let range2: Ptr = ffi::global_state().add(STATE_BASES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<20>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<20>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let b: Ptr = view::cursor(begin2);
                        {
                            let row_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let row = row_storage.create(|dst| {
                                ffi::init_value(dst);
                            });
                            {
                                let tmp_25 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row,
                                    tmp_25.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            *b.add(BASE_POS).wrapping_add(0).cast::<f32>() as f64,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_26 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row,
                                    tmp_26.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            *b.add(BASE_POS).wrapping_add(4).cast::<f32>() as f64,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_27 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row,
                                    tmp_27.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            *b.add(BASE_POS).wrapping_add(8).cast::<f32>() as f64,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_28 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row,
                                    tmp_28.create(|dst| {
                                        ffi::init_value_4(dst, *b.add(BASE_TEAM).cast::<i32>());
                                    }),
                                );
                            }
                            {
                                let tmp_29 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row,
                                    tmp_29.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            *b.add(BASE_RADIUS).cast::<f32>() as f64,
                                        );
                                    }),
                                );
                            }
                            ffi::value_append(ffi::value_at(obj, c_text(c"bases")), row);
                        }
                    }
                    view::advance_cursor(begin2, 20);
                }
            }
            {
                let range2_2: Ptr = game.add(OBJECTIVES_ZONES);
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
                        let z: Ptr = view::cursor(begin2_2);
                        {
                            let row_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let row_2 = row_2_storage.create(|dst| {
                                ffi::init_value(dst);
                            });
                            {
                                let tmp_30 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_2,
                                    tmp_30.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            *z.add(ZONE_POS).wrapping_add(0).cast::<f32>() as f64,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_31 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_2,
                                    tmp_31.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            *z.add(ZONE_POS).wrapping_add(4).cast::<f32>() as f64,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_32 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_2,
                                    tmp_32.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            *z.add(ZONE_POS).wrapping_add(8).cast::<f32>() as f64,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_33 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_2,
                                    tmp_33.create(|dst| {
                                        ffi::init_value_4(dst, *z.add(ZONE_OWNER).cast::<i32>());
                                    }),
                                );
                            }
                            {
                                let tmp_34 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_2,
                                    tmp_34.create(|dst| {
                                        ffi::init_value_4(dst, *z.add(ZONE_CLAIMANT).cast::<i32>());
                                    }),
                                );
                            }
                            {
                                let tmp_35 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_2,
                                    tmp_35.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            *z.add(ZONE_PROGRESS).cast::<f32>() as f64,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_36 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_2,
                                    tmp_36.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            *z.add(ZONE_RADIUS).cast::<f32>() as f64,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_37 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_2,
                                    tmp_37.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            *z.add(ZONE_LOCKED).cast::<bool>() as i32,
                                        );
                                    }),
                                );
                            }
                            ffi::value_append(ffi::value_at(obj, c_text(c"zones")), row_2);
                        }
                    }
                    view::advance_cursor(begin2_2, 32);
                }
            }
            {
                let range2_3: Ptr = game.add(OBJECTIVES_BLADES);
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<60>(range2_3).first);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<60>(range2_3).last);
                });
                while view::cursor(begin2_3) != view::cursor(end2_3) {
                    {
                        let b_2: Ptr = view::cursor(begin2_3);
                        {
                            let row_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let row_3 = row_3_storage.create(|dst| {
                                ffi::init_value(dst);
                            });
                            {
                                let tmp_38 = std::pin::pin!(Storage::<36>::new(None));
                                let tmp_39 = std::pin::pin!(Storage::<16>::new(None));
                                let range3: Ptr = tmp_39.create(|dst| {
                                    {
                                        let items = tmp_38.create(|dst| {
                                            {
                                                zero_bytes(dst, 36);
                                                *dst.add(0).cast::<f32>() = *b_2
                                                    .add(BLADE_HOME)
                                                    .wrapping_add(0)
                                                    .cast::<f32>();
                                                *dst.add(4).cast::<f32>() = *b_2
                                                    .add(BLADE_HOME)
                                                    .wrapping_add(4)
                                                    .cast::<f32>();
                                                *dst.add(8).cast::<f32>() = *b_2
                                                    .add(BLADE_HOME)
                                                    .wrapping_add(8)
                                                    .cast::<f32>();
                                                *dst.add(12).cast::<f32>() = *b_2
                                                    .add(BLADE_POS)
                                                    .wrapping_add(0)
                                                    .cast::<f32>();
                                                *dst.add(16).cast::<f32>() = *b_2
                                                    .add(BLADE_POS)
                                                    .wrapping_add(4)
                                                    .cast::<f32>();
                                                *dst.add(20).cast::<f32>() = *b_2
                                                    .add(BLADE_POS)
                                                    .wrapping_add(8)
                                                    .cast::<f32>();
                                                *dst.add(24).cast::<f32>() =
                                                    *b_2.add(BLADE_TIMER).cast::<f32>();
                                                *dst.add(28).cast::<f32>() =
                                                    *b_2.add(BLADE_ARMING).cast::<f32>();
                                                *dst.add(32).cast::<f32>() =
                                                    *b_2.add(BLADE_DISARMING).cast::<f32>();
                                            };
                                        });
                                        *dst.cast::<Ptr>() = items;
                                        *dst.add(8).cast::<usize>() = 9;
                                    };
                                });
                                let mut begin3: Ptr = ffi::initializer_list_begin_2(range3);
                                let end3: Ptr = ffi::initializer_list_end_2(range3);
                                while begin3 != end3 {
                                    {
                                        let value: f32 = *begin3.cast::<f32>();
                                        {
                                            {
                                                let tmp_40 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_append(
                                                    row_3,
                                                    tmp_40.create(|dst| {
                                                        ffi::init_value_6(dst, value as f64);
                                                    }),
                                                );
                                            }
                                        }
                                    }
                                    begin3 = begin3.wrapping_offset((1i32 as isize) * 4);
                                }
                            }
                            {
                                let tmp_41 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_3,
                                    tmp_41.create(|dst| {
                                        ffi::init_value_4(dst, *b_2.add(BLADE_TEAM).cast::<i32>());
                                    }),
                                );
                            }
                            {
                                let tmp_42 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_3,
                                    tmp_42.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            *b_2.add(BLADE_TARGET).cast::<i32>(),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_43 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_3,
                                    tmp_43.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            *b_2.add(BLADE_PLANTED).cast::<bool>() as i32,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_44 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_3,
                                    tmp_44.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            *b_2.add(BLADE_MOVED).cast::<bool>() as i32,
                                        );
                                    }),
                                );
                            }
                            let slot_4: Ptr = if *b_2.add(BLADE_PLANTED_BY).cast::<i32>() >= 0i32 {
                                ffi::online_get_lobby_slot(
                                    ffi::match_score_anonymous_namespace_net(),
                                    *b_2.add(BLADE_PLANTED_BY).cast::<i32>() as u32,
                                )
                            } else {
                                NULL
                            };
                            {
                                let tmp_45 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_46 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_47 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_3,
                                    tmp_47.create(|dst| {
                                        ffi::init_value_3(
                                            dst,
                                            if !slot_4.is_null() {
                                                tmp_45.create(|dst| {
                                                    ffi::init_basic_string_2(
                                                        dst,
                                                        slot_4.add(LOBBY_SLOT_UID),
                                                    );
                                                })
                                            } else {
                                                tmp_46.create(|dst| {
                                                    ffi::init_basic_string(dst, c_text(c""));
                                                })
                                            },
                                        );
                                    }),
                                );
                            }
                            ffi::value_append(ffi::value_at(obj, c_text(c"blades")), row_3);
                        }
                    }
                    view::advance_cursor(begin2_3, 60);
                }
            }
            {
                let tmp_48 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let range2_4: Ptr = tmp_48.create(|dst| {
                    ffi::match_score_anonymous_namespace_roster(dst);
                });
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_4).first);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_4).last);
                });
                while view::cursor(begin2_4) != view::cursor(end2_4) {
                    'body_6: {
                        let seat: Ptr = view::cursor(begin2_4);
                        {
                            let slot_5: Ptr = ffi::online_get_lobby_slot(
                                ffi::match_score_anonymous_namespace_net(),
                                *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            );
                            if slot_5.is_null()
                                || !ffi::match_score_anonymous_namespace_present(seat)
                            {
                                break 'body_6;
                            }
                            let mut team: i32 = ffi::match_score_anonymous_namespace_group(seat);
                            let mut id: i32 =
                                *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32;
                            let row_4: Ptr = ffi::value_at_2(
                                ffi::value_at(obj, c_text(c"players")),
                                slot_5.add(LOBBY_SLOT_UID),
                            );
                            {
                                let tmp_49 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_4,
                                    tmp_49.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            *(lookup::int(
                                                game.add(OBJECTIVES_POINTS),
                                                (&raw mut id).cast::<u8>(),
                                            ))
                                            .cast::<i32>(),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_50 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_4,
                                    tmp_50.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            *(lookup::int(
                                                game.add(OBJECTIVES_STREAKS),
                                                (&raw mut id).cast::<u8>(),
                                            ))
                                            .cast::<i32>(),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_51 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_4,
                                    tmp_51.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            if ffi::map_count(
                                                game.add(OBJECTIVES_CONVERSIONS),
                                                (&raw mut id).cast::<u8>(),
                                            ) != 0u64
                                            {
                                                *(lookup::int(
                                                    game.add(OBJECTIVES_CONVERSIONS),
                                                    (&raw mut id).cast::<u8>(),
                                                ))
                                                .cast::<i32>()
                                            } else {
                                                team
                                            },
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_52 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_4,
                                    tmp_52.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            ((ffi::map_count(
                                                game.add(OBJECTIVES_VIP),
                                                (&raw mut team).cast::<u8>(),
                                            ) != 0u64)
                                                && (*(lookup::int(
                                                    game.add(OBJECTIVES_VIP),
                                                    (&raw mut team).cast::<u8>(),
                                                ))
                                                .cast::<i32>()
                                                    == id))
                                                as i32,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_53 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_4,
                                    tmp_53.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            ((*game.add(OBJECTIVES_JUG).cast::<i32>() == id)
                                                || (*game
                                                    .add(OBJECTIVES_JUG_PENDING)
                                                    .cast::<i32>()
                                                    == id))
                                                as i32,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_54 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_4,
                                    tmp_54.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            ffi::set_count(
                                                game.add(OBJECTIVES_ALPHAS),
                                                (&raw mut id).cast::<u8>(),
                                            ) as i32,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_55 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_4,
                                    tmp_55.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            ffi::set_count(
                                                game.add(OBJECTIVES_LAST_BONUS),
                                                (&raw mut id).cast::<u8>(),
                                            ) as i32,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_56 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    row_4,
                                    tmp_56.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            (*game.add(OBJECTIVES_FIRST_INFECTED).cast::<i32>()
                                                == id)
                                                as i32,
                                        );
                                    }),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2_4, 72);
                }
            }
        }
        {
            let tmp_57 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(data, c_text(c"players")),
                tmp_57.create(|dst| {
                    ffi::init_value_9(dst, OBJECT_VALUE);
                }),
            );
        }
        {
            let tmp_58 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
            let range1_2: Ptr = tmp_58.create(|dst| {
                ffi::online_get_lobby_slots(dst, ffi::match_score_anonymous_namespace_net());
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
                'body_7: {
                    let slot_6: Ptr = view::cursor(begin1_2);
                    {
                        if view::characters(slot_6.add(LOBBY_SLOT_UID)).is_empty() {
                            break 'body_7;
                        }
                        let stats = lookup::stats(
                            ffi::global_state().add(STATE_SCORES),
                            slot_6.add(LOBBY_SLOT_ID),
                        );
                        let row_5: Ptr = ffi::value_at_2(
                            ffi::value_at(data, c_text(c"players")),
                            slot_6.add(LOBBY_SLOT_UID),
                        );
                        {
                            let tmp_59 = std::pin::pin!(Storage::<24>::new(None));
                            let tmp_60 = std::pin::pin!(Storage::<16>::new(None));
                            let range2_5: Ptr = tmp_60.create(|dst| {
                                {
                                    let items = tmp_59.create(|dst| {
                                        {
                                            zero_bytes(dst, 24);
                                            *dst.add(0).cast::<i32>() =
                                                *stats.add(STATS_KILLS).cast::<i32>();
                                            *dst.add(4).cast::<i32>() =
                                                *stats.add(STATS_DEATHS).cast::<i32>();
                                            *dst.add(8).cast::<i32>() =
                                                *stats.add(STATS_ASSISTS).cast::<i32>();
                                            *dst.add(12).cast::<i32>() =
                                                *stats.add(STATS_CAPTURES).cast::<i32>();
                                            *dst.add(16).cast::<i32>() =
                                                *stats.add(STATS_RETURNS).cast::<i32>();
                                            *dst.add(20).cast::<i32>() = *(lookup::uint(
                                                ffi::global_state().add(STATE_ROUND_DEATHS),
                                                slot_6.add(LOBBY_SLOT_ID),
                                            ))
                                            .cast::<i32>();
                                        };
                                    });
                                    *dst.cast::<Ptr>() = items;
                                    *dst.add(8).cast::<usize>() = 6;
                                };
                            });
                            let mut begin2_5: Ptr = ffi::initializer_list_begin(range2_5);
                            let end2_5: Ptr = ffi::initializer_list_end(range2_5);
                            while begin2_5 != end2_5 {
                                {
                                    let n: i32 = *begin2_5.cast::<i32>();
                                    {
                                        {
                                            let tmp_61 = std::pin::pin!(Storage::<24>::new(Some(
                                                ffi::drop_value
                                            )));
                                            ffi::value_append(
                                                row_5,
                                                tmp_61.create(|dst| {
                                                    ffi::init_value_4(dst, n);
                                                }),
                                            );
                                        }
                                    }
                                }
                                begin2_5 = begin2_5.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                        {
                            let tmp_62 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_63 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_5,
                                tmp_63.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        if ffi::online_is_free_for_all(
                                            ffi::match_score_anonymous_namespace_net(),
                                        ) {
                                            *(lookup::int(
                                                ffi::global_state().add(STATE_ROUND_POINTS),
                                                tmp_62
                                                    .put(*slot_6.add(LOBBY_SLOT_ID).cast::<u32>()
                                                        as i32),
                                            ))
                                            .cast::<i32>()
                                        } else {
                                            0i32
                                        },
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_64 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_65 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                row_5,
                                tmp_65.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        if ffi::online_is_free_for_all(
                                            ffi::match_score_anonymous_namespace_net(),
                                        ) {
                                            *(lookup::int(
                                                ffi::global_state().add(STATE_ROUND_WINS),
                                                tmp_64
                                                    .put(*slot_6.add(LOBBY_SLOT_ID).cast::<u32>()
                                                        as i32),
                                            ))
                                            .cast::<i32>()
                                        } else {
                                            0i32
                                        },
                                    );
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1_2, 104);
            }
        }
        {
            let tmp_66 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(data, c_text(c"teams")),
                tmp_66.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        if !(ffi::online_is_free_for_all(ffi::match_score_anonymous_namespace_net())) {
            let teams_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
            let teams = teams_storage.create(|dst| {
                ffi::init_set(dst);
            });
            {
                let range2_6: Ptr = ffi::global_state().add(STATE_ROUND_POINTS);
                let begin2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_6 = begin2_6_storage.create(|dst| {
                    ffi::map_begin(dst, range2_6);
                });
                let end2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_6 = end2_6_storage.create(|dst| {
                    ffi::map_end(dst, range2_6);
                });
                while ffi::std_different_2(begin2_6, end2_6) {
                    {
                        let e: Ptr = ffi::rb_tree_iterator_star(begin2_6);
                        {
                            {
                                let tmp_67 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_67.create(|dst| {
                                    ffi::set_insert_2(dst, teams, e.add(PAIR_FIRST_2));
                                });
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2_6);
                }
            }
            {
                let range2_7: Ptr = ffi::global_state().add(STATE_ROUND_WINS);
                let begin2_7_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_7 = begin2_7_storage.create(|dst| {
                    ffi::map_begin(dst, range2_7);
                });
                let end2_7_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_7 = end2_7_storage.create(|dst| {
                    ffi::map_end(dst, range2_7);
                });
                while ffi::std_different_2(begin2_7, end2_7) {
                    {
                        let e_2: Ptr = ffi::rb_tree_iterator_star(begin2_7);
                        {
                            {
                                let tmp_68 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_68.create(|dst| {
                                    ffi::set_insert_2(dst, teams, e_2.add(PAIR_FIRST_2));
                                });
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2_7);
                }
            }
            {
                let range2_8: Ptr = ffi::global_state().add(STATE_TEAM_CAPTURES);
                let begin2_8_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_8 = begin2_8_storage.create(|dst| {
                    ffi::map_begin(dst, range2_8);
                });
                let end2_8_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_8 = end2_8_storage.create(|dst| {
                    ffi::map_end(dst, range2_8);
                });
                while ffi::std_different_2(begin2_8, end2_8) {
                    {
                        let e_3: Ptr = ffi::rb_tree_iterator_star(begin2_8);
                        {
                            {
                                let tmp_69 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_69.create(|dst| {
                                    ffi::set_insert_2(dst, teams, e_3.add(PAIR_FIRST_2));
                                });
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2_8);
                }
            }
            {
                let range2_9: Ptr = teams;
                let begin2_9_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_9 = begin2_9_storage.create(|dst| {
                    ffi::set_begin_2(dst, range2_9);
                });
                let end2_9_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_9 = end2_9_storage.create(|dst| {
                    ffi::set_end_2(dst, range2_9);
                });
                while ffi::std_different_10(begin2_9, end2_9) {
                    {
                        let mut team_2: i32 =
                            *ffi::rb_tree_const_iterator_star_4(begin2_9).cast::<i32>();
                        {
                            let row_6_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let row_6 = row_6_storage.create(|dst| {
                                ffi::init_value(dst);
                            });
                            {
                                let tmp_70 = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_71 = std::pin::pin!(Storage::<16>::new(None));
                                let range3_2: Ptr = tmp_71.create(|dst| {
                                    {
                                        let items = tmp_70.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(0).cast::<i32>() = team_2;
                                                *dst.add(4).cast::<i32>() = *(lookup::int(
                                                    ffi::global_state().add(STATE_ROUND_POINTS),
                                                    (&raw mut team_2).cast::<u8>(),
                                                ))
                                                .cast::<i32>();
                                                *dst.add(8).cast::<i32>() = *(lookup::int(
                                                    ffi::global_state().add(STATE_ROUND_WINS),
                                                    (&raw mut team_2).cast::<u8>(),
                                                ))
                                                .cast::<i32>();
                                                *dst.add(12).cast::<i32>() = *(lookup::int(
                                                    ffi::global_state().add(STATE_TEAM_CAPTURES),
                                                    (&raw mut team_2).cast::<u8>(),
                                                ))
                                                .cast::<i32>();
                                            };
                                        });
                                        *dst.cast::<Ptr>() = items;
                                        *dst.add(8).cast::<usize>() = 4;
                                    };
                                });
                                let mut begin3_2: Ptr = ffi::initializer_list_begin(range3_2);
                                let end3_2: Ptr = ffi::initializer_list_end(range3_2);
                                while begin3_2 != end3_2 {
                                    {
                                        let n_2: i32 = *begin3_2.cast::<i32>();
                                        {
                                            {
                                                let tmp_72 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_append(
                                                    row_6,
                                                    tmp_72.create(|dst| {
                                                        ffi::init_value_4(dst, n_2);
                                                    }),
                                                );
                                            }
                                        }
                                    }
                                    begin3_2 = begin3_2.wrapping_offset((1i32 as isize) * 4);
                                }
                            }
                            ffi::value_append(ffi::value_at(data, c_text(c"teams")), row_6);
                        }
                    }
                    ffi::rb_tree_const_iterator_next_4(begin2_9);
                }
            }
        }
        ffi::init_value_8(output, data);
        output
    }
}

// MatchScore::ValidSave
pub(crate) unsafe extern "C" fn match_score_valid_save(data: Ptr) -> bool {
    unsafe {
        if ffi::value_is_null(data) {
            return true;
        }
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((((((((((!ffi::value_is_object(data)
                || !(ffi::pv_p_rules_valid_timers(ffi::value_at_3(
                    data,
                    c_text(c"timers"),
                ))))
                || !(ffi::value_is_int(ffi::value_at_3(data, c_text(c"round")))))
                || (ffi::value_as_int(ffi::value_at_3(data, c_text(c"round"))) < 1i32))
                || (ffi::value_as_int(ffi::value_at_3(data, c_text(c"round"))) > 15i32))
                || !(ffi::value_is_string(ffi::value_at_3(data, c_text(c"winner")))))
                || (view::characters(tmp.create(|dst| {
                    ffi::value_as_string(dst, ffi::value_at_3(data, c_text(c"winner")));
                }))
                .len()
                    > (256i32 as u64)))
                || !(ffi::value_is_bool(ffi::value_at_3(data, c_text(c"final")))))
                || !(ffi::value_is_object(ffi::value_at_3(data, c_text(c"players")))))
                || (ffi::value_size(ffi::value_at_3(data, c_text(c"players"))) > (256i32 as u32)))
                || !(ffi::value_is_array(ffi::value_at_3(data, c_text(c"teams")))))
                || (ffi::value_size(ffi::value_at_3(data, c_text(c"teams"))) > (256i32 as u32))
        } {
            return false;
        }
        if ffi::value_is_member(data, c_text(c"respawn_in")) {
            if !(ffi::value_is_object(ffi::value_at_3(data, c_text(c"respawn_in"))))
                || (ffi::value_size(ffi::value_at_3(data, c_text(c"respawn_in")))
                    > (4096i32 as u32))
            {
                return false;
            }
            {
                let range2: Ptr = ffi::value_at_3(data, c_text(c"respawn_in"));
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
                        let delay: Ptr = ffi::value_const_iterator_star(begin2);
                        {
                            if !ffi::value_is_numeric(delay)
                                || !((ffi::value_as_double(delay) >= (0i32 as f64))
                                    && (ffi::value_as_double(delay) <= 1.0E+8f64))
                            {
                                return false;
                            }
                        }
                    }
                    ffi::value_const_iterator_next(begin2);
                }
            }
        }
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (((ffi::value_is_member(data, c_text(c"round_shop_offered"))
                && !(ffi::value_is_bool(ffi::value_at_3(data, c_text(c"round_shop_offered")))))
                || (ffi::value_is_member(data, c_text(c"recap_elapsed"))
                    && (!(ffi::value_is_numeric(ffi::value_at_3(
                        data,
                        c_text(c"recap_elapsed"),
                    ))) || !((ffi::value_as_double(ffi::value_at_3(
                        data,
                        c_text(c"recap_elapsed"),
                    )) >= (0i32 as f64))
                        && (ffi::value_as_double(ffi::value_at_3(
                            data,
                            c_text(c"recap_elapsed"),
                        )) <= (9.0f32 as f64))))))
                || (ffi::value_is_member(data, c_text(c"pending_round_winner"))
                    && ((!(ffi::value_is_int(ffi::value_at_3(
                        data,
                        c_text(c"pending_round_winner"),
                    ))) || (ffi::value_as_int(ffi::value_at_3(
                        data,
                        c_text(c"pending_round_winner"),
                    )) < 1i32.wrapping_neg()))
                        || (ffi::value_as_int(ffi::value_at_3(
                            data,
                            c_text(c"pending_round_winner"),
                        )) > 4096i32))))
                || (ffi::value_is_member(data, c_text(c"pending_winning_slot"))
                    && (!(ffi::value_is_string(ffi::value_at_3(
                        data,
                        c_text(c"pending_winning_slot"),
                    ))) || !(ffi::value_is_member_2(
                        ffi::value_at_3(data, c_text(c"players")),
                        tmp_2.create(|dst| {
                            ffi::value_as_string(
                                dst,
                                ffi::value_at_3(data, c_text(c"pending_winning_slot")),
                            );
                        }),
                    ))))
        } {
            return false;
        }
        let valid_storage = std::pin::pin!(Storage::<1>::new(None));
        let valid = valid_storage.create(|dst| {
            {
                zero_bytes(dst, 1);
            };
        });
        if ffi::value_is_member(data, c_text(c"objectives")) {
            let obj: Ptr = ffi::value_at_3(data, c_text(c"objectives"));
            let number_storage = std::pin::pin!(Storage::<1>::new(None));
            let number = number_storage.create(|dst| {
                {
                    zero_bytes(dst, 1);
                };
            });
            if (((((!ffi::value_is_object(obj)
                || !(match_score_valid_save_number(
                    number,
                    ffi::value_at_3(obj, c_text(c"elapsed")),
                )))
                || !(match_score_valid_save_number(
                    number,
                    ffi::value_at_3(obj, c_text(c"move")),
                )))
                || !(ffi::value_is_u_int(ffi::value_at_3(obj, c_text(c"current")))))
                || (ffi::value_as_u_int(ffi::value_at_3(obj, c_text(c"current")))
                    > (256i32 as u32)))
                || !(ffi::value_is_object(ffi::value_at_3(obj, c_text(c"players")))))
                || (ffi::value_size(ffi::value_at_3(obj, c_text(c"players"))) > (256i32 as u32))
            {
                return false;
            }
            let zones: Ptr = ffi::value_at_3(obj, c_text(c"zones"));
            if !ffi::value_is_array(zones)
                || (!ffi::value_empty(zones)
                    && (ffi::value_as_u_int(ffi::value_at_3(obj, c_text(c"current")))
                        >= ffi::value_size(zones)))
            {
                return false;
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                let range2_2: Ptr = tmp_4.create(|dst| {
                    {
                        let items = tmp_3.create(|dst| {
                            {
                                zero_bytes(dst, 32);
                                *dst.add(0).cast::<Ptr>() = c_text(c"zones");
                                *dst.add(8).cast::<Ptr>() = c_text(c"blades");
                                *dst.add(16).cast::<Ptr>() = c_text(c"bases");
                                *dst.add(24).cast::<Ptr>() = c_text(c"players");
                            };
                        });
                        *dst.cast::<Ptr>() = items;
                        *dst.add(8).cast::<usize>() = 4;
                    };
                });
                let mut begin2_2: Ptr = ffi::initializer_list_begin_3(range2_2);
                let end2_2: Ptr = ffi::initializer_list_end_3(range2_2);
                while begin2_2 != end2_2 {
                    {
                        let key_value_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let key_value = key_value_storage.create(|dst| {
                            ffi::init_basic_string(dst, *begin2_2.cast::<Ptr>());
                        });
                        {
                            let rows: Ptr = ffi::value_at_5(obj, key_value);
                            if ffi::std_different_8(key_value, c_text(c"players"))
                                && (!ffi::value_is_array(rows)
                                    || (ffi::value_size(rows) > (256i32 as u32)))
                            {
                                return false;
                            }
                            {
                                let range3: Ptr = rows;
                                let begin3_storage = std::pin::pin!(Storage::<16>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    ffi::value_begin(dst, range3);
                                });
                                let end3_storage = std::pin::pin!(Storage::<16>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    ffi::value_end(dst, range3);
                                });
                                while ffi::value_iterator_base_different(begin3, end3) {
                                    {
                                        let row: Ptr = ffi::value_const_iterator_star(begin3);
                                        {
                                            let blade: bool =
                                                ffi::std_equal(key_value, c_text(c"blades"));
                                            let len: u32 = if blade {
                                                14u32
                                            } else {
                                                if ffi::std_equal(key_value, c_text(c"bases")) {
                                                    5u32
                                                } else {
                                                    8u32
                                                }
                                            };
                                            if !ffi::value_is_array(row)
                                                || (ffi::value_size(row) != len)
                                            {
                                                return false;
                                            }
                                            {
                                                let mut i: u32 = 0i32 as u32;
                                                while i < len.wrapping_sub(blade as u32) {
                                                    {
                                                        if !(match_score_valid_save_number(
                                                            number,
                                                            ffi::value_at_4(row, i),
                                                        )) {
                                                            return false;
                                                        }
                                                    }
                                                    i = i.wrapping_add(1u32);
                                                }
                                            }
                                            if {
                                                let tmp_5 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                blade
                                                    && ((!(ffi::value_is_string(ffi::value_at_6(
                                                        row, 13i32,
                                                    ))) || (view::characters(tmp_5.create(
                                                        |dst| {
                                                            ffi::value_as_string(
                                                                dst,
                                                                ffi::value_at_6(row, 13i32),
                                                            );
                                                        },
                                                    ))
                                                    .len()
                                                        > (256i32 as u64)))
                                                        || ((ffi::value_as_int(ffi::value_at_6(
                                                            row, 11i32,
                                                        )) != 0i32)
                                                            && (!(ffi::value_is_u_int(
                                                                ffi::value_at_6(row, 10i32),
                                                            )) || (ffi::value_as_u_int(
                                                                ffi::value_at_6(row, 10i32),
                                                            ) >= ffi::value_size(
                                                                zones,
                                                            )))))
                                            } {
                                                return false;
                                            }
                                        }
                                    }
                                    ffi::value_const_iterator_next(begin3);
                                }
                            }
                        }
                    }
                    begin2_2 = begin2_2.wrapping_offset((1i32 as isize) * 8);
                }
            }
        }
        {
            let range1: Ptr = ffi::value_at_3(data, c_text(c"players"));
            let begin1_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::value_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::value_end(dst, range1);
            });
            while ffi::value_iterator_base_different(begin1, end1) {
                {
                    let row_2: Ptr = ffi::value_const_iterator_star(begin1);
                    {
                        if !(match_score_valid_save_valid(valid, row_2, 8i32 as u32)) {
                            return false;
                        }
                    }
                }
                ffi::value_const_iterator_next(begin1);
            }
        }
        {
            let range1_2: Ptr = ffi::value_at_3(data, c_text(c"teams"));
            let begin1_2_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::value_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::value_end(dst, range1_2);
            });
            while ffi::value_iterator_base_different(begin1_2, end1_2) {
                {
                    let row_3: Ptr = ffi::value_const_iterator_star(begin1_2);
                    {
                        if !(match_score_valid_save_valid(valid, row_3, 4i32 as u32))
                            || (ffi::value_as_int(ffi::value_at_6(row_3, 0i32)) < 1i32)
                        {
                            return false;
                        }
                    }
                }
                ffi::value_const_iterator_next(begin1_2);
            }
        }
        true
    }
}
pub(crate) unsafe extern "C" fn match_score_valid_save_valid(
    _environment: Ptr,
    row: Ptr,
    size: u32,
) -> bool {
    unsafe {
        {
            if !ffi::value_is_array(row) || (ffi::value_size(row) != size) {
                return false;
            }
            {
                let mut i: u32 = 0i32 as u32;
                while i < size {
                    {
                        let score: bool = i == (if size == (8i32 as u32) { 6u32 } else { 1u32 });
                        if (!(ffi::value_is_int(ffi::value_at_4(row, i)))
                            || (ffi::value_as_int(ffi::value_at_4(row, i))
                                < (if score {
                                    100000000i32.wrapping_neg()
                                } else {
                                    0i32
                                })))
                            || (ffi::value_as_int(ffi::value_at_4(row, i)) > 100000000i32)
                        {
                            return false;
                        }
                    }
                    i = i.wrapping_add(1u32);
                }
            }
            true
        }
    }
}
pub(crate) unsafe extern "C" fn match_score_valid_save_number(_environment: Ptr, n: Ptr) -> bool {
    unsafe {
        ffi::value_is_numeric(n) && (ffi::std_abs_2(ffi::value_as_double(n)) <= 100000000_f64)
    }
}

// MatchScore::Restore
pub(crate) unsafe extern "C" fn match_score_restore(data: Ptr, actors: Ptr) -> bool {
    unsafe {
        if !ffi::match_score_valid_save(data) {
            return false;
        }
        if ffi::value_is_null(data)
            || !(ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()))
        {
            return true;
        }
        ffi::match_score_reset();
        ffi::pv_p_rules_restore_timers(ffi::value_at_3(data, c_text(c"timers")));
        *ffi::global_state().add(STATE_ROUND).cast::<i32>() =
            ffi::value_as_int(ffi::value_at_3(data, c_text(c"round")));
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                ffi::global_state().add(STATE_WINNER),
                tmp.create(|dst| {
                    ffi::value_as_string(dst, ffi::value_at_3(data, c_text(c"winner")));
                }),
            );
        }
        *ffi::global_state().add(STATE_FINAL).cast::<bool>() =
            ffi::value_as_bool(ffi::value_at_3(data, c_text(c"final")));
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *ffi::global_state().add(STATE_FINISHED).cast::<f32>() =
                crate::internal::timer::GAME.wall_time.get()
                    - ffi::value_as_float(tmp_3.create(|dst| {
                        ffi::value_get(
                            dst,
                            data,
                            c_text(c"recap_elapsed"),
                            tmp_2.create(|dst| {
                                ffi::init_value_6(dst, 0.0f32 as f64);
                            }),
                        );
                    }));
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *ffi::global_state()
                .add(STATE_ROUND_SHOP_OFFERED)
                .cast::<bool>() = ffi::value_as_bool(tmp_5.create(|dst| {
                ffi::value_get(
                    dst,
                    data,
                    c_text(c"round_shop_offered"),
                    tmp_4.create(|dst| {
                        ffi::init_value_5(dst, ffi::friendly_progression_shop_open());
                    }),
                );
            }));
        }
        *ffi::global_state().add(STATE_PENDING_FINISH).cast::<bool>() =
            !(view::characters(ffi::global_state().add(STATE_WINNER)).is_empty())
                && ffi::value_is_member(data, c_text(c"pending_round_winner"));
        {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *ffi::global_state().add(STATE_ROUND_WINNER).cast::<i32>() =
                ffi::value_as_int(tmp_7.create(|dst| {
                    ffi::value_get(
                        dst,
                        data,
                        c_text(c"pending_round_winner"),
                        tmp_6.create(|dst| {
                            ffi::init_value_4(dst, 1i32.wrapping_neg());
                        }),
                    );
                }));
        }
        {
            let range1: Ptr = ffi::value_at_3(data, c_text(c"teams"));
            let begin1_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::value_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::value_end(dst, range1);
            });
            while ffi::value_iterator_base_different(begin1, end1) {
                {
                    let row: Ptr = ffi::value_const_iterator_star(begin1);
                    {
                        let mut team: i32 = ffi::value_as_int(ffi::value_at_6(row, 0i32));
                        *(ffi::map_at_2(
                            ffi::global_state().add(STATE_ROUND_POINTS),
                            (&raw mut team).cast::<u8>(),
                        ))
                        .cast::<i32>() = ffi::value_as_int(ffi::value_at_6(row, 1i32));
                        *(ffi::map_at_2(
                            ffi::global_state().add(STATE_ROUND_WINS),
                            (&raw mut team).cast::<u8>(),
                        ))
                        .cast::<i32>() = ffi::value_as_int(ffi::value_at_6(row, 2i32));
                        *(ffi::map_at_2(
                            ffi::global_state().add(STATE_TEAM_CAPTURES),
                            (&raw mut team).cast::<u8>(),
                        ))
                        .cast::<i32>() = ffi::value_as_int(ffi::value_at_6(row, 3i32));
                    }
                }
                ffi::value_const_iterator_next(begin1);
            }
        }
        if ffi::value_is_member(data, c_text(c"objectives")) {
            let obj: Ptr = ffi::value_at_3(data, c_text(c"objectives"));
            let game: Ptr = ffi::global_state().add(STATE_GAME);
            *ffi::global_state().add(STATE_SAVED_ELAPSED).cast::<f32>() =
                ffi::value_as_float(ffi::value_at_3(obj, c_text(c"elapsed")));
            *game.add(OBJECTIVES_MOVE).cast::<f32>() =
                ffi::value_as_float(ffi::value_at_3(obj, c_text(c"move")));
            *game.add(OBJECTIVES_CURRENT).cast::<i32>() =
                ffi::value_as_int(ffi::value_at_3(obj, c_text(c"current")));
            let pos_storage = std::pin::pin!(Storage::<1>::new(None));
            let pos = pos_storage.create(|dst| {
                {
                    zero_bytes(dst, 1);
                };
            });
            if ffi::match_score_anonymous_namespace_mode(c_text(c"assault")) {
                {
                    let range3: Ptr = ffi::value_at_3(obj, c_text(c"bases"));
                    let begin3_storage = std::pin::pin!(Storage::<16>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        ffi::value_begin(dst, range3);
                    });
                    let end3_storage = std::pin::pin!(Storage::<16>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        ffi::value_end(dst, range3);
                    });
                    while ffi::value_iterator_base_different(begin3, end3) {
                        {
                            let b: Ptr = ffi::value_const_iterator_star(begin3);
                            {
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<20>::new(None));
                                    ffi::vector_push_back_7(
                                        ffi::global_state().add(STATE_BASES),
                                        tmp_8.create(|dst| {
                                            {
                                                zero_bytes(dst, 20);
                                                *dst.add(BASE_TEAM).cast::<i32>() =
                                                    ffi::value_as_int(ffi::value_at_6(b, 3i32));
                                                match_score_restore_pos(dst.add(BASE_POS), pos, b);
                                                *dst.add(BASE_RADIUS).cast::<f32>() =
                                                    ffi::value_as_float(ffi::value_at_6(b, 4i32));
                                            };
                                        }),
                                    );
                                }
                            }
                        }
                        ffi::value_const_iterator_next(begin3);
                    }
                }
            }
            {
                let range2: Ptr = ffi::value_at_3(obj, c_text(c"zones"));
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
                        let z: Ptr = ffi::value_const_iterator_star(begin2);
                        {
                            {
                                let tmp_9 = std::pin::pin!(Storage::<32>::new(None));
                                ffi::vector_push_back_6(
                                    game.add(OBJECTIVES_ZONES),
                                    tmp_9.create(|dst| {
                                        {
                                            zero_bytes(dst, 32);
                                            match_score_restore_pos(dst.add(ZONE_POS), pos, z);
                                            *dst.add(ZONE_OWNER).cast::<i32>() =
                                                ffi::value_as_int(ffi::value_at_6(z, 3i32));
                                            *dst.add(ZONE_CLAIMANT).cast::<i32>() =
                                                ffi::value_as_int(ffi::value_at_6(z, 4i32));
                                            *dst.add(ZONE_PROGRESS).cast::<f32>() =
                                                ffi::value_as_float(ffi::value_at_6(z, 5i32));
                                            *dst.add(ZONE_RADIUS).cast::<f32>() =
                                                ffi::value_as_float(ffi::value_at_6(z, 6i32));
                                            *dst.add(ZONE_LOCKED).cast::<bool>() =
                                                ffi::value_as_int(ffi::value_at_6(z, 7i32)) != 0i32;
                                        };
                                    }),
                                );
                            }
                        }
                    }
                    ffi::value_const_iterator_next(begin2);
                }
            }
            {
                let range2_2: Ptr = ffi::value_at_3(obj, c_text(c"blades"));
                let begin2_2_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::value_begin(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<16>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::value_end(dst, range2_2);
                });
                while ffi::value_iterator_base_different(begin2_2, end2_2) {
                    {
                        let row_2: Ptr = ffi::value_const_iterator_star(begin2_2);
                        {
                            let b_2_storage = std::pin::pin!(Storage::<60>::new(None));
                            let b_2 = b_2_storage.create(|dst| {
                                ffi::init_blade(dst);
                            });
                            {
                                let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_10.create(|dst| {
                                    match_score_restore_pos(dst, pos, row_2);
                                }))
                                .store(b_2.add(BLADE_HOME));
                            }
                            {
                                let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_11.create(|dst| {
                                    (view::Components::<3>([
                                        ffi::value_as_float(ffi::value_at_6(row_2, 3i32)),
                                        ffi::value_as_float(ffi::value_at_6(row_2, 4i32)),
                                        ffi::value_as_float(ffi::value_at_6(row_2, 5i32)),
                                    ]))
                                    .store(dst);
                                }))
                                .store(b_2.add(BLADE_POS));
                            }
                            *b_2.add(BLADE_TIMER).cast::<f32>() =
                                ffi::value_as_float(ffi::value_at_6(row_2, 6i32));
                            *b_2.add(BLADE_ARMING).cast::<f32>() =
                                ffi::value_as_float(ffi::value_at_6(row_2, 7i32));
                            *b_2.add(BLADE_DISARMING).cast::<f32>() =
                                ffi::value_as_float(ffi::value_at_6(row_2, 8i32));
                            *b_2.add(BLADE_TEAM).cast::<i32>() =
                                ffi::value_as_int(ffi::value_at_6(row_2, 9i32));
                            *b_2.add(BLADE_TARGET).cast::<i32>() =
                                ffi::value_as_int(ffi::value_at_6(row_2, 10i32));
                            *b_2.add(BLADE_PLANTED).cast::<bool>() =
                                ffi::value_as_int(ffi::value_at_6(row_2, 11i32)) != 0i32;
                            *b_2.add(BLADE_MOVED).cast::<bool>() =
                                ffi::value_as_int(ffi::value_at_6(row_2, 12i32)) != 0i32;
                            {
                                let tmp_12 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
                                let range3_2: Ptr = tmp_12.create(|dst| {
                                    ffi::online_get_lobby_slots(
                                        dst,
                                        ffi::match_score_anonymous_namespace_net(),
                                    );
                                });
                                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_2 = begin3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<104>(range3_2).first);
                                });
                                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_2 = end3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<104>(range3_2).last);
                                });
                                while view::cursor(begin3_2) != view::cursor(end3_2) {
                                    {
                                        let slot_2: Ptr = view::cursor(begin3_2);
                                        {
                                            if {
                                                let tmp_13 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::std_equal_5(
                                                    slot_2.add(LOBBY_SLOT_UID),
                                                    tmp_13.create(|dst| {
                                                        ffi::value_as_string(
                                                            dst,
                                                            ffi::value_at_6(row_2, 13i32),
                                                        );
                                                    }),
                                                )
                                            } {
                                                *b_2.add(BLADE_PLANTED_BY).cast::<i32>() =
                                                    *slot_2.add(LOBBY_SLOT_ID).cast::<u32>() as i32;
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_2, 104);
                                }
                            }
                            ffi::vector_push_back_8(game.add(OBJECTIVES_BLADES), b_2);
                        }
                    }
                    ffi::value_const_iterator_next(begin2_2);
                }
            }
            {
                let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
                let range2_3: Ptr = tmp_14.create(|dst| {
                    ffi::online_get_lobby_slots(dst, ffi::match_score_anonymous_namespace_net());
                });
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<104>(range2_3).first);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<104>(range2_3).last);
                });
                while view::cursor(begin2_3) != view::cursor(end2_3) {
                    'body_6: {
                        let slot_3: Ptr = view::cursor(begin2_3);
                        {
                            let row_3: Ptr = ffi::value_at_5(
                                ffi::value_at_3(obj, c_text(c"players")),
                                slot_3.add(LOBBY_SLOT_UID),
                            );
                            if ffi::value_is_null(row_3) {
                                break 'body_6;
                            }
                            let mut id: i32 = *slot_3.add(LOBBY_SLOT_ID).cast::<u32>() as i32;
                            let mut team_2: i32 = ffi::value_as_int(ffi::value_at_6(row_3, 2i32));
                            *(ffi::map_at_2(
                                game.add(OBJECTIVES_POINTS),
                                (&raw mut id).cast::<u8>(),
                            ))
                            .cast::<i32>() = ffi::value_as_int(ffi::value_at_6(row_3, 0i32));
                            *(ffi::map_at_2(
                                game.add(OBJECTIVES_STREAKS),
                                (&raw mut id).cast::<u8>(),
                            ))
                            .cast::<i32>() = ffi::value_as_int(ffi::value_at_6(row_3, 1i32));
                            if !(ffi::online_is_free_for_all(
                                ffi::match_score_anonymous_namespace_net(),
                            )) {
                                *(ffi::map_at_2(
                                    game.add(OBJECTIVES_CONVERSIONS),
                                    (&raw mut id).cast::<u8>(),
                                ))
                                .cast::<i32>() = team_2;
                            }
                            if ffi::value_as_int(ffi::value_at_6(row_3, 3i32)) != 0i32 {
                                *(ffi::map_at_2(
                                    game.add(OBJECTIVES_VIP),
                                    (&raw mut team_2).cast::<u8>(),
                                ))
                                .cast::<i32>() = id;
                            }
                            if ffi::value_as_int(ffi::value_at_6(row_3, 4i32)) != 0i32 {
                                *game.add(OBJECTIVES_JUG).cast::<i32>() = id;
                            }
                            if ffi::value_as_int(ffi::value_at_6(row_3, 5i32)) != 0i32 {
                                {
                                    let tmp_15 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_15.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            game.add(OBJECTIVES_ALPHAS),
                                            (&raw mut id).cast::<u8>(),
                                        );
                                    });
                                }
                            }
                            if ffi::value_as_int(ffi::value_at_6(row_3, 6i32)) != 0i32 {
                                {
                                    let tmp_16 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_16.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            game.add(OBJECTIVES_LAST_BONUS),
                                            (&raw mut id).cast::<u8>(),
                                        );
                                    });
                                }
                            }
                            if ffi::value_as_int(ffi::value_at_6(row_3, 7i32)) != 0i32 {
                                *game.add(OBJECTIVES_FIRST_INFECTED).cast::<i32>() = id;
                            }
                        }
                    }
                    view::advance_cursor(begin2_3, 104);
                }
            }
        }
        {
            let tmp_17 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
            let range1_2: Ptr = tmp_17.create(|dst| {
                ffi::online_get_lobby_slots(dst, ffi::match_score_anonymous_namespace_net());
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
                'body_7: {
                    let slot_4: Ptr = view::cursor(begin1_2);
                    {
                        if !(ffi::value_is_member_2(
                            ffi::value_at_3(data, c_text(c"players")),
                            slot_4.add(LOBBY_SLOT_UID),
                        )) {
                            break 'body_7;
                        }
                        if {
                            let tmp_18 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_equal(
                                ffi::value_at_3(data, c_text(c"pending_winning_slot")),
                                tmp_18.create(|dst| {
                                    ffi::init_value_3(dst, slot_4.add(LOBBY_SLOT_UID));
                                }),
                            )
                        } {
                            *ffi::global_state().add(STATE_ROUND_WINNER).cast::<i32>() =
                                *slot_4.add(LOBBY_SLOT_ID).cast::<u32>() as i32;
                        }
                        let r: Ptr = ffi::value_at_5(
                            ffi::value_at_3(data, c_text(c"players")),
                            slot_4.add(LOBBY_SLOT_UID),
                        );
                        {
                            let tmp_19 = std::pin::pin!(Storage::<20>::new(None));
                            ffi::stats_assign(
                                ffi::map_at_7(
                                    ffi::global_state().add(STATE_SCORES),
                                    slot_4.add(LOBBY_SLOT_ID),
                                ),
                                tmp_19.create(|dst| {
                                    {
                                        zero_bytes(dst, 20);
                                        *dst.add(STATS_KILLS).cast::<i32>() =
                                            ffi::value_as_int(ffi::value_at_6(r, 0i32));
                                        *dst.add(STATS_DEATHS).cast::<i32>() =
                                            ffi::value_as_int(ffi::value_at_6(r, 1i32));
                                        *dst.add(STATS_ASSISTS).cast::<i32>() =
                                            ffi::value_as_int(ffi::value_at_6(r, 2i32));
                                        *dst.add(STATS_CAPTURES).cast::<i32>() =
                                            ffi::value_as_int(ffi::value_at_6(r, 3i32));
                                        *dst.add(STATS_RETURNS).cast::<i32>() =
                                            ffi::value_as_int(ffi::value_at_6(r, 4i32));
                                    };
                                }),
                            );
                        }
                        *(ffi::map_at_8(
                            ffi::global_state().add(STATE_ROUND_DEATHS),
                            slot_4.add(LOBBY_SLOT_ID),
                        ))
                        .cast::<i32>() = ffi::value_as_int(ffi::value_at_6(r, 5i32));
                        if ffi::online_is_free_for_all(ffi::match_score_anonymous_namespace_net()) {
                            {
                                let tmp_20 = std::pin::pin!(Storage::<4>::new(None));
                                *(ffi::map_at(
                                    ffi::global_state().add(STATE_ROUND_POINTS),
                                    tmp_20.put(*slot_4.add(LOBBY_SLOT_ID).cast::<u32>() as i32),
                                ))
                                .cast::<i32>() = ffi::value_as_int(ffi::value_at_6(r, 6i32));
                            }
                            {
                                let tmp_21 = std::pin::pin!(Storage::<4>::new(None));
                                *(ffi::map_at(
                                    ffi::global_state().add(STATE_ROUND_WINS),
                                    tmp_21.put(*slot_4.add(LOBBY_SLOT_ID).cast::<u32>() as i32),
                                ))
                                .cast::<i32>() = ffi::value_as_int(ffi::value_at_6(r, 7i32));
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 104);
            }
        }
        {
            let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1_3: Ptr = tmp_22.create(|dst| {
                ffi::match_score_anonymous_namespace_roster(dst);
            });
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                'body_8: {
                    let seat: Ptr = view::cursor(begin1_3);
                    {
                        let slot_5: Ptr = ffi::online_get_lobby_slot(
                            ffi::match_score_anonymous_namespace_net(),
                            *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                        );
                        if slot_5.is_null()
                            || !(ffi::value_is_member_2(
                                ffi::value_at_3(data, c_text(c"players")),
                                slot_5.add(LOBBY_SLOT_UID),
                            ))
                        {
                            break 'body_8;
                        }
                        // A previously empty slot can have scores from a disconnected fighter.
                        // A new occupant still needs a legal deployment if no body was saved.
                        if {
                            let tmp_23 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_24 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            !ffi::value_is_null(actors)
                                && !(ffi::value_is_member_2(
                                    actors,
                                    tmp_24.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"seat"),
                                            tmp_23.create(|dst| {
                                                ffi::std_to_string(
                                                    dst,
                                                    *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                                );
                                            }),
                                        );
                                    }),
                                ))
                        } {
                            break 'body_8;
                        }
                        let a: Ptr = ffi::match_score_anonymous_namespace_actor(
                            *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if a.is_null() || !(*a.add(OBJECT_ENABLED).cast::<bool>()) {
                            break 'body_8;
                        }
                        let life: Ptr = ffi::map_at_4(
                            ffi::global_state().add(STATE_LIVES),
                            seat.add(PLAYER_STATE_PLAYER_ID),
                        );
                        *life.add(LIFE_AVATAR).cast::<i32>() =
                            *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                        view::Components::<3>::load(a.add(MOVEMENT_OBJECT_POSITION))
                            .store(life.add(LIFE_SPAWN));
                        {
                            let tmp_25 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *life.add(LIFE_DOWN).cast::<bool>() =
                                ffi::movement_object_as_get_int_var(
                                    a,
                                    tmp_25.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"knocked_out"));
                                    }),
                                ) != 0i32;
                        }
                        if *life.add(LIFE_DOWN).cast::<bool>() {
                            {
                                let tmp_26 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_26.create(|dst| {
                                    ffi::set_insert_2(
                                        dst,
                                        ffi::global_state().add(STATE_DEFEATED),
                                        seat.add(PLAYER_STATE_OBJECT_ID),
                                    );
                                });
                            }
                            {
                                let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_28 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_29 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                *life.add(LIFE_SPAWN_AT).cast::<f32>() =
                                    crate::internal::timer::GAME.time.get()
                                        + (if ffi::value_is_object(ffi::value_at_3(
                                            data,
                                            c_text(c"respawn_in"),
                                        )) {
                                            ffi::value_as_float(tmp_29.create(|dst| {
                                                ffi::value_get_2(
                                                    dst,
                                                    ffi::value_at_3(data, c_text(c"respawn_in")),
                                                    slot_5.add(LOBBY_SLOT_UID),
                                                    tmp_28.create(|dst| {
                                                        ffi::init_value_4(
                                                            dst,
                                                            ffi::pv_p_rules_rule(tmp_27.create(
                                                                |dst| {
                                                                    ffi::init_basic_string(
                                                                        dst,
                                                                        c_text(c"respawn"),
                                                                    );
                                                                },
                                                            )),
                                                        );
                                                    }),
                                                );
                                            }))
                                        } else {
                                            ffi::pv_p_rules_rule(tmp_30.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"respawn"));
                                            })) as f32
                                        });
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_3, 72);
            }
        }
        ffi::match_score_anonymous_namespace_publish();
        true
    }
}
pub(crate) unsafe extern "C" fn match_score_restore_pos(
    output: Ptr,
    _environment: Ptr,
    row: Ptr,
) -> Ptr {
    unsafe {
        {
            (view::Components::<3>([
                ffi::value_as_float(ffi::value_at_6(row, 0i32)),
                ffi::value_as_float(ffi::value_at_6(row, 1i32)),
                ffi::value_as_float(ffi::value_at_6(row, 2i32)),
            ]))
            .store(output);
            output
        }
    }
}

// MatchScore::Reset
pub(crate) unsafe extern "C" fn match_score_reset() {
    unsafe {
        storage::reset();
        ffi::pv_p_rules_reset();
    }
}

// MatchScore::Results
pub(crate) unsafe extern "C" fn match_score_results() -> bool {
    unsafe {
        ((!(view::characters(ffi::global_state().add(STATE_WINNER)).is_empty())
            && ffi::match_score_anonymous_namespace_playing())
            && !ffi::friendly_progression_competitive_intermission_open())
            && ((crate::internal::timer::GAME.wall_time.get()
                - *ffi::global_state().add(STATE_FINISHED).cast::<f32>())
                >= 3_f32)
    }
}

// MatchScore::Defeat
pub(crate) unsafe extern "C" fn match_score_defeat(
    victim: i32,
    killer: i32,
    assists: Ptr,
    kind: i32,
) {
    unsafe {
        if !ffi::match_score_anonymous_namespace_playing()
            || !(ffi::online_is_local_avatar(ffi::match_score_anonymous_namespace_net(), victim))
        {
            return;
        }
        if !(ffi::online_is_active(ffi::match_score_anonymous_namespace_net()))
            || ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net())
        {
            ffi::match_score_anonymous_namespace_apply(victim, killer, assists, kind);
            return;
        }
        let m_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let m = m_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"action")),
                tmp.create(|dst| {
                    ffi::init_value_2(dst, c_text(c"match_defeat"));
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"victim")),
                tmp_2.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        ffi::online_get_original_id(
                            ffi::match_score_anonymous_namespace_net(),
                            victim,
                        ),
                    );
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"round")),
                tmp_3.create(|dst| {
                    ffi::init_value_4(dst, *ffi::global_state().add(STATE_ROUND).cast::<i32>());
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"kind")),
                tmp_4.create(|dst| {
                    ffi::init_value_4(dst, kind);
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"killer")),
                tmp_5.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        if killer < 0i32 {
                            1i32.wrapping_neg()
                        } else {
                            ffi::online_get_original_id(
                                ffi::match_score_anonymous_namespace_net(),
                                killer,
                            )
                        },
                    );
                }),
            );
        }
        {
            let range1: Ptr = assists;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let id: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        if id >= 0i32 {
                            {
                                let tmp_6 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    ffi::value_at(m, c_text(c"assists")),
                                    tmp_6.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            ffi::online_get_original_id(
                                                ffi::match_score_anonymous_namespace_net(),
                                                id,
                                            ),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_send(
                ffi::match_score_anonymous_namespace_net(),
                tmp_8.create(|dst| {
                    ffi::fast_writer_write(dst, m);
                }),
            );
        }
    }
}

// MatchScore::Recover
pub(crate) unsafe extern "C" fn match_score_recover(mut victim: i32) {
    unsafe {
        if !ffi::match_score_anonymous_namespace_playing()
            || !(ffi::online_is_local_avatar(ffi::match_score_anonymous_namespace_net(), victim))
        {
            return;
        }
        if !(ffi::online_is_client(ffi::match_score_anonymous_namespace_net())) {
            ffi::set_erase(
                ffi::global_state().add(STATE_DEFEATED),
                (&raw mut victim).cast::<u8>(),
            );
            return;
        }
        let m_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let m = m_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"action")),
                tmp.create(|dst| {
                    ffi::init_value_2(dst, c_text(c"match_recover"));
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"victim")),
                tmp_2.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        ffi::online_get_original_id(
                            ffi::match_score_anonymous_namespace_net(),
                            victim,
                        ),
                    );
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(m, c_text(c"round")),
                tmp_3.create(|dst| {
                    ffi::init_value_4(dst, *ffi::global_state().add(STATE_ROUND).cast::<i32>());
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_send(
                ffi::match_score_anonymous_namespace_net(),
                tmp_5.create(|dst| {
                    ffi::fast_writer_write(dst, m);
                }),
            );
        }
    }
}

// MatchScore::Receive
pub(crate) unsafe extern "C" fn match_score_receive(peer: u32, m: Ptr) {
    unsafe {
        if !ffi::match_score_anonymous_namespace_playing() {
            return;
        }
        let round_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let round = {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            round_storage.create(|dst| {
                ffi::value_get(
                    dst,
                    m,
                    c_text(c"round"),
                    tmp.create(|dst| {
                        ffi::init_value_4(dst, 1i32);
                    }),
                );
            })
        };
        if !ffi::value_is_int(round)
            || ((ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net())
                && ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()))
                && (ffi::value_as_int(round)
                    != *ffi::global_state().add(STATE_ROUND).cast::<i32>()))
        {
            return;
        }
        if {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            (ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net())
                && ffi::value_equal(
                    ffi::value_at_3(m, c_text(c"action")),
                    tmp_2.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"match_recover"));
                    }),
                ))
                && ffi::value_is_int(ffi::value_at_3(m, c_text(c"victim")))
        } {
            let mut victim: i32 = ffi::online_get_object_id(
                ffi::match_score_anonymous_namespace_net(),
                ffi::value_as_int(ffi::value_at_3(m, c_text(c"victim"))),
            );
            if ffi::online_get_avatar_owner(ffi::match_score_anonymous_namespace_net(), victim)
                == peer
            {
                ffi::set_erase(
                    ffi::global_state().add(STATE_DEFEATED),
                    (&raw mut victim).cast::<u8>(),
                );
            }
            return;
        }
        if {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ((ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net())
                && ffi::value_equal(
                    ffi::value_at_3(m, c_text(c"action")),
                    tmp_3.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"match_defeat"));
                    }),
                ))
                && ffi::value_is_int(ffi::value_at_3(m, c_text(c"victim"))))
                && ffi::value_is_int(ffi::value_at_3(m, c_text(c"killer")))
        } {
            let victim_2: i32 = ffi::online_get_object_id(
                ffi::match_score_anonymous_namespace_net(),
                ffi::value_as_int(ffi::value_at_3(m, c_text(c"victim"))),
            );
            if ((ffi::online_get_avatar_owner(
                ffi::match_score_anonymous_namespace_net(),
                victim_2,
            ) != peer)
                || (!(ffi::value_is_null(ffi::value_at_3(m, c_text(c"assists"))))
                    && !(ffi::value_is_array(ffi::value_at_3(m, c_text(c"assists"))))))
                || (ffi::value_size(ffi::value_at_3(m, c_text(c"assists"))) > (256i32 as u32))
            {
                return;
            }
            let ids_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let ids = ids_storage.create(|dst| {
                ffi::init_vector_4(dst);
            });
            {
                let range2: Ptr = ffi::value_at_3(m, c_text(c"assists"));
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
                        let a: Ptr = ffi::value_const_iterator_star(begin2);
                        {
                            if ffi::value_is_int(a) {
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_2(
                                        ids,
                                        tmp_4.put(ffi::online_get_object_id(
                                            ffi::match_score_anonymous_namespace_net(),
                                            ffi::value_as_int(a),
                                        )),
                                    );
                                }
                            }
                        }
                    }
                    ffi::value_const_iterator_next(begin2);
                }
            }
            let kind: i32 = if ffi::value_is_int(ffi::value_at_3(m, c_text(c"kind"))) {
                ffi::value_as_int(ffi::value_at_3(m, c_text(c"kind")))
            } else {
                0i32
            };
            ffi::match_score_anonymous_namespace_apply(
                victim_2,
                ffi::online_get_object_id(
                    ffi::match_score_anonymous_namespace_net(),
                    ffi::value_as_int(ffi::value_at_3(m, c_text(c"killer"))),
                ),
                ids,
                if (kind >= 0i32) && (kind <= 5i32) {
                    kind
                } else {
                    0i32
                },
            );
        } else {
            if {
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                (ffi::online_is_client(ffi::match_score_anonymous_namespace_net())
                    && (peer == (0i32 as u32)))
                    && ffi::value_equal(
                        ffi::value_at_3(m, c_text(c"action")),
                        tmp_5.create(|dst| {
                            ffi::init_value_2(dst, c_text(c"match_scores"));
                        }),
                    )
            } {
                let winner_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let winner = winner_storage.create(|dst| {
                    ffi::value_as_string(dst, ffi::value_at_3(m, c_text(c"winner")));
                });
                if (ffi::value_as_int(round) != *ffi::global_state().add(STATE_ROUND).cast::<i32>())
                    || ffi::std_different_11(winner, ffi::global_state().add(STATE_WINNER))
                {
                    *ffi::global_state().add(STATE_FINISHED).cast::<f32>() =
                        crate::internal::timer::GAME.wall_time.get();
                }
                ffi::basic_string_assign_3(ffi::global_state().add(STATE_WINNER), winner);
                *ffi::global_state().add(STATE_ROUND).cast::<i32>() = ffi::value_as_int(round);
                {
                    let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    *ffi::global_state().add(STATE_FINAL).cast::<bool>() =
                        ffi::value_as_bool(tmp_7.create(|dst| {
                            ffi::value_get(
                                dst,
                                m,
                                c_text(c"final"),
                                tmp_6.create(|dst| {
                                    ffi::init_value_5(dst, false);
                                }),
                            );
                        }));
                }
                {
                    let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    *ffi::global_state().add(STATE_INITIALIZED).cast::<bool>() =
                        ffi::value_as_bool(tmp_9.create(|dst| {
                            ffi::value_get(
                                dst,
                                m,
                                c_text(c"live"),
                                tmp_8.create(|dst| {
                                    ffi::init_value_5(dst, false);
                                }),
                            );
                        }));
                }
                {
                    let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    *ffi::global_state().add(STATE_TEAMS_READY).cast::<bool>() =
                        ffi::value_as_bool(tmp_11.create(|dst| {
                            ffi::value_get(
                                dst,
                                m,
                                c_text(c"teams_ready"),
                                tmp_10.create(|dst| {
                                    ffi::init_value_5(dst, false);
                                }),
                            );
                        }));
                }
                {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        ffi::global_state().add(STATE_OBJECTIVE),
                        tmp_12.create(|dst| {
                            ffi::value_as_string(dst, ffi::value_at_3(m, c_text(c"objective")));
                        }),
                    );
                }
                ffi::value_assign(
                    ffi::global_state().add(STATE_GAME).add(OBJECTIVES_MARKERS),
                    ffi::value_at_3(m, c_text(c"markers")),
                );
                ffi::map_clear_2(ffi::global_state().add(STATE_ROUND_POINTS));
                ffi::map_clear_2(ffi::global_state().add(STATE_ROUND_WINS));
                ffi::map_clear_2(ffi::global_state().add(STATE_TEAM_CAPTURES));
                {
                    let range3: Ptr = ffi::value_at_3(m, c_text(c"teams"));
                    let begin3_storage = std::pin::pin!(Storage::<16>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        ffi::value_begin(dst, range3);
                    });
                    let end3_storage = std::pin::pin!(Storage::<16>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        ffi::value_end(dst, range3);
                    });
                    while ffi::value_iterator_base_different(begin3, end3) {
                        {
                            let row: Ptr = ffi::value_const_iterator_star(begin3);
                            {
                                {
                                    let tmp_13 = std::pin::pin!(Storage::<4>::new(None));
                                    *(ffi::map_at(
                                        ffi::global_state().add(STATE_ROUND_POINTS),
                                        tmp_13.put(ffi::value_as_int(ffi::value_at_6(row, 0i32))),
                                    ))
                                    .cast::<i32>() = ffi::value_as_int(ffi::value_at_6(row, 1i32));
                                }
                            }
                        }
                        ffi::value_const_iterator_next(begin3);
                    }
                }
                {
                    let range3_2: Ptr = ffi::value_at_3(m, c_text(c"wins"));
                    let begin3_2_storage = std::pin::pin!(Storage::<16>::new(None));
                    let begin3_2 = begin3_2_storage.create(|dst| {
                        ffi::value_begin(dst, range3_2);
                    });
                    let end3_2_storage = std::pin::pin!(Storage::<16>::new(None));
                    let end3_2 = end3_2_storage.create(|dst| {
                        ffi::value_end(dst, range3_2);
                    });
                    while ffi::value_iterator_base_different(begin3_2, end3_2) {
                        {
                            let row_2: Ptr = ffi::value_const_iterator_star(begin3_2);
                            {
                                {
                                    let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                                    *(ffi::map_at(
                                        ffi::global_state().add(STATE_ROUND_WINS),
                                        tmp_14.put(ffi::value_as_int(ffi::value_at_6(row_2, 0i32))),
                                    ))
                                    .cast::<i32>() =
                                        ffi::value_as_int(ffi::value_at_6(row_2, 1i32));
                                }
                            }
                        }
                        ffi::value_const_iterator_next(begin3_2);
                    }
                }
                {
                    let range3_3: Ptr = ffi::value_at_3(m, c_text(c"captures"));
                    let begin3_3_storage = std::pin::pin!(Storage::<16>::new(None));
                    let begin3_3 = begin3_3_storage.create(|dst| {
                        ffi::value_begin(dst, range3_3);
                    });
                    let end3_3_storage = std::pin::pin!(Storage::<16>::new(None));
                    let end3_3 = end3_3_storage.create(|dst| {
                        ffi::value_end(dst, range3_3);
                    });
                    while ffi::value_iterator_base_different(begin3_3, end3_3) {
                        {
                            let row_3: Ptr = ffi::value_const_iterator_star(begin3_3);
                            {
                                {
                                    let tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                                    *(ffi::map_at(
                                        ffi::global_state().add(STATE_TEAM_CAPTURES),
                                        tmp_15.put(ffi::value_as_int(ffi::value_at_6(row_3, 0i32))),
                                    ))
                                    .cast::<i32>() =
                                        ffi::value_as_int(ffi::value_at_6(row_3, 1i32));
                                }
                            }
                        }
                        ffi::value_const_iterator_next(begin3_3);
                    }
                }
                ffi::deque_clear(ffi::global_state().add(STATE_FEED));
                {
                    let range3_4: Ptr = ffi::value_at_3(m, c_text(c"feed"));
                    let begin3_4_storage = std::pin::pin!(Storage::<16>::new(None));
                    let begin3_4 = begin3_4_storage.create(|dst| {
                        ffi::value_begin(dst, range3_4);
                    });
                    let end3_4_storage = std::pin::pin!(Storage::<16>::new(None));
                    let end3_4 = end3_4_storage.create(|dst| {
                        ffi::value_end(dst, range3_4);
                    });
                    while ffi::value_iterator_base_different(begin3_4, end3_4) {
                        {
                            let line: Ptr = ffi::value_const_iterator_star(begin3_4);
                            {
                                {
                                    let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::deque_emplace_back_3(
                                        ffi::global_state().add(STATE_FEED),
                                        crate::internal::timer::GAME.wall_time.get()
                                            - ffi::value_as_float(ffi::value_at_6(line, 0i32)),
                                        tmp_17.create(|dst| {
                                            ffi::value_as_string(dst, ffi::value_at_6(line, 1i32));
                                        }),
                                    );
                                }
                            }
                        }
                        ffi::value_const_iterator_next(begin3_4);
                    }
                }
                {
                    let range3_5: Ptr = ffi::value_at_3(m, c_text(c"rows"));
                    let begin3_5_storage = std::pin::pin!(Storage::<16>::new(None));
                    let begin3_5 = begin3_5_storage.create(|dst| {
                        ffi::value_begin(dst, range3_5);
                    });
                    let end3_5_storage = std::pin::pin!(Storage::<16>::new(None));
                    let end3_5 = end3_5_storage.create(|dst| {
                        ffi::value_end(dst, range3_5);
                    });
                    while ffi::value_iterator_base_different(begin3_5, end3_5) {
                        'body_6: {
                            let row_4: Ptr = ffi::value_const_iterator_star(begin3_5);
                            {
                                if ffi::value_size(row_4) < (5i32 as u32) {
                                    break 'body_6;
                                }
                                {
                                    let tmp_18 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_19 = std::pin::pin!(Storage::<20>::new(None));
                                    ffi::stats_assign(
                                        ffi::map_at_9(
                                            ffi::global_state().add(STATE_SCORES),
                                            tmp_18.put(ffi::value_as_u_int(ffi::value_at_6(
                                                row_4, 0i32,
                                            ))),
                                        ),
                                        tmp_19.create(|dst| {
                                            {
                                                zero_bytes(dst, 20);
                                                *dst.add(STATS_KILLS).cast::<i32>() =
                                                    ffi::value_as_int(ffi::value_at_6(row_4, 1i32));
                                                *dst.add(STATS_DEATHS).cast::<i32>() =
                                                    ffi::value_as_int(ffi::value_at_6(row_4, 2i32));
                                                *dst.add(STATS_ASSISTS).cast::<i32>() =
                                                    ffi::value_as_int(ffi::value_at_6(row_4, 3i32));
                                                (if ffi::value_size(row_4) > (5i32 as u32) {
                                                    *dst.add(STATS_CAPTURES).cast::<i32>() =
                                                        ffi::value_as_int(ffi::value_at_6(
                                                            row_4, 5i32,
                                                        ))
                                                } else {
                                                    *dst.add(STATS_CAPTURES).cast::<i32>() = 0i32
                                                });
                                                (if ffi::value_size(row_4) > (6i32 as u32) {
                                                    *dst.add(STATS_RETURNS).cast::<i32>() =
                                                        ffi::value_as_int(ffi::value_at_6(
                                                            row_4, 6i32,
                                                        ))
                                                } else {
                                                    *dst.add(STATS_RETURNS).cast::<i32>() = 0i32
                                                });
                                            };
                                        }),
                                    );
                                }
                                {
                                    let tmp_20 = std::pin::pin!(Storage::<4>::new(None));
                                    *(ffi::map_at_6(
                                        ffi::global_state().add(STATE_PING),
                                        tmp_20
                                            .put(ffi::value_as_u_int(ffi::value_at_6(row_4, 0i32))),
                                    ))
                                    .cast::<i32>() =
                                        ffi::value_as_int(ffi::value_at_6(row_4, 4i32));
                                }
                                if ffi::value_size(row_4) > (7i32 as u32) {
                                    {
                                        let tmp_21 = std::pin::pin!(Storage::<4>::new(None));
                                        *(ffi::map_at(
                                            ffi::global_state()
                                                .add(STATE_GAME)
                                                .add(OBJECTIVES_POINTS),
                                            tmp_21.put(ffi::value_as_u_int(ffi::value_at_6(
                                                row_4, 0i32,
                                            ))
                                                as i32),
                                        ))
                                        .cast::<i32>() =
                                            ffi::value_as_int(ffi::value_at_6(row_4, 7i32));
                                    }
                                }
                            }
                        }
                        ffi::value_const_iterator_next(begin3_5);
                    }
                }
            }
        }
    }
}

// MatchScore::UpdateRound
pub(crate) unsafe extern "C" fn match_score_update_round(graph: Ptr, now: f32) {
    unsafe {
        let roster_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let roster = roster_storage.create(|dst| {
            ffi::online_get_player_states(dst, ffi::match_score_anonymous_namespace_net());
        });
        if view::elements::<72>(roster).is_empty() {
            return;
        }
        let budget: i32 = ffi::match_score_anonymous_namespace_lives();
        {
            let range1: Ptr = ffi::global_state()
                .add(STATE_GAME)
                .add(OBJECTIVES_BETRAYALS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let id: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        ffi::pv_p_rules_betrayal(id);
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        ffi::vector_clear(
            ffi::global_state()
                .add(STATE_GAME)
                .add(OBJECTIVES_BETRAYALS),
        );
        ffi::match_score_anonymous_namespace_commit_teams(roster);
        if ((budget != 0i32) && *ffi::global_state().add(STATE_INITIALIZED).cast::<bool>())
            && view::characters(ffi::global_state().add(STATE_WINNER)).is_empty()
        {
            let groups_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
            let groups = groups_storage.create(|dst| {
                ffi::init_set(dst);
            });
            let remaining_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
            let remaining = remaining_storage.create(|dst| {
                ffi::init_set(dst);
            });
            {
                let range2: Ptr = roster;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    'body_2: {
                        let seat: Ptr = view::cursor(begin2);
                        {
                            if (!(*seat.add(PLAYER_STATE_CONNECTED).cast::<bool>())
                                && !(*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()))
                                || (ffi::match_score_anonymous_namespace_actor(
                                    *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                ))
                                .is_null()
                            {
                                break 'body_2;
                            }
                            let mut group: i32 = ffi::match_score_anonymous_namespace_group(seat);
                            {
                                let tmp = std::pin::pin!(Storage::<16>::new(None));
                                tmp.create(|dst| {
                                    ffi::set_insert_2(dst, groups, (&raw mut group).cast::<u8>());
                                });
                            }
                            if *(ffi::map_at_8(
                                ffi::global_state().add(STATE_ROUND_DEATHS),
                                seat.add(PLAYER_STATE_PLAYER_ID),
                            ))
                            .cast::<i32>()
                                < budget
                            {
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_2.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            remaining,
                                            (&raw mut group).cast::<u8>(),
                                        );
                                    });
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
            if (ffi::set_size(groups) > (1i32 as u64))
                && (ffi::set_size(remaining) <= (1i32 as u64))
            {
                {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::match_score_anonymous_namespace_finish(if ffi::set_empty(remaining) {
                        1i32.wrapping_neg()
                    } else {
                        *(ffi::rb_tree_const_iterator_star_4(tmp_3.create(|dst| {
                            ffi::set_begin_2(dst, remaining);
                        })))
                        .cast::<i32>()
                    });
                }
                ffi::match_score_anonymous_namespace_publish();
            }
        }
        // Defeat reports can arrive under the network peer lock. Deliver the
        // callbacks here. A decisive defeat uses the round intermission.
        if view::characters(ffi::global_state().add(STATE_WINNER)).is_empty() {
            {
                let range2_2: Ptr = ffi::global_state().add(STATE_PENDING_DEATHS);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let player: u32 = *view::cursor(begin2_2).cast::<u32>();
                        {
                            ffi::friendly_progression_competitive_death(player);
                        }
                    }
                    view::advance_cursor(begin2_2, 4);
                }
            }
        }
        ffi::vector_clear_2(ffi::global_state().add(STATE_PENDING_DEATHS));
        if *ffi::global_state().add(STATE_PENDING_FINISH).cast::<bool>() {
            *ffi::global_state().add(STATE_PENDING_FINISH).cast::<bool>() = false;
            let winners_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let winners = winners_storage.create(|dst| {
                ffi::init_vector_4(dst);
            });
            let match_winners_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let match_winners = match_winners_storage.create(|dst| {
                ffi::init_vector_4(dst);
            });
            let match_winner: i32 = if *ffi::global_state().add(STATE_FINAL).cast::<bool>() {
                ffi::match_score_anonymous_namespace_match_winner()
            } else {
                1i32.wrapping_neg()
            };
            let mut human_win: bool = false;
            {
                let range2_3: Ptr = roster;
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_3).first);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_3).last);
                });
                while view::cursor(begin2_3) != view::cursor(end2_3) {
                    'body_4: {
                        let seat_2: Ptr = view::cursor(begin2_3);
                        {
                            if (!(*seat_2.add(PLAYER_STATE_CONNECTED).cast::<bool>())
                                && !(*seat_2.add(PLAYER_STATE_IS_BOT).cast::<bool>()))
                                || (ffi::match_score_anonymous_namespace_actor(
                                    *seat_2.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                ))
                                .is_null()
                            {
                                break 'body_4;
                            }
                            let team: i32 = ffi::match_score_anonymous_namespace_group(seat_2);
                            if team == *ffi::global_state().add(STATE_ROUND_WINNER).cast::<i32>() {
                                human_win = ((human_win as i32)
                                    | (!(*seat_2.add(PLAYER_STATE_IS_BOT).cast::<bool>()) as i32))
                                    != 0i32;
                                ffi::vector_push_back_3(
                                    winners,
                                    seat_2.add(PLAYER_STATE_OBJECT_ID),
                                );
                            }
                            if team == match_winner {
                                ffi::vector_push_back_3(
                                    match_winners,
                                    seat_2.add(PLAYER_STATE_OBJECT_ID),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2_3, 72);
                }
            }
            if {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_mode_setting(
                    ffi::match_score_anonymous_namespace_net(),
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"og-online-scaling.competitive_round"));
                    }),
                ) != 0i32
            } {
                if human_win {
                    {
                        let tmp_5 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::online_challenge_encounter_win(
                            ffi::match_score_anonymous_namespace_net(),
                            tmp_5.create(|dst| {
                                match_score_anonymous_namespace_round_key(dst);
                            }),
                        );
                    }
                } else {
                    if *ffi::global_state().add(STATE_ROUND_WINNER).cast::<i32>() >= 0i32 {
                        {
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::online_challenge_encounter_wipe(
                                ffi::match_score_anonymous_namespace_net(),
                                tmp_6.create(|dst| {
                                    match_score_anonymous_namespace_round_key(dst);
                                }),
                            );
                        }
                    }
                }
                {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_challenge_completion(
                        ffi::match_score_anonymous_namespace_net(),
                        tmp_7.create(|dst| {
                            match_score_anonymous_namespace_round_key(dst);
                        }),
                    );
                }
            }
            ffi::online_competitive_scaling_boundary(
                ffi::match_score_anonymous_namespace_net(),
                false,
            );
            ffi::friendly_progression_competitive_round(
                winners,
                *ffi::global_state().add(STATE_FINAL).cast::<bool>(),
                match_winners,
            );
        }
        if ffi::friendly_progression_competitive_intermission_open() {
            return;
        }
        if !(view::characters(ffi::global_state().add(STATE_WINNER)).is_empty()) {
            if (crate::internal::timer::GAME.wall_time.get()
                - *ffi::global_state().add(STATE_FINISHED).cast::<f32>())
                < 9.0f32
            {
                return;
            }
            if *ffi::global_state().add(STATE_FINAL).cast::<bool>() {
                ffi::online_end_lobby_game(
                    ffi::match_score_anonymous_namespace_net(),
                    ffi::online_lobby_host_player_id(ffi::match_score_anonymous_namespace_net()),
                );
                return;
            }
            if !(*ffi::global_state()
                .add(STATE_ROUND_SHOP_OFFERED)
                .cast::<bool>())
            {
                *ffi::global_state()
                    .add(STATE_ROUND_SHOP_OFFERED)
                    .cast::<bool>() = true;
                ffi::friendly_progression_begin_competitive_round_shop();
                if ffi::friendly_progression_competitive_intermission_open() {
                    return;
                }
            }
            ffi::match_score_anonymous_namespace_end_objectives(graph, roster);
            let net = ffi::match_score_anonymous_namespace_net();
            if super::lobby::party::next_round(net) {
                ffi::drop_vector_2(roster);
                ffi::online_get_player_states(roster, net);
            }
            {
                let place = ffi::global_state().add(STATE_ROUND);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
            ffi::basic_string_clear(ffi::global_state().add(STATE_WINNER));
            ffi::map_clear_2(ffi::global_state().add(STATE_ROUND_POINTS));
            ffi::map_clear(ffi::global_state().add(STATE_ROUND_DEATHS));
            ffi::set_clear(ffi::global_state().add(STATE_DEFEATED));
            ffi::map_clear_3(ffi::global_state().add(STATE_LIVES));
            ffi::vector_clear_3(ffi::global_state().add(STATE_BASES));
            *ffi::global_state().add(STATE_BASES_READY).cast::<bool>() = false;
            *ffi::global_state().add(STATE_INITIALIZED).cast::<bool>() = false;
            *ffi::global_state().add(STATE_TEAMS_READY).cast::<bool>() = false;
            *ffi::global_state().add(STATE_ROUND_WINNER).cast::<i32>() = 1i32.wrapping_neg();
            ffi::match_score_anonymous_namespace_publish();
        }
        if !(*ffi::global_state().add(STATE_TEAMS_READY).cast::<bool>()) {
            {
                let range2_4: Ptr = roster;
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_4).first);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_4).last);
                });
                while view::cursor(begin2_4) != view::cursor(end2_4) {
                    {
                        let seat_3: Ptr = view::cursor(begin2_4);
                        {
                            if (*seat_3.add(PLAYER_STATE_CONNECTED).cast::<bool>()
                                || *seat_3.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                && (ffi::match_score_anonymous_namespace_actor(
                                    *seat_3.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                ))
                                .is_null()
                            {
                                return;
                            }
                        }
                    }
                    view::advance_cursor(begin2_4, 72);
                }
            }
            if {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_mode_setting(
                    ffi::match_score_anonymous_namespace_net(),
                    tmp_8.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"og-online-scaling.competitive_round"));
                    }),
                ) != 0i32
            } {
                {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_challenge_encounter_begin(
                        ffi::match_score_anonymous_namespace_net(),
                        tmp_9.create(|dst| {
                            match_score_anonymous_namespace_round_key(dst);
                        }),
                    );
                }
            }
            if *ffi::global_state().add(STATE_ROUND).cast::<i32>() == 1i32 {
                {
                    let range3: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                            let o: Ptr = *view::cursor(begin3).cast::<Ptr>();
                            {
                                if !(ffi::online_is_player_character(
                                    ffi::match_score_anonymous_namespace_net(),
                                    ffi::object_get_id(o),
                                )) && *o.add(OBJECT_ENABLED).cast::<bool>()
                                {
                                    ffi::object_set_enabled(o, false);
                                    ffi::online_send_4(
                                        ffi::match_score_anonymous_namespace_net(),
                                        ffi::object_get_id(o),
                                        false,
                                    );
                                }
                            }
                        }
                        view::advance_cursor(begin3, 8);
                    }
                }
            }
            ffi::vector_clear_4(ffi::global_state().add(STATE_MARKERS));
            {
                let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let range2_5: Ptr = tmp_10.create(|dst| {
                    ffi::scene_graph_get_objects_of_type(dst, graph, SPAWN_POINT);
                });
                let begin2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_5 = begin2_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_5).first);
                });
                let end2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_5 = end2_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_5).last);
                });
                while view::cursor(begin2_5) != view::cursor(end2_5) {
                    {
                        let o_2: Ptr = *view::cursor(begin2_5).cast::<Ptr>();
                        {
                            ffi::vector_push_back_4(
                                ffi::global_state().add(STATE_MARKERS),
                                ffi::object_get_translation(o_2),
                            );
                        }
                    }
                    view::advance_cursor(begin2_5, 8);
                }
            }
            {
                let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let range2_6: Ptr = tmp_11.create(|dst| {
                    ffi::scene_graph_get_objects_of_type(dst, graph, PLACEHOLDER_OBJECT);
                });
                let begin2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_6 = begin2_6_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_6).first);
                });
                let end2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_6 = end2_6_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_6).last);
                });
                while view::cursor(begin2_6) != view::cursor(end2_6) {
                    'body_8: {
                        let marker: Ptr = *view::cursor(begin2_6).cast::<Ptr>();
                        {
                            let params: Ptr = ffi::object_get_script_params(marker);
                            if {
                                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                !(ffi::script_params_has_param(
                                    params,
                                    tmp_12.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Name"));
                                    }),
                                ))
                            } {
                                break 'body_8;
                            }
                            let tmp_13 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let name: Ptr = ffi::script_params_get_string_val(
                                params,
                                tmp_13.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Name"));
                                }),
                            );
                            if (ffi::std_equal(name, c_text(c"arena_spawn"))
                                || ffi::std_equal(name, c_text(c"player_spawn")))
                                || ffi::std_equal(name, c_text(c"character_spawn"))
                            {
                                ffi::vector_push_back_4(
                                    ffi::global_state().add(STATE_MARKERS),
                                    ffi::object_get_translation(marker),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2_6, 8);
                }
            }
        }
        ffi::match_score_anonymous_namespace_set_up_teams(roster);
        if !(*ffi::global_state().add(STATE_TEAMS_READY).cast::<bool>()) {
            ffi::match_score_anonymous_namespace_start_objectives(graph, roster, now);
        }
        *ffi::global_state().add(STATE_TEAMS_READY).cast::<bool>() = true;
        if ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())
            && !(*ffi::global_state().add(STATE_BASES_READY).cast::<bool>())
        {
            return;
        }
        let mut deployed: bool = false;
        {
            let range1_2: Ptr = roster;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                'body_9: {
                    let seat_4: Ptr = view::cursor(begin1_2);
                    {
                        let a: Ptr = ffi::match_score_anonymous_namespace_actor(
                            *seat_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if {
                            let tmp_14 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ((!(*seat_4.add(PLAYER_STATE_CONNECTED).cast::<bool>())
                                && !(*seat_4.add(PLAYER_STATE_IS_BOT).cast::<bool>()))
                                || a.is_null())
                                || !(ffi::movement_object_as_has_var(
                                    a,
                                    tmp_14.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"knocked_out"));
                                    }),
                                ))
                        } {
                            break 'body_9;
                        }
                        ffi::map_at_7(
                            ffi::global_state().add(STATE_SCORES),
                            seat_4.add(PLAYER_STATE_PLAYER_ID),
                        );
                        let life: Ptr = ffi::map_at_4(
                            ffi::global_state().add(STATE_LIVES),
                            seat_4.add(PLAYER_STATE_PLAYER_ID),
                        );
                        if (budget != 0i32)
                            && (*(ffi::map_at_8(
                                ffi::global_state().add(STATE_ROUND_DEATHS),
                                seat_4.add(PLAYER_STATE_PLAYER_ID),
                            ))
                            .cast::<i32>()
                                >= budget)
                        {
                            break 'body_9;
                        }
                        let initial: bool = *life.add(LIFE_AVATAR).cast::<i32>()
                            != *seat_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                        let down: bool = {
                            let tmp_15 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (ffi::movement_object_as_get_int_var(
                                a,
                                tmp_15.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"knocked_out"));
                                }),
                            ) != 0i32)
                                || (ffi::set_count(
                                    ffi::global_state().add(STATE_DEFEATED),
                                    seat_4.add(PLAYER_STATE_OBJECT_ID),
                                ) != 0u64)
                        };
                        if !initial && *life.add(LIFE_AWAITING_PLACEMENT).cast::<bool>() {
                            // The owner applies PlaceAvatar asynchronously. Interpolated proxies
                            // can still be at a map start (or their previous corpse) meanwhile.
                            if !down
                                && (view::Components::<3>::load(a.add(MOVEMENT_OBJECT_POSITION))
                                    .sub(view::Components::<3>::load(life.add(LIFE_SPAWN)))
                                    .length_squared()
                                    < 16.0f32)
                            {
                                *life.add(LIFE_AWAITING_PLACEMENT).cast::<bool>() = false;
                            } else {
                                if !(ffi::set_count(
                                    ffi::global_state().add(STATE_DEFEATED),
                                    seat_4.add(PLAYER_STATE_OBJECT_ID),
                                ) != 0u64)
                                {
                                    if (now - *life.add(LIFE_PLACED_AT).cast::<f32>()) >= 5.0f32 {
                                        *life.add(LIFE_PLACED_AT).cast::<f32>() = now;
                                        let retry_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let retry = retry_storage.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        if ffi::match_score_anonymous_namespace_spawn(
                                            seat_4,
                                            roster,
                                            life.add(LIFE_SPAWN),
                                            life,
                                            retry,
                                        ) {
                                            view::Components::<3>::load(retry)
                                                .store(life.add(LIFE_SPAWN));
                                            {
                                                let tmp_16 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                ffi::online_place_avatar(
                                                    ffi::match_score_anonymous_namespace_net(),
                                                    *seat_4
                                                        .add(PLAYER_STATE_OBJECT_ID)
                                                        .cast::<i32>(),
                                                    retry,
                                                    tmp_16.create(|dst| {
                                                        (view::Components::<3>([
                                                            (0i32 as f32),
                                                            (0i32 as f32),
                                                            1_f32,
                                                        ]))
                                                        .store(dst);
                                                    }),
                                                );
                                            }
                                        } else {
                                            {
                                                let place = life.add(LIFE_SEARCHES);
                                                *place.cast::<i32>() =
                                                    (*place.cast::<i32>()).wrapping_add(1i32);
                                            };
                                        }
                                    }
                                    break 'body_9;
                                }
                            }
                        }
                        if !initial && !down {
                            deployed = true;
                            *life.add(LIFE_DOWN).cast::<bool>() = false;
                            break 'body_9;
                        }
                        if !initial && !(*life.add(LIFE_DOWN).cast::<bool>()) {
                            // Only the actor owner can report the detailed damage ledger. A
                            // replacement character script without it still incurs a defeat.
                            if {
                                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                (!(ffi::set_count(
                                    ffi::global_state().add(STATE_DEFEATED),
                                    seat_4.add(PLAYER_STATE_OBJECT_ID),
                                ) != 0u64)
                                    && !(ffi::movement_object_has_function(
                                        a,
                                        tmp_17.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"int RecordScoreDefeat()"),
                                            );
                                        }),
                                    )))
                                    && !(ffi::movement_object_has_function(
                                        a,
                                        tmp_18.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"void RecordScoreDefeat()"),
                                            );
                                        }),
                                    ))
                            } {
                                {
                                    let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(
                                        ffi::drop_vector_3
                                    )));
                                    ffi::match_score_anonymous_namespace_apply_2(
                                        *seat_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                        1i32.wrapping_neg(),
                                        tmp_19.create(|dst| {
                                            ffi::init_vector_4(dst);
                                        }),
                                    );
                                }
                            }
                            *life.add(LIFE_DOWN).cast::<bool>() = true;
                            {
                                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_21 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                *life.add(LIFE_SPAWN_AT).cast::<f32>() = ((now
                                    + (ffi::pv_p_rules_rule(tmp_20.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"respawn"));
                                    })) as f32))
                                    + (*(ffi::map_at(
                                        ffi::global_state()
                                            .add(STATE_GAME)
                                            .add(OBJECTIVES_PENALTIES),
                                        tmp_21
                                            .put(*seat_4.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                                as i32),
                                    ))
                                    .cast::<i32>() as f32))
                                    + ((ffi::pv_p_rules_rule(tmp_22.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"growth"));
                                    })))
                                    .wrapping_mul(
                                        crate::math::scalar::maximum::<i32>(
                                            0i32,
                                            (*(ffi::map_at_8(
                                                ffi::global_state().add(STATE_ROUND_DEATHS),
                                                seat_4.add(PLAYER_STATE_PLAYER_ID),
                                            ))
                                            .cast::<i32>())
                                            .wrapping_sub(1i32),
                                        ),
                                    ) as f32);
                            }
                            if {
                                let tmp_25 = std::pin::pin!(Storage::<4>::new(None));
                                !(ffi::set_count(
                                    ffi::global_state()
                                        .add(STATE_GAME)
                                        .add(OBJECTIVES_RESPAWN_NOW),
                                    tmp_25
                                        .put(*seat_4.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                            as i32),
                                ) != 0u64)
                                    && (*life.add(LIFE_SPAWN_AT).cast::<f32>() > now)
                            } {
                                break 'body_9;
                            }
                        }
                        if {
                            let tmp_26 = std::pin::pin!(Storage::<4>::new(None));
                            !initial
                                && (ffi::set_erase(
                                    ffi::global_state()
                                        .add(STATE_GAME)
                                        .add(OBJECTIVES_RESPAWN_NOW),
                                    tmp_26
                                        .put(*seat_4.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                            as i32),
                                ) != 0u64)
                        } {
                            *life.add(LIFE_SPAWN_AT).cast::<f32>() = now;
                        }
                        if now < *life.add(LIFE_SPAWN_AT).cast::<f32>() {
                            break 'body_9;
                        }
                        if {
                            let tmp_27 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            !initial
                                && (ffi::pv_p_rules_rule(tmp_27.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"sync_respawn"));
                                })) != 0i32)
                        } {
                            ffi::match_score_anonymous_namespace_wake_team(
                                ffi::match_score_anonymous_namespace_group(seat_4),
                            );
                        }
                        let spot_storage = std::pin::pin!(Storage::<12>::new(None));
                        let spot = spot_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        if !(ffi::match_score_anonymous_namespace_spawn(
                            seat_4,
                            roster,
                            if initial {
                                a.add(MOVEMENT_OBJECT_POSITION)
                            } else {
                                life.add(LIFE_SPAWN)
                            },
                            life,
                            spot,
                        )) {
                            {
                                let place = life.add(LIFE_SEARCHES);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                            *life.add(LIFE_SPAWN_AT).cast::<f32>() = now + 0.65_f32;
                            if initial && !(*life.add(LIFE_HELD).cast::<bool>()) {
                                *life.add(LIFE_HELD).cast::<bool>() = true;
                                ffi::object_set_enabled(a, false);
                                ffi::online_send_4(
                                    ffi::match_score_anonymous_namespace_net(),
                                    *seat_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                    false,
                                );
                            }
                            break 'body_9;
                        }
                        if *life.add(LIFE_HELD).cast::<bool>() {
                            ffi::object_set_enabled(a, true);
                            ffi::online_send_4(
                                ffi::match_score_anonymous_namespace_net(),
                                *seat_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                true,
                            );
                        }
                        ffi::online_commit_respawn_team(
                            ffi::match_score_anonymous_namespace_net(),
                            *seat_4.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                        );
                        if !initial {
                            ffi::online_competitive_scaling_boundary_2(
                                ffi::match_score_anonymous_namespace_net(),
                                true,
                                *seat_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            );
                        }
                        ffi::set_erase(
                            ffi::global_state().add(STATE_DEFEATED),
                            seat_4.add(PLAYER_STATE_OBJECT_ID),
                        );
                        {
                            let tmp_28 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::set_erase(
                                ffi::global_state()
                                    .add(STATE_GAME)
                                    .add(OBJECTIVES_RESPAWN_NOW),
                                tmp_28
                                    .put(*seat_4.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32),
                            );
                        }
                        {
                            let tmp_29 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::map_erase(
                                ffi::global_state()
                                    .add(STATE_GAME)
                                    .add(OBJECTIVES_PENALTIES),
                                tmp_29
                                    .put(*seat_4.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32),
                            );
                        }
                        life.write_bytes(0, 32);
                        *life.add(LIFE_AVATAR).cast::<i32>() =
                            *seat_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                        view::Components::<3>::load(spot).store(life.add(LIFE_SPAWN));
                        *life.add(LIFE_PLACED_AT).cast::<f32>() = now;
                        *life.add(LIFE_AWAITING_PLACEMENT).cast::<bool>() =
                            (*seat_4.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                                != (ffi::online_local_peer_id(
                                    ffi::match_score_anonymous_namespace_net(),
                                ) as i32);
                        *life.add(LIFE_SPAWN_AT).cast::<f32>() = now + 3_f32;
                        deployed = true;
                        ffi::online_apply_assigned_team(
                            ffi::match_score_anonymous_namespace_net(),
                            *seat_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        ffi::friendly_progression_competitive_respawn(
                            *seat_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        {
                            let tmp_31 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::online_place_avatar(
                                ffi::match_score_anonymous_namespace_net(),
                                *seat_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                spot,
                                tmp_31.create(|dst| {
                                    (view::Components::<3>([(0i32 as f32), (0i32 as f32), 1_f32]))
                                        .store(dst);
                                }),
                            );
                        }
                        ffi::player_sight_forget(*seat_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>());
                        ffi::pv_p_rules_respawn(*seat_4.add(PLAYER_STATE_OBJECT_ID).cast::<i32>());
                    }
                }
                view::advance_cursor(begin1_2, 72);
            }
        }
        if !(*ffi::global_state().add(STATE_INITIALIZED).cast::<bool>()) && deployed {
            *ffi::global_state().add(STATE_INITIALIZED).cast::<bool>() = true;
            *ffi::global_state().add(STATE_SCORE_CHANGED).cast::<bool>() = true;
        }
        if *ffi::global_state().add(STATE_INITIALIZED).cast::<bool>() {
            ffi::match_score_anonymous_namespace_update_objectives(graph, roster, now);
        }
    }
}

// MatchScore::Update
pub(crate) unsafe extern "C" fn match_score_update(graph: Ptr) {
    unsafe {
        if ((((!ffi::match_score_anonymous_namespace_playing()
            || ffi::online_is_client(ffi::match_score_anonymous_namespace_net()))
            || graph.is_null())
            || ffi::session_saves_resuming_gameplay())
            || *ffi::engine_instance()
                .add(ENGINE_WAITING_FOR_INPUT)
                .cast::<bool>())
            || (ffi::online_is_active(ffi::match_score_anonymous_namespace_net())
                && !(*ffi::match_score_anonymous_namespace_net()
                    .add(ONLINE_HOST_STARTED_LEVEL)
                    .cast::<bool>()))
        {
            return;
        }
        let now: f32 = crate::internal::timer::GAME.time.get();
        if now < *ffi::global_state().add(STATE_NEXT_UPDATE).cast::<f32>() {
            return;
        }
        *ffi::global_state().add(STATE_NEXT_UPDATE).cast::<f32>() = now + 0.2_f32;
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::set_begin_2(dst, ffi::global_state().add(STATE_DEFEATED));
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_10(
                    it,
                    tmp.create(|dst| {
                        ffi::set_end_2(dst, ffi::global_state().add(STATE_DEFEATED));
                    }),
                )
            } {
                let a: Ptr = ffi::match_score_anonymous_namespace_actor(
                    *ffi::rb_tree_const_iterator_star_4(it).cast::<i32>(),
                );
                if {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    a.is_null()
                        || ((ffi::online_is_local_avatar(
                            ffi::match_score_anonymous_namespace_net(),
                            *ffi::rb_tree_const_iterator_star_4(it).cast::<i32>(),
                        ) && ffi::movement_object_as_has_var(
                            a,
                            tmp_2.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"knocked_out"));
                            }),
                        )) && !(ffi::movement_object_as_get_int_var(
                            a,
                            tmp_3.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"knocked_out"));
                            }),
                        ) != 0i32))
                } {
                    {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_const_iterator_assign(
                            it,
                            tmp_5.create(|dst| {
                                ffi::set_erase_2(
                                    dst,
                                    ffi::global_state().add(STATE_DEFEATED),
                                    tmp_4.create(|dst| {
                                        copy_bytes(it, dst, 8);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    ffi::rb_tree_const_iterator_next_4(it);
                }
            }
        }
        if !(ffi::online_is_active(ffi::match_score_anonymous_namespace_net())) {
            return;
        }
        // Score, ownership and progress must describe the same simulation tick.
        // Coalesce all objective awards before sending the periodic snapshot.
        if ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()) {
            ffi::match_score_update_round(graph, now);
        }
        if ffi::online_is_hosting(ffi::match_score_anonymous_namespace_net())
            && (*ffi::global_state().add(STATE_SCORE_CHANGED).cast::<bool>()
                || (crate::internal::timer::GAME.wall_time.get()
                    >= *ffi::global_state().add(STATE_NEXT_PUBLISH).cast::<f32>()))
        {
            *ffi::global_state().add(STATE_SCORE_CHANGED).cast::<bool>() = false;
            *ffi::global_state().add(STATE_NEXT_PUBLISH).cast::<f32>() =
                crate::internal::timer::GAME.wall_time.get()
                    + ((if ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()) {
                        1i32
                    } else {
                        4i32
                    }) as f32);
            let peers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
            let peers = peers_storage.create(|dst| {
                ffi::online_get_peers(dst, ffi::match_score_anonymous_namespace_net());
            });
            if !(view::elements::<152>(peers).is_empty()) {
                {
                    let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                    let range3: Ptr = tmp_6.create(|dst| {
                        ffi::online_get_player_states(
                            dst,
                            ffi::match_score_anonymous_namespace_net(),
                        );
                    });
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let seat: Ptr = view::cursor(begin3);
                            {
                                ffi::map_at_7(
                                    ffi::global_state().add(STATE_SCORES),
                                    seat.add(PLAYER_STATE_PLAYER_ID),
                                );
                                {
                                    let range4: Ptr = peers;
                                    let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4 = begin4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<152>(range4).first);
                                    });
                                    let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4 = end4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<152>(range4).last);
                                    });
                                    while view::cursor(begin4) != view::cursor(end4) {
                                        {
                                            let peer: Ptr = view::cursor(begin4);
                                            {
                                                if (*peer.add(PEER_PEER_ID).cast::<u8>() as i32)
                                                    == (*seat.add(PLAYER_STATE_PEER_ID).cast::<u8>()
                                                        as i32)
                                                {
                                                    *(ffi::map_at_8(
                                                        ffi::global_state().add(STATE_PING),
                                                        seat.add(PLAYER_STATE_PLAYER_ID),
                                                    ))
                                                    .cast::<i32>() = ffi::std_lround(
                                                        *peer
                                                            .add(PEER_CURRENT_PING_DELTA)
                                                            .cast::<f32>()
                                                            * 1000.0f32,
                                                    )
                                                        as i32;
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin4, 152);
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin3, 72);
                    }
                }
                ffi::match_score_anonymous_namespace_publish();
            }
        }
    }
}

// MatchScore::ScoreLayout::ScoreLayout
#[unsafe(export_name = "lich_online_match_score_rust_initialize_score_layout_score_layout")]
pub(crate) unsafe extern "C" fn initialize_score_layout_score_layout(this: Ptr, screen: Ptr) {
    unsafe {
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            *this.add(SCORE_LAYOUT_SCALE).cast::<f32>() = crate::math::scalar::maximum::<f32>(
                0.8_f32,
                ffi::std_min_3(tmp_3.create(|dst| {
                    {
                        let items = tmp_2.create(|dst| {
                            {
                                zero_bytes(dst, 12);
                                *dst.add(0).cast::<f32>() =
                                    *screen.add(IM_VEC2_X).cast::<f32>() / 1280.0f32;
                                *dst.add(4).cast::<f32>() =
                                    *screen.add(IM_VEC2_Y).cast::<f32>() / 720.0f32;
                                *dst.add(8).cast::<f32>() = 2.5f32;
                            };
                        });
                        *dst.cast::<Ptr>() = items;
                        *dst.add(8).cast::<usize>() = 3;
                    };
                })),
            );
        }
        *this.add(SCORE_LAYOUT_WIDTH).cast::<f32>() =
            *screen.add(IM_VEC2_X).cast::<f32>() / *this.add(SCORE_LAYOUT_SCALE).cast::<f32>();
        *this.add(SCORE_LAYOUT_SIDES).cast::<bool>() =
            (ffi::map_size_2(ffi::global_state().add(STATE_ROUND_POINTS)) == (2i32 as u64))
                && (*this.add(SCORE_LAYOUT_WIDTH).cast::<f32>() >= 600_f32);
        {
            *this.add(SCORE_LAYOUT_COLUMNS).cast::<u32>() = crate::math::scalar::minimum::<u32>(
                ffi::value_size(ffi::global_state().add(STATE_GAME).add(OBJECTIVES_MARKERS)),
                crate::math::scalar::maximum::<f32>(
                    1.0f32,
                    (*this.add(SCORE_LAYOUT_WIDTH).cast::<f32>() - 24_f32) / 105.0f32,
                ) as u32,
            );
        }
    }
}

// MatchScore::ScoreStripHeight
pub(crate) unsafe extern "C" fn match_score_score_strip_height() -> f32 {
    unsafe {
        if !(ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()))
            || ffi::map_empty(ffi::global_state().add(STATE_ROUND_POINTS))
        {
            return 0i32 as f32;
        }
        let layout_storage = std::pin::pin!(Storage::<16>::new(None));
        let layout = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            layout_storage.create(|dst| {
                ffi::init_score_layout(
                    dst,
                    tmp.create(|dst| {
                        dst.cast::<[f32; 2]>()
                            .write(crate::gui::controls::display());
                    }),
                );
            })
        };
        let mut height: f32 = (if *layout.add(SCORE_LAYOUT_SIDES).cast::<bool>() {
            42i32
        } else {
            77i32
        }) as f32;
        if ffi::match_score_anonymous_namespace_mode(c_text(c"territories"))
            && (*layout.add(SCORE_LAYOUT_COLUMNS).cast::<u32>() != 0u32)
        {
            height = height
                + ((31i32 as u32).wrapping_add(
                    (30i32 as u32).wrapping_mul(
                        ((ffi::value_size(
                            ffi::global_state().add(STATE_GAME).add(OBJECTIVES_MARKERS),
                        ))
                        .wrapping_sub(1i32 as u32))
                        .wrapping_div(*layout.add(SCORE_LAYOUT_COLUMNS).cast::<u32>()),
                    ),
                ) as f32);
        }
        height * *layout.add(SCORE_LAYOUT_SCALE).cast::<f32>()
    }
}

// MatchScore::DrawRoundScores
pub(crate) unsafe extern "C" fn match_score_draw_round_scores(mut draw: Ptr, screen: Ptr) {
    unsafe {
        if ffi::map_empty(ffi::global_state().add(STATE_ROUND_POINTS)) {
            return;
        }
        let mut font: Ptr = ffi::im_gui_impl_sdl_gl3_menu_font(false);
        if font.is_null() {
            font = ffi::im_gui_get_font();
        }
        let mut heading: Ptr = ffi::im_gui_impl_sdl_gl3_menu_font(true);
        if heading.is_null() {
            heading = font;
        }
        let layout_storage = std::pin::pin!(Storage::<16>::new(None));
        let layout = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            layout_storage.create(|dst| {
                ffi::init_score_layout(
                    dst,
                    tmp.create(|dst| {
                        copy_bytes(screen, dst, 8);
                    }),
                );
            })
        };
        let mut scale: f32 = *layout.add(SCORE_LAYOUT_SCALE).cast::<f32>();
        let width: f32 = *layout.add(SCORE_LAYOUT_WIDTH).cast::<f32>();
        let center: f32 = width * 0.5f32;
        let dark: u32 = (((224i32 as u32).wrapping_shl(24i32 as u32)
            | (22i32 as u32).wrapping_shl(16i32 as u32))
            | (16i32 as u32).wrapping_shl(8i32 as u32))
            | (12i32 as u32).wrapping_shl(0i32 as u32);
        let tint_storage = std::pin::pin!(Storage::<1>::new(None));
        let tint = tint_storage.create(|dst| {
            {
                zero_bytes(dst, 1);
            };
        });
        let box_value_storage = std::pin::pin!(Storage::<16>::new(None));
        let box_value = box_value_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<Ptr>() = (&raw mut draw).cast::<u8>();
                *dst.add(8).cast::<Ptr>() = (&raw mut scale).cast::<u8>();
            };
        });
        let label_storage = std::pin::pin!(Storage::<32>::new(None));
        let label = label_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<Ptr>() = (&raw mut heading).cast::<u8>();
                *dst.add(8).cast::<Ptr>() = (&raw mut font).cast::<u8>();
                *dst.add(16).cast::<Ptr>() = (&raw mut scale).cast::<u8>();
                *dst.add(24).cast::<Ptr>() = (&raw mut draw).cast::<u8>();
            };
        });
        let ffa: bool = ffi::online_is_free_for_all(ffi::match_score_anonymous_namespace_net());
        let limit: i32 = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::pv_p_rules_rule(tmp_2.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"limit"));
            }))
        };
        let teams_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let teams = {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            teams_storage.create(|dst| {
                ffi::init_vector_16(
                    dst,
                    tmp_3.create(|dst| {
                        ffi::map_begin(dst, ffi::global_state().add(STATE_ROUND_POINTS));
                    }),
                    tmp_4.create(|dst| {
                        ffi::map_end(dst, ffi::global_state().add(STATE_ROUND_POINTS));
                    }),
                );
            })
        };
        let seats_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let seats = seats_storage.create(|dst| {
            (if ffa {
                {
                    ffi::match_score_anonymous_namespace_roster(dst);
                }
            } else {
                ffi::init_vector_2(dst)
            });
        });
        if ffa {
            {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<1>::new(None));
                ffi::std_stable_sort(
                    tmp_5.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(teams).first);
                    }),
                    tmp_6.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(teams).last);
                    }),
                    tmp_7.create(|dst| {
                        {
                            zero_bytes(dst, 1);
                        };
                    }),
                );
            }
            // Keep local split-screen players visible even below sixth place.
            if view::elements::<8>(teams).len() > (6i32 as u64) {
                let local_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
                let local = local_storage.create(|dst| {
                    ffi::init_set(dst);
                });
                {
                    let range3: Ptr = seats;
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let p: Ptr = view::cursor(begin3);
                            {
                                if !(*p.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                    && ((*p.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                                        == (ffi::online_local_peer_id(
                                            ffi::match_score_anonymous_namespace_net(),
                                        ) as i32))
                                {
                                    {
                                        let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
                                        let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                                        tmp_9.create(|dst| {
                                            ffi::set_insert(
                                                dst,
                                                local,
                                                tmp_8.put(
                                                    *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                                        as i32,
                                                ),
                                            );
                                        });
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin3, 72);
                    }
                }
                {
                    let mut i: u64 = view::elements::<8>(teams).len();
                    while (i != 0u64) && (view::elements::<8>(teams).len() > (6i32 as u64)) {
                        {
                            if !(ffi::set_count(
                                local,
                                (view::elements::<8>(teams).get(i.wrapping_sub(1i32 as u64)))
                                    .add(PAIR_FIRST_6),
                            ) != 0u64)
                            {
                                {
                                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                                    tmp_13.create(|dst| {
                                        ffi::vector_erase_3(
                                            dst,
                                            teams,
                                            tmp_12.create(|dst| {
                                                ffi::init_normal_iterator_4(
                                                    dst,
                                                    tmp_11.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::cursor(tmp_10.create(|dst| {
                                                                view::set_pointer(
                                                                    dst,
                                                                    view::elements::<8>(teams)
                                                                        .first,
                                                                );
                                                            }))
                                                            .wrapping_offset(
                                                                ((i.wrapping_sub(1i32 as u64)
                                                                    as i64)
                                                                    as isize)
                                                                    .wrapping_mul(8),
                                                            ),
                                                        );
                                                    }),
                                                );
                                            }),
                                        );
                                    });
                                }
                            }
                        }
                        i = i.wrapping_sub(1u64);
                    }
                }
            }
        }
        let count: i32 = view::elements::<8>(teams).len() as i32;
        let sides: bool = *layout.add(SCORE_LAYOUT_SIDES).cast::<bool>();
        let mut y: f32 = 10_f32;
        let title_width: f32 = { crate::math::scalar::minimum::<f32>(206.0f32, width * 0.36_f32) };
        let title_x: f32 = center - (title_width * 0.5f32);
        let title_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let title = title_storage.create(|dst| {
            (if view::characters(ffi::global_state().add(STATE_OBJECTIVE)).is_empty()
                && ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())
            {
                ffi::init_basic_string(dst, c_text(c"Capture the Flag"))
            } else {
                ffi::init_basic_string_2(dst, ffi::global_state().add(STATE_OBJECTIVE))
            });
        });
        if ffi::match_score_anonymous_namespace_round_count() > 1i32 {
            {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign_2(
                    title,
                    tmp_17.create(|dst| {
                        ffi::std_add(
                            dst,
                            c_text(c"   R"),
                            tmp_16.create(|dst| {
                                ffi::std_to_string_2(
                                    dst,
                                    *ffi::global_state().add(STATE_ROUND).cast::<i32>(),
                                );
                            }),
                        );
                    }),
                );
            }
        }
        match_score_draw_round_scores_box_value(box_value, title_x, y, title_width, 32_f32, dark);
        match_score_draw_round_scores_label(
            label,
            title_x + 7_f32,
            y,
            title_width - 14_f32,
            32_f32,
            23_f32,
            title,
            true,
        );
        if !sides {
            y = y + 35_f32;
        }
        let card: f32 =
            { crate::math::scalar::minimum::<f32>(170.0f32, (width - 24_f32) / (count as f32)) };
        {
            let mut i_2: i32 = 0i32;
            while i_2 < count {
                {
                    let team: i32 = *((view::elements::<8>(teams).get(i_2 as u64))
                        .add(PAIR_FIRST_6))
                    .cast::<i32>();
                    let score: i32 = *((view::elements::<8>(teams).get(i_2 as u64))
                        .add(PAIR_SECOND_10))
                    .cast::<i32>();
                    let x: f32 = if sides {
                        if i_2 != 0i32 {
                            (title_x + title_width) + 3_f32
                        } else {
                            (title_x - card) - 3_f32
                        }
                    } else {
                        center + (card * ((i_2 as f32) - (0.5f32 * (count as f32))))
                    };
                    let name_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let name = {
                        let tmp_20 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        name_storage.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"Team "),
                                tmp_20.create(|dst| {
                                    ffi::std_to_string_2(dst, team);
                                }),
                            );
                        })
                    };
                    if ffa {
                        {
                            let tmp_21 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_22 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign(
                                name,
                                tmp_22.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        c_text(c"P"),
                                        tmp_21.create(|dst| {
                                            ffi::std_to_string_2(dst, team.wrapping_add(1i32));
                                        }),
                                    );
                                }),
                            );
                        }
                        {
                            let range3_2: Ptr = seats;
                            let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_2 = begin3_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<72>(range3_2).first);
                            });
                            let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_2 = end3_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<72>(range3_2).last);
                            });
                            while view::cursor(begin3_2) != view::cursor(end3_2) {
                                {
                                    let p_2: Ptr = view::cursor(begin3_2);
                                    {
                                        if (*p_2.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32)
                                            == team
                                        {
                                            ffi::basic_string_assign_3(
                                                name,
                                                p_2.add(PLAYER_STATE_PLAYERNAME),
                                            );
                                        }
                                    }
                                }
                                view::advance_cursor(begin3_2, 72);
                            }
                        }
                    }
                    let color: u32 = match_score_draw_round_scores_tint(tint, team);
                    let split: f32 = card * 0.48_f32;
                    match_score_draw_round_scores_box_value(
                        box_value,
                        x,
                        y,
                        card - 2_f32,
                        32_f32,
                        dark,
                    );
                    match_score_draw_round_scores_box_value(box_value, x, y, split, 32_f32, color);
                    match_score_draw_round_scores_label(
                        label,
                        x + 4_f32,
                        y,
                        split - 8_f32,
                        32_f32,
                        18_f32,
                        name,
                        false,
                    );
                    let points_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let points = points_storage.create(|dst| {
                        ffi::std_to_string_2(dst, score);
                    });
                    if limit > 0i32 {
                        {
                            let tmp_23 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_24 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_add_assign_2(
                                points,
                                tmp_24.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        c_text(c"/"),
                                        tmp_23.create(|dst| {
                                            ffi::std_to_string_2(dst, limit);
                                        }),
                                    );
                                }),
                            );
                        }
                    }
                    match_score_draw_round_scores_label(
                        label,
                        (x + split) + 3_f32,
                        y,
                        (card - split) - 8_f32,
                        32_f32,
                        24_f32,
                        points,
                        true,
                    );
                    if limit > 0i32 {
                        {
                            match_score_draw_round_scores_box_value(
                                box_value,
                                x + split,
                                y + 29_f32,
                                ((card - split) - 2_f32)
                                    * crate::math::scalar::minimum::<f32>(
                                        1.0f32,
                                        (crate::math::scalar::maximum::<i32>(0i32, score) as f32)
                                            / (limit as f32),
                                    ),
                                3_f32,
                                color,
                            );
                        }
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        if !(ffi::match_score_anonymous_namespace_mode(c_text(c"territories"))) {
            return;
        }
        let zones: Ptr = ffi::global_state().add(STATE_GAME).add(OBJECTIVES_MARKERS);
        if !(ffi::value_size(zones) != 0u32) {
            return;
        }
        let mut columns: u32 = *layout.add(SCORE_LAYOUT_COLUMNS).cast::<u32>();
        let slot_2: f32 =
            { crate::math::scalar::minimum::<f32>(144.0f32, (width - 24_f32) / (columns as f32)) };
        y = y + 35_f32;
        {
            let mut i_3: u32 = 0i32 as u32;
            while i_3 < ffi::value_size(zones) {
                {
                    let row: Ptr = ffi::value_at_4(zones, i_3);
                    let owner: i32 = ffi::value_as_int(ffi::value_at_6(row, 4i32));
                    let claimant: i32 = if ffi::value_size(row) > (9i32 as u32) {
                        ffi::value_as_int(ffi::value_at_6(row, 9i32))
                    } else {
                        0i32
                    };
                    if (i_3 != 0u32) && !(i_3.wrapping_rem(columns) != 0u32) {
                        y = y + 30_f32;
                    }
                    let in_row: u32 = {
                        let tmp_30 = std::pin::pin!(Storage::<4>::new(None));
                        *(ffi::std_min_4(
                            (&raw mut columns).cast::<u8>(),
                            tmp_30.put(
                                ffi::value_size(zones)
                                    .wrapping_sub(i_3.wrapping_div(columns).wrapping_mul(columns)),
                            ),
                        ))
                        .cast::<u32>()
                    };
                    let x_2: f32 = center
                        + (slot_2
                            * ((i_3.wrapping_rem(columns) as f32) - (0.5f32 * (in_row as f32))));
                    let amount: f32 = ffi::value_as_float(ffi::value_at_6(row, 6i32));
                    let status_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let status = status_storage.create(|dst| {
                        ffi::value_as_string(dst, ffi::value_at_6(row, 3i32));
                    });
                    if ffi::std_equal(status, c_text(c"Territory")) {
                        {
                            let tmp_31 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_32 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_33 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign(
                                status,
                                if owner != 0i32 {
                                    tmp_32.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"Team "),
                                            tmp_31.create(|dst| {
                                                ffi::std_to_string_2(dst, owner);
                                            }),
                                        );
                                    })
                                } else {
                                    tmp_33.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Neutral"));
                                    })
                                },
                            );
                        }
                    }
                    if ffi::std_equal(status, c_text(c"Secured")) {
                        {
                            let tmp_34 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_35 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_36 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign(
                                status,
                                tmp_36.create(|dst| {
                                    ffi::std_add_4(
                                        dst,
                                        tmp_35.create(|dst| {
                                            ffi::std_add(
                                                dst,
                                                c_text(c"T"),
                                                tmp_34.create(|dst| {
                                                    ffi::std_to_string_2(dst, owner);
                                                }),
                                            );
                                        }),
                                        c_text(c" locked"),
                                    );
                                }),
                            );
                        }
                    }
                    if ffi::std_equal(status, c_text(c"Capturing")) {
                        {
                            let tmp_37 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_38 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_39 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_40 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_41 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_42 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign(
                                status,
                                tmp_42.create(|dst| {
                                    ffi::std_add_4(
                                        dst,
                                        tmp_41.create(|dst| {
                                            ffi::std_add_3(
                                                dst,
                                                tmp_39.create(|dst| {
                                                    ffi::std_add_4(
                                                        dst,
                                                        tmp_38.create(|dst| {
                                                            ffi::std_add(
                                                                dst,
                                                                c_text(c"T"),
                                                                tmp_37.create(|dst| {
                                                                    ffi::std_to_string_2(
                                                                        dst, claimant,
                                                                    );
                                                                }),
                                                            );
                                                        }),
                                                        c_text(c"   "),
                                                    );
                                                }),
                                                tmp_40.create(|dst| {
                                                    ffi::std_to_string_2(
                                                        dst,
                                                        (amount * 100_f32) as i32,
                                                    );
                                                }),
                                            );
                                        }),
                                        c_text(c"%"),
                                    );
                                }),
                            );
                        }
                    }
                    match_score_draw_round_scores_box_value(
                        box_value,
                        x_2,
                        y,
                        slot_2 - 3_f32,
                        28_f32,
                        dark,
                    );
                    match_score_draw_round_scores_box_value(
                        box_value,
                        x_2,
                        y,
                        26_f32,
                        28_f32,
                        match_score_draw_round_scores_tint(tint, owner),
                    );
                    {
                        let tmp_43 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        match_score_draw_round_scores_label(
                            label,
                            x_2,
                            y,
                            26_f32,
                            28_f32,
                            20_f32,
                            tmp_43.create(|dst| {
                                ffi::std_to_string(dst, i_3.wrapping_add(1i32 as u32));
                            }),
                            true,
                        );
                    }
                    match_score_draw_round_scores_label(
                        label,
                        x_2 + 28_f32,
                        y,
                        slot_2 - 34_f32,
                        25_f32,
                        17_f32,
                        status,
                        false,
                    );
                    if amount > (0i32 as f32) {
                        match_score_draw_round_scores_box_value(
                            box_value,
                            x_2 + 26_f32,
                            y + 23_f32,
                            slot_2 - 29_f32,
                            5_f32,
                            (((255i32 as u32).wrapping_shl(24i32 as u32)
                                | (96i32 as u32).wrapping_shl(16i32 as u32))
                                | (89i32 as u32).wrapping_shl(8i32 as u32))
                                | (87i32 as u32).wrapping_shl(0i32 as u32),
                        );
                        match_score_draw_round_scores_box_value(
                            box_value,
                            x_2 + 26_f32,
                            y + 23_f32,
                            (slot_2 - 29_f32) * amount,
                            5_f32,
                            match_score_draw_round_scores_tint(tint, claimant),
                        );
                    }
                }
                i_3 = i_3.wrapping_add(1u32);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn match_score_draw_round_scores_tint(
    _environment: Ptr,
    team: i32,
) -> u32 {
    unsafe {
        {
            let c_storage = std::pin::pin!(Storage::<12>::new(None));
            let c = c_storage.create(|dst| {
                (if team != 0i32 {
                    {
                        ffi::online_lobby_team_color(team).store(dst);
                    }
                } else {
                    (view::Components::<3>([0.58_f32, 0.65_f32, 0.7_f32])).store(dst);
                });
            });
            (((255i32 as u32).wrapping_shl(24i32 as u32)
                | (((255_f32 * *c.wrapping_add(8).cast::<f32>()) as i32) as u32)
                    .wrapping_shl(16i32 as u32))
                | (((255_f32 * *c.wrapping_add(4).cast::<f32>()) as i32) as u32)
                    .wrapping_shl(8i32 as u32))
                | (((255_f32 * *c.wrapping_add(0).cast::<f32>()) as i32) as u32)
                    .wrapping_shl(0i32 as u32)
        }
    }
}
pub(crate) unsafe extern "C" fn match_score_draw_round_scores_box_value(
    environment: Ptr,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: u32,
) {
    unsafe {
        let draw = *environment.add(0).cast::<Ptr>();
        let scale = *environment.add(8).cast::<Ptr>();
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_add_rect_filled(
                    *draw.cast::<Ptr>(),
                    tmp.create(|dst| {
                        ffi::init_im_vec2(dst, x * *scale.cast::<f32>(), y * *scale.cast::<f32>());
                    }),
                    tmp_2.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            (x + w) * *scale.cast::<f32>(),
                            (y + h) * *scale.cast::<f32>(),
                        );
                    }),
                    color,
                );
            }
        }
    }
}
pub(crate) unsafe extern "C" fn match_score_draw_round_scores_label(
    environment: Ptr,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    size: f32,
    text: Ptr,
    emphasis: bool,
) {
    unsafe {
        let heading = *environment.add(0).cast::<Ptr>();
        let font = *environment.add(8).cast::<Ptr>();
        let scale = *environment.add(16).cast::<Ptr>();
        let draw = *environment.add(24).cast::<Ptr>();
        {
            let face: Ptr = if emphasis {
                *heading.cast::<Ptr>()
            } else {
                *font.cast::<Ptr>()
            };
            let mut pixels: f32 = size * *scale.cast::<f32>();
            let dim_storage = std::pin::pin!(Storage::<8>::new(None));
            let dim = dim_storage.create(|dst| {
                ffi::im_font_calc_text_size_a(
                    dst,
                    face,
                    pixels,
                    1.0E+5f32,
                    0i32 as f32,
                    view::characters(text).first,
                );
            });
            if *dim.add(IM_VEC2_X).cast::<f32>() > (w * *scale.cast::<f32>()) {
                pixels = pixels * ((w * *scale.cast::<f32>()) / *dim.add(IM_VEC2_X).cast::<f32>());
                {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_vec2_assign(
                        dim,
                        tmp.create(|dst| {
                            ffi::im_font_calc_text_size_a(
                                dst,
                                face,
                                pixels,
                                1.0E+5f32,
                                0i32 as f32,
                                view::characters(text).first,
                            );
                        }),
                    );
                }
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_add_text(
                    *draw.cast::<Ptr>(),
                    face,
                    pixels,
                    tmp_2.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            ((x + (w * 0.5f32)) * *scale.cast::<f32>())
                                - (*dim.add(IM_VEC2_X).cast::<f32>() * 0.5f32),
                            ((y + (h * 0.5f32)) * *scale.cast::<f32>())
                                - (*dim.add(IM_VEC2_Y).cast::<f32>() * 0.5f32),
                        );
                    }),
                    (((255i32 as u32).wrapping_shl(24i32 as u32)
                        | (255i32 as u32).wrapping_shl(16i32 as u32))
                        | (255i32 as u32).wrapping_shl(8i32 as u32))
                        | (255i32 as u32).wrapping_shl(0i32 as u32),
                    view::characters(text).first,
                );
            }
        }
    }
}
pub(crate) unsafe extern "C" fn match_score_draw_round_scores_callback(
    _environment: Ptr,
    a: Ptr,
    b: Ptr,
) -> bool {
    unsafe { *a.add(PAIR_SECOND_10).cast::<i32>() > *b.add(PAIR_SECOND_10).cast::<i32>() }
}

// MatchScore::Draw
pub(crate) unsafe extern "C" fn match_score_draw() {
    unsafe {
        if (!ffi::match_score_anonymous_namespace_playing() || !crate::gui::controls::initialized())
            || ffi::friendly_progression_competitive_intermission_open()
        {
            return;
        }
        let tab: bool = (!(crate::gui::controls::with(|ui| ui.state.io.want_text_input))
            && !ffi::is_writing_online_chat())
            && ffi::keyboard_is_scancode_down(
                ffi::input_get_keyboard(ffi::input_instance()),
                SDL_SCANCODE_TAB,
                KIMF_PLAYING,
            );
        let draw = ffi::im_gui_get_foreground_draw_list();
        let mut feed_y: f32 = crate::gui::controls::display()[1] - 45_f32;
        {
            let it_storage = std::pin::pin!(Storage::<32>::new(None));
            let it = it_storage.create(|dst| {
                ffi::deque_rbegin(dst, ffi::global_state().add(STATE_FEED));
            });
            while {
                let tmp = std::pin::pin!(Storage::<32>::new(None));
                ffi::std_different_12(
                    it,
                    tmp.create(|dst| {
                        ffi::deque_rend(dst, ffi::global_state().add(STATE_FEED));
                    }),
                ) && ((crate::internal::timer::GAME.wall_time.get()
                    - *ffi::reverse_iterator_get(it).add(PAIR_FIRST).cast::<f32>())
                    < 5_f32)
            } {
                {
                    {
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        match_score_draw_banner(
                            tmp_2.create(|dst| {
                                ffi::init_basic_string_2(
                                    dst,
                                    ffi::reverse_iterator_get(it).add(PAIR_SECOND),
                                );
                            }),
                            feed_y,
                        );
                    }
                    feed_y = feed_y - (ffi::im_gui_get_text_line_height() + 12_f32);
                }
                ffi::reverse_iterator_next(it);
            }
        }
        if !(view::characters(ffi::global_state().add(STATE_WINNER)).is_empty())
            && !ffi::match_score_results()
        {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                match_score_draw_banner(
                    if ffi::std_equal(ffi::global_state().add(STATE_WINNER), c_text(c"Draw")) {
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Draw"));
                        })
                    } else {
                        tmp_7.create(|dst| {
                            ffi::std_add_6(
                                dst,
                                ffi::global_state().add(STATE_WINNER),
                                if *ffi::global_state().add(STATE_FINAL).cast::<bool>() {
                                    tmp_4.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c" wins the match"));
                                    })
                                } else {
                                    tmp_6.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c" wins round "),
                                            tmp_5.create(|dst| {
                                                ffi::std_to_string_2(
                                                    dst,
                                                    *ffi::global_state()
                                                        .add(STATE_ROUND)
                                                        .cast::<i32>(),
                                                );
                                            }),
                                        );
                                    })
                                },
                            );
                        })
                    },
                    crate::gui::controls::display()[1] * 0.45_f32,
                );
            }
        }
        if !tab && !ffi::match_score_results() {
            if ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net())
                && (*ffi::global_state().add(STATE_INITIALIZED).cast::<bool>()
                    || !(view::characters(ffi::global_state().add(STATE_WINNER)).is_empty()))
            {
                {
                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::match_score_draw_round_scores(
                        draw,
                        tmp_8.create(|dst| {
                            dst.cast::<[f32; 2]>()
                                .write(crate::gui::controls::display());
                        }),
                    );
                }
            }
            return;
        }
        let rows_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let rows = rows_storage.create(|dst| {
            ffi::match_score_anonymous_namespace_roster(dst);
        });
        {
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_sort_3(
                tmp_9.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(rows).first);
                }),
                tmp_10.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(rows).last);
                }),
                tmp_11.create(|dst| {
                    {
                        zero_bytes(dst, 1);
                    };
                }),
            );
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_set_next_window_pos(
                tmp_12.create(|dst| {
                    ffi::init_im_vec2(
                        dst,
                        crate::gui::controls::display()[0] * 0.5f32,
                        crate::gui::controls::display()[1] * 0.5f32,
                    );
                }),
                IM_GUI_COND_ALWAYS as i32,
                tmp_13.create(|dst| {
                    ffi::init_im_vec2(dst, 0.5f32, 0.5f32);
                }),
            );
        }
        {
            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_set_next_window_size(
                tmp_14.create(|dst| {
                    ffi::init_im_vec2(
                        dst,
                        crate::gui::controls::display()[0] * 0.84_f32,
                        crate::gui::controls::display()[1] * 0.69_f32,
                    );
                }),
                IM_GUI_COND_ALWAYS as i32,
            );
        }
        ffi::im_gui_begin(
            c_text(c"Scoreboard"),
            NULL,
            ((IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32)
                | (IM_GUI_WINDOW_FLAGS_NO_COLLAPSE as i32))
                | (IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32),
        );
        let scale: f32 = {
            crate::math::scalar::maximum::<f32>(
                1.1_f32,
                crate::math::scalar::minimum::<f32>(
                    2.6_f32,
                    crate::gui::controls::display()[1] / 540.0f32,
                ),
            )
        };
        ffi::im_gui_set_window_font_scale(scale);
        {
            let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_push_style_var(
                IM_GUI_STYLE_VAR_CELL_PADDING as i32,
                tmp_18.create(|dst| {
                    ffi::init_im_vec2(dst, 5_f32 * scale, 4_f32 * scale);
                }),
            );
        }
        if !(view::characters(ffi::global_state().add(STATE_WINNER)).is_empty()) {
            ffi::im_gui_text_unformatted(
                view::characters(ffi::global_state().add(STATE_WINNER)).first,
            );
        }
        if ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net()) {
            crate::gui::dimgui::format::text(format!(
                "Round {} of {}",
                *ffi::global_state().add(STATE_ROUND).cast::<i32>(),
                ffi::match_score_anonymous_namespace_round_count()
            ));
        }
        if ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net()) {
            crate::gui::dimgui::format::text(format!(
                "Capture the flag   |   First to {} captures",
                ffi::match_score_anonymous_namespace_capture_limit()
            ));
        }
        if ffi::online_is_deathmatch(ffi::match_score_anonymous_namespace_net()) {
            {
                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                crate::gui::dimgui::format::text(format!(
                    "{}   |   First to {} points",
                    crate::gui::controls::string(
                        view::characters(tmp_20.create(|dst| {
                            ffi::pv_p_rules_title(
                                dst,
                                tmp_19.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        if ffi::online_is_free_for_all(
                                            ffi::match_score_anonymous_namespace_net(),
                                        ) {
                                            c_text(c"deathmatch")
                                        } else {
                                            c_text(c"team_deathmatch")
                                        },
                                    );
                                }),
                            );
                        }))
                        .first
                    ),
                    ffi::match_score_anonymous_namespace_kill_limit()
                ));
            }
            if ffi::match_score_anonymous_namespace_lives() != 0i32 {
                ffi::im_gui_same_line();
                crate::gui::dimgui::format::text(format!(
                    "|   {} deaths per player",
                    ffi::match_score_anonymous_namespace_lives()
                ));
            }
        } else {
            if !(view::characters(ffi::global_state().add(STATE_OBJECTIVE)).is_empty()) {
                ffi::im_gui_text_unformatted(
                    view::characters(ffi::global_state().add(STATE_OBJECTIVE)).first,
                );
            } else {
                if ffi::online_is_active(ffi::match_score_anonymous_namespace_net()) {
                    ffi::im_gui_text_unformatted(
                        view::characters(
                            ffi::match_score_anonymous_namespace_net().add(ONLINE_LEVEL_NAME),
                        )
                        .first,
                    );
                }
            }
        }
        let player_wins: bool =
            ffi::online_is_free_for_all(ffi::match_score_anonymous_namespace_net())
                && (ffi::match_score_anonymous_namespace_round_count() > 1i32);
        let points: bool = ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net())
            && !(ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net()));
        // Hold points belong to the owning team even when nobody occupies the zone.
        let team_points: bool = {
            let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::match_score_anonymous_namespace_mode(c_text(c"territories"))
                && (ffi::pv_p_rules_rule(tmp_21.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"hold_points"));
                })) != 0i32)
        };
        if ffi::im_gui_begin_table(
            c_text(c"scores"),
            ((7i32.wrapping_add(points as i32)).wrapping_add(
                if ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net()) {
                    2i32
                } else {
                    0i32
                },
            ))
            .wrapping_add(if player_wins { 1i32 } else { 0i32 }),
            IM_GUI_TABLE_FLAGS_ROW_BG as i32,
        ) {
            ffi::im_gui_table_setup_column(
                c_text(c"Player"),
                IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_STRETCH as i32,
                2.8_f32,
            );
            if points {
                ffi::im_gui_table_setup_column(
                    if team_points {
                        c_text(c"Team pts")
                    } else {
                        c_text(c"Score")
                    },
                    IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_STRETCH as i32,
                    1.0f32,
                );
            }
            {
                let tmp_22 = std::pin::pin!(Storage::<48>::new(None));
                let tmp_23 = std::pin::pin!(Storage::<16>::new(None));
                let range2: Ptr = tmp_23.create(|dst| {
                    {
                        let items = tmp_22.create(|dst| {
                            {
                                zero_bytes(dst, 48);
                                *dst.add(0).cast::<Ptr>() = c_text(c"Kills");
                                *dst.add(8).cast::<Ptr>() = c_text(c"Deaths");
                                *dst.add(16).cast::<Ptr>() = c_text(c"Assists");
                                *dst.add(24).cast::<Ptr>() = c_text(c"+/-");
                                *dst.add(32).cast::<Ptr>() = c_text(c"K/D");
                                *dst.add(40).cast::<Ptr>() = c_text(c"Ping");
                            };
                        });
                        *dst.cast::<Ptr>() = items;
                        *dst.add(8).cast::<usize>() = 6;
                    };
                });
                let mut begin2: Ptr = ffi::initializer_list_begin_3(range2);
                let end2: Ptr = ffi::initializer_list_end_3(range2);
                while begin2 != end2 {
                    {
                        let title: Ptr = *begin2.cast::<Ptr>();
                        {
                            ffi::im_gui_table_setup_column(
                                title,
                                IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_STRETCH as i32,
                                1.0f32,
                            );
                        }
                    }
                    begin2 = begin2.wrapping_offset((1i32 as isize) * 8);
                }
            }
            if ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net()) {
                ffi::im_gui_table_setup_column_2(
                    c_text(c"Captures"),
                    IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_STRETCH as i32,
                );
                ffi::im_gui_table_setup_column_2(
                    c_text(c"Returns"),
                    IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_STRETCH as i32,
                );
            }
            if player_wins {
                ffi::im_gui_table_setup_column(
                    c_text(c"Wins"),
                    IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_STRETCH as i32,
                    1.0f32,
                );
            }
            ffi::im_gui_table_headers_row();
            let mut last: i32 = 1i32.wrapping_neg();
            {
                let range2_2: Ptr = rows;
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let row: Ptr = view::cursor(begin2_2);
                        {
                            let mut team: i32 = ffi::match_score_anonymous_namespace_group(row);
                            if (team != last)
                                && !(ffi::online_is_free_for_all(
                                    ffi::match_score_anonymous_namespace_net(),
                                ))
                            {
                                ffi::im_gui_table_next_column();
                                if ffi::online_is_competitive(
                                    ffi::match_score_anonymous_namespace_net(),
                                ) {
                                    crate::gui::dimgui::format::text(format!(
                                        "Team {}   {}/{}",
                                        team as i32,
                                        *(lookup::int(
                                            ffi::global_state().add(STATE_ROUND_POINTS),
                                            (&raw mut team).cast::<u8>(),
                                        ))
                                        .cast::<i32>(),
                                        if ffi::online_is_ctf(
                                            ffi::match_score_anonymous_namespace_net(),
                                        ) {
                                            ffi::match_score_anonymous_namespace_capture_limit()
                                        } else {
                                            ffi::match_score_anonymous_namespace_kill_limit()
                                        }
                                    ));
                                    if ffi::match_score_anonymous_namespace_round_count() > 1i32 {
                                        ffi::im_gui_table_next_column();
                                        crate::gui::dimgui::format::text(format!(
                                            "Wins {}",
                                            *(lookup::int(
                                                ffi::global_state().add(STATE_ROUND_WINS),
                                                (&raw mut team).cast::<u8>(),
                                            ))
                                            .cast::<i32>()
                                        ));
                                    }
                                    if ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())
                                    {
                                        ffi::im_gui_table_set_column_index(7i32);
                                        crate::gui::dimgui::format::text(format!(
                                            "{}",
                                            *(lookup::int(
                                                ffi::global_state().add(STATE_TEAM_CAPTURES),
                                                (&raw mut team).cast::<u8>(),
                                            ))
                                            .cast::<i32>()
                                        ));
                                    }
                                } else {
                                    crate::gui::dimgui::format::text(format!("Team {}", team));
                                }
                                ffi::im_gui_table_next_row();
                            } else {
                                ffi::im_gui_table_next_row();
                            }
                            last = team;
                            ffi::im_gui_table_set_column_index(0i32);
                            let color_storage = std::pin::pin!(Storage::<12>::new(None));
                            let color = color_storage.create(|dst| {
                                ffi::online_lobby_team_color(team).store(dst);
                            });
                            {
                                let tmp_24 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::im_gui_table_set_bg_color(
                                    IM_GUI_TABLE_BG_TARGET_ROW_BG0 as i32,
                                    ffi::im_gui_get_color_u32(tmp_24.create(|dst| {
                                        ffi::init_im_vec4(
                                            dst,
                                            *color.wrapping_add(0).cast::<f32>(),
                                            *color.wrapping_add(4).cast::<f32>(),
                                            *color.wrapping_add(8).cast::<f32>(),
                                            0.35_f32,
                                        );
                                    })),
                                );
                            }
                            let s = lookup::stats(
                                ffi::global_state().add(STATE_SCORES),
                                row.add(PLAYER_STATE_PLAYER_ID),
                            );
                            ffi::im_gui_text_unformatted(
                                view::characters(row.add(PLAYER_STATE_PLAYERNAME)).first,
                            );
                            if points {
                                ffi::im_gui_table_next_column();
                                {
                                    let tmp_25 = std::pin::pin!(Storage::<4>::new(None));
                                    crate::gui::dimgui::format::text(format!(
                                        "{}",
                                        if team_points {
                                            *(lookup::int(
                                                ffi::global_state().add(STATE_ROUND_POINTS),
                                                (&raw mut team).cast::<u8>(),
                                            ))
                                            .cast::<i32>()
                                        } else {
                                            *(lookup::int(
                                                ffi::global_state()
                                                    .add(STATE_GAME)
                                                    .add(OBJECTIVES_POINTS),
                                                tmp_25.put(
                                                    *row.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                                        as i32,
                                                ),
                                            ))
                                            .cast::<i32>()
                                        }
                                    ));
                                }
                            }
                            {
                                let tmp_26 = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_27 = std::pin::pin!(Storage::<16>::new(None));
                                let range3: Ptr = tmp_27.create(|dst| {
                                    {
                                        let items = tmp_26.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(0).cast::<i32>() =
                                                    *s.add(STATS_KILLS).cast::<i32>();
                                                *dst.add(4).cast::<i32>() =
                                                    *s.add(STATS_DEATHS).cast::<i32>();
                                                *dst.add(8).cast::<i32>() =
                                                    *s.add(STATS_ASSISTS).cast::<i32>();
                                                *dst.add(12).cast::<i32>() = (*s
                                                    .add(STATS_KILLS)
                                                    .cast::<i32>())
                                                .wrapping_sub(*s.add(STATS_DEATHS).cast::<i32>());
                                            };
                                        });
                                        *dst.cast::<Ptr>() = items;
                                        *dst.add(8).cast::<usize>() = 4;
                                    };
                                });
                                let mut begin3: Ptr = ffi::initializer_list_begin(range3);
                                let end3: Ptr = ffi::initializer_list_end(range3);
                                while begin3 != end3 {
                                    {
                                        let value: i32 = *begin3.cast::<i32>();
                                        {
                                            ffi::im_gui_table_next_column();
                                            crate::gui::dimgui::format::text(format!("{}", value));
                                        }
                                    }
                                    begin3 = begin3.wrapping_offset((1i32 as isize) * 4);
                                }
                            }
                            ffi::im_gui_table_next_column();
                            {
                                let kills = *s.add(STATS_KILLS).cast::<i32>();
                                let deaths = *s.add(STATS_DEATHS).cast::<i32>();
                                crate::gui::dimgui::format::text(format!(
                                    "{:.2}",
                                    f64::from(kills) / f64::from(deaths.max(1))
                                ));
                            }
                            ffi::im_gui_table_next_column();
                            if *row.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                                || !(ffi::online_is_active(
                                    ffi::match_score_anonymous_namespace_net(),
                                ))
                            {
                                ffi::im_gui_text_unformatted(c_text(c"-"));
                            } else {
                                crate::gui::dimgui::format::text(format!(
                                    "{} ms",
                                    *(lookup::uint(
                                        ffi::global_state().add(STATE_PING),
                                        row.add(PLAYER_STATE_PLAYER_ID),
                                    ))
                                    .cast::<i32>()
                                ));
                            }
                            if ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net()) {
                                ffi::im_gui_table_next_column();
                                crate::gui::dimgui::format::text(format!(
                                    "{}",
                                    *s.add(STATS_CAPTURES).cast::<i32>()
                                ));
                                ffi::im_gui_table_next_column();
                                crate::gui::dimgui::format::text(format!(
                                    "{}",
                                    *s.add(STATS_RETURNS).cast::<i32>()
                                ));
                            }
                            if player_wins {
                                ffi::im_gui_table_next_column();
                                {
                                    let tmp_29 = std::pin::pin!(Storage::<4>::new(None));
                                    crate::gui::dimgui::format::text(format!(
                                        "{}",
                                        *(lookup::int(
                                            ffi::global_state().add(STATE_ROUND_WINS),
                                            tmp_29.put(
                                                *row.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                                    as i32,
                                            ),
                                        ))
                                        .cast::<i32>()
                                    ));
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 72);
                }
            }
            ffi::im_gui_end_table();
        }
        ffi::im_gui_pop_style_var();
        ffi::im_gui_end();
    }
}
unsafe fn match_score_draw_banner(text: Ptr, y: f32) {
    use lichenthrope_interface::{Color32, FRONT, Rect, pos2, vec2};
    // The two call sites borrow a live, null-terminated feed or result string.
    let label =
        unsafe { std::ffi::CStr::from_ptr(view::characters(text).first.cast()) }.to_string_lossy();
    crate::gui::controls::with(|ui| {
        let size = ui.measure(&label, false, 0.);
        let at = pos2((ui.state.io.display_size[0] - size.x) * 0.5, y);
        let bg = Rect::from_min_size(at, size).expand2(vec2(10., 5.));
        ui.canvas.rect(FRONT, bg, 0xe1121212, 0., 0, None);
        ui.canvas
            .text(FRONT, at, ui.font(), Color32::WHITE, &label, 0., None);
    });
}
pub(crate) unsafe extern "C" fn match_score_draw_callback(
    _environment: Ptr,
    a: Ptr,
    b: Ptr,
) -> bool {
    unsafe {
        {
            if !(ffi::online_is_free_for_all(ffi::match_score_anonymous_namespace_net()))
                && (ffi::match_score_anonymous_namespace_group(a)
                    != ffi::match_score_anonymous_namespace_group(b))
            {
                return ffi::match_score_anonymous_namespace_group(a)
                    < ffi::match_score_anonymous_namespace_group(b);
            }
            if {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                (ffi::online_is_competitive(ffi::match_score_anonymous_namespace_net())
                    && !(ffi::online_is_ctf(ffi::match_score_anonymous_namespace_net())))
                    && (*(lookup::int(
                        ffi::global_state().add(STATE_GAME).add(OBJECTIVES_POINTS),
                        tmp.put(*a.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32),
                    ))
                    .cast::<i32>()
                        != *(lookup::int(
                            ffi::global_state().add(STATE_GAME).add(OBJECTIVES_POINTS),
                            tmp_2.put(*b.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32),
                        ))
                        .cast::<i32>())
            } {
                {
                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                    return *(lookup::int(
                        ffi::global_state().add(STATE_GAME).add(OBJECTIVES_POINTS),
                        tmp_3.put(*a.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32),
                    ))
                    .cast::<i32>()
                        > *(lookup::int(
                            ffi::global_state().add(STATE_GAME).add(OBJECTIVES_POINTS),
                            tmp_4.put(*b.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32),
                        ))
                        .cast::<i32>();
                }
            }
            if *((lookup::stats(
                ffi::global_state().add(STATE_SCORES),
                a.add(PLAYER_STATE_PLAYER_ID),
            ))
            .add(STATS_KILLS))
            .cast::<i32>()
                != *((lookup::stats(
                    ffi::global_state().add(STATE_SCORES),
                    b.add(PLAYER_STATE_PLAYER_ID),
                ))
                .add(STATS_KILLS))
                .cast::<i32>()
            {
                *((lookup::stats(
                    ffi::global_state().add(STATE_SCORES),
                    a.add(PLAYER_STATE_PLAYER_ID),
                ))
                .add(STATS_KILLS))
                .cast::<i32>()
                    > *((lookup::stats(
                        ffi::global_state().add(STATE_SCORES),
                        b.add(PLAYER_STATE_PLAYER_ID),
                    ))
                    .add(STATS_KILLS))
                    .cast::<i32>()
            } else {
                *a.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                    < *b.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
            }
        }
    }
}
