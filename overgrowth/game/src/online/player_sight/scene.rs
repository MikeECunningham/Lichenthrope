//! Game-thread observations. Collect every seat's reports before changing
//! the recognition table so a report cannot echo in the same scan.
use super::tracker::{Pair, Seat, World};
use super::*;
use crate::view::Components;
use std::ffi::CStr;
use std::fmt::Write;

type Key = &'static CStr;
type V3 = Components<3>;
const RANGE: f32 = 34.0;

pub(super) unsafe fn actor(id: i32) -> Ptr {
    unsafe {
        let graph = ffi::engine_get_scene_graph(ffi::engine_instance());
        if graph.is_null() || id < 0 {
            return NULL;
        }
        let object = ffi::scene_graph_get_object_from_id(graph, id);
        if !object.is_null() && ffi::object_get_type(object) == MOVEMENT_OBJECT {
            object
        } else {
            NULL
        }
    }
}

pub(super) fn named<R>(name: Key, run: impl FnOnce(Ptr) -> R) -> R {
    unsafe {
        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        run(tmp.create(|dst| {
            ffi::init_basic_string(dst, c_text(name));
        }))
    }
}

pub(super) unsafe fn alive(character: Ptr) -> bool {
    unsafe {
        !character.is_null()
            && character.add(OBJECT_ENABLED).read() != 0
            && ffi::unique_ptr_as_bool(character.add(MOVEMENT_OBJECT_AS_CONTEXT))
            && named(c"knocked_out", |key| {
                ffi::movement_object_as_has_var(character, key)
                    && ffi::movement_object_as_get_int_var(character, key) == 0
            })
    }
}

unsafe fn position(character: Ptr) -> V3 {
    unsafe { V3::load(character.add(MOVEMENT_OBJECT_POSITION)) }
}

fn in_cone(delta: V3, facing: impl FnOnce() -> V3) -> bool {
    let d2 = delta.length_squared();
    d2 > 0.0 && d2 <= RANGE * RANGE && facing().dot(delta.div(V3::splat(d2.sqrt()))) >= 0.15
}

pub(super) unsafe fn in_view(graph: Ptr, viewer: Ptr, target: Ptr) -> bool {
    unsafe {
        let mut eyes = position(viewer).add(Components([0., 0.48, 0.]));
        let mut point = position(target).add(Components([0., 0.36, 0.]));
        // Keep the cone at arm's length. Proximity must not reveal a rear grab.
        if !in_cone(point.sub(eyes), || {
            let mut facing = V3::splat(0.);
            ffi::movement_object_get_view_facing(viewer).store((&raw mut facing).cast());
            facing
        }) {
            return false;
        }
        let world = graph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>().read();
        let mut hit = V3::splat(0.);
        !world.is_null()
            && (ffi::bullet_world_check_ray_collision(
                world,
                (&raw mut eyes).cast(),
                (&raw mut point).cast(),
                (&raw mut hit).cast(),
            )
            .is_null()
                || hit.sub(point).length_squared() < 0.025)
    }
}

pub(super) fn now() -> f32 {
    crate::internal::timer::GAME.time.get()
}

// Values are read only during the simulation phase, never from the I/O thread.
pub(super) struct Scene(Ptr);
impl Scene {
    pub(super) unsafe fn current() -> Self {
        unsafe { Self(ffi::online_instance()) }
    }

    fn setting(&self, name: Key) -> bool {
        named(name, |k| unsafe {
            ffi::online_mode_setting(self.0, k) != 0
        })
    }
    pub(super) fn rule(&self, actor: i32, name: Key) -> i32 {
        named(name, |k| unsafe { ffi::pv_p_rules_trait(actor, k) })
    }
}

impl World for Scene {
    fn common(&self, id: i32) -> i32 {
        unsafe { ffi::online_get_original_id(self.0, id) }
    }
    fn alive(&self, id: i32) -> bool {
        unsafe { alive(actor(id)) }
    }
    fn same_team(&self, a: i32, b: i32) -> bool {
        unsafe {
            let (first, second) = (actor(a), actor(b));
            !first.is_null()
                && !second.is_null()
                && ffi::movement_object_as_on_same_team(first, second)
        }
    }
    fn duration_ms(&self, viewer: i32, recognition: bool) -> i32 {
        self.rule(
            viewer,
            if recognition {
                c"recognition"
            } else {
                c"memory"
            },
        )
    }
    fn multiplier(&self, target: i32, recognition: bool) -> i32 {
        self.rule(
            target,
            if recognition {
                c"recognition_mult"
            } else {
                c"memory_mult"
            },
        )
    }
}

