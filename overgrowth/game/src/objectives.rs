//! Host match simulation, ported from Online/match_objectives.inl.
//! The live match exports its state in-place. Result flags are consumed after
//! the update so scene edits, network sends and script callbacks cannot
//! observe a half-written objective. Overdone, Apache-2.0.

#[repr(C)]
#[derive(Default, Debug)]
pub(crate) struct Zone {
    pos: [f32; 3],
    owner: i32,
    claimant: i32,
    progress: f32,
    radius: f32,
    locked: bool,
}
impl Zone {
    pub(crate) fn neutral(pos: [f32; 3]) -> Self {
        Self::authored(pos, 0, 4.)
    }

    pub(crate) fn authored(pos: [f32; 3], owner: i32, radius: f32) -> Self {
        Self {
            pos,
            owner,
            radius: radius.max(0.5).min(20.),
            ..Self::default()
        }
    }

    pub(crate) fn position(&self) -> [f32; 3] {
        self.pos
    }
}
const _: () = assert!(size_of::<Zone>() == 32);

pub(crate) const PRESSURE: i32 = 1;
pub(crate) const CAPTURE: i32 = 2;
pub(crate) const HOLD: i32 = 4;
#[derive(Clone, Copy)]
pub(crate) enum Control {
    Vacant,
    Team(i32),
    Contested,
}
pub(crate) fn territory(
    z: &mut Zone,
    control: Control,
    dt: f32,
    seconds: i32,
    lock: bool,
    tick: bool,
    hold: i32,
) -> i32 {
    let mut event = 0;
    if let Control::Team(team) = control
        && !z.locked
        && z.owner != team
    {
        if z.claimant != team {
            z.claimant = team;
            z.progress = 0.;
        }
        z.progress += if seconds > 0 { dt / seconds as f32 } else { 1. };
        event |= PRESSURE;
        if z.progress >= 1. {
            z.owner = team;
            z.progress = 0.;
            z.locked = lock;
            event |= CAPTURE;
        }
    } else if !matches!(control, Control::Contested) {
        z.progress = 0.
    } else if !z.locked {
        event |= PRESSURE;
    }
    if tick && z.owner != 0 && hold != 0 {
        event |= HOLD
    }
    event
}

pub(crate) fn zone_goal(zones: &[Zone], team: i32, p: &[f32; 3]) -> i32 {
    let mut best = None;
    for (i, z) in zones.iter().enumerate() {
        if z.locked {
            continue;
        }
        let cost = distance(z.pos, *p);
        let defend = z.owner == team;
        if best.is_none_or(|(_, previous, d)| {
            if defend == previous {
                cost < d
            } else {
                !defend
            }
        }) {
            best = Some((i as i32, defend, cost));
        }
    }
    best.map_or(-1, |b| b.0)
}

fn distance(p: [f32; 3], q: [f32; 3]) -> f32 {
    let x = p[0] - q[0];
    let y = p[1] - q[1];
    let z = p[2] - q[2];
    x * x + y * y + z * z
}

#[derive(Debug, Default, Clone)]
#[repr(C)]
pub(crate) struct Blade {
    home: [f32; 3],
    pos: [f32; 3],
    id: i32,
    team: i32,
    carrier: i32,
    target: i32,
    planted_by: i32,
    timer: f32,
    arming: f32,
    disarming: f32,
    planted: bool,
    moved: bool,
}
const _: () = assert!(size_of::<Blade>() == 60);

