//! Online/player_sight from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[path = "player_sight/checkpoint.rs"]
pub(crate) mod checkpoint;
#[rustfmt::skip]
#[path = "bindings/player_sight.rs"]
mod ffi;
#[path = "player_sight/equipment.rs"]
mod equipment;
#[path = "player_sight/gear.rs"]
mod gear;
#[path = "player_sight/scene.rs"]
mod scene;
#[path = "player_sight/tracker.rs"]
pub(crate) mod tracker;
use crate::{NULL, Ptr, Storage, c_text, view};
use tracker::World;

const OBJECT_ENABLED: usize = 45;
const MOVEMENT_OBJECT_AS_CONTEXT: usize = 1056;
const PEER_CONN_ID: usize = 1;
const MOVEMENT_OBJECT_POSITION: usize = 1492;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const TIMER_GAME_TIME: usize = 16;
const PLAYER_STATE_IS_BOT: usize = 21;
const PLAYER_STATE_CONNECTED: usize = 20;
const PLAYER_STATE_OBJECT_ID: usize = 56;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const PLAYER_STATE_PEER_ID: usize = 4;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const PEER_PEER_ID: usize = 0;
const OBJECT_OBJ_FILE: usize = 144;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER: usize = 968;
const OBJECT_EXCLUDE_FROM_UNDO: usize = 227;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const ATTACHMENT_SLOT_TYPE: usize = 12;
const ATTACHMENT_SLOT_MIRRORED: usize = 32;
const ONLINE_HOST_STARTED_LEVEL: usize = 2728;
const PLAYER_STATE_SCREEN: usize = 16;
const MOVEMENT_OBJECT: u32 = 21u32;
const WOLF: u32 = 4u32;
const ITEM_OBJECT: u32 = 32u32;

// PlayerSight::Reset
pub(crate) unsafe extern "C" fn player_sight_reset() {
    *equipment::state() = equipment::State::default();
    tracker::reset();
}

// PlayerSight::Forget
pub(crate) unsafe extern "C" fn player_sight_forget(actor: i32) {
    unsafe {
        equipment::state().forget(actor);
        let common: i32 = scene::Scene::current().common(actor);
        tracker::forget(
            actor,
            common,
            ffi::online_get_object_id(ffi::online_instance(), common) == actor,
        );
    }
}

// PlayerSight::Direct
pub(crate) unsafe extern "C" fn player_sight_direct(viewer: i32, target: i32) -> bool {
    unsafe {
        let observer = scene::actor(viewer);
        let subject = scene::actor(target);
        if !scene::alive(observer)
            || !scene::alive(subject)
            || observer == subject
            || ffi::movement_object_as_on_same_team(observer, subject)
        {
            return false;
        }
        (ffi::pv_p_rules_active() && scene::Scene::current().rule(viewer, c"see_all") != 0)
            || scene::in_view(
                ffi::engine_get_scene_graph(ffi::engine_instance()),
                observer,
                subject,
            )
    }
}

// PlayerSight::ObserveBotTarget
pub(crate) unsafe extern "C" fn player_sight_observe_bot_target(viewer: i32, target: i32) {
    unsafe {
        if ffi::online_is_hosting(ffi::online_instance()) {
            tracker::bot(
                &scene::Scene::current(),
                scene::now(),
                ffi::pv_p_rules_active(),
                viewer,
                target,
            );
        }
    }
}

// PlayerSight::HasSeen
pub(crate) unsafe extern "C" fn player_sight_has_seen(viewer: i32, target: i32) -> bool {
    unsafe {
        let scene = scene::Scene::current();
        tracker::seen(scene.common(viewer), scene.common(target))
    }
}

