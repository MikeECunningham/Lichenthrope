use Action::Shop;
use lichenthrope::{
    Timeline,
    model::*,
    modes::Mode,
    shop::{self, Order::*},
};
fn game() -> State {
    let mut s = State::new(Mode::Survival, 42, Arena::training());
    s.rules.progression = true;
    s.actors.get_mut(&1).unwrap().xp = 3000;
    s
}
fn input(a: Action) -> Input {
    Input {
        action: a,
        ..Default::default()
    }
}
fn press(t: &mut Timeline, a: Action) {
    t.step(Commands::from([(1, input(a))]));
}
#[test]
fn team_stats_sum_and_progressive_armor_serve_humans_first() {
    let mut t = Timeline::new(game());
    press(&mut t, Shop(Stat(0)));
    assert_eq!(shop::balance(t.state(), 2), (2968, 0));
    for i in [1, 2] {
        assert_eq!(lichenthrope::traits::resolve(t.state(), i).bone, 116)
    }
    press(&mut t, Shop(Armor(3)));
    assert_eq!(t.state().progression.builds[&1].armor[3], 1);
    assert_eq!(t.state().progression.builds[&2].armor[3], 0);
    press(&mut t, Shop(Armor(3)));
    assert_eq!(t.state().progression.builds[&2].armor[3], 1);
    assert!(
        shop::offers(t.state(), 1)
            .iter()
            .any(|o| o.0 == Shop(Armor(3)) && o.2 == 160)
    );
    press(&mut t, Action::BuyAlly);
    let ally = *t.state().actors.keys().find(|&&i| i >= 0x60000000).unwrap();
    assert_eq!(t.state().actors[&ally].armor, 0);
    press(&mut t, Shop(Armor(3)));
    assert_eq!(t.state().progression.builds[&ally].armor[3], 1);
    assert_eq!(t.record().verify(false).unwrap(), t.state().hash());
}
#[test]
fn trading_tracks_a_copy_through_drops_pickups_and_sales() {
    let mut s = game();
    s.items.clear();
    s.actors.get_mut(&2).unwrap().gear = Gear::Sword;
    let mut t = Timeline::new(s);
    press(&mut t, Shop(Weapon(Gear::Dagger)));
    press(&mut t, Action::Drop);
    assert_eq!(shop::floor_value(t.state()), 0);
    assert_eq!(t.state().items.len(), 1);
    for _ in 0..25 {
        press(&mut t, Action::Idle)
    }
    press(&mut t, Action::Interact);
    assert_eq!(t.state().actors[&1].gear, Gear::Dagger);
    assert_eq!(shop::serial(t.state(), 1, 0), 1);
    press(&mut t, Shop(Sell(1, 0)));
    assert_eq!(t.state().actors[&1].xp, 2750);
    press(&mut t, Shop(Assign(1, 2, 2)));
    assert_eq!(t.state().actors[&1].gear, Gear::Empty);
    assert_eq!(
        t.state().actors[&2].slots(),
        [Gear::Sword, Gear::Empty, Gear::Dagger, Gear::Empty]
    );
    press(&mut t, Shop(Sell(2, 0)));
    assert_eq!(t.state().actors[&1].xp, 3500);
    assert_eq!(t.record().verify(true).unwrap(), t.state().hash());
}
#[test]
fn heal_all_ties_cost_once_and_the_worst_off_recover_first() {
    let mut s = game();
    s.rules.economy.shared = false;
    s.rules.economy.healing = true;
    for i in [1, 2] {
        let a = s.actors.get_mut(&i).unwrap();
        a.bot = false;
        a.xp = 50;
        a.hp = 500;
    }
    let mut t = Timeline::new(s.clone());
    t.step(Commands::from([
        (2, input(Shop(HealAll))),
        (1, input(Shop(HealAll))),
    ]));
    assert_eq!(t.state().actors[&1].xp + t.state().actors[&2].xp, 90);
    for i in [1, 2] {
        assert_eq!(t.state().actors[&i].hp, 1000)
    }
    let a = s.actors.get_mut(&1).unwrap();
    a.xp = 3;
    a.hp = 0;
    s.progression.until = Some(100);
    let mut t = Timeline::new(s);
    press(&mut t, Shop(HealAll));
    assert_eq!(t.state().actors[&1].hp, 300);
    assert_eq!(t.state().actors[&2].hp, 500);
    assert_eq!(t.state().actors[&1].xp, 0);
}
#[test]
fn survival_clears_bank_once_freeze_and_resume_even_with_dead_host() {
    let mut s = game();
    s.rules.economy.timer_seconds = None;
    s.rules.economy.free_choices = true;
    s.progression.builds.entry(1).or_default().rank[9] = 50;
    s.actors.get_mut(&1).unwrap().hp = 0;
    s.progression.pooled.insert(1, 12);
    for a in s.actors.values_mut().filter(|a| a.team != 1) {
        a.hp = 0
    }
    let mut t = Timeline::new(s);
    for _ in 0..1201 {
        press(&mut t, Action::Idle)
    }
    assert_eq!(t.state().progression.until, Some(u64::MAX));
    assert_eq!(shop::balance(t.state(), 1), (3137, 0));
    assert_eq!(t.state().progression.free[&1].len(), 4);
    let snapshot = t.state().actors.clone();
    for _ in 0..37 {
        press(&mut t, Action::Strike)
    }
    assert_eq!(snapshot, t.state().actors);
    press(&mut t, Shop(Choose(0)));
    assert!(t.state().progression.free.is_empty());
    assert_eq!(shop::balance(t.state(), 1), (3137, 0));
    press(&mut t, Shop(Ready));
    assert_eq!(t.state().game.battery, 2);
    assert!(t.state().actors[&1].alive());
    let hash = t.state().hash();
    let end = t.end();
    t.seek(1190).unwrap();
    t.seek(end).unwrap();
    assert_eq!(hash, t.state().hash());
    assert_eq!(t.record().verify(false).unwrap(), hash);
}
#[test]
fn restrictions_are_resolved_at_genesis_and_invalid_orders_never_panic() {
    let mut s = game();
    s.rules.economy.unlocked = Some(["Speed".to_string()].into());
    let mut t = Timeline::new(s);
    for o in [
        Stat(255),
        Stat(2),
        Armor(123),
        Assign(u32::MAX, 11, 6),
        Heal(112),
        Choose(4),
        Train,
        Weapon(Gear::Sword),
    ] {
        press(&mut t, Shop(o));
    }
    assert_eq!(shop::balance(t.state(), 1).0, 3000);
    press(&mut t, Action::BuySpeed);
    assert_eq!(shop::balance(t.state(), 1).0, 2968);
}
#[test]
fn personal_floor_sale_splits_the_remainder_and_cannot_repeat() {
    let mut s = game();
    s.rules.economy.shared = false;
    s.actors.get_mut(&2).unwrap().bot = false;
    s.items = vec![(V::ZERO, Gear::Dagger)];
    let mut t = Timeline::new(s);
    for _ in 0..2 {
        press(&mut t, Shop(SellFloor))
    }
    assert!(t.state().items.is_empty());
    assert_eq!(shop::balance(t.state(), 1).0, 3013);
    assert_eq!(shop::balance(t.state(), 2).0, 12)
}

