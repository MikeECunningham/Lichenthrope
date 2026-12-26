//! The level name alone does not identify a multiplayer simulation. Bind
//! gameplay data and active mod order to each tape and command session.
//! No content, paths, mod activation switches or console text are accepted
//! from a peer. Only the small typed rules below can be applied.
mod geometry;
use super::{Session, Writer};
use crate::host_abi::Text;
use lichenthrope_storage::OsStrExt;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    ffi::{CStr, CString, OsStr, c_char},
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU8, Ordering},
};

use lichenthrope_game::insane;

const FLAGS: [&str; 12] = [
    "tutorials",
    "armor_localized",
    "player_invincible",
    "campaign_mp_scaling",
    "campaign_mp_nightmare",
    "difficulty_scaling",
    "campaign_ai_scaling",
    "campaign_armor_scaling",
    "campaign_weapon_scaling",
    "oo_arena_random",
    "auto_camera",
    "insane_ai",
];
// The original bit distinguishes legacy from localized armor. Weighted
// protection is a third choice. Use a spare bit in the existing rules
// word so the packet and positional recording format stay the same size.
const LOCALIZED: u32 = 1 << 1;
const WEIGHTED: u32 = 1 << FLAGS.len();
// All file-backed timelines bind both the gameplay catalog and the
// map-specific terrain, collision and navigation inputs.
const RULE_VERSION: u32 = 4;
const OFFER_SIZE: usize = 32 + 4 * (6 + insane::SCALES.len());
const GROUPS: [&str; 10] = [
    "Scripts",
    "Attacks",
    "Characters",
    "Animations",
    "Items",
    "Skeletons",
    "Objects",
    "Materials",
    "Prefabs",
    // Layout coordinates select bases, scoring zones and team starts.
    // A .txt under this mount can change the very first simulated tick.
    "PvP",
];
const SOLO: u32 = u32::MAX;
static ASSIST: [AtomicU8; 64] = [const { AtomicU8::new(0) }; 64];

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(super) struct Rules {
    difficulty: u32,
    speed: u32,
    flags: u32,
    ai_rate: u32,
    // One host-owned set per recording or match. Never re-read a viewer's
    // AI preferences during a replay, seek or simulation takeover.
    tactics: u32,
    tuning: [u32; 5],
    // One bit per negotiated seat. An offline game may have any
    // number of local devices, all following the same original setting.
    ledges: u32,
}
impl Rules {
    fn validate(&self) -> Result<(), String> {
        if !(0.0..=10.0).contains(&f32::from_bits(self.difficulty))
            || !(0.1..=10.0).contains(&f32::from_bits(self.speed))
            || self.flags >= WEIGHTED * 2
            || self.flags & (LOCALIZED | WEIGHTED) == WEIGHTED
            || self.ai_rate > 16
            || self.tuning.iter().zip(insane::SCALES).any(|(&bits, key)| {
                !(0.0..=insane::ceiling(key.to_bytes()).unwrap()).contains(&f32::from_bits(bits))
            })
        {
            return Err("Invalid simulation rules".into());
        }
        Ok(())
    }
    fn local() -> Result<Self, String> {
        let get = |key: &str| {
            let name = CString::new(key).unwrap();
            unsafe { lich_rule_number(name.as_ptr()) }
        };
        let mut flags = 0;
        for (bit, name) in FLAGS.iter().enumerate() {
            let value = get(name);
            if value != 0. {
                flags |= 1 << bit;
            }
            if *name == "armor_localized" && value == 2. {
                flags |= WEIGHTED;
            }
        }
        let result = Self {
            difficulty: get("game_difficulty").to_bits(),
            speed: get("global_time_scale_mult").max(0.1).to_bits(),
            flags,
            ai_rate: get("campaign_ai_scaling_rate") as u32,
            tactics: insane::FLAGS
                .iter()
                .enumerate()
                .fold(0, |mask, (bit, key)| {
                    mask | (u32::from(get(key.to_str().unwrap()) != 0.) << bit)
                }),
            tuning: insane::SCALES.map(|key| get(key.to_str().unwrap()).to_bits()),
            ledges: if get("auto_ledge_grab") != 0. {
                SOLO
            } else {
                0
            },
        };
        result.validate()?;
        Ok(result)
    }
    fn overlay(&self) -> CString {
        // Shadow config is process-local. Do not persist another machine's
        // settings or include presentation/input settings in this overlay.
        let mut values = format!(
            "game_difficulty: {}\nglobal_time_scale_mult: {}\ncampaign_ai_scaling_rate: {}\n",
            f32::from_bits(self.difficulty),
            f32::from_bits(self.speed),
            self.ai_rate
        );
        for (bit, name) in FLAGS.iter().enumerate() {
            if *name == "armor_localized" && self.flags & WEIGHTED != 0 {
                values.push_str("armor_localized: 2\n");
            } else {
                values.push_str(&format!("{}: {}\n", name, (self.flags >> bit) & 1 == 1));
            }
        }
        for (bit, key) in insane::FLAGS.iter().enumerate() {
            values.push_str(&format!(
                "{}: {}\n",
                key.to_str().unwrap(),
                self.tactics & (1 << bit) != 0
            ));
        }
        for (key, bits) in insane::SCALES.into_iter().zip(self.tuning) {
            values.push_str(&format!(
                "{}: {}\n",
                key.to_str().unwrap(),
                f32::from_bits(bits)
            ));
        }
        CString::new(values).unwrap()
    }
    fn apply(&self) {
        let data = self.overlay();
        unsafe { lichenthrope_game::load_config(&data) };
        for (i, assist) in ASSIST.iter().enumerate() {
            assist.store(
                if self.ledges == SOLO || i < 32 && self.ledges & (1 << i) != 0 {
                    2
                } else {
                    1
                },
                Ordering::Relaxed,
            );
        }
    }
    fn combine(&mut self, other: Self, host: bool, locally: u32, remotely: u32) {
        let (first, last) = if host {
            (locally, remotely)
        } else {
            (remotely, locally)
        };
        let (mut a, b) = if host {
            (self.clone(), other)
        } else {
            (other, self.clone())
        };
        let mask = |seats: u32| (1u32 << seats) - 1;
        a.ledges = (a.ledges & mask(first)) | ((b.ledges & mask(last)) << first);
        *self = a;
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_ledge_assist(seat: i32, local: bool) -> bool {
    match ASSIST.get(seat as usize).map(|v| v.load(Ordering::Relaxed)) {
        Some(1) => false,
        Some(2) => true,
        _ => local,
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
struct Provider {
    id: String,
    release: String,
    network: String,
    save: String,
}
fn provider_mismatch(installed: &[Provider], recorded: &[Provider]) -> String {
    // Identify the first incompatible mount, even if the public versions
    // match and only a mod's network or save contract has changed.
    let index = installed
        .iter()
        .zip(recorded)
        .take_while(|(a, b)| a == b)
        .count();
    let a = installed.get(index);
    let b = recorded.get(index);
    let label = |item: &Provider| format!("{} {}", item.id, item.release);
    let reason = match (a, b) {
        (Some(a), Some(b)) if a.id == b.id && a.release == b.release => {
            let kind = if a.network != b.network {
                "network"
            } else {
                "save"
            };
            format!("{} has a different {kind} contract.", label(a))
        }
        (Some(a), Some(b)) if a.id == b.id => format!("Expected {}. Found {}.", label(b), label(a)),
        (Some(a), _) if !recorded.iter().any(|v| v.id == a.id) => {
            format!("Only this installation has {} active.", label(a))
        }
        (_, Some(b)) if !installed.iter().any(|v| v.id == b.id) => {
            format!("The recording needs {}.", label(b))
        }
        (Some(a), Some(b)) => format!(
            "Expected {} at position {}. Found {}.",
            label(b),
            index + 1,
            label(a)
        ),
        _ => "The number of active mods differs.".into(),
    };
    format!(
        "Replay mod order or versions differ. {reason} Check the Overgrowth Steam branch and active mods."
    )
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(super) struct Environment {
    revision: u32,
    mods: Vec<Provider>,
    level: [u8; 32],
    content: [u8; 32],
    rules: Rules,
}
impl Environment {
    pub fn validate(&self) -> Result<(), String> {
        if self.revision != RULE_VERSION {
            return Err("Recording requires different simulation rules".into());
        }
        if self.mods.len() > 4096
            || self.mods.iter().any(|m| {
                m.id.is_empty()
                    || [&m.id, &m.release, &m.save, &m.network]
                        .iter()
                        .any(|s| s.len() > 1024 || s.chars().any(char::is_control))
            })
        {
            return Err("Invalid recording mod list".into());
        }
        self.rules.validate()
    }
    pub(super) fn compare(&self, required: &Self) -> Result<(), String> {
        if self.revision != required.revision {
            return Err("Recording uses a different gameplay fingerprint".into());
        }
        if self.mods != required.mods {
            return Err(provider_mismatch(&self.mods, &required.mods));
        }
        if self.level != required.level {
            return Err(
                "The level, terrain, collision or navigation data differs from the recording. Check the map files and Overgrowth Steam branch."
                    .into(),
            );
        }
        if self.content != required.content {
            return Err("Replay gameplay data changed (scripts, characters, animations, models or object definitions). Check the game builds, mods and Overgrowth Steam branch.".into());
        }
        Ok(())
    }
    pub(super) fn next_map(&self, map: &str) -> Result<Self, String> {
        let scan = Scan::collect(map)?;
        let level = fs::read(&scan.sources.level)
            .map_err(|e| format!("Cannot read campaign map {map}: {e}"))?;
        // Same mounted providers and negotiated controller options. Only
        // the map file changes within a running command campaign.
        Ok(Self {
            level: geometry::level(&scan.sources.paths, map, &level)
                .map_err(|e| format!("Cannot identify campaign level {map}: {e}"))?,
            ..self.clone()
        })
    }
    // Initial offers use local controller indices. A stored party has the
    // final mask for all seats. Expose the local suffix so negotiation
    // reads the settings of this peer, even after a split-screen swap.
    pub(super) fn project_seats(&mut self, base: u32) {
        self.rules.ledges >>= base;
    }
    pub fn offer(&self) -> [u8; OFFER_SIZE] {
        let mut buf = [0; OFFER_SIZE];
        let hash = blake3::hash(
            &rmp_serde::to_vec(&(self.revision, &self.mods, self.level, self.content))
                .expect("simulation descriptor"),
        );
        buf[..32].copy_from_slice(hash.as_bytes());
        let rules = &self.rules;
        for (chunk, value) in buf[32..].as_chunks_mut::<4>().0.iter_mut().zip(
            [
                rules.difficulty,
                rules.speed,
                rules.flags,
                rules.ai_rate,
                rules.ledges,
                rules.tactics,
            ]
            .into_iter()
            .chain(rules.tuning),
        ) {
            *chunk = value.to_le_bytes()
        }
        buf
    }
    pub fn accept(
        &mut self,
        data: &[u8; OFFER_SIZE],
        host: bool,
        local: u32,
        remote: u32,
    ) -> Result<(), String> {
        let offer = self.decode(data)?;
        self.rules.combine(offer, host, local, remote);
        Ok(())
    }
    pub fn adopt(&mut self, data: &[u8; OFFER_SIZE], base: u32, count: u32) -> Result<(), String> {
        let offer = self.decode(data)?;
        let mask = (1_u32 << count) - 1;
        if (offer.ledges >> base) & mask != self.rules.ledges & mask {
            return Err("Command assignment changed local ledge preferences".into());
        }
        self.rules = offer;
        Ok(())
    }
    fn decode(&self, data: &[u8; OFFER_SIZE]) -> Result<Rules, String> {
        if data[..32] != self.offer()[..32] {
            return Err("Command peers have different levels, mods or gameplay data".into());
        }
        let [
            difficulty,
            speed,
            flags,
            ai_rate,
            ledges,
            tactics,
            tuning @ ..,
        ]: [u32; (OFFER_SIZE - 32) / 4] = std::array::from_fn(|i| {
            u32::from_le_bytes(data[32 + i * 4..36 + i * 4].try_into().unwrap())
        });
        let offer = Rules {
            difficulty,
            speed,
            flags,
            ai_rate,
            ledges,
            tactics,
            tuning,
        };
        offer.validate()?;
        Ok(offer)
    }
}

unsafe extern "C" {
    fn lich_rule_number(name: *const c_char) -> f32;
    fn lich_rule_sources(ctx: *mut std::ffi::c_void);
    fn lich_rule_level(ctx: *mut std::ffi::c_void, name: *const c_char);
}

#[derive(Default)]
struct Sources {
    mods: Vec<Provider>,
    paths: Vec<PathBuf>,
    level: PathBuf,
}
fn resolve(text: &Text) -> PathBuf {
    PathBuf::from(OsStr::from_bytes(text.bytes()))
}
#[unsafe(no_mangle)]
extern "C" fn lich_active_mod(
    out: &mut Sources,
    path: &Text,
    id: &Text,
    release: &Text,
    network: &Text,
    save: &Text,
) {
    let read = |t: &Text| String::from_utf8_lossy(t.bytes()).into_owned();
    out.mods.push(Provider {
        id: read(id),
        release: read(release),
        network: read(network),
        save: read(save),
    });
    if !path.bytes().is_empty() {
        out.paths.push(resolve(path));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_data_path(out: &mut Sources, root: *const c_char) {
    out.paths.push(PathBuf::from(OsStr::from_bytes(
        unsafe { CStr::from_ptr(root) }.to_bytes(),
    )));
}
#[unsafe(no_mangle)]
extern "C" fn lich_level_path(out: &mut Sources, path: &Text) {
    out.level = resolve(path);
}

fn files(
    base: &Path,
    relative: &Path,
    list: &mut BTreeMap<PathBuf, PathBuf>,
    depth: u32,
) -> io::Result<()> {
    if depth > 32 {
        return Err(io::Error::other("Data tree too deep"));
    }
    let entries = match fs::read_dir(base.join(relative)) {
        Ok(items) => items,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    for item in entries {
        let item = item?;
        let name = item.file_name();
        if name.as_bytes().starts_with(b".") {
            continue;
        }
        let key = relative.join(&name);
        let kind = item.file_type()?;
        // Top-level scans run only inside active mod mounts. The standard
        // folders are handled separately, including the selected map and its
        // navigation data. Never descend into other (inactive) mods or caches.
        if relative.as_os_str().is_empty() && kind.is_dir() {
            let folder = name.to_str().unwrap_or_default();
            if GROUPS.contains(&folder)
                || matches!(folder, "Models" | "Custom")
                || matches!(
                    folder.to_ascii_lowercase().as_str(),
                    "mods"
                        | "modsdatacache"
                        | "temp"
                        | "levelnavmeshes"
                        | "textures"
                        | "images"
                        | "fonts"
                        | "sounds"
                        | "sound"
                        | "music"
                        | "glsl"
                        | "shaders"
                        | "particles"
                        | "decals"
                        | "localization"
                )
            {
                continue;
            }
        }
        if kind.is_dir() {
            files(base, &key, list, depth + 1)?;
        } else if (kind.is_file() || kind.is_symlink() && item.path().is_file())
            && !matches!(
                key.extension().and_then(OsStr::to_str),
                Some("bak" | "tmp" | "orig" | "png" | "jpg" | "dds" | "crn" | "cache")
            )
        {
            list.entry(key).or_insert_with(|| item.path());
        }
    }
    Ok(())
}

fn content(roots: &[PathBuf]) -> io::Result<([u8; 32], usize)> {
    // Respect search order. A shadowed file, host path, directory timestamp,
    // texture conversion cache or chosen renderer cannot alter this digest.
    let mut catalog = BTreeMap::new();
    for path in roots {
        let root = path.join("Data");
        for group in GROUPS {
            files(&root, Path::new(group), &mut catalog, 0)?;
        }
        files(&root, Path::new("Models"), &mut catalog, 0)?;
        files(&root, Path::new("Custom"), &mut catalog, 0)?;
        if path.join("mod.xml").is_file() {
            files(&root, Path::new(""), &mut catalog, 0)?;
        }
        for file in [
            "weapon_categories.xml",
            "version.xml",
            "core_reference_manifest.xml",
        ] {
            if root.join(file).is_file() {
                catalog
                    .entry(PathBuf::from(file))
                    .or_insert_with(|| root.join(file));
            }
        }
    }
    catalog.retain(|key, _| {
        // Workshop packs often keep everything in a single author directory.
        // Include their simulation inputs without hashing texture/audio caches.
        if !key.starts_with("Models") && !GROUPS.iter().any(|group| key.starts_with(group)) {
            return key.extension().and_then(OsStr::to_str).is_some_and(|ext| {
                if key.starts_with("Levels") && ext.eq_ignore_ascii_case("xml") {
                    return false;
                }
                matches!(
                    ext.to_ascii_lowercase().as_str(),
                    "as" | "xml"
                        | "json"
                        | "obj"
                        | "fzx"
                        | "phxbn"
                        | "rig"
                        | "skl"
                        | "anim"
                        | "anm"
                )
            });
        }
        !key.starts_with("Models")
            || key.extension().and_then(OsStr::to_str).is_some_and(|ext| {
                ext.eq_ignore_ascii_case("obj") || ext.eq_ignore_ascii_case("fzx")
            })
    });
    Ok((geometry::catalog(&catalog)?, catalog.len()))
}

pub(super) fn no_dialogues() -> bool {
    unsafe { lich_rule_number(c"no_dialogues".as_ptr()) != 0.0 }
}

/// Copy mount names and local preferences at the engine barrier, then
/// release the registry before reading the installed content on a worker.
pub(super) struct Scan {
    sources: Sources,
    rules: Rules,
    name: String,
}
impl Scan {
    pub fn collect(name: &str) -> Result<Self, String> {
        let mut sources = Sources::default();
        let path = CString::new(name).map_err(|e| e.to_string())?;
        let ctx = std::ptr::from_mut(&mut sources).cast();
        unsafe {
            if !lichenthrope_game::session_saves::available_map(name.as_bytes()) {
                return Err(format!("No active mod declares the map {name}"));
            }
            lich_rule_sources(ctx);
            lich_rule_level(ctx, path.as_ptr())
        }
        Ok(Self {
            sources,
            rules: Rules::local()?,
            name: name.into(),
        })
    }
    pub fn finish(self) -> Result<(Environment, usize), String> {
        let sources = self.sources;
        let level = fs::read(&sources.level)
            .map_err(|e| format!("Cannot open recording level {}: {e}", self.name))?;
        let (gameplay, count) =
            content(&sources.paths).map_err(|e| format!("Cannot identify gameplay assets: {e}"))?;
        if count == 0 {
            return Err("No simulation content is mounted".into());
        }
        let current = Environment {
            revision: RULE_VERSION,
            mods: sources.mods,
            level: geometry::level(&sources.paths, &self.name, &level)
                .map_err(|e| format!("Cannot identify recording geometry {}: {e}", self.name))?,
            content: gameplay,
            rules: self.rules,
        };
        current.validate()?;
        Ok((current, count))
    }
}

impl Session {
    pub(super) fn apply_slot_rules(&self) {
        if let Some(environment) = &self.header.environment {
            environment.rules.apply();
        }
    }

    pub(super) fn mounted(&mut self, apply: bool) -> Result<(), String> {
        if !self.streaming() {
            return Ok(());
        }
        let (mut current, count) = Scan::collect(&self.header.level)?.finish()?;
        if let Some(reader) = &self.reader {
            let required = reader.header.recorded_environment()?;
            current.compare(required)?;
            current.rules = required.rules.clone();
        }
        if let Some(link) = &mut self.link {
            link.environment(&mut current)?;
        }
        self.activate(current, count, apply)
    }
    pub(super) fn activate(
        &mut self,
        current: Environment,
        count: usize,
        apply: bool,
    ) -> Result<(), String> {
        if apply {
            if let Some(entry) = &self.header.entry {
                entry.start(
                    &self.header.level,
                    self.link.as_ref().map(|l| l.profile_run.as_str()),
                )?;
            }
            current.rules.apply()
        }
        eprintln!(
            "Mounted {} gameplay assets and {} mods, difficulty {}, ledge assist mask {:#x}",
            count,
            current.mods.len(),
            f32::from_bits(current.rules.difficulty),
            current.rules.ledges
        );
        // Traces identify the stack the engine actually activated. A mod
        // that failed validation must not count as a successful replay test.
        if self.trace.is_some() {
            if let Ok(providers) = serde_json::to_string(&current.mods) {
                eprintln!("Timeline providers {providers}");
            }
        }
        self.header.environment = Some(current);
        // Even a standalone --level may read a private SavedLevel in Init.
        // Finalize local headers at the same pre-play hook as campaigns.
        if apply && self.reader.is_none() && (self.link.is_none() || self.header.entry.is_some()) {
            return Ok(());
        }
        self.open_writer()
    }
    pub(super) fn open_writer(&mut self) -> Result<(), String> {
        if let Some(path) = self.destination.take() {
            if self.reader.is_none() && self.link.is_none() {
                self.header.level_history =
                    lichenthrope_game::timeline::persistence::take_level_history()?;
            }
            let mut writer = Writer::create(path, &self.header).map_err(|e| e.to_string())?;
            if let (Some(n), Some(source)) = (self.branch, &mut self.reader) {
                writer
                    .prefix(source, n)
                    .map_err(|e| format!("Failed to copy recording prefix: {e}"))?;
            }
            self.writer = Some(writer.into())
        }
        Ok(())
    }
}
pub(super) fn clear() {
    lichenthrope_game::timeline::cancel();
    for assist in &ASSIST {
        assist.store(0, Ordering::Relaxed)
    }
}
#[unsafe(no_mangle)]
extern "C" fn lich_rules_ready() {
    if super::active() {
        super::with(|s| {
            if let Err(e) = s.mounted(true) {
                eprintln!("{e}");
                lichenthrope_game::timeline::reject_start(e)
            }
        })
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    pub(in crate::chronicle) fn sample() -> Environment {
        Environment {
            rules: Rules {
                difficulty: 0.5f32.to_bits(),
                speed: 1f32.to_bits(),
                flags: 3,
                ai_rate: 2,
                tactics: u32::MAX,
                tuning: [1f32.to_bits(); 5],
                ledges: 0,
            },
            revision: RULE_VERSION,
            mods: vec![],
            level: [17; 32],
            content: [41; 32],
        }
    }
    #[test]
    fn replay_error_identifies_extra_missing_reordered_and_edited_mods() {
        let make = |id: &str| Provider {
            id: id.into(),
            release: "1.0".into(),
            network: "3".into(),
            save: "2".into(),
        };
        let mut required = sample();
        required.mods = vec![make("base"), make("survival")];
        let mut here = required.clone();
        here.mods.insert(1, make("versus-online"));
        let message = here.compare(&required).unwrap_err();
        assert!(message.contains("Only this installation has versus-online"));
        assert!(message.contains("Steam branch"));
        assert!(
            required
                .compare(&here)
                .unwrap_err()
                .contains("needs versus-online")
        );
        here.mods.remove(1);
        here.mods.reverse();
        assert!(here.compare(&required).unwrap_err().contains("position 1"));
        here.mods.reverse();
        here.mods[1].save = "3".into();
        assert!(
            here.compare(&required)
                .unwrap_err()
                .contains("different save contract")
        );
    }

    #[test]
    fn refuses_previous_asset_manifest_or_changed_gameplay() {
        let mut old = sample();
        old.revision = RULE_VERSION - 1;
        assert!(old.validate().is_err());
        let mut changed = sample();
        changed.content[31] ^= 1;
        assert!(sample().compare(&changed).is_err());
    }
    #[test]
    fn insane_controls_belong_to_the_recorded_rules() {
        let mut host = sample();
        let bit = FLAGS.iter().position(|&name| name == "insane_ai").unwrap();
        host.rules.flags |= 1 << bit;
        host.rules.tuning[2] = 1.75f32.to_bits();
        host.rules.tactics &= !(1 << 31);
        host.rules.validate().unwrap();
        let text = host.rules.overlay().into_string().unwrap();
        assert!(text.contains("insane_ai: true\n"));
        assert!(text.contains("aio_air_combat: 1.75\n"));
        assert!(text.contains("aio_morale: true\n"));
        assert!(text.contains("aio_ally_cries: false\n"));
        let mut peer = sample();
        peer.accept(&host.offer(), false, 1, 1).unwrap();
        assert_eq!(peer.rules, host.rules);
        for value in [1.01, -0.1, f32::INFINITY, f32::NAN] {
            host.rules.tuning[0] = value.to_bits();
            assert!(host.rules.validate().is_err());
        }
    }

    #[test]
    fn weighted_armor_survives_a_host_offer_and_replay_overlay() {
        let mut host = sample();
        host.rules.flags |= LOCALIZED | WEIGHTED;
        let mut peer = sample();
        peer.accept(&host.offer(), false, 1, 1).unwrap();
        assert!(
            peer.rules
                .overlay()
                .to_str()
                .unwrap()
                .lines()
                .any(|v| v == "armor_localized: 2")
        );
        host.rules.flags &= !LOCALIZED;
        assert!(host.rules.validate().is_err());
    }
    #[test]
    fn host_rules_with_per_machine_ledge_assist() {
        let mut host = sample();
        let mut peer = sample();
        peer.rules.difficulty = 0.9f32.to_bits();
        peer.rules.ledges = SOLO;
        let a = host.offer();
        let b = peer.offer();
        host.accept(&b, true, 2, 3).unwrap();
        peer.accept(&a, false, 3, 2).unwrap();
        assert_eq!(host, peer);
        assert_eq!(host.rules.ledges, 0b11100);
        assert_eq!(host.rules.difficulty, 0.5f32.to_bits());
    }
    #[test]
    fn cannot_start_with_another_level_or_inject_unsupported_rules() {
        let base = sample();
        for i in [0, 32, 36, 40, 44, 56, 60, 64, 68, 72] {
            let mut a = base.clone();
            let mut bytes = base.offer();
            bytes[i..i + 4].fill(255);
            assert!(a.accept(&bytes, false, 1, 1).is_err());
            assert_eq!(a, base)
        }
        let mut b = sample();
        b.level = [0; 32];
        assert!(base.compare(&b).is_err());
        assert!(b.accept(&base.offer(), true, 1, 1).is_err());
    }
    #[test]
    fn simulation_content_is_path_independent_and_respects_override_precedence() {
        let dir = std::env::temp_dir().join(format!("lich-mount-order-{}", std::process::id()));
        let roots = [dir.join("mod"), dir.join("base")];
        for root in &roots {
            let script = root.join("Data/Scripts/a.as");
            fs::create_dir_all(script.parent().unwrap()).unwrap();
            fs::write(script, b"fn(){}").unwrap();
        }
        let expected = content(&roots[..1]).unwrap();
        assert_eq!(content(&roots[1..]).unwrap(), expected);
        fs::write(roots[1].join("Data/Scripts/a.as"), b"fn(){abc()}").unwrap();
        assert_eq!(content(&roots).unwrap(), expected);
        assert_ne!(content(&roots[1..]).unwrap(), expected);
        for root in &roots {
            fs::create_dir_all(root.join("Data/PvP")).unwrap();
            fs::write(root.join("Data/PvP/layouts.txt"), b"base 10 20 30").unwrap();
        }
        let placed = content(&roots).unwrap();
        assert_ne!(placed, expected);
        fs::write(roots[1].join("Data/PvP/layouts.txt"), b"base 20 20 30").unwrap();
        assert_eq!(content(&roots).unwrap(), placed);
        fs::write(roots[0].join("Data/PvP/layouts.txt"), b"base 30 20 30").unwrap();
        assert_ne!(content(&roots).unwrap(), placed);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn mounted_authors_can_keep_simulation_files_outside_standard_folders() {
        let dir = std::env::temp_dir().join(format!("lich-author-data-{}", std::process::id()));
        let roots = std::slice::from_ref(&dir);
        let data = dir.join("Data");
        for file in [
            "WorkshopPack/Objects/door.xml",
            "Custom/Collision/layer.obj",
            "01_scripts/waves.as",
            "WorkshopPack/cached.crn",
            "Mods/disabled/Data/Scripts/player.as",
            "Music/playlist.xml",
            "Levels/another.xml",
        ] {
            let file = data.join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, b"before").unwrap();
        }
        assert_eq!(content(roots).unwrap().1, 1);
        fs::write(dir.join("mod.xml"), b"<Mod/>").unwrap();
        let before = content(roots).unwrap();
        assert_eq!(before.1, 3);
        fs::write(data.join("WorkshopPack/Objects/door.xml"), b"after").unwrap();
        assert_ne!(content(roots).unwrap(), before);
        fs::remove_dir_all(dir).unwrap();
    }
}
