//! Match reducers are exercised directly to set up simultaneous arrivals
//! and defeat batches that are difficult to synthesize through movement.
use lichenthrope::{model::*, modes::*};

fn make(mode: Mode) -> State {
    State::new(mode, 9182, Arena::training())
}
fn step(s: &mut State, batch: &[(Id, Id)]) {
    let deaths: Vec<_> = batch
        .iter()
        .map(|&(k, v)| {
            let a = s.actors.get_mut(&v).unwrap();
            a.hp = 0;
            Death {
                victim: v,
                killer: Some(k),
                pos: a.pos,
            }
        })
        .collect();
    s.tick += 1;
    advance(s, &deaths);
}
fn at(s: &mut State, id: Id, pos: V) {
    s.actors.get_mut(&id).unwrap().pos = pos;
}

#[test]
fn every_mode_restores_its_objectives() {
    for mode in ALL {
        let mut s = make(mode);
        step(&mut s, &[]);
        let bytes = rmp_serde::to_vec(&s).unwrap();
        let mut replay: State = rmp_serde::from_slice(&bytes).unwrap();
        step(&mut s, &[]);
        step(&mut replay, &[]);
        assert_eq!(s, replay, "{mode:?}");
        assert_eq!(markers(&s), markers(&replay));
        for &id in s.actors.keys() {
            assert_eq!(objective(&s, id), objective(&replay, id));
        }
    }
}

