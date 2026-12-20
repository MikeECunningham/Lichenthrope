use lichenthrope::{
    import::load,
    model::{M, State, V},
    modes::Mode,
    scenery,
};

#[test]
#[ignore = "needs an installed Overgrowth Data directory"]
fn scrubby_hills_uses_both_towers_for_bases_and_control_points() {
    let levels = scenery::data().unwrap().join("Levels");
    for directory in ["challenge", "starters"] {
        for name in ["scrubby_hills", "scrubby_hills_fall"] {
            let file = levels.join(directory).join(format!("{name}.xml"));
            let map = load(&file).unwrap();
            let (a, b) = (map.spawn(1), map.spawn(2));
            assert!((b - a).flat().len() > 35 * M, "{file:?}: {a:?} {b:?}");
            assert!(a.y > 140 * M && a.y.abs_diff(b.y) <= M as u32);
            for base in [a, b] {
                for x in [-2, 0, 2] {
                    for z in [-2, 0, 2] {
                        let mut p = base + V::new(x * M, 0, z * M);
                        p.y = map.floor(p).unwrap();
                        assert!(
                            base.y.abs_diff(p.y) <= M as u32 / 3 && map.headroom(p),
                            "{file:?}: {p:?}"
                        );
                    }
                }
                assert!(map.goals.iter().any(|&q| (q - base).len() < 10 * M));
            }
            assert_eq!(map.goals.len(), 3);
            for (i, &p) in map.goals.iter().enumerate() {
                assert!(p.y.abs_diff(a.y) <= 3 * M as u32 && map.floor(p) == Some(p.y));
                assert!(
                    map.goals[..i]
                        .iter()
                        .all(|&q| (p - q).flat().len() >= 10 * M)
                );
            }
            let state = State::new(Mode::Ctf, 72, map);
            assert_eq!(state.game.bases[&1], a);
            assert_eq!(state.game.bases[&2], b);
            for (&id, player) in &state.actors {
                assert_eq!(state.arena.floor(player.pos), Some(player.pos.y));
                assert!(
                    state
                        .actors
                        .iter()
                        .all(|(&other, p)| id == other || (player.pos - p.pos).len() >= M)
                );
            }
        }
    }
}

#[test]
#[ignore = "needs an installed Overgrowth Data directory"]
fn a_rabbit_can_cross_scrubby_hills_and_return_with_the_flag_from_either_side() {
    let map = load(
        &scenery::data()
            .unwrap()
            .join("Levels/challenge/scrubby_hills.xml"),
    )
    .unwrap();
    for id in [1, 3] {
        let mut state = State::new(Mode::Ctf, 54, map.clone());
        // Leave the opposing base and flag in play, but remove combatants
        // so that the round trip only measures the two parkour routes.
        state.actors.retain(|&k, _| k == id);
        state.actors.get_mut(&id).unwrap().bot = true;
        let mut sim = lichenthrope::Simulation::with_parallel(state, false);
        for _ in 0..2000 {
            sim.step(Default::default());
            let s = sim.state();
            assert!(s.actors[&id].pos.y > 140 * M && s.actors[&id].alive());
            if s.game.captures.contains_key(&id) {
                break;
            }
        }
        assert_eq!(sim.state().game.captures.get(&id), Some(&1));
    }
}
