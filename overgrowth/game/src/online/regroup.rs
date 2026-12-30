// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
// Ported from Source/Online/online.cpp, CoopResetRegroup and CoopRegroupSpot.

//! Checkpoint party placement. The host snapshots its eligible roster after the
//! authored checkpoint runs. Only the physics queries and applying the finished
//! moves require native scene objects. A plan never retains pointers to them.

#![forbid(unsafe_code)]
use crate::{movement::Vec3, precision};
use std::{cell::RefCell, collections::BTreeMap};

#[derive(Clone, Copy)]
pub(super) struct Player {
    pub id: i32,
    pub position: Vec3,
    pub facing: Vec3,
    pub scale: f32,
    pub main_team: bool,
    pub bot: bool,
    pub avatar: bool,
    pub awake: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Body {
    pub id: i32,
    pub position: Vec3,
    pub scale: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Placement {
    pub member: i32,
    pub anchor: i32,
    pub position: Vec3,
    pub facing: Vec3,
}

pub(super) struct Scene<'a> {
    pub safe: &'a dyn Fn(Vec3, Vec3, i32, i32) -> Option<Vec3>,
    pub blocked: &'a dyn Fn(Vec3, Vec3) -> bool,
}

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

    fn placements(
        &mut self,
        scene: &Scene<'_>,
        players: &[Player],
        bodies: &[Body],
    ) -> Vec<Placement> {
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

impl Scene<'_> {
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
            let Some(position) = (self.safe)(base, anchor.facing, slot, anchor.id) else {
                continue;
            };
            if !position.0.is_finite()
                || !position.1.is_finite()
                || !position.2.is_finite()
                || (position.1 - origin.1).abs() > 0.6
                || (self.blocked)(origin, position)
                || (self.blocked)(origin + up, position + up)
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

// The online game, its level callbacks and checkpoints run on the same
// simulation thread. No references to actors, the roster or a saved archive
// are retained here. Release the borrow before applying placements, since
// placing an avatar may run more script callbacks.
thread_local! {
    static PARTY: RefCell<Plan> = const { RefCell::new(Plan::Idle) };
}

impl Plan {
    fn reset(&mut self, enabled: bool) {
        *self = if enabled {
            Self::AwaitingCheckpoint
        } else {
            Self::Idle
        };
    }

    fn pending(&self) -> bool {
        !matches!(self, Self::Idle)
    }

    fn validate(&self) -> Result<(), &'static str> {
        if let Self::Regrouping {
            next_ms,
            round,
            seen_awake,
            ..
        } = self
            && (!next_ms.is_finite() || *round >= 4 || seen_awake.len() > 256)
        {
            return Err("invalid checkpoint party");
        }
        Ok(())
    }
}

pub(super) fn reset(enabled: bool) {
    PARTY.with_borrow_mut(|plan| plan.reset(enabled));
}

pub(super) fn pending() -> bool {
    PARTY.with_borrow(Plan::pending)
}

pub(super) fn begin(anchor: i32, players: &[Player]) {
    PARTY.with_borrow_mut(|plan| plan.begin(anchor, players));
}

pub(super) fn due(now_ms: f64, paused: bool, awake: impl Fn(i32) -> bool) -> bool {
    PARTY.with_borrow_mut(|plan| plan.due(now_ms, paused, awake))
}

pub(super) fn placements(scene: &Scene<'_>, players: &[Player], bodies: &[Body]) -> Vec<Placement> {
    PARTY.with_borrow_mut(|plan| plan.placements(scene, players, bodies))
}

/// Load into a temporary so a truncated or corrupt checkpoint cannot
/// replace an in-progress search. Saving visits the live plan in place.
pub fn with_regroup(
    loading: bool,
    visit: impl FnOnce(&mut Plan) -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    if loading {
        let mut restored = Plan::default();
        visit(&mut restored)?;
        restored.validate()?;
        PARTY.set(restored);
        Ok(())
    } else {
        PARTY.with_borrow_mut(visit)
    }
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

    fn scene() -> Scene<'static> {
        Scene {
            safe: &|base, _, slot, _| Some(base + Vec3(slot as f32, 0., 0.)),
            blocked: &|_, _| false,
        }
    }

