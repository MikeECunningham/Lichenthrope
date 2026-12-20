use crate::{
    bot,
    model::*,
    modes, mods,
    physics::{EYE, facing},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Effects {
    pub anim: BTreeMap<Id, (String, u16)>,
    pub pressure: BTreeMap<Id, i32>,
    pub hits: Vec<Hit>,
    pub grabs: Vec<(Id, Id)>,
    pub pickups: Vec<(usize, Id)>,
    pub missiles: Vec<Projectile>,
    pub drops: Vec<(V, Gear, u32)>,
    pub windup: BTreeMap<Id, Strike>,
}
pub struct Hit {
    pub reaction: crate::ragdoll::Reaction,
    pub to: Id,
    pub by: Option<Id>,
    pub value: i32,
    pub flesh: bool,
    pub push: V,
}
fn target(s: &State, id: Id, dir: V, r: i32) -> Option<Id> {
    let a = &s.actors[&id];
    s.actors
        .iter()
        .filter_map(|(&j, b)| {
            let d = b.pos - a.pos;
            if j == id
                || !b.alive()
                || (!s.rules.friendly_fire && !modes::hostile(s, id, j))
                || d.len() > r
                || dir.dot(d) < (d.flat().len() as i64 * M as i64) / 3
                || !s.arena.sight(a.pos + EYE, b.pos + EYE)
            {
                return None;
            }
            Some((d.len(), rng(s.seed, s.tick, j, id), j))
        })
        .min()
        .map(|p| p.2)
}
fn strength(s: &State, id: Id, power: i32) -> i32 {
    let base = match s.actors[&id].race {
        Race::Mouse => 75,
        Race::Cat => 110,
        Race::Dog => 130,
        Race::Wolf => 150,
        _ => 100,
    };
    power * base / 100 * s.rules.damage / 100 * crate::traits::resolve(s, id).damage / 100
        * mods::power(s, id)
        / 100
}
fn choose_attack(s: &State, id: Id, gear: Gear, dir: V) -> Option<&Attack> {
    let a = &s.actors[&id];
    let stationary = a.vel.flat().len() < M / 14;
    let step = dir.dot(a.vel) > M as i64 * 70;
    let close = target(s, id, dir, 135 * M / 100).is_some();
    let side = dir.x as i64 * a.vel.z as i64 - dir.z as i64 * a.vel.x as i64;
    let name = if !a.grounded {
        "legcannon"
    } else {
        match gear {
            Gear::Empty if close && stationary => "jab",
            Gear::Empty if side.unsigned_abs() > M as u64 * 100 => "spinkick",
            Gear::Empty if !stationary && !step => "lowkick",
            Gear::Empty if a.attack_clip == "frontkick" => "roundhouse",
            Gear::Empty => "frontkick",
            Gear::Dagger if a.attack_clip == "knifeslash" => "knifebackslash",
            Gear::Dagger => "knifeslash",
            Gear::Sword if step => "smallswordthrust",
            Gear::Sword if a.attack_clip == "smallswordslashleft" => "smallswordslashright",
            Gear::Sword => "smallswordslashleft",
            Gear::Staff if close => "staffslashclose",
            Gear::Staff if step => "staffstab",
            Gear::Staff if !stationary => "staffsweep",
            Gear::Staff => "staffslash",
            Gear::Spear if close => "spearslashclose",
            Gear::Spear if step => "spearstab",
            Gear::Spear if !stationary => "spearsweep",
            Gear::Spear => "spearslash",
        }
    };
    s.arena.attacks.iter().find(|m| m.name == name)
}
struct Contact {
    reaction: crate::ragdoll::Reaction,
    target: Id,
    source: Id,
    damage: i32,
    sharp: i32,
    pressure: i32,
    push: V,
    passive: bool,
    active: bool,
}
fn accumulate_contacts(s: &State, mut contacts: Vec<Contact>, e: &mut Effects) {
    // A broken guard lets the whole simultaneous group through. No first hit
    // gets to consume capacity before a second attacker can participate.
    contacts.sort_by_key(|h| h.target);
    for group in contacts.chunk_by(|a, b| a.target == b.target) {
        let to = group[0].target;
        let guard = s.actors[&to].guard;
        let spent = group
            .iter()
            .map(|h| h.pressure)
            .fold(0i32, i32::saturating_add);
        e.pressure.insert(to, spent);
        for h in group {
            let blocked = h.active || h.passive && guard > spent;
            let push = if blocked { h.push.scale(1, 5) } else { h.push };
            for (flesh, raw) in [(false, h.damage), (true, h.sharp)] {
                if raw == 0 {
                    continue;
                }
                let value = if blocked { 0 } else { raw };
                e.hits.push(Hit {
                    reaction: h.reaction,
                    to,
                    by: Some(h.source),
                    value,
                    flesh,
                    push: if flesh && h.damage != 0 {
                        V::ZERO
                    } else {
                        push
                    },
                });
            }
        }
    }
}
pub fn reduce(s: &State, intents: &Commands) -> Effects {
    let mut effects = Effects::default();
    let mut contacts = vec![];
    for (&id, &i) in intents {
        let a = &s.actors[&id];
        if !a.alive() {
            continue;
        }
        if let Some(holder) = a.held_by {
            if s.actors.get(&holder).is_some_and(Actor::alive)
                && a.hold_ticks >= HZ as u16
                && crate::traits::resolve(s, id).assassinate
            {
                effects.hits.push(Hit {
                    reaction: Default::default(),
                    by: Some(holder),
                    to: id,
                    value: strength(s, holder, 10) * crate::traits::resolve(s, holder).choke_damage
                        / 100,
                    flesh: false,
                    push: V::ZERO,
                });
            }
            continue;
        }
        if a.stunned > 0 {
            continue;
        }
        let dir = facing(a, i);
        let stats = crate::traits::resolve(s, id);
        if let Some(strike) = s.strikes.get(&id) {
            if strike.ticks > 1 {
                effects.windup.insert(
                    id,
                    Strike {
                        ticks: strike.ticks - 1,
                        ..strike.clone()
                    },
                );
            } else {
                let (range, raw, flesh) = match strike.gear {
                    _ if strike.aerial => (230, 425, false),
                    Gear::Dagger => (165, 330, true),
                    Gear::Staff => (260, 255, false),
                    Gear::Sword => (230, 405, true),
                    Gear::Spear => (295, 370, true),
                    Gear::Empty => (185, 215, false),
                };
                let data = s.arena.attacks.iter().find(|m| {
                    m.clip == a.attack_clip
                        && m.gear
                            == if strike.aerial {
                                Gear::Empty
                            } else {
                                strike.gear
                            }
                });
                let reach = data.map_or(range, |m| m.reach);
                if let Some(to) = target(s, id, dir, reach * M / 100) {
                    let b = &s.actors[&to];
                    let defense = intents[&to];
                    let block = defense.action == Action::Guard
                        && facing(b, defense).dot(a.pos - b.pos) > 0;
                    if defense.action != Action::Dodge
                        && !(b.action == Action::Dodge && b.cooldown > 32)
                    {
                        if let Some(m) = data {
                            let sample = |[min, max]: [i32; 2], stream| {
                                min + (rng(s.seed, s.tick, id, stream) % (max - min + 1) as u64)
                                    as i32
                            };
                            let front = facing(b, defense).dot(a.pos - b.pos) > 0;
                            let pressure = sample(m.pressure, 701);
                            let damage = strength(s, id, sample(m.blunt, 702));
                            let mut sharp = strength(s, id, sample(m.sharp, 703));
                            if b.race == Race::Dog
                                || b.race == Race::Cat && b.gear != Gear::Empty
                                || a.race == Race::Cat
                            {
                                sharp /= 2;
                                if m.gear != Gear::Sword {
                                    sharp = sharp.min(500)
                                }
                            }
                            let armed = b.gear != Gear::Empty || b.armor > 0 || m.sharp[1] == 0;
                            let guarding =
                                front && b.grounded && b.held_by.is_none() && b.stunned == 0;
                            contacts.push(Contact {
                                reaction: s.arena.rigs.reaction(m),
                                source: id,
                                target: to,
                                damage,
                                sharp,
                                pressure: if block { pressure / 3 } else { pressure },
                                push: dir.scale(m.force as i32 / 140, M),
                                passive: guarding
                                    && armed
                                    && b.race != Race::Mouse
                                    && !strike.aerial
                                    && !s.strikes.contains_key(&to),
                                active: guarding && block && b.guard > 0,
                            });
                            continue;
                        }
                        let value = strength(s, id, raw) / if block { 8 } else { 1 };
                        effects.hits.push(Hit {
                            reaction: Default::default(),
                            by: Some(id),
                            to,
                            value,
                            flesh,
                            push: dir.scale(value.min(550) / 2, M),
                        });
                    }
                }
            }
        }
        match i.action {
            Action::Strike => {
                let gear = if modes::has_blade(s, id) {
                    Gear::Sword
                } else {
                    a.gear
                };
                let ticks = if let Some(m) = choose_attack(s, id, gear, dir) {
                    effects.anim.insert(id, (m.clip.clone(), m.duration));
                    m.impact
                } else if !a.grounded {
                    6
                } else if gear == Gear::Sword {
                    20
                } else {
                    13
                };
                effects.windup.insert(
                    id,
                    Strike {
                        ticks,
                        aerial: !a.grounded,
                        gear,
                    },
                );
            }
            Action::Grab
                if s.rules.grabs
                    && stats.can_choke
                    && !s.actors.values().any(|b| b.held_by == Some(id)) =>
            {
                if let Some(j) = target(s, id, dir, M * 3 / 2) {
                    let b = &s.actors[&j];
                    let rule = crate::traits::resolve(s, j).chokeable;
                    if (rule == 2 || rule == 1 && !bot::seen(s, j, id))
                        && b.held_by.is_none()
                        && b.facing.dot(b.pos - a.pos) > 0
                    {
                        effects.grabs.push((j, id));
                    }
                }
            }
            Action::Throw if a.gear != Gear::Empty => {
                let mut vel = dir.scale(850 * stats.throw_speed / 100, M);
                vel.y = 90;
                effects.missiles.push(Projectile {
                    serial: s.progression.serial(id, 0),
                    owner: id,
                    gear: a.gear,
                    pos: a.pos + EYE,
                    vel,
                    ttl: (240 * stats.throw_distance / 100).max(1) as u16,
                });
            }
            Action::Interact if stats.pickup => {
                if let Some((k, _)) = s
                    .items
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        a.receive(p.1).is_some()
                            && (a.pos - p.0).len() <= M * 2
                            && s.arena.sight(a.pos + EYE, p.0 + V::new(0, M / 4, 0))
                    })
                    .min_by_key(|(_, p)| (a.pos - p.0).len())
                {
                    effects.pickups.push((k, id));
                }
            }
            _ => {}
        }
    }
    accumulate_contacts(s, contacts, &mut effects);
    effects
}
pub fn missiles(s: &State) -> Effects {
    let mut out = Effects::default();
    for p in &s.projectiles {
        let next = p.pos + p.vel;
        if next.y < s.arena.void_y {
            continue;
        }
        let blocked = !s.arena.sight(p.pos, next);
        let victim = s
            .actors
            .iter()
            .filter(|&(&j, a)| {
                j != p.owner
                    && a.alive()
                    && (s.rules.friendly_fire || modes::hostile(s, p.owner, j))
                    && (a.pos - next).flat().len() < M / 2
                    && next.y >= a.pos.y
                    && next.y <= a.pos.y + 2 * M
            })
            .min_by_key(|&(j, a)| {
                (
                    (a.pos - next).flat().len(),
                    rng(s.seed, s.tick, *j, p.owner),
                )
            })
            .map(|(&id, _)| id);
        if blocked || p.ttl <= 1 || victim.is_some() {
            if !blocked && let Some(to) = victim {
                out.hits.push(Hit {
                    reaction: crate::ragdoll::Reaction::projectile(next),
                    to,
                    by: Some(p.owner),
                    value: (p.vel.len() / 2).min(600),
                    flesh: p.gear != Gear::Staff,
                    push: p.vel.scale(1, 5),
                });
            }
            if let Some(y) = s.arena.floor(p.pos) {
                out.drops
                    .push((V::new(p.pos.x, y, p.pos.z), p.gear, p.serial))
            }
        } else {
            out.missiles.push(Projectile {
                pos: next,
                vel: p.vel - V::new(0, 6, 0),
                ttl: p.ttl - 1,
                ..p.clone()
            });
        }
    }
    out
}
pub fn resolve(
    s: &mut State,
    mut e: Effects,
    mut f: Effects,
    scales: &BTreeMap<Id, crate::traits::Resolved>,
) -> Vec<Death> {
    let mut causes = BTreeMap::new();
    if !s.game.options.versus.scoring.is_empty() {
        use modes::Points;
        for hit in &e.hits {
            if hit.value <= 0 {
                continue;
            }
            let kind = match hit.by {
                None => Points::Fall,
                Some(k) if s.actors[&hit.to].held_by == Some(k) => Points::Choke,
                Some(k)
                    if s.strikes
                        .get(&k)
                        .is_some_and(|a| !a.aerial && a.gear != Gear::Empty) =>
                {
                    Points::Weapon
                }
                _ => Points::Unarmed,
            };
            causes.insert((hit.to, hit.by), kind);
        }
        for hit in &f.hits {
            causes.insert((hit.to, hit.by), Points::Throw);
        }
    }
    e.hits.append(&mut f.hits);
    e.missiles.append(&mut f.missiles);
    s.projectiles = e.missiles;
    s.strikes = e.windup;
    for (target, amount) in e.pressure {
        let a = s.actors.get_mut(&target).unwrap();
        a.guard = a.guard.saturating_sub(amount).max(0);
    }
    let mut deaths = Vec::new();
    // Resolve exclusive claims as sets. Mutual or multiply claimed holds all fail.
    let mut busy = BTreeMap::<Id, u32>::new();
    for &(target, owner) in &e.grabs {
        *busy.entry(target).or_default() += 1;
        *busy.entry(owner).or_default() += 1
    }
    for (target, owner) in e.grabs {
        if busy[&target] == 1 && busy[&owner] == 1 {
            let a = s.actors.get_mut(&target).unwrap();
            a.held_by = Some(owner);
            a.hold_ticks = 0;
        }
    }
    let mut claims = BTreeMap::<usize, Option<Id>>::new();
    for (k, id) in e.pickups {
        claims
            .entry(k)
            .and_modify(|v| *v = None)
            .or_insert(Some(id));
    }
    for (k, owner) in claims.into_iter().rev() {
        if let Some(id) = owner {
            let a = s.actors.get_mut(&id).unwrap();
            if let Some((slots, old)) = a.receive(s.items[k].1) {
                let displaced = s.progression.collect(id, a, k, s.items[k].1);
                s.items.remove(k);
                a.set_slots(slots);
                if let Some(gear) = old {
                    e.drops.push((a.pos, gear, displaced))
                }
            }
        }
    }
    for (p, g, n) in e.drops.into_iter().chain(f.drops) {
        if n > 0 {
            s.progression.floor.insert(s.items.len(), n);
        }
        s.items.push((p, g))
    }
    let mut xp = vec![];
    // Hits add independently. Credit uses latest hostile source and a separate
    // deterministic lottery among simultaneous sources, never a worker's order.
    e.hits
        .sort_by_key(|h| (h.to, h.by, h.flesh, h.value, h.push.x, h.push.y, h.push.z));

    let mut drain = BTreeMap::<Id, [i32; 2]>::new();
    for group in e.hits.chunk_by_mut(|a, b| a.to == b.to) {
        let id = group[0].to;
        let recovery = if crate::mods::scaling::adapter(s, "seans-smarter-deaths") {
            (rng(s.seed, s.tick, id, 730) % 60 + 30)
                .saturating_sub(crate::mods::scaling::training(s, id) * 6) as u16
        } else {
            0
        };
        let a = s.actors.get_mut(&id).unwrap();
        let mut impulse = V::ZERO;
        let mut damage = [0i64; 2];
        for h in &mut *group {
            let amount = if h.by.is_none() {
                h.value
            } else {
                h.value * (100 - i32::from(a.armor).min(90)) / 100
            };
            let scale = if h.flesh {
                scales[&id].bleed
            } else {
                scales[&id].bone
            };
            let amount =
                (i64::from(amount) * 100 / i64::from(scale.max(1))).min(i32::MAX as i64) as i32;
            if amount <= 0 {
                h.push = V::ZERO;
                continue;
            }
            if let Some(by) = h.by
                && let Some(attacker) = scales.get(&by)
                && attacker.vampirism > 0
            {
                let d = drain.entry(by).or_default();
                d[h.flesh as usize] += amount.min(10000) * attacker.vampirism / 100
            }
            damage[usize::from(h.flesh)] += amount as i64;
            impulse = impulse + h.push;
            if let Some(source) = h.by {
                s.wounds.entry(id).or_default().push(Wound {
                    source,
                    at: s.tick,
                    damage: amount,
                    bleed: h.flesh,
                })
            }
        }
        if s.rules.progression {
            for h in group {
                let k = usize::from(h.flesh);
                let max = if h.flesh { 1000 } else { a.max_hp.max(1) };
                let left = if h.flesh { a.bleed } else { a.hp };
                let total = damage[k].max(1);
                let scale = if h.flesh {
                    scales[&id].bleed
                } else {
                    scales[&id].bone
                };
                let armor = if h.by.is_none() {
                    100
                } else {
                    100 - i32::from(a.armor).min(90)
                };
                let amount = i64::from(h.value.max(0)) * i64::from(armor) / 100 * 100
                    / i64::from(scale.max(1));
                let fraction =
                    amount * 1000 * total.min(i64::from(left.max(0))) / total / i64::from(max);
                xp.push((id, h.by, fraction.min(1000) as u32));
            }
        }
        a.vel = a.vel + impulse;
        a.hp =
            a.hp.saturating_sub(damage[0].min(i32::MAX as i64) as i32)
                .max(0);
        a.bleed = a
            .bleed
            .saturating_sub(damage[1].min(i32::MAX as i64) as i32)
            .max(0);
        if damage.iter().sum::<i64>() > 90 {
            a.stunned = a.stunned.max(15);
            if a.alive()
                && a.held_by.is_none()
                && (damage[0] >= 400 || impulse.flat().len() >= M / 16)
            {
                a.stunned = crate::ragdoll::KNOCKDOWN + recovery;
            }
            s.strikes.remove(&id);
        }
        if !a.alive() {
            s.progression
                .death(id, a, (a.pos.y > s.arena.void_y).then_some(s.items.len()));
            if a.pos.y > s.arena.void_y {
                a.drop_all(&mut s.items)
            } else {
                a.set_slots([Gear::Empty; 4]);
            }
            a.deaths += 1;
            a.held_by = None;
            s.strikes.remove(&id);
            let pos = a.pos;
            let hits = s.wounds.remove(&id).unwrap_or_default();
            let valid = hits
                .iter()
                .filter(|h| {
                    s.tick.saturating_sub(h.at) <= 10 * HZ as Tick
                        && modes::hostile(s, id, h.source)
                })
                .collect::<Vec<_>>();
            let killer = valid
                .iter()
                .max_by_key(|h| (h.at, rng(s.seed, s.tick, h.source, id)))
                .map(|h| h.source);
            let contributors = valid.iter().map(|h| h.source).collect::<BTreeSet<_>>();
            for j in contributors {
                if let Some(b) = s.actors.get_mut(&j) {
                    if Some(j) == killer {
                        b.kills += 1
                    } else {
                        b.assists += 1
                    }
                }
            }
            let cause = causes
                .get(&(id, killer))
                .or_else(|| causes.get(&(id, None)))
                .copied();
            modes::credit(s, id, killer, &hits, cause);
            deaths.push(Death {
                victim: id,
                killer,
                pos,
            });
        }
    }
    for (id, [hp, blood]) in drain {
        heal(s, id, hp, blood)
    }
    let released = s
        .actors
        .iter()
        .filter_map(|(&id, a)| {
            a.held_by
                .filter(|owner| {
                    s.actors.get(owner).is_none_or(|b| {
                        !b.alive()
                            || b.stunned > 0
                            || b.action != Action::Grab && (a.hold_ticks > 0)
                    })
                })
                .map(|_| id)
        })
        .collect::<Vec<_>>();
    for id in released {
        let a = s.actors.get_mut(&id).unwrap();
        a.held_by = None;
        a.hold_ticks = 0
    }
    crate::ragdoll::impacts(s, &e.hits);
    crate::shop::damage(s, xp, &deaths);
    deaths
}

pub fn heal(s: &mut State, id: Id, bone: i32, bleed: i32) {
    let Some(a) = s.actors.get_mut(&id) else {
        return;
    };
    if !a.alive() {
        return;
    }
    let hp = a.hp.saturating_add(bone.max(0)).min(a.max_hp).max(a.hp);
    let blood = a
        .bleed
        .saturating_add(bleed.max(0))
        .min(if s.game.juggernaut == Some(id) {
            2500
        } else {
            1000
        })
        .max(a.bleed);
    if let Some(w) = s.wounds.get_mut(&id) {
        for (kind, mut left) in [(false, hp - a.hp), (true, blood - a.bleed)] {
            for h in w.iter_mut().filter(|h| h.bleed == kind) {
                let n = left.min(h.damage);
                h.damage -= n;
                left -= n;
            }
        }
        w.retain(|h| h.damage > 0);
    }
    a.hp = hp;
    a.bleed = blood;
}
