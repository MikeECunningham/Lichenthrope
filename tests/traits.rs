use lichenthrope::{
    Simulation, Timeline,
    model::*,
    modes::{self, Mode},
    traits::{self, Config, Layer, Powerup},
};
fn state(mode: Mode) -> State {
    State::new(mode, 49, Arena::training())
}
fn config(text: &str) -> Config {
    let cfg: Config = serde_json::from_str(text).unwrap();
    cfg.validate().unwrap();
    cfg
}
fn advance(s: &mut State, tick: Tick) {
    s.tick = tick;
    traits::advance(s, &[], false);
}

#[test]
fn field_overrides_and_deadline_exclusive() {
    let mut s = state(Mode::Deathmatch);
    s.rules.traits = config(
        r#"{
        "base":{"speed":112,"damage":130,"jump":105,"team_sight":true},
        "teams":{"1":{"speed":130,"team_sight":false}},
        "players":{"1":{"speed":140,"damage":0}},
        "respawn_ticks":3,"respawn":{"speed":150,"chokeable":0},
        "roles":{"leader":{"speed":91}}
    }"#,
    );
    traits::init(&mut s);
    let r = traits::resolve(&s, 1);
    assert_eq!(
        (r.speed, r.damage, r.chokeable, r.jump, r.team_sight),
        (150, 0, 0, 105, false)
    );
    s.actors.get_mut(&1).unwrap().kills = 2;
    assert_eq!(traits::resolve(&s, 1).speed, 91);
    s.actors.get_mut(&2).unwrap().kills = 3;
    advance(&mut s, 2);
    assert_eq!(traits::resolve(&s, 1).speed, 150);
    advance(&mut s, 3);
    assert_eq!(traits::resolve(&s, 1).speed, 140);
    assert_eq!(traits::resolve(&s, 1).chokeable, 1);
    assert_eq!(traits::resolve(&s, 2).speed, 91);
    assert_eq!(traits::resolve(&s, 3).speed, 112);
}

#[test]
fn role_effect_ends_on_departure_and_team_scope_is_checked() {
    let mut s = state(Mode::Vip);
    let vip = s.game.vips[&1];
    let id = 3 - vip;
    s.rules.traits = config(
        r#"{
      "roles":{"vip":{"bone":300},"vip_team":{"bleed":140},"vip_proximity":{"bone":160}},
      "vip_radius":5
    }"#,
    );
    traits::init(&mut s);
    let pos = s.actors[&vip].pos;
    s.actors.get_mut(&id).unwrap().pos = pos;
    s.actors.get_mut(&3).unwrap().pos = pos;
    assert_eq!(traits::resolve(&s, vip).bone, 300);
    assert_eq!(traits::resolve(&s, id).bone, 160);
    assert_ne!(traits::resolve(&s, 3).bone, 160);
    s.actors.get_mut(&id).unwrap().pos = pos + V::new(5 * M + 1, 0, 0);
    let r = traits::resolve(&s, id);
    assert_eq!((r.bone, r.bleed), (100, 140));
    let mut s = state(Mode::Hill);
    s.rules.traits = config(r#"{"roles":{"hill":{"gear":"Staff","race":"Cat","speed":180}}}"#);
    s.actors.get_mut(&1).unwrap().pos = s.game.zones[0].pos;
    traits::init(&mut s);
    assert_eq!(s.actors[&1].race, Race::Cat);
    assert_eq!(s.actors[&1].gear, Gear::Staff);
    s.actors.get_mut(&1).unwrap().pos = s.game.zones[0].pos + V::new(4 * M, 0, 0);
    advance(&mut s, 1);
    assert_eq!(s.actors[&1].race, Race::Rabbit);
    assert_eq!(traits::resolve(&s, 1).speed, 100);
}

