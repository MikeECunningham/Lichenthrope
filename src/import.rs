//! Convert an Overgrowth level into the bounded integer geometry stored in a
//! timeline. The source files are needed only while creating a new game.
mod grid;
mod mesh;
mod moveset;

use crate::model::{Arena, Gear, M, V};
use grid::Grid;
pub use grid::heightmap_texel;
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, String>;
const LIMIT: i32 = 8192 * M;

fn read(path: &Path, max: u64) -> Result<Vec<u8>> {
    let info = fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !info.is_file() || info.len() > max {
        return Err(format!("Invalid or oversized input {}", path.display()));
    }
    fs::read(path).map_err(|e| e.to_string())
}

// Only read referenced assets inside the selected Data tree. The optional
// second tree supplies stock objects when the XML lives in a mod/write dir.
struct Roots(Vec<PathBuf>);
impl Roots {
    fn new(file: &Path) -> Self {
        let mut paths = Vec::new();
        if let Some(data) = file
            .ancestors()
            .find(|p| p.file_name().is_some_and(|n| n == "Data"))
        {
            paths.push(data.to_owned());
        }
        if let Some(extra) =
            std::env::var_os("OVERGROWTH_DATA").and_then(|p| fs::canonicalize(p).ok())
        {
            paths.push(extra);
        }
        if paths
            .first()
            .and_then(|r| r.parent())
            .is_some_and(|dir| dir.join("mod.xml").is_file())
            && let Some(root) = crate::scenery::data()
            && !paths.contains(&root)
        {
            paths.push(root)
        }
        Self(paths)
    }
    fn find(&self, path: &str, extension: &str) -> Option<PathBuf> {
        let path = path.strip_prefix("Data/")?;
        if !path.to_ascii_lowercase().ends_with(extension) {
            return None;
        }
        self.0
            .iter()
            .find_map(|root| crate::scenery::under(root, path))
    }
}

// One rounding step to the nearest 1/M of a unit, ties away from zero.
// This also handles the scientific notation used in older saved variants.
pub(crate) fn fixed(raw: &str) -> Option<i32> {
    let (d, e) = match raw.split_once(['E', 'e']) {
        Some((d, e)) => (d, e.parse::<i32>().ok()?),
        None => (raw, 0),
    };
    let mut value = 0i128;
    let mut fraction = None;
    let mut count = 0;
    for ch in d.strip_prefix(['+', '-']).unwrap_or(d).bytes() {
        match ch {
            b'.' if fraction.is_none() => fraction = Some(0),
            b'0'..=b'9' => {
                count += 1;
                if count > 24 {
                    return None;
                }
                value = value * 10 + i128::from(ch - b'0');
                if let Some(n) = &mut fraction {
                    *n += 1
                }
            }
            _ => return None,
        }
    }
    if count == 0 {
        return None;
    }
    let exp = e.checked_sub(fraction.unwrap_or(0))?;
    value *= i128::from(M);
    value = if exp >= 0 {
        value.checked_mul(10i128.checked_pow(exp as u32)?)?
    } else if exp < -30 {
        0
    } else {
        let div = 10i128.pow((-exp) as u32);
        (value + div / 2) / div
    };
    if value > i128::from(LIMIT) {
        return None;
    }
    Some(if raw.starts_with('-') {
        -(value as i32)
    } else {
        value as i32
    })
}

pub(crate) fn attr(tag: &BytesStart<'_>, key: &str) -> Option<String> {
    let a = tag.try_get_attribute(key).ok()??;
    let val = std::str::from_utf8(&a.value).ok()?;
    quick_xml::escape::unescape(val)
        .ok()
        .map(|s| s.into_owned())
}

#[derive(Default)]
struct Scene {
    single_spawn: bool,
    paths: BTreeMap<u32, crate::model::PathPoint>,
    patrol_starts: BTreeMap<u32, u32>,
    water: Vec<crate::model::Water>,
    name: String,
    terrain: String,
    players: Vec<V>,
    bots: Vec<V>,
    spawns: Vec<V>,
    goals: Vec<V>,
    pickups: Vec<(V, Gear)>,
    static_objects: BTreeMap<String, Vec<mesh::Transform>>,
}