// PlayerSight::UnawareOf
pub(crate) unsafe extern "C" fn player_sight_unaware_of(victim: i32, attacker: i32) -> bool {
    unsafe {
        let subject = scene::actor(victim);
        if subject.is_null() || !ffi::unique_ptr_as_bool(subject.add(MOVEMENT_OBJECT_AS_CONTEXT)) {
            return false;
        }
        let net = ffi::online_instance();
        let pvp = ffi::pv_p_rules_active();
        let world = scene::Scene::current();
        if pvp && world.rule(attacker, c"can_choke") == 0 {
            return false;
        }
        let storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let seat = storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        if !ffi::online_try_get_player_state(net, seat, victim)
            || (seat.add(PLAYER_STATE_IS_BOT).read() != 0 && !pvp)
        {
            // During deployment a missing competitive seat is not an unaware guard.
            return !pvp
                && scene::named(c"int IsUnaware()", |key| {
                    ffi::movement_object_has_function(subject, key)
                        && ffi::movement_object_query_int_function(subject, key) == 1
                });
        }
        let vulnerability = if pvp {
            world.rule(victim, c"chokeable")
        } else {
            scene::named(c"unseen_chokeholds", |key| {
                ffi::online_mode_setting(net, key)
            })
        };
        if vulnerability == 0
            || seat.add(PLAYER_STATE_CONNECTED).read() == 0
            || !scene::alive(subject)
            || !scene::named(c"tethered", |key| {
                ffi::movement_object_as_has_var(subject, key)
                    && ffi::movement_object_as_get_int_var(subject, key) == 0
            })
            || (vulnerability != 2 && player_sight_has_seen(victim, attacker))
        {
            return false;
        }
        let holder = scene::actor(attacker);
        scene::alive(holder)
            && holder != subject
            && !ffi::movement_object_as_on_same_team(holder, subject)
    }
}

// PlayerSight::Update
pub(crate) unsafe extern "C" fn player_sight_update(graph: Ptr) {
    unsafe { scene::update(graph) }
}

// PlayerSight::Receive
pub(crate) unsafe extern "C" fn player_sight_receive(rows: Ptr) {
    unsafe { scene::receive(rows) }
}

unsafe fn heal(actor: i32, amount: f32) {
    unsafe {
        let target = scene::actor(actor);
        if !scene::alive(target) || amount <= 0.0 || !amount.is_finite() {
            return;
        }
        if ffi::online_is_local_avatar(ffi::online_instance(), actor) {
            let value = amount.min(1.0);
            gear::execute(target, &format!("PvPHeal({value:.6},{value:.6});"));
        } else {
            if ffi::online_is_hosting(ffi::online_instance()) {
                let message_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let message = message_storage.create(|dst| {
                    ffi::init_value(dst);
                });
                {
                    let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at(message, c_text(c"action")),
                        tmp_6.create(|dst| {
                            ffi::init_value_2(dst, c_text(c"vampirism"));
                        }),
                    );
                }
                {
                    let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at(message, c_text(c"actor")),
                        tmp_7.create(|dst| {
                            ffi::init_value_4(
                                dst,
                                ffi::online_get_original_id(ffi::online_instance(), actor),
                            );
                        }),
                    );
                }
                {
                    let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at(message, c_text(c"amount")),
                        tmp_8.create(|dst| {
                            ffi::init_value_5(dst, amount as f64);
                        }),
                    );
                }
                {
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_11 =
                        std::pin::pin!(Storage::<4>::new(Some(ffi::drop_online_message_ref)));
                    ffi::online_send_to_owner_of(
                        ffi::online_instance(),
                        actor,
                        tmp_11.create(|dst| {
                            ffi::online_message_handler_template_create(
                                dst,
                                ffi::global_message_handler(),
                                tmp_10.create(|dst| {
                                    ffi::fast_writer_write(dst, message);
                                }),
                            );
                        }),
                        false,
                    );
                }
            }
        }
    }
}

// PlayerSight::ReceiveHealing
pub(crate) unsafe extern "C" fn player_sight_receive_healing(msg: Ptr) {
    unsafe {
        if (!ffi::pv_p_rules_active()
            || !(ffi::value_is_int(ffi::value_at_4(msg, c_text(c"actor")))))
            || !(ffi::value_is_numeric(ffi::value_at_4(msg, c_text(c"amount"))))
        {
            return;
        }
        heal(
            ffi::online_get_object_id(
                ffi::online_instance(),
                ffi::value_as_int(ffi::value_at_4(msg, c_text(c"actor"))),
            ),
            ffi::value_as_float(ffi::value_at_4(msg, c_text(c"amount"))),
        );
    }
}

// PlayerSight::Equipment
pub(crate) unsafe extern "C" fn player_sight_equipment(graph: Ptr) {
    unsafe { equipment::update(graph) }
}