#[test]
fn mutual_kills_at_limit_do_not_pick_a_winner_by_iteration_order() {
    let mut a = make(Mode::Deathmatch);
    a.game.options.limit = 1;
    let mut b = a.clone();
    step(&mut a, &[(3, 1), (1, 3)]);
    step(&mut b, &[(1, 3), (3, 1)]);
    assert_eq!(a, b);
    assert_eq!(a.game.winner, None);
    step(&mut a, &[(2, 4)]);
    assert_eq!(a.game.winner, Some(1));
}
#[test]
fn capture_and_return_credits_are_exclusive() {
    let mut s = make(Mode::Ctf);
    let their = s.arena.spawn(2);
    let ours = s.arena.spawn(1);
    at(&mut s, 1, their);
    at(&mut s, 2, their);
    step(&mut s, &[]);
    let carrier = s.game.flags[&2].carrier.unwrap();
    assert_eq!(speed_percent(&s, carrier), 80);
    assert_eq!(jump_percent(&s, carrier), 85);
    at(&mut s, carrier, ours);
    step(&mut s, &[]);
    assert_eq!(s.game.scores[&1], 1);
    assert_eq!(s.game.flags[&2].carrier, None);
    assert_eq!(s.game.captures[&carrier], 1);
    step(&mut s, &[]);
    let carrier = s.game.flags[&2].carrier.unwrap();
    at(&mut s, carrier, V::ZERO);
    step(&mut s, &[(3, carrier)]);
    assert!(s.game.flags[&2].dropped);
    s.game.options.flag_return = 5;
    at(&mut s, 3, V::ZERO);
    at(&mut s, 4, V::ZERO);
    for _ in 0..4 {
        step(&mut s, &[]);
    }
    assert_eq!(s.game.flags[&2].pos, their);
    assert_eq!(s.game.returns[&3], 1);
    assert_eq!(s.game.returns[&4], 1);
}
#[test]
fn blade_claim_is_seeded_and_excludes_wolves() {
    let mut s = make(Mode::Blade);
    let center = s.game.flags[&0].pos;
    for id in 1..=4 {
        at(&mut s, id, center);
    }
    s.actors.get_mut(&2).unwrap().race = Race::Wolf;
    let mut b = s.clone();
    step(&mut s, &[]);
    step(&mut b, &[]);
    let id = s.game.blade.unwrap();
    assert_eq!(s.game.blade, b.game.blade);
    assert_ne!(id, 2);
    s.tick = HZ as u64 - 1;
    step(&mut s, &[]);
    assert_eq!(s.game.scores[&s.actors[&id].team], 1);
    assert_eq!(s.game.scores.values().sum::<i32>(), 1);
}
#[test]
fn assault_defenders_disarm_on_the_last_fuse_tick() {
    let mut s = make(Mode::Assault);
    s.game.options.arm_ticks = 2;
    s.game.options.disarm_ticks = 2;
    s.game.options.fuse_ticks = 2;
    step(&mut s, &[]);
    let id = s.game.flags[&1].carrier.unwrap();
    let target = s.arena.spawn(2);
    at(&mut s, id, target);
    step(&mut s, &[]);
    step(&mut s, &[]);
    assert_eq!(s.game.flags[&1].armed_at, Some(2));
    let mut defended = s.clone();
    at(&mut defended, id, V::ZERO);
    for _ in 0..2 {
        step(&mut defended, &[]);
        step(&mut s, &[]);
    }
    assert_eq!(s.game.scores[&1], 1);
    assert_eq!(defended.game.scores[&1], 0);
    assert_eq!(defended.game.flags[&1].pos, s.arena.spawn(1));
}
#[test]
fn hill_moves_after_full_interval_and_only_scores_uncontested() {
    let mut s = make(Mode::Hill);
    s.game.options.hill_interval = 2 * HZ;
    at(&mut s, 1, V::ZERO);
    at(&mut s, 3, V::ZERO);
    s.tick = HZ as u64 - 1;
    step(&mut s, &[]);
    assert!(s.game.zones[0].contested);
    assert_eq!(s.game.scores[&1], 0);
    at(&mut s, 3, V::new(0, 0, -6 * M));
    s.tick = 2 * HZ as u64 - 1;
    step(&mut s, &[]);
    assert_eq!(s.game.scores[&1], 1);
    step(&mut s, &[]);
    assert_eq!(s.game.hill, 1);
}
#[test]
fn contested_territory_pauses_and_resumes() {
    let mut s = make(Mode::Territories);
    s.game.options.capture_ticks = 2;
    at(&mut s, 1, V::ZERO);
    step(&mut s, &[]);
    at(&mut s, 3, V::ZERO);
    step(&mut s, &[]);
    assert_eq!(s.game.zones[0].ticks, 1);
    at(&mut s, 3, V::new(0, 0, -6 * M));
    step(&mut s, &[]);
    assert_eq!(s.game.zones[0].owner, 1);
    s.tick = HZ as u64 - 1;
    step(&mut s, &[]);
    assert_eq!(s.game.scores[&1], 1);
}
#[test]
fn wolf_passes_to_killer_after_delay_and_restores_the_victim() {
    let mut s = make(Mode::Juggernaut);
    let old = s.game.juggernaut.unwrap();
    let new = if old == 1 { 2 } else { 1 };
    assert_eq!(s.actors[&old].race, Race::Wolf);
    step(&mut s, &[(new, old)]);
    assert_eq!(s.game.juggernaut, None);
    assert_eq!(s.actors[&old].race, Race::Rabbit);
    assert_eq!(s.game.scores[&s.actors[&new].team], 1);
    s.tick = 3 * HZ as u64;
    step(&mut s, &[]);
    assert_eq!(s.game.juggernaut, Some(new));
    assert_eq!(s.actors[&new].race, Race::Wolf);
}
#[test]
fn infection_never_chains_through_a_simultaneous_death() {
    let mut s = make(Mode::Infection);
    let zombie = s
        .actors
        .iter()
        .find(|(_, a)| a.team == 2)
        .map(|(&id, _)| id)
        .unwrap();
    let humans: Vec<_> = s
        .actors
        .keys()
        .copied()
        .filter(|&id| id != zombie)
        .collect();
    let mut b = s.clone();
    step(&mut s, &[(zombie, humans[0]), (humans[0], humans[1])]);
    step(&mut b, &[(humans[0], humans[1]), (zombie, humans[0])]);
    assert_eq!(s, b);
    assert_eq!(s.actors[&humans[0]].team, 2);
    assert_eq!(s.actors[&humans[1]].team, 1);
}
#[test]
fn symmetric_conversion_protects_exactly_one_last_player() {
    let mut s = make(Mode::Infection);
    let opts = MatchOptions {
        symmetric: true,
        protect_last: true,
        ..s.game.options.clone()
    };
    configure(&mut s, opts);
    let mut other = s.clone();
    step(&mut s, &[(1, 3), (2, 4)]);
    step(&mut other, &[(2, 4), (1, 3)]);
    assert_eq!(s, other);
    assert_eq!(s.actors.values().filter(|a| a.team == 2).count(), 1);
    assert_eq!(s.game.winner, None);
}
#[test]
fn vip_succession_charges_one_point_only_for_a_vip() {
    let mut s = make(Mode::Vip);
    let vip = s.game.vips[&2];
    step(&mut s, &[(1, vip)]);
    assert_ne!(s.game.vips[&2], vip);
    assert_eq!(s.game.scores[&1], 1);
}
#[test]
fn arena_resets_round_and_crowns_majority() {
    let mut s = make(Mode::Arena);
    step(&mut s, &[(1, 3), (1, 4)]);
    assert_eq!(s.game.round, 2);
    assert!(s.actors.values().all(Actor::alive));
    step(&mut s, &[(1, 3), (1, 4)]);
    assert_eq!(s.game.winner, Some(1));
}
#[test]
fn survival_budget_and_wave_cadence() {
    assert_eq!(waves_for_battery(1), 1);
    assert_eq!(waves_for_battery(2), 2);
    assert_eq!(waves_for_battery(4), 3);
    assert_eq!(waves_for_battery(15), 4);
    assert_eq!(plan_wave(7, 1, 1, 1), vec![(Race::Mouse, Gear::Empty)]);
    assert_eq!(plan_wave(7, 1, 1, 2), vec![(Race::Rabbit, Gear::Empty)]);
    for n in 1..=3 {
        for wave in 1..=waves_for_battery(n) {
            assert!(
                plan_wave(956, n, wave, 8)
                    .iter()
                    .all(|(r, g)| matches!(r, Race::Mouse | Race::Rabbit) && *g == Gear::Empty)
            );
        }
    }
    let mut s = make(Mode::Survival);
    let enemy = *s.actors.keys().next_back().unwrap();
    step(&mut s, &[(1, enemy)]);
    assert_eq!(s.game.rest_until, s.tick + 20 * HZ as u64);
    s.tick = s.game.rest_until - 1;
    step(&mut s, &[]);
    assert_eq!(s.game.battery, 2);
    assert!(!s.actors[&enemy].alive());
    let first = s.actors.len();
    s.tick = s.game.fronts[&1].next - 1;
    step(&mut s, &[]);
    assert_eq!(s.game.wave, 2);
    assert!(s.actors.len() > first);
    s.items.push((V::ZERO, Gear::Spear));
    let deaths: Vec<_> = s
        .actors
        .iter()
        .filter(|(_, a)| a.team == s.game.fronts[&1].enemy && a.alive())
        .map(|(&id, _)| (1, id))
        .collect();
    step(&mut s, &deaths);
    assert!(!s.actors.contains_key(&enemy));
    assert_eq!(s.items, vec![(V::ZERO, Gear::Spear)]);
    assert!(deaths.iter().all(|&(_, id)| s.actors.contains_key(&id)));
}

