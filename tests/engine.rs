use lichenthrope::{
    model::*,
    modes::Mode,
    net::{HEARTBEAT, Link, Policy, Rollback},
    *,
};
use std::{collections::BTreeMap, fs, net::UdpSocket};

fn game() -> State {
    State::new(Mode::Deathmatch, 727, Arena::training())
}
fn buttons(t: Tick) -> Input {
    let code = rng(302, t / 23, 1, 0);
    Input {
        x: code as i8,
        z: (code >> 8) as i8,
        aim_x: ((code >> 16) as i8),
        aim_z: (code >> 24) as i8,
        action: match t % 79 {
            0 => Action::Jump,
            55 => Action::Throw,
            20 => Action::Strike,
            10..=16 => Action::Guard,
            _ => Action::Idle,
        },
    }
}
fn script(t: Tick) -> Commands {
    Commands::from([(1, buttons(t))])
}

#[test]
fn save_seek_branch_reject_corruption() {
    let mut t = Timeline::new(game());
    let mut trace = vec![t.state().hash()];
    for tick in 0..1003 {
        let mut c = script(tick);
        c.insert(2, buttons(tick + 20));
        t.step(c);
        assert!(
            !t.inputs_at(tick).contains_key(&2),
            "bot commands must not be persisted"
        );
        trace.push(t.state().hash())
    }
    let path = format!(
        "{}/timeline-test-{}.ltln",
        std::env::temp_dir().display(),
        std::process::id()
    );
    t.save(&path).unwrap();
    let mut replay = Timeline::load(&path).unwrap();
    assert_eq!(replay.record().checkpoints().count(), 5);
    let record = Recording::read(&path).unwrap();
    assert_eq!(record.verify(false).unwrap(), trace[1003]);
    for i in [99, 232, 700, 750, 999, 1003, 0, 1, 241, 481, 483, 500] {
        replay.seek(i).unwrap();
        assert_eq!(replay.state().hash(), trace[i as usize]);
    }
    assert!(replay.seek(1004).is_err());
    replay.step(Commands::new());
    assert_eq!(replay.end(), 501);
    assert_eq!(replay.record().checkpoints().count(), 3);
    replay.save(&path).unwrap();
    assert_eq!(Timeline::load(&path).unwrap().state(), replay.state());
    let mut data = fs::read(&path).unwrap();
    let mid = data.len() / 2;
    data[mid] ^= 1;
    fs::write(&path, data).unwrap();
    assert!(Timeline::load(&path).is_err());
    fs::remove_file(path).unwrap();
}

