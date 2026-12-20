use lichenthrope::{Simulation, Timeline, model::*, modes::Mode};

fn state() -> State {
    let mut s = State::new(Mode::Sandbox, 74, Arena::training());
    s.actors.get_mut(&1).unwrap().pos = V::ZERO;
    s
}
fn input(held: bool, x: i8) -> Commands {
    Commands::from([(
        1,
        Input {
            x,
            action: if held { Action::Jump } else { Action::Idle },
            ..Default::default()
        },
    )])
}
fn actor(s: &Simulation) -> &Actor {
    &s.state().actors[&1]
}
fn peak(s: State, held: u32) -> i32 {
    let mut sim = Simulation::new(s);
    let mut peak = 0;
    for i in 0..360 {
        sim.step(input(i < held, 0));
        peak = peak.max(actor(&sim).pos.y);
        if actor(&sim).grounded {
            return peak;
        }
    }
    panic!("jump did not land");
}

#[test]
fn full_jump_matches_rabbit_sustain_and_release_cuts_height() {
    let tap = peak(state(), 1);
    let half = peak(state(), 30);
    let full = peak(state(), 360);
    // 5 m/s initial velocity, 0.5s of net +0.2 m/s², then -9.8 m/s²
    // predicts 2.525 + 5.1²/19.6 = 3.852 m, within a tick of integration.
    assert!(
        (M * 378 / 100..M * 390 / 100).contains(&full),
        "full={full}"
    );
    assert!((M * 60 / 100..M * 73 / 100).contains(&tap), "tap={tap}");
    assert!(tap < half && half < full);
    let mut cat = state();
    cat.actors.get_mut(&1).unwrap().race = Race::Cat;
    let short = peak(cat, 360);
    assert!(
        (M * 70 / 100..M * 82 / 100).contains(&short),
        "short={short}"
    );
}

#[test]
fn releasing_burns_sustain_and_holding_cannot_auto_jump() {
    let mut sim = Simulation::new(state());
    sim.step(input(true, 0));
    assert_eq!(actor(&sim).jump_fuel, 59);
    assert_eq!(actor(&sim).jump_cut, 30);
    sim.step(input(false, 0));
    assert_eq!(actor(&sim).jump_fuel, 0);
    assert_eq!(actor(&sim).jump_cut, 29);
    for _ in 0..300 {
        sim.step(input(true, 0));
        assert_eq!(actor(&sim).jump_fuel, 0);
    }
    assert!(actor(&sim).grounded);
    sim.step(input(false, 0));
    sim.step(input(true, 0));
    assert_eq!(actor(&sim).jump_fuel, 59);
}

#[test]
fn airborne_press_requires_wall_and_kicks_outward() {
    let mut s = state();
    let a = s.actors.get_mut(&1).unwrap();
    a.pos.y = 2 * M;
    a.grounded = false;
    let mut empty = Simulation::new(s.clone());
    empty.step(input(true, 0));
    assert!(actor(&empty).vel.y < 0);
    s.arena.blocks.push(Block {
        min: V::new(M / 3, 0, -M),
        max: V::new(2 * M, 6 * M, M),
    });
    let mut sim = Simulation::new(s);
    sim.step(input(true, 0));
    assert!(actor(&sim).vel.x < 0);
    assert!(actor(&sim).vel.y > 0);
    assert_eq!(actor(&sim).jump_fuel, 59);
    sim.step(input(true, 0));
    assert_eq!(actor(&sim).jump_fuel, 58);
}

#[test]
fn ceiling_and_respawn_clear_remaining_jump() {
    let mut s = state();
    s.arena.blocks.push(Block {
        min: V::new(-M, 2 * M, -M),
        max: V::new(M, 3 * M, M),
    });
    let mut sim = Simulation::new(s);
    for _ in 0..8 {
        sim.step(input(true, 0));
        assert!(actor(&sim).pos.y <= M / 4);
    }
    assert_eq!(actor(&sim).jump_fuel, 0);
    assert_eq!(actor(&sim).jump_cut, 0);
    let mut a = actor(&sim).clone();
    a.respawn(V::ZERO);
    assert!(!a.jump_held);
    assert_eq!(a.motion_remainder, V::ZERO);
}

