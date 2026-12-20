use lichenthrope::{Recording, Timeline, campaign, model::*, modes};
use std::{fs, path::PathBuf};

#[test]
#[ignore = "requires OVERGROWTH_DATA pointing to the stock Data folder"]
fn stock_campaign() {
    let manifest = lichenthrope::scenery::data()
        .expect("Install Overgrowth or set OVERGROWTH_DATA")
        .join("Mods/wolfire_overgrowth_campaign/mod.xml");
    let mut state = campaign::load(&manifest, 7, 0, 0).unwrap();
    let book = state.game.campaign.as_ref().unwrap();
    assert_eq!(book.chapters[0].id, "river_village_intro");
    assert_eq!(book.chapters.last().unwrap().id, "sky_ark");
    assert!(book.chapters.len() >= 29);
    for c in &book.chapters {
        println!(
            "{}    enemies {}   checkpoints {}   terrain {}",
            c.arena.name,
            c.enemies.len(),
            c.route.len(),
            c.arena.blocks.len()
        );
        for actor in std::iter::once(&c.player).chain(c.enemies.iter()) {
            assert!(actor.alive());
            assert!(
                c.arena.headroom(actor.pos),
                "blocked campaign spawn in {}",
                c.id
            );
            assert_eq!(
                c.arena.floor(actor.pos),
                Some(actor.pos.y),
                "{}: {:?}",
                c.id,
                actor.pos
            );
        }
    }
    use campaign::story::Op;
    let mut totals = [0usize; 4];
    let mut hints = 0;
    for chapter in &book.chapters {
        let script = chapter
            .story
            .as_ref()
            .expect("every stock level has a goal controller");
        assert!(!script.score.is_empty(), "missing music on {}", chapter.id);
        hints += script.lessons.len();
        for g in &script.goals {
            for z in g.checkpoint.iter().chain(&g.alternates) {
                assert_eq!(
                    chapter.arena.floor(z.site),
                    Some(z.site.y),
                    "{}",
                    chapter.id
                );
                assert!(chapter.arena.headroom(z.site), "{}", chapter.id);
                if chapter.id == "construction_site_cliff" {
                    // The climbing route starts in a valley. Sampling the
                    // heightmap with inverted rows shifts it 40m upward.
                    assert!(
                        (z.site.y - z.center.y).abs() < 9 * M,
                        "mismatched checkpoint {z:?}"
                    );
                }
            }
        }
        totals[0] += script.goals.len();
        totals[1] += script.scenes.len();
        for scene in script.scenes.values() {
            for op in &scene.program {
                if let Op::Speak(_) = op {
                    totals[2] += 1;
                }
                if let Op::Camera(_) = op {
                    totals[3] += 1;
                }
            }
        }
    }
    println!("Overgrowth {hints} tutorial triggers");
    assert_eq!(hints, 12);
    let patrols = book
        .chapters
        .iter()
        .flat_map(|ch| ch.enemies.iter())
        .filter(|a| a.patrol.is_some())
        .count();
    println!("Totals for goals, scenes, lines, shots: {totals:?}. Patrols: {patrols}");
    assert!(
        book.chapters
            .iter()
            .flat_map(|ch| ch.story.as_ref().unwrap().scenes.values())
            .flat_map(|s| &s.program)
            .any(|op| matches!(op,Op::Speak(line) if line.voice>0 && line.color.is_some()))
    );
    assert!(patrols > 0);
    assert_eq!(book.chapters.len(), 29);
    assert!(totals[0] > 120 && totals[1] >= 107 && totals[2] >= 596 && totals[3] >= 171);
    // Supply only physical trigger entry, the deaths of active targets,
    // and elapsed ticks. Every script instruction and chapter transition
    // runs through the same interpreter that commits gameplay.
    let mut played = 0;
    for _ in 0..4096 {
        if state.game.winner.is_some() {
            break;
        }
        let c = state.game.campaign.as_ref().unwrap();
        let script = c.chapters[c.index].story.as_ref().unwrap();
        if c.progress.line.is_some() {
            state.tick += c.progress.duration;
            assert!(campaign::step_cinematic(&mut state, &Commands::new()));
            played += 1;
            continue;
        }
        state.tick += 1;
        if let Some((at, _)) = c.progress.pending {
            state.tick = state.tick.max(at);
        } else if !c.progress.complete {
            let g = &script.goals[c.reached];
            if let Some(z) = g.checkpoint {
                state.actors.get_mut(&1).unwrap().pos = z.site;
            } else if g.defeat.is_empty() || g.defeat.iter().any(|id| script.neutral.contains(id)) {
                if let Some((_, t)) = script.triggers.iter().find(|(key, t)| {
                    !c.progress.disabled.contains(key)
                        && script.scenes[&t.scene].program.contains(&Op::Win)
                }) {
                    state.actors.get_mut(&1).unwrap().pos = t.zone.site;
                }
            } else {
                for &key in &g.defeat {
                    if let Some(id) = script.actor_id(c.index, key) {
                        let a = state.actors.get_mut(&id).unwrap_or_else(|| {
                            panic!(
                                "disabled target {key} on level {} goal {}",
                                c.index, c.reached
                            )
                        });
                        assert_eq!(a.team, 2, "friendly target {key} on {}", c.index);
                        a.hp = 0;
                    }
                }
            }
        }
        modes::advance(&mut state, &[]);
    }
    let c = state.game.campaign.as_ref().unwrap();
    println!(
        "Playback ended at {} goal {}, {played} lines advanced",
        c.index, c.reached
    );
    assert_eq!(c.index, 28);
    assert!(played > 450);
    assert_eq!(state.game.scores.get(&1), Some(&29));
    assert_eq!(state.game.winner, Some(1));
}

