use Gear::*;
use lichenthrope::{Timeline, model::*, modes::Mode};
fn input(a: Action) -> Commands {
    Commands::from([(
        1,
        Input {
            action: a,
            ..Default::default()
        },
    )])
}
#[test]
fn store_small_items_when_both_hands_are_occupied() {
    let mut a = Actor::new(1, false, V::ZERO, Race::Rabbit);
    a.gear = Sword;
    let (slots, None) = a.receive(Dagger).unwrap() else {
        panic!()
    };
    assert_eq!(slots, [Sword, Empty, Dagger, Empty]);
    a.set_slots(slots);
    assert!(!a.draw());
    let (slots, None) = a.receive(Dagger).unwrap() else {
        panic!()
    };
    a.set_slots(slots);
    assert!(a.receive(Dagger).is_none());
    assert_eq!(
        a.receive(Spear),
        Some(([Spear, Empty, Dagger, Dagger], Some(Sword)))
    );
    let mut drops = vec![];
    a.drop_all(&mut drops);
    assert_eq!(drops.len(), 3);
    assert_eq!(a.slots(), [Empty; 4]);
    a.race = Race::Wolf;
    assert!(a.receive(Sword).is_none());
}
#[test]
fn long_gear_cannot_displace_two_items_at_once() {
    let mut a = Actor::new(1, false, V::ZERO, Race::Rabbit);
    a.set_slots([Dagger; 4]);
    assert!(a.receive(Sword).is_none());
    a.reserve[1] = Empty;
    assert_eq!(
        a.receive(Sword),
        Some(([Sword, Empty, Dagger, Dagger], Some(Dagger)))
    );
}
#[test]
fn equipment_drops_and_regeneration_are_replayable() {
    let mut s = State::new(Mode::Deathmatch, 1, Arena::training());
    s.actors.retain(|&id, _| id == 1);
    s.rules.traits.base.gear = Some(Spear);
    s.rules.traits.base.reserve = [None, Some(Dagger), Some(Dagger)];
    s.rules.traits.base.regenerate = Some(true);
    s.rules.validate().unwrap();
    let mut t = Timeline::new(s);
    t.step(input(Action::Drop));
    assert_eq!(t.state().actors[&1].gear, Empty);
    assert_eq!(t.state().items.last().unwrap().1, Spear);
    for _ in 0..25 {
        t.step(Commands::new())
    }
    t.step(input(Action::Swap));
    assert_eq!(t.state().actors[&1].slots(), [Dagger, Empty, Empty, Dagger]);
    for _ in 0..239 {
        t.step(Commands::new())
    }
    assert_eq!(
        t.state().actors[&1].slots(),
        [Dagger, Empty, Dagger, Dagger]
    );
    assert_eq!(t.state().hash(), t.record().verify(false).unwrap());
}
#[test]
fn death_drops_every_occupied_slot() {
    let mut s = State::new(Mode::Deathmatch, 1, Arena::training());
    s.items.clear();
    s.actors.retain(|&id, _| id == 1 || id == 3);
    let a = s.actors.get_mut(&1).unwrap();
    a.hp = 1;
    a.pos = V::ZERO;
    a.set_slots([Staff, Empty, Dagger, Dagger]);
    let b = s.actors.get_mut(&3).unwrap();
    b.pos = V::new(0, 0, -M);
    b.facing = V::new(0, 0, M);
    b.bot = false;
    s.strikes.insert(
        3,
        Strike {
            ticks: 1,
            aerial: false,
            gear: Empty,
        },
    );
    let mut t = Timeline::new(s);
    t.step(Commands::new());
    assert!(!t.state().actors[&1].alive());
    assert_eq!(t.state().actors[&1].slots(), [Empty; 4]);
    assert_eq!(
        t.state().items.iter().map(|(_, g)| *g).collect::<Vec<_>>(),
        vec![Staff, Dagger, Dagger]
    );
}

#[test]
fn squadmates_resolve_a_shared_pickup_without_starving_each_other() {
    let mut s = State::new(Mode::Deathmatch, 9, Arena::training());
    s.actors.clear();
    for id in 1..=2 {
        s.actors.insert(
            id,
            Actor::new(
                1,
                true,
                V::new(if id == 1 { M } else { -M }, 0, 0),
                Race::Rabbit,
            ),
        );
    }
    s.items = vec![(V::ZERO, Dagger)];
    let mut sim = Timeline::new(s);
    sim.step(Commands::new());
    assert_eq!(
        sim.state()
            .actors
            .values()
            .filter(|a| a.gear == Dagger)
            .count(),
        1
    );
    assert!(sim.state().items.is_empty());
}

#[test]
fn inaccessible_gear_does_not_cancel_a_bots_assignment() {
    let mut s = State::new(Mode::Ctf, 7, Arena::training());
    s.actors.retain(|&id, _| id == 2 || id == 3);
    let a = s.actors.get_mut(&2).unwrap();
    a.pos = V::new(0, 0, 10 * M);
    let unreachable = a.pos + V::new(0, 10 * M, 0);
    s.items = vec![(unreachable, Dagger)];
    let mut sim = Timeline::new(s);
    sim.step(Commands::new());
    let route = &sim.state().routes[&2];
    assert_ne!(route.goal, unreachable);
    assert!(route.via.is_some());
}
