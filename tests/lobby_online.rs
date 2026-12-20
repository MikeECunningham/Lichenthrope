use lichenthrope::{
    Timeline,
    lobby::{
        Preset,
        room::{Edit, Guest, Host, Launch, Room, endpoint, probe},
    },
    model::{Arena, Commands, Input, Race},
};
use std::{
    thread,
    time::{Duration, Instant},
};

fn until(mut condition: impl FnMut() -> bool) {
    let start = Instant::now();
    while !condition() {
        assert!(
            start.elapsed() < Duration::from_secs(8),
            "Timed out waiting for lobby"
        );
        thread::sleep(Duration::from_millis(1));
    }
}
fn pump(host: &mut Host, guests: &mut [&mut Guest], f: impl Fn(&Host, &[&mut Guest]) -> bool) {
    until(|| {
        assert!(host.poll().unwrap().is_none());
        for g in guests.iter_mut() {
            assert!(g.poll().unwrap().is_none());
        }
        f(host, guests)
    })
}
fn launch(host: &mut Host, guests: &mut [&mut Guest], t: Timeline) -> Vec<Launch> {
    for g in guests.iter_mut() {
        g.ready(true).unwrap();
    }
    pump(host, guests, |h, _| h.room().can_start());
    host.start(t).unwrap();
    let mut links: Vec<Option<Launch>> = (0..=guests.len()).map(|_| None).collect();
    until(|| {
        if links[0].is_none() {
            links[0] = host.poll().unwrap();
        }
        for (i, g) in guests.iter_mut().enumerate() {
            if links[i + 1].is_none() {
                links[i + 1] = g.poll().unwrap();
            }
        }
        links.iter().all(Option::is_some)
    });
    links.into_iter().flatten().collect()
}

#[test]
fn split_guests_share_resolved_rules_and_rollback_mesh_then_resume_with_new_owners() {
    let mut p = Preset {
        damage: Some(132),
        limit: 42,
        ..Preset::default()
    };
    p.seats[1].human = true;
    let room = Room::fresh(&p, "Yard".into()).unwrap();
    let mut host = Host::bind("127.0.0.1:0", room).unwrap();
    let address = format!("localhost:{}", host.address().unwrap().port());
    let mut a = Guest::connect(&address, vec!["Lion".into(), "Mouse".into()]).unwrap();
    let mut b = Guest::connect(&address, vec!["Snake".into()]).unwrap();
    pump(&mut host, &mut [&mut a, &mut b], |_, g| {
        g.iter().all(|v| v.room().is_some_and(|r| r.players() == 5))
    });
    a.ready(true).unwrap();
    pump(&mut host, &mut [&mut a, &mut b], |h, _| {
        h.room().ready.len() == 1
    });
    host.edit(Edit::Race(2, Race::Cat)).unwrap();
    assert!(host.room().ready.is_empty());
    host.edit(Edit::Delay(3)).unwrap();
    host.edit(Edit::Swap(0, 4)).unwrap();
    pump(&mut host, &mut [&mut a, &mut b], |_, g| {
        g.iter()
            .all(|v| v.room().unwrap().slots[0].owner != Some(0))
    });
    p.seats = host.room().seats();
    let t = Timeline::with_seats(p.build(Arena::training()).unwrap(), &p.seats);
    let hash = t.state().hash();
    let mut links = launch(&mut host, &mut [&mut a, &mut b], t);
    assert_eq!(links[0].seats, vec![2, 5]);
    assert_eq!(links[1].seats, vec![1, 6]);
    assert_eq!(links[2].seats, vec![7]);
    for launch in &links {
        let t = launch.link.timeline();
        assert_eq!(t.state().hash(), hash);
        assert_eq!(t.state().rules.damage, 132);
        assert_eq!(t.state().actors[&3].race, Race::Cat);
        assert!(t.state().actors[&3].bot);
        assert_eq!(t.profile(5), "Lion");
    }
    until(|| {
        for launch in &mut links {
            let command: Commands = launch
                .seats
                .iter()
                .map(|&id| (id, Input::default()))
                .collect();
            launch.link.update_frame(command).unwrap();
        }
        links.iter().all(|l| l.link.rollback().confirmed() >= 124)
    });
    let path = std::env::temp_dir().join(format!("lt-lobby-{}.ltln", std::process::id()));
    links[0]
        .link
        .save_confirmed(path.to_str().unwrap())
        .unwrap();
    let saved = Timeline::load(path.to_str().unwrap()).unwrap();
    std::fs::remove_file(path).unwrap();
    let hash = saved.state().hash();
    let room = Room::saved(&saved, 1).unwrap();
    let mut host = Host::bind("127.0.0.1:0", room).unwrap();
    let address = host.address().unwrap().to_string();
    assert!(host.edit(Edit::ToggleBot(0)).is_err());
    assert!(host.edit(Edit::Remove(2)).is_err());
    host.edit(Edit::ToggleBot(2)).unwrap();
    assert_eq!(host.room().open(), 3);
    host.edit(Edit::ToggleBot(2)).unwrap();
    let mut a = Guest::connect(&address, vec!["".into(), "".into()]).unwrap();
    let mut b = Guest::connect(&address, vec!["".into(), "".into()]).unwrap();
    pump(&mut host, &mut [&mut a, &mut b], |_, g| {
        g.iter().all(|v| v.room().is_some_and(|r| r.players() == 5))
    });
    let links = launch(&mut host, &mut [&mut a, &mut b], saved);
    assert_eq!(links[0].seats, vec![1]);
    assert_eq!(links[1].seats, vec![2, 5]);
    for launch in links {
        assert_eq!(launch.link.timeline().state().hash(), hash);
        assert_eq!(launch.link.timeline().profile(5), "Lion");
        assert!(launch.link.timeline().state().tick >= 124);
    }
}