#[test]
fn training_respects_the_actual_lobby_skill_of_each_bot() {
    use lichenthrope::lobby::{Difficulty, Preset, Tactics};
    let mut p = Preset {
        mode: Mode::Survival,
        difficulty: Difficulty::Expert,
        progression: Some(true),
        ..Default::default()
    };
    for seat in &mut p.seats {
        seat.team = 1;
    }
    p.seats[1].difficulty = Difficulty::Mode;
    p.seats[1].tactics = Tactics::PvE;
    let mut s = p.build(Arena::training()).unwrap();
    assert!(s.actors[&2].local_senses);
    assert_eq!(s.actors[&2].training, 0);
    assert_eq!(s.actors[&3].training, 2);
    assert!(!s.actors[&3].local_senses);
    s.actors.get_mut(&1).unwrap().xp = 40000;
    let mut t = Timeline::new(s);
    for expected in 1..=2 {
        press(&mut t, Shop(Train));
        assert_eq!(t.state().progression.builds[&2].ai, expected);
        assert!(!t.state().progression.builds.contains_key(&3));
    }
    for _ in 0..3 {
        press(&mut t, Shop(Train));
    }
    for i in 2..=4 {
        assert_eq!(t.state().progression.builds[&i].ai, 3);
    }
    assert!(
        !shop::offers(t.state(), 1)
            .iter()
            .any(|o| o.0 == Shop(Train))
    );
    assert_eq!(t.record().verify(false).unwrap(), t.state().hash());
}

#[test]
fn individual_shops_quote_only_the_selected_unit_and_reject_other_teams() {
    use shop::Upgrade;
    let mut s = game();
    s.rules.economy.shared = false;
    let enemy = s
        .actors
        .keys()
        .copied()
        .find(|&id| s.actors[&id].team != 1)
        .unwrap();
    assert_eq!(shop::recipients(&s, 1), [1, 2]);
    assert!(shop::offers_for(&s, 1, enemy).is_empty());
    let mut t = Timeline::new(s);
    press(&mut t, Shop(Companion(enemy, Upgrade::Race)));
    press(&mut t, Shop(Companion(1, Upgrade::Stat(3))));
    assert_eq!(shop::balance(t.state(), 1).0, 3000);
    press(&mut t, Shop(Companion(2, Upgrade::Stat(2))));
    assert_eq!(shop::balance(t.state(), 1).0, 2984);
    assert_eq!(t.state().progression.builds[&2].rank[2], 1);
    assert!(!t.state().progression.builds.contains_key(&1));
    press(&mut t, Shop(Stat(2)));
    assert_eq!(shop::balance(t.state(), 1).0, 2968);
    assert_eq!(t.state().progression.builds[&2].rank[2], 1);
    assert_eq!(t.state().progression.builds[&1].rank[2], 1);
    press(&mut t, Shop(Companion(2, Upgrade::Weapon(Gear::Dagger))));
    assert_eq!(shop::serial(t.state(), 2, 0), 1);
    assert_eq!(t.state().progression.weapons[0].buyer, 1);
    assert_eq!(t.record().verify(true).unwrap(), t.state().hash());
}
