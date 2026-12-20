//! Import the level goal hotspot, dialogue placeholders and participant links
//! once. The interpreter never opens a path or evaluates host code.
use super::{story::*, *};

#[derive(Default)]
struct Object {
    id: u32,
    kind: String,
    file: String,
    pos: V,
    axes: [V; 3],
    scale: V,
    args: BTreeMap<String, String>,
    links: Vec<u32>,
}
impl Object {
    fn get(&self, name: &str) -> &str {
        self.args.get(name).map(String::as_str).unwrap_or("")
    }
    fn zone(&self, arena: &Arena) -> Zone {
        Zone {
            site: site(arena, self.pos, &[], 0),
            ..self.volume()
        }
    }
    // Environmental effects use the exact authored volume, even when
    // far below a platform. Never snap a hazard to nearby walkable ground.
    fn volume(&self) -> Zone {
        Zone {
            center: self.pos,
            // Hotspots create a box whose full dimensions are four
            // times the stored scale and whose axes follow its rotation.
            extent: self.scale.scale(2, 1),
            site: self.pos,
            axes: self.axes,
            dwell: fixed(self.get("time")).map_or(0, |n| {
                (u64::from(n.max(0) as u32) * u64::from(HZ)).div_ceil(M as u64)
            }),
        }
    }
}
fn objects(data: &[u8], colors: &mut String) -> Result<BTreeMap<u32, Object>> {
    let mut reader = Reader::from_reader(data);
    reader.config_mut().expand_empty_elements = true;
    let mut out = BTreeMap::new();
    let mut obj: Option<Object> = None;
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(t) => match t.name().as_ref() {
                b"Hotspot" | b"PlaceholderObject" => {
                    let scale = |k| attr(&t, k).and_then(|v| fixed(&v)).unwrap_or(M).abs();
                    if let Some(id) = attr(&t, "id").and_then(|v| v.parse().ok()) {
                        let identity = [V::new(M, 0, 0), V::new(0, M, 0), V::new(0, 0, M)];
                        let axes = import::placement(&t).map_or(identity, |(_, b)| {
                            std::array::from_fn(|k| {
                                let v = V::new(b[0][k] as i32, b[1][k] as i32, b[2][k] as i32);
                                if v == V::ZERO { identity[k] } else { v.unit() }
                            })
                        });
                        obj = Some(Object {
                            id,
                            kind: String::from_utf8_lossy(t.name().as_ref()).into_owned(),
                            file: attr(&t, "type_file").unwrap_or_default().replace('\\', "/"),
                            pos: position(&t).unwrap_or_default(),
                            axes,
                            scale: V::new(scale("s0"), scale("s1"), scale("s2")),
                            ..Default::default()
                        })
                    }
                }
                b"parameter" => {
                    if let Some(k) = attr(&t, "name") {
                        if let Some(o) = &mut obj {
                            o.args.insert(k, attr(&t, "val").unwrap_or_default());
                        } else if k == "Dialogue Colors" {
                            *colors = attr(&t, "val").unwrap_or_default();
                        }
                    }
                }
                b"Connection" => {
                    if let Some(o) = &mut obj
                        && let Some(id) = attr(&t, "id").and_then(|v| v.parse().ok())
                    {
                        o.links.push(id);
                    }
                }
                _ => {}
            },
            Event::End(t) if matches!(t.name().as_ref(), b"Hotspot" | b"PlaceholderObject") => {
                if let Some(o) = obj.take() {
                    out.insert(o.id, o);
                }
                if out.len() > 16_384 {
                    return Err("too many script objects".into());
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(out)
}

// Quoted script arguments may contain escaped quotes and inline directives.
fn words(input: &str) -> Vec<String> {
    let mut words = vec![];
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch.is_whitespace() {
            continue;
        }
        let mut token = String::new();
        if ch == '"' {
            while let Some(c) = chars.next() {
                match c {
                    '"' => break,
                    '\\' => {
                        if let Some(escaped) = chars.next() {
                            token.push(escaped)
                        }
                    }
                    _ => token.push(c),
                }
            }
        } else {
            token.push(ch);
            while chars.peek().is_some_and(|c| !c.is_whitespace()) {
                token.push(chars.next().unwrap());
            }
        }
        words.push(token);
    }
    words
}
fn visible(text: &str) -> String {
    let mut line = String::new();
    let mut bracket = false;
    for ch in text.chars() {
        match ch {
            '[' => bracket = true,
            ']' => bracket = false,
            _ if !bracket => line.push(ch),
            _ => {}
        }
    }
    line.trim().to_owned()
}
fn ops(src: &str) -> Vec<Op> {
    let mut out = vec![];
    let tokens = words(src);
    let mut it = tokens.iter().map(String::as_str);
    while let Some(verb) = it.next() {
        match verb {
            "play_success_sting" => out.push(Op::Sting),
            "dialogue"
            | "dialogue_fade"
            | "dialogue_fade_if_not_hostile"
            | "start_dialogue"
            | "start_dialogue_fade" => {
                if let Some(name) = it.next() {
                    out.push(Op::Dialogue(
                        name.to_owned(),
                        verb.contains("fade"),
                        verb.ends_with("not_hostile"),
                    ));
                }
            }
            "activate"
            | "disable"
            | "enable"
            | "therium2_disable_object"
            | "therium2_enable_object" => {
                if let Some(id) = it.next().and_then(|s| s.parse().ok()) {
                    out.push(if verb == "activate" {
                        Op::Activate(id)
                    } else {
                        Op::Enable(id, matches!(verb, "enable" | "therium2_enable_object"))
                    });
                }
            }
            "music_layer_override" | "music_override" => {
                if let Some(n) = it.next().and_then(|s| s.parse().ok()) {
                    out.push(Op::Music(n));
                }
            }
            "levelwin" => {
                if let Some(branch) = it.next() {
                    out.push(Op::Branch(branch.to_owned()));
                }
                out.push(Op::Win);
            }
            _ => {}
        }
    }
    out
}
fn read_dialogue(level: &Path, source: &str) -> Result<String> {
    if !source.starts_with("Data/") && source.contains('\n') {
        return Ok(source.to_owned());
    }
    let source = source.replace('\\', "/");
    let rel = Path::new(source.strip_prefix("Data/").unwrap_or(&source));
    if !rel
        .components()
        .all(|c| matches!(c, std::path::Component::Normal(_)))
        || !rel
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("txt"))
    {
        return Err(format!("invalid dialogue source {source}"));
    }
    for root in level
        .ancestors()
        .filter(|p| p.file_name().is_some_and(|n| n == "Data"))
    {
        if let Some(path) = crate::scenery::under(root, &rel.to_string_lossy()) {
            if fs::metadata(&path).map_err(|e| e.to_string())?.len() > 2 << 20 {
                return Err("dialogue exceeds 2 MiB".into());
            }
            return Ok(String::from_utf8_lossy(&xml(&path)?).into_owned());
        }
    }
    Err(format!("missing dialogue {source}"))
}