pub(crate) fn gear(path: &str) -> Option<Gear> {
    let p = path.to_ascii_lowercase();
    if p.contains("dagger") || p.contains("knife") {
        Some(Gear::Dagger)
    } else if p.contains("staff") {
        Some(Gear::Staff)
    } else if p.contains("spear") {
        Some(Gear::Spear)
    } else if ["sword", "saber", "rapier", "scimitar"]
        .iter()
        .any(|s| p.contains(s))
    {
        Some(Gear::Sword)
    } else {
        None
    }
}

impl Scene {
    fn parse(bytes: &[u8]) -> Result<Self> {
        let mut xml = Reader::from_reader(bytes);
        xml.config_mut().expand_empty_elements = true;
        let mut scene = Self::default();
        let mut placeholder = None;
        let mut water = false;
        let mut actor = None;
        let mut point = None;
        let mut depth = 0usize;
        loop {
            match xml.read_event().map_err(|e| e.to_string())? {
                Event::Start(tag) => {
                    let name = tag.name();
                    if matches!(name.as_ref(), b"Name" | b"Heightmap") {
                        let txt = xml.read_text(name).map_err(|e| e.to_string())?;
                        let raw = txt.decode().map_err(|e| e.to_string())?;
                        let value = quick_xml::escape::unescape(raw.trim())
                            .map_err(|e| e.to_string())?
                            .into_owned();
                        if name.as_ref() == b"Heightmap" {
                            scene.terrain = value
                        } else if scene.name.is_empty() {
                            scene.name = value
                        }
                        continue;
                    }
                    depth += 1;
                    if depth > 512 {
                        return Err("Unreasonably deep level XML".into());
                    }
                    let kind = name.as_ref();
                    if kind == b"Connection" {
                        if let Some(to) = attr(&tag, "id").and_then(|v| v.parse::<u32>().ok()) {
                            if let Some(p) = point.and_then(|k| scene.paths.get_mut(&k)) {
                                p.links.push(to);
                            } else if let Some(id) = actor {
                                scene.patrol_starts.entry(id).or_insert(to);
                            }
                        }
                        continue;
                    }
                    if kind == b"parameter" {
                        if let Some(p) = point.and_then(|k| scene.paths.get_mut(&k))
                            && attr(&tag, "name").as_deref() == Some("Type")
                        {
                            use crate::model::PatrolPose;
                            p.pose = match attr(&tag, "val").as_deref() {
                                Some("Sit") => PatrolPose::Sit,
                                Some("Sleep") => PatrolPose::Sleep,
                                Some("Wounded") => PatrolPose::Wounded,
                                _ => PatrolPose::Stand,
                            };
                        }
                        if let Some(p) = point.and_then(|k| scene.paths.get_mut(&k))
                            && attr(&tag, "name").as_deref() == Some("Wait")
                            && let Some(n) = attr(&tag, "val").and_then(|v| fixed(&v))
                        {
                            p.wait = (n.max(0) as u32 * crate::model::HZ).div_ceil(M as u32);
                        }
                        if water && let Some(pool) = scene.water.last_mut() {
                            match attr(&tag, "name").as_deref() {
                                Some("Lethal") => pool.lethal = true,
                                Some("Invisible") => pool.invisible = true,
                                _ => {}
                            }
                        }
                        if let Some(p) = placeholder
                            && attr(&tag, "name").as_deref() == Some("Name")
                            && matches!(
                                attr(&tag, "val").as_deref(),
                                Some("character_spawn" | "arena_spawn" | "player_spawn" | "spawn")
                            )
                        {
                            scene.spawns.push(p)
                        }
                        continue;
                    }
                    if !matches!(
                        kind,
                        b"ActorObject"
                            | b"PathPointObject"
                            | b"ItemObject"
                            | b"EnvObject"
                            | b"PlaceholderObject"
                            | b"Hotspot"
                    ) {
                        continue;
                    }
                    // Attached gear and decals have no independent world transform.
                    if tag.try_get_attribute("t0").ok().flatten().is_none() {
                        continue;
                    }
                    let file = attr(&tag, "type_file").unwrap_or_default();
                    // Some older exports have invalid transforms on scenery
                    // without collisions. Filter vegetation before parsing.
                    if kind == b"EnvObject" && file.to_ascii_lowercase().contains("/plants/") {
                        continue;
                    }
                    // Some campaign exports park disabled scenery at sentinel coordinates.
                    if kind == b"EnvObject"
                        && ["t0", "t1", "t2"]
                            .iter()
                            .any(|key| attr(&tag, key).is_some_and(|v| fixed(&v).is_none()))
                    {
                        continue;
                    }
                    let tf = mesh::Transform::parse(&tag)?;
                    let p = tf.pos;
                    if kind == b"ActorObject" {
                        actor = attr(&tag, "id").and_then(|v| v.parse::<u32>().ok());
                    }
                    match kind {
                        b"PathPointObject" => {
                            point = attr(&tag, "id").and_then(|v| v.parse::<u32>().ok());
                            if let Some(key) = point {
                                scene.paths.insert(
                                    key,
                                    crate::model::PathPoint {
                                        pos: p,
                                        ..Default::default()
                                    },
                                );
                            }
                        }
                        b"ActorObject"
                            if matches!(attr(&tag, "is_player").as_deref(), Some("1" | "true")) =>
                        {
                            scene.players.push(p)
                        }
                        b"ActorObject" => scene.bots.push(p),
                        b"Hotspot" if file.ends_with("/wet_cube.xml") => {
                            let axes = [0, 1, 2].map(|i| {
                                let [x, y, z] = tf.basis.map(|a| {
                                    a[i].clamp(-i64::from(LIMIT), i64::from(LIMIT)) as i32
                                });
                                V::new(x, y, z)
                            });
                            scene.water.push(crate::model::Water {
                                center: p,
                                axes,
                                ..Default::default()
                            });
                            water = true
                        }
                        b"PlaceholderObject" => placeholder = Some(p),
                        b"ItemObject" => {
                            if let Some(item) = gear(&file) {
                                scene.pickups.push((p, item))
                            }
                        }
                        _ if file.ends_with("/pvp/zone.xml")
                            || file.ends_with("/ctf/capture.xml") =>
                        {
                            scene.goals.push(p)
                        }
                        _ if file.ends_with("/ctf/base.xml")
                            || file.ends_with("/ctf/combined.xml") =>
                        {
                            scene.spawns.push(p)
                        }
                        b"EnvObject" => scene.static_objects.entry(file).or_default().push(tf),
                        _ => {}
                    }
                }
                Event::End(tag) => {
                    if tag.name().as_ref() == b"ActorObject" {
                        actor = None;
                    }
                    if tag.name().as_ref() == b"PathPointObject" {
                        point = None;
                    }
                    if tag.name().as_ref() == b"Hotspot" {
                        water = false;
                    }
                    if tag.name().as_ref() == b"PlaceholderObject" {
                        placeholder = None;
                    }
                    depth = depth.checked_sub(1).ok_or("Unmatched closing element")?;
                }
                Event::Eof if depth > 0 => return Err("Truncated level XML".into()),
                Event::Eof => break,
                _ => {}
            }
        }
        scene
            .patrol_starts
            .retain(|_, k| scene.paths.contains_key(k));
        Ok(scene)
    }
}