#[derive(Debug, Default)]
pub(crate) struct Frame {
    pub(crate) dt: f32,
    pub(crate) holder: i32,
    pub(crate) team: i32,
    pub(crate) target: i32,
    pub(crate) reset: i32,
    pub(crate) arm: i32,
    pub(crate) fuse: i32,
    pub(crate) disarm: i32,
    pub(crate) carry: bool,
    pub(crate) defended: bool,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Event {
    Ground = 0,
    Reset = 1,
    Carry = 2,
    Arm = 3,
    Planted = 4,
    Disarm = 5,
    Detonate = 6,
    Fusing = 7,
}

pub(crate) fn blade(b: &mut Blade, f: &Frame) -> Event {
    if b.planted {
        b.timer -= f.dt;
        b.disarming = if f.defended { b.disarming + f.dt } else { 0. };
        // The original processes disarm before detonation on the same tick.
        return if f.defended && b.disarming >= f.disarm as f32 {
            Event::Disarm
        } else if b.timer <= 0. {
            Event::Detonate
        } else {
            Event::Fusing
        };
    }
    if f.holder < 0 {
        b.arming = 0.;
        b.target = -1;
        b.carrier = -1;
        b.moved |= distance(b.home, b.pos) > 4.;
        if b.moved {
            b.timer += f.dt
        }
        let reset = if f.carry { 25 } else { f.reset };
        return if b.pos[1] < b.home[1] - 35. || (b.moved && reset >= 0 && b.timer >= reset as f32) {
            Event::Reset
        } else {
            Event::Ground
        };
    }
    b.timer = 0.;
    b.moved = true;
    if b.carrier != f.holder {
        b.arming = 0.;
        b.target = -1;
    }
    b.carrier = f.holder;
    if f.carry {
        return Event::Carry;
    }
    if b.team != 0 && b.team != f.team {
        return Event::Reset;
    }
    if f.target != b.target {
        b.target = f.target;
        b.arming = 0.;
    }
    if b.target < 0 {
        return Event::Carry;
    }
    b.arming += f.dt;
    if b.arming < f.arm as f32 {
        return Event::Arm;
    }
    b.planted_by = b.carrier;
    b.team = f.team;
    b.planted = true;
    b.timer = f.fuse as f32;
    Event::Planted
}

pub(crate) fn overtime(
    now: f32,
    started: f32,
    length: i32,
    extra: i32,
    defense: bool,
    pressure: bool,
    since: &mut f32,
) -> i32 {
    if length <= 0 {
        return -1;
    }
    let seconds = libm::ceilf(started + length as f32 - now) as i32;
    if seconds > 0 {
        return seconds;
    }
    if defense {
        return -1;
    }
    if *since < 0. {
        *since = now
    }
    if extra == 0 || !pressure || (extra > 0 && now >= *since + extra as f32) {
        -3
    } else {
        -2
    }
}

pub(crate) fn match_tick(now: f32, last: &mut f32, next: &mut f32, dt: &mut f32) -> bool {
    *dt = (now - *last).max(0.);
    *last = now;
    if now < *next {
        return false;
    }
    *next = now.max(*next + 1.);
    true
}

#[derive(Default)]
pub(crate) struct Defeat {
    pub(crate) killer: i32,
    pub(crate) victim: i32,
    pub(crate) kind: i32,
    pub(crate) spree: i32,
    pub(crate) enemy: bool,
    pub(crate) vip: bool,
    pub(crate) leader: bool,
    pub(crate) carrier: bool,
    pub(crate) takedown: bool,
    pub(crate) elimination: bool,
    pub(crate) zombie: bool,
    pub(crate) symmetric: bool,
    pub(crate) last: bool,
    pub(crate) can_convert: bool,
    pub(crate) convertible: bool,
}
#[derive(Debug, PartialEq, Default)]
pub(crate) struct Award {
    pub(crate) seat: i32,
    pub(crate) points: i32,
    pub(crate) penalty: i32,
    pub(crate) convert: bool,
    pub(crate) betrayal: bool,
    pub(crate) wake: bool,
}

pub(crate) fn award(d: &Defeat, mode: &str, mut rule: impl FnMut(&str) -> i32) -> Award {
    let mut result = Award {
        seat: d.victim,
        ..Award::default()
    };
    if d.killer < 0 || !d.enemy {
        if d.killer >= 0 && d.killer != d.victim {
            result.seat = d.killer;
            result.betrayal = true;
            result.penalty = rule("betrayal_delay");
            result.points = rule("betrayal") + if d.vip { rule("vip_betrayal") } else { 0 };
        } else {
            result.penalty = rule("suicide_delay");
            result.points = rule("suicide");
        }
        return result;
    }
    result.seat = d.killer;
    result.wake = rule("respawn_kill") != 0;
    let mut points = rule("kill");
    match mode {
        "deathmatch" | "team_deathmatch" => {
            if d.leader {
                points += rule("leader_kill")
            }
            points += match d.kind {
                1 => rule("melee_kill"),
                2 => rule("weapon_kill"),
                3 => rule("assassination_kill"),
                4 => rule("weapon_kill") + rule("throw_kill"),
                5 => rule("fall_kill"),
                _ => 0,
            };
            if d.spree % 5 == 0 {
                points += rule("spree")
            }
            if d.elimination {
                points += rule("elimination")
            }
        }
        "blade" | "juggernaut" | "vip" => {
            if d.carrier {
                points += rule("carrier_kill")
            }
            if d.takedown {
                points += rule("takedown")
            }
        }
        "infection" => {
            points = rule(if d.zombie && !d.symmetric {
                "zombie_kill"
            } else {
                "human_kill"
            });
            let protected = d.symmetric && d.last && rule("last.convertible") == 0;
            result.convert = !protected && d.can_convert && d.convertible;
        }
        _ => {}
    }
    result.points = points;
    result
}

pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Objectives",
        contested_zone_pauses_then_switching_claimant_resets,
        bot_prefers_nearest_unowned_unlocked_zone,
        changing_carrier_or_pedestal_restarts_arming_and_defuse_wins_tie,
        loose_object_reset_and_zero_fuse,
        overtime_respects_contest_disabled_unlimited_and_defender_clock,
        combined_deathmatch_bonuses_and_betrayal,
        last_symmetric_survivor_protected_only_if_policy_says_so,
    );
    use super::*;
    #[cfg_attr(test, test)]
    fn contested_zone_pauses_then_switching_claimant_resets() {
        let mut z = Zone::default();
        assert_eq!(
            territory(&mut z, Control::Team(2), 2., 4, true, false, 0),
            PRESSURE
        );
        assert_eq!(
            territory(&mut z, Control::Contested, 2., 4, true, false, 0),
            PRESSURE
        );
        assert_eq!(z.progress, 0.5);
        assert_eq!(
            territory(&mut z, Control::Team(3), 2., 4, true, false, 0),
            PRESSURE
        );
        assert_eq!(z.progress, 0.5);
        assert_eq!(
            territory(&mut z, Control::Team(3), 2., 4, true, true, 1),
            PRESSURE | CAPTURE | HOLD
        );
        assert_eq!(
            territory(&mut z, Control::Team(2), 2., 0, true, true, 1),
            HOLD
        );
        assert_eq!(z.owner, 3);
    }
    #[cfg_attr(test, test)]
    fn bot_prefers_nearest_unowned_unlocked_zone() {
        let mut zones = [
            Zone {
                owner: 1,
                ..Zone::default()
            },
            Zone {
                pos: [2., 0., 0.],
                locked: true,
                ..Zone::default()
            },
            Zone {
                pos: [12., 0., 0.],
                ..Zone::default()
            },
        ];
        let pick = |z: &[Zone]| zone_goal(z, 1, &[0.; 3]);
        assert_eq!(pick(&zones), 2);
        zones[2].locked = true;
        assert_eq!(pick(&zones), 0);
        zones[0].locked = true;
        assert_eq!(pick(&zones), -1);
    }
    #[cfg_attr(test, test)]
    fn changing_carrier_or_pedestal_restarts_arming_and_defuse_wins_tie() {
        let mut b = Blade::default();
        let mut f = Frame {
            dt: 1.,
            team: 2,
            holder: 10,
            target: 3,
            arm: 2,
            fuse: 3,
            disarm: 2,
            ..Frame::default()
        };
        assert_eq!(blade(&mut b, &f), Event::Arm);
        f.holder = 11;
        assert_eq!(blade(&mut b, &f), Event::Arm);
        f.target = 4;
        assert_eq!(blade(&mut b, &f), Event::Arm);
        assert_eq!(blade(&mut b, &f), Event::Planted);
        assert_eq!(b.planted_by, 11);
        assert_eq!(blade(&mut b, &f), Event::Fusing);
        f.defended = true;
        assert_eq!(blade(&mut b, &f), Event::Fusing);
        assert_eq!(blade(&mut b, &f), Event::Disarm);
    }
    #[cfg_attr(test, test)]
    fn loose_object_reset_and_zero_fuse() {
        let mut b = Blade {
            pos: [3., 0., 0.],
            ..Blade::default()
        };
        let mut f = Frame {
            holder: -1,
            carry: true,
            dt: 24.,
            ..Frame::default()
        };
        assert_eq!(blade(&mut b, &f), Event::Ground);
        f.dt = 1.;
        assert_eq!(blade(&mut b, &f), Event::Reset);
        f.carry = false;
        f.holder = 4;
        assert_eq!(blade(&mut b, &f), Event::Planted);
        f.dt = 0.;
        assert_eq!(blade(&mut b, &f), Event::Detonate);
    }
    #[cfg_attr(test, test)]
    fn overtime_respects_contest_disabled_unlimited_and_defender_clock() {
        let mut start = -1.;
        let mut tick =
            |t, extra, defense, pressure| overtime(t, 2., 10, extra, defense, pressure, &mut start);
        assert_eq!(tick(11.9, 0, false, false), 1);
        assert_eq!(tick(12., 0, true, false), -1);
        assert_eq!(tick(12., 2, false, true), -2);
        assert_eq!(tick(14., 2, false, true), -3);
        assert_eq!(tick(15., -1, false, true), -2);
        assert_eq!(tick(16., -1, false, false), -3);
    }
    #[cfg_attr(test, test)]
    fn combined_deathmatch_bonuses_and_betrayal() {
        let mut d = Defeat {
            killer: 2,
            victim: 1,
            enemy: true,
            kind: 4,
            spree: 5,
            elimination: true,
            leader: true,
            ..Defeat::default()
        };
        assert_eq!(award(&d, "deathmatch", |_| 1).points, 6);
        d.enemy = false;
        d.vip = true;
        let result = award(&d, "vip", |_| -2);
        assert_eq!(
            (result.points, result.seat, result.penalty, result.betrayal),
            (-4, 2, -2, true)
        );
        d.killer = -1;
        assert_eq!(award(&d, "vip", |_| -2).seat, 1);
    }
    #[cfg_attr(test, test)]
    fn last_symmetric_survivor_protected_only_if_policy_says_so() {
        let mut d = Defeat {
            killer: 2,
            victim: 1,
            enemy: true,
            symmetric: true,
            last: true,
            can_convert: true,
            convertible: true,
            ..Defeat::default()
        };
        assert!(!award(&d, "infection", |_| 0).convert);
        d.symmetric = false;
        assert!(award(&d, "infection", |_| 0).convert);
    }
}
