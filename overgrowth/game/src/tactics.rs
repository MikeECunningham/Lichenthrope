//! Combat decisions from enemycontrol.as. Wolfire Games LLC, Overgrowth
//! Online and Overdone. SPDX-License-Identifier: Apache-2.0
//!
//! The world supplies an immutable perception sample. Draws must stay lazy
//! because the AI and game scripts consume the same Linux rand sequence.
//! Explicit outputs are committed by the calling character after evaluation.

pub(crate) mod script;

const PROVOKE: i32 = 0;
const EVADE: i32 = 1;
const LEDGE: i32 = 2;
const WAIT: i32 = 3;
const RUSH: i32 = 4;
const DEFEND: i32 = 5;

fn range(a: f32, b: f32) -> f32 {
    (random_word() as f32) / (i32::MAX as f32) * (b - a) + a
}

fn draw() -> f32 {
    range(0., 1.)
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Intent {
    difficulty: f32,
    aggression: f32,
    ground_aggression: f32,
    now: f32,
    distance_sq: f32,
    ground_time: f32,
    punish: i32,
    wolf: bool,
    leader: bool,
    follower: bool,
    cooldown: bool,
    stunned: bool,
    has_target: bool,
    down: bool,
    reach: bool,
    distracted: bool,
    threat: bool,
    push: bool,
    knife: bool,
}
#[repr(C)]
#[derive(Debug, PartialEq)]
struct Choice {
    goal: i32,
    punish: i32,
    ground_time: f32,
}

impl Intent {
    fn pick(self, mut random: impl FnMut() -> f32) -> Choice {
        let mut goal = if self.difficulty < 0.25 || self.wolf {
            RUSH
        } else if f64::from(random())
            < f64::from(self.aggression) + if self.leader { 0.125 } else { 0. }
        {
            let patient = random() > 0.5;
            if self.has_target && !self.reach && !self.distracted && (self.push || self.knife) {
                RUSH
            } else if self.has_target && !self.reach && !self.distracted && self.threat {
                PROVOKE
            } else if patient {
                WAIT
            } else {
                RUSH
            }
        } else {
            DEFEND
        };
        let mut punish = self.punish;
        let mut ground_time = self.ground_time;
        if self.has_target {
            if self.down {
                ground_time = self.now;
                if punish == -1 {
                    punish = i32::from(random() < self.ground_aggression * self.difficulty);
                }
            } else if f64::from(self.now) > f64::from(ground_time) + 0.8 {
                punish = -1;
            }
            if self.distance_sq > 16. || (punish == 0 && goal == RUSH) {
                goal = PROVOKE;
            }
        }
        if self.stunned {
            goal = DEFEND;
        }
        if (self.follower || self.cooldown) && matches!(goal, RUSH | WAIT) {
            goal = PROVOKE;
        }
        Choice {
            goal,
            punish,
            ground_time,
        }
    }
}

fn change_range(instant: &mut bool, frames: i32, mut word: impl FnMut() -> i32) -> bool {
    // A long script update could formerly take rand() modulo zero.
    let period = (150 / frames.max(1)).max(1);
    std::mem::take(instant) || word() % period == 0
}
extern "C" fn lich_ai_range_change(instant: &mut bool, frames: i32) -> bool {
    change_range(instant, frames, random_word)
}

/// Consume the same word the actor would have drawn in enemycontrol.as.
/// Keep this call lazy. Unused branches must leave the stream unchanged.
#[doc(hidden)]
pub fn random_word() -> i32 {
    crate::random::script_rand()
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Posture {
    goal: i32,
    frames: i32,
    hits: i32,
    difficulty: f32,
    skill: f32,
    aggression: f32,
    distance_sq: f32,
    reach: bool,
    combat: bool,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Motion {
    range: f32,
    strafe: f32,
    instant: bool,
    attacking: bool,
    consider: bool,
    avoid: bool,
    counter: bool,
    roll: bool,
}

fn adjusted_skill(t: f32) -> f32 {
    0.1 * (1. - t) + t
}
impl Posture {
    fn advance(self, m: &mut Motion, mut word: impl FnMut() -> i32) {
        let uniform = |r: i32| r as f32 / i32::MAX as f32;
        let random_range = |r: i32, a: f32, b: f32| uniform(r) * (b - a) + a;
        match self.goal {
            WAIT | RUSH | PROVOKE | DEFEND | LEDGE => {
                if change_range(&mut m.instant, self.frames, &mut word) {
                    m.range = match self.goal {
                        DEFEND if !self.combat => random_range(word(), 3., 5.),
                        WAIT | DEFEND => random_range(word(), 1.5, 3.),
                        RUSH if self.reach => 2.,
                        _ => 0.,
                    };
                }
                m.attacking = matches!(self.goal, WAIT | RUSH | LEDGE);
            }
            EVADE => {
                if m.consider {
                    let delta = self.difficulty - 1.;
                    let curve = adjusted_skill(1. - delta * delta);
                    m.avoid = f64::from(uniform(word()))
                        < f64::from(self.skill * curve) + f64::from(self.hits) * 0.25;
                    m.counter = !m.avoid && uniform(word()) < self.aggression * curve;
                    m.consider = false;
                }
                if m.avoid {
                    if !m.roll && self.distance_sq < 8. {
                        m.strafe = if m.strafe > 0. { 5. } else { -5. };
                        m.roll = true;
                    }
                    if change_range(&mut m.instant, self.frames, &mut word) {
                        m.range = random_range(word(), 3., 4.);
                    }
                }
                if m.counter {
                    m.attacking = true;
                    m.range = 0.;
                } else if m.avoid {
                    m.attacking = false;
                }
            }
            _ => {}
        }
        if word() % (150 / self.frames.max(1)).max(1) == 0 {
            m.strafe = random_range(word(), -0.2, 0.2);
        }
    }
}

extern "C" fn lich_ai_attack(
    hold: bool,
    wolf: bool,
    stun: f32,
    attacking: bool,
    startled: bool,
    allowed: bool,
) -> bool {
    !hold && !(wolf && stun > 0.5) && attacking && !startled && allowed
}
extern "C" fn lich_ai_ground_roll(
    delay: &mut f32,
    ragdoll: f32,
    can_roll: bool,
    allowed: bool,
    startled: bool,
    in_combat: bool,
) -> bool {
    if !can_roll {
        *delay = delay.max(ragdoll + 1.);
    }
    ragdoll > *delay && allowed && !startled && in_combat
}
extern "C" fn lich_ai_item_throw(
    cat: bool,
    dog: bool,
    eligible: bool,
    aggression: f32,
    difficulty: f32,
    in_air: bool,
    dist: f32,
    aligned: f32,
    away: f32,
    speed_sq: f32,
) -> bool {
    if dog {
        return dist.sqrt() > 10.;
    }
    if !cat || !eligible || f64::from(draw()) > f64::from(aggression * difficulty) * 0.04 {
        return false;
    }
    (in_air && dist > 2.5 * 2.5)
        || dist > 12.5 * 12.5
        || (dist > 5.5 * 5.5 && aligned >= 0. && away >= 0. && speed_sq >= 30.)
}
extern "C" fn lich_ai_dodge(
    incoming: bool,
    knife: bool,
    armed: bool,
    bait: bool,
    difficulty: f32,
    active: f32,
    time: f32,
    now: f32,
    last: &mut f32,
) -> bool {
    let force = incoming
        && if knife {
            random_word() % 3 == 0
        } else {
            (!armed || random_word() % 10 == 0) && bait
        };
    let dodge = (force && draw() <= difficulty) || active > time - 0.2;
    if dodge && now >= *last + 0.5 {
        *last = now;
        true
    } else {
        false
    }
}
extern "C" fn lich_ai_block(
    trainer: bool,
    cat: bool,
    hits: i32,
    active: bool,
    down: bool,
    last: &mut f32,
    time: f32,
    delay: f32,
) -> bool {
    let blocking = trainer
        || (cat && hits > 0)
        || active
        || (hits > 1 && draw() > libm::powf(0.5, hits as f32));
    if blocking && down {
        *last = last.max(time - delay + 1.);
    }
    blocking
}
extern "C" fn lich_ai_guard_ready(
    block: bool,
    block_charge: f32,
    dodge_at: f32,
    time: f32,
    fighting: bool,
    startled: bool,
    has_target: bool,
    hostile: bool,
) -> bool {
    let remaining = if block {
        block_charge
    } else {
        (f64::from(dodge_at - time) + 0.2) as f32
    };
    fighting && !startled && remaining <= 0. && has_target && hostile
}
extern "C" fn lich_ai_deflect(
    wolf: bool,
    cat: bool,
    grouped: bool,
    skill: f32,
    difficulty: f32,
) -> bool {
    let mut chance = if wolf {
        0.3f32
    } else if cat {
        1.
    } else {
        0.7
    };
    if grouped {
        chance = (f64::from(chance) * 0.4) as f32;
    }
    chance *= skill * (0.5 * (1. - difficulty) + difficulty);
    draw() <= chance
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
struct Response {
    delay: f32,
    pending: bool,
    trigger: bool,
}
impl Response {
    fn tick(&mut self, dt: f32) {
        if self.pending {
            self.delay = (self.delay - dt).min(1.);
            if self.delay <= 0. {
                self.pending = false;
                self.trigger = true;
            }
        }
    }
}

#[derive(Default)]
#[repr(C)]
struct Defense {
    delay: f32,
    step: f32,
    event: f32,
    skill: f32,
    predictability: f32,
    difficulty: f32,
    block: bool,
    pending: bool,
    prepare: bool,
    bait: bool,
    follower: bool,
}
impl Defense {
    fn respond(&self, random: impl FnOnce() -> f32) -> Response {
        let mut r = Response {
            delay: self.delay,
            pending: self.pending,
            trigger: false,
        };
        if self.prepare && !self.pending {
            r.delay = self.event;
            r.pending = self.event != -1.;
            let power = 0.5 * libm::powf(4., self.predictability) + if self.bait { 1. } else { 0. };
            let mut skill = 1. - libm::powf(1. - self.skill, power);
            if self.block {
                if self.follower {
                    skill *= 0.5;
                }
                skill *= adjusted_skill(self.difficulty * self.difficulty);
            }
            // The original consumes a roll even if the event wasn't found.
            if random() > skill {
                r.delay += 0.4;
            }
        }
        r.tick(self.step);
        r
    }
}

const _: () = assert!(
    size_of::<Intent>() == 40
        && size_of::<Choice>() == 12
        && size_of::<Posture>() == 32
        && size_of::<Motion>() == 16
        && size_of::<Defense>() == 32
        && size_of::<Response>() == 8
);

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "EnemyTactics",
        goal_roll_precedence_and_group_turns,
        probe_responds_to_threat_except_when_distracted_or_armed_for_reach,
        ground_punishment_is_latched_across_goal_changes,
        avoidance_and_counter_are_mutually_exclusive,
        selected_reach_and_wait_keep_distinct_spacing,
        a_pending_defense_does_not_reroll_and_fires_only_once,
    );
    use super::*;
    fn aggressive() -> Intent {
        Intent {
            difficulty: 0.75,
            aggression: 0.8,
            punish: -1,
            has_target: true,
            ..Default::default()
        }
    }
    fn evaluate(s: Intent, values: &[f32]) -> Choice {
        let mut values = values.iter().copied();
        let decision = s.pick(|| values.next().expect("extra random choice"));
        assert!(values.next().is_none());
        decision
    }

    #[cfg_attr(test, test)]
    fn goal_roll_precedence_and_group_turns() {
        let a = aggressive();
        assert_eq!(evaluate(a, &[0.9]).goal, DEFEND);
        assert_eq!(
            evaluate(Intent { leader: true, ..a }, &[0.9, 0.55]).goal,
            WAIT
        );
        assert_eq!(
            evaluate(
                Intent {
                    follower: true,
                    ..a
                },
                &[0.4, 0.55]
            )
            .goal,
            PROVOKE
        );
        assert_eq!(
            evaluate(
                Intent {
                    cooldown: true,
                    ..a
                },
                &[0.4, 0.25]
            )
            .goal,
            PROVOKE
        );
        assert_eq!(evaluate(Intent { wolf: true, ..a }, &[]).goal, RUSH);
        assert_eq!(
            evaluate(
                Intent {
                    difficulty: 0.249,
                    ..a
                },
                &[]
            )
            .goal,
            RUSH
        );
        assert_eq!(
            evaluate(
                Intent {
                    stunned: true,
                    wolf: true,
                    ..a
                },
                &[]
            )
            .goal,
            DEFEND
        );
        assert_eq!(
            evaluate(
                Intent {
                    distance_sq: 16.01,
                    ..a
                },
                &[0.9]
            )
            .goal,
            PROVOKE
        );
    }

    #[cfg_attr(test, test)]
    fn probe_responds_to_threat_except_when_distracted_or_armed_for_reach() {
        let a = Intent {
            threat: true,
            ..aggressive()
        };
        assert_eq!(evaluate(a, &[0.3, 0.9]).goal, PROVOKE);
        for s in [
            Intent { reach: true, ..a },
            Intent {
                distracted: true,
                ..a
            },
        ] {
            assert_eq!(evaluate(s, &[0.3, 0.9]).goal, WAIT);
        }
        for s in [Intent { knife: true, ..a }, Intent { push: true, ..a }] {
            assert_eq!(evaluate(s, &[0.3, 0.9]).goal, RUSH);
        }
    }

    #[cfg_attr(test, test)]
    fn ground_punishment_is_latched_across_goal_changes() {
        let a = Intent {
            down: true,
            now: 2.,
            ground_aggression: 0.5,
            ..aggressive()
        };
        let first = evaluate(a, &[0.4, 0.3, 0.4]);
        assert_eq!(
            first,
            Choice {
                goal: PROVOKE,
                ground_time: 2.,
                punish: 0
            }
        );
        let hold = Intent {
            punish: first.punish,
            ground_time: first.ground_time,
            ..a
        };
        assert_eq!(evaluate(hold, &[0.5, 0.1]), first);
        assert_eq!(
            evaluate(
                Intent {
                    now: 2.79,
                    down: false,
                    ..hold
                },
                &[0.5, 0.1]
            )
            .punish,
            0
        );
        assert_eq!(
            evaluate(
                Intent {
                    now: 2.81,
                    down: false,
                    ..hold
                },
                &[0.5, 0.1]
            )
            .punish,
            -1
        );
    }

    #[cfg_attr(test, test)]
    fn avoidance_and_counter_are_mutually_exclusive() {
        let p = Posture {
            goal: EVADE,
            frames: 1,
            skill: 0.75,
            aggression: 1.,
            difficulty: 1.,
            ..Default::default()
        };
        let mut m = Motion {
            instant: true,
            consider: true,
            attacking: true,
            ..Default::default()
        };
        let mut words = [0, 0, 1].into_iter();
        p.advance(&mut m, || words.next().unwrap());
        assert_eq!(
            m,
            Motion {
                range: 3.,
                strafe: -5.,
                avoid: true,
                roll: true,
                ..Default::default()
            }
        );
        let mut m = Motion {
            instant: true,
            consider: true,
            ..Default::default()
        };
        let mut words = [i32::MAX, 0, 1].into_iter();
        p.advance(&mut m, || words.next().unwrap());
        assert_eq!(
            m,
            Motion {
                instant: true,
                attacking: true,
                counter: true,
                ..Default::default()
            }
        );
    }

    #[cfg_attr(test, test)]
    fn selected_reach_and_wait_keep_distinct_spacing() {
        let mut p = Posture {
            goal: RUSH,
            frames: 1,
            reach: true,
            ..Default::default()
        };
        let mut m = Motion {
            instant: true,
            ..Default::default()
        };
        p.advance(&mut m, || 1);
        assert!(m.attacking && !m.instant);
        assert_eq!(m.range, 2.);
        p.goal = WAIT;
        m.instant = true;
        p.advance(&mut m, || i32::MAX);
        assert_eq!(m.range, 3.);
        assert!(change_range(&mut false, 151, || 1));
    }

    #[cfg_attr(test, test)]
    fn a_pending_defense_does_not_reroll_and_fires_only_once() {
        let d = Defense {
            prepare: true,
            step: 0.05,
            skill: 0.75,
            predictability: 0.5,
            block: true,
            difficulty: 1.,
            event: 0.09,
            ..Default::default()
        };
        assert_eq!(d.respond(|| 0.6).delay, 0.09f32 - 0.05);
        let slow = Defense {
            follower: true,
            ..d
        }
        .respond(|| 0.6);
        assert_eq!(slow.delay, 0.09f32 + 0.4 - 0.05);
        let fast = Defense {
            block: false,
            follower: true,
            ..d
        }
        .respond(|| 0.6);
        assert_eq!(fast.delay, 0.09f32 - 0.05);
        let fired = Defense {
            pending: true,
            delay: fast.delay,
            ..d
        }
        .respond(|| panic!());
        assert!(fired.trigger && !fired.pending);
        let missing = Defense { event: -1., ..d }.respond(|| 0.9);
        assert!(!missing.trigger && !missing.pending);
    }
}
