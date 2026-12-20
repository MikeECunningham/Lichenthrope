use lichenthrope::{
    Simulation, Timeline,
    model::*,
    modes::Mode,
    net::{Policy, Rollback},
    ragdoll::{self, CROWN, PELVIS, TAIL},
};

fn impact() -> State {
    let mut s = State::new(Mode::Deathmatch, 42, Arena::training());
    s.actors.clear();
    let mut target = Actor::new(1, false, V::ZERO, Race::Rabbit);
    target.hp = 95;
    s.actors.insert(1, target);
    s.actors
        .insert(3, Actor::new(2, false, V::new(0, 0, -M), Race::Cat));
    s.start();
    s.game.options.respawn_ticks = 300;
    s.strikes.insert(
        3,
        Strike {
            ticks: 1,
            aerial: false,
            gear: Gear::Empty,
        },
    );
    s
}
fn idle() -> Input {
    Input::default()
}
#[test]
fn lethal_impact_is_articulated_checkpointed_and_clears_on_respawn() {
    let mut timeline = Timeline::new(impact());
    let mut hashes = vec![timeline.state().hash()];
    let mut first = None;
    for i in 1..=302 {
        timeline.step(Commands::new());
        let s = timeline.state();
        hashes.push(s.hash());
        if i == 1 {
            assert!(!s.actors[&1].alive());
            let p = s.ragdolls[&1].joints;
            assert!(p[CROWN].y > p[PELVIS].y + M / 3);
            first = Some(p);
        }
        if i == 100 {
            let p = s.ragdolls[&1].joints;
            assert!(p[PELVIS].z > first.unwrap()[PELVIS].z + M / 4);
            assert!(p[PELVIS].y < M / 2);
            assert_ne!(
                p[CROWN] - p[PELVIS],
                first.unwrap()[CROWN] - first.unwrap()[PELVIS]
            );
            assert!(p[..TAIL].iter().all(|v| v.y > 0));
        }
    }
    assert!(timeline.state().actors[&1].alive());
    assert!(timeline.state().ragdolls.is_empty());
    let path = std::env::temp_dir().join(format!("lich-skeleton-{}.ltln", std::process::id()));
    timeline.save(path.to_str().unwrap()).unwrap();
    let mut replay = Timeline::load(path.to_str().unwrap()).unwrap();
    std::fs::remove_file(path).unwrap();
    for at in [1, 7, 66, 300, 241, 0, 240, 302] {
        replay.seek(at).unwrap();
        assert_eq!(replay.state().hash(), hashes[at as usize]);
    }
    assert_eq!(replay.record().verify(false).unwrap(), hashes[302]);
}

#[test]
fn predicted_kill_is_undone_on_late_guard() {
    let s = impact();
    let mut rollback = Rollback::new(s.clone(), 3, 1, 0, Policy::Warn).unwrap();
    let mut expected = Simulation::with_parallel(s, false);
    for _ in 0..14 {
        assert!(rollback.advance(idle()).unwrap());
    }
    assert!(rollback.timeline().state().ragdolls.contains_key(&1));
    for tick in 0..14 {
        let guard = Input {
            action: Action::Guard,
            aim_z: -127,
            ..Input::default()
        };
        rollback.receive(tick, guard).unwrap();
        expected.step(Commands::from([(1, guard), (3, idle())]));
    }
    rollback.reconcile().unwrap();
    assert!(rollback.rollbacks > 0);
    assert!(expected.state().actors[&1].alive());
    assert!(rollback.timeline().state().ragdolls.is_empty());
    assert_eq!(rollback.timeline().state().hash(), expected.state().hash());
}

#[test]
fn parallel_falls_contact_thin_ledge_and_survive_block_reordering() {
    let mut a = impact();
    a.arena.blocks.push(Block {
        min: V::new(-4 * M, 2 * M - 7, -4 * M),
        max: V::new(4 * M, 2 * M, 4 * M),
    });
    for actor in a.actors.values_mut() {
        actor.pos.y = 8 * M;
        actor.hp = 0;
        actor.grounded = false;
        actor.vel = V::new(0, -1600, 0);
    }
    let mut b = a.clone();
    b.arena.blocks.reverse();
    for _ in 0..320 {
        ragdoll::advance(&mut a, false, false);
        ragdoll::advance(&mut b, false, true);
        assert_eq!(a.ragdolls, b.ragdolls);
        for body in a.ragdolls.values() {
            assert!(body.joints[..TAIL].iter().all(|p| p.y >= 2 * M));
        }
    }
    assert!(
        a.ragdolls
            .values()
            .all(|body| body.joints[PELVIS].y < 5 * M / 2)
    );
    a.actors.remove(&1);
    ragdoll::advance(&mut a, false, false);
    assert!(!a.ragdolls.contains_key(&1));
    ragdoll::advance(&mut a, true, false);
    assert_eq!(a.ragdolls[&3].age, 1);
}

