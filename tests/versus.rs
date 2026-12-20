use lichenthrope::{Timeline, model::*, modes::*, traits};

fn build(mode: Mode, edit: impl FnOnce(&mut MatchOptions)) -> State {
    let mut state = State::new(mode, 71, Arena::training());
    let mut opt = state.game.options.clone();
    edit(&mut opt);
    configure(&mut state, opt);
    state
}
fn at(s: &mut State, id: Id, p: V) {
    s.actors.get_mut(&id).unwrap().pos = p;
}
fn step(s: &mut State, dead: &[(Id, Option<Id>)]) {
    let deaths = dead
        .iter()
        .map(|&(victim, killer)| {
            let a = s.actors.get_mut(&victim).unwrap();
            a.hp = 0;
            Death {
                victim,
                killer,
                pos: a.pos,
            }
        })
        .collect::<Vec<_>>();
    s.tick += 1;
    advance(s, &deaths);
}
fn restore(s: &State) -> State {
    let bytes = rmp_serde::to_vec(s).unwrap();
    let result: State = rmp_serde::from_slice(&bytes).unwrap();
    assert_eq!(s, &result);
    result
}
#[test]
fn penalties_are_charged_once_on_the_correct_respawn() {
    let mut s = build(Mode::Deathmatch, |o| {
        o.respawn_ticks = 1;
        o.versus.suicide_delay = 3;
        o.versus.betrayal_delay = 2;
        o.versus.death_growth = 4;
        o.versus.scoring.extend([
            (Points::Kill, 2),
            (Points::Betrayal, -1),
            (Points::Suicide, -2),
        ]);
    });
    step(&mut s, &[(2, Some(1)), (3, None)]);
    assert_eq!(s.game.scores[&1], -1);
    assert_eq!(s.game.scores[&2], -2);
    assert_eq!(respawn_delay(&s, 2), 1);
    assert_eq!(respawn_delay(&s, 3), 4);
    step(&mut s, &[(1, Some(4))]);
    assert_eq!(respawn_delay(&s, 1), 3);
    assert_eq!(s.game.scores[&2], 0);
    for _ in 0..3 {
        step(&mut s, &[]);
    }
    assert!(s.actors[&1].alive() && s.actors[&3].alive());
    step(&mut s, &[(1, Some(3))]);
    assert_eq!(respawn_delay(&s, 1), 5);
}
#[test]
fn last_member_and_streak_bonus_commute() {
    let mut s = build(Mode::Deathmatch, |o| {
        o.versus.scoring.extend([
            (Points::Kill, 2),
            (Points::Eliminate, 3),
            (Points::Spree, 5),
        ]);
    });
    s.game.contest.streaks.insert(1, 4);
    let mut second = s.clone();
    step(&mut s, &[(3, Some(1)), (4, Some(2))]);
    step(&mut second, &[(4, Some(2)), (3, Some(1))]);
    assert_eq!(s, second);
    assert_eq!(s.game.scores[&1], 12);
    assert_eq!(s.game.contest.streaks[&1], 5);
}
#[test]
fn hill_downweights_groups_only_in_control_mode() {
    for (team_score, expected) in [
        (TeamScore::Standard, 3),
        (TeamScore::Sum, 6),
        (TeamScore::Lowest, 3),
        (TeamScore::Highest, 3),
    ] {
        let mut s = build(Mode::Hill, |o| {
            o.versus.aggregate = team_score;
            o.versus
                .scoring
                .extend([(Points::Hill, 2), (Points::Outside, -1)]);
        });
        at(&mut s, 1, V::ZERO);
        at(&mut s, 2, V::ZERO);
        s.tick = Tick::from(HZ) - 1;
        step(&mut s, &[]);
        assert_eq!(s.game.scores[&1], expected);
        assert!(s.game.scores[&2] < 0);
        restore(&s);
    }
}
#[test]
fn minimum_score_includes_members_who_have_not_touched_the_blade() {
    let mut s = build(Mode::Blade, |o| {
        o.versus.aggregate = TeamScore::Lowest;
        o.versus.scoring.insert(Points::Carry, 4);
    });
    at(&mut s, 1, V::ZERO);
    step(&mut s, &[]);
    s.tick = Tick::from(HZ) - 1;
    step(&mut s, &[]);
    assert_eq!(s.game.contest.personal[&1], 4);
    assert_eq!(s.game.scores[&1], 0);
    at(&mut s, 2, V::ZERO);
    step(&mut s, &[(1, Some(3))]);
    step(&mut s, &[]);
    s.tick = 2 * Tick::from(HZ) - 1;
    step(&mut s, &[]);
    assert_eq!(s.game.scores[&1], 4);
}
#[test]
fn neutral_bomb_never_scores_for_the_map_and_survives_checkpoint() {
    let mut s = build(Mode::Assault, |o| {
        o.versus.assault = AssaultMode::Neutral;
        o.arm_ticks = 0;
        o.fuse_ticks = 2;
    });
    at(&mut s, 1, V::ZERO);
    step(&mut s, &[]);
    assert_eq!(s.game.flags[&0].carrier, Some(1));
    let enemy = s.arena.spawn(2);
    let home = s.arena.spawn(1);
    at(&mut s, 1, home);
    step(&mut s, &[]);
    assert_eq!(s.game.flags[&0].armed_at, None);
    at(&mut s, 1, enemy);
    step(&mut s, &[]);
    assert_eq!(s.game.flags[&0].armed_at, Some(2));
    s = restore(&s);
    step(&mut s, &[]);
    step(&mut s, &[]);
    assert_eq!(s.game.scores[&1], 1);
    assert!(!s.game.scores.contains_key(&0));
}
#[test]
fn one_sided_roles_alternate_with_the_round() {
    let mut s = build(Mode::Assault, |o| {
        o.versus.assault = AssaultMode::OneSided;
        o.time_limit = 1;
        o.rounds = 4;
    });
    assert_eq!(s.game.flags.keys().copied().collect::<Vec<_>>(), [2]);
    step(&mut s, &[]);
    assert_eq!(s.game.round_wins[&1], 1);
    assert_eq!(s.game.flags.keys().copied().collect::<Vec<_>>(), [1]);
}
#[test]
fn first_kill_and_victim_succession_restore_original_health_pool() {
    let mut s = build(Mode::Juggernaut, |o| {
        o.versus.first_wolf = FirstWolf::FirstKill;
        o.versus.next_wolf = NextWolf::Victim;
    });
    assert_eq!(s.game.juggernaut, None);
    let health = s.actors[&1].max_hp;
    step(&mut s, &[(3, Some(1))]);
    assert_eq!(s.game.juggernaut, Some(1));
    assert_eq!(s.actors[&1].race, Race::Wolf);
    step(&mut s, &[(4, Some(1))]);
    assert_eq!(s.game.juggernaut, Some(4));
    assert_eq!(s.actors[&1].hp, health);
}
#[test]
fn vip_goal_is_an_entry_and_next_death_requires_a_different_tick() {
    let mut s = build(Mode::Vip, |o| {
        o.versus.goals = true;
        o.versus.next_vip = NextVip::NextDeath;
        o.versus.scoring.insert(Points::Goal, 2);
    });
    let id = s.game.vips[&1];
    at(&mut s, id, V::ZERO);
    step(&mut s, &[]);
    s = restore(&s);
    step(&mut s, &[]);
    assert_eq!(s.game.scores[&1], 2);
    step(&mut s, &[(id, Some(3))]);
    assert!(!s.game.vips.contains_key(&1));
    step(&mut s, &[(3 - id, Some(3))]);
    assert_eq!(s.game.vips[&1], 3 - id);
}
#[test]
fn percentage_infection_keeps_a_human_and_buffs_each_alpha() {
    let mut s = build(Mode::Infection, |o| {
        o.versus.starting_infected = 100;
        o.versus.infected_percent = true;
    });
    s.rules
        .traits
        .roles
        .entry(traits::Role::Alpha)
        .or_default()
        .speed = Some(170);
    traits::init(&mut s);
    assert_eq!(s.game.contest.initial_infected.len(), 3);
    for id in 1..=4 {
        assert_eq!(
            traits::resolve(&s, id).speed == 170,
            s.actors[&id].team == 2
        );
    }
}
#[test]
fn variant_timeline_rewinds_through_seeded_zone_changes() {
    let mut s = build(Mode::Hill, |o| {
        o.hill_interval = 43;
        o.versus.random_order = true;
        o.versus.scoring.insert(Points::Outside, -1);
    });
    for a in s.actors.values_mut() {
        a.bot = false;
    }
    let mut run = Timeline::new(s);
    for _ in 0..510 {
        run.step(Commands::default());
    }
    let hash = run.state().hash();
    run.seek(35).unwrap();
    run.seek(510).unwrap();
    assert_eq!(run.state().hash(), hash);
    assert_eq!(
        run.record().verify(false).unwrap(),
        run.record().verify(true).unwrap()
    );
}

