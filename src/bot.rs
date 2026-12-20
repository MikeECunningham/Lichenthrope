//! Bots only read the previous tick. Seen timestamps and reaction delays are
//! causal data. Commands are regenerated during seeks and rollback.
use crate::{model::*, modes, physics::EYE};
use std::collections::BTreeMap;
pub type Sight = BTreeMap<(Id, Id), u16>;
pub fn observe(s: &State, id: Id) -> Sight {
    let mut out = Sight::new();
    let a = &s.actors[&id];
    let stats = crate::traits::resolve(s, id);
    if !a.alive()
        || sleeping(s, a)
        || crate::campaign::passive(s, id)
        || crate::campaign::training::dummy(s, id)
    {
        return out;
    }
    for (&j, b) in &s.actors {
        if !b.alive() || !modes::hostile(s, id, j) {
            continue;
        }
        let delta = b.pos - a.pos;
        if !stats.see_all
            && (delta.len()
                > crate::shop::stealth(
                    s,
                    j,
                    (if b.action == Action::Crouch {
                        20 * M
                    } else {
                        42 * M
                    }) * stats.sight
                        / 100,
                )
                || a.facing.dot(delta) < 0)
        {
            continue;
        }
        if stats.see_all || s.arena.sight(a.pos + EYE, b.pos + EYE) {
            let n = s
                .memory
                .get(&(id, j))
                .copied()
                .unwrap_or_default()
                .saturating_add(1);
            out.insert((id, j), n);
        }
    }
    out
}
fn adjusted(ticks: u16, percent: u16) -> u64 {
    if percent == u16::MAX {
        u64::MAX
    } else {
        (u64::from(ticks) * u64::from(percent)).div_ceil(100)
    }
}
pub fn seen(s: &State, id: Id, target: Id) -> bool {
    {
        let t = crate::traits::resolve(s, id);
        t.see_all
            || s.last_seen.get(&(id, target)).is_some_and(|&at| {
                s.tick.saturating_sub(at)
                    <= adjusted(
                        t.forget,
                        crate::traits::resolve(s, target).appearance.forget_mult,
                    )
            })
    }
}
pub fn publish(s: &mut State, memory: Sight, sense: &BTreeMap<Id, crate::traits::Resolved>) {
    s.last_seen.retain(|&(a, b), t| {
        s.actors.get(&a).is_some_and(Actor::alive)
            && s.actors.get(&b).is_some_and(Actor::alive)
            && s.tick.saturating_sub(*t)
                <= adjusted(sense[&a].forget, sense[&b].appearance.forget_mult)
    });
    for (&(id, j), &n) in &memory {
        if u64::from(n)
            < adjusted(
                sense[&id].recognition,
                sense[&j].appearance.recognition_mult,
            )
            && !sense[&id].see_all
        {
            continue;
        }
        for (&k, a) in &s.actors {
            if a.alive()
                && (k == id
                    || !a.local_senses
                        && !s.actors[&id].local_senses
                        && sense[&id].team_sight
                        && a.team == s.actors[&id].team)
            {
                s.last_seen.insert((k, j), s.tick);
            }
        }
    }
    s.memory = memory;
}
// Authoring points are world-space markers, often just above the walkable floor.
// Keep both the marker and the wait timer in the causal snapshot so that
// rewinding through an intersection cannot reroll its outgoing edge.
fn patrol_step(s: &State, id: Id, mut p: Patrol) -> (Patrol, Option<V>) {
    let a = &s.actors[&id];
    let Some(node) = s.arena.paths.get(&p.point) else {
        return (p, None);
    };
    if (a.pos - node.pos).flat().len() >= M || a.pos.y.abs_diff(node.pos.y) > (3 * M) as u32 {
        p.waiting = None;
        return (p, Some(node.pos));
    }
    let left = p.waiting.unwrap_or(node.wait);
    if left > 0 {
        p.waiting = Some(left - 1);
        return (p, None);
    }
    let next = node
        .links
        .iter()
        .copied()
        .filter(|&k| k != p.point && s.arena.paths.contains_key(&k))
        .min_by_key(|&k| (Some(k) == p.previous, rng(s.seed, s.tick, id, k), k));
    let Some(k) = next else {
        p.waiting = Some(0);
        return (p, None);
    };
    p.previous = Some(p.point);
    p.point = k;
    p.waiting = None;
    (p, Some(s.arena.paths[&k].pos))
}
fn sleeping(s: &State, a: &Actor) -> bool {
    a.patrol.is_some_and(|p| {
        p.waiting.is_some()
            && s.arena
                .paths
                .get(&p.point)
                .is_some_and(|n| matches!(n.pose, PatrolPose::Sleep | PatrolPose::Wounded))
    })
}
fn responding(s: &State, id: Id) -> bool {
    // Guard escorts follow a player without initiating combat merely
    // because a player has shared sight of a distant opponent.
    let a = &s.actors[&id];
    s.actors.iter().any(|(&k, ally)| {
        ally.team == a.team
            && ally.alive()
            && (ally.held_by.is_some()
                || s.strikes.contains_key(&k)
                || s.wounds.get(&k).is_some_and(|w| {
                    w.iter()
                        .any(|h| s.tick.saturating_sub(h.at) < 5 * Tick::from(HZ))
                })
                || s.strikes.keys().any(|&j| {
                    modes::hostile(s, k, j) && (s.actors[&j].pos - ally.pos).len() < 4 * M
                }))
    })
}
pub fn decide(
    s: &State,
    nav: &crate::nav::Surface,
    id: Id,
) -> (Input, Option<Route>, Option<Patrol>) {
    if crate::campaign::passive(s, id) || crate::campaign::training::dummy(s, id) {
        return (Input::default(), None, None);
    }
    let a = &s.actors[&id];
    let stats = crate::traits::resolve(s, id);
    if !a.alive() || a.held_by.is_some() || a.stunned > 0 {
        return (Input::default(), None, None);
    }
    let random = |stream| rng(s.seed, s.tick / 24, id, stream);
    let mut mission = crate::director::orders(s, id);
    let raider = s.game.fronts.values().any(|f| f.enemy == a.team);
    if a.local_senses && !raider {
        mission.goal = None;
        mission.leash = None;
        mission.engage = 35 * M;
    }
    let training = crate::mods::scaling::training(s, id) + u64::from(crate::shop::training(s, id));
    let drives = crate::mods::scaling::adapter(s, "crxhvrd-overhaul");
    let pressure = if crate::mods::scaling::adapter(s, "com-dynamicai") {
        (i64::from(a.kills) - i64::from(a.deaths)).clamp(-2, 2) as i32 + 1
            - i32::from(2 * a.hp < a.max_hp)
    } else {
        0
    };
    mission.engage = mission.engage.saturating_add(pressure * 2 * M);
    let objective = mission.goal;
    let story = s.mode == modes::Mode::Campaign && s.game.campaign.is_some();
    let escort = story && a.team == 1 && a.patrol.is_none();
    let guarding = escort && !responding(s, id);
    let target = s
        .actors
        .iter()
        .filter(|&(&j, b)| !guarding && b.alive() && modes::hostile(s, id, j))
        .filter_map(|(&j, b)| {
            let d = (b.pos - a.pos).len();
            let loud = s.strikes.contains_key(&j)
                || matches!(b.action, Action::Throw | Action::Jump | Action::Dodge);
            let moving = b.vel.flat().len() > M / HZ as i32;
            let audible = if story && !loud && (!moving || b.action == Action::Crouch) {
                0
            } else if b.action == Action::Crouch || sleeping(s, a) && !loud {
                2 * M
            } else {
                7 * M
            };
            let known = seen(s, id, j)
                || s.memory.contains_key(&(id, j))
                || d < crate::shop::stealth(s, j, audible * stats.hearing / 100)
                || s.wounds.get(&id).is_some_and(|w| {
                    w.iter()
                        .any(|h| h.source == j && s.tick.saturating_sub(h.at) < Tick::from(HZ) * 3)
                });
            if !known
                || d > mission.engage
                || mission
                    .leash
                    .is_some_and(|(base, r)| (b.pos - base).len() > r)
            {
                return None;
            }
            let support = if a.local_senses {
                0
            } else {
                s.actors
                    .values()
                    .filter(|x| x.team == a.team && x.alive() && (x.pos - b.pos).len() < 5 * M)
                    .count()
                    .min(3)
            };
            Some((d - support as i32 * M, rng(s.seed, s.tick / 120, j, id), j))
        })
        .min()
        .map(|(_, _, j)| j);
    let mut action = Action::Idle;
    let mut aim = None;
    let mut goal = objective;
    if let Some(j) = target {
        let b = &s.actors[&j];
        let delta = b.pos - a.pos;
        let d = delta.len();
        aim = Some(delta);
        goal = Some(b.pos);
        let reach = match a.gear {
            Gear::Dagger => M * 3 / 2,
            Gear::Sword => M * 21 / 10,
            Gear::Staff | Gear::Spear => M * 23 / 10,
            _ => M * 17 / 10,
        };
        if d < reach && s.arena.sight(a.pos + EYE, b.pos + EYE) {
            if d < reach - M / 4 {
                goal = None
            }
            if s.rules.grabs
                && stats.can_choke
                && crate::traits::resolve(s, j).chokeable != 0
                && d < M * 3 / 2
                && !seen(s, j, id)
                && b.facing.dot(delta) > 0
                && a.cooldown == 0
            {
                action = Action::Grab
            } else if s.strikes.contains_key(&j)
                && ((random(4) % 10) as i32) < (6 + training as i32 - pressure).clamp(2, 9)
                && a.cooldown == 0
            {
                action = Action::Guard
            } else if ((random(5) % 12) as i32) < (10 + pressure + training as i32).clamp(5, 12) {
                action = Action::Strike
            }
        } else if d > 6 * M
            && d < 12 * M * stats.throw_distance / 100
            && a.gear == Gear::Dagger
            && random(6) % 24 < 1 + training + u64::from(drives) * 2
        {
            action = Action::Throw
        }
    }
    if a.gear == Gear::Empty && a.reserve != [Gear::Empty; 3] && a.cooldown == 0 {
        action = Action::Swap
    }
    // A tempting pickup should never pin a squad in place. Probe potential
    // detours on staggered ticks and keep following a valid route between
    // probes. A failed job falls straight through to the original assignment.
    let mut pickup_path = None;
    let mut patrol = a.patrol;
    let mut walking = false;
    if let Some(mut p) = patrol {
        if target.is_none() {
            (p, goal) = patrol_step(s, id, p);
            walking = true;
        } else {
            p.waiting = None;
        }
        patrol = Some(p);
    } else if escort && target.is_none() {
        goal = s
            .actors
            .iter()
            .filter(|(_, b)| b.alive() && !b.bot && b.team == a.team)
            .min_by_key(|&(&k, b)| ((a.pos - b.pos).len(), k))
            .map(|(_, b)| b.pos)
            .filter(|p| (*p - a.pos).len() > 3 * M);
    }
    if stats.pickup
        && !(story && a.team != 1 && target.is_none())
        && !guarding
        && !modes::has_blade(s, id)
        && !s.game.flags.values().any(|f| f.carrier == Some(id))
        && a.race != Race::Wolf
        && a.gear == Gear::Empty
        && a.reserve == [Gear::Empty; 3]
        && action == Action::Idle
    {
        let probe = s.tick == 0 || s.tick % 60 == rng(s.seed, 0, id, 825) % 60;
        let prev = s.routes.get(&id).filter(|r| r.via.is_some());
        let mut nearby = s
            .items
            .iter()
            .enumerate()
            .filter_map(|(idx, &(pos, _))| {
                let dist = (a.pos - pos).len();
                let near = dist < 3 * M / 2;
                if dist >= (if target.is_some() { 3 * M } else { 13 * M })
                    || (!probe && !near && !prev.is_some_and(|r| r.goal == pos))
                    || a.pos.y.abs_diff(pos.y) > 3 * M as u32
                    || mission
                        .leash
                        .is_some_and(|(base, r)| (pos - base).len() > r)
                    || !s.arena.sight(a.pos + EYE, pos + V::new(0, M / 4, 0))
                {
                    return None;
                }
                Some((dist, idx, pos))
            })
            .collect::<Vec<_>>();
        nearby.sort_by_key(|&(d, idx, _)| (d, idx));
        for (dist, idx, p) in nearby.into_iter().take(3) {
            // Resolve friendly bot competition without interfering with a
            // human's interaction or the simultaneous pickup rule.
            let bid = |d, j| (d, rng(s.seed, 0, j, idx as u32), j);
            if s.actors.iter().any(|(&j, b)| {
                j != id
                    && b.bot
                    && b.alive()
                    && b.team == a.team
                    && b.race != Race::Wolf
                    && b.slots() == [Gear::Empty; 4]
                    && (s
                        .routes
                        .get(&j)
                        .is_some_and(|r| r.goal == p && r.via.is_some())
                        || (b.pos - p).len() < 3 * M / 2)
                    && bid((b.pos - p).len(), j) < bid(dist, id)
            }) {
                continue;
            }
            if dist < 3 * M / 2 {
                action = Action::Interact;
                goal = None;
                break;
            }
            let path = nav.route(s, id, p);
            if path.via.is_some() {
                pickup_path = Some(path);
                goal = Some(p);
                break;
            }
        }
    }
    if target.is_none()
        && action != Action::Interact
        && goal.is_none()
        && !a.local_senses
        && !matches!(s.mode, modes::Mode::Campaign | modes::Mode::Sandbox)
    {
        goal = s
            .arena
            .goals
            .get((rng(s.seed, s.tick / 600, id, 1) % s.arena.goals.len().max(1) as u64) as usize)
            .copied()
    }
    let mut route = pickup_path.or_else(|| {
        goal.filter(|p| (*p - a.pos).len() > M / 3)
            .map(|g| nav.route(s, id, g))
    });
    let mut v = route
        .and_then(|r| r.via)
        .map_or(V::ZERO, |p| (p - a.pos).flat().unit());
    let launch = route.is_some_and(|r| r.jump) && a.grounded;
    if action == Action::Idle
        && (launch
            || !a.grounded && a.jump_held && (a.vel.y > 0 || goal.is_some_and(|p| p.y > a.pos.y)))
    {
        action = Action::Jump
    }
    if let Some(grip) = a.parkour.grip {
        action = Action::Jump;
        v = grip.normal.scale(-1, 1)
    }
    let dir = aim.unwrap_or(v).flat().unit().scale(127, M);
    let mut mv = v.scale(
        if walking && action == Action::Idle {
            36
        } else {
            127
        },
        M,
    );
    if a.race == Race::Rabbit
        && a.parkour.grip.is_none()
        && let Some(r) = route.as_mut().filter(|r| r.jump)
        && let Some(dest) = r.via
    {
        // A jump must start on a button edge. Never run over a lip during
        // an attack cooldown. Once launched, don't accelerate past the pad.
        mv = V::ZERO;
        if a.grounded {
            if a.cooldown == 0 && !a.jump_held && action == Action::Jump {
                if let Some(stick) = crate::physics::leap_input(s, id, stats, dest) {
                    mv = stick;
                } else {
                    r.via = None;
                    r.jump = false;
                    r.expires = s.tick + Tick::from(HZ) / 2;
                    action = Action::Idle;
                }
            } else if action == Action::Jump {
                action = Action::Idle;
            }
        } else if a.jump_held {
            action = Action::Jump;
        }
    }
    (
        Input {
            x: mv.x as i8,
            z: mv.z as i8,
            aim_x: dir.x as i8,
            aim_z: dir.z as i8,
            action,
        },
        route,
        patrol,
    )
}

