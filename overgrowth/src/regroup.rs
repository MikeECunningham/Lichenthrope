// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
// Ported from Source/Online/online.cpp, CoopResetRegroup and CoopRegroupSpot.

//! Checkpoint party placement. The host snapshots its eligible roster after the
//! authored checkpoint runs. Only the physics queries and applying the finished
//! moves require native scene objects. A plan never retains pointers to them.

#[cfg(lich_client)]
use crate::precision;
#[cfg(not(lich_client))]
#[rustfmt::skip]
#[path = "../tests/support/native_math.rs"]
mod precision;

use crate::movement::Vec3;
use std::{collections::BTreeMap, ffi::c_void, slice};

type Handle = *mut c_void;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Player {
    id: i32,
    position: Vec3,
    facing: Vec3,
    scale: f32,
    main_team: bool,
    bot: bool,
    avatar: bool,
    awake: bool,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Body {
    id: i32,
    position: Vec3,
    scale: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Placement {
    member: i32,
    anchor: i32,
    position: Vec3,
    facing: Vec3,
}

#[repr(C)]
pub struct Scene {
    online: Handle,
    graph: Handle,
    safe: extern "C" fn(Handle, &Vec3, &Vec3, i32, &mut Vec3, i32) -> bool,
    blocked: extern "C" fn(Handle, &Vec3, &Vec3) -> bool,
}

const _: () = {
    assert!(size_of::<Player>() == 36);
    assert!(size_of::<Body>() == 20);
    assert!(size_of::<Placement>() == 32);
};

#[derive(Default, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Plan {
    #[default]
    Idle,
    AwaitingCheckpoint,
    Regrouping {
        anchor: i32,
        next_ms: f64,
        // Rotate only the secondary candidates after an unsuccessful search.
        round: u8,
        // Store the first sighting of a live body in this checkpoint only.
        // BTreeMap preserves the native std::set's object-ID ordering.
        seen_awake: BTreeMap<i32, bool>,
    },
}

impl Plan {
    fn begin(&mut self, anchor: i32, players: &[Player]) {
        if matches!(self, Self::Idle) {
            return;
        }
        let seen_awake = players
            .iter()
            .filter(|p| p.main_team && p.id >= 0 && p.id != anchor)
            .map(|p| (p.id, p.awake))
            .collect();
        *self = Self::Regrouping {
            anchor,
            next_ms: 0.0,
            round: 0,
            seen_awake,
        };
    }

    fn due(&mut self, now_ms: f64, paused: bool, awake: impl Fn(i32) -> bool) -> bool {
        let Self::Regrouping {
            next_ms,
            seen_awake,
            ..
        } = self
        else {
            return false;
        };
        // Placement can take multiple searches on a crowded checkpoint. A
        // player who has already stood up and then fallen again suffered a
        // *new* knockout. A delayed placement would call PlaceAvatar, reviving
        // them and potentially preventing the next party wipe. Observe every
        // frame, including the gap between searches and cutscene frames.
        seen_awake.retain(|&id, seen| {
            let up = awake(id);
            if *seen && !up {
                return false;
            }
            *seen |= up;
            true
        });
        if seen_awake.is_empty() {
            *self = Self::Idle;
            return false;
        }
        if paused || now_ms < *next_ms {
            return false;
        }
        *next_ms = now_ms + 350.0;
        true
    }

    fn placements(&mut self, scene: &Scene, players: &[Player], bodies: &[Body]) -> Vec<Placement> {
        let Self::Regrouping {
            anchor,
            seen_awake,
            round,
            ..
        } = self
        else {
            return Vec::new();
        };
        // Prefer the scripted anchor, falling back to the first awake human
        // in peer/controller order. A surviving bot cannot restart the party.
        let Some(human) = players
            .iter()
            .filter(|p| p.main_team && p.awake && !p.bot)
            .min_by_key(|p| p.id != *anchor)
        else {
            return Vec::new();
        };
        let mut occupied: Vec<_> = bodies
            .iter()
            .filter(|b| !seen_awake.contains_key(&b.id))
            .map(|b| Space::new(b.position, b.scale))
            .collect();
        let phase = *round;
        *round = (*round + 1) % 4;
        let mut moves = Vec::with_capacity(seen_awake.len());
        let mut index = 0;
        seen_awake.retain(|&id, _| {
            let Some(member) = players.iter().find(|p| p.id == id) else {
                return false;
            };
            if !member.avatar || id == human.id {
                return false;
            }
            index += 1;
            let Some(spot) = scene.find_spot(human, member.scale, index, &occupied, phase) else {
                return true;
            };
            occupied.push(spot);
            moves.push(Placement {
                member: id,
                anchor: human.id,
                position: spot.position,
                facing: human.facing,
            });
            false
        });
        if seen_awake.is_empty() {
            *self = Self::Idle;
        }
        moves
    }
}

#[derive(Clone, Copy)]
struct Space {
    position: Vec3,
    radius: f32,
}

impl Space {
    fn new(position: Vec3, scale: f32) -> Self {
        Self {
            position,
            radius: 0.1 + 0.35 * scale.max(0.1),
        }
    }

    fn overlaps(self, other: Self) -> bool {
        let Vec3(x, y, z) = self.position - other.position;
        let clearance = self.radius + other.radius;
        y.abs() < 1.8 && x * x + z * z < clearance * clearance
    }
}

impl Scene {
    fn find_spot(
        &self,
        anchor: &Player,
        scale: f32,
        index: i32,
        occupied: &[Space],
        phase: u8,
    ) -> Option<Space> {
        let origin = anchor.position;
        if !origin.0.is_finite() || !origin.1.is_finite() || !origin.2.is_finite() {
            return None;
        }
        let up = Vec3::UP * 0.6;
        // Keep the authored 32 tries first. The side and ring probes can
        // all resolve to the same few pads in a crowded landing. Sample
        // gaps on staggered rings before deferring to the next search.
        for attempt in 0..80 {
            let (base, slot) = if attempt < 8 {
                (origin, index + attempt)
            } else if attempt < 32 {
                let radius = 1.8 + 1.4 * (((attempt - 8) / 8) as f32);
                let angle = ((index + attempt) % 8) as f32 * std::f32::consts::FRAC_PI_4;
                let (sin, cos) = precision::sin_cos(angle);
                (origin + Vec3(cos * radius, 0.0, sin * radius), 0)
            } else {
                let step = attempt - 32;
                let radius = [2.35, 3.75, 5.2][step as usize / 16];
                let azimuth = (step + (index - 1) * 2) % 16;
                let offset = [0.5, 0.25, 0.75, 0.0][phase as usize];
                let angle = (azimuth as f32 + offset) * std::f32::consts::FRAC_PI_8;
                let base =
                    origin + Vec3(libm::cosf(angle) * radius, 0., libm::sinf(angle) * radius);
                let probe = Space::new(base, scale);
                if occupied.iter().any(|other| probe.overlaps(*other)) {
                    continue;
                }
                (base, 0)
            };
            let mut position = Vec3::ZERO;
            if !(self.safe)(
                self.online,
                &base,
                &anchor.facing,
                slot,
                &mut position,
                anchor.id,
            ) || !position.0.is_finite()
                || !position.1.is_finite()
                || !position.2.is_finite()
                || (position.1 - origin.1).abs() > 0.6
                || (self.blocked)(self.graph, &origin, &position)
                || (self.blocked)(self.graph, &(origin + up), &(position + up))
            {
                continue;
            }
            let candidate = Space::new(position, scale);
            if !occupied.iter().any(|other| candidate.overlaps(*other)) {
                return Some(candidate);
            }
        }
        None
    }
}

// This Rust plan, rather than Online's legacy set of IDs, owns the retry
// schedule and the knocked-out/awake observations across frames.
pub(crate) fn checkpoint(
    a: &mut crate::chronicle::checkpoint::Archive,
) -> Result<(), &'static str> {
    unsafe extern "C" {
        #[link_name = "lich_online_online_rust_checkpoint_party"]
        fn current() -> Handle;
    }
    // SAFETY: the fixed tick barrier excludes mutation. The singleton owns
    // the Box returned by lich_regroup_new and never replaces that pointer.
    let plan = unsafe { current().cast::<Plan>().as_mut() }.ok_or("missing regroup plan")?;
    plan.visit(a)
}