#[test]
fn siege_defenders_hold_until_time_expires_unless_the_zone_locks() {
    let mut s = build(Mode::Territories, |o| {
        o.one_sided = true;
        o.lock_territories = true;
        o.limit = 1;
        o.time_limit = 2;
        o.capture_ticks = 2;
    });
    assert!(s.game.zones.iter().all(|z| z.owner == 1));
    let mut timed_out = s.clone();
    step(&mut timed_out, &[]);
    step(&mut timed_out, &[]);
    assert_eq!(timed_out.game.winner, Some(1));
    at(&mut s, 3, V::ZERO);
    step(&mut s, &[]);
    step(&mut s, &[]);
    assert_eq!(s.game.winner, Some(2));
    assert_eq!(s.game.zones[0].owner, 2);
}
#[test]
fn role_timers_have_bounded_overtime_and_domination_counts_each_zone() {
    let mut s = build(Mode::Territories, |o| {
        o.time_limit = 2;
        o.capture_ticks = 4;
        o.versus.overtime = Some(2);
        o.versus.hold_points = Some(2);
    });
    s.game.scores.insert(2, 1);
    at(&mut s, 1, V::ZERO);
    for _ in 0..3 {
        step(&mut s, &[]);
        assert_eq!(s.game.winner, None);
    }
    step(&mut s, &[]);
    assert_eq!(s.game.winner, Some(2));
    let mut second = build(Mode::Territories, |o| o.versus.hold_points = Some(2));
    second.game.zones[0].owner = 1;
    second.game.zones[1].owner = 1;
    second.tick = Tick::from(HZ) - 1;
    step(&mut second, &[]);
    assert_eq!(second.game.scores[&1], 4);
}
#[test]
fn ffa_deployment_rebuilds_bases_without_altering_lobby_team_choices() {
    let mut s = build(Mode::Deathmatch, |o| o.versus.teams = 1);
    assert!(hostile(&s, 1, 2));
    assert_eq!(s.game.scores.len(), 4);
    assert_eq!(s.game.bases.len(), 4);
    configure(&mut s, MatchOptions::for_mode(Mode::Deathmatch));
    assert!(!hostile(&s, 1, 2));
    assert_eq!(s.game.scores.len(), 2);
    assert_eq!(s.actors[&3].team, 2);
}
#[test]
fn appearance_inherits_and_recognition_rounds_up_before_team_sharing() {
    let mut s = build(Mode::Deathmatch, |_| {});
    s.rules.traits.base.recognition = Some(3);
    s.rules.traits.base.appearance.camo = Some(1);
    let ap = &mut s.rules.traits.players.entry(3).or_default().appearance;
    ap.recognition_mult = Some(175);
    ap.camo = Some(2);
    s.rules.traits.players.entry(2).or_default().appearance.camo = Some(0);
    for a in s.actors.values_mut() {
        a.bot = false;
    }
    at(&mut s, 1, V::new(0, 0, M));
    at(&mut s, 3, V::new(0, 0, -M));
    s.actors.get_mut(&1).unwrap().facing = V::new(0, 0, -M);
    s.actors.get_mut(&2).unwrap().facing = V::new(0, 0, M);
    assert_eq!(traits::resolve(&s, 1).appearance.camo, 1);
    assert_eq!(traits::resolve(&s, 2).appearance.camo, 0);
    assert_eq!(traits::resolve(&s, 3).appearance.camo, 2);
    let mut sim = lichenthrope::Simulation::new(restore(&s));
    for _ in 0..5 {
        sim.step(Commands::default());
        assert!(!sim.state().last_seen.contains_key(&(1, 3)));
    }
    sim.step(Commands::default());
    assert!(sim.state().last_seen.contains_key(&(1, 3)));
    assert!(sim.state().last_seen.contains_key(&(2, 3)));
    s.rules
        .traits
        .players
        .get_mut(&3)
        .unwrap()
        .appearance
        .recognition_mult = Some(u16::MAX);
    let mut sim = lichenthrope::Simulation::new(s);
    for _ in 0..12 {
        sim.step(Commands::default());
    }
    assert!(!sim.state().last_seen.contains_key(&(1, 3)));
}