/// Load one local XML map. Coordinates stay in the source world's reference
/// frame. Only compact, quantized blocks and positions enter the simulation.
pub fn load(path: &Path) -> Result<Arena> {
    if crate::variant::is_file(path) {
        return crate::variant::load(path);
    }
    load_at(path, None, None)
}
pub(crate) fn load_variant(path: &Path, edit: &crate::variant::Variant) -> Result<Arena> {
    load_at(path, None, Some(edit))
}

/// Import a 96 m campaign window around the active encounter. Spawn and
/// objective selection should not reuse landmarks from a previous encounter.
pub fn load_focus(path: &Path, focus: V) -> Result<Arena> {
    if [focus.x, focus.y, focus.z]
        .iter()
        .any(|c| c.unsigned_abs() > LIMIT as u32)
    {
        return Err("Encounter outside supported world coordinates".into());
    }
    load_at(path, Some((focus, 2 * M)), None)
}
/// The same importer at native metre spacing for small parkour platforms.
pub(crate) fn load_parkour(path: &Path, focus: V) -> Result<Arena> {
    load_at(path, Some((focus, M)), None)
}
fn load_at(
    path: &Path,
    focus: Option<(V, i32)>,
    edit: Option<&crate::variant::Variant>,
) -> Result<Arena> {
    let file = path.canonicalize().map_err(|e| e.to_string())?;
    let roots = Roots::new(&file);
    let mut scene = Scene::parse(&read(&file, 64 << 20)?)?;
    if scene.name.is_empty() {
        scene.name = file
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }
    let mut grid = if let Some((focus, step)) = focus {
        scene.single_spawn = step == M;
        scene.players = vec![focus];
        scene.spawns.clear();
        scene.bots.clear();
        scene.goals.clear();
        Grid::around(focus, step)
    } else {
        Grid::new(&scene)
    };
    if !scene.terrain.is_empty()
        && !scene
            .terrain
            .eq_ignore_ascii_case("Data/Textures/black.tga")
    {
        let image = roots.find(&scene.terrain, ".png").ok_or_else(|| {
            format!(
                "Missing heightmap {}. Set OVERGROWTH_DATA to the stock Data folder.",
                scene.terrain
            )
        })?;
        grid.terrain(&image)?;
    }
    // Freeze the parent sampling window. Editing a marker must not move the
    // collision grid underneath unrelated geometry.
    if let Some(edit) = edit {
        for (&id, piece) in &edit.objects {
            if roots.find(&piece.asset, ".xml").is_none() {
                return Err(format!("Missing object {id}: {}", piece.asset));
            }
            scene
                .static_objects
                .entry(piece.asset.clone())
                .or_default()
                .push(mesh::Transform {
                    pos: piece.pos,
                    basis: piece.basis,
                });
        }
        if !edit.spawns.is_empty() {
            scene.players = edit.spawns.values().copied().collect();
            scene.spawns.clear();
            scene.bots.clear();
        }
        if !edit.goals.is_empty() {
            scene.goals = edit.goals.values().copied().collect();
        }
    }
    grid.objects(&scene.static_objects, &roots)?;
    let mut arena = grid.finish(scene)?;
    arena.attacks = moveset::read_set(&roots);
    arena.rigs = crate::ragdoll::Rigs::import(&arena.attacks, |name, extension| {
        roots.find(name, extension)
    });
    if let Some(root) = file
        .ancestors()
        .filter(|p| p.file_name().is_some_and(|n| n == "Data"))
        .last()
    {
        arena.source = file
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace(char::from(92), "/");
    }
    if let Some(root) = file
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "Data"))
        && let Some(dir) = root.parent()
        && let Ok(pack) = crate::mods::manifest::inspect(&dir.join("mod.xml"))
    {
        if pack.id.contains(['/', '\\']) || matches!(pack.id.as_str(), "." | "..") {
            return Err("invalid level package id".into());
        }
        let key = file
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace(char::from(92), "/");
        arena.source = format!("@mods/{}/{key}", pack.id);
    }
    if let Some(edit) = edit {
        crate::variant::apply(&mut arena, edit)?;
    }
    Ok(arena)
}

/// Raw scene instances use the same coordinate conversion as the collision
/// importer, including old files with only three quaternion components.
pub fn placement(tag: &BytesStart<'_>) -> Option<(V, [[i64; 3]; 3])> {
    let tf = mesh::Transform::parse(tag).ok()?;
    Some((tf.pos, tf.basis))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decimals() {
        assert_eq!(fixed("-3.125"), Some(-12800));
        assert_eq!(fixed("1e-03"), Some(4));
        assert_eq!(fixed("-.0001220703125"), Some(-1));
        assert_eq!(fixed("3.8e-005"), Some(0));
        assert_eq!(fixed("1e+4"), None);
        assert_eq!(fixed("NaN"), None);
    }
}