fn scene(src: &str, participants: &BTreeMap<u32, u32>, arena: &Arena) -> Result<Scene> {
    let mut scene = Scene {
        cast: participants.values().copied().collect(),
        program: vec![],
    };
    let mut colors = BTreeMap::new();
    let mut voices = BTreeMap::new();
    for raw in src.lines() {
        let tokens = words(raw.trim_start_matches('\u{feff}'));
        let Some(verb) = tokens.first().map(String::as_str) else {
            continue;
        };
        let str_at = |i: usize| tokens.get(i).map(String::as_str).unwrap_or("");
        let n = |i| fixed(str_at(i)).unwrap_or_default();
        let vec = |i| V::new(n(i), n(i + 1), n(i + 2));
        let id = str_at(1)
            .parse::<u32>()
            .ok()
            .and_then(|i| participants.get(&i))
            .copied();
        let out = &mut scene.program;
        match verb {
            "set_cam" => out.push(Op::Camera(Shot {
                eye: vec(1),
                angles: vec(4),
                fov: n(7),
            })),
            "set_character_pos" => {
                if let Some(id) = id {
                    let pos = vec(2);
                    out.push(Op::Place(id, pos, n(5), site(arena, pos, &[], 0)));
                }
            }
            "set_dialogue_color" => {
                colors.insert(id, vec(2));
            }
            "set_dialogue_voice" => {
                voices.insert(id, str_at(2).parse::<u16>().unwrap_or_default());
            }
            "say" => out.push(Op::Speak(Line {
                actor: id.unwrap_or(u32::MAX),
                speaker: str_at(2).to_owned(),
                text: visible(str_at(3)),
                color: colors.get(&id).copied(),
                voice: voices.get(&id).copied().unwrap_or_default(),
            })),
            "send_character_message" | "ssend_character_message" => {
                if let Some(id) = id {
                    let command = words(str_at(2));
                    let value = command.get(1).map(String::as_str).unwrap_or("");
                    match command.first().map(String::as_str) {
                        Some("set_animation") => {
                            if let Some(key) = value
                                .strip_prefix("Data/Animations/")
                                .and_then(|s| s.strip_suffix(".anm"))
                                && key.len() <= 128
                                && key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                            {
                                out.push(Op::Animate(id, key.to_owned()));
                            }
                        }
                        Some("activate") => out.push(Op::Activate(id)),
                        Some("tutorial") if value.len() <= 128 => out.push(Op::Lesson(
                            value.to_owned(),
                            command.get(2).is_some_and(|v| v == "enter"),
                        )),
                        Some("empty_hands") => out.push(Op::Empty(id)),
                        Some("equip_item") => {
                            if let Ok(gear) = value.parse() {
                                out.push(Op::Equip(id, gear));
                            }
                        }
                        Some("set_omniscient") if value == "true" => out.push(Op::Alert(vec![id])),
                        _ => {}
                    }
                }
            }
            "send_level_message" | "send_leveL_message" | "send_global_message" => {
                out.extend(ops(str_at(1)))
            }
            "make_participants_aware" => out.push(Op::Alert(scene.cast.iter().copied().collect())),
            "fade_to_black" => out.push(Op::Fade),
            _ => {}
        }
        if out.len() > 4096 {
            return Err("too many dialogue instructions".into());
        }
    }
    Ok(scene)
}