// PlayerSight::Draw
pub(crate) unsafe extern "C" fn player_sight_draw() {
    unsafe {
        let net = ffi::online_instance();
        if !ffi::online_is_active(net)
            || ffi::online_lobby_waiting(net)
            || net.add(ONLINE_HOST_STARTED_LEVEL).read() == 0
            || ffi::online_coop_cutscene(net)
            || ffi::online_lobby_build(net)
            || ffi::match_score_results()
            || !crate::gui::controls::initialized()
        {
            return;
        }
        let competitive = ffi::pv_p_rules_active();
        let draw = ffi::im_gui_get_foreground_draw_list();
        let height = crate::gui::controls::display()[1];
        let radius = 5.0_f32.max(height * 0.008);
        let world = scene::Scene::current();
        let all = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let own = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let roster = view::elements::<72>(all.create(|dst| {
            ffi::online_get_player_states(dst, net);
        }));
        let locals = view::elements::<72>(own.create(|dst| {
            ffi::online_get_local_player_states(dst, net);
        }));
        for i in 0..locals.len() {
            let local = locals.get(i);
            let id = local.add(PLAYER_STATE_OBJECT_ID).cast::<i32>().read();
            let screen = local.add(PLAYER_STATE_SCREEN).cast::<i32>().read();
            let viewer = scene::actor(id);
            if viewer.is_null() {
                continue;
            }
            let can_mark = competitive && scene::alive(viewer);
            let mark = can_mark && world.rule(id, c"markers") != 0;
            for j in 0..roster.len() {
                let seat = roster.get(j);
                let target = seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>().read();
                let bot = seat.add(PLAYER_STATE_IS_BOT).read() != 0;
                if seat.add(PLAYER_STATE_CONNECTED).read() == 0
                    || target == id
                    || (!bot && !competitive)
                {
                    continue;
                }
                let actor = scene::actor(target);
                if !scene::alive(actor) {
                    continue;
                }
                let player = seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>().read();
                let objective = ffi::waypoint_hud_tracks(screen, player as i32);
                if ffi::movement_object_as_on_same_team(viewer, actor) {
                    let tag = if bot {
                        !objective
                    } else {
                        seat.add(PLAYER_STATE_PEER_ID).read() != ffi::online_local_peer_id(net)
                    };
                    if tag {
                        ffi::waypoint_hud_draw_roster_tag(screen, seat, actor, false);
                    }
                    continue;
                }
                // Friendly labels never reveal an enemy. A gameplay sighting
                // alone also does not imply a HUD marker.
                if !can_mark
                    || objective
                    || !enemy_marker(mark, world.rule(target, c"waypoint"), || {
                        player_sight_has_seen(id, target)
                    })
                {
                    continue;
                }
                if bot {
                    ffi::waypoint_hud_draw_roster_tag(screen, seat, actor, true);
                    continue;
                }
                let mut pos = actor
                    .add(MOVEMENT_OBJECT_POSITION)
                    .cast::<[f32; 3]>()
                    .read();
                pos[1] += 1.14;
                let mut px = [0.0f32; 2];
                if !ffi::project_to_local_screen(
                    screen,
                    pos.as_mut_ptr().cast(),
                    2.0 * radius,
                    px.as_mut_ptr().cast(),
                    false,
                    true,
                ) {
                    continue;
                }
                let (x, y) = (px[0], height - px[1]);
                for (border, color) in [(2.0, [24, 12, 10, 225]), (0.0, [255, 92, 57, 255])] {
                    let mut a = [x - radius - border, y - radius - border];
                    let mut b = [x + radius + border, y - radius - border];
                    let mut c = [x, y + radius + border];
                    ffi::im_draw_list_add_triangle_filled(
                        draw,
                        a.as_mut_ptr().cast(),
                        b.as_mut_ptr().cast(),
                        c.as_mut_ptr().cast(),
                        u32::from_le_bytes(color),
                    );
                }
            }
        }
    }
}

fn enemy_marker(mark: bool, waypoint: i32, seen: impl FnOnce() -> bool) -> bool {
    waypoint == 2 || ((mark || waypoint == 1) && seen())
}

#[cfg(test)]
mod tests {
    #[test]
    fn player_sight_and_objective_waypoints_have_independent_opt_ins() {
        assert!(!super::enemy_marker(false, 0, || true));
        assert!(super::enemy_marker(false, 1, || true));
        assert!(!super::enemy_marker(true, 0, || false));
        assert!(super::enemy_marker(true, 0, || true));
        assert!(super::enemy_marker(false, 2, || panic!("always visible")));
    }
}
