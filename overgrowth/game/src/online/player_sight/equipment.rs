//! Persistent per-character PvP equipment and damage history.
//! Do not hold a state lock or a reference to a scene element while
//! applying recovery to a script. Script calls can change the roster.
use super::*;
use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Loadout {
    pub assigned: [i32; 4],
    pub issued: [i32; 4],
    pub replace_at: [f32; 4],
    pub offhand_blocked: bool,
}
impl Default for Loadout {
    fn default() -> Self {
        Self {
            assigned: [0; 4],
            issued: [-1; 4],
            replace_at: [0.0; 4],
            offhand_blocked: false,
        }
    }
}

#[derive(Default, Debug, PartialEq)]
pub(super) struct State {
    pub loadouts: BTreeMap<i32, Loadout>,
    pub health: BTreeMap<i32, [f32; 2]>,
    pub next_equipment: f32,
}
static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
pub(super) fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

impl State {
    fn due(&mut self, now: f32) -> bool {
        if now < self.next_equipment {
            return false;
        }
        self.next_equipment = now + 0.1;
        true
    }

    pub(super) fn forget(&mut self, actor: i32) {
        self.loadouts.remove(&actor);
        self.health.remove(&actor);
    }

    fn damage(&mut self, actor: i32, health: [f32; 2]) -> f32 {
        let now = health.map(|h| h.max(0.0));
        let prior = self.health.insert(actor, now).unwrap_or_default();
        (prior[0] - now[0]).max(0.0) + (prior[1] - now[1]).max(0.0)
    }
}

pub(super) unsafe fn update(graph: Ptr) {
    unsafe {
        let now = scene::now();
        if graph.is_null()
            || graph
                .add(SCENE_GRAPH_MAP_EDITOR)
                .cast::<Ptr>()
                .read()
                .is_null()
            || !ffi::pv_p_rules_active()
            || !ffi::match_score_competitive_round_live()
        {
            let mut data = state();
            data.loadouts.clear();
            data.health.clear();
            return;
        }
        if !state().due(now) {
            return;
        }
        let world = scene::Scene::current();
        let mut drain = BTreeMap::<i32, Vec<(u32, f32)>>::new();
        let snapshot = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let owner = snapshot.create(|dst| {
            ffi::online_get_player_states(dst, ffi::online_instance());
        });
        let seats = view::elements::<72>(owner);
        for index in 0..seats.len() {
            let seat = seats.get(index);
            let id = seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>().read();
            let player = seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>().read();
            let actor = scene::actor(id);
            if actor.is_null()
                || seat.add(PLAYER_STATE_CONNECTED).read() == 0
                || !ffi::unique_ptr_as_bool(actor.add(MOVEMENT_OBJECT_AS_CONTEXT))
                || !ffi::movement_object_network_vitals_supported(actor)
            {
                continue;
            }

            // Count the final hit even when it removes the seat. Clamp at
            // zero independently for each pool, ignoring overkill and heals.
            let health = [c"temp_health", c"blood_health"].map(|name| {
                scene::named(name, |k| ffi::movement_object_as_get_float_var(actor, k))
            });
            let lost = state().damage(id, health);
            if lost > 0.0 {
                let source = scene::named(c"attacked_by_id", |k| {
                    ffi::movement_object_as_get_int_var(actor, k)
                });
                let attacker = scene::actor(source);
                if source != id
                    && scene::alive(attacker)
                    && !ffi::movement_object_as_on_same_team(actor, attacker)
                {
                    let amount = lost * 0.01 * world.rule(source, c"vampirism") as f32;
                    drain.entry(source).or_default().push((player, amount));
                }
            }
            if !ffi::match_score_competitive_seat_alive(player as i32) {
                state().forget(id);
                continue;
            }
            // Apply any script-driven changes outside the table. If a script
            // removed the actor, leave its old assignment retired.
            let mut loadout = *state().loadouts.entry(id).or_default();
            gear::update(graph, actor, now, &mut loadout);
            if let Some(current) = state().loadouts.get_mut(&id) {
                *current = loadout;
            }
        }
        for (source, mut shares) in drain {
            let amount = sum_shares(&mut shares);
            heal(source, amount);
        }
    }
}

fn sum_shares(shares: &mut [(u32, f32)]) -> f32 {
    // Keep additions in stable seat order across a peer handoff, even if
    // the transport originally enumerated seats in a different order.
    shares.sort_by_key(|(seat, _)| *seat);
    shares.iter().fold(0.0, |sum, (_, value)| sum + value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resistances_healing_and_overkill_do_not_add_credit() {
        let mut s = State::default();
        assert_eq!(s.damage(1, [0.5, 0.25]), 0.0);
        assert_eq!(s.damage(1, [0.25, 0.5]), 0.25);
        assert_eq!(s.damage(1, [-5.0, 0.125]), 0.625);
        assert_eq!(s.damage(1, [-7.0, 0.125]), 0.0);
        s.forget(1);
        assert_eq!(s.damage(1, [1.0, 0.0]), 0.0);
    }

    #[test]
    fn simultaneous_drain_uses_one_stable_reduction() {
        let mut shares = [(7, 1.0), (5, f32::EPSILON * 0.5), (2, f32::EPSILON * 0.5)];
        let mut other = shares;
        other.reverse();
        assert_eq!(sum_shares(&mut shares), sum_shares(&mut other));
        assert_eq!(sum_shares(&mut shares), 1.0 + f32::EPSILON);
    }
}
