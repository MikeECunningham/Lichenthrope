//! Owner-side character health and combat. Derived from aschar.as and
//! combat_credit.as, Wolfire Games LLC, Overgrowth Online and Overdone.
//! SPDX-License-Identifier: Apache-2.0
//!
//! Preserve the script's single-precision operation order. In particular a
//! wound applied before recovery can cause an immediate knockout. Combining
//! those two operations into a net delta would skip the defeat notification.
//! The display proxy's signed wire deltas belong to snapshot.rs.

pub(crate) mod history;
mod injuries;
pub use injuries::Injuries;
pub use history::AttackHistory;
pub(crate) mod script;
const WOLF: i32 = 1;
const DOG: i32 = 2;
const RAT: i32 = 3;
const CAT: i32 = 4;

fn mix(x: f32, y: f32, t: f32) -> f32 {
    x * (1. - t) + y * t
}

pub(crate) extern "C" fn lich_scale_injury(
    amount: f32,
    authored: f32,
    equipped: f32,
    durability: f32,
    trait_factor: f32,
    shield: i32,
) -> f32 {
    if shield > 0 {
        0.
    } else {
        amount * (authored * equipped / durability) / trait_factor.max(0.01)
    }
}

// The score uses the amount the victim could actually lose. Recovery and
// death use the full signed amount, including overkill and negative changes.
#[repr(C)]
#[derive(Debug)]
pub struct Hit {
    pub remaining: f32,
    pub permanent: f32,
    pub credited: f32,
}

pub fn lich_hit(pool: f32, permanent: f32, damage: f32, flesh: bool) -> Hit {
    let remaining = pool - damage;
    let permanent = if !flesh {
        permanent - damage * 0.4
    } else if permanent > remaining {
        permanent - damage * 0.5
    } else {
        permanent
    };
    Hit {
        remaining,
        permanent,
        credited: pool.max(0.).min(damage.max(0.)),
    }
}

#[repr(C)]
struct Recovery {
    block: f32,
    temporary: f32,
    pending: f32,
    bleed: f32,
}
fn lich_recover(
    block: f32,
    temp: f32,
    permanent: f32,
    pending: f32,
    dt: f32,
    tick: f32,
) -> Recovery {
    // AI updates can batch several frames. Bleeding still advances only
    // by time_step, while block and temporary health use the whole batch.
    let bleed = if pending > 0. { tick.min(pending) } else { 0. };
    Recovery {
        block: temp.min(block + 0.3 * dt),
        temporary: permanent.min(temp + 0.05 * dt),
        pending: pending - bleed,
        bleed,
    }
}

#[repr(C)]
struct Bleeding {
    remaining: f32,
    damage: f32,
    health: f32,
    credit: f32,
    flush: bool,
    exhausted: bool,
}
fn lich_bleed(remaining: f32, applied: f32, damage: f32, health: f32, awake: bool) -> Bleeding {
    let taken = damage.min(remaining);
    let lost = taken.min(health);
    let remaining = remaining - taken;
    let health = health - lost;
    let credit = if awake { lost.max(0.) } else { 0. };
    let exhausted = remaining <= 0.00001;
    Bleeding {
        remaining,
        damage: damage - taken,
        health,
        credit,
        flush: exhausted || applied + credit >= 0.1 || health <= 0.,
        exhausted,
    }
}

#[repr(C)]
struct Pools {
    permanent: f32,
    temp: f32,
    blood: f32,
    block: f32,
    pending: f32,
    amount: f32,
}

fn lich_partial_heal(p: &mut Pools, maximum: f32, fraction: f32) {
    for pool in [&mut p.permanent, &mut p.temp, &mut p.blood, &mut p.block] {
        *pool = mix(*pool, 1., fraction);
    }
    p.pending *= 1. - fraction;
    p.amount = mix(p.amount, maximum, fraction);
}