#[test]
fn corrected_inputs_match_direct_run_with_loss_reordering_and_gaps() {
    for delay in [0, 2, 8] {
        let mut rb = Rollback::new(game(), 1, 3, delay, Policy::Warn).unwrap();
        let mut s = game();
        s.actors.get_mut(&3).unwrap().bot = false;
        let mut expected = Simulation::with_parallel(s, false);
        let mut pending = BTreeMap::<Tick, Vec<(Tick, Input)>>::new();
        for t in 0..600 {
            let src = t + u64::from(delay);
            pending
                .entry(t + (rng(423, t, 3, 1) % 19))
                .or_default()
                .push((src, buttons(t + 45)));
            // One redundant copy. Many originals arrive after later commands.
            pending
                .entry(t + 30)
                .or_default()
                .push((src, buttons(t + 45)));
            for (at, input) in pending.remove(&t).unwrap_or_default() {
                rb.receive(at, input).unwrap()
            }
            assert!(rb.advance(buttons(t)).unwrap());
            let cmds = if let Some(k) = t.checked_sub(u64::from(delay)) {
                Commands::from([(1, buttons(k)), (3, buttons(k + 45))])
            } else {
                Commands::new()
            };
            expected.step(cmds);
        }
        for (at, input) in pending.into_values().flatten() {
            rb.receive(at, input).unwrap()
        }
        rb.reconcile().unwrap();
        assert!(rb.rollbacks > 0);
        assert_eq!(rb.confirmed(), 600);
        assert_eq!(rb.timeline().state().hash(), expected.state().hash());
        assert_eq!(rb.heartbeat(600).unwrap(), expected.state().hash());
    }
}
#[test]
fn checksum_ignores_speculation_and_stall_retains_history() {
    let mut rb = Rollback::new(game(), 1, 3, 0, Policy::Warn).unwrap();
    for i in 0..net::MAX_ROLLBACK {
        assert!(rb.advance(buttons(i)).unwrap())
    }
    assert!(!rb.advance(buttons(100)).unwrap());
    assert_eq!(rb.confirmed(), 0);
    assert!(rb.heartbeat(HEARTBEAT).is_none());
    for t in 0..HEARTBEAT {
        rb.receive(t, buttons(t)).unwrap()
    }
    assert!(rb.receive(5, Input::default()).is_err());
    while rb.timeline().end() < HEARTBEAT {
        assert!(rb.advance(Input::default()).unwrap())
    }
    assert!(rb.check(HEARTBEAT, [0; 32]));
    assert!(rb.notice().contains("DESYNC"));
}
fn pair() -> (Link, Link) {
    let x = UdpSocket::bind("127.0.0.1:0").unwrap();
    let y = UdpSocket::bind("127.0.0.1:0").unwrap();
    let a = x.local_addr().unwrap().to_string();
    let b = y.local_addr().unwrap().to_string();
    drop((x, y));
    (
        Link::open(&a, &b, true, game(), 2).unwrap(),
        Link::open(&b, &a, false, game(), 2).unwrap(),
    )
}
#[test]
fn udp_exchange_real_sockets_converge() {
    let (mut a, mut b) = pair();
    for t in 0..850 {
        a.update(buttons(t)).unwrap();
        if (100..138).contains(&t) {
            continue;
        }
        b.update(buttons(t * 2)).unwrap();
        if (250..288).contains(&t) {
            b.update(buttons(t + 7)).unwrap()
        }
    }
    for _ in 0..30 {
        a.update(Input::default()).unwrap();
        b.update(Input::default()).unwrap()
    }
    assert!(
        a.rollback().verified >= 720 && b.rollback().verified >= 720,
        "{} {}",
        a.status(),
        b.status()
    );
    assert_eq!(a.notice(), "");
    assert_eq!(b.notice(), "");
    assert!(a.sent < 145000 && b.sent < 145000);
    let tick = a.rollback().confirmed().min(b.rollback().confirmed());
    for i in 0..tick {
        assert_eq!(
            a.timeline().inputs_at(i),
            b.timeline().inputs_at(i),
            "tick {i}"
        )
    }
}
#[test]
fn simultaneous_final_attacks_trade() {
    let mut s = game();
    s.actors.clear();
    for (id, x) in [(1, -M / 2), (2, M / 2)] {
        let mut a = Actor::new(id as u16, false, V::new(x, 0, 0), Race::Rabbit);
        a.facing = V::new(-2 * x, 0, 0);
        a.hp = 100;
        s.actors.insert(id, a);
    }
    let mut sim = Simulation::new(s);
    sim.step(Commands::from([
        (
            1,
            Input {
                action: Action::Strike,
                ..Default::default()
            },
        ),
        (
            2,
            Input {
                action: Action::Strike,
                ..Default::default()
            },
        ),
    ]));
    for _ in 0..13 {
        sim.step(Commands::new());
    }
    for a in sim.state().actors.values() {
        assert!(!a.alive());
        assert_eq!(a.kills, 1);
        assert_eq!(a.deaths, 1)
    }
}
#[test]
fn contested_pickup_neither_wins() {
    let mut s = game();
    s.actors.retain(|id, _| *id < 3);
    s.items = vec![(V::ZERO, Gear::Staff)];
    for (&id, a) in &mut s.actors {
        a.bot = false;
        a.pos = V::new(if id == 1 { -M } else { M }, 0, 0)
    }
    let mut sim = Simulation::new(s);
    sim.step(
        (1..=2)
            .map(|i| {
                (
                    i,
                    Input {
                        action: Action::Interact,
                        ..Default::default()
                    },
                )
            })
            .collect(),
    );
    assert!(sim.state().actors.values().all(|a| a.gear == Gear::Empty));
    assert_eq!(sim.state().items, [(V::ZERO, Gear::Staff)]);
}
#[test]
fn multi_worker_matches_single_worker_large_roster() {
    let mut initial = game();
    for i in 5..=24 {
        let a = Actor::new(
            (1 + i % 2) as Team,
            true,
            V::new(
                ((i / 2) as i32 - 7) * M,
                0,
                if i % 2 == 0 { 4 * M } else { -4 * M },
            ),
            Race::Rabbit,
        );
        initial.actors.insert(i, a);
    }
    let mut parallel = Simulation::new(initial.clone());
    let mut serial = Simulation::with_parallel(initial, false);
    for tick in 0..180 {
        serial.step(script(tick));
        parallel.step(script(tick));
        assert_eq!(
            serial.state().hash(),
            parallel.state().hash(),
            "divergence on tick {tick}"
        );
    }
}