impl Plan {
    fn visit(&mut self, a: &mut crate::chronicle::checkpoint::Archive) -> Result<(), &'static str> {
        if a.loading() {
            let mut restored = Self::default();
            a.value(&mut restored)?;
            if let Self::Regrouping {
                next_ms,
                round,
                ref seen_awake,
                ..
            } = restored
                && (!next_ms.is_finite() || round >= 4 || seen_awake.len() > 256)
            {
                return Err("invalid checkpoint party");
            }
            *self = restored;
            Ok(())
        } else {
            a.value(self)
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_regroup_new() -> *mut Plan {
    Box::into_raw(Box::default())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_regroup_free(plan: *mut Plan) {
    // SAFETY: CheckpointParty's unique_ptr releases the original Box once.
    unsafe { drop(Box::from_raw(plan)) };
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_regroup_reset(plan: &mut Plan, enabled: bool) {
    *plan = if enabled {
        Plan::AwaitingCheckpoint
    } else {
        Plan::Idle
    };
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_regroup_pending(plan: &Plan) -> bool {
    !matches!(plan, Plan::Idle)
}

// The native vectors remain alive for the synchronous call. Empty C++
// vectors may have null data pointers, which cannot form a Rust slice.
unsafe fn borrowed<'a, T>(data: *const T, count: usize) -> &'a [T] {
    if count == 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(data, count) }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_regroup_begin(
    plan: &mut Plan,
    anchor: i32,
    players: *const Player,
    count: usize,
) {
    plan.begin(anchor, unsafe { borrowed(players, count) });
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_regroup_due(
    plan: &mut Plan,
    now_ms: f64,
    paused: bool,
    graph: Handle,
    awake: extern "C" fn(Handle, i32) -> bool,
) -> bool {
    plan.due(now_ms, paused, |id| awake(graph, id))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_regroup_plan(
    plan: &mut Plan,
    scene: &Scene,
    players: *const Player,
    player_count: usize,
    bodies: *const Body,
    body_count: usize,
    out: *mut Placement,
) -> usize {
    let players = unsafe { borrowed(players, player_count) };
    let bodies = unsafe { borrowed(bodies, body_count) };
    let moves = plan.placements(scene, players, bodies);
    // Every placement names a distinct current roster member. Native storage
    // has exactly player_count slots, separate from both input vectors.
    if !moves.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(moves.as_ptr(), out, moves.len()) };
    }
    moves.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(id: i32) -> Player {
        Player {
            id,
            position: Vec3::ZERO,
            facing: Vec3(0., 0., 1.),
            scale: 1.,
            main_team: true,
            bot: false,
            avatar: true,
            awake: true,
        }
    }

    extern "C" fn slots(
        _: Handle,
        base: &Vec3,
        _: &Vec3,
        slot: i32,
        out: &mut Vec3,
        _: i32,
    ) -> bool {
        *out = *base + Vec3(slot as f32, 0., 0.);
        true
    }

    fn scene() -> Scene {
        extern "C" fn clear(_: Handle, _: &Vec3, _: &Vec3) -> bool {
            false
        }
        Scene {
            online: std::ptr::null_mut(),
            graph: std::ptr::null_mut(),
            safe: slots,
            blocked: clear,
        }
    }

    #[test]
    fn crowded_checkpoint_uses_gaps_and_restores_a_pending_retry() {
        extern "C" fn narrow(
            _: Handle,
            base: &Vec3,
            _: &Vec3,
            _: i32,
            out: &mut Vec3,
            _: i32,
        ) -> bool {
            // A narrow gap between the engine's original eight spokes,
            // visible in the second phase of the additional probes.
            *out = *base;
            base.0 > 2.0 && base.0 < 2.4 && base.2 > 0.2 && base.2 < 0.3
        }
        let scene = Scene {
            safe: narrow,
            ..scene()
        };
        let party = [player(0), player(1), player(2)];
        let mut plan = Plan::AwaitingCheckpoint;
        plan.begin(0, &party);
        assert!(plan.due(0., false, |_| true));
        assert!(plan.placements(&scene, &party, &[]).is_empty());
        let mut saved = crate::chronicle::checkpoint::Archive::default();
        plan.visit(&mut saved).unwrap();
        // Two players must not claim the one valid gap.
        assert!(plan.due(351., false, |_| true));
        let first = plan.placements(&scene, &party, &[]);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].member, 1);
        plan.visit(&mut saved.into_reader()).unwrap();
        assert!(!plan.due(349., false, |_| true));
        assert!(plan.due(351., false, |id| id != 2));
        assert_eq!(first, plan.placements(&scene, &party, &[]));
        assert_eq!(plan, Plan::Idle);
    }

    #[test]
    fn changed_anchor_cannot_revive_a_newly_downed_pad() {
        extern "C" fn blocked(_: Handle, _: &Vec3, _: &Vec3) -> bool {
            true
        }
        let mut plan = Plan::AwaitingCheckpoint;
        let (mut host, pad, guest) = (player(0), player(3155), player(3159));
        plan.begin(host.id, &[host, pad]);
        assert!(plan.due(0., false, |_| true));
        // Seven bots already took all the free spots. The guest joins later.
        assert!(
            plan.placements(&Scene { blocked, ..scene() }, &[host, pad], &[])
                .is_empty()
        );
        host.awake = false;
        let down = Player {
            awake: false,
            ..pad
        };
        assert!(!plan.due(350., false, |_| false));
        assert!(
            plan.placements(&scene(), &[host, down, guest], &[])
                .is_empty()
        );
        assert!(!lich_regroup_pending(&plan));

        // The next reset must still restore a player who started down.
        lich_regroup_reset(&mut plan, true);
        plan.begin(host.id, &[host, down]);
        assert!(plan.due(400., false, |_| false));
        let moves = plan.placements(&scene(), &[host, down, guest], &[]);
        assert_eq!(moves.len(), 1);
        assert_eq!((moves[0].member, moves[0].anchor), (pad.id, guest.id));
        assert!(!lich_regroup_pending(&plan));
    }

    #[test]
    fn observes_recoveries_between_searches_and_during_dialogue() {
        let host = player(0);
        let pad = Player {
            awake: false,
            ..player(2)
        };
        let bot = Player {
            awake: false,
            bot: true,
            ..player(1)
        };
        let mut plan = Plan::AwaitingCheckpoint;
        plan.begin(0, &[host, pad, bot]);
        assert!(plan.due(10., false, |_| false));
        assert!(!plan.due(30., false, |id| id == 2));
        assert!(!plan.due(359.999, false, |_| false));
        assert!(!plan.due(360., true, |_| false));
        assert!(plan.due(360., false, |_| false));
        let moves = plan.placements(&scene(), &[host, pad, bot], &[]);
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].member, bot.id);
        plan = Plan::AwaitingCheckpoint;
        plan.begin(0, &[host, pad]);
        assert!(!plan.due(400., true, |_| true));
        assert!(!plan.due(401., false, |_| false));
        assert!(!lich_regroup_pending(&plan));
    }

    #[test]
    fn bots_never_anchor_and_teardown_cancels_all_retries() {
        let mut plan = Plan::Idle;
        let host = Player {
            awake: false,
            ..player(0)
        };
        let bot = Player {
            bot: true,
            ..player(1)
        };
        let enemy = Player {
            main_team: false,
            ..player(2)
        };
        let roster = [host, bot, enemy];
        plan.begin(0, &roster);
        assert!(!lich_regroup_pending(&plan));
        lich_regroup_reset(&mut plan, true);
        assert!(!plan.due(20., false, |_| true));
        plan.begin(0, &roster);
        assert!(plan.due(20., false, |_| true));
        assert!(plan.placements(&scene(), &roster, &[]).is_empty());
        assert!(lich_regroup_pending(&plan));
        lich_regroup_reset(&mut plan, false);
        assert!(!plan.due(1000., false, |_| true));
        assert!(!lich_regroup_pending(&plan));
    }

    #[test]
    fn prefers_scripted_anchor_and_reserves_slots_in_id_order() {
        let host = player(0);
        let anchor = Player {
            position: Vec3(4., 1., 0.),
            ..player(7)
        };
        let bot = Player {
            bot: true,
            ..player(9)
        };
        let enemy = Player {
            main_team: false,
            ..player(8)
        };
        let roster = [host, bot, enemy, anchor];
        let mut plan = Plan::AwaitingCheckpoint;
        plan.begin(7, &roster);
        let occupied = [
            Body {
                id: 10,
                position: Vec3(5., 1., 0.),
                scale: 1.,
            },
            Body {
                id: 9,
                position: Vec3(6., 1., 0.),
                scale: 1.,
            },
        ];
        assert!(plan.due(0., false, |_| true));
        let moves = plan.placements(&scene(), &roster, &occupied);
        assert_eq!(
            moves,
            vec![
                Placement {
                    member: 0,
                    anchor: 7,
                    position: Vec3(6., 1., 0.),
                    facing: anchor.facing
                },
                Placement {
                    member: 9,
                    anchor: 7,
                    position: Vec3(7., 1., 0.),
                    facing: anchor.facing
                }
            ]
        );
        assert!(!lich_regroup_pending(&plan));
    }

    #[test]
    fn rejects_drops_and_head_obstructions_before_searching_outer_rings() {
        extern "C" fn ground(
            _: Handle,
            base: &Vec3,
            _: &Vec3,
            slot: i32,
            out: &mut Vec3,
            _: i32,
        ) -> bool {
            *out = if slot > 1 { *base - Vec3::UP } else { *base };
            true
        }
        extern "C" fn wall(_: Handle, from: &Vec3, to: &Vec3) -> bool {
            from.1 > 0. && to.0 == 0.
        }
        let scene = Scene {
            safe: ground,
            blocked: wall,
            ..scene()
        };
        let mut anchor = player(0);
        let spot = scene.find_spot(&anchor, 1., 1, &[], 0).unwrap().position;
        let angle = std::f32::consts::FRAC_PI_4;
        assert_eq!(spot, Vec3(angle.cos() * 1.8, 0., angle.sin() * 1.8));
        anchor.position.2 = f32::NAN;
        assert!(scene.find_spot(&anchor, 1., 1, &[], 0).is_none());
        let origin = Space::new(Vec3::ZERO, 1.);
        assert!(origin.overlaps(Space::new(Vec3(0.89, 1.79, 0.), 1.)));
        assert!(!origin.overlaps(Space::new(Vec3(0., 1.8, 0.), 1.)));
    }
}
