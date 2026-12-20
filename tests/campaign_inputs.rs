//! Play a complete chapter through the same command stream as a client. No
//! state edits, damage injection, teleportation or substituted opponents.
use lichenthrope::{Simulation, campaign, model::*, modes};

/// The direct path to a marker can point straight through a cliff. Steer
/// around the bridge, lower canyon and final switchback in this chapter.
fn detour(goal: usize, cursors: &mut [usize; 6], pos: V) -> Option<V> {
    let (route, tolerance): (&[(i32, i32)], _) = match goal {
        1 => (&[(54, -4), (60, -8), (60, -15), (47, -16)], M),
        3 => (&[(3, -12), (-7, -19), (-18, -21), (-24, -23)], 3 * M),
        4 => (&[(-22, -26), (-27, -31)], 2 * M),
        _ => return None,
    };
    let (x, z) = *route.get(cursors[goal])?;
    let target = V::new(x * M + M / 2, 0, z * M + M / 2);
    if (target - pos).flat().len() < tolerance {
        cursors[goal] += 1;
    }
    Some(target)
}

fn steer(s: &State, cursors: &mut [usize; 6]) -> Input {
    let a = &s.actors[&1];
    let c = s.game.campaign.as_ref().unwrap();
    let bend = detour(c.reached, cursors, a.pos);
    let mut i = Input::default();
    if c.progress.line.is_some() {
        i.action = Action::Dodge; // ordinary dialogue skip button
    } else if let Some((target, _, label)) = modes::markers(s)
        .into_iter()
        .filter(|m| matches!(m.2.as_str(), "Checkpoint" | "Defeat" | "Exit"))
        .min_by_key(|m| (m.0 - a.pos).len())
    {
        let d = bend.unwrap_or(target) - a.pos;
        let v = d.flat().unit().scale(127, M);
        i.aim_x = v.x as i8;
        i.x = i.aim_x;
        i.aim_z = v.z as i8;
        i.z = i.aim_z;
        if label == "Defeat" && d.len() < 3 * M {
            i.action = Action::Strike;
            if d.len() < M {
                i.x = 0;
                i.z = 0;
            }
        } else if (c.reached < 4 || cursors[4] < 2 || d.y > M) && s.tick % 142 < 120 {
            i.action = Action::Jump;
        }
    }
    i
}

#[test]
#[ignore = "requires a local Overgrowth campaign installation"]
fn white_flags_from_start_to_victory_on_player_input_alone() {
    let manifest = lichenthrope::scenery::data()
        .unwrap()
        .join("Mods/wolfire_overgrowth_campaign/mod.xml");
    let start = campaign::load(&manifest, 7, 0, 1).unwrap();
    let mut serial = Simulation::with_parallel(start.clone(), false);
    let mut cursors = [0; 6];
    let mut inputs = vec![];
    while serial.state().game.winner.is_none() && inputs.len() < 18_000 {
        let i = steer(serial.state(), &mut cursors);
        inputs.push(i);
        serial.step(Commands::from([(1, i)]));
    }
    let s = serial.state();
    println!(
        "Played {} ticks through goal {}",
        s.tick,
        s.game.campaign.as_ref().unwrap().reached
    );
    assert_eq!(s.game.winner, Some(1));
    let mut parallel = lichenthrope::Timeline::new(start);
    for i in inputs {
        parallel.step(Commands::from([(1, i)]));
    }
    assert_eq!(s.hash(), parallel.state().hash());
    if let Ok(path) = std::env::var("LICHENTHROPE_WHITE_FLAGS_REPLAY") {
        parallel.save(&path).unwrap();
        let replay = lichenthrope::Recording::read(&path).unwrap();
        assert_eq!(s.hash(), replay.verify(false).unwrap());
        println!("Verified replay {path}");
    }
}