#[test]
fn survival_respects_multiple_teams_and_only_their_own_raiders() {
    let mut s = make(Mode::Survival);
    s.actors.get_mut(&2).unwrap().team = 2;
    s.start();
    assert_eq!(s.game.fronts.len(), 2);
    for id in 1..=2 {
        let enemy = s.game.fronts[&(id as Team)].enemy;
        assert_eq!(
            s.actors
                .iter()
                .filter(|(j, _)| hostile(&s, id, **j))
                .count(),
            1
        );
        assert!(
            s.actors
                .iter()
                .all(|(&j, b)| hostile(&s, id, j) == (b.team == enemy))
        );
    }
}

#[test]
fn serial_and_parallel_mode_ticks_agree() {
    for mode in ALL {
        let mut s = make(mode);
        for a in s.actors.values_mut() {
            a.bot = true;
        }
        let mut serial = lichenthrope::Simulation::with_parallel(s.clone(), false);
        let mut parallel = lichenthrope::Simulation::with_parallel(s, true);
        for _ in 0..360 {
            serial.step(Commands::new());
            parallel.step(Commands::new());
            assert_eq!(serial.state(), parallel.state(), "{mode:?}");
        }
    }
}

#[test]
fn loose_flags_carry_momentum_stop_and_remember_the_last_bearer() {
    let mut s = make(Mode::Ctf);
    let their = s.arena.spawn(2);
    let ours = s.arena.spawn(1);
    at(&mut s, 1, their);
    step(&mut s, &[]);
    at(&mut s, 1, V::ZERO);
    s.actors.get_mut(&1).unwrap().vel = V::new(0, 0, M / 12);
    step(&mut s, &[(3, 1)]);
    assert!(s.game.flags[&2].momentum.is_some());
    for _ in 0..50 {
        step(&mut s, &[]);
    }
    let p = s.game.flags[&2].pos;
    assert!(p.z > 0);
    assert_eq!(p.y, 0);
    assert!(s.game.flags[&2].momentum.is_none());
    step(&mut s, &[]);
    assert_eq!(s.game.flags[&2].pos, p);
    s.game.options.loose_capture = true;
    s.game.flags.get_mut(&2).unwrap().pos = ours;
    step(&mut s, &[]);
    assert_eq!(s.game.captures[&1], 1);
    assert_eq!(s.game.scores[&1], 1);
    assert_eq!(s.game.flags[&2].pos, their);
}