fn mesh() -> net::Party {
    let sockets: Vec<_> = (0..3)
        .map(|_| UdpSocket::bind("127.0.0.1:0").unwrap())
        .collect();
    let seats = [vec![2, 1], vec![3], vec![4]];
    net::Party(
        sockets
            .iter()
            .zip(seats)
            .map(|(s, seats)| net::Machine {
                address: s.local_addr().unwrap().to_string(),
                seats,
            })
            .collect(),
    )
}
fn run_party(links: &mut [Link], offset: Tick) {
    for tick in 0..557 {
        for (k, link) in links.iter_mut().enumerate() {
            if k == 2 && (120..210).contains(&tick) {
                continue;
            }
            let frame = match k {
                0 => Commands::from([(1, buttons(tick)), (2, buttons(tick + 16))]),
                _ => Commands::from([(k as u32 + 2, buttons(tick * 3 + k as u64))]),
            };
            link.update_frame(frame).unwrap();
        }
    }
    let at = links
        .iter()
        .map(|l| l.rollback().confirmed())
        .min()
        .unwrap();
    for link in links.iter() {
        assert!(
            link.rollback().verified >= offset + 360,
            "{}",
            link.status()
        );
        assert_eq!(link.notice(), "");
        for t in 0..at {
            assert_eq!(
                links[0].timeline().inputs_at(t),
                link.timeline().inputs_at(t)
            )
        }
    }
}
#[test]
fn three_machine_split_screen_resume_at_partial_checkpoint() {
    let party = mesh();
    let mut links: Vec<_> = (0..3)
        .map(|n| Link::start(party.clone(), n, game(), 3).unwrap())
        .collect();
    run_party(&mut links, 0);
    let file = format!(
        "{}/resume-test-{}.ltln",
        std::env::temp_dir().display(),
        std::process::id()
    );
    links[0].save_confirmed(&file).unwrap();
    let tick = links[0].rollback().confirmed();
    let original = Recording::read(&file).unwrap();
    assert_eq!(tick, original.end());
    assert_eq!(
        original.verify(false).unwrap(),
        Timeline::load(&file).unwrap().state().hash()
    );
    drop(links);
    let party = mesh();
    let mut links: Vec<_> = (0..3)
        .map(|n| Link::resume(party.clone(), n, Timeline::load(&file).unwrap(), 3).unwrap())
        .collect();
    run_party(&mut links, tick);
    links[0].save_confirmed(&file).unwrap();
    let through = Timeline::load(&file).unwrap();
    assert_eq!(
        through.record().verify(false).unwrap(),
        through.state().hash()
    );
    fs::remove_file(file).unwrap();
}
#[test]
fn genesis_mismatch_is_rejected_before_play() {
    let party = mesh();
    let mut s = game();
    let mut a = Link::start(party.clone(), 0, s.clone(), 3).unwrap();
    s.seed += 1;
    let mut b = Link::start(party, 1, s, 3).unwrap();
    let mut mismatch = false;
    for _ in 0..25 {
        if a.update(Input::default())
            .and_then(|_| b.update(Input::default()))
            .is_err()
        {
            mismatch = true;
            break;
        }
    }
    assert!(mismatch);
    assert_eq!(a.timeline().end() + b.timeline().end(), 0);
}
#[test]
fn shop_replay_uses_previous_tier_and_no_external_catalog() {
    let mut s = State::new(Mode::Survival, 77, Arena::training());
    s.rules.progression = true;
    let a = s.actors.get_mut(&1).unwrap();
    a.xp = 250;
    let mut t = Timeline::new(s);
    let buy = Commands::from([(
        1,
        Input {
            action: Action::BuyGear,
            ..Default::default()
        },
    )]);
    t.step(buy.clone());
    t.step(buy);
    assert_eq!(t.state().actors[&1].xp, 0);
    assert_eq!(t.state().actors[&1].gear, Gear::Dagger);
    assert_eq!(t.record().verify(false).unwrap(), t.state().hash());
    t.seek(0).unwrap();
    t.step(Commands::from([(
        1,
        Input {
            action: Action::BuyArmor,
            ..Default::default()
        },
    )]));
    assert_eq!(t.state().actors[&1].armor, 10);
    assert_eq!(t.record().verify(true).unwrap(), t.state().hash());
}