impl Scene {
    unsafe fn reports(&self, graph: Ptr, pvp: bool) -> (Vec<Seat>, Vec<Pair>) {
        unsafe {
            let states = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let owned = states.create(|dst| {
                ffi::online_get_player_states(dst, self.0);
            });
            let players = view::elements::<72>(owned);
            let mut seats = Vec::with_capacity(players.len() as usize);
            let mut reports = Vec::new();
            let actors = view::elements::<8>(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS));
            // No gameplay callbacks run during a scan. Query each in-range
            // target's script at most once, even with many online seats.
            let mut living = Vec::new();
            for i in 0..players.len() {
                let state = players.get(i);
                let id = state.add(PLAYER_STATE_OBJECT_ID).cast::<i32>().read();
                if state.add(PLAYER_STATE_CONNECTED).read() == 0 || id < 0 {
                    continue;
                }
                let viewer = actor(id);
                let bot = state.add(PLAYER_STATE_IS_BOT).read() != 0;
                let active = alive(viewer)
                    && (!bot
                        || pvp
                        || crate::online::online::online_is_survival_mode(self.0)
                        || ffi::online_lobby_bot_uses_pv_p(
                            self.0,
                            state.add(PLAYER_STATE_PLAYER_ID).cast::<u32>().read(),
                        ));
                let all = active && pvp && self.rule(id, c"see_all") != 0;
                let share = active
                    && if pvp {
                        self.rule(id, c"share") != 0
                    } else {
                        self.setting(c"shared_vision")
                    };
                let peer = i32::from(state.add(PLAYER_STATE_PEER_ID).read());
                seats.push(Seat {
                    actor: id,
                    peer,
                    bot,
                    active,
                    all,
                    share,
                });
                if !active {
                    continue;
                }
                if bot
                    && !all
                    && (!pvp
                        || named(c"asleep", |key| {
                            ffi::movement_object_as_has_var(viewer, key)
                                && ffi::movement_object_as_get_bool_var(viewer, key)
                        }))
                {
                    continue;
                }
                let origin = position(viewer);
                living.resize(actors.len() as usize, None);
                for j in 0..actors.len() {
                    let target = actors.get(j).cast::<Ptr>().read();
                    if target.is_null()
                        || target == viewer
                        || (!all
                            && position(target).sub(origin).length_squared()
                                > (RANGE + 1.) * (RANGE + 1.))
                    {
                        continue;
                    }
                    if *living[j as usize].get_or_insert_with(|| alive(target))
                        && !ffi::movement_object_as_on_same_team(viewer, target)
                        && (all || in_view(graph, viewer, target))
                    {
                        reports.push(Pair {
                            viewer: id,
                            target: ffi::object_get_id(target),
                        });
                    }
                }
            }
            (seats, reports)
        }
    }
}

// Same compact integer arrays and terminal newline as FastWriter. The
// tracker supplies sorted rows and suppresses unchanged peers.
fn packet(pairs: &[Pair]) -> String {
    let mut text = String::from("{\"action\":\"player_sight\",\"rows\":[");
    for (i, group) in pairs.chunk_by(|a, b| a.viewer == b.viewer).enumerate() {
        if i > 0 {
            text.push(',');
        }
        write!(text, "[{}", group[0].viewer).unwrap();
        for pair in group {
            write!(text, ",{}", pair.target).unwrap();
        }
        text.push(']');
    }
    text.push_str("]}\n");
    text
}

pub(super) unsafe fn update(graph: Ptr) {
    unsafe {
        let scene = Scene::current();
        let net = scene.0;
        if graph.is_null()
            || !ffi::online_is_active(net)
            || ffi::online_lobby_waiting(net)
            || ffi::online_lobby_build(net)
        {
            return;
        }
        let time = now();
        if !tracker::due(time) {
            return;
        }
        let pvp = ffi::pv_p_rules_active();
        let (seats, reports) = scene.reports(graph, pvp);
        tracker::scan(&scene, time, pvp, &seats, &reports);
        let reverse = pvp || scene.setting(c"unseen_chokeholds");
        let peers = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let owned = peers.create(|dst| {
            ffi::online_get_peers(dst, net);
        });
        let peers = view::elements::<152>(owned);
        let ids: Vec<_> = (0..peers.len())
            .map(|i| i32::from(peers.get(i).add(PEER_PEER_ID).read()))
            .collect();
        tracker::publish(&scene, time, reverse, &seats, &ids, |i, pairs| {
            let connection = peers.get(i as u64).add(PEER_CONN_ID).read();
            let text = packet(pairs);
            let msg = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_send_to(
                net,
                connection,
                msg.create(|dst| {
                    crate::text::from_bytes(dst, text.as_ptr().cast_mut(), text.len() as u64)
                }),
            );
        });
    }
}

pub(super) unsafe fn receive(rows: Ptr) {
    unsafe {
        if !ffi::value_is_array(rows) {
            return;
        }
        let mut pairs = Vec::new();
        for index in 0..ffi::value_size(rows) {
            let row = ffi::value_at_3(rows, index);
            if !ffi::value_is_array(row) || ffi::value_size(row) < 2 {
                return;
            }
            let head = ffi::value_at_3(row, 0);
            if !ffi::value_is_int(head) {
                return;
            }
            let viewer = ffi::value_as_int(head);
            for i in 1..ffi::value_size(row) {
                let cell = ffi::value_at_3(row, i);
                if !ffi::value_is_int(cell) {
                    return;
                }
                pairs.push(Pair {
                    viewer,
                    target: ffi::value_as_int(cell),
                });
            }
        }
        // A malformed final row must leave the previous view intact.
        tracker::receive(&pairs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_proximity_reveal_or_beyond_range_polling() {
        let ahead = || Components([0.0, 0.0, 1.0]);
        assert!(in_cone(Components([0., 0., 34.]), ahead));
        assert!(!in_cone(Components([0., 0., -0.125]), ahead));
        assert!(!in_cone(Components([0., 0., 34.01]), || panic!(
            "outside range"
        )));
        assert!(!in_cone(Components([0.; 3]), || panic!("coincident")));
    }

    #[test]
    fn integers_grouped_by_viewer_match_lobby_wire_format() {
        assert_eq!(packet(&[]), "{\"action\":\"player_sight\",\"rows\":[]}\n");
        let pairs = [
            Pair {
                viewer: 0,
                target: 12,
            },
            Pair {
                viewer: 0,
                target: 32,
            },
            Pair {
                viewer: 7,
                target: 11,
            },
        ];
        assert_eq!(
            packet(&pairs),
            "{\"action\":\"player_sight\",\"rows\":[[0,12,32],[7,11]]}\n"
        );
    }
}