pub(crate) fn initial_patrol(arena: &Arena, local_id: u32) -> Option<Patrol> {
    Some(Patrol {
        point: *arena.patrol_starts.get(&local_id)?,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_escorts_wait_for_combat_even_with_shared_vision() {
        let mut s = State::new(modes::Mode::Campaign, 7, Arena::training());
        s.game.campaign = Some(Default::default());
        s.actors
            .insert(2, Actor::new(1, true, V::ZERO, Race::Rabbit));
        s.actors.get_mut(&1).unwrap().pos = V::new(0, 0, 2 * M);
        s.actors.get_mut(&3).unwrap().pos = V::new(0, 0, -M);
        s.last_seen.insert((2, 3), s.tick);
        let grid = crate::nav::Surface::from_map(&s.arena);
        assert_eq!(decide(&s, &grid, 2).0, Input::default());
        s.wounds.insert(
            1,
            vec![Wound {
                source: 3,
                at: 0,
                damage: 5,
                bleed: false,
            }],
        );
        assert!(responding(&s, 2));
        assert!(decide(&s, &grid, 2).0.aim_z < 0);
    }

    #[test]
    fn sleeping_patrol_ignores_a_quiet_player_but_hears_a_jump() {
        let mut s = State::new(modes::Mode::Campaign, 8, Arena::training());
        s.game.campaign = Some(Default::default());
        s.arena.paths.insert(
            77,
            PathPoint {
                pose: PatrolPose::Sleep,
                ..Default::default()
            },
        );
        s.actors.get_mut(&1).unwrap().pos = V::new(0, 0, 4 * M);
        let a = s.actors.get_mut(&3).unwrap();
        a.pos = V::ZERO;
        a.patrol = Some(Patrol {
            point: 77,
            waiting: Some(0),
            previous: None,
        });
        let grid = crate::nav::Surface::from_map(&s.arena);
        assert!(observe(&s, 3).is_empty());
        assert_eq!(decide(&s, &grid, 3).0, Input::default());
        s.actors.get_mut(&1).unwrap().action = Action::Jump;
        let response = decide(&s, &grid, 3);
        assert!(response.0.aim_z > 0);
        assert_eq!(response.2.unwrap().waiting, None);
    }

    #[test]
    fn path_point_wait_and_branch_survive_a_seek() {
        let mut s = State::new(modes::Mode::Sandbox, 77, Arena::training());
        s.items.clear();
        s.actors.get_mut(&1).unwrap().pos = V::new(0, 0, -18 * M);
        let mut guard = Actor::new(1, true, V::ZERO, Race::Rabbit);
        for (node, x, links) in [(1, -5, vec![2]), (2, 0, vec![1, 3]), (3, 5, vec![2])] {
            s.arena.paths.insert(
                node,
                PathPoint {
                    pos: V::new(x * M, 0, 0),
                    links,
                    wait: 250,
                    ..Default::default()
                },
            );
        }
        guard.patrol = Some(Patrol {
            point: 2,
            previous: Some(1),
            waiting: None,
        });
        s.actors.insert(2, guard);
        let mut t = crate::Timeline::new(s);
        for _ in 0..250 {
            t.step(Commands::new());
        }
        assert_eq!(t.state().actors[&2].pos, V::ZERO);
        assert_eq!(t.state().actors[&2].patrol.unwrap().waiting, Some(0));
        for _ in 0..100 {
            t.step(Commands::new());
        }
        let a = &t.state().actors[&2];
        assert_eq!(a.patrol.unwrap().point, 3);
        assert!(
            (M..3 * M).contains(&a.pos.x),
            "unexpected walk speed {:?}",
            a.pos
        );
        let hash = t.state().hash();
        t.seek(246).unwrap();
        t.seek(350).unwrap();
        assert_eq!(t.state().hash(), hash);
        assert_eq!(t.record().verify(false).unwrap(), hash);
    }
}
