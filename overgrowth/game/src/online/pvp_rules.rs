//! Online/pvp_rules from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/pvp_rules.rs"]
mod ffi;
const TIMER_GAME_TIME: usize = 16;
const PLAYER_STATE_OBJECT_ID: usize = 56;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const LOBBY_SLOT_UID: usize = 8;
const OBJECT_ENABLED: usize = 45;
const MOVEMENT_OBJECT_POSITION: usize = 1492;
const CATEGORY_SHOP: usize = 100;
const SCENE_GRAPH_ITEM_OBJECTS: usize = 13408;
const OBJECT_OBJ_FILE: usize = 144;
const OBJECT_CREATED_ON_THE_FLY: usize = 225;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const PLAYER_STATE_TEAM: usize = 12;
const PLAYER_STATE_IS_BOT: usize = 21;
const PLAYER_STATE_PEER_ID: usize = 4;
const PEER_PEER_ID: usize = 0;
const PEER_CONN_ID: usize = 1;
const HOTSPOT_OBJECT: u32 = 26u32;
const DISCONNECTED: i32 = 1001i32;

use super::pvp_settings;
use crate::{Ptr, Storage, c_text, copy_bytes, text, view};
pub(crate) mod runtime;

unsafe fn net() -> Ptr {
    unsafe { crate::services::online_instance() }
}
unsafe fn common(actor: i32) -> i32 {
    unsafe { ffi::online_get_original_id(net(), actor) }
}
unsafe fn now() -> f32 {
    unsafe {
        *crate::globals::global_game_timer()
            .add(TIMER_GAME_TIME)
            .cast::<f32>()
    }
}
unsafe fn name<'a>(s: Ptr) -> &'a str {
    unsafe { std::str::from_utf8(text::bytes(s)).unwrap_or_default() }
}
unsafe fn string(dst: Ptr, s: &str) {
    unsafe { text::from_bytes(dst, s.as_ptr().cast_mut(), s.len() as u64) }
}

unsafe fn seats(wire: bool) -> Vec<runtime::Seat> {
    unsafe {
        let storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let players = storage.create(|dst| {
            ffi::online_get_player_states(dst, net());
        });
        let rows = view::elements::<72>(players);
        let mut out = Vec::with_capacity(rows.len() as usize);
        for i in 0..rows.len() {
            let row = rows.get(i);
            let actor = *row.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
            if actor < 0 {
                continue;
            }
            let player = *row.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
            let slot = if wire {
                String::new()
            } else {
                let seat = ffi::online_get_lobby_slot(net(), player);
                if seat.is_null() {
                    continue;
                }
                name(seat.add(LOBBY_SLOT_UID)).to_owned()
            };
            out.push(runtime::Seat {
                actor: common(actor),
                player: player as i32,
                slot,
            });
        }
        out
    }
}

// Read engine handles before locking the timer state. A callback can read
// these rules again, and a disconnected player can release the original UID.
unsafe fn export(dst: Ptr, wire: bool) {
    unsafe {
        let seats = seats(wire);
        let time = now();
        let doc = runtime::state().export(time, &seats, wire);
        string(dst, &doc.to_string());
    }
}

unsafe fn document(v: Ptr) -> Option<serde_json::Value> {
    unsafe {
        let storage = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let source = storage.create(|dst| {
            ffi::fast_writer_write(dst, v);
        });
        serde_json::from_slice(text::bytes(source)).ok()
    }
}

unsafe fn conversion_policy(actor: i32, key: &str) -> i32 {
    unsafe {
        let net = net();
        if !matches!(key, "convertible" | "convert")
            || text::bytes(ffi::online_lobby_mode(net)) != b"infection"
        {
            return 0;
        }
        let mut team = ffi::online_assigned_mode_team(net, actor);
        if team <= 0 {
            let storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
            let player = storage.create(|dst| ffi::init_player_state(dst));
            if ffi::online_try_get_player_state(net, player, actor) {
                team = *player.add(PLAYER_STATE_TEAM).cast::<i32>();
            }
        }
        if team <= 0 {
            return 0;
        }
        let storage = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let key = storage.create(|dst| string(dst, &format!("og-online-deathmatch.{key}@{team}")));
        ffi::online_mode_setting(net, key)
    }
}
// PvPRules::(anonymous namespace)::Toggle
pub(crate) unsafe extern "C" fn pv_p_rules_anonymous_namespace_toggle(marker: Ptr, enabled: bool) {
    unsafe {
        ffi::object_set_enabled(marker, enabled);
        ffi::online_send(net(), ffi::object_get_id(marker), enabled);
    }
}