#[test]
fn one_flag_alternates_roles_and_allows_the_attacker_to_score_with_home_required() {
    let mut s = make(Mode::Ctf);
    let mut o = s.game.options.clone();
    o.rounds = 3;
    o.one_sided = true;
    o.limit = 1;
    o.flag_home = true;
    o.defense_time = HZ;
    configure(&mut s, o);
    assert_eq!(s.game.flags.keys().copied().collect::<Vec<_>>(), vec![1]);
    let target = s.game.bases[&1];
    let base = s.game.bases[&2];
    at(&mut s, 3, target);
    step(&mut s, &[]);
    assert_eq!(s.game.flags[&1].carrier, Some(3));
    at(&mut s, 3, base);
    step(&mut s, &[]);
    assert_eq!(s.game.round, 2);
    assert_eq!(s.game.round_wins[&2], 1);
    assert_eq!(s.game.flags.keys().copied().collect::<Vec<_>>(), vec![2]);
    s.tick += HZ as u64;
    step(&mut s, &[]);
    assert_eq!(s.game.winner, Some(2));
}

#[test]
fn mixed_roles_respect_pickup_and_capture_radii() {
    let mut s = make(Mode::Ctf);
    s.actors.get_mut(&4).unwrap().team = 3;
    s.start();
    let mut o = s.game.options.clone();
    o.one_sided = true;
    o.flag_roles = [
        (1, FlagRole::Both),
        (2, FlagRole::Defender),
        (3, FlagRole::Attacker),
    ]
    .into();
    o.flag_radius = 1;
    o.capture_radius = 5;
    configure(&mut s, o);
    let p = s.game.bases[&1];
    at(&mut s, 3, p);
    at(&mut s, 4, p + V::new(2 * M, 0, 0));
    step(&mut s, &[]);
    assert!(s.game.flags[&1].carrier.is_none());
    at(&mut s, 4, p);
    step(&mut s, &[]);
    assert_eq!(s.game.flags[&1].carrier, Some(4));
    let q = s.game.bases[&3];
    at(&mut s, 4, q + V::new(4 * M, 0, 0));
    step(&mut s, &[]);
    assert_eq!(s.game.scores[&3], 1);
}
