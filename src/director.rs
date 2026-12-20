//! CTF assignments depend on the current roster and known threats. No
//! discretionary calls into a live player camera or machine-local nav data.
use crate::{bot::seen, model::*, modes};
pub struct Order {
    pub goal: Option<V>,
    pub engage: i32,
    pub leash: Option<(V, i32)>,
}
pub fn orders(s: &State, id: Id) -> Order {
    let a = &s.actors[&id];
    let g = &s.game;
    let team = a.team;
    let generic = modes::objective(s, id);
    let mut o = Order {
        goal: generic,
        engage: if generic.is_some() { 10 * M } else { 35 * M },
        leash: None,
    };
    if s.mode != modes::Mode::Ctf {
        return o;
    }
    let Some(&base) = g.bases.get(&team) else {
        return o;
    };
    let team_members = || s.actors.iter().filter(|(_, b)| b.alive() && b.team == team);
    let mut bots: Vec<_> = team_members()
        .filter(|(_, b)| b.bot)
        .map(|(&k, _)| k)
        .collect();
    bots.sort_by_key(|&k| (rng(s.seed, g.round as u64, k, 713), k));
    let Some(rank) = bots.iter().position(|&k| k == id) else {
        return o;
    };
    let Some(own) = g.flags.get(&team) else {
        return o;
    };
    let escort = g
        .flags
        .iter()
        .filter(|(t, _)| **t != team)
        .filter_map(|(_, f)| f.carrier)
        .filter_map(|j| {
            s.actors
                .get(&j)
                .filter(|b| b.team == team && b.alive())
                .map(|b| (j, b.pos))
        })
        .min_by_key(|(_, p)| (*p - a.pos).len());
    if escort.is_some_and(|(j, _)| j == id) {
        o.goal = Some(base);
        o.engage = 2 * M;
        return o;
    }
    let spotted = |j: Id| seen(s, id, j) || s.memory.contains_key(&(id, j));
    let raiders = s
        .actors
        .iter()
        .filter(|&(&j, b)| {
            b.alive() && b.team != team && spotted(j) && (b.pos - base).len() < 9 * M
        })
        .count();
    let count = bots.len();
    let mut defense = if count < 2 { 0 } else { (count / 3).max(1) };
    if raiders > 1 {
        defense = (defense + 1).min(count.saturating_sub(1))
    }
    let mut sentry = usize::from(count >= 5);
    if let Some(thief) = own.carrier.and_then(|j| s.actors.get(&j).map(|b| (j, b))) {
        let (j, b) = thief;
        let visible = spotted(j);
        let allies = s
            .actors
            .iter()
            .filter(|&(&k, h)| {
                h.alive()
                    && k != j
                    && h.team == b.team
                    && spotted(k)
                    && (h.pos - b.pos).len() < 6 * M
            })
            .count();
        defense = (count.div_ceil(2) + allies.min(2)).min(count);
        if allies > 0 {
            sentry = 0
        }
        if (sentry..defense).contains(&rank) {
            o.goal = if visible {
                Some(b.pos)
            } else {
                g.bases.get(&b.team).copied()
            };
            o.engage = 3 * M;
            return o;
        }
    } else if own.dropped {
        defense = defense.max(1);
        if rank < defense {
            o.goal = Some(own.pos);
            o.engage = 2 * M;
            return o;
        }
    }
    if rank < defense || !modes::can_capture(s, team) {
        let distance = if rank < sentry { 3 * M } else { 10 * M };
        let shift = [(1, 0), (0, 1), (-1, 0), (0, -1)][((s.tick / 300 + rank as u64) % 4) as usize];
        let mut patrol = base + V::new(shift.0 * distance / 2, 0, shift.1 * distance / 2);
        if let Some(y) = s
            .arena
            .floor(patrol)
            .filter(|&y| y.abs_diff(base.y) < M as u32)
        {
            patrol.y = y
        } else {
            patrol = base;
        }
        o.goal = Some(patrol);
        o.leash = Some((base, distance));
        o.engage = distance;
        return o;
    }
    let attacker = rank - defense;
    let squad = attacker / 3;
    let leader = bots[defense + squad * 3];
    let other: Vec<_> = g.flags.iter().filter(|(t, _)| **t != team).collect();
    if other.is_empty() {
        return o;
    }
    let target = other[(rng(s.seed, g.round as u64, team as u32, 820 + squad as u32)
        % other.len() as u64) as usize]
        .1;
    o.engage = 5 * M;
    if let Some((_, pos)) = escort
        && squad == 0
    {
        o.goal = Some(pos);
    } else if id != leader && (s.actors[&leader].pos - a.pos).len() > 5 * M {
        o.goal = Some(s.actors[&leader].pos);
    } else {
        o.goal = Some(target.pos);
        if id == leader && (target.pos - a.pos).len() < 7 * M {
            o.engage = 2 * M
        }
    }
    o
}