#[test]
fn powers_override_carrier_for_duration_only() {
    let mut s = state(Mode::Ctf);
    s.game.flags.get_mut(&2).unwrap().carrier = Some(1);
    s.rules.traits = config(r#"{"roles":{"carrier":{"speed":72,"sight":112}}}"#);
    let pos = s.actors[&1].pos;
    s.rules.traits.powerups.push(Powerup {
        pos,
        radius: 1,
        duration: 2,
        cooldown: 4,
        layer: Layer {
            speed: Some(200),
            ..Default::default()
        },
        ..Default::default()
    });
    traits::init(&mut s);
    let r = traits::resolve(&s, 1);
    assert_eq!((r.speed, r.jump, r.sight), (200, 85, 112));
    assert!(
        modes::markers(&s)
            .iter()
            .all(|(_, _, label)| label != "Powerup")
    );
    advance(&mut s, 2);
    assert_eq!(traits::resolve(&s, 1).speed, 72);
    s.game.flags.get_mut(&2).unwrap().carrier = None;
    s.actors.get_mut(&1).unwrap().pos = pos + V::new(-3 * M, 0, 0);
    advance(&mut s, 4);
    assert_eq!(traits::resolve(&s, 1).speed, 100);
    assert!(
        modes::markers(&s)
            .iter()
            .any(|(_, _, label)| label == "Powerup")
    );
}

#[test]
fn simultaneous_pickups_have_one_winner_and_survive_restore() {
    let mut s = state(Mode::Deathmatch);
    let pos = s.actors[&1].pos;
    for a in s.actors.values_mut() {
        a.pos = pos;
    }
    s.rules.traits.powerups.push(Powerup {
        pos,
        team: Some(1),
        duration: 9,
        cooldown: 45,
        layer: Layer {
            speed: Some(140),
            ..Default::default()
        },
        ..Default::default()
    });
    traits::init(&mut s);
    let winners: Vec<_> = s
        .actors
        .keys()
        .copied()
        .filter(|&id| traits::resolve(&s, id).speed == 140)
        .collect();
    assert_eq!(winners.len(), 1);
    let winner = winners[0];
    assert_eq!(s.actors[&winner].team, 1);
    let mut restored: State = rmp_serde::from_slice(&rmp_serde::to_vec(&s).unwrap()).unwrap();
    traits::init(&mut restored);
    assert_eq!(s, restored);
    for t in 1..=10 {
        advance(&mut s, t);
        advance(&mut restored, t);
        assert_eq!(s, restored);
        assert_eq!(
            traits::resolve(&s, winner).speed,
            if t < 9 { 140 } else { 100 }
        );
    }
}

#[test]
fn alpha_and_last_survivor_layers_change_conversion() {
    let mut s = state(Mode::Infection);
    let alpha = *s.actors.iter().find(|(_, a)| a.team == 2).unwrap().0;
    let humans: Vec<_> = s
        .actors
        .iter()
        .filter_map(|(&id, a)| (a.team == 1).then_some(id))
        .collect();
    s.rules.traits = config(
        r#"{"roles":{"alpha":{"speed":180},"zombie":{"damage":130},"last":{"convertible":false}}}"#,
    );
    traits::init(&mut s);
    assert_eq!(traits::resolve(&s, alpha).speed, 180);
    for (idx, &victim) in humans.iter().enumerate() {
        let a = s.actors.get_mut(&victim).unwrap();
        a.hp = 0;
        let death = Death {
            victim,
            killer: Some(alpha),
            pos: a.pos,
        };
        s.tick += 1;
        modes::advance(&mut s, &[death]);
        traits::advance(&mut s, &[], false);
        if idx < 2 {
            assert_eq!(s.actors[&victim].team, 2);
            let r = traits::resolve(&s, victim);
            assert_eq!((r.speed, r.damage), (120, 130));
        } else {
            assert_eq!(s.actors[&victim].team, 1);
            assert!(!traits::resolve(&s, victim).convertible);
        }
    }
}

#[test]
fn regen_is_fractional_and_clears_oldest_wounds_without_reviving() {
    let mut s = state(Mode::Deathmatch);
    s.rules.traits = config(r#"{"base":{"bone_regen":3,"bleed_regen":1}}"#);
    let a = s.actors.get_mut(&1).unwrap();
    a.hp = 900;
    a.bleed = 790;
    s.actors.get_mut(&2).unwrap().hp = 0;
    s.wounds.insert(
        1,
        vec![
            Wound {
                at: 0,
                source: 3,
                damage: 23,
                bleed: false,
            },
            Wound {
                at: 0,
                source: 4,
                damage: 210,
                bleed: true,
            },
            Wound {
                at: 0,
                source: 4,
                damage: 77,
                bleed: false,
            },
        ],
    );
    traits::init(&mut s);
    for t in 1..=Tick::from(HZ) {
        advance(&mut s, t);
    }
    assert_eq!((s.actors[&1].hp, s.actors[&1].bleed), (930, 800));
    assert_eq!(s.actors[&2].hp, 0);
    assert_eq!(
        s.wounds[&1].iter().map(|w| w.damage).collect::<Vec<_>>(),
        [200, 70]
    );
}

#[test]
fn gear_restores_only_after_delay_and_temporary_race_resets_on_death() {
    let mut s = state(Mode::Deathmatch);
    s.rules.traits = config(
        r#"{
        "base":{"gear":"Staff","regenerate":true},
        "respawn":{"race":"Dog"},"respawn_ticks":5
    }"#,
    );
    traits::init(&mut s);
    assert_eq!(s.actors[&1].gear, Gear::Staff);
    assert_eq!(s.actors[&1].race, Race::Dog);
    s.actors.get_mut(&1).unwrap().gear = Gear::Empty;
    s.actors.get_mut(&2).unwrap().hp = 0;
    advance(&mut s, 1);
    assert_eq!(s.actors[&2].race, Race::Rabbit);
    advance(&mut s, 180);
    assert_eq!(s.actors[&1].gear, Gear::Empty);
    assert_eq!(s.actors[&1].race, Race::Rabbit);
    advance(&mut s, 181);
    assert_eq!(s.actors[&1].gear, Gear::Staff);
    s.actors.get_mut(&2).unwrap().respawn(V::ZERO);
    traits::advance(&mut s, &[2], false);
    assert_eq!(s.actors[&2].race, Race::Dog);
    assert_eq!(s.actors[&2].gear, Gear::Staff);
}

#[test]
fn invalid_layers_are_rejected_before_boot() {
    for bad in [
        r#"{"base":{"sight":401}}"#,
        r#"{"respawn":{"chokeable":3}}"#,
        r#"{"roles":{"vip":{"gravity":0}}}"#,
        r#"{"teams":{"1":{"vampirism":-2}}}"#,
        r#"{"powerups":[{"duration":0}]}"#,
        r#"{"players":{"3":{"bone":0}}}"#,
    ] {
        assert!(
            serde_json::from_str::<Config>(bad)
                .unwrap()
                .validate()
                .is_err()
        );
    }
    assert!(serde_json::from_str::<Config>(r#"{"base":{"damag":42}}"#).is_err());
    assert!(serde_json::from_str::<Config>(r#"{"base":{"damage":42.5}}"#).is_err());
}

#[test]
fn serial_parallel_and_seek_match_through_gear_and_powerup_expiration() {
    let mut s = state(Mode::Deathmatch);
    s.rules.traits = config(
        r#"{
        "base":{"gear":"Dagger","regenerate":true},
        "players":{"1":{"sight":80,"team_sight":false}},
        "respawn_ticks":30,"respawn":{"speed":150},"roles":{"leader":{"speed":120}}
    }"#,
    );
    s.rules.traits.powerups.push(Powerup {
        pos: s.actors[&1].pos,
        radius: 1,
        duration: 44,
        cooldown: 80,
        layer: Layer {
            race: Some(Race::Cat),
            speed: Some(170),
            ..Default::default()
        },
        ..Default::default()
    });
    let mut seq = Simulation::with_parallel(s.clone(), false);
    let mut par = Timeline::new(s);
    assert_eq!(par.state().actors[&1].race, Race::Cat);
    assert_eq!(par.state().actors[&1].gear, Gear::Dagger);
    let initial = par.state().hash();
    for _ in 0..300 {
        let input = Commands::from([(
            1,
            Input {
                x: 50,
                ..Default::default()
            },
        )]);
        seq.step(input.clone());
        par.step(input);
        assert_eq!(seq.state().hash(), par.state().hash());
    }
    let final_hash = par.state().hash();
    par.seek(0).unwrap();
    assert_eq!(par.state().hash(), initial);
    par.seek(300).unwrap();
    assert_eq!(par.state().hash(), final_hash);
}

#[test]
fn documented_bundle_is_valid_and_registered() {
    let json = include_str!("../docs/traits.md")
        .split_once("```json")
        .unwrap()
        .1
        .split_once("```")
        .unwrap()
        .0;
    let path =
        std::env::temp_dir().join(format!("lichenthrope-traits-{}.json", std::process::id()));
    let mut s = state(Mode::Deathmatch);
    std::fs::write(&path, json).unwrap();
    let result = lichenthrope::mods::apply_file(&mut s, &path);
    std::fs::remove_file(path).unwrap();
    result.unwrap();
    let t = Timeline::new(s);
    assert_eq!(traits::resolve(t.state(), 1).hearing, 110);
    assert_eq!(t.state().actors[&3].race, Race::Cat);
}

#[test]
fn vision_and_health_modify_the_simulation_not_only_resolved_values() {
    let mut s = state(Mode::Deathmatch);
    s.actors.retain(|&id, _| id == 1 || id == 3);
    let pos = V::new(0, 0, 0);
    s.actors.get_mut(&1).unwrap().pos = pos;
    let other = s.actors.get_mut(&3).unwrap();
    other.pos = pos + V::new(0, 0, M);
    other.bot = false;
    other.facing = V::new(0, 0, -M);
    s.rules.traits = config(
        r#"{
        "players":{"1":{"recognition":2,"damage":200,"vampirism":50},"3":{"bone":200}}
    }"#,
    );
    s.actors.get_mut(&1).unwrap().hp = 500;
    s.actors.get_mut(&1).unwrap().facing = V::new(0, 0, M);
    let mut sim = Simulation::new(s);
    sim.step(Commands::from([(
        1,
        Input {
            action: Action::Strike,
            ..Default::default()
        },
    )]));
    assert!(!sim.state().last_seen.contains_key(&(1, 3)));
    sim.step(Commands::new());
    assert!(sim.state().last_seen.contains_key(&(1, 3)));
    for _ in 0..13 {
        sim.step(Commands::new());
    }
    assert_eq!(sim.state().actors[&3].hp, 785);
    assert_eq!(sim.state().actors[&1].hp, 607);
}
#[test]
fn final_tick_of_one_tick_regeneration_power_is_honored() {
    let mut s = state(Mode::Sandbox);
    s.actors.get_mut(&1).unwrap().hp = 100;
    s.rules.traits.powerups.push(Powerup {
        pos: s.actors[&1].pos,
        duration: 1,
        layer: Layer {
            bone_regen: Some(100),
            ..Default::default()
        },
        ..Default::default()
    });
    traits::init(&mut s);
    assert_eq!(s.actors[&1].hp, 100);
    advance(&mut s, 1);
    advance(&mut s, 2);
    assert_eq!(s.actors[&1].hp, 108);
}

#[test]
fn new_round_resets_roles_and_reopens_powerups() {
    let mut s = state(Mode::Deathmatch);
    s.game.options.rounds = 3;
    s.game.options.limit = 1;
    s.rules.traits = config(r#"{"respawn_ticks":3,"respawn":{"speed":123}}"#);
    s.rules.traits.powerups.push(Powerup {
        pos: s.actors[&1].pos,
        duration: 10,
        cooldown: 100,
        layer: Layer {
            race: Some(Race::Cat),
            ..Default::default()
        },
        ..Default::default()
    });
    traits::init(&mut s);
    assert_eq!(s.actors[&1].race, Race::Cat);
    let victim = s.actors.get_mut(&3).unwrap();
    victim.hp = 0;
    let death = Death {
        victim: 3,
        killer: Some(1),
        pos: victim.pos,
    };
    s.tick = 12;
    modes::advance(&mut s, &[death]);
    assert_eq!(s.game.round, 2);
    traits::advance(&mut s, &[1, 2, 3, 4], true);
    assert_eq!(traits::resolve(&s, 1).speed, 123);
    assert_eq!(s.actors[&1].race, Race::Cat);
}