// PvPRules::(anonymous namespace)::CheckPickup
pub(crate) unsafe extern "C" fn pv_p_rules_anonymous_namespace_check_pickup(
    user: Ptr,
    id: i32,
    enable: bool,
) -> f32 {
    unsafe {
        let graph: Ptr = user;
        if !ffi::scene_graph_does_object_with_id_exist(graph, id) {
            return -1.0f32;
        }
        let marker: Ptr = ffi::scene_graph_get_object_from_id(graph, id);
        if (ffi::object_get_type(marker) as i32) != (HOTSPOT_OBJECT as i32) {
            return -1.0f32;
        }
        let params: Ptr = ffi::object_get_script_params(marker);
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::script_params_has_param(
                params,
                tmp.create(|dst| {
                    ffi::init_basic_string_4(dst, c_text(c"PvP powerup"));
                }),
            ))
        } {
            return -1.0f32;
        }
        if enable {
            ffi::pv_p_rules_anonymous_namespace_toggle(marker, true);
        }
        if !(*marker.add(OBJECT_ENABLED).cast::<bool>()) {
            return 0.0f32;
        }
        let radius: f32 = {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            crate::math::scalar::minimum::<f32>(
                20.0f32,
                crate::math::scalar::maximum::<f32>(
                    0.5f32,
                    ffi::script_params_as_get_float(
                        params,
                        tmp_4.create(|dst| {
                            ffi::init_basic_string_4(dst, c_text(c"Pickup radius"));
                        }),
                    ),
                ),
            )
        };
        let type_value: i32 = {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_get_int(
                params,
                tmp_6.create(|dst| {
                    ffi::init_basic_string_4(dst, c_text(c"PvP powerup"));
                }),
            )
        };
        let power_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let power = power_storage.create(|dst| {
            ffi::init_basic_string_4(
                dst,
                if type_value == 1i32 {
                    c_text(c"haste")
                } else {
                    if type_value == 2i32 {
                        c_text(c"guard")
                    } else {
                        c_text(c"custom")
                    }
                },
            );
        });
        if {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::pv_p_rules_rule(tmp_7.create(|dst| {
                ffi::std_add(dst, power, c_text(c"_duration"));
            })) <= 0i32
        } {
            return 0.0f32;
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range2: Ptr = tmp_8.create(|dst| {
                ffi::online_get_player_states(dst, net());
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
                        if !(ffi::match_score_competitive_seat_alive(
                            *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
                        )) {
                            break 'body_1;
                        }
                        let body: Ptr = ffi::scene_graph_get_object_from_id(
                            graph,
                            *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if body.is_null()
                            || (view::Components::<3>::load(body.add(MOVEMENT_OBJECT_POSITION))
                                .sub(view::Components::<3>::load(ffi::object_get_translation(
                                    marker,
                                )))
                                .length_squared()
                                > (radius * radius))
                        {
                            break 'body_1;
                        }
                        ffi::pv_p_rules_powerup(
                            *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            power,
                        );
                        ffi::pv_p_rules_anonymous_namespace_toggle(marker, false);
                        {
                            let tmp_10 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            return crate::math::scalar::maximum::<f32>(
                                1.0f32,
                                ffi::script_params_as_get_float(
                                    params,
                                    tmp_10.create(|dst| {
                                        ffi::init_basic_string_4(dst, c_text(c"Recharge seconds"));
                                    }),
                                ),
                            );
                        }
                    }
                }
                view::advance_cursor(begin2, 72);
            }
        }
        0.0f32
    }
}

