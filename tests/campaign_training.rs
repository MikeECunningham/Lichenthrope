use lichenthrope::{Timeline, campaign, model::*};
#[test]
#[ignore = "requires local installed Training map"]
fn training_actions_skip_and_rewind() {
    let file = lichenthrope::scenery::data()
        .unwrap()
        .join("Levels/tutorial.xml");
    let s = campaign::load(&file, 7, 0, 1).unwrap();
    let mut t = Timeline::new(s);
    let anchors = &t.state().game.campaign.as_ref().unwrap().chapters[0].route;
    assert_ne!(anchors[0], anchors[1]);
    let step = |t: &mut Timeline, action, x| {
        t.step(Commands::from([(
            1,
            Input {
                action,
                x,
                ..Default::default()
            },
        )]))
    };
    for _ in 0..90 {
        step(&mut t, Action::Idle, 127);
    }
    assert_eq!(campaign::training::lesson(t.state()).unwrap().0, 2);
    for _ in 0..300 {
        if t.state().actors[&1].grounded {
            break;
        }
        step(&mut t, Action::Idle, 0);
    }
    for _ in 0..10 {
        step(&mut t, Action::Jump, 0);
    }
    assert_eq!(campaign::training::lesson(t.state()).unwrap().0, 3);
    step(&mut t, Action::Crouch, 0);
    assert_eq!(campaign::training::lesson(t.state()).unwrap().0, 4);
    for _ in 0..300 {
        if t.state().actors[&1].grounded {
            break;
        }
        step(&mut t, Action::Idle, 0);
    }
    step(&mut t, Action::Dodge, 127);
    assert_eq!(campaign::training::lesson(t.state()).unwrap().0, 5);
    for _ in 0..15 {
        let Some((i, _, task)) = campaign::training::lesson(t.state()) else {
            break;
        };
        use campaign::training::Lesson;
        match task {
            Lesson::Strike => assert_eq!(t.state().actors[&33].race, Race::Rabbit),
            Lesson::Knife => assert!(t.state().items.iter().any(|(_, g)| *g == Gear::Dagger)),
            Lesson::Sword => assert!(t.state().items.iter().any(|(_, g)| *g == Gear::Sword)),
            Lesson::Wolf => assert_eq!(t.state().actors[&33].race, Race::Wolf),
            _ => {}
        }
        step(&mut t, Action::Idle, 0);
        for _ in 0..3 * HZ {
            step(&mut t, Action::Guard, 0);
            if campaign::training::lesson(t.state()).is_none_or(|l| l.0 != i) {
                break;
            }
        }
    }
    assert_eq!(t.state().game.winner, Some(1));
    let (h, n) = (t.state().hash(), t.state().tick);
    t.seek(0).unwrap();
    t.seek(n).unwrap();
    assert_eq!(t.state().hash(), h);
}