    #[test]
    fn invalid_or_incomplete_restore_keeps_pending_search() {
        reset(true);
        begin(5, &[player(5), player(6)]);
        let mut bytes = Vec::new();
        with_regroup(false, |plan| {
            bytes = rmp_serde::to_vec(plan).unwrap();
            Ok(())
        })
        .unwrap();
        reset(false);
        with_regroup(true, |plan| {
            *plan = rmp_serde::from_slice(&bytes).unwrap();
            Ok(())
        })
        .unwrap();
        assert!(
            with_regroup(true, |plan| {
                *plan = rmp_serde::from_slice(&bytes).unwrap();
                if let Plan::Regrouping { round, .. } = plan {
                    *round = 4;
                }
                Ok(())
            })
            .is_err()
        );
        assert!(with_regroup(true, |_| Err("truncated")).is_err());
        assert!(due(0., false, |_| true));
        let moves = placements(&scene(), &[player(5), player(6)], &[]);
        assert_eq!(moves.len(), 1);
        assert_eq!((moves[0].member, moves[0].anchor), (6, 5));
        assert!(!pending());
    }

    #[test]
    fn crowded_checkpoint_uses_gaps_and_restores_a_pending_retry() {
        let scene = Scene {
            // A narrow gap between the engine's original eight spokes,
            // visible in the second phase of the additional probes.
            safe: &|base, _, _, _| {
                (base.0 > 2.0 && base.0 < 2.4 && base.2 > 0.2 && base.2 < 0.3).then_some(base)
            },
            ..scene()
        };
        let party = [player(0), player(1), player(2)];
        let mut plan = Plan::AwaitingCheckpoint;
        plan.begin(0, &party);
        assert!(plan.due(0., false, |_| true));
        assert!(plan.placements(&scene, &party, &[]).is_empty());
        let saved = rmp_serde::to_vec(&plan).unwrap();
        // Two players must not claim the one valid gap.
        assert!(plan.due(351., false, |_| true));
        let first = plan.placements(&scene, &party, &[]);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].member, 1);
        plan = rmp_serde::from_slice(&saved).unwrap();
        assert!(!plan.due(349., false, |_| true));
        assert!(plan.due(351., false, |id| id != 2));
        assert_eq!(first, plan.placements(&scene, &party, &[]));
        assert_eq!(plan, Plan::Idle);
    }

    #[test]
    fn changed_anchor_cannot_revive_a_newly_downed_pad() {
        let mut plan = Plan::AwaitingCheckpoint;
        let (mut host, pad, guest) = (player(0), player(3155), player(3159));
        plan.begin(host.id, &[host, pad]);
        assert!(plan.due(0., false, |_| true));
        // Seven bots already took all the free spots. The guest joins later.
        assert!(
            plan.placements(
                &Scene {
                    blocked: &|_, _| true,
                    ..scene()
                },
                &[host, pad],
                &[]
            )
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
        assert!(!plan.pending());

        // The next reset must still restore a player who started down.
        plan.reset(true);
        plan.begin(host.id, &[host, down]);
        assert!(plan.due(400., false, |_| false));
        let moves = plan.placements(&scene(), &[host, down, guest], &[]);
        assert_eq!(moves.len(), 1);
        assert_eq!((moves[0].member, moves[0].anchor), (pad.id, guest.id));
        assert!(!plan.pending());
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
        assert!(!plan.pending());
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
        assert!(!plan.pending());
        plan.reset(true);
        assert!(!plan.due(20., false, |_| true));
        plan.begin(0, &roster);
        assert!(plan.due(20., false, |_| true));
        assert!(plan.placements(&scene(), &roster, &[]).is_empty());
        assert!(plan.pending());
        plan.reset(false);
        assert!(!plan.due(1000., false, |_| true));
        assert!(!plan.pending());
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
        assert!(!plan.pending());
    }

    #[test]
    fn rejects_drops_and_head_obstructions_before_searching_outer_rings() {
        let scene = Scene {
            safe: &|base, _, slot, _| Some(if slot > 1 { base - Vec3::UP } else { base }),
            blocked: &|from, to| from.1 > 0. && to.0 == 0.,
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
