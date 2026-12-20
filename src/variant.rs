//! Editable map deltas. File resolution is a pre-match operation. Only the
//! expanded Arena and portable asset references enter the deterministic world.
use crate::{
    import,
    model::{Arena, Gear, M, Placement, V, rng},
    scenery,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, String>;
const MAX_FILE: u64 = 4 << 20;
const MAX_OBJECTS: usize = 4096;
const FORMAT: u32 = 1;
const EXT: &str = ".variant.json";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    #[default]
    Original,
    Clear,
    Sparse,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Variant {
    pub version: u32,
    pub parent: String,
    pub name: String,
    pub preset: Preset,
    pub seed: u64,
    #[serde(deserialize_with = "unique_ids")]
    pub objects: BTreeMap<u32, Placement>,
    #[serde(deserialize_with = "unique_ids")]
    pub spawns: BTreeMap<u32, V>,
    #[serde(deserialize_with = "unique_ids")]
    pub goals: BTreeMap<u32, V>,
    #[serde(deserialize_with = "unique_ids")]
    pub pickups: BTreeMap<u32, (V, Gear)>,
}
// Repeated JSON keys are otherwise silently resolved by parser iteration order.
fn unique_ids<'de, D, T>(deserializer: D) -> std::result::Result<BTreeMap<u32, T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct Entries<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Entries<T> {
        type Value = BTreeMap<u32, T>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("map of unique numeric IDs")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut input: A,
        ) -> std::result::Result<Self::Value, A::Error> {
            let mut table = BTreeMap::new();
            while let Some((id, value)) = input.next_entry::<u32, T>()? {
                if table.insert(id, value).is_some() {
                    return Err(serde::de::Error::custom(format!(
                        "duplicate variant ID {id}"
                    )));
                }
            }
            Ok(table)
        }
    }
    deserializer.deserialize_map(Entries(std::marker::PhantomData))
}
impl Default for Variant {
    fn default() -> Self {
        Self {
            version: FORMAT,
            parent: String::new(),
            name: String::new(),
            preset: Preset::Original,
            seed: 0,
            objects: BTreeMap::new(),
            spawns: BTreeMap::new(),
            goals: BTreeMap::new(),
            pickups: BTreeMap::new(),
        }
    }
}

/// Quarter turns around +Y. Scale and basis use 4096 units per metre.
pub fn placement(asset: &str, pos: V, turns: u8, scale: i32) -> Placement {
    let k = i64::from(scale);
    let (sin, cos) = match turns % 4 {
        0 => (0, k),
        1 => (k, 0),
        2 => (0, -k),
        _ => (-k, 0),
    };
    Placement {
        asset: format!("Data/{}", asset.strip_prefix("Data/").unwrap_or(asset)),
        pos,
        basis: [[cos, 0, sin], [0, k, 0], [-sin, 0, cos]],
    }
}

pub(crate) fn is_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.ends_with(EXT))
}
fn key(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 512
        && path.ends_with(".xml")
        && !path.contains(['\\', ':'])
        && !path.chars().any(char::is_control)
        && path.split('/').all(|s| !matches!(s, "" | "." | ".."))
}
fn bounded(v: V) -> bool {
    [v.x, v.y, v.z]
        .into_iter()
        .all(|n| n.unsigned_abs() <= (8192 * M) as u32)
}
fn valid_basis(m: [[i64; 3]; 3]) -> bool {
    if m.iter()
        .flatten()
        .any(|v| v.unsigned_abs() > (M * 256) as u64)
    {
        return false;
    }
    let [[a, b, c], [d, e, f], [g, h, i]] = m.map(|r| r.map(i128::from));
    a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g) != 0
}
impl Variant {
    pub fn new(parent: &str, name: &str) -> Self {
        Self {
            parent: parent.to_owned(),
            name: name.to_owned(),
            ..Default::default()
        }
    }
    /// Reopen the resolved map as a new draft. A preset can outlive the game
    /// that selected it, so the file is only a hint for recovering the original
    /// edit IDs, unprojected marker heights and map seed.
    pub fn reopen(saved: &Arena, seed: u64, hint: Option<&Path>) -> Result<Self> {
        if saved.source.is_empty() {
            return Err("This map has no installed parent level".into());
        }
        let parent = saved.source.strip_prefix("Data/").unwrap_or(&saved.source);
        if let Some(path) = hint.filter(|p| is_file(p))
            && let Ok(edit) = Self::read(path)
            && edit.name == saved.name
            && edit.parent.strip_prefix("Data/").unwrap_or(&edit.parent) == parent
            && edit.objects.values().eq(saved.placements.iter())
            && let Ok(file) = edit.locate(Some(path))
            && import::load_variant(&file, &edit).as_ref().ok() == Some(saved)
        {
            return Ok(edit);
        }
        let mut edit = Self::new(&format!("Data/{parent}"), &saved.name);
        edit.seed = seed;
        // Replay placements before comparing markers. A new surface may
        // influence the inherited starts, goals and floor pickup heights.
        for piece in &saved.placements {
            edit.objects.insert(edit.next_id(), piece.clone());
        }
        let base = edit.build().ok();
        edit.recover_markers(saved, base.as_ref());
        edit.validate()?;
        Ok(edit)
    }