#[test]
fn fractional_air_steering_and_gravity_do_not_depend_on_launch_tick() {
    let mut s = state();
    let a = s.actors.get_mut(&1).unwrap();
    a.pos.y = 12 * M;
    a.grounded = false;
    let mut sim = Simulation::new(s.clone());
    s.tick = 375;
    let mut offset = Simulation::new(s);
    for _ in 0..HZ {
        sim.step(input(false, 127));
        offset.step(input(false, 127));
        assert_eq!(actor(&sim), actor(&offset));
    }
    // A one-second impulse integrates close to exactly 3 horizontal and
    // -9.8 vertical metres per second even though each acceleration is tiny.
    assert_eq!(actor(&sim).vel.x, 3 * M / HZ as i32);
    assert_eq!(actor(&sim).vel.y, -98 * M / (10 * HZ as i32));
    let before = actor(&sim).vel.x;
    sim.step(input(false, 0));
    assert_eq!(actor(&sim).vel.x, before);
}

#[test]
fn per_player_speed_jump_and_gravity_modify_actual_physics() {
    let mut s = state();
    s.rules.traits.base.speed = Some(50);
    let mut sim = Simulation::new(s.clone());
    for _ in 0..24 {
        sim.step(input(false, 127));
    }
    assert!((actor(&sim).vel.x * HZ as i32 - 4 * M).abs() < HZ as i32);
    let full = peak(s.clone(), 360);
    s.rules.traits.base.jump = Some(70);
    let shorter = peak(s.clone(), 360);
    assert!(shorter < full);
    s.rules.traits.base.gravity = Some(160);
    assert!(peak(s.clone(), 360) < shorter);
    s.rules.traits.base.jump = Some(0);
    assert_eq!(peak(s, 360), 0);
}

#[test]
fn mid_jump_restore_carries_fractional_velocity_and_sustain() {
    let mut timeline = Timeline::new(state());
    for _ in 0..21 {
        timeline.step(input(true, 0));
    }
    let checkpoint = timeline.state().clone();
    assert_ne!(checkpoint.actors[&1].motion_remainder.y, 0);
    let serialized = rmp_serde::to_vec(&checkpoint).unwrap();
    let mut restored =
        Simulation::with_parallel(rmp_serde::from_slice(&serialized).unwrap(), false);
    for tick in 21..210 {
        let cmd = input(tick < 55, 0);
        timeline.step(cmd.clone());
        restored.step(cmd);
        assert_eq!(timeline.state(), restored.state());
    }
    timeline.seek(21).unwrap();
    assert_eq!(timeline.state(), &checkpoint);
}

#[test]
fn high_speed_sweep_stops_flush_against_thin_wall_regardless_of_block_order() {
    let mut s = state();
    s.rules.speed = 200;
    s.rules.traits.base.speed = Some(400);
    s.scripts.haste.insert(1, 200);
    for x in [2 * M, M] {
        s.arena.blocks.push(Block {
            min: V::new(x, 0, -M),
            max: V::new(x + 1, 4 * M, M),
        });
    }
    let mut alt = s.clone();
    alt.arena.blocks.reverse();
    let mut sim = Simulation::new(s);
    let mut other = Simulation::new(alt);
    let cmd = Commands::from([(
        1,
        Input {
            x: 127,
            action: Action::Dodge,
            ..Default::default()
        },
    )]);
    sim.step(cmd.clone());
    other.step(cmd);
    assert_eq!(actor(&sim), actor(&other));
    assert_eq!(actor(&sim).pos.x, M - M / 3);
    assert_eq!(actor(&sim).vel.x, 0);
}

fn ledge(height: i32) -> State {
    let mut s = state();
    s.arena.blocks.truncate(1);
    s.arena.blocks.push(Block {
        min: V::new(2 * M, 0, -4 * M),
        max: V::new(7 * M, height, 4 * M),
    });
    s
}
fn catch() -> Simulation {
    let mut sim = Simulation::new(ledge(5 * M));
    for _ in 0..200 {
        sim.step(input(true, 127));
        if actor(&sim).parkour.grip.is_some() {
            return sim;
        }
    }
    panic!("failed to catch five metre wall");
}