// Snap grid windows to a common origin. A long level keeps its continuous
// route and original object IDs when a checkpoint straddles a tile boundary.
fn terrain(
    path: &Path,
    cast: &Cast,
    points: impl Iterator<Item = V>,
    precise: &[V],
) -> Result<Arena> {
    let player = cast.player.pos;
    let mut lo = player;
    let mut hi = player;
    for p in points {
        lo.x = lo.x.min(p.x);
        lo.z = lo.z.min(p.z);
        hi.x = hi.x.max(p.x);
        hi.z = hi.z.max(p.z);
    }
    let width = 96 * M;
    // A checkpoint often marks a bend, with a bridge or run-up farther
    // out than the marker itself. Keep a 24m margin where it fits. Keep
    // the same sampling phase if an extra tile becomes necessary.
    let count = |delta: i32, pad: i32| ((delta + 2 * pad + width - 1) / width).clamp(1, 8);
    let (nx, nz) = [24, 16, 8, 4]
        .into_iter()
        .map(|n| (count(hi.x - lo.x, n * M), count(hi.z - lo.z, n * M)))
        .find(|&(x, z)| x * z <= 24)
        .ok_or("campaign route exceeds terrain bounds")?;
    let origin = (lo + hi).scale(1, 2) - V::new((nx - 1) * width / 2, 0, (nz - 1) * width / 2);
    if hi.x - lo.x >= 8 * width || hi.z - lo.z >= 8 * width {
        return Err("campaign route exceeds terrain bounds".into());
    }
    let mut result: Option<Arena> = None;
    for z in 0..nz {
        for x in 0..nx {
            let center = origin + V::new(x * width, 0, z * width);
            // Subdivide the entire same tile so adjacent puzzle platforms
            // receive the same sampling density. No stacked collision
            // windows or duplicate floor pickups at patch boundaries.
            let fine = precise
                .iter()
                .any(|p| (p.x - center.x).abs().max((p.z - center.z).abs()) < width / 2 + 2 * M);
            let count = if fine { 2 } else { 1 };
            for v in 0..count {
                for u in 0..count {
                    let tile = if fine {
                        let offset = |i| (2 * i - 1) * width / 4;
                        import::load_parkour(path, center + V::new(offset(u), 0, offset(v)))
                    } else {
                        import::load_focus(path, center)
                    };
                    let mut tile = match tile {
                        Ok(tile) => tile,
                        Err(e)
                            if e.contains("No usable terrain")
                                || e.contains("Not enough walkable") =>
                        {
                            continue;
                        }
                        Err(e) => return Err(e),
                    };
                    if let Some(dst) = &mut result {
                        dst.blocks.append(&mut tile.blocks);
                        dst.pickups.append(&mut tile.pickups);
                        dst.void_y = dst.void_y.min(tile.void_y);
                    } else {
                        result = Some(tile);
                    }
                }
            }
        }
    }
    let mut arena = result.ok_or("missing walkable terrain for campaign")?;
    arena.spawns[0] = site(&arena, player, &[], 0);
    arena.pickups.retain(|(p, g)| {
        !cast
            .assigned
            .iter()
            .any(|(q, h)| g == h && p.x == q.x && p.z == q.z)
    });
    Ok(arena)
}