#[test]
#[ignore = "requires a local Overgrowth installation"]
fn installed_lengths_and_release_poses_settle_on_every_species() {
    let mut s = impact();
    s.arena.rigs = lichenthrope::scenery::default_arena().unwrap().rigs;
    for race in [Race::Mouse, Race::Rabbit, Race::Cat, Race::Dog, Race::Wolf] {
        assert!(s.arena.rigs.imported(race), "{race:?}");
        let actor = s.actors.get_mut(&1).unwrap();
        actor.race = race;
        actor.hp = 0;
        ragdoll::advance(&mut s, true, false);
        for _ in 0..720 {
            ragdoll::advance(&mut s, false, false);
        }
        let body = &s.ragdolls[&1];
        assert!(body.sleeping(), "{race:?} {}", body.age);
        assert!(body.joints[..TAIL].iter().all(|p| p.y > 0 && p.y < M / 2));
        assert!(
            body.joints[PELVIS].flat().len() < 3 * M / 2,
            "{race:?} {:?} {}",
            body.joints[PELVIS],
            body.age
        );
        let saved = body.clone();
        ragdoll::advance(&mut s, false, false);
        assert_eq!(s.ragdolls[&1], saved);
    }
}

#[test]
fn nonlethal_heavy_impact_recovers_through_a_grounded_stand() {
    let mut s = impact();
    s.actors.get_mut(&1).unwrap().hp = 1000;
    s.strikes.get_mut(&3).unwrap().aerial = true;
    let mut timeline = Timeline::new(s);
    timeline.step(Commands::new());
    let stunned = timeline.state().actors[&1].stunned;
    assert_eq!(stunned, ragdoll::KNOCKDOWN);
    assert!(timeline.state().ragdolls[&1].prone.is_none());
    let mut recovered = None;
    let mut pose_hash = None;
    for _ in 0..stunned {
        timeline.step(Commands::from([(
            1,
            Input {
                action: Action::Jump,
                ..Input::default()
            },
        )]));
        let s = timeline.state();
        let a = &s.actors[&1];
        assert!(a.alive());
        if a.stunned > 0 {
            assert!(a.grounded);
            let b = &s.ragdolls[&1];
            if a.stunned <= ragdoll::STAND {
                let prone = b.prone.expect("stand orientation resolved");
                assert_eq!(*recovered.get_or_insert(prone), prone);
                if a.stunned == ragdoll::STAND {
                    pose_hash = Some((s.tick, s.hash()))
                }
            } else {
                assert!(b.prone.is_none())
            }
        }
    }
    assert!(timeline.state().ragdolls.is_empty());
    let (tick, hash) = pose_hash.unwrap();
    timeline.seek(0).unwrap();
    timeline.seek(tick).unwrap();
    assert_eq!(timeline.state().hash(), hash);
}

#[test]
fn a_falling_survivor_waits_for_a_floor_before_standing() {
    let mut s = impact();
    let a = s.actors.get_mut(&1).unwrap();
    a.hp = 1000;
    a.pos.y = 5 * M;
    a.grounded = false;
    a.stunned = ragdoll::KNOCKDOWN;
    ragdoll::advance(&mut s, false, false);
    s.actors.get_mut(&1).unwrap().stunned = ragdoll::STAND;
    ragdoll::advance(&mut s, false, false);
    assert!(s.ragdolls[&1].prone.is_none());
    assert!(s.actors[&1].stunned > ragdoll::STAND);
}