#[test]
fn multiple_seats_are_reserved_atomically_and_probes_do_not_unready_players() {
    let room = Room::fresh(&Preset::default(), "Yard".into()).unwrap();
    let mut host = Host::bind("127.0.0.1:0", room).unwrap();
    host.edit(Edit::Auto(false)).unwrap();
    host.edit(Edit::ToggleBot(2)).unwrap();
    let address = host.address().unwrap().to_string();
    let mut rejected = Guest::connect(&address, vec!["A".into(), "B".into()]).unwrap();
    until(|| {
        host.poll().unwrap();
        rejected.poll().is_err_and(|e| e.contains("enough"))
    });
    assert_eq!(host.room().open(), 1);
    let mut guest = Guest::connect(&address, vec!["Test".into()]).unwrap();
    pump(&mut host, &mut [&mut guest], |_, g| g[0].room().is_some());
    guest.ready(true).unwrap();
    pump(&mut host, &mut [&mut guest], |h, _| h.room().can_start());
    let worker = thread::spawn(move || probe(&address));
    until(|| {
        host.poll().unwrap();
        worker.is_finished()
    });
    let (status, _) = worker.join().unwrap().unwrap();
    assert_eq!(status.players, 2);
    assert_eq!(status.open, 0);
    assert!(!status.auto);
    assert!(host.room().can_start());
    drop(guest);
    until(|| {
        host.poll().unwrap();
        host.room().open() == 1
    });
    assert!(!host.room().can_start());
    assert_eq!(endpoint("::1").unwrap(), "[::1]:32570");
    assert_eq!(endpoint("localhost").unwrap(), "localhost:32570");
    assert!(endpoint("localhost:0").is_err());
}

#[test]
fn host_recovers_only_confirmed_frames_and_preserves_actual_ownership() {
    let p = Preset::default();
    let mut host = Host::bind("127.0.0.1:0", Room::fresh(&p, "test".into()).unwrap()).unwrap();
    let address = host.address().unwrap().to_string();
    let mut guest = Guest::connect(&address, vec!["Partner".into()]).unwrap();
    pump(&mut host, &mut [&mut guest], |h, _| h.room().players() == 2);
    host.edit(Edit::Swap(0, 4)).unwrap();
    host.edit(Edit::Delay(4)).unwrap();
    pump(&mut host, &mut [&mut guest], |_, g| {
        g[0].room().is_some_and(|r| r.delay == 4)
    });
    let mut p = p;
    p.seats = host.room().seats();
    let t = Timeline::with_seats(p.build(Arena::training()).unwrap(), &p.seats);
    let mut links = launch(&mut host, &mut [&mut guest], t);
    until(|| {
        for l in &mut links {
            l.link.update(Input::default()).unwrap();
        }
        links.iter().all(|l| l.link.rollback().confirmed() > 125)
    });
    assert_eq!(links[0].link.ping_ms(5), Some(0));
    assert!(links[0].link.ping_ms(1).is_some());
    assert!(Room::recover(&links[1].link).is_err());
    drop(links.pop());
    let l = &mut links[0].link;
    for _ in 0..180 {
        l.update(Input {
            x: 64,
            ..Default::default()
        })
        .unwrap();
    }
    assert!(l.interrupted());
    assert!(l.timeline().end() > l.rollback().confirmed());
    let (r, t) = Room::recover(l).unwrap();
    assert_eq!(t.end(), l.rollback().confirmed());
    assert_eq!(t.record().verify(true).unwrap(), t.state().hash());
    assert_eq!(r.delay, 4);
    assert_eq!(r.slots.iter().find(|s| s.owner == Some(0)).unwrap().id, 5);
    let mut h = Host::bind("127.0.0.1:0", r).unwrap();
    let mut g = Guest::connect(&h.address().unwrap().to_string(), vec!["Partner".into()]).unwrap();
    pump(&mut h, &mut [&mut g], |_, g| {
        g[0].room().is_some_and(|r| r.players() == 2)
    });
    let hash = t.state().hash();
    let restarted = launch(&mut h, &mut [&mut g], t);
    assert_eq!(restarted[0].seats, [5]);
    assert_eq!(restarted[1].seats, [1]);
    for x in restarted {
        assert_eq!(x.link.timeline().state().hash(), hash);
    }
}