pub(super) fn chapter(entry: &Entry, cast: &Cast) -> Result<Option<Chapter>> {
    let mut colors = String::new();
    let objects = objects(&xml(&entry.path)?, &mut colors)?;
    if entry.id == "training"
        && entry
            .path
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("tutorial.xml"))
    {
        let find = |name: &str| {
            objects
                .values()
                .find(|o| o.get("Name") == name)
                .map(|o| o.pos)
                .ok_or_else(|| format!("missing training marker {name}"))
        };
        return training::chapter(entry, cast, find("enemy_spawn")?, find("weapon_spawn")?)
            .map(Some);
    }
    let empty = Object::default();
    let lugaru = objects
        .values()
        .any(|o| o.file.ends_with("lugaru_level.xml"));
    let controller = match objects.values().find(|o| o.args.contains_key("goal_0")) {
        Some(controller) => controller,
        None if lugaru || entry.links.is_some() => &empty,
        None => return Ok(None),
    };
    let mut goals = vec![];
    let mut keys = BTreeSet::new();
    let mut checks = vec![];
    let mut anchors = vec![];
    let spawns = controller
        .get("player_spawn")
        .split_whitespace()
        .map(|v| {
            v.parse::<u32>()
                .ok()
                .and_then(|id| objects.get(&id))
                .map(|o| o.pos)
        })
        .collect::<Vec<_>>();
    for i in 0..512 {
        let Some(src) = controller.args.get(&format!("goal_{i}")) else {
            break;
        };
        let mut tokens = src.split_whitespace();
        let kind = tokens.next().unwrap_or("");
        let mut g = Goal {
            optional: matches!(kind, "reach_skippable" | "defeat_optional"),
            spawn: kind == "spawn_defeat",
            before: ops(controller.get(&format!("goal_{i}_pre"))),
            after: ops(controller.get(&format!("goal_{i}_post"))),
            rally: spawns.get(i).copied().flatten(),
            ..Default::default()
        };
        let mut zones = vec![];
        match kind {
            "reach" | "reach_skippable" => {
                let id = tokens.next().ok_or("missing checkpoint ID")?;
                zones = objects
                    .values()
                    .filter(|o| o.get("checkpoint_id") == id && !o.args.contains_key("fall_death"))
                    .collect();
                if !zones.is_empty() {
                    anchors.extend(zones.iter().map(|o| o.pos));
                } else if entry.links.is_none()
                    && !g.before.iter().any(|op| matches!(op, Op::Dialogue(..)))
                {
                    return Err(format!("missing checkpoint {id}"));
                }
                // Some cutscene-only maps use an unreachable goal and send
                // levelwin from the opening dialogue instead.
                g.delay = HZ;
            }
            "defeat" | "spawn_defeat" | "defeat_optional" => {
                g.delay = 5 * HZ;
                for token in tokens {
                    if token == "no_delay" {
                        g.delay = 2 * HZ;
                        continue;
                    }
                    let key = token
                        .parse::<u32>()
                        .map_err(|_| format!("invalid goal target {token}"))?;
                    keys.insert(key);
                    g.defeat.push(key);
                }
            }
            "" => {}
            other => return Err(format!("unsupported goal {other}")),
        }
        checks.push(zones);
        goals.push(g);
    }
    if lugaru || entry.links.is_some() {
        anchors.extend(
            objects
                .values()
                .filter(|o| {
                    o.kind == "Hotspot"
                        && (o.args.contains_key("Dialogue")
                            || o.args.contains_key("Lethal Dialogue")
                            || o.file.ends_with("levelwin.xml"))
                })
                .map(|o| o.pos),
        );
    }
    if lugaru {
        let defeat: Vec<_> = cast
            .people
            .iter()
            .filter(|(key, a)| a.team != 1 && !cast.neutral.contains(key))
            .map(|(&key, _)| key)
            .collect();
        keys.extend(&defeat);
        goals.push(Goal {
            defeat,
            delay: 5 * HZ,
            ..Default::default()
        });
    }
    anchors.extend(spawns.into_iter().flatten());
    anchors.extend(
        cast.people
            .iter()
            .filter(|(k, _)| keys.contains(k))
            .map(|(_, a)| a.pos),
    );
    // Narrow boxes and small landing targets are common on the authored
    // climbing routes. A two metre grid can skip the entire support.
    let precise = checks
        .iter()
        .flatten()
        .filter_map(|o| {
            let s = o.scale;
            (s.x.min(s.y).min(s.z) < M || s.x.max(s.y).max(s.z) <= 2 * M).then_some(o.pos)
        })
        .collect::<Vec<_>>();
    let mut arena = terrain(&entry.path, cast, anchors.into_iter(), &precise)?;
    arena.name = entry.title.clone();
    let mut route = vec![];
    for (goal, zones) in goals.iter_mut().zip(checks) {
        if let Some((first, others)) = zones.split_first() {
            let z = first.zone(&arena);
            route.push(z.site);
            goal.checkpoint = Some(z);
            goal.alternates = others.iter().map(|o| o.zone(&arena)).collect();
        }
        goal.rally = goal.rally.map(|p| site(&arena, p, &[], 0));
    }
    let score = objects
        .values()
        .filter(|o| o.kind == "Hotspot" && !o.get("music").is_empty())
        .min_by_key(|o| o.file.ends_with("goal_level.xml"))
        .map(|o| o.get("music"))
        .unwrap_or_default();
    let mut script = Script {
        links: entry.links.clone(),
        score: if score.len() <= 64
            && score
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            score.to_owned()
        } else {
            String::new()
        },
        goals,
        player: cast.player_key,
        people: cast.people.clone(),
        inactive: cast.inactive.clone(),
        neutral: cast.neutral.clone(),
        items: cast.items.clone(),
        ..Default::default()
    };
    let mut placed = vec![];
    let mut enemies = vec![];
    for (&key, a) in &mut script.people {
        if a.bot {
            a.patrol = crate::bot::initial_patrol(&arena, key);
        }
        let pos = site(&arena, a.pos, &placed, M);
        a.pos = pos;
        placed.push(pos);
        if a.team != 1 && !script.neutral.contains(&key) {
            enemies.push(a.clone());
        }
    }
    let player = script
        .people
        .get(&script.player)
        .ok_or("missing playable actor")?
        .clone();
    arena.spawns[0] = player.pos;
    let mut styles = BTreeMap::new();
    if !colors.is_empty()
        && let Ok(text) = read_dialogue(&entry.path, &colors)
    {
        for row in text.lines().take(4096) {
            let tokens = words(row.trim_start_matches('\u{feff}'));
            if let [name, color, r, g, b, voice, id, ..] = tokens.as_slice()
                && color == "color"
                && voice == "voice"
                && let (Some(r), Some(g), Some(b), Ok(id)) =
                    (fixed(r), fixed(g), fixed(b), id.parse::<u16>())
            {
                styles.insert(name.clone(), (V::new(r, g, b), id));
            }
        }
    }
    let mut bytes = 0;
    for (&key, o) in &objects {
        let source = o.get("Dialogue");
        if o.kind == "Hotspot" {
            if o.args.contains_key("fall_death")
                && let Ok(minimum) = o.get("checkpoint_id").parse()
            {
                script.falls.push((minimum, o.zone(&arena)));
                continue;
            }
            let file = o.file.rsplit('/').next().unwrap_or_default();
            let enabled = |k| !matches!(o.get(k), "0" | "false");
            let effect = match file {
                "lava_kill.xml" => Some(Effect::Lava),
                "generic_kill.xml" => Some(Effect::Lethal {
                    players: enabled("KillPlayer"),
                    npcs: enabled("KillNPC"),
                }),
                "no_grab.xml" => Some(Effect::NoGrab),
                "boundary.xml" => Some(Effect::Boundary),
                "player_jump_height.xml" => {
                    // The original sustain boost consumes ten units per second.
                    let fuel = fixed(o.get("Initial Jetpack Fuel"))
                        .unwrap_or(5 * M)
                        .clamp(0, 20 * M);
                    let velocity = fixed(o.get("Initial Jump Velocity Multiplier"))
                        .unwrap_or(M)
                        .clamp(0, 5 * M);
                    let sustain = (fuel as u32 * HZ).div_ceil(10 * M as u32) as u16;
                    Some(Effect::Jump { velocity, sustain })
                }
                "activate_characters.xml" => Some(Effect::Wake {
                    characters: o
                        .get("characters")
                        .split_whitespace()
                        .filter_map(|t| t.parse().ok())
                        .filter(|k| script.people.contains_key(k))
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .collect(),
                    music: o.get("music_layer_override").parse().ok(),
                }),
                _ => None,
            };
            if let Some(effect) = effect {
                script.areas.get_or_insert_with(BTreeMap::new).insert(
                    key,
                    Area {
                        zone: o.volume(),
                        effect,
                        disabled: o.args.contains_key("Start Disabled"),
                    },
                );
                continue;
            }
            let teammates = file == "teammate_dialogue.xml";
            let ko_only = teammates || file == "adv_dialogue_kocheck.xml";
            let mut trigger = Trigger {
                scene: source.to_owned(),
                disabled: o.args.contains_key("Start Disabled"),
                automatic: !matches!(o.get("Automatic"), "0" | "false")
                    && !(o.get("Automatic").is_empty() && file == "dialogue_button.xml")
                    && o.get("Play on button") != "1",
                teammates,
                npcs: ["Play for npcs", "Play for npc's", "Play for NPCs"]
                    .iter()
                    .any(|k| o.get(k) == "1"),
                ignore_players: o.get("Play for player") == "0",
                downed_only: o.get("Play only If dead") == "1" || o.get("Play Only If Dead") == "1",
                fade: !matches!(o.get("Fade"), "0" | "false"),
                peaceful: o.get("Play If No Combat") == "1",
                repeat: o.get("Play Once") == "0",
                ko_only,
                ..Default::default()
            };
            match file {
                "tutorial.xml" => {
                    let label = o.get("Type");
                    if !label.is_empty() && label.len() <= 128 {
                        script
                            .lessons
                            .insert(key, (o.zone(&arena), label.to_owned()));
                    }
                    continue;
                }
                "levelwin.xml" => trigger.branch = Some(o.get("branch").to_owned()),
                "lethality_dialogue.xml"
                | "lethality_dialogue_drika.xml"
                | "teammate_dialogue.xml"
                | "adv_dialogue.xml"
                | "adv_dialogue_kocheck.xml" => {
                    let fields = if teammates {
                        [
                            "No Friends Neutralized",
                            "Some Friends Neutralized",
                            "Some Friends Neutralized",
                            "All Friends Neutralized",
                        ]
                    } else if ko_only {
                        [
                            "No Enemies Neutralized",
                            "Some Enemies Neutralized",
                            "Some Enemies Neutralized",
                            "All Enemies Neutralized",
                        ]
                    } else {
                        [
                            if file == "adv_dialogue.xml" {
                                "Non Lethal Dialogue"
                            } else {
                                "Non Lethal Ghost Dialogue"
                            },
                            "Non Lethal Dialogue",
                            "Medium Dialogue",
                            "Lethal Dialogue",
                        ]
                    };
                    trigger.variants = Some(fields.map(|k| o.get(k).to_owned()));
                }
                "start_dialogue.xml"
                | "start_dialogue_once.xml"
                | "dialogue_button.xml"
                | "dialogue_start.xml"
                | "dialogue_f.xml"
                | "dialogue_weapon.xml"
                | "dialogue_framecheck.xml"
                | "" if !source.is_empty() => {}
                _ => continue,
            }
            trigger.zone = o.zone(&arena);
            script.triggers.insert(key, trigger);
        } else if !source.is_empty() && o.kind == "PlaceholderObject" {
            let mut participants = BTreeMap::new();
            for (name, value) in &o.args {
                if let Some(index) = name
                    .strip_prefix("obj_")
                    .and_then(|n| n.parse::<u32>().ok())
                    && let Some(marker) = value.parse::<u32>().ok().and_then(|id| objects.get(&id))
                    && let Some(&target) = marker.links.first()
                {
                    participants.insert(index, target);
                }
            }
            let raw = read_dialogue(&entry.path, source)?;
            bytes += raw.len();
            if bytes > 8 << 20 {
                return Err("level script exceeds 8 MiB".into());
            }
            let mut scene = scene(&raw, &participants, &arena)?;
            for op in &mut scene.program {
                if let Op::Speak(line) = op
                    && let Some(&(color, voice)) = styles.get(&line.speaker)
                {
                    line.color = Some(color);
                    line.voice = voice;
                }
            }
            script.scenes.insert(o.get("DisplayName").to_owned(), scene);
        }
    }
    if script.goals.is_empty() && !script.triggers.values().any(|t| script.is_exit(t)) {
        // A few custom controllers supply only a final dialogue.
        let after = script
            .scenes
            .iter()
            .find(|(_, scene)| scene.program.contains(&Op::Win))
            .map(|(name, _)| vec![Op::Dialogue(name.clone(), true, false)])
            .unwrap_or_default();
        let defeat = script
            .people
            .iter()
            .filter(|(key, a)| a.team != 1 && !script.neutral.contains(key))
            .map(|(&key, _)| key)
            .collect();
        script.goals.push(Goal {
            after,
            defeat,
            delay: 2 * HZ,
            ..Default::default()
        });
    }
    Ok(Some(Chapter {
        id: entry.id.clone(),
        arena,
        enemies,
        route,
        player,
        story: Some(script),
    }))
}
