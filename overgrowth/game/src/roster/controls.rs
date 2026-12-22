// SPDX-License-Identifier: Apache-2.0
//! Logical player policy. A transport peer may own multiple players but
//! authority remains attached to a specific seat, never the whole machine.
use super::*;

#[derive(Clone, Copy, Debug)]
#[repr(C)]
struct Member {
    id: u32,
    peer: u8,
    human: bool,
    bot: bool,
    open: bool,
    leader: bool,
    host: bool,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(super) struct Access {
    actor: Member,
    target: Member,
    active: bool,
    waiting: bool,
    migrating: bool,
    host_teams: bool,
    team_mode: bool,
    team_change: i32,
}
impl Access {
    fn promote_host(self) -> bool {
        self.waiting
            && self.actor.host
            && self.actor.human
            && self.target.human
            && self.target.id != self.actor.id
    }
    fn local_control(self) -> bool {
        self.actor.human
            && self.target.human
            && self.actor.leader
            && self.actor.peer == self.target.peer
    }
    fn promote_leader(self) -> bool {
        !self.migrating && self.waiting && self.local_control() && self.actor.id != self.target.id
    }
    fn rename(self) -> bool {
        if self.target.open {
            return self.waiting && self.actor.host;
        }
        self.local_control() || self.actor.human && self.actor.host && self.target.bot
    }
    fn remove(self) -> bool {
        if self.target.open || self.target.bot {
            return self.actor.host;
        }
        if !self.waiting || !self.actor.human || !self.target.human || self.target.host {
            return false;
        }
        if self.actor.peer != self.target.peer {
            return self.actor.host;
        }
        self.actor.leader && self.actor.id != self.target.id
    }
    fn team(self) -> bool {
        if (self.team_change == 1 && !self.waiting) || (self.team_change == 0 && !self.actor.host) {
            return false;
        }
        if self.target.open || self.target.bot {
            return self.actor.host;
        }
        let host_only = if self.team_change < 0 {
            self.host_teams
        } else {
            self.team_change == 0
        };
        self.actor.human
            && self.target.human
            && (self.actor.host || (!host_only && self.team_mode && self.local_control()))
    }
    fn allows(self, action: i32) -> bool {
        match action {
            0 => self.promote_host(),
            1 => self.promote_leader(),
            _ if !self.active || self.migrating => false,
            2 => self.rename(),
            3 => self.remove(),
            4 => self.team(),
            _ => false,
        }
    }
}

pub(super) fn allowed(access: &Access, action: i32) -> i32 {
    i32::from(access.allows(action))
}
pub(super) fn menu(index: i32, id: u32, leader: u32, client: bool, host: bool) -> i32 {
    if index < 0 {
        return 0;
    }
    if leader == INVALID && client {
        return i32::from(index == 0);
    }
    i32::from(id != INVALID && (id == leader || host))
}

pub(super) fn team_limit(slots: Span<SlotView>) -> i32 {
    slots
        .slice()
        .iter()
        .map(|s| s.team)
        .fold(slots.len as i32, i32::max)
        .min(MAX_SLOTS as i32)
}

pub(super) fn bot_style(bot: bool, slot: i32, global: i32, mode_pvp: bool) -> i32 {
    let style = if slot == 0 { global } else { slot };
    i32::from(bot && (style == 3 || (style == 1 && mode_pvp)))
}
pub(super) fn difficulty(choice: i32, mode: Option<&f64>, global: f32) -> f32 {
    match choice {
        2..=5 => (0.5 * (choice - 2) as f32).min(1.),
        1 => mode.map_or(global, |v| {
            if v.is_nan() {
                0.0
            } else {
                v.clamp(0.0, 1.0) as f32
            }
        }),
        _ => global,
    }
}

pub(super) fn color(team: i32, rgb: &mut [f32; 3]) {
    const COLORS: [[f32; 3]; 8] = [
        [0.20, 0.48, 0.90],
        [0.85, 0.23, 0.20],
        [0.23, 0.68, 0.34],
        [0.92, 0.71, 0.16],
        [0.62, 0.30, 0.82],
        [0.14, 0.70, 0.72],
        [0.94, 0.43, 0.17],
        [0.88, 0.37, 0.66],
    ];
    if team <= 8 {
        *rgb = COLORS[team.max(1) as usize - 1];
        return;
    }
    let hue = libm::fmodf((team - 9) as f32 * 0.618_034, 1.) * 6.;
    let sector = hue as i32;
    let (low, high) = (0.22f32, 0.90f32);
    let down = high - (high - low) * (hue - sector as f32);
    let up = low + (high - low) * (hue - sector as f32);
    *rgb = match sector {
        0 => [high, up, low],
        1 => [down, high, low],
        2 => [low, high, up],
        3 => [low, down, high],
        4 => [up, low, high],
        _ => [high, low, down],
    };
}
pub(super) fn teams(
    mode: Text,
    campaign: Text,
    competitive: bool,
    forced: bool,
    build: bool,
    survival: bool,
    has_campaign: bool,
) -> i32 {
    let mode = mode.read();
    let campaign = campaign.read();
    i32::from(
        competitive
            || forced
            || build
            || mode == "freeplay"
            || survival
            || mode.contains("sandbox")
            || campaign.contains("sandbox")
            || (mode.is_empty() && campaign.is_empty() && !has_campaign),
    )
}

pub(super) fn assigned_team(
    mode: Text,
    proposed: i32,
    current: i32,
    reserved: bool,
    competitive: bool,
    rule: i32,
) -> i32 {
    if reserved && !matches!(mode.read(), "infection" | "juggernaut") && (!competitive || rule < 2)
    {
        current
    } else {
        proposed
    }
}

pub(super) fn respawn(
    occupied: bool,
    waiting: bool,
    knockout: i32,
    same_body: bool,
    observed: &mut bool,
) -> i32 {
    if !occupied || waiting {
        return 1;
    }
    if knockout < 0 {
        return 0;
    }
    if knockout != 0 {
        *observed = true;
        return 0;
    }
    i32::from(*observed || !same_body)
}

pub(super) fn screen(
    players: Span<Seat>,
    id: u32,
    peer: u8,
    screen: i32,
    other: &mut u32,
    old: &mut i32,
) -> i32 {
    let mut count = 0;
    let mut target = None;
    let mut occupant = INVALID;
    for p in players.slice().iter().filter(|p| !p.bot && p.peer == peer) {
        count += 1;
        if p.id == id {
            target = Some(p.screen);
        } else if p.screen == screen {
            occupant = p.id;
        }
    }
    let Some(previous) = target else {
        return 0;
    };
    if !(1..=count).contains(&screen) {
        return 0;
    }
    *other = occupant;
    *old = previous;
    1
}

fn swap_moved(id: u32, first: u32, second: u32) -> u32 {
    if id == first {
        second
    } else if id == second {
        first
    } else {
        id
    }
}
pub(super) fn swap(
    first: u32,
    second: u32,
    occupied_a: bool,
    occupied_b: bool,
    authority: &mut Authority,
) -> i32 {
    if first == second || (!occupied_a && !occupied_b) {
        return 0;
    }
    authority.host = swap_moved(authority.host, first, second);
    for leader in &mut authority.leaders {
        *leader = swap_moved(*leader, first, second);
    }
    1
}

// Preserve permissions for the party leader receiving a late device, even
// while the peer is waiting for its first authoritative roster snapshot.
pub(super) fn local_join(
    roster: Roster,
    active: bool,
    automatic: bool,
    waiting: bool,
    late: bool,
    migrating: bool,
) -> i32 {
    if migrating || (active && !waiting && !late) {
        return 0;
    }
    if !active || automatic {
        return 1;
    }
    let used = roster
        .players
        .slice()
        .iter()
        .map(|p| p.id)
        .collect::<BTreeSet<_>>();
    i32::from(
        roster
            .slots
            .slice()
            .iter()
            .any(|s| !s.bot && !used.contains(&s.id)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authority_scopes_remote_and_local_players() {
        let actor = Member {
            id: 2,
            peer: 1,
            human: true,
            bot: false,
            open: false,
            leader: true,
            host: false,
        };
        let target = Member {
            id: 3,
            leader: false,
            ..actor
        };
        let mut a = Access {
            actor,
            target,
            active: true,
            waiting: true,
            migrating: false,
            host_teams: false,
            team_mode: true,
            team_change: -1,
        };
        assert!(a.allows(1) && a.allows(2) && a.allows(3) && a.allows(4));
        a.target.peer = 2;
        assert!((0..=4).all(|i| !a.allows(i)));
        a.actor.host = true;
        assert!(a.allows(0) && a.allows(3) && a.allows(4));
        assert!(!a.allows(2));
        a.waiting = false;
        a.team_change = 1;
        assert!(!a.allows(4));
        a.team_change = 2;
        assert!(a.allows(4));
        a.migrating = true;
        assert!(!a.allows(4));
    }
    #[test]
    fn team_change_waits_for_revival_or_replacement() {
        let mut observed = false;
        assert_eq!(respawn(true, false, 0, true, &mut observed), 0);
        assert_eq!(respawn(true, false, 1, true, &mut observed), 0);
        assert_eq!(respawn(true, false, -1, true, &mut observed), 0);
        assert_eq!(respawn(true, false, 0, true, &mut observed), 1);
        assert_eq!(respawn(true, false, 0, false, &mut false), 1);
        assert_eq!(assigned_team("infection".into(), 2, 4, true, true, 0), 2);
        assert_eq!(assigned_team("ctf".into(), 2, 4, true, true, 0), 4);
    }
    #[test]
    fn bot_inheritance_and_screen_swaps_are_peer_scoped() {
        assert_eq!(bot_style(true, 0, 1, true), 1);
        assert_eq!(bot_style(true, 2, 3, true), 0);
        assert_eq!(difficulty(1, Some(&-0.4), 0.5), 0.);
        assert_eq!(difficulty(4, None, 0.5), 1.);
        assert_eq!(difficulty(5, None, 0.), 1.);
        let players = [seat(10, 2, 0), seat(11, 2, 1), seat(12, 3, 1)];
        let (mut other, mut old) = (INVALID, 0);
        assert_eq!(
            screen(players.as_slice().into(), 10, 2, 2, &mut other, &mut old),
            1
        );
        assert_eq!((other, old), (11, 1));
        assert_eq!(
            screen(players.as_slice().into(), 10, 2, 3, &mut other, &mut old),
            0
        );
    }
}