pub(crate) extern "C" fn lich_long_fall(
    speed: f32,
    mult: f32,
    threshold: f32,
    protection: f32,
) -> f32 {
    let severity = (2. * speed * mult / threshold - 1.).clamp(0., 1.);
    mix(1., protection, severity)
}

#[repr(C)]
struct Impact {
    damage: f32,
    shield: i32,
}
struct ImpactEvent {
    impulse: f32,
    mult: f32,
    scale: f32,
    death: bool,
    controlled: bool,
    difficulty: f32,
    shield: i32,
    air: f32,
}

fn impact_damage(event: ImpactEvent) -> Impact {
    let ImpactEvent {
        impulse,
        mult,
        scale,
        death,
        controlled,
        difficulty,
        shield,
        air,
    } = event;
    let mut damage = impulse * 0.005 * mult * scale;
    if death {
        damage *= 4.;
    } else if controlled {
        damage *= mix(0.2, 1., difficulty);
    }
    let shield = if !controlled || difficulty >= 0.5 {
        // The script's unsuffixed 2.0 promotes this expression to double.
        let lost = (f64::from(air) * 2. * f64::from(mult) * f64::from(scale)) as i32;
        shield.saturating_sub(lost).max(0)
    } else {
        shield
    };
    Impact { damage, shield }
}

pub(crate) extern "C" fn lich_landing_injury(
    speed: f32,
    death: bool,
    mult: f32,
    threshold: f32,
    rate: f32,
    protection: f32,
) -> f32 {
    let limit = threshold / mult;
    let shock = if death {
        (2. * speed).max(limit + 0.1)
    } else {
        speed
    };
    if shock > limit || death {
        let scale = if death {
            1.
        } else {
            lich_long_fall(shock, mult, threshold, protection)
        };
        (shock - limit) * rate * mult * scale
    } else {
        -1.
    }
}

#[repr(C)]
struct Damping {
    still: f32,
    amount: f32,
}
fn lich_resting(still: f32, dt: f32, speed: f32, free: bool, water: bool) -> Damping {
    let still = if speed < 0.4 { still + dt } else { 0. };
    let damping = (still * 0.5).min(1.);
    Damping {
        still,
        amount: if free {
            0.
        } else if water {
            mix(damping, 1., 0.99)
        } else {
            damping
        },
    }
}

fn size_penalties(defender: i32, attacker: i32) -> u8 {
    u8::from(attacker == DOG && defender != DOG && defender != WOLF)
        + u8::from(defender == RAT && attacker != RAT)
}

#[repr(C)]
struct GuardHit {
    remaining: f32,
    base: f32,
    force: f32,
}
struct GuardStrike {
    health: f32,
    damage: f32,
    multiplier: f32,
    blunt: f32,
    defender: i32,
    attacker: i32,
    countered: bool,
    leg: bool,
}

fn guard_damage(event: GuardStrike) -> GuardHit {
    let GuardStrike {
        health,
        damage,
        multiplier,
        blunt,
        defender,
        attacker,
        countered,
        leg,
    } = event;
    let base = damage * multiplier.max(1.) * blunt.max(1.);
    let size = size_penalties(defender, attacker);
    let mut remaining = health - base;
    for _ in 0..size + u8::from(countered) {
        remaining -= base * 0.5;
    }
    let floor = if defender == WOLF && attacker != WOLF && !leg {
        0.1
    } else {
        0.
    };
    GuardHit {
        remaining: remaining.max(floor),
        base,
        force: if size > 0 { 2. } else { 1. },
    }
}

#[repr(C)]
#[derive(Default)]
struct Guard {
    block: f32,
    blood: f32,
    difficulty: f32,
    dot: f32,
    sharp: f32,
    scale: f32,
    defender: i32,
    attacker: i32,
    flipping: bool,
    grounded: bool,
    ragdoll: bool,
    controlled: bool,
    startled: bool,
    attacking: bool,
    blockable: bool,
    armed: bool,
    armor: bool,
    trainer: bool,
}
#[repr(C)]
struct Block {
    health: f32,
    animate: bool,
    allowed: bool,
}

