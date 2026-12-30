use lichenthrope::{
    Recording, Timeline,
    model::*,
    modes::Mode,
    mods::{self, manifest},
};
use std::{fs, path::Path};
#[test]
fn resolved_scripts_and_includes_travel_without_the_source() {
    let root = std::env::temp_dir().join(format!("lt-includes-{}", std::process::id()));
    fs::create_dir_all(root.join("lib")).unwrap();
    let file = root.join("mod.xml");
    fs::write(&file,r#"<Mod><Id>healing-test</Id><Name>Supplies</Name><Version>1</Version><LichenthropeScript path="game.as"/><Session feature="salve" save_version="2" network_version="4"/></Mod>"#).unwrap();
    fs::write(
        root.join("lib/bonus.as"),
        "int bonus(int n) { return n + 3; }",
    )
    .unwrap();
    fs::write(
        root.join("game.as"),
        "#include \"lib/bonus.as\"\nvoid OnTick(){if(tick==1)Experience(bonus(42));}",
    )
    .unwrap();
    let mut s = State::new(Mode::Sandbox, 8, Arena::training());
    mods::apply_file(&mut s, &file).unwrap();
    assert_eq!(s.rules.packages["healing-test"].network, 4);
    let mut t = Timeline::new(s);
    for _ in 0..255 {
        t.step(Commands::new())
    }
    assert_eq!(t.state().actors[&1].xp, 45);
    let save = root.join("saved.ltln");
    t.save(save.to_str().unwrap()).unwrap();
    fs::write(root.join("lib/bonus.as"), "#include \"../game.as\"").unwrap();
    let mut s = State::new(Mode::Sandbox, 8, Arena::training());
    let previous = s.clone();
    assert!(mods::apply_file(&mut s, &file).is_err());
    assert_eq!(s, previous);
    fs::remove_dir_all(root.join("lib")).unwrap();
    fs::remove_file(file).unwrap();
    fs::remove_file(root.join("game.as")).unwrap();
    let recording = Recording::read(save.to_str().unwrap()).unwrap();
    assert_eq!(recording.verify(false).unwrap(), t.state().hash());
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn scaling_buys_upgrades_at_deployment_then_holds_them_fixed() {
    let mut s = State::new(Mode::Arena, 15, Arena::training());
    s.actors.get_mut(&2).unwrap().bot = false;
    s.rules.scaling = true;
    s.scripts.scaling.active = 3600 * HZ as u64;
    let mut t = Timeline::new(s);
    let allocations = t.state().scripts.scaling.actors.clone();
    assert_eq!(allocations.len(), 2);
    assert!(allocations[&3].ranks.iter().sum::<u8>() > 0);
    for _ in 0..240 {
        t.step(Commands::new())
    }
    assert_eq!(allocations, t.state().scripts.scaling.actors);
    assert_eq!(t.record().verify(false).unwrap(), t.state().hash())
}
#[test]
fn submerged_time_is_part_of_a_checkpoint() {
    let mut s = State::new(Mode::Sandbox, 99, Arena::training());
    let a = s.actors.get(&1).unwrap();
    s.arena.water.push(Water {
        center: a.pos,
        axes: [V::new(M, 0, 0), V::new(0, M, 0), V::new(0, 0, M)],
        ..Default::default()
    });
    let mut t = Timeline::new(s);
    for _ in 0..(HZ * 10 - 1) {
        t.step(Commands::new())
    }
    assert!(t.state().actors[&1].alive());
    assert_eq!(t.state().actors[&1].submerged, 1199);
    t.step(Commands::new());
    assert!(!t.state().actors[&1].alive());
    let hash = t.state().hash();
    t.seek(317).unwrap();
    t.seek(HZ as u64 * 10).unwrap();
    assert_eq!(t.state().hash(), hash);
    assert_eq!(t.record().verify(false).unwrap(), hash)
}
#[test]
fn prototype_matches_session_versions_as_pairs() {
    for (name, prior, current) in [
        ("progression", (26, 11), (28, 12)),
        ("survival", (15, 1), (17, 2)),
        ("scaling", (8, 1), (9, 1)),
    ] {
        let mut pack = manifest::Package {
            id: format!("og-online-{name}"),
            feature: name.into(),
            ..Default::default()
        };
        for (network, save) in [prior, current] {
            pack.network = network;
            pack.save = save;
            assert_eq!(pack.adapter(), Some(name));
            pack.save += 1;
            assert_eq!(pack.adapter(), None);
        }
        pack.network = current.0 + 1;
        pack.save = current.1;
        assert_eq!(pack.adapter(), None);
    }
}

#[test]
fn check_bundled_session_versions_when_overdone_is_available() {
    // This check needs no Steam install or campaign assets. Keep it in the
    // normal suite so a change to a shipped mod cannot go unnoticed.
    let root = Path::new("../overgrowth-online/Data/Mods");
    if !root.is_dir() {
        return;
    }
    for name in ["progression", "scaling", "survival", "deathmatch", "ctf"] {
        let path = root.join(format!("og-online-{name}/mod.xml"));
        let mut pack = manifest::inspect(&path).unwrap();
        assert_eq!(pack.adapter(), Some(name), "{}", path.display());
        pack.network += 1;
        assert_eq!(pack.adapter(), None, "unrecognized schema for {name}");
    }
}

#[test]
#[ignore = "requires the sibling Overdone package set"]
fn overdone_session_packages_are_versioned_and_bound() {
    let dir = Path::new("../overgrowth-online/Data/Mods");
    if !dir.is_dir() {
        eprintln!("Skipping optional Overdone reference packages");
        return;
    }
    let catalog = manifest::discover(&[dir.into()]);
    let mut included = 0;
    for (file, pack) in catalog {
        let p = pack.unwrap();
        if !p.id.starts_with("og-online-") {
            continue;
        }
        assert!(p.adapter().is_some(), "unknown session signature for {p:?}");
        assert!(p.network > 0 && p.save > 0);
        let mut s = State::new(Mode::Survival, 77, Arena::training());
        mods::apply_file(&mut s, &file).unwrap();
        assert_eq!(s.rules.packages[&p.id], p);
        included += 1
    }
    assert!(included >= 5);
    let mut s = State::new(Mode::Survival, 77, Arena::training());
    mods::apply_file(&mut s, Path::new("examples/overdone.json")).unwrap();
    assert!(
        s.rules.progression
            && s.rules.scaling
            && s.rules.economy.healing
            && s.rules.economy.gain_kill
    );
    assert_eq!(s.rules.packages.len(), 3);
    assert_eq!(s.rules.difficulty.time, 1);
    let mut t = Timeline::new(s);
    for _ in 0..600 {
        t.step(Commands::new())
    }
    assert_eq!(t.record().verify(false).unwrap(), t.state().hash());
}

#[test]
fn xml_tuning_changes_prices_and_growth_without_a_runtime_dependency() {
    use lichenthrope::shop::{self, Order};
    let temp = std::env::temp_dir().join(format!("lich-prices-{}", std::process::id()));
    fs::create_dir_all(&temp).unwrap();
    let file = temp.join("mod.xml");
    fs::write(
        &file,
        r#"<Mod><Id>og-online-progression</Id>
        <Session feature="progression" network_version="26" save_version="11">
         <Rule key="stat_base" value="70"/>
         <Rule key="weapon_dagger" value="180"/>
         <Rule key="restore_per_round" value="7.5"/>
        </Session></Mod>"#,
    )
    .unwrap();
    let mut s = State::new(Mode::Survival, 33, Arena::training());
    mods::apply_file(&mut s, &file).unwrap();
    s.progression.rounds = 3;
    assert_eq!(shop::heal_max(&s), 33);
    let listings = shop::offers(&s, 1);
    let cost = |o| listings.iter().find(|l| l.0 == Action::Shop(o)).unwrap().2;
    assert_eq!(cost(Order::Stat(0)), 140);
    assert_eq!(cost(Order::Weapon(Gear::Dagger)), 180);
    fs::write(
        &file,
        r#"<Mod><Id>og-online-scaling</Id>
        <Session feature="scaling" network_version="8" save_version="1">
          <Rule key="completion_gain" value="0.13"/>
        </Session></Mod>"#,
    )
    .unwrap();
    mods::apply_file(&mut s, &file).unwrap();
    s.game.battery = 3;
    assert_eq!(mods::scaling::difficulty(&s), 26);
    let before = s.clone();
    fs::write(
        &file,
        r#"<Mod><Id>og-online-progression</Id>
        <Session feature="progression" network_version="26" save_version="11">
          <Rule key="restore_base" value="0"/>
        </Session></Mod>"#,
    )
    .unwrap();
    assert!(mods::apply_file(&mut s, &file).is_err());
    assert_eq!(before, s);
    fs::remove_dir_all(temp).unwrap();
}
