//! Translate linear and branching Overgrowth campaigns into deterministic streams
//! of encounters. Only the importer reads XML or uses the filesystem.
mod compiler;
pub mod story;
pub mod training;
use crate::{
    import::{self, attr, fixed, gear},
    model::*,
    modes::Mode,
};
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
pub use story::{passive, step_cinematic};
type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Campaign {
    pub index: usize,
    pub chapters: Vec<Chapter>,
    pub reached: usize,
    #[serde(default)]
    pub progress: story::Progress,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapter {
    pub id: String,
    pub arena: Arena,
    pub enemies: Vec<Actor>,
    pub route: Vec<V>,
    pub player: Actor,
    #[serde(default)]
    pub story: Option<story::Script>,
}

#[derive(Debug)]
struct Entry {
    id: String,
    title: String,
    path: PathBuf,
    links: Option<BTreeMap<String, String>>,
}

fn xml(path: &Path) -> Result<Vec<u8>> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > 64 << 20 {
        return Err("campaign XML is too large".into());
    }
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}
fn next_levels(raw: &str) -> Result<BTreeMap<String, String>> {
    let mut reader = Reader::from_str(raw);
    reader.config_mut().expand_empty_elements = true;
    let mut links = BTreeMap::new();
    let mut in_table = false;
    let mut depth = 0;
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(t) if t.name().as_ref() == b"Parameter" => {
                if in_table {
                    depth += 1;
                    if let (Some(k), Some(v)) = (attr(&t, "name"), attr(&t, "value")) {
                        links.insert(k, v);
                    }
                } else if attr(&t, "name").as_deref() == Some("levelnext") {
                    in_table = true;
                }
            }
            Event::End(t) if in_table && t.name().as_ref() == b"Parameter" => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(links)
}
fn entries(path: &Path) -> Result<Vec<Entry>> {
    let file = path.canonicalize().map_err(|e| e.to_string())?;
    let parent = file.parent().ok_or("no campaign folder")?;
    let mut roots = vec![parent.join("Data/Levels"), parent.join("Levels")];
    for dir in parent
        .ancestors()
        .filter(|p| p.file_name().is_some_and(|n| n == "Data"))
    {
        roots.push(dir.join("Levels"));
    }
    if let Some(extra) = std::env::var_os("OVERGROWTH_DATA") {
        roots.push(PathBuf::from(extra).join("Levels"));
    }
    let roots: Vec<_> = roots.iter().filter_map(|p| p.canonicalize().ok()).collect();
    let data = xml(&file)?;
    if file
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("tutorial.xml"))
        && String::from_utf8_lossy(&data).contains("<Script>tutorial.as</Script>")
    {
        return Ok(vec![Entry {
            id: "training".into(),
            title: "Training".into(),
            path: file,
            links: None,
        }]);
    }
    let mut reader = Reader::from_reader(data.as_slice());
    let mut inside = false;
    let mut named_routes = false;
    reader.config_mut().expand_empty_elements = true;
    let mut entries = Vec::new();
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(tag) if tag.name().as_ref() == b"Campaign" => {
                inside = true;
                named_routes =
                    attr(&tag, "main_script").is_some_and(|s| s.ends_with("therium_campaign.as"));
            }
            Event::Start(tag) if inside && tag.name().as_ref() == b"Level" => {
                let txt = reader.read_text(tag.name()).map_err(|e| e.to_string())?;
                let raw = txt.decode().map_err(|e| e.to_string())?;
                let links = if named_routes || raw.contains("levelnext") {
                    Some(next_levels(&raw)?)
                } else {
                    None
                };
                let name = if let Some(path) = attr(&tag, "path") {
                    path
                } else {
                    quick_xml::escape::unescape(raw.trim())
                        .map_err(|e| e.to_string())?
                        .into_owned()
                }
                .replace('\\', "/");
                let relative = Path::new(name.strip_prefix("Data/Levels/").unwrap_or(&name));
                if !relative
                    .components()
                    .all(|c| matches!(c, std::path::Component::Normal(_)))
                    || !relative
                        .extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("xml"))
                {
                    return Err("invalid campaign map path".into());
                }
                let path = roots
                    .iter()
                    .find_map(|root| crate::scenery::under(root, &relative.to_string_lossy()))
                    .ok_or_else(|| format!("missing campaign level {name}"))?;
                let id = attr(&tag, "id").unwrap_or_else(|| name.to_string());
                let title = attr(&tag, "title").unwrap_or_else(|| id.clone());
                entries.push(Entry {
                    id,
                    title,
                    path,
                    links,
                });
                if entries.len() > 512 {
                    return Err("campaign exceeds 512 levels".into());
                }
            }
            Event::End(tag) if tag.name().as_ref() == b"Campaign" => {
                break;
            }
            Event::Eof => {
                if inside {
                    return Err("unterminated campaign".into());
                }
                break;
            }
            _ => {}
        }
    }
    if entries.is_empty() {
        return Err("no levels in campaign manifest".into());
    }
    Ok(entries)
}
fn position(t: &BytesStart<'_>) -> Option<V> {
    Some(V::new(
        fixed(&attr(t, "t0")?)?,
        fixed(&attr(t, "t1")?)?,
        fixed(&attr(t, "t2")?)?,
    ))
}
fn race(file: &str) -> Race {
    let file = file.to_ascii_lowercase();
    if file.contains("wolf") {
        Race::Wolf
    } else if file.contains("dog") {
        Race::Dog
    } else if file.contains("cat") {
        Race::Cat
    } else if file.contains("rat") || file.contains("mouse") {
        Race::Mouse
    } else {
        Race::Rabbit
    }
}
#[derive(Default)]
struct Cast {
    player: Actor,
    enemies: Vec<(u32, Actor)>,
    checkpoints: Vec<V>,
    assigned: Vec<(V, Gear)>,
    people: BTreeMap<u32, Actor>,
    player_key: u32,
    inactive: BTreeSet<u32>,
    neutral: BTreeSet<u32>,
    items: BTreeMap<u32, (V, Gear)>,
}
#[derive(Default)]
struct Person {
    key: u32,
    facing: V,
    inactive: bool,
    dead: bool,
    player: bool,
    race: Race,
    pos: V,
    teams: BTreeSet<String>,
    held: Vec<u32>,
    armor: u16,
}
fn cast(path: &Path) -> Result<Cast> {
    let data = xml(path)?;
    let mut reader = Reader::from_reader(data.as_slice());
    reader.config_mut().expand_empty_elements = true;
    let mut people = Vec::new();
    let mut person: Option<Person> = None;
    let mut spot = None;
    let mut checkpoints = BTreeMap::<u32, V>::new();
    let mut items = BTreeMap::new();
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(t) => match t.name().as_ref() {
                b"ActorObject" => {
                    if let Some(pos) = position(&t) {
                        person = Some(Person {
                            key: attr(&t, "id")
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(u32::MAX - people.len() as u32),
                            facing: import::placement(&t)
                                .map(|(_, b)| V::new(b[0][2] as i32, 0, b[2][2] as i32).unit())
                                .unwrap_or_default(),
                            player: matches!(attr(&t, "is_player").as_deref(), Some("1" | "true")),
                            race: race(&attr(&t, "type_file").unwrap_or_default()),
                            pos,
                            ..Default::default()
                        });
                    }
                }
                b"Hotspot" => {
                    spot = position(&t);
                }
                b"parameter" => match attr(&t, "name").as_deref() {
                    Some("Static" | "dead_body") => {
                        if let Some(p) = &mut person {
                            let yes = matches!(attr(&t, "val").as_deref(), Some("1" | "true"));
                            if attr(&t, "name").as_deref() == Some("Static") {
                                p.inactive = yes;
                            } else {
                                p.dead = yes;
                            }
                        }
                    }
                    Some("Teams") => {
                        if let Some(p) = &mut person {
                            p.teams = attr(&t, "val")
                                .unwrap_or_default()
                                .split([',', ' '])
                                .filter(|v| !v.is_empty())
                                .map(|v| v.to_ascii_lowercase())
                                .collect();
                        }
                    }
                    Some("checkpoint_id") => {
                        if let Some(pos) = spot
                            && let Some(id) = attr(&t, "val").and_then(|v| v.parse::<u32>().ok())
                        {
                            checkpoints.entry(id).or_insert(pos);
                        }
                    }
                    _ => {}
                },
                b"ItemConnection" => {
                    if let Some(p) = &mut person
                        && let Some(id) = attr(&t, "id").and_then(|v| v.parse().ok())
                    {
                        p.held.push(id);
                    }
                }
                b"ItemObject" => {
                    if let Some(id) = attr(&t, "id").and_then(|v| v.parse::<u32>().ok())
                        && let Some(pos) = position(&t)
                        && let Some(item) = attr(&t, "type_file").and_then(|p| gear(&p))
                    {
                        items.insert(id, (pos, item));
                    }
                }
                b"Attachment" | b"AttachedEnvObject" => {
                    if let Some(p) = &mut person
                        && attr(&t, "type_file")
                            .is_some_and(|path| path.to_ascii_lowercase().contains("armor"))
                    {
                        p.armor = (p.armor + 5).min(50);
                    }
                }
                _ => {}
            },
            Event::End(t) => match t.name().as_ref() {
                b"ActorObject" => {
                    if let Some(p) = person.take() {
                        people.push(p);
                    }
                }
                b"Hotspot" => {
                    spot = None;
                }
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    let mut result = Cast {
        checkpoints: checkpoints.into_values().collect(),
        ..Default::default()
    };
    let player = people.iter().find(|p| p.player);
    let allies = player.map(|p| p.teams.clone()).unwrap_or_default();
    result.player = Actor::new(
        1,
        false,
        player.map_or(V::ZERO, |p| p.pos),
        player.map_or(Race::Rabbit, |p| p.race),
    );
    let foes: BTreeSet<_> = people
        .iter()
        .filter(|p| !p.player && allies.is_disjoint(&p.teams))
        .flat_map(|p| p.teams.iter().cloned())
        .collect();
    for p in people {
        let mut a = Actor::new(if p.player { 1 } else { 2 }, !p.player, p.pos, p.race);
        a.local_senses = !p.player;
        if p.facing != V::ZERO {
            a.facing = p.facing;
        }
        if p.inactive && !p.player {
            result.inactive.insert(p.key);
        }
        if !p.player && !allies.is_disjoint(&p.teams) {
            a.team = 1;
            if !foes.is_disjoint(&p.teams) {
                result.neutral.insert(p.key);
            }
        }
        if p.dead && !p.player {
            a.hp = 0;
            result.neutral.insert(p.key);
        }
        a.armor = p.armor;
        for id in p.held {
            if let Some((pos, item)) = items.remove(&id) {
                result.assigned.push((pos, item));
                if let Some((slots, None)) = a.receive(item) {
                    a.set_slots(slots)
                }
            }
        }
        result.people.insert(p.key, a.clone());
        if p.player {
            result.player_key = p.key;
            result.player = a;
        } else if allies.is_disjoint(&p.teams) {
            result.enemies.push((p.key, a));
        }
    }
    result.items = items;
    if result.people.len() > 257 || result.enemies.len() > 256 {
        return Err("too many campaign actors".into());
    }
    Ok(result)
}

// Snap to the nearest supporting surface while keeping a margin around each
// actor. Stable block ties use the canonical row order of the imported grid.
fn site(arena: &Arena, pos: V, avoid: &[V], spacing: i32) -> V {
    let inset = |v: i32, min: i32, max: i32| v.clamp(min + M / 2, max - M / 2);
    let candidates = arena
        .blocks
        .iter()
        .map(|b| {
            V::new(
                inset(pos.x, b.min.x, b.max.x),
                b.max.y,
                inset(pos.z, b.min.z, b.max.z),
            )
        })
        .chain(arena.spawns.iter().copied())
        .chain(arena.goals.iter().copied());
    let key = |p: &V| {
        (
            avoid.iter().any(|q| (*p - *q).len() < spacing),
            (*p - pos).len(),
        )
    };
    // In almost every dialogue pose the nearest support is usable. Avoid
    // sorting thousands of distant terrain cells for every actor and line.
    if let Some(p) = candidates.clone().min_by_key(key)
        && arena.headroom(p)
    {
        return p;
    }
    let mut options: Vec<_> = candidates.collect();
    options.sort_by_cached_key(key);
    options
        .into_iter()
        .find(|&p| arena.headroom(p))
        .unwrap_or_else(|| arena.spawn(1))
}
/// Source worlds can span hundreds of metres. Fold nearby opponents into
/// the same encounter, then advance through windows in travel order.
fn group(actors: &mut Vec<(u32, Actor)>, from: V) -> (V, Vec<(u32, Actor)>) {
    actors.sort_by_key(|(_, a)| (a.pos - from).len());
    let mut cluster = vec![];
    let mut lo = actors[0].1.pos;
    let mut hi = lo;
    actors.retain(|(id, a)| {
        let p = a.pos;
        let l = V::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
        let h = V::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        let span = h - l;
        if span.x.max(span.z) > 76 * M || span.y > 32 * M {
            return true;
        }
        lo = l;
        hi = h;
        cluster.push((*id, a.clone()));
        false
    });
    ((lo + hi).scale(1, 2), cluster)
}
fn encounters(entry: &Entry) -> Result<Vec<Chapter>> {
    let cast = cast(&entry.path)?;
    if let Some(chapter) = compiler::chapter(entry, &cast)? {
        return Ok(vec![chapter]);
    }
    let Cast {
        player,
        mut enemies,
        checkpoints,
        assigned,
        ..
    } = cast;
    let mut origin = player.pos;
    let mut out = vec![];
    loop {
        let (center, mut group) = if enemies.is_empty() {
            (origin, Vec::new())
        } else {
            group(&mut enemies, origin)
        };
        let mut arena = if group.is_empty() {
            import::load(&entry.path)
        } else {
            import::load_focus(&entry.path, center).or_else(|_| import::load(&entry.path))
        }?;
        arena.pickups.retain(|(p, g)| {
            !assigned
                .iter()
                .any(|(q, h)| g == h && p.x == q.x && p.z == q.z)
        });
        let mut placed = vec![];
        for (key, a) in &mut group {
            a.patrol = crate::bot::initial_patrol(&arena, *key);
            a.pos = site(&arena, a.pos, &placed, 2 * M);
            placed.push(a.pos);
        }
        let mut hero = player.clone();
        hero.pos = site(&arena, origin, &placed, 10 * M);
        if let Some((_, first)) = group.first() {
            hero.facing = (first.pos - hero.pos).flat().unit();
            for (_, a) in &mut group {
                a.facing = (hero.pos - a.pos).flat().unit();
            }
        }
        let mut route = Vec::new();
        let mut previous = hero.pos;
        for &point in &checkpoints {
            let p = site(&arena, point, &[], 0);
            if (p - point).len() <= 12 * M && (p - previous).len() > 4 * M {
                route.push(p);
                previous = p;
            }
        }
        if group.is_empty() && route.is_empty() {
            let target = arena
                .spawns
                .iter()
                .copied()
                .max_by_key(|&p| (p - hero.pos).len())
                .ok_or("missing exit")?;
            route.push(target);
        }
        arena.name = entry.title.clone();
        out.push(Chapter {
            id: entry.id.clone(),
            arena,
            player: hero,
            story: None,
            enemies: group.into_iter().map(|(_, a)| a).collect(),
            route,
        });
        if enemies.is_empty() {
            break;
        }
        if out.len() >= 32 {
            return Err("more than 32 encounters in one level".into());
        }
        origin = center;
    }
    if out.len() > 1 {
        let count = out.len();
        for (i, c) in out.iter_mut().enumerate() {
            c.arena.name = format!("{} ({}/{count})", entry.title, i + 1);
        }
    }
    Ok(out)
}

/// Load a linear or named-route campaign. `start` is the zero-based source level index,
/// `count` limits the number of source levels. Zero means all remaining.
pub fn load(manifest: &Path, seed: u64, start: usize, count: usize) -> Result<State> {
    load_reporting(manifest, seed, start, count, |_, _| true)
}
/// Report completed chapters on the importing thread. Returning false
/// cancels before the next chunk. Partial casts never enter simulation.
pub fn load_reporting(
    manifest: &Path,
    seed: u64,
    start: usize,
    count: usize,
    mut report: impl FnMut(usize, usize) -> bool,
) -> Result<State> {
    use rayon::prelude::*;
    let all = entries(manifest)?;
    if start >= all.len() {
        return Err(format!("campaign has only {} levels", all.len()));
    }
    let end = if count == 0 {
        all.len()
    } else {
        start.saturating_add(count).min(all.len())
    };
    let mut chapters = Vec::new();
    // Bound temporary mesh/texture memory. Indexed Rayon collection keeps
    // encounter order and even the first error independent of worker timing.
    for (i, chunk) in all[start..end].chunks(4).enumerate() {
        if !report(i * 4, end - start) {
            return Err("Campaign import cancelled".into());
        }
        let converted: Vec<_> = chunk.par_iter().map(encounters).collect();
        for (entry, result) in chunk.iter().zip(converted) {
            chapters.extend(result.map_err(|e| format!("{}: {e}", entry.title))?);
            if chapters.len() > 512 {
                return Err("campaign exceeds 512 encounters".into());
            }
        }
    }
    if !report(end - start, end - start) {
        return Err("Campaign import cancelled".into());
    }
    let mut s = State::new(Mode::Campaign, seed, chapters[0].arena.clone());
    s.actors.clear();
    s.game.campaign = Some(Campaign {
        chapters,
        ..Default::default()
    });
    enter(&mut s);
    Ok(s)
}
/// Reserve a stable local or network slot before creating a timeline. During a replay
/// the recorded roster determines which input streams exist.
pub fn join(s: &mut State, id: Id) -> Result<()> {
    if s.tick != 0 {
        return Err("Use a timeline handoff to join a running campaign".into());
    }
    reinforce(s, id)
}
/// Called by the timeline only after validating a controller handoff.
pub(crate) fn reinforce(s: &mut State, id: Id) -> Result<()> {
    if s.mode != Mode::Campaign
        || !(2..=32).contains(&id)
        || !s.actors.contains_key(&1)
        || s.actors.contains_key(&id)
    {
        return Err("no free campaign slot".into());
    }
    let leader = &s.actors[&1];
    let taken = s
        .actors
        .values()
        .filter(|a| a.alive())
        .map(|a| a.pos)
        .collect::<Vec<_>>();
    let pos = beside(&s.arena, leader.pos, &taken);
    let mut companion = Actor::new(1, false, pos, leader.race);
    companion.facing = leader.facing;
    s.actors.insert(id, companion);
    Ok(())
}
fn party(id: Id) -> bool {
    (1..=32).contains(&id) || id >> 24 == 0x60
}

// A single merged block can hold the entire party. Search nearby points
// across its face. Stay on this deck,
// with room for both feet, and avoid unconditional drops into water.
fn beside(arena: &Arena, p: V, taken: &[V]) -> V {
    let spacing = 3 * M / 2;
    let safe = |q: V| {
        let y = arena
            .floor(q + V::new(0, M / 2, 0))
            .filter(|y| y.abs_diff(q.y) <= M as u32)?;
        let q = V::new(q.x, y, q.z);
        (taken.iter().all(|r| (q - *r).len() >= M)
            && arena.headroom(q)
            && !arena.water.iter().any(|w| w.lethal && w.depth(q).is_some())
            && [
                V::new(M / 3, 0, 0),
                V::new(-M / 3, 0, 0),
                V::new(0, 0, M / 3),
                V::new(0, 0, -M / 3),
            ]
            .into_iter()
            .all(|d| {
                arena
                    .floor(q + d)
                    .is_some_and(|foot| foot.abs_diff(y) <= (M / 3) as u32)
            }))
        .then_some(q)
    };
    for radius in 1..=5i32 {
        let candidates = (-radius..=radius).flat_map(|x| {
            (-radius..=radius)
                .filter(move |&z| x.abs().max(z.abs()) == radius)
                .map(move |z| p + V::new(x * spacing, 0, z * spacing))
        });
        if let Some(q) = candidates.filter_map(safe).min_by_key(|q| (*q - p).len()) {
            return q;
        }
    }
    site(arena, p, taken, M)
}
fn respawn_party(s: &mut State, rally: V) {
    let due = |id, a: &Actor| {
        party(id) && a.team == 1 && !a.alive() && a.dead_ticks > s.game.options.respawn_ticks
    };
    if !s.actors.iter().any(|(&id, a)| due(id, a)) {
        return;
    }
    let mut placed = s
        .actors
        .values()
        .filter(|a| a.alive())
        .map(|a| a.pos)
        .collect::<Vec<_>>();
    for (&id, hero) in &mut s.actors {
        if !due(id, hero) {
            continue;
        }
        let p = if id == 1 && placed.iter().all(|q| (rally - *q).len() >= M) {
            rally
        } else {
            beside(&s.arena, rally, &placed)
        };
        hero.respawn(p);
        placed.push(p);
        s.wounds.remove(&id);
        s.strikes.remove(&id);
        s.routes.remove(&id);
        s.ragdolls.remove(&id);
        s.last_seen.retain(|&(a, b), _| a != id && b != id);
        s.memory.retain(|&(a, b), _| a != id && b != id);
    }
}
fn enter(s: &mut State) {
    let c = s.game.campaign.as_ref().unwrap();
    let chapter = &c.chapters[c.index];
    // Gear on the old floor cannot be identified by indices in the next
    // chapter. The shop recalls unclaimed serials after the new cast enters.
    s.progression.floor.clear();
    let mut player = chapter.player.clone();
    if let Some(race) = s.progression.builds.get(&1).and_then(|b| b.race) {
        player.race = race;
        player.max_hp = Actor::new(1, false, player.pos, race).max_hp;
        player.hp = player.max_hp;
        if race == Race::Wolf {
            player.set_slots([Gear::Empty; 4]);
        }
    }
    if let Some(last) = s.actors.get(&1) {
        player.kills = last.kills;
        player.assists = last.assists;
        player.deaths = last.deaths;
        player.xp = last.xp;
        player.armor = player.armor.max(last.armor);
        if last.slots() != [Gear::Empty; 4] && player.race != Race::Wolf {
            let initial = player.slots();
            player.set_slots(last.slots());
            for gear in initial {
                if let Some((slots, None)) = player.receive(gear) {
                    // A new two-handed starting item can move a purchased
                    // dagger to a belt. Keep its serial with it.
                    s.progression.collect(1, &player, 0, gear);
                    player.set_slots(slots)
                }
            }
        }
    }
    // Keep party slots across maps. Authored cast IDs never occupy the
    // recruitment namespace, even when their Teams tags match the player.
    s.actors
        .retain(|&id, a| a.team == 1 && id != 1 && party(id));
    let mut placed = vec![player.pos];
    if let Some(script) = &chapter.story {
        placed.extend(script.people.values().map(|a| a.pos));
    } else {
        placed.extend(chapter.enemies.iter().map(|a| a.pos));
    }
    for (&id, ally) in &mut s.actors {
        if let Some(race) = s
            .progression
            .builds
            .get(&id)
            .and_then(|b| b.race)
            .or_else(|| s.traits.natural.get(&id).copied())
        {
            ally.race = race;
            ally.max_hp = Actor::new(1, ally.bot, ally.pos, race).max_hp;
        }
        let p = beside(&chapter.arena, player.pos, &placed);
        ally.respawn(p);
        ally.facing = player.facing;
        placed.push(p);
    }
    s.actors.insert(1, player);
    for (i, enemy) in chapter
        .enemies
        .iter()
        .enumerate()
        .filter(|_| chapter.story.is_none())
    {
        // Never recycle a previous chapter's attacker ID in the same timeline.
        s.actors
            .insert(33 + (c.index * 256 + i) as u32, enemy.clone());
    }
    s.arena = chapter.arena.clone();
    s.items = s.arena.pickups.clone();
    s.routes.clear();
    s.ragdolls.clear();
    s.memory.clear();
    s.last_seen.clear();
    s.projectiles.clear();
    s.strikes.clear();
    s.wounds.clear();
    s.game.bases.insert(1, s.arena.spawn(1));
    s.game.bases.insert(2, s.arena.spawn(2));
    s.game.round = c.index as u16 + 1;
    s.game.round_start = s.tick;
    story::start(s);
}
pub(crate) fn advance(s: &mut State) {
    if s.game
        .campaign
        .as_ref()
        .and_then(|c| c.chapters.get(c.index))
        .is_some_and(|l| l.story.is_some())
    {
        if story::advance(s) {
            next(s);
        }
        return;
    }
    let Some(c) = s.game.campaign.as_mut() else {
        return;
    };
    let Some(level) = c.chapters.get(c.index) else {
        s.game.winner = Some(0);
        return;
    };
    if let Some(&point) = level.route.get(c.reached)
        && s.actors
            .values()
            .any(|a| !a.bot && a.team == 1 && a.alive() && (a.pos - point).len() <= 3 * M)
    {
        c.reached += 1;
    }
    let done = if level.enemies.is_empty() {
        c.reached >= level.route.len()
    } else {
        !s.actors.values().any(|a| a.team != 1 && a.alive())
    };
    if let Some(&rally) = c
        .reached
        .checked_sub(1)
        .and_then(|index| level.route.get(index))
    {
        respawn_party(s, rally);
    } else if !s.actors.values().any(|a| a.team == 1 && a.alive()) {
        s.game.winner = Some(2);
        return;
    }
    if done {
        next(s);
    }
}
fn next(s: &mut State) {
    let c = s.game.campaign.as_mut().unwrap();
    let level = &c.chapters[c.index];
    let next = if let Some(links) = level
        .story
        .as_ref()
        .and_then(|script| script.links.as_ref())
    {
        let target = links
            .get(&c.progress.branch)
            .or_else(|| (links.len() == 1).then(|| links.values().next()).flatten());
        target
            .and_then(|key| c.chapters.iter().position(|ch| &ch.id == key))
            .unwrap_or(c.chapters.len())
    } else {
        c.index + 1
    };
    if c.chapters.get(next).map(|q| &q.id) != Some(&level.id) {
        *s.game.scores.entry(1).or_default() += 1;
    }
    if next == c.chapters.len() {
        s.game.winner = Some(1);
        return;
    }
    c.index = next;
    c.reached = 0;
    c.progress = story::Progress::default();
    enter(s);
}
pub(crate) fn markers(s: &State) -> Vec<(V, Team, String)> {
    let Some(c) = &s.game.campaign else {
        return vec![];
    };
    let Some(level) = c.chapters.get(c.index) else {
        return vec![];
    };
    if let Some(script) = &level.story {
        return story::markers(s, c, script);
    }
    let mut markers = vec![];
    if let Some(&pos) = level.route.get(c.reached) {
        let label = if level.enemies.is_empty() && c.reached + 1 == level.route.len() {
            "Exit"
        } else {
            "Checkpoint"
        };
        markers.push((pos, 1, label.into()));
    }
    markers
}