// PvPRules::(anonymous namespace)::FilterMapWeapons
pub(crate) unsafe extern "C" fn pv_p_rules_anonymous_namespace_filter_map_weapons(graph: Ptr) {
    unsafe {
        let filter: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::pv_p_rules_rule(tmp.create(|dst| {
                ffi::init_basic_string_4(dst, c_text(c"map_weapons"));
            }))
        };
        if !(filter != 0i32) {
            return;
        }
        let pool_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let pool = pool_storage.create(|dst| {
            ffi::init_vector_3(dst);
        });
        let cats: Ptr = ffi::weapon_categories_catalog();
        {
            let mut i: i32 = 1i32;
            while i <= (view::elements::<136>(cats).len() as i32) {
                {
                    if {
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        runtime::weapon(
                            filter,
                            i,
                            *((view::elements::<136>(cats).get(i.wrapping_sub(1i32) as u64))
                                .add(CATEGORY_SHOP))
                            .cast::<bool>()
                                && !(view::characters(tmp_2.create(|dst| {
                                    ffi::pv_p_rules_weapon(dst, i);
                                }))
                                .is_empty()),
                        )
                    } {
                        {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::vector_push_back_2(
                                pool,
                                tmp_3.create(|dst| {
                                    ffi::pv_p_rules_weapon(dst, i);
                                }),
                            );
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if view::elements::<32>(pool).is_empty() {
            return;
        }
        let items_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let items = items_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        {
            let range2: Ptr = graph.add(SCENE_GRAPH_ITEM_OBJECTS);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                'body_2: {
                    let o: Ptr = *view::cursor(begin2).cast::<Ptr>();
                    {
                        let mut item: Ptr = o;
                        if (((ffi::std_equal(
                            item.add(OBJECT_OBJ_FILE),
                            c_text(c"Data/Items/heavenly_blade.xml"),
                        ) || !(*item.add(OBJECT_ENABLED).cast::<bool>()))
                            || ffi::item_object_is_held(item))
                            || (ffi::item_object_stuck_in_whom(item) >= 0i32))
                            || *item.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>()
                        {
                            break 'body_2;
                        }
                        let cat: Ptr = ffi::weapon_categories_for_item(item.add(OBJECT_OBJ_FILE));
                        if (cat.is_null() || !(*cat.add(CATEGORY_SHOP).cast::<bool>()))
                            || ((filter < 0i32)
                                && ((filter
                                    < (view::elements::<136>(cats).len() as i32).wrapping_neg())
                                    || (cat
                                        != view::elements::<136>(cats)
                                            .get(filter.wrapping_neg().wrapping_sub(1i32) as u64))))
                        {
                            break 'body_2;
                        }
                        ffi::vector_push_back_3(items, (&raw mut item).cast::<u8>());
                    }
                }
                view::advance_cursor(begin2, 8);
            }
        }
        let mut rng = crate::random::games::map_stream();
        {
            let range2_2: Ptr = items;
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                'body_3: {
                    let old: Ptr = *view::cursor(begin2_2).cast::<Ptr>();
                    {
                        let choices = view::elements::<32>(pool);
                        let path = choices.get(rng.index(choices.len() as u32) as u64);
                        if ffi::std_equal_2(old.add(OBJECT_OBJ_FILE), path) {
                            break 'body_3;
                        }
                        let id: i32 = ffi::map_editor_create_object(
                            *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                            path,
                        );
                        if (id < 0i32) || !ffi::scene_graph_does_object_with_id_exist(graph, id) {
                            break 'body_3;
                        }
                        let object: Ptr = ffi::scene_graph_get_object_from_id(graph, id);
                        ffi::object_set_translation(object, ffi::object_get_translation(old));
                        ffi::object_set_rotation(object, ffi::object_get_rotation(old));
                        {
                            let tmp_5 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::online_send_2(
                                net(),
                                tmp_5.create(|dst| {
                                    ffi::init_basic_string_5(dst, path);
                                }),
                                tmp_6.create(|dst| {
                                    copy_bytes(ffi::object_get_translation(old), dst, 12);
                                }),
                                id,
                            );
                        }
                        ffi::map_editor_remove_object(
                            *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                            old,
                            graph,
                        );
                    }
                }
                view::advance_cursor(begin2_2, 8);
            }
        }
    }
}

// PvPRules::Reset
pub(crate) unsafe extern "C" fn pv_p_rules_reset() {
    runtime::reset()
}

// PvPRules::Forget
pub(crate) unsafe extern "C" fn pv_p_rules_forget(actor: i32) {
    runtime::forget(unsafe { common(actor) })
}

// PvPRules::SaveTimers
pub(crate) unsafe extern "C" fn pv_p_rules_save_timers(output: Ptr) -> Ptr {
    unsafe {
        let doc = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        ffi::init_value(output);
        ffi::reader_parse(doc.create(|dst| export(dst, false)), output, false);
        output
    }
}

// PvPRules::ValidTimers
pub(crate) unsafe extern "C" fn pv_p_rules_valid_timers(v: Ptr) -> bool {
    unsafe { document(v) }
        .is_some_and(|doc| runtime::Runtime::default().restore(0., &doc, &[]).is_some())
}

// PvPRules::RestoreTimers
pub(crate) unsafe extern "C" fn pv_p_rules_restore_timers(v: Ptr) {
    unsafe {
        let Some(doc) = document(v) else {
            return;
        };
        let seats = seats(false);
        let time = now();
        runtime::state().restore(time, &doc, &seats);
    }
}