fn force_mismatch(policy: Policy) -> Rollback {
    let mut rb = Rollback::new(game(), 1, 3, 0, policy).unwrap();
    for tick in 0..HEARTBEAT {
        rb.receive(tick, Input::default()).unwrap();
        rb.advance(Input::default()).unwrap();
    }
    assert!(rb.check(HEARTBEAT, [1; 32]));
    rb
}
#[test]
fn quiet_policy_does_not_show_the_hud() {
    assert!(force_mismatch(Policy::Log).notice().is_empty());
}
#[test]
#[should_panic(expected = "DESYNC at tick 120")]
fn strict_desync_policy_is_fatal() {
    force_mismatch(Policy::Crash);
}

fn timed_win() -> State {
    let mut s = game();
    s.game.options.time_limit = 127;
    s.game.options.rounds = 1;
    s.game.scores.insert(1, 2);
    s
}

#[test]
fn final_checksum_and_save_exclude_predicted_suffix() {
    let mut r = Rollback::new(timed_win(), 1, 3, 0, Policy::Warn).unwrap();
    for t in 0..156 {
        if t < 123 {
            r.receive(t, Input::default()).unwrap();
        }
        assert!(r.advance(buttons(t)).unwrap());
    }
    assert_eq!(r.finished(), None);
    assert!(r.timeline().state().game.winner.is_some());
    assert!(r.heartbeat(127).is_none());
    for t in 123..127 {
        r.receive(t, buttons(t)).unwrap();
    }
    r.reconcile().unwrap();
    assert_eq!(r.timeline().end(), 127);
    assert_eq!(r.finished(), Some(127));
    assert_eq!(r.timeline().record().cues().get(&127), Some(&Cue::Finish));
    assert!(!r.advance(buttons(161)).unwrap());
    assert!(r.check(120, r.heartbeat(120).unwrap()));
    assert!(r.check(127, r.timeline().state().hash()));
    assert_eq!(r.verified, 127);
    assert_eq!(r.notice(), "");
}

#[test]
fn both_sockets_acknowledge_the_last_partial_second() {
    let x = UdpSocket::bind("127.0.0.1:0").unwrap();
    let y = UdpSocket::bind("127.0.0.1:0").unwrap();
    let a = x.local_addr().unwrap().to_string();
    let b = y.local_addr().unwrap().to_string();
    drop((x, y));
    let mut left = Link::open(&a, &b, true, timed_win(), 2).unwrap();
    let mut right = Link::open(&b, &a, false, timed_win(), 2).unwrap();
    for t in 0..300 {
        left.update(buttons(t)).unwrap();
        if !(115..143).contains(&t) {
            right.update(buttons(t + 6)).unwrap();
        }
    }
    for side in [&left, &right] {
        assert_eq!(side.rollback().verified, 127);
        assert_eq!(side.timeline().end(), 127);
        assert!(side.notice().is_empty());
    }
    assert_eq!(left.timeline().state(), right.timeline().state());
}

#[test]
fn late_dodge_overturns_a_predicted_victory() {
    let mut s = game();
    s.game.options.limit = 1;
    s.game.options.rounds = 1;
    s.actors.clear();
    for (id, x) in [(1, -M / 2), (2, M / 2)] {
        let mut a = Actor::new(id as u16, false, V::new(x, 0, 0), Race::Rabbit);
        a.facing = V::new(-2 * x, 0, 0);
        a.hp = 100;
        s.actors.insert(id, a);
    }
    s.strikes.insert(
        1,
        Strike {
            ticks: 1,
            aerial: false,
            gear: Gear::Empty,
        },
    );
    let mut r = Rollback::new(s, 1, 2, 0, Policy::Warn).unwrap();
    r.advance(Input::default()).unwrap();
    assert_eq!(r.timeline().state().game.winner, Some(1));
    assert_eq!(r.timeline().record().cues().get(&1), Some(&Cue::Finish));
    assert_eq!(r.finished(), None);
    r.receive(
        0,
        Input {
            action: Action::Dodge,
            ..Input::default()
        },
    )
    .unwrap();
    r.reconcile().unwrap();
    assert_eq!(r.timeline().state().game.winner, None);
    assert_eq!(r.finished(), None);
    assert!(r.timeline().state().actors[&2].alive());
    assert!(r.timeline().record().cues().is_empty());
    assert!(r.advance(Input::default()).unwrap());
}