impl Guard {
    fn resolve(self, roll: impl FnOnce() -> f32) -> Block {
        let animate =
            !self.flipping && self.grounded && self.block > 0. && self.blood > 0. && !self.ragdoll;
        let difficulty = if self.controlled { self.difficulty } else { 1. };
        let exposed = !self.blockable || (!self.armed && !self.armor);
        // Keep short-circuit order, including the random draw even if
        // animation is impossible or the tutorial later overrides the result.
        let bypass = (self.defender != WOLF || self.attacker == WOLF)
            && ((self.startled && !self.controlled && self.defender != DOG)
                || (self.attacking && exposed && self.defender != DOG && roll() < difficulty)
                || (self.dot > mix(1.1, 0., difficulty) && self.defender != DOG)
                || (self.sharp > 0. && exposed));
        Block {
            health: if self.trainer { 1. } else { self.block },
            animate,
            allowed: animate && (self.trainer || !bypass) && self.scale >= 0.8,
        }
    }
}

pub(crate) extern "C" fn lich_sharp(
    amount: f32,
    defender: i32,
    attacker: i32,
    armed: bool,
    heavy: bool,
) -> f32 {
    if defender == DOG || (defender == CAT && armed) || attacker == CAT {
        let half = amount * 0.5;
        if heavy { half } else { half.min(0.5) }
    } else {
        amount
    }
}

// Keep the outstanding ledger on the character, with no process-global
// object IDs or pointers surviving a level reload.
#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq)]
struct Wound {
    source: i32,
    kind: i32,
    amount: f32,
    when: f32,
    flesh: u8,
    enemy: u8,
}
const _: () =
    assert!(size_of::<Wound>() == 20 && size_of::<Guard>() == 44 && size_of::<Bleeding>() == 20);

fn heal_ledger(rows: &mut [Wound], flesh: bool, mut amount: f32) -> usize {
    let mut keep = 0;
    for i in 0..rows.len() {
        let mut entry = rows[i];
        if amount > 0. && (entry.flesh != 0) == flesh {
            let restored = amount.min(entry.amount);
            amount -= restored;
            entry.amount -= restored;
            if entry.amount <= 0.000001 {
                continue;
            }
        }
        rows[keep] = entry;
        keep += 1;
    }
    keep
}

fn lich_merge_hit(last: &mut Wound, next: Wound) -> bool {
    if last.source != next.source || last.flesh != next.flesh || last.enemy != next.enemy {
        return false;
    }
    *last = Wound {
        amount: last.amount + next.amount,
        ..next
    };
    true
}