#[test]
fn solo_save_opens_a_bot_for_a_guest_and_records_the_handoff() {
    let p = Preset::default();
    let mut game = Timeline::new(p.build(Arena::training()).unwrap());
    for _ in 0..37 {
        game.step(Commands::default());
    }
    let slot = game.state().actors[&2].clone();
    assert!(slot.bot);
    let prefix = game.state().hash();
    let room = Room::saved(&game, 1).unwrap();
    assert_eq!(room.open(), 0);
    let mut host = Host::bind("127.0.0.1:0", room).unwrap();
    host.edit(Edit::ToggleBot(1)).unwrap();
    let mut guest =
        Guest::connect(&host.address().unwrap().to_string(), vec!["Joiner".into()]).unwrap();
    pump(&mut host, &mut [&mut guest], |h, g| {
        h.room().players() == 2 && g[0].room().is_some_and(|r| r.players() == 2)
    });
    assert!(host.edit(Edit::ToggleBot(1)).is_err());
    let mut links = launch(&mut host, &mut [&mut guest], game);
    assert_eq!(links[1].seats, [2]);
    for link in &links {
        let t = link.link.timeline();
        let actor = &t.state().actors[&2];
        assert!(!actor.bot);
        let mut expected = slot.clone();
        expected.bot = false;
        assert_eq!(*actor, expected);
        assert_ne!(t.state().hash(), prefix);
        assert_eq!(t.record().verify(false).unwrap(), t.state().hash());
    }
    until(|| {
        for l in &mut links {
            l.link
                .update(Input {
                    x: 50,
                    ..Default::default()
                })
                .unwrap();
        }
        links.iter().all(|l| l.link.rollback().confirmed() > 56)
    });
    let (r, t) = Room::recover(&links[0].link).unwrap();
    assert_eq!(r.open(), 1);
    assert_eq!(t.record().verify(true).unwrap(), t.state().hash());
}
#[test]
fn controller_changes_at_checkpoint_and_between_keys_survive_loading_and_branching() {
    let p = Preset::default();
    let mut game = Timeline::new(p.build(Arena::training()).unwrap());
    for _ in 0..240 {
        game.step(Commands::default());
    }
    let initial = game.state().hash();
    for ids in [&[][..], &[1, 1], &[1, 20], &[0], &[33]] {
        assert!(game.assign_humans(ids).is_err());
        assert_eq!(game.state().hash(), initial);
    }
    game.assign_humans(&[1, 2]).unwrap();
    let joined = game.state().hash();
    for _ in 0..11 {
        game.step(
            [(
                2,
                Input {
                    x: 42,
                    ..Default::default()
                },
            )]
            .into(),
        );
    }
    game.assign_humans(&[1]).unwrap();
    for _ in 0..6 {
        game.step(Commands::default());
    }
    let end = game.state().hash();
    assert_eq!(game.record().verify(false).unwrap(), end);
    let name = std::env::temp_dir().join(format!("lt-handoff-{}.ltln", std::process::id()));
    let path = name.to_str().unwrap();
    game.save(path).unwrap();
    let mut restored = Timeline::load(path).unwrap();
    assert_eq!(restored.state().hash(), end);
    restored.seek(238).unwrap();
    assert!(restored.state().actors[&2].bot);
    restored.seek(240).unwrap();
    assert_eq!(restored.state().hash(), joined);
    restored.seek(256).unwrap();
    assert!(restored.state().actors[&2].bot);
    restored.seek(244).unwrap();
    assert!(!restored.state().actors[&2].bot);
    for _ in 0..13 {
        restored.step(Commands::default());
    }
    assert!(!restored.state().actors[&2].bot);
    assert_eq!(
        restored.record().verify(true).unwrap(),
        restored.state().hash()
    );
    game.save_at(path, 247).unwrap();
    let cut = Timeline::load(path).unwrap();
    assert!(!cut.state().actors[&2].bot);
    assert_eq!(cut.record().verify(false).unwrap(), cut.state().hash());
    std::fs::remove_file(path).unwrap();
}
#[test]
fn survival_enemies_do_not_become_seats() {
    use lichenthrope::modes::Mode;
    let s = lichenthrope::model::State::new(Mode::Survival, 7, Arena::training());
    let id = *s.actors.keys().last().unwrap();
    assert!((3..=32).contains(&id));
    let mut t = Timeline::new(s);
    let r = Room::saved(&t, 1).unwrap();
    assert_eq!(r.slots.len(), 2);
    assert!(!t.playable(id));
    assert!(t.assign_humans(&[1, id]).is_err());
}