#[test]
fn holding_jump_runs_then_climbs_a_five_metre_wall_and_restores_mid_mantle() {
    let mut s = ledge(5 * M);
    let mut normal = Timeline::new(s.clone());
    s.arena.blocks.reverse();
    let mut reversed = Simulation::with_parallel(s, false);
    let mut run = false;
    let mut caught = false;
    let mut climbing = None;
    let mut finished = false;
    for tick in 0..240 {
        let cmd = input(true, 127);
        normal.step(cmd.clone());
        reversed.step(cmd);
        let a = &normal.state().actors[&1];
        assert_eq!(a, actor(&reversed), "different block order at {tick}");
        run |= a.parkour.wall.is_some();
        if let Some(g) = a.parkour.grip {
            caught = true;
            if g.mantle == 18 {
                climbing = Some((normal.state().tick, normal.state().hash()))
            }
            assert!(
                a.pos.y >= 5 * M || a.pos.x <= 2 * M - M / 3,
                "entered platform"
            );
        }
        if a.grounded && tick > 1 {
            assert!(a.pos.x > 2 * M);
            assert_eq!(a.pos.y, 5 * M);
            assert_eq!(a.parkour, Parkour::default());
            finished = true;
            break;
        }
    }
    assert!(run && caught && finished);
    let end = normal.state().hash();
    let (tick, hash) = climbing.unwrap();
    normal.seek(tick).unwrap();
    assert_eq!(normal.state().hash(), hash);
    let bytes = rmp_serde::to_vec(normal.state()).unwrap();
    let mut resumed = Simulation::new(rmp_serde::from_slice(&bytes).unwrap());
    while resumed.state().tick < normal.end() {
        resumed.step(input(true, 127));
    }
    assert_eq!(resumed.state().hash(), end);
}

#[test]
fn hanging_can_shimmy_but_stops_at_edge_and_drops_on_crouch() {
    let mut sim = catch();
    for _ in 0..40 {
        sim.step(Commands::new());
    }
    let start = actor(&sim).pos;
    for _ in 0..300 {
        sim.step(Commands::from([(
            1,
            Input {
                z: 127,
                ..Default::default()
            },
        )]));
    }
    let a = actor(&sim);
    assert!(a.parkour.grip.is_some());
    assert!(a.pos.z > start.z + 3 * M && a.pos.z <= 4 * M - M / 3);
    assert_eq!(a.pos.y, start.y);
    sim.step(Commands::from([(
        1,
        Input {
            action: Action::Crouch,
            ..Default::default()
        },
    )]));
    assert!(actor(&sim).parkour.grip.is_none());
    for _ in 0..30 {
        sim.step(input(true, 127));
        assert_eq!(actor(&sim).jump_fuel, 0);
        assert!(actor(&sim).parkour.grip.is_none());
    }
    assert!(actor(&sim).pos.y < start.y);
}
#[test]
fn jumping_away_from_a_grip_or_a_wall_needs_a_fresh_button() {
    let mut sim = catch();
    sim.step(input(true, -127));
    assert!(actor(&sim).parkour.grip.is_some());
    sim.step(Commands::new());
    sim.step(input(true, -127));
    let a = actor(&sim);
    assert!(a.parkour.grip.is_none());
    assert!(a.vel.x < 0 && a.vel.y > 0);
    assert_eq!(a.jump_fuel, 59);
}

#[test]
fn headroom_and_platform_depth_prevent_unsafe_grabs() {
    let mut low = ledge(5 * M);
    low.arena.blocks.push(Block {
        min: V::new(2 * M, 6 * M, -4 * M),
        max: V::new(7 * M, 11 * M, 4 * M),
    });
    let mut thin = ledge(5 * M);
    thin.arena.blocks[1].max.x = 2 * M + M / 5;
    for s in [thin, low, ledge(9 * M)] {
        let mut sim = Simulation::new(s);
        for _ in 0..240 {
            sim.step(input(true, 127));
            assert!(actor(&sim).parkour.grip.is_none());
        }
        assert!(actor(&sim).grounded);
        assert_eq!(actor(&sim).pos.y, 0);
    }
}

#[test]
fn wall_run_tracks_contact_and_expires_without_hovering() {
    let mut s = ledge(12 * M);
    s.arena.blocks[1].max.z = 20 * M;
    let mut sim = Simulation::new(s);
    let mut running_ticks = 0;
    let mut spent = false;
    for _ in 0..240 {
        sim.step(Commands::from([(
            1,
            Input {
                x: 90,
                z: 90,
                action: Action::Jump,
                ..Default::default()
            },
        )]));
        let a = actor(&sim);
        if let Some(n) = a.parkour.wall {
            running_ticks += 1;
            assert_eq!(n, V::new(-M, 0, 0));
            assert_eq!(a.vel.x, 0);
            assert!(a.vel.z > 0);
        }
        spent |= a.parkour.wall_spent;
    }
    assert!(spent && running_ticks > 10 && running_ticks <= HZ);
    assert!(actor(&sim).grounded);
    assert_eq!(actor(&sim).parkour, Parkour::default());
}