#[repr(C)]
#[derive(Debug, PartialEq)]
struct Defeat {
    source: i32,
    kind: i32,
    count: usize,
}
fn defeat(rows: &[Wound], now: f32, current: i32, assists: &mut [i32]) -> Defeat {
    let mut killer = None;
    let mut fallback = None;
    let mut count = 0;
    for hit in rows.iter().rev() {
        if hit.enemy != 0 && hit.source >= 0 {
            if killer.is_none() && now - hit.when <= 10. {
                killer = Some(hit);
            } else if killer.is_none_or(|k| k.source != hit.source)
                && !assists[..count].contains(&hit.source)
            {
                assists[count] = hit.source;
                count += 1;
            }
        } else if fallback.is_none() {
            fallback = Some(hit.source);
        }
    }
    let fall = current == 5 || rows.last().is_some_and(|last| last.kind == 5);
    Defeat {
        source: killer.map_or_else(|| fallback.unwrap_or(-1), |hit| hit.source),
        kind: if fall {
            5
        } else {
            killer.map_or(0, |hit| hit.kind)
        },
        count,
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Combat",
        unmitigated_overkill_only_awards_remaining_health,
        blood_damage_crossing_permanent_threshold,
        batched_ai_frames_do_not_accelerate_bleeding,
        fall_protection_ramps_and_death_volumes_bypass_it,
        passive_guard_does_not_consume_unneeded_random_draws,
        guard_damage_stacks_each_size_penalty,
        heals_consume_only_matching_wounds_oldest_first,
        last_recent_enemy_beats_friendly_hit_and_assists_are_unique,
    );
    use super::*;
    #[cfg_attr(test, test)]
    fn unmitigated_overkill_only_awards_remaining_health() {
        let hit = lich_hit(0.25, 1., 4., false);
        assert_eq!(hit.credited, 0.25);
        assert_eq!(hit.remaining, -3.75);
        assert!(hit.permanent < 0.);
        let recovery = lich_hit(0.1, 0.5, -0.25, false);
        assert_eq!(recovery.credited, 0.);
        assert_eq!(recovery.remaining, 0.35);
        assert_eq!(lich_scale_injury(4., 1., 0.75, 3., 0., 1), 0.);
        assert_eq!(lich_scale_injury(4., 1., 0.75, 3., 0., 0), 100.);
    }

    #[cfg_attr(test, test)]
    fn blood_damage_crossing_permanent_threshold() {
        assert_eq!(lich_hit(1., 0.5, 0.5, true).permanent, 0.5);
        assert_eq!(lich_hit(1., 0.5, 0.75, true).permanent, 0.125);
    }

    #[cfg_attr(test, test)]
    fn batched_ai_frames_do_not_accelerate_bleeding() {
        let r = lich_recover(0.6, 0.6, 0.9, 0.2, 1. / 20., 1. / 120.);
        assert_eq!(r.bleed, 1. / 120.);
        assert_eq!(r.block, 0.6);
        assert_eq!(r.temporary, 0.6 + 0.05 * (1. / 20.));
        let first = lich_bleed(0.0625, 0., 0.25, 0.125, true);
        assert!(first.flush && first.exhausted);
        let second = lich_bleed(0.5, 0., first.damage, first.health, true);
        assert!(second.flush && !second.exhausted);
        assert_eq!(
            (second.credit, second.health, second.remaining),
            (0.0625, 0., 0.3125)
        );
        assert_eq!(lich_bleed(0.1, 0., 0.1, 1., false).credit, 0.);
    }

    #[cfg_attr(test, test)]
    fn fall_protection_ramps_and_death_volumes_bypass_it() {
        assert_eq!(lich_long_fall(15., 1., 30., 0.5), 1.);
        assert_eq!(lich_long_fall(22.5, 1., 30., 0.5), 0.75);
        assert_eq!(lich_long_fall(30., 1., 30., 0.5), 0.5);
        assert_eq!(lich_landing_injury(30., false, 1., 30., 0.1, 0.5), -1.);
        assert_eq!(lich_landing_injury(40., false, 1., 30., 0.1, 0.5), 0.5);
        assert_eq!(lich_landing_injury(40., true, 1., 30., 0.1, 0.5), 5.);
        let impact = impact_damage(ImpactEvent {
            impulse: 100.,
            mult: 1.,
            scale: 1.,
            death: false,
            controlled: true,
            difficulty: 0.,
            shield: 3,
            air: 2.,
        });
        assert_eq!((impact.damage, impact.shield), (0.1, 3));
        let impact = impact_damage(ImpactEvent {
            impulse: 100.,
            mult: 1.,
            scale: 1.,
            death: true,
            controlled: false,
            difficulty: 0.,
            shield: 3,
            air: 2.,
        });
        assert_eq!((impact.damage, impact.shield), (2., 0));
    }

    fn standing() -> Guard {
        Guard {
            block: 1.,
            blood: 1.,
            scale: 1.,
            grounded: true,
            ..Default::default()
        }
    }
    #[cfg_attr(test, test)]
    fn passive_guard_does_not_consume_unneeded_random_draws() {
        let mut g = standing();
        g.attacking = true;
        g.startled = true;
        assert!(!g.resolve(|| panic!("startled before roll")).allowed);
        let g = Guard {
            attacking: true,
            defender: WOLF,
            sharp: 1.,
            ..standing()
        };
        assert!(g.resolve(|| panic!("wolf exception")).allowed);
        let g = Guard {
            attacking: true,
            defender: DOG,
            sharp: 1.,
            ..standing()
        };
        assert!(!g.resolve(|| panic!("dog exception")).allowed);
        let g = Guard {
            attacking: true,
            armed: true,
            blockable: true,
            ..standing()
        };
        assert!(g.resolve(|| panic!("armed")).allowed);
        let g = Guard {
            attacking: true,
            controlled: true,
            difficulty: 0.5,
            ..standing()
        };
        assert!(g.resolve(|| 0.5).allowed);
        let mut rolls = 0;
        let g = Guard {
            attacking: true,
            trainer: true,
            block: 0.,
            ..standing()
        };
        let b = g.resolve(|| {
            rolls += 1;
            0.
        });
        assert_eq!(rolls, 1);
        assert!(!b.animate && !b.allowed);
        assert_eq!(b.health, 1.);
    }
    #[cfg_attr(test, test)]
    fn guard_damage_stacks_each_size_penalty() {
        let g = guard_damage(GuardStrike {
            health: 1.,
            damage: 0.25,
            multiplier: 0.1,
            blunt: 0.1,
            defender: RAT,
            attacker: DOG,
            countered: true,
            leg: false,
        });
        assert_eq!((g.base, g.force, g.remaining), (0.25, 2., 0.375));
        assert_eq!(
            guard_damage(GuardStrike {
                health: 1.,
                damage: 2.,
                multiplier: 1.,
                blunt: 1.,
                defender: WOLF,
                attacker: DOG,
                countered: false,
                leg: false
            })
            .remaining,
            0.1
        );
        assert_eq!(
            guard_damage(GuardStrike {
                health: 1.,
                damage: 2.,
                multiplier: 1.,
                blunt: 1.,
                defender: WOLF,
                attacker: DOG,
                countered: false,
                leg: true
            })
            .remaining,
            0.
        );
    }

    fn wound(source: i32, when: f32, flesh: bool) -> Wound {
        Wound {
            source,
            when,
            flesh: flesh as u8,
            kind: if flesh { 2 } else { 1 },
            amount: 0.25,
            enemy: 1,
        }
    }

    #[cfg_attr(test, test)]
    fn heals_consume_only_matching_wounds_oldest_first() {
        let mut w = [wound(1, 0., false), wound(2, 1., true), wound(3, 2., false)];
        let n = heal_ledger(&mut w, false, 0.375);
        assert_eq!(n, 2);
        assert_eq!(w[0], wound(2, 1., true));
        assert_eq!(w[1].amount, 0.125);
        assert!(lich_merge_hit(&mut w[1], wound(3, 4., false)));
        assert_eq!((w[1].amount, w[1].when), (0.375, 4.));
        assert!(!lich_merge_hit(&mut w[1], wound(3, 5., true)));
    }

    #[cfg_attr(test, test)]
    fn last_recent_enemy_beats_friendly_hit_and_assists_are_unique() {
        let mut assists = [-1; 5];
        let history = [
            wound(1, 1., false),
            wound(3, 2., true),
            wound(1, 6., true),
            wound(2, 7., true),
            Wound {
                enemy: 0,
                ..wound(5, 8., false)
            },
        ];
        let d = defeat(&history, 17., 0, &mut assists);
        assert_eq!(
            d,
            Defeat {
                source: 2,
                kind: 2,
                count: 2
            }
        );
        assert_eq!(&assists[..2], &[1, 3]);
        let d = defeat(&history, 17.1, 5, &mut assists);
        assert_eq!(
            d,
            Defeat {
                source: 5,
                kind: 5,
                count: 3
            }
        );
        assert_eq!(&assists[..3], &[2, 1, 3]);
    }
}