    fn recover_markers(&mut self, saved: &Arena, base: Option<&Arena>) {
        if base.is_none_or(|b| b.spawns != saved.spawns) {
            for &p in &saved.spawns {
                self.spawns.insert(self.next_id(), p);
            }
        }
        // Changing starts can move auto-generated goals. Keep the saved
        // positions explicit when the original edit history is ambiguous.
        if !self.spawns.is_empty() || base.is_none_or(|b| b.goals != saved.goals) {
            for &p in &saved.goals {
                self.goals.insert(self.next_id(), p);
            }
        }
        // Original inserts inherited pickups first, sparse appends up to
        // five generated ones. Only remove entries we can reproduce.
        let mut explicit = saved.pickups.as_slice();
        self.preset = Preset::Clear;
        if let Some(base) = base {
            if let Some(suffix) = explicit.strip_prefix(base.pickups.as_slice()) {
                self.preset = Preset::Original;
                explicit = suffix;
            }
            if saved.pickups != base.pickups && saved.blocks == base.blocks {
                let mut probe = saved.clone();
                for n in (1..=saved.pickups.len().min(5)).rev() {
                    let offset = saved.pickups.len() - n;
                    probe.pickups.clear();
                    probe.pickups.extend_from_slice(&saved.pickups[..offset]);
                    sparse(&mut probe, self.seed);
                    if probe.pickups == saved.pickups {
                        self.preset = Preset::Sparse;
                        explicit = &saved.pickups[..offset];
                        break;
                    }
                }
            }
        }
        for &item in explicit {
            self.pickups.insert(self.next_id(), item);
        }
    }
    pub fn next_id(&self) -> u32 {
        let next = [
            self.objects.keys().next_back(),
            self.spawns.keys().next_back(),
            self.goals.keys().next_back(),
            self.pickups.keys().next_back(),
        ]
        .into_iter()
        .flatten()
        .copied()
        .max()
        .unwrap_or(0)
        .saturating_add(1);
        if next < u32::MAX {
            return next;
        }
        (1..u32::MAX)
            .find(|n| {
                !self.objects.contains_key(n)
                    && !self.spawns.contains_key(n)
                    && !self.goals.contains_key(n)
                    && !self.pickups.contains_key(n)
            })
            .expect("bounded table has a free id")
    }
    pub fn validate(&self) -> Result<()> {
        if self.version != FORMAT {
            return Err(format!("Unsupported variant version {}", self.version));
        }
        if !key(&self.parent) {
            return Err("Expected a Data-relative XML parent".into());
        }
        if self.name.trim().is_empty()
            || self.name.len() > 160
            || self.name.chars().any(char::is_control)
        {
            return Err("Choose a variant name of 1 to 160 bytes".into());
        }
        if self.objects.len() > MAX_OBJECTS
            || self.spawns.len() > 64
            || self.goals.len() > 128
            || self.pickups.len() > 1024
        {
            return Err("Too many objects or markers in variant".into());
        }
        if self
            .objects
            .keys()
            .chain(self.spawns.keys())
            .chain(self.goals.keys())
            .chain(self.pickups.keys())
            .any(|&n| n == 0 || n == u32::MAX)
        {
            return Err("Invalid variant entry ID".into());
        }
        for (&id, piece) in &self.objects {
            if !piece.asset.starts_with("Data/")
                || !key(&piece.asset)
                || !bounded(piece.pos)
                || !valid_basis(piece.basis)
            {
                return Err(format!(
                    "Invalid scenery reference or transform for object {id}"
                ));
            }
        }
        if self
            .spawns
            .values()
            .chain(self.goals.values())
            .any(|&v| !bounded(v))
            || self
                .pickups
                .values()
                .any(|&(v, item)| !bounded(v) || item == Gear::Empty)
        {
            return Err("Invalid marker position or pickup".into());
        }
        Ok(())
    }
    pub fn read(path: &Path) -> Result<Self> {
        if !is_file(path) {
            return Err(format!("Map variants must end in {EXT}"));
        }
        let file = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let meta = file.metadata().map_err(|e| e.to_string())?;
        if !meta.is_file() || meta.len() > MAX_FILE {
            return Err("Invalid map variant file size".into());
        }
        let mut bytes = Vec::new();
        file.take(MAX_FILE + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_FILE {
            return Err("Map variant exceeds 4 MiB".into());
        }
        let edit: Self =
            serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        edit.validate()?;
        Ok(edit)
    }
    pub fn write(&self, path: &Path) -> Result<()> {
        self.validate()?;
        if !is_file(path) {
            return Err(format!("Map variants must end in {EXT}"));
        }
        let mut bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        if bytes.len() as u64 > MAX_FILE {
            return Err("Map variant exceeds 4 MiB".into());
        }
        if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        // Never truncate an existing save. The final move is within one folder.
        let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| format!("{}: {e}", tmp.display()))?;
        let result = file.write_all(&bytes).and_then(|_| file.sync_all());
        drop(file);
        let result = result.and_then(|_| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result.map_err(|e| format!("{}: {e}", path.display()))
    }
    fn locate(&self, source: Option<&Path>) -> Result<PathBuf> {
        let mut roots = Vec::new();
        if let Some(path) = source {
            let file = path.canonicalize().map_err(|e| e.to_string())?;
            if let Some(root) = file
                .ancestors()
                .find(|p| p.file_name().is_some_and(|s| s == "Data"))
            {
                roots.push(root.to_owned());
            }
            if let Some(dir) = file.parent() {
                roots.push(dir.join("Data"));
            }
        }
        if let Some(data) = std::env::var_os("OVERGROWTH_DATA") {
            roots.push(data.into());
        }
        if let Some(root) = scenery::data() {
            roots.push(root);
        }
        let key = self.parent.strip_prefix("Data/").unwrap_or(&self.parent);
        if key.starts_with("@mods/")
            && let Some(file) = scenery::asset(key)
        {
            return Ok(file);
        }
        for root in roots {
            let Ok(root) = root.canonicalize() else {
                continue;
            };
            let Ok(file) = root.join(key).canonicalize() else {
                continue;
            };
            if file.starts_with(&root) && file.is_file() {
                return Ok(file);
            }
        }
        Err(format!(
            "Missing XML parent {}. Set OVERGROWTH_DATA to the game Data folder.",
            self.parent
        ))
    }
    /// Compile an in-memory edit against the installed parent.
    pub fn build(&self) -> Result<Arena> {
        self.validate()?;
        import::load_variant(&self.locate(None)?, self)
    }
}
pub(crate) fn load(path: &Path) -> Result<Arena> {
    let edit = Variant::read(path)?;
    import::load_variant(&edit.locate(Some(path))?, &edit)
}

/// Preserve marker XZ instead of making authored locations compete with the
/// grid's auto-placement heuristics. Reject markers over a void or stale Y.
fn project(arena: &Arena, p: V, kind: &str, id: u32) -> Result<V> {
    let y = arena
        .blocks
        .iter()
        .filter(|b| b.under(p))
        .map(|b| b.max.y)
        .filter(|&y| p.y.abs_diff(y) <= 6 * M as u32 && arena.headroom(V { y, ..p }))
        .min_by_key(|&y| (p.y.abs_diff(y), y))
        .ok_or_else(|| format!("{kind} {id} has no supported floor within 6 metres"))?;
    Ok(V::new(p.x, y, p.z))
}
pub(crate) fn apply(arena: &mut Arena, edit: &Variant) -> Result<()> {
    arena.name = edit.name.clone();
    arena.placements = edit.objects.values().cloned().collect();
    let markers = |table: &BTreeMap<u32, V>, name: &str| {
        table
            .iter()
            .map(|(&id, &p)| project(arena, p, name, id))
            .collect::<Result<Vec<_>>>()
    };
    let mut spawns = markers(&edit.spawns, "Spawn")?;
    let goals = markers(&edit.goals, "Goal")?;
    if !spawns.is_empty() {
        if spawns.len() == 1 {
            let anchor = spawns[0];
            let fallback = arena
                .spawns
                .iter()
                .copied()
                .max_by_key(|&p| (p - anchor).flat().len())
                .filter(|&p| (p - anchor).flat().len() >= M * 2)
                .ok_or("No space for opposing start")?;
            spawns.push(fallback);
        }
        arena.spawns = spawns;
    }
    if !goals.is_empty() {
        arena.goals = goals;
    }
    if edit.preset != Preset::Original {
        arena.pickups.clear();
    }
    for (&id, &(p, item)) in &edit.pickups {
        let p = project(arena, p, "Pickup", id)?;
        arena.pickups.push((p, item));
    }
    if edit.preset == Preset::Sparse {
        sparse(arena, edit.seed);
    }
    Ok(())
}
/// Apply a lobby pickup override without dropping a map variant's authored geometry.
pub(crate) fn pickups(a: &mut Arena, preset: Preset, seed: u64) {
    if preset != Preset::Original {
        a.pickups.clear();
    }
    if preset == Preset::Sparse {
        sparse(a, seed);
    }
}
/// Resolve at most five pickups over a canonical half-cell lattice. Give the
/// one premium spawn a height preference. Favor spacing for every other spot.
fn sparse(a: &mut Arena, seed: u64) {
    let mut sites = std::collections::BTreeSet::new();
    for b in &a.blocks {
        let mut x = b.min.x + M / 2;
        while x < b.max.x {
            let mut z = b.min.z + M / 2;
            while z < b.max.z {
                sites.insert((x, z, b.max.y));
                z += M;
            }
            x += M;
        }
    }
    let sites: Vec<_> = sites
        .into_iter()
        .map(|(x, z, y)| V::new(x, y, z))
        .filter(|&p| {
            a.headroom(p)
                && a.spawns.iter().all(|&q| (p - q).flat().len() >= 3 * M)
                && a.goals.iter().all(|&q| (p - q).flat().len() >= 2 * M)
        })
        .collect();
    let special = if rng(seed, 0, 0, 610) & 1 == 0 {
        Gear::Sword
    } else {
        Gear::Spear
    };
    for (n, gear) in [
        special,
        Gear::Staff,
        Gear::Dagger,
        Gear::Dagger,
        Gear::Dagger,
    ]
    .into_iter()
    .enumerate()
    {
        let best = sites
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(idx, p)| {
                let gap = a
                    .pickups
                    .iter()
                    .map(|&(q, _)| (p - q).flat().len())
                    .min()
                    .unwrap_or(12 * M);
                if gap < 5 * M {
                    return None;
                }
                let roll = rng(seed, n as u64, idx as u32, 611);
                let height = if n == 0 {
                    (p.y - a.spawn(1).y).clamp(-6 * M, 8 * M)
                } else {
                    0
                };
                let score = gap.min(12 * M) + height + ((roll % ((M * 4) as u64)) as i32);
                Some(((score, roll, idx), p))
            })
            .max_by_key(|&(key, _)| key);
        if let Some((_, pos)) = best {
            a.pickups.push((pos, gear));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Timeline, model::State, modes::Mode};

    #[test]
    fn markers_respect_the_chosen_storey_and_headroom() {
        let mut a = Arena::training();
        a.blocks.push(crate::model::Block {
            min: V::new(-M, 3 * M, -M),
            max: V::new(M, 4 * M, M),
        });
        let deck = V::new(0, 4 * M, 0);
        for _ in 0..2 {
            assert_eq!(project(&a, V::ZERO, "Goal", 1).unwrap(), V::ZERO);
            assert_eq!(project(&a, deck, "Spawn", 2).unwrap(), deck);
            a.blocks.reverse();
        }
        a.blocks.last_mut().unwrap().min.y = M;
        assert!(!a.headroom(V::ZERO));
        assert_eq!(project(&a, V::ZERO, "Spawn", 1).unwrap(), deck);
    }

    #[test]
    fn sandbox_timeline_recovers_markers_when_variant_is_moved_or_replaced() {
        let mut map = Arena::training();
        map.source = "Levels/test_sandbox_reopen.xml".into();
        map.name = "Saved arena".into();
        map.placements
            .push(placement("Objects/example.xml", V::ZERO, 1, M));
        map.spawns = vec![V::new(-3 * M, 0, M), V::new(3 * M, 0, M)];
        map.goals = vec![V::new(M, 0, M)];
        map.pickups = vec![
            (V::new(2 * M, 0, M), Gear::Dagger),
            (V::new(-M, 0, M), Gear::Staff),
        ];
        let root = std::env::temp_dir().join(format!("lt-editor-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let file = root.join("sandbox.ltln");
        let hint = root.join("stale.variant.json");
        let timeline = Timeline::new(State::new(Mode::Sandbox, 57, map.clone()));
        timeline.save(file.to_str().unwrap()).unwrap();
        let loaded = Timeline::load(file.to_str().unwrap()).unwrap();
        let saved = &loaded.state().arena;
        let recovered = Variant::reopen(saved, 57, Some(&hint)).unwrap();
        Variant::new("Data/Levels/unrelated.xml", &map.name)
            .write(&hint)
            .unwrap();
        assert_eq!(Variant::reopen(saved, 57, Some(&hint)).unwrap(), recovered);
        assert_eq!(recovered.parent, "Data/Levels/test_sandbox_reopen.xml");
        let mut blank = Arena::training();
        blank.source = map.source.clone();
        apply(&mut blank, &recovered).unwrap();
        assert_eq!(blank, map);
        fs::remove_file(file).unwrap();
        fs::remove_file(hint).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn stale_file_with_the_same_name_does_not_override_the_saved_map() {
        let mut edit = Variant::new(scenery::DEFAULT_MAP, "Workshop");
        let base = edit.build().unwrap();
        edit.preset = Preset::Sparse;
        edit.seed = 7189;
        edit.spawns.insert(70, base.spawn(2));
        edit.spawns.insert(80, base.spawn(1));
        edit.goals.insert(93, base.spawn(1));
        edit.pickups.insert(97, (base.spawn(2), Gear::Staff));
        let saved = edit.build().unwrap();
        let path =
            std::env::temp_dir().join(format!("lt-stale-file-{}.variant.json", std::process::id()));
        edit.write(&path).unwrap();
        assert_eq!(Variant::reopen(&saved, 19, Some(&path)).unwrap(), edit);
        edit.goals.clear();
        edit.pickups.clear();
        edit.write(&path).unwrap();
        let draft = Variant::reopen(&saved, 19, Some(&path)).unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(draft.build().unwrap(), saved);
        assert_eq!(Variant::reopen(&saved, 19, None).unwrap(), draft);
    }

    #[test]
    fn recovered_presets_do_not_duplicate_parent_or_seeded_pickups() {
        let parent = Arena::training();
        let extra = (V::new(M, 0, M), Gear::Staff);
        for preset in [Preset::Original, Preset::Clear, Preset::Sparse] {
            let mut edit = Variant::new("Data/Levels/demo.xml", "Workshop");
            edit.preset = preset;
            edit.seed = 29;
            edit.pickups.insert(1, extra);
            let mut saved = parent.clone();
            apply(&mut saved, &edit).unwrap();
            let mut draft = Variant::new(&edit.parent, &edit.name);
            draft.seed = 29;
            draft.recover_markers(&saved, Some(&parent));
            assert_eq!(draft, edit);
            let mut rebuilt = parent.clone();
            apply(&mut rebuilt, &draft).unwrap();
            assert_eq!(rebuilt, saved);
            draft.preset = Preset::Clear;
            apply(&mut rebuilt, &draft).unwrap();
            assert_eq!(rebuilt.pickups, vec![extra]);
        }
    }
}