// PvPRules::Receive
pub(crate) unsafe extern "C" fn pv_p_rules_receive(v: Ptr) {
    unsafe {
        if let Some(doc) = document(v) {
            let time = now();
            runtime::state().receive(time, &doc);
        }
    }
}

// PvPRules::Respawn
pub(crate) unsafe extern "C" fn pv_p_rules_respawn(actor: i32) {
    unsafe {
        if ffi::online_is_hosting(net()) && actor >= 0 {
            let actor = common(actor);
            let until = now() + pvp_settings::rule("spawn_duration") as f32;
            runtime::state().respawn(actor, until);
        }
    }
}

// PvPRules::Powerup
pub(crate) unsafe extern "C" fn pv_p_rules_powerup(actor: i32, type_value: Ptr) {
    unsafe {
        if ffi::pv_p_rules_active() && ffi::online_is_hosting(net()) && actor >= 0 {
            let actor = common(actor);
            let power = name(type_value);
            let until = now() + pvp_settings::rule(&format!("{power}_duration")) as f32;
            runtime::state().grant(actor, power, until);
        }
    }
}

// PvPRules::SetRoles
pub(crate) unsafe extern "C" fn pv_p_rules_set_roles(actor: i32, names: Ptr) {
    unsafe {
        if ffi::online_is_hosting(net()) && actor >= 0 {
            let actor = common(actor);
            let names = name(names);
            runtime::state().roles(actor, names);
        }
    }
}

// PvPRules::Trait
pub(crate) unsafe extern "C" fn pv_p_rules_trait(actor: i32, key_value: Ptr) -> i32 {
    unsafe {
        if !ffi::pv_p_rules_active() {
            return 0;
        }
        let key = name(key_value);
        let policy = conversion_policy(actor, key);
        pvp_settings::trait_value(common(actor), now(), key, policy)
    }
}
// PvPRules::Betrayal
pub(crate) unsafe extern "C" fn pv_p_rules_betrayal(actor: i32) {
    unsafe {
        let p_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let p = p_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((((!(ffi::pv_p_rules_rule(tmp.create(|dst| {
                ffi::init_basic_string_4(dst, c_text(c"boot"));
            })) != 0i32)
                || !(ffi::online_is_hosting(net())))
                || !(ffi::online_try_get_player_state(net(), p, actor)))
                || *p.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                || ((*p.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                    == (ffi::online_local_peer_id(net()) as i32)))
                || !(runtime::betrayal(*p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32))
        } {
            return;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            let range1: Ptr = tmp_2.create(|dst| {
                ffi::online_get_peers(dst, net());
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
                        if (*peer.add(PEER_PEER_ID).cast::<u8>() as i32)
                            == (*p.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                        {
                            ffi::online_close_connection(
                                net(),
                                *peer.add(PEER_CONN_ID).cast::<u8>(),
                                DISCONNECTED,
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 152);
            }
        }
    }
}

// PvPRules::Update
pub(crate) unsafe extern "C" fn pv_p_rules_update(graph: Ptr) {
    unsafe {
        if (graph.is_null() || !(ffi::online_is_hosting(net()))) || ffi::online_lobby_waiting(net())
        {
            return;
        }
        if (!(*graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).is_null()
            && ffi::match_score_competitive_round_live())
            && (runtime::filter_map())
        {
            ffi::pv_p_rules_anonymous_namespace_filter_map_weapons(graph);
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
                let range2: Ptr = tmp.create(|dst| {
                    ffi::scene_graph_get_objects_of_type(dst, graph, HOTSPOT_OBJECT);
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
                    {
                        let marker: Ptr = *view::cursor(begin2).cast::<Ptr>();
                        {
                            if {
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_params_has_param(
                                    ffi::object_get_script_params(marker),
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string_4(dst, c_text(c"PvP powerup"));
                                    }),
                                ) && (runtime::inactive(ffi::object_get_id(marker), now()))
                            } {
                                ffi::pv_p_rules_anonymous_namespace_toggle(marker, false);
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
        }
        if ffi::match_score_competitive_round_live() {
            runtime::pickups(now(), |id, enable| {
                pv_p_rules_anonymous_namespace_check_pickup(graph, id, enable)
            });
        }
        let due = runtime::state().due(now());
        if due {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_3(
                    net(),
                    tmp_3.create(|dst| {
                        export(dst, true);
                    }),
                );
            }
        }
    }
}
