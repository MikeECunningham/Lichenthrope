use lichenthrope::{Timeline, model::*, modes::Mode};
fn match_state(actors: u32) -> State {
    let mut s = State::new(Mode::Deathmatch, 86, Arena::training());
    s.actors.clear();
    for i in 1..=actors {
        let mut a = Actor::new(
            if i == 1 { 1 } else { 2 },
            false,
            if i == 1 {
                V::ZERO
            } else {
                V::new(if i == 2 { M / 2 } else { -M / 2 }, 0, -M)
            },
            Race::Rabbit,
        );
        a.facing = if i == 1 {
            V::new(0, 0, -M)
        } else {
            (V::ZERO - a.pos).unit()
        };
        s.actors.insert(i, a);
    }
    s.start();
    s
}
fn contact(mut s: State) -> State {
    let a = Attack {
        gear: Gear::Empty,
        name: "jab".into(),
        clip: "jab".into(),
        reach: 155,
        blunt: [250; 2],
        pressure: [530; 2],
        impact: 1,
        duration: 8,
        ..Default::default()
    };
    s.arena.attacks = vec![a];
    for (&id, attacker) in &mut s.actors {
        if id == 1 {
            continue;
        }
        attacker.attack_clip = "jab".into();
        s.strikes.insert(
            id,
            Strike {
                ticks: 1,
                aerial: false,
                gear: Gear::Empty,
            },
        );
    }
    let mut t = Timeline::new(s);
    t.step(Commands::new());
    t.state().clone()
}
#[test]
fn simultaneous_contacts_compare_their_combined_pressure_to_the_same_guard() {
    let lone = contact(match_state(2));
    assert_eq!(lone.actors[&1].hp, 1000);
    assert_eq!(lone.actors[&1].guard, 470);
    let pair = contact(match_state(3));
    assert_eq!(pair.actors[&1].hp, 500);
    assert_eq!(pair.actors[&1].guard, 0);
    for w in &pair.wounds[&1] {
        assert_eq!(w.damage, 250)
    }
}
#[test]
#[ignore = "requires local Steam attack descriptors"]
fn installed_impact_occurs_on_the_authored_tick_and_survives_replay() {
    let map = lichenthrope::scenery::default_arena().unwrap();
    assert_eq!(
        map.attacks.len(),
        19,
        "{:?}",
        map.attacks.iter().map(|m| &m.name).collect::<Vec<_>>()
    );
    let jab = map.attacks.iter().find(|m| m.name == "jab").unwrap();
    assert_eq!((jab.impact, jab.duration), (30, 60));
    let mut s = match_state(2);
    s.arena.attacks = map.attacks;
    s.actors.get_mut(&1).unwrap().facing = V::new(0, 0, M);
    let mut t = Timeline::new(s);
    t.step(Commands::from([(
        2,
        Input {
            action: Action::Strike,
            ..Default::default()
        },
    )]));
    assert_eq!(t.state().actors[&2].attack_duration, 60);
    assert_eq!(t.state().actors[&2].attack_clip, "jab");
    for _ in 1..30 {
        t.step(Commands::new());
        assert_eq!(t.state().actors[&1].hp, 1000)
    }
    t.step(Commands::new());
    let after = t.state().actors[&1].hp;
    assert!((400..=800).contains(&after));
    let path = std::env::temp_dir().join(format!("lich-impact-{}.ltln", std::process::id()));
    let name = path.to_str().unwrap();
    t.save(name).unwrap();
    let mut restored = Timeline::load(name).unwrap();
    std::fs::remove_file(path).unwrap();
    restored.seek(25).unwrap();
    restored.seek(31).unwrap();
    assert_eq!(restored.state().hash(), t.state().hash());
}