#[test]
fn longer_mod_recovery_begins_at_impact_without_repeating_the_impulse() {
    let mut standard = impact();
    standard.actors.get_mut(&1).unwrap().stunned = ragdoll::KNOCKDOWN;
    standard.actors.get_mut(&1).unwrap().vel = V::new(90, 0, 0);
    let mut extended = standard.clone();
    extended.actors.get_mut(&1).unwrap().stunned += 87;
    for _ in 0..32 {
        ragdoll::advance(&mut standard, false, false);
        ragdoll::advance(&mut extended, false, false);
        assert_eq!(standard.ragdolls[&1].joints, extended.ragdolls[&1].joints);
        for s in [&mut standard, &mut extended] {
            s.actors.get_mut(&1).unwrap().stunned -= 1;
        }
    }
}

#[test]
fn coincident_falls_exchange_impulses_before_parallel_solves() {
    let mut together = impact();
    let mut a = Actor::new(1, false, V::new(0, 3 * M, 0), Race::Rabbit);
    a.hp = 0;
    a.grounded = false;
    together.actors = std::collections::BTreeMap::from([(1, a.clone()), (3, a)]);
    let mut one = together.clone();
    one.actors.remove(&3);
    let mut other = together.clone();
    other.actors.remove(&1);
    let mut serial = together.clone();
    for _ in 0..30 {
        ragdoll::advance(&mut together, false, true);
        ragdoll::advance(&mut serial, false, false);
        ragdoll::advance(&mut one, false, false);
        ragdoll::advance(&mut other, false, false);
        assert_eq!(serial.ragdolls, together.ragdolls);
    }
    let hips = |s: &State, id| s.ragdolls[&id].joints[PELVIS];
    let pushed = (hips(&together, 1) - hips(&together, 3)).len();
    let apart = (hips(&one, 1) - hips(&other, 3)).len();
    assert!(pushed > apart, "together={pushed} isolated={apart}");
}

#[test]
#[ignore = "requires a local Overgrowth installation"]
fn installed_opposing_high_hits_turn_the_head_in_opposite_directions() {
    let arena = lichenthrope::scenery::default_arena().unwrap();
    let strike = |name: &str| {
        let mut s = impact();
        s.arena.attacks = arena.attacks.clone();
        s.arena.rigs = arena.rigs.clone();
        let m = s.arena.attacks.iter().find(|m| m.name == name).unwrap();
        let actor = s.actors.get_mut(&3).unwrap();
        actor.attack_clip = m.clip.clone();
        actor.attack_duration = m.duration;
        actor.action = Action::Strike;
        actor.cooldown = m.duration - m.impact + 1;
        actor.facing = V::new(0, 0, M);
        s.actors.get_mut(&1).unwrap().guard = 0;
        let mut t = Timeline::new(s);
        t.step(Commands::new());
        let b = &t.state().ragdolls[&1];
        let first = b.joints;
        assert_eq!(b.age, 1);
        let vx = t.state().actors[&1].vel.x;
        for _ in 0..15 {
            t.step(Commands::new());
        }
        let end = t.state().hash();
        t.seek(0).unwrap();
        t.seek(1).unwrap();
        assert_eq!(t.state().ragdolls[&1].joints, first);
        assert_eq!(t.record().verify(false).unwrap(), end);
        assert_eq!(t.record().verify(true).unwrap(), end);
        (vx, first[CROWN].x - first[PELVIS].x)
    };
    let (vx, dx) = strike("roundhouse");
    let (rx, rd) = strike("spinkick");
    assert!(vx > 0 && rx < 0, "root velocities {vx} {rx}");
    assert!(dx > rd + M / 20, "relative crown {dx} {rd}");
}

#[test]
fn projectiles_use_the_contact_position_even_if_the_thrower_is_attacking() {
    let hit = |y| {
        let mut s = impact();
        s.strikes.clear();
        let caster = s.actors.get_mut(&3).unwrap();
        caster.action = Action::Strike;
        caster.cooldown = 10;
        caster.attack_clip = "roundhouse".into();
        s.projectiles.push(Projectile {
            serial: 0,
            owner: 3,
            gear: Gear::Staff,
            pos: V::new(0, y, -850),
            vel: V::new(0, 0, 850),
            ttl: 30,
        });
        let mut t = Timeline::new(s);
        t.step(Commands::new());
        let b = &t.state().ragdolls[&1];
        assert_eq!(t.state().actors[&1].vel, V::new(0, 0, 170));
        b.joints[CROWN].z - b.joints[PELVIS].z
    };
    let high = hit(5 * M / 4);
    let low = hit(M / 2);
    assert!(high > low + M / 30, "high={high} low={low}");
}