struct MapData(PathBuf);
impl MapData {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "lichenthrope-campaign-{name}-{}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        for dir in ["Models", "Objects", "Levels"] {
            fs::create_dir_all(root.join("Data").join(dir)).unwrap();
        }
        let write = |path: &str, data: &str| fs::write(root.join("Data").join(path), data).unwrap();
        write("Models/tile.obj", "v -20 0 -20\nv 20 0 20\n");
        write(
            "Models/tile_col.obj",
            "v -20 0 -20\nv -20 0 20\nv 20 0 20\nv 20 0 -20\nf 1 2 3 4\n",
        );
        write(
            "Objects/tile.xml",
            "<Object><Model>Data/Models/tile.obj</Model></Object>",
        );
        let map = r#"<ActorObjects><EnvObject t0="0" t1="0" t2="0" type_file="Data/Objects/tile.xml"/>
        <ActorObject is_player="1" t0="0" t1="1" t2="0"><parameter name="Teams" val="a"/>
        <ItemConnection id="8"/></ActorObject>
        <ItemObject id="8" type_file="Data/Items/staff.xml" t0="0" t1="1" t2="0"/>
        <ActorObject t0="1" t1="1" t2="1"><parameter name="Teams" val="a, b"/></ActorObject>
        <Hotspot t0="11" t1="1" t2="0"><parameter name="checkpoint_id" val="0"/></Hotspot>"#;
        write("Levels/one.xml", &format!("{map}</ActorObjects>"));
        let guard = r#"<ActorObject t0="-14" t1="1" t2="0" type_file="Data/Objects/characters/cats/cat_actor.xml"><parameter name="Teams" val="b"/></ActorObject>"#;
        write("Levels/two.xml", &format!("{map}{guard}</ActorObjects>"));
        fs::write(
            root.join("mod.xml"),
            r#"<Mod><Campaign>
        <Level id="exit" title="Start">one.xml</Level>
        <Level id="fight" title="End">two.xml</Level>
        </Campaign></Mod>"#,
        )
        .unwrap();
        Self(root)
    }
}
impl Drop for MapData {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn seeking_across_levels_uses_the_recorded_map_and_cast_even_without_the_mod() {
    let data = MapData::new("seek");
    let mut s = campaign::load(&data.0.join("mod.xml"), 9482, 0, 0).unwrap();
    assert_eq!(s.actors.len(), 1);
    assert_eq!(s.actors[&1].gear, Gear::Staff);
    assert!(s.items.is_empty());
    s.actors.get_mut(&1).unwrap().xp = 25;
    let mut t = Timeline::new(s);
    let run = Commands::from([(
        1,
        Input {
            x: 127,
            ..Default::default()
        },
    )]);
    for _ in 0..200 {
        if t.state().arena.name == "End" {
            break;
        }
        t.step(run.clone());
    }
    let changed = t.state().tick;
    assert_eq!(t.state().arena.name, "End");
    assert_eq!(t.state().actors.len(), 2);
    assert_eq!(t.state().actors[&1].xp, 25);
    assert!(
        t.state()
            .actors
            .values()
            .any(|a| a.bot && a.race == Race::Cat)
    );
    while t.state().tick < 260 {
        t.step(Commands::new());
    }
    let hash = t.state().hash();
    let path = data.0.join("test.odtln");
    let path = path.to_str().unwrap();
    t.save(path).unwrap();
    fs::remove_dir_all(data.0.join("Data")).unwrap();
    fs::remove_file(data.0.join("mod.xml")).unwrap();
    assert_eq!(Recording::read(path).unwrap().verify(false).unwrap(), hash);
    let mut restore = Timeline::load(path).unwrap();
    assert_eq!(restore.state().hash(), hash);
    restore.seek(changed - 1).unwrap();
    assert_eq!(restore.state().arena.name, "Start");
    restore.seek(changed).unwrap();
    assert_eq!(restore.state().arena.name, "End");
    restore.seek(260).unwrap();
    assert_eq!(restore.state().hash(), hash);
}

#[test]
fn manifests_are_bounded_to_selected_data_and_ranges() {
    let data = MapData::new("bounds");
    let path = data.0.join("mod.xml");
    let s = campaign::load(&path, 1, 1, 1).unwrap();
    assert_eq!(s.arena.name, "End");
    assert_eq!(s.game.campaign.as_ref().unwrap().chapters.len(), 1);
    assert!(campaign::load(&path, 1, 2, 1).is_err());
    fs::write(
        &path,
        r#"<Campaign><Level>../../mod.xml</Level></Campaign>"#,
    )
    .unwrap();
    assert!(campaign::load(&path, 1, 0, 0).is_err());
}

#[test]
fn teammate_can_reach_exit_and_both_slots_move_forward() {
    let data = MapData::new("split");
    let mut s = campaign::load(&data.0.join("mod.xml"), 897, 0, 0).unwrap();
    campaign::join(&mut s, 2).unwrap();
    assert!(campaign::join(&mut s, 2).is_err());
    s.actors.get_mut(&1).unwrap().hp = 0;
    let exit = s.game.campaign.as_ref().unwrap().chapters[0].route[0];
    let partner = s.actors.get_mut(&2).unwrap();
    partner.xp = 916;
    partner.pos = exit;
    s.tick += 1;
    modes::advance(&mut s, &[]);
    assert_eq!(s.arena.name, "End");
    assert_eq!(s.actors[&2].xp, 916);
    assert!(s.actors[&1].alive() && s.actors[&2].alive());
    assert!(!s.actors[&1].bot && !s.actors[&2].bot);
    assert_ne!(s.actors[&1].pos, s.actors[&2].pos);
    assert_eq!(s.actors.len(), 3);
}

fn scripted_map(name: &str) -> MapData {
    let data = MapData::new(name);
    let lines = data.0.join("Data/Dialogues");
    fs::create_dir_all(&lines).unwrap();
    fs::write(
        lines.join("opening.txt"),
        r#"#name "Opening"
set_cam 1.25 2.5 3 -7.5 -14 0 66
set_character_pos 1 -1 1 0 90
send_character_message 1 "set_animation \"Data/Animations/test_pose.anm\""
set_dialogue_color 1 1 0.5 0
say 1 "Test hero" "Ready? [pause] Let's go."
say 2 "Test guide" "Mind the \"step\"!"
"#,
    )
    .unwrap();
    fs::write(
        lines.join("end.txt"),
        r#"#name "Closing"
say 1 "Guide" "Safe."
send_global_message "levelwin"
"#,
    )
    .unwrap();
    fs::write(data.0.join("Data/Levels/one.xml"),r#"<ActorObjects>
        <EnvObject t0="0" t1="0" t2="0" type_file="Data/Objects/tile.xml"/>
        <ActorObject id="0" is_player="1" t0="0" t1="1" t2="0"><parameter name="Teams" val="a"/></ActorObject>
        <ActorObject id="32" t0="-7" t1="1" t2="0"><parameter name="Teams" val="a,b"/></ActorObject>
        <ActorObject id="81" t0="16" t1="1" t2="0"><parameter name="Teams" val="b"/></ActorObject>
        <ActorObject id="7" t0="0" t1="1" t2="-14"><parameter name="Teams" val="a"/><parameter name="Static" val="true"/></ActorObject>
        <Hotspot id="10"><parameters>
          <parameter name="goal_0" val="reach 3"/><parameter name="goal_0_pre" val="dialogue &quot;Opening&quot;"/>
          <parameter name="goal_1" val="spawn_defeat 81 no_delay"/>
          <parameter name="goal_1_pre" val="activate 7"/>
          <parameter name="goal_1_post" val="dialogue_fade Closing"/>
          <parameter name="player_spawn" val="23"/>
        </parameters></Hotspot>
        <Hotspot id="80" t0="10" t1="1" t2="0"><parameter name="checkpoint_id" val="3"/></Hotspot>
        <PlaceholderObject id="23" t0="8" t1="1" t2="0"/>
        <PlaceholderObject id="40"><parameter name="Dialogue" val="Data/Dialogues/opening.txt"/>
          <parameter name="DisplayName" val="Opening"/><parameter name="obj_1" val="41"/><parameter name="obj_2" val="42"/>
        </PlaceholderObject>
        <PlaceholderObject id="41"><Connection id="0"/></PlaceholderObject>
        <PlaceholderObject id="42"><Connection id="32"/></PlaceholderObject>
        <PlaceholderObject id="43"><parameter name="Dialogue" val="Data/Dialogues/end.txt"/>
          <parameter name="DisplayName" val="Closing"/><parameter name="obj_1" val="42"/>
        </PlaceholderObject>
    </ActorObjects>"#).unwrap();
    data
}
fn command(action: Action) -> Commands {
    Commands::from([(
        1,
        Input {
            x: 127,
            action,
            ..Default::default()
        },
    )])
}

#[test]
fn cinema_freezes_combat_and_replays_without_source_files() {
    let data = scripted_map("cinema");
    let mut s = campaign::load(&data.0.join("mod.xml"), 12, 0, 1).unwrap();
    let p = &s.game.campaign.as_ref().unwrap().progress;
    assert_eq!(p.stage[&1].clip, "test_pose");
    assert_eq!(p.shot.unwrap().eye, V::new(M * 5 / 4, M * 5 / 2, 3 * M));
    assert_eq!(p.line.as_ref().unwrap().text, "Ready?  Let's go.");
    let start = s.actors.clone();
    s.rules.programs.insert(
        "events".into(),
        lichenthrope::script::compile("void OnCheckpoint(){Remember(0,checkpoint);}").unwrap(),
    );
    let mut t = Timeline::new(s);
    for _ in 0..20 {
        t.step(command(Action::Strike));
    }
    assert_eq!(&t.state().actors, &start);
    t.step(command(Action::Interact));
    let hash = t.state().hash();
    for _ in 0..20 {
        t.step(command(Action::Interact));
    }
    assert_eq!(
        t.state()
            .game
            .campaign
            .as_ref()
            .unwrap()
            .progress
            .line
            .as_ref()
            .unwrap()
            .text,
        "Mind the \"step\"!"
    );
    t.step(Commands::new());
    t.step(command(Action::Dodge));
    assert!(
        t.state()
            .game
            .campaign
            .as_ref()
            .unwrap()
            .progress
            .line
            .is_none()
    );
    for _ in 0..600 {
        if t.state().game.campaign.as_ref().unwrap().reached == 1 {
            break;
        }
        t.step(command(Action::Idle));
    }
    assert_eq!(t.state().game.campaign.as_ref().unwrap().reached, 1);
    assert_eq!(t.state().scripts.cells("events", 1)[0], 1);
    let path = data.0.join("movie.ltln");
    let path = path.to_str().unwrap();
    t.save(path).unwrap();
    fs::remove_dir_all(data.0.join("Data")).unwrap();
    let mut load = Timeline::load(path).unwrap();
    assert_eq!(t.state().hash(), load.state().hash());
    load.seek(21).unwrap();
    assert_eq!(load.state().hash(), hash);
    assert_eq!(
        Recording::read(path).unwrap().verify(true).unwrap(),
        t.state().hash()
    );
}

#[test]
fn script_reinforcements_alliances_rally_and_recruits() {
    let data = scripted_map("reinforcement");
    let mut s = campaign::load(&data.0.join("mod.xml"), 14, 0, 0).unwrap();
    let script = s.game.campaign.as_ref().unwrap().chapters[0]
        .story
        .as_ref()
        .unwrap();
    let ally = script.actor_id(0, 7).unwrap();
    assert!(ally > 32, "scripted cast must leave all lobby seats free");
    let foe = script.actor_id(0, 81).unwrap();
    let civilian = script.actor_id(0, 32).unwrap();
    let zone = script.goals[0].checkpoint.unwrap();
    let rally = script.goals[0].rally.unwrap();
    let recruit = 0x60000321;
    let mut bot = Actor::new(1, true, rally + V::new(0, 0, 2 * M), Race::Cat);
    s.progression.builds.entry(1).or_default().race = Some(Race::Cat);
    s.actors.get_mut(&1).unwrap().armor = 12;
    bot.xp = 677;
    bot.armor = 8;
    s.actors.insert(recruit, bot);
    assert!(!s.actors.contains_key(&foe));
    assert!(campaign::passive(&s, ally));
    assert!(campaign::step_cinematic(&mut s, &command(Action::Dodge)));
    s.actors.get_mut(&1).unwrap().pos = zone.site;
    modes::advance(&mut s, &[]);
    s.tick += u64::from(HZ);
    modes::advance(&mut s, &[]);
    assert!(!campaign::passive(&s, ally));
    assert!(modes::hostile(&s, ally, foe));
    assert!(!modes::hostile(&s, civilian, foe));
    let a = s.actors.get_mut(&1).unwrap();
    a.hp = 0;
    a.dead_ticks = s.game.options.respawn_ticks;
    modes::advance(&mut s, &[]);
    assert_eq!(s.actors[&1].pos, rally);
    s.actors.get_mut(&foe).unwrap().hp = 0;
    modes::advance(&mut s, &[]);
    s.tick += u64::from(2 * HZ);
    modes::advance(&mut s, &[]);
    assert_eq!(
        s.game
            .campaign
            .as_ref()
            .unwrap()
            .progress
            .line
            .as_ref()
            .unwrap()
            .speaker,
        "Guide"
    );
    assert!(campaign::step_cinematic(&mut s, &command(Action::Dodge)));
    modes::advance(&mut s, &[]);
    assert_eq!(s.arena.name, "End");
    assert_eq!(s.actors[&1].race, Race::Cat);
    assert_eq!(
        s.actors[&1].max_hp,
        Actor::new(1, false, V::ZERO, Race::Cat).max_hp
    );
    assert_eq!(s.actors[&1].armor, 12);
    assert_eq!(s.actors[&recruit].xp, 677);
    assert_eq!(s.actors[&recruit].armor, 8);
    assert!(!s.actors.contains_key(&foe));
}

#[test]
#[ignore = "requires the three additional installed story manifests"]
fn additional_campaigns() {
    use campaign::story::Op;
    let root = lichenthrope::scenery::data().unwrap().join("Mods");
    let mut errors = vec![];
    for (name, count) in [
        ("wolfire_lugaru_campaign", 21),
        ("wolfire_drika", 10),
        ("wolfire_timbles_therium", 47),
    ] {
        let file = root.join(name).join("mod.xml");
        match campaign::load(&file, 91, 0, 0) {
            Err(e) => errors.push(format!("{name}: {e}")),
            Ok(state) => {
                let c = state.game.campaign.as_ref().unwrap();
                let mut scenes = 0;
                let mut lines = 0;
                let mut branches = 0;
                let mut lessons = 0;
                for ch in &c.chapters {
                    let script = ch.story.as_ref().unwrap();
                    scenes += script.scenes.len();
                    lessons += script.lessons.len();
                    if script.score.is_empty() {
                        println!("No score {name} {}", ch.id)
                    }
                    lines += script
                        .scenes
                        .values()
                        .flat_map(|s| &s.program)
                        .filter(|op| matches!(op, Op::Speak(_)))
                        .count();
                    branches += script.links.as_ref().map_or(0, |m| m.len());
                    println!(
                        "{name} {} goals {} triggers {} exits {} blocks {}",
                        ch.id,
                        script.goals.len(),
                        script.triggers.len(),
                        script
                            .triggers
                            .values()
                            .filter(|t| script.is_exit(t))
                            .count(),
                        ch.arena.blocks.len()
                    );
                }
                println!(
                    "{name} {} levels {scenes} scenes {lines} lines {branches} links",
                    c.chapters.len()
                );
                let patrols = c
                    .chapters
                    .iter()
                    .flat_map(|ch| ch.enemies.iter())
                    .filter(|a| a.patrol.is_some())
                    .count();
                println!("{name} {patrols} patrols");
                assert!(patrols > 0);
                assert_eq!(
                    lessons,
                    match name {
                        "wolfire_lugaru_campaign" => 0,
                        "wolfire_drika" => 6,
                        _ => 11,
                    }
                );
                assert_eq!(count, c.chapters.len());
                match name {
                    "wolfire_lugaru_campaign" => assert_eq!(play_route(state, "", false).len(), 21),
                    "wolfire_drika" => {
                        assert_eq!(
                            play_route(state.clone(), "", true).last().unwrap(),
                            "level_9"
                        );
                        assert_eq!(play_route(state, "", false).last().unwrap(), "level_10");
                    }
                    _ => {
                        assert_eq!(
                            play_route(state.clone(), "a", false).last().unwrap(),
                            "e-a4-a2"
                        );
                        assert_eq!(play_route(state, "b", false).last().unwrap(), "e-b4-b2");
                    }
                }
            }
        }
    }
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn named_routes_choose_a_level_by_lethality_and_do_not_fall_through() {
    let data = MapData::new("branches");
    let base = data.0.join("Data");
    fs::create_dir_all(base.join("Dialogues")).unwrap();
    fs::write(
        base.join("Dialogues/safe.txt"),
        "send_global_message \"levelwin quiet\"",
    )
    .unwrap();
    fs::write(
        base.join("Dialogues/messy.txt"),
        "send_global_message \"levelwin loud\"",
    )
    .unwrap();
    fs::write(base.join("Levels/one.xml"),r#"<ActorObjects>
        <EnvObject t0="0" t1="0" t2="0" type_file="Data/Objects/tile.xml"/>
        <ActorObject id="3" is_player="1" t0="0" t1="1" t2="0"><parameter name="Teams" val="a"/></ActorObject>
        <ActorObject id="8" t0="15" t1="1" t2="0"><parameter name="Teams" val="b"/></ActorObject>
        <Hotspot id="10" type_file="Data/Objects/Hotspots/lethality_dialogue.xml" t0="0" t1="1" t2="0">
          <parameter name="Lethal Dialogue" val="Messy"/>
          <parameter name="Non Lethal Dialogue" val="Quiet"/>
          <parameter name="Non Lethal Ghost Dialogue" val="Quiet"/>
        </Hotspot>
        <PlaceholderObject id="40"><parameter name="Dialogue" val="Data\Dialogues\safe.txt"/>
          <parameter name="DisplayName" val="Quiet"/>
        </PlaceholderObject>
        <PlaceholderObject id="43"><parameter name="Dialogue" val="Data/Dialogues/messy.txt"/>
          <parameter name="DisplayName" val="Messy"/>
        </PlaceholderObject>
    </ActorObjects>"#).unwrap();
    fs::write(
        data.0.join("mod.xml"),
        r#"<Campaign main_script="therium_campaign.as">
        <Level id="fork" path="one.xml"><Parameter name="root"><Parameter name="levelnext">
            <Parameter name="quiet" value="happy"/><Parameter name="loud" value="sad"/>
        </Parameter></Parameter></Level>
        <Level id="sad" path="two.xml"></Level>
        <Level id="happy" path="two.xml"></Level>
    </Campaign>"#,
    )
    .unwrap();
    let state = campaign::load(&data.0.join("mod.xml"), 7, 0, 0).unwrap();
    for (hp, bleed, ending) in [(1000, 1000, "happy"), (0, 1000, "happy"), (0, 0, "sad")] {
        let mut s = state.clone();
        let guard = s.actors.values_mut().find(|a| a.team != 1).unwrap();
        guard.hp = hp;
        guard.bleed = bleed;
        modes::advance(&mut s, &[]);
        assert_eq!(s.arena.name, ending);
        for a in s.actors.values_mut().filter(|a| a.team != 1) {
            a.hp = 0;
        }
        for _ in 0..4 {
            s.tick += u64::from(4 * HZ);
            modes::advance(&mut s, &[]);
        }
        assert_eq!(s.game.winner, Some(1));
        assert_eq!(s.arena.name, ending);
    }
}

// Exercise real branch transitions independently of bot combat, geometry and
// player skill. The selected path is a preference among available exits.
// Progress and route state are read-only to this test.
fn play_route(mut state: State, path: &str, lethal: bool) -> Vec<String> {
    use campaign::story::Op;
    let mut visited = vec![];
    let mut spoken = 0;
    for _ in 0..4096 {
        if state.game.winner == Some(1) {
            println!("Playback {path} / lethal {lethal}, {spoken} lines through {visited:?}");
            return visited;
        }
        let c = state.game.campaign.as_ref().unwrap();
        let chapter = &c.chapters[c.index];
        let script = chapter.story.as_ref().unwrap();
        if visited.last() != Some(&chapter.id) {
            visited.push(chapter.id.clone());
        }
        if c.progress.line.is_some() {
            state.tick += c.progress.duration;
            assert!(campaign::step_cinematic(&mut state, &Commands::new()));
            spoken += 1;
            continue;
        }
        state.tick += 1;
        if let Some((at, _)) = c.progress.pending {
            state.tick = state.tick.max(at);
        } else if !c.progress.complete {
            let g = script.goals.get(c.reached);
            if let Some(z) = g.and_then(|g| g.checkpoint) {
                state.actors.get_mut(&1).unwrap().pos = z.site;
            } else {
                for a in state.actors.values_mut().filter(|a| a.team != 1) {
                    a.hp = 0;
                    if lethal {
                        a.bleed = 0;
                    }
                }
                if g.is_none_or(|g| {
                    g.defeat.is_empty() || g.defeat.iter().any(|key| script.neutral.contains(key))
                }) {
                    let exit = script
                        .triggers
                        .iter()
                        .filter_map(|(key, t)| {
                            if c.progress.disabled.contains(key) || t.ignore_players {
                                return None;
                            }
                            let name = script.dialogue(t, &state);
                            let mut branch = t.branch.as_deref();
                            if let Some(name) = name {
                                let ops = &script.scenes[name].program;
                                if !ops.contains(&Op::Win) {
                                    return None;
                                }
                                branch = ops.iter().find_map(|op| match op {
                                    Op::Branch(v) => Some(v.as_str()),
                                    _ => None,
                                });
                            } else if branch.is_none() {
                                return None;
                            }
                            Some((branch != Some(path), t.zone.site))
                        })
                        .min_by_key(|(other, _)| *other);
                    if let Some((_, p)) = exit {
                        let hero = state.actors.get_mut(&1).unwrap();
                        hero.pos = p;
                        hero.action = Action::Interact;
                    }
                }
            }
        }
        modes::advance(&mut state, &[]);
    }
    let c = state.game.campaign.as_ref().unwrap();
    panic!(
        "Could not reach an ending, visited {visited:?}, goal {}, occupants {:?}",
        c.reached, c.progress.occupied
    );
}

#[test]
fn starting_equipment_moves_the_paid_item_serial_with_its_slot() {
    let data = MapData::new("serial");
    let mut state = campaign::load(&data.0.join("mod.xml"), 4, 0, 0).unwrap();
    let mut player = state.actors[&1].clone();
    player.gear = Gear::Dagger;
    player.pos = state.game.campaign.as_ref().unwrap().chapters[0].route[0];
    state.actors.insert(1, player);
    let weapons = &mut state.progression.weapons;
    weapons.push(Default::default());
    weapons[0].gear = Gear::Dagger;
    weapons[0].buyer = 1;
    weapons[0].assigned = Some((1, 0));
    weapons[0].held = Some((1, 0));
    modes::advance(&mut state, &[]);
    assert_eq!(state.arena.name, "End");
    assert_eq!(state.actors[&1].gear, Gear::Staff);
    assert_eq!(state.actors[&1].slots()[2], Gear::Dagger);
    assert_eq!(state.progression.weapons[0].held, Some((1, 2)));
    assert_eq!(state.progression.serial(1, 0), 0);
    assert_eq!(state.progression.serial(1, 2), 1);
}

#[test]
fn tutorial_trigger_and_music_survive_serialization_per_player() {
    let data = scripted_map("tutorial");
    let path = data.0.join("Data/Levels/one.xml");
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace(
            "<Hotspot id=\"10\"><parameters>",
            r#"
       <Hotspot id="55" type_file="Data/Objects/Hotspots/tutorial.xml" t0="-14" t1="1" t2="0">
           <parameter name="Type" val="jump_climb"/>
       </Hotspot>
       <Hotspot id="10"><parameters>
           <parameter name="music" val="slaver"/>
    "#,
        )
        .replace("activate 7", "activate 7 disable 55 music_layer_override 3");
    fs::write(&path, text).unwrap();
    let mut s = campaign::load(&data.0.join("mod.xml"), 1, 0, 1).unwrap();
    campaign::join(&mut s, 2).unwrap();
    let c = s.game.campaign.as_ref().unwrap();
    let script = c.chapters[0].story.as_ref().unwrap();
    assert_eq!(script.score, "slaver");
    assert_eq!(c.progress.music, -1);
    let target = script.goals[0].checkpoint.unwrap().site;
    s.actors.get_mut(&2).unwrap().pos = script.lessons[&55].0.site;
    assert_eq!(campaign::story::lesson(&s, 2), None);
    assert!(campaign::step_cinematic(&mut s, &command(Action::Dodge)));
    assert_eq!(campaign::story::lesson(&s, 1), None);
    let mut s: State = rmp_serde::from_slice(&rmp_serde::to_vec(&s).unwrap()).unwrap();
    assert_eq!(campaign::story::lesson(&s, 2), Some("jump_climb"));
    s.actors.get_mut(&1).unwrap().pos = target;
    modes::advance(&mut s, &[]);
    s.tick += u64::from(HZ);
    modes::advance(&mut s, &[]);
    assert_eq!(s.game.campaign.as_ref().unwrap().progress.music, 3);
    assert_eq!(campaign::story::lesson(&s, 2), None);
}

#[test]
fn fall_hotspot_kills_in_simulation_and_restarts_from_the_last_rally() {
    let data = scripted_map("fall_zone");
    let level = data.0.join("Data/Levels/one.xml");
    let xml = fs::read_to_string(&level).unwrap().replace("</ActorObjects>", r#"
        <Hotspot id="2" t0="-14" t1="1" t2="0"><parameter name="checkpoint_id" val="0"/><parameter name="fall_death" val=""/></Hotspot>
        <Hotspot id="3" t0="-12" t1="1" t2="10"><parameter name="checkpoint_id" val="3"/><parameter name="fall_death" val=""/></Hotspot>
        <Hotspot id="83" t0="0" t1="1" t2="10"><parameter name="checkpoint_id" val="3"/><parameter name="time" val="0.25"/></Hotspot>
    </ActorObjects>"#);
    fs::write(level, xml).unwrap();
    let mut s = campaign::load(&data.0.join("mod.xml"), 11, 0, 1).unwrap();
    let c = s.game.campaign.as_ref().unwrap();
    let rally = c.progress.rally;
    let script = c.chapters[0].story.as_ref().unwrap();
    let goal = &script.goals[0];
    assert_eq!(script.falls.len(), 2);
    assert_eq!(goal.checkpoint.unwrap().center.x, 10 * M);
    assert_eq!(goal.alternates.len(), 1);
    let other = goal.alternates[0];
    assert_eq!(other.dwell, u64::from(HZ).div_ceil(4));
    assert!(campaign::step_cinematic(&mut s, &command(Action::Dodge)));
    s.actors.get_mut(&1).unwrap().pos = V::new(-12 * M, 0, 10 * M);
    assert!(
        !campaign::story::fall_zone(&s, 1),
        "checkpoint 3 is inactive"
    );
    s.actors.get_mut(&1).unwrap().pos = other.site;
    modes::advance(&mut s, &[]);
    s.tick += other.dwell - 1;
    modes::advance(&mut s, &[]);
    assert!(s.game.campaign.as_ref().unwrap().progress.pending.is_none());
    s.actors.get_mut(&1).unwrap().pos = V::new(-14 * M, 0, 0);
    assert!(campaign::story::fall_zone(&s, 1));
    let ticks = s.game.options.respawn_ticks;
    let mut t = lichenthrope::Simulation::new(s);
    t.step(Commands::new());
    assert!(!t.state().actors[&1].alive());
    assert!(
        t.state()
            .game
            .campaign
            .as_ref()
            .unwrap()
            .progress
            .arrivals
            .is_empty()
    );
    for _ in 0..=ticks {
        t.step(Commands::new());
        if t.state().actors[&1].alive() {
            break;
        }
    }
    let hero = &t.state().actors[&1];
    assert!(hero.alive());
    assert_eq!(hero.pos, rally);
    assert_eq!(t.state().game.campaign.as_ref().unwrap().reached, 0);
    let mut s = t.state().clone();
    s.actors.get_mut(&1).unwrap().pos = other.site;
    modes::advance(&mut s, &[]);
    assert!(s.game.campaign.as_ref().unwrap().progress.pending.is_none());
    s.tick += other.dwell;
    modes::advance(&mut s, &[]);
    assert!(s.game.campaign.as_ref().unwrap().progress.pending.is_some());
}

#[test]
fn parkour_tiles_keep_a_single_narrow_platform_over_a_pit() {
    let data = scripted_map("platform");
    let path = data.0.join("Data/Levels/one.xml");
    let narrow = fs::read_to_string(&path).unwrap()
        .replace("t0=\"10\" t1=\"1\" t2=\"0\"", "t0=\"10.5\" t1=\"6\" t2=\"0.5\" s0=\"0.2\" s1=\"0.2\" s2=\"0.2\"")
        .replace("</ActorObjects>", r#"<EnvObject t0="10.5" t1="5" t2="0.5" s0="0.02" s1="1" s2="0.02" type_file="Data/Objects/tile.xml"/></ActorObjects>"#);
    fs::write(path, narrow).unwrap();
    let s = campaign::load(&data.0.join("mod.xml"), 11, 0, 1).unwrap();
    let p = s.game.campaign.as_ref().unwrap().chapters[0].route[0];
    assert_eq!(p, V::new(10 * M + M / 2, 5 * M, M / 2));
    assert_eq!(s.arena.floor(p), Some(5 * M));
    assert_eq!(s.arena.floor(p + V::new(M, 0, 0)), Some(0));
}

#[test]
fn four_seats_with_mixed_controls_cross_story_chapters_together() {
    use lichenthrope::lobby::{Difficulty, Preset, Tactics};
    let data = MapData::new("roster");
    let mut p = Preset {
        mode: modes::Mode::Campaign,
        ..Default::default()
    };
    p.seats[1].human = true;
    p.seats[2].race = Race::Cat;
    p.seats[2].difficulty = Difficulty::Expert;
    p.seats[2].tactics = Tactics::PvE;
    p.seats[3].human = true;
    let mut s = p.campaign(&data.0.join("mod.xml"), 0, 0).unwrap();
    assert_eq!(s.actors.len(), 4);
    for i in 1..=4 {
        for j in 1..i {
            assert_ne!(s.actors[&i].pos, s.actors[&j].pos);
        }
    }
    assert!(campaign::join(&mut s, 33).is_err());
    for i in 1..=4 {
        s.actors.get_mut(&i).unwrap().xp = i * 75;
    }
    s.actors.get_mut(&4).unwrap().pos = s.game.campaign.as_ref().unwrap().chapters[0].route[0];
    s.tick += 1;
    modes::advance(&mut s, &[]);
    assert_eq!(s.arena.name, "End");
    assert!(!s.actors.contains_key(&33));
    assert!(s.actors.contains_key(&289));
    for i in 1..=4 {
        let a = &s.actors[&i];
        assert_eq!(a.xp, i * 75);
        assert_eq!(a.bot, i == 3);
        assert_eq!(a.team, 1);
        assert!(a.alive());
        for j in 1..i {
            assert_ne!(a.pos, s.actors[&j].pos);
        }
    }
    assert_eq!(s.actors[&3].training, 2);
    assert!(s.actors[&3].local_senses);
    assert_eq!(s.actors[&3].race, Race::Cat);
}

#[test]
fn full_party_reenters_together_without_reviving_the_authored_cast() {
    let data = scripted_map("full_roster");
    let mut s = campaign::load(&data.0.join("mod.xml"), 11, 0, 1).unwrap();
    for i in 2..=32 {
        campaign::join(&mut s, i).unwrap();
        s.actors.get_mut(&i).unwrap().bot = i % 2 == 0;
    }
    let check = |s: &State| {
        for i in 1..=32 {
            let a = &s.actors[&i];
            assert!(a.alive() && a.bot == (i % 2 == 0));
            assert_eq!(s.arena.floor(a.pos), Some(a.pos.y));
            assert!(s.arena.headroom(a.pos));
            for j in 1..i {
                assert!((a.pos - s.actors[&j].pos).len() >= M, "{i} overlaps {j}");
            }
        }
    };
    check(&s);
    assert!(campaign::step_cinematic(&mut s, &command(Action::Dodge)));
    let script = s.game.campaign.as_ref().unwrap().chapters[0]
        .story
        .as_ref()
        .unwrap();
    let npc = script.actor_id(0, 7).unwrap();
    for a in s.actors.values_mut() {
        a.hp = 0;
        a.dead_ticks = s.game.options.respawn_ticks;
    }
    modes::advance(&mut s, &[]);
    check(&s);
    assert!(!s.actors[&npc].alive());
}

#[test]
#[ignore = "requires the installed Slaver Path and Magma Arena chapters"]
fn slaver_guards_wake_for_a_guest_and_magma_arena_lava_kills() {
    use campaign::story::Effect;
    let manifest = lichenthrope::scenery::data()
        .unwrap()
        .join("Mods/wolfire_overgrowth_campaign/mod.xml");
    let mut s = campaign::load(&manifest, 7, 1, 1).unwrap();
    campaign::join(&mut s, 2).unwrap();
    assert!(campaign::step_cinematic(&mut s, &command(Action::Dodge)));
    let chapter = &s.game.campaign.as_ref().unwrap().chapters[0];
    assert_eq!(chapter.id, "slaver_camp");
    let script = chapter.story.as_ref().unwrap();
    let areas = script.areas.as_ref().unwrap();
    assert_eq!(
        areas
            .values()
            .filter(|a| matches!(a.effect, Effect::NoGrab))
            .count(),
        5
    );
    assert_eq!(
        areas
            .values()
            .filter(|a| matches!(a.effect, Effect::Boundary))
            .count(),
        11
    );
    let guards = [5032, 5419].map(|k| script.actor_id(0, k).unwrap());
    assert!(guards.iter().all(|&id| campaign::passive(&s, id)));
    let entry = areas[&2879].zone.center - V::new(0, M, 0);
    s.game.campaign.as_mut().unwrap().progress.music = 2;
    s.actors.get_mut(&2).unwrap().pos = entry;
    let mut t = Timeline::new(s);
    t.step(Commands::new());
    assert!(guards.iter().all(|&id| !campaign::passive(t.state(), id)));
    let progress = &t.state().game.campaign.as_ref().unwrap().progress;
    assert!(progress.occupied.contains(&2879));
    assert_eq!(progress.music, -1);
    assert_eq!(t.state().game.campaign.as_ref().unwrap().reached, 0);
    let mut s = campaign::load(&manifest, 7, 18, 1).unwrap();
    assert!(campaign::step_cinematic(&mut s, &command(Action::Dodge)));
    let chapter = &s.game.campaign.as_ref().unwrap().chapters[0];
    assert_eq!(chapter.id, "magma_arena");
    let areas = chapter.story.as_ref().unwrap().areas.as_ref().unwrap();
    assert_eq!(
        areas
            .values()
            .filter(|a| matches!(a.effect, Effect::Lava))
            .count(),
        19
    );
    let lava = areas[&91].zone;
    let hero = s.actors.get_mut(&1).unwrap();
    hero.pos = lava.center + V::new(0, lava.extent.y + M / 4, 0);
    hero.grounded = false;
    hero.vel = V::new(0, -M / 10, 0);
    let mut t = Timeline::new(s);
    t.step(Commands::new());
    assert!(t.state().actors[&1].alive());
    for _ in 0..5 {
        t.step(Commands::new());
    }
    assert_eq!(t.state().actors[&1].bleed, 0);
    assert!(!t.state().actors[&1].alive());
    let hash = t.state().hash();
    t.seek(0).unwrap();
    assert!(t.state().actors[&1].alive());
    t.seek(6).unwrap();
    assert_eq!(t.state().hash(), hash);
}

#[test]
fn environmental_effects_honor_player_filters_rotation_and_late_activation() {
    let data = scripted_map("areas");
    let level = data.0.join("Data/Levels/one.xml");
    let xml=fs::read_to_string(&level).unwrap().replace("</ActorObjects>",r#"
      <Hotspot id="120" type_file="Data\Objects\Hotspots\generic_kill.xml" t0="-10" t1="1" t2="0">
        <parameter name="KillPlayer" val="0"/>
      </Hotspot>
      <Hotspot id="121" type_file="Data/Objects/Hotspots/generic_kill.xml" t0="15" t1="1" t2="0">
        <parameter name="KillNPC" val="0"/>
      </Hotspot>
      <Hotspot id="122" type_file="Data/Objects/Hotspots/boundary.xml" t0="0" t1="1" t2="-10" q1="0.707107" q3="0.707107"/>
      <Hotspot id="123" type_file="Data/Objects/Hotspots/activate_characters.xml" t0="0" t1="1" t2="-10">
        <parameter name="characters" val="7 81 32"/>
        <parameter name="music_layer_override" val="1"/>
      </Hotspot>
      <Hotspot id="124" type_file="Data/Objects/Hotspots/lava_kill.xml" t0="0" t1="1" t2="-10">
        <parameter name="Start Disabled" val=""/>
      </Hotspot>
    </ActorObjects>"#);
    fs::write(level, xml).unwrap();
    let mut s = campaign::load(&data.0.join("mod.xml"), 6, 0, 1).unwrap();
    assert!(campaign::step_cinematic(&mut s, &command(Action::Dodge)));
    let c = s.game.campaign.as_ref().unwrap();
    let script = c.chapters[0].story.as_ref().unwrap();
    let [ally, foe, civ] = [7, 81, 32].map(|key| script.actor_id(0, key).unwrap());
    s.actors.get_mut(&1).unwrap().pos = V::new(0, 0, -10 * M);
    for (id, bot, x, z) in [
        (2, true, -10, 0),
        (3, false, -10, 1),
        (4, true, 15, 0),
        (5, false, 15, 1),
    ] {
        s.actors.insert(
            id,
            Actor::new(1, bot, V::new(x * M, 0, z * M), Race::Rabbit),
        );
    }
    let mut t = Timeline::new(s);
    t.step(Commands::new());
    let s = t.state();
    assert!(s.actors[&1].alive());
    assert!(s.actors[&1].vel.x > 0 && s.actors[&1].pos.x > 0);
    assert_eq!(s.actors[&1].vel.z, 0);
    assert!(!s.actors[&2].alive());
    assert!(s.actors[&3].alive());
    assert!(s.actors[&4].alive());
    assert!(!s.actors[&5].alive());
    assert!(!campaign::passive(s, ally));
    assert!(
        !s.actors.contains_key(&foe),
        "a later reinforcement must remain offstage"
    );
    assert!(campaign::passive(s, civ));
    let path = data.0.join("area.ltln");
    t.save(path.to_str().unwrap()).unwrap();
    let mut s = Timeline::load(path.to_str().unwrap())
        .unwrap()
        .state()
        .clone();
    s.game.campaign.as_mut().unwrap().progress.music = 3;
    modes::advance(&mut s, &[]);
    assert_eq!(
        s.game.campaign.as_ref().unwrap().progress.music,
        3,
        "standing inside should not fire a new enter event"
    );
    s.actors.get_mut(&1).unwrap().pos = V::ZERO;
    modes::advance(&mut s, &[]);
    s.actors.get_mut(&1).unwrap().pos = V::new(0, 0, -10 * M);
    modes::advance(&mut s, &[]);
    assert_eq!(s.game.campaign.as_ref().unwrap().progress.music, 1);
}

#[test]
fn a_ledge_inside_either_no_grab_area_cannot_be_caught() {
    let data = scripted_map("overlap");
    let level = data.0.join("Data/Levels/one.xml");
    let xml = fs::read_to_string(&level).unwrap().replace(
        "</ActorObjects>",
        r#"
      <Hotspot id="120" type_file="Data/Objects/Hotspots/no_grab.xml" t0="1" t1="4" t2="-1"/>
      <Hotspot id="121" type_file="Data/Objects/Hotspots/no_grab.xml" t0="1" t1="4" t2="1"/>
    </ActorObjects>"#,
    );
    fs::write(level, xml).unwrap();
    let mut s = campaign::load(&data.0.join("mod.xml"), 7, 0, 1).unwrap();
    assert!(campaign::step_cinematic(&mut s, &command(Action::Dodge)));
    s.actors.get_mut(&1).unwrap().pos = V::ZERO;
    s.arena.blocks.push(Block {
        min: V::new(2 * M, 0, -4 * M),
        max: V::new(7 * M, 5 * M, 4 * M),
    });
    for mask in 0..4 {
        let mut state = s.clone();
        let progress = &mut state.game.campaign.as_mut().unwrap().progress;
        for n in 0..2 {
            if mask & (1 << n) != 0 {
                progress.disabled.insert(120 + n);
            }
        }
        let mut sim = lichenthrope::Simulation::with_parallel(state, false);
        let caught = (0..220).any(|_| {
            sim.step(command(Action::Jump));
            sim.state().actors[&1].parkour.grip.is_some()
        });
        assert_eq!(caught, mask == 3, "disabled areas {mask}");
    }
}

#[test]
#[ignore = "requires the installed Therium-2 Empry chapter"]
fn therium_empry_supplies_its_own_jump_launch_and_fuel() {
    let manifest = lichenthrope::scenery::data()
        .unwrap()
        .join("Mods/wolfire_timbles_therium/mod.xml");
    let mut s = campaign::load(&manifest, 7, 1, 1).unwrap();
    assert!(campaign::step_cinematic(&mut s, &command(Action::Dodge)));
    let chapter = &s.game.campaign.as_ref().unwrap().chapters[0];
    assert_eq!(chapter.id, "empry");
    let areas = chapter.story.as_ref().unwrap().areas.as_ref().unwrap();
    let (&key, override_area) = areas
        .iter()
        .find(|(_, a)| matches!(a.effect, campaign::story::Effect::Jump { .. }))
        .unwrap();
    assert!((s.actors[&1].pos - override_area.zone.center).len() > 50 * M);
    let mut ordinary = s.clone();
    ordinary
        .game
        .campaign
        .as_mut()
        .unwrap()
        .progress
        .disabled
        .insert(key);
    let launch = |initial| {
        let mut sim = lichenthrope::Simulation::with_parallel(initial, false);
        sim.step(command(Action::Jump));
        sim.state().actors[&1].clone()
    };
    let ordinary = launch(ordinary);
    let actual = launch(s);
    assert_eq!(actual.jump_fuel, 11);
    assert!(actual.jump_fuel < ordinary.jump_fuel);
    assert!(actual.vel.y > 0);
    assert!((actual.vel.y * 100 - ordinary.vel.y * 65).abs() < 150);
}

#[test]
fn story_player_can_join_after_start_and_leave_at_the_same_boundary() {
    let data = MapData::new("controller-change");
    let state = campaign::load(&data.0.join("mod.xml"), 42, 0, 0).unwrap();
    let mut t = Timeline::new(state);
    for _ in 0..12 {
        t.step(Commands::default());
    }
    assert_eq!(t.free_story_seat(), Some(2));
    let saved = lichenthrope::lobby::room::Room::saved(&t, 1).unwrap();
    assert_eq!(saved.open(), 1);
    assert!(!t.state().actors.contains_key(&2));
    t.assign_humans(&[1, 2]).unwrap();
    assert_ne!(t.state().actors[&2].pos, t.state().actors[&1].pos);
    t.assign_humans(&[1]).unwrap();
    assert!(t.state().actors[&2].bot);
    t.assign_humans(&[1, 2]).unwrap();
    assert_eq!(t.free_story_seat(), Some(3));
    for _ in 0..5 {
        t.step(Commands::default());
    }
    let expected = t.state().hash();
    let file = data.0.join("guest.ltln");
    t.save(file.to_str().unwrap()).unwrap();
    let mut t = Timeline::load(file.to_str().unwrap()).unwrap();
    assert_eq!(t.record().verify(false).unwrap(), expected);
    t.seek(11).unwrap();
    assert!(!t.state().actors.contains_key(&2));
    t.seek(12).unwrap();
    assert!(!t.state().actors[&2].bot);
    t.seek(17).unwrap();
    assert_eq!(t.state().hash(), expected);
}
