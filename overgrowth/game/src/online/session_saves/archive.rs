// SPDX-License-Identifier: Apache-2.0
//! Host-local session cards (Online/session_saves.cpp and session_mods.cpp).
//! The scene owns its objects and mod handles. Card policy and the atomic
//! thumbnail/manifest transaction are independent of those engine resources.
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};

pub mod history;

const MAX_BYTES: usize = 16 * 1024 * 1024;

/// The replay writer belongs to the Bevy session, not to the engine's asset graph.
/// Capturing the confirmed prefix can reject an in-progress rollback. The caller
/// must keep the previous card, image and recording together on any such failure.
pub type PrefixWriter = fn(&Path, &str) -> io::Result<Option<(u64, [u8; 32])>>;
static WRITER: OnceLock<PrefixWriter> = OnceLock::new();
pub fn install_writer(writer: PrefixWriter) {
    WRITER
        .set(writer)
        .expect("save prefix writer already installed");
}

pub(super) fn writable(
    client_scene: bool,
    client: bool,
    honour: bool,
    finished: bool,
    idle: bool,
    access: crate::timeline::Access,
) -> bool {
    !client_scene && !client && !honour && !finished && idle && !access.read_only()
}

fn asset(path: &str, prefix: &str, max: usize) -> bool {
    path.len() > prefix.len() + 4
        && path.len() <= max
        && path.starts_with(prefix)
        && path.ends_with(".xml")
        && !path.contains("..")
        && !path.contains(['\r', '\n', '\\', ':', '\0'])
}

/// File-format check. It is safe to list a card before its mod is mounted.
pub fn valid_map(path: &[u8]) -> bool {
    std::str::from_utf8(path).is_ok_and(|p| {
        (asset(p, "Data/Levels/", 4096)
            || (asset(p, "Data/Custom/", 4096) && p[12..].contains("/Levels/")))
            && !p.split('/').any(|s| matches!(s, "" | "." | ".."))
            && !p.contains('#')
            && !p.chars().any(char::is_control)
    })
}

/// # Safety
/// Called only at a main-thread barrier with the mod registry mounted.
pub unsafe fn available_map(path: &[u8]) -> bool {
    valid_map(path)
        && (path.starts_with(b"Data/Levels/")
            || unsafe { crate::internal::modloading::declares_map(path) })
}

fn image(slot: i32, id: &str) -> String {
    format!("Textures/SessionSaves/slot{slot}-{id}.jpg")
}

fn mode_label(r: &J) -> String {
    let mode = r["mode"].as_str().unwrap_or_default();
    let mut name = crate::online::pvp_settings::title(mode)
        .or_else(|| r["mode_name"].as_str())
        .unwrap_or(mode)
        .to_owned();
    if matches!(mode, "survival" | "wolfire_survivors") && r["finished"] == true {
        name.push_str(" (game over)");
    }
    name
}

pub(super) struct Card {
    data: PathBuf,
    manifest: PathBuf,
    slot: i32,
}

fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut out = OpenOptions::new().write(true).create_new(true).open(path)?;
    let result = out.write_all(bytes).and_then(|()| out.sync_all());
    drop(out);
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

impl Card {
    pub(super) fn new(root: &Path, slot: i32) -> Option<Self> {
        if slot < 0 || root.as_os_str().is_empty() {
            return None;
        }
        let data = root.join("Data");
        let manifest = data.join(format!("SessionSaves/slot{slot}.json"));
        Some(Self {
            data,
            manifest,
            slot,
        })
    }
    pub(super) fn publish(&self, manifest: &[u8], jpg: &[u8]) -> io::Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros();
        let writer = WRITER
            .get()
            .ok_or_else(|| io::Error::other("session writer unavailable"))?;
        self.commit(manifest, jpg, now, *writer)
    }
    pub(super) fn read(&self) -> Option<(Vec<u8>, String)> {
        let (bytes, _, image) = self.read_record()?;
        Some((bytes, image))
    }

    fn read_record(&self) -> Option<(Vec<u8>, J, String)> {
        if !self.manifest.symlink_metadata().ok()?.is_file() {
            return None;
        }
        let mut buf = Vec::new();
        File::open(&self.manifest)
            .ok()?
            .take((MAX_BYTES + 1) as u64)
            .read_to_end(&mut buf)
            .ok()?;
        if buf.len() > MAX_BYTES {
            return None;
        }
        let record = serde_json::from_slice(&buf).ok()?;
        let picture = image(self.slot, header_id(&record)?);
        Some((buf, record, picture))
    }

    pub(super) fn field(&self, field: &str) -> Option<String> {
        let (_, r, picture) = self.read_record()?;
        let name = mode_label(&r);
        let map = r["map_name"].as_str().or_else(|| r["map"].as_str())?;
        let summary = json!({"image": picture, "mode": name, "map": map, "date": r["date"], "run":r["version"]==history::RUN_VERSION});
        if field == "summary" {
            Some(summary.to_string())
        } else {
            summary.get(field)?.as_str().map(str::to_owned)
        }
    }

    pub(super) fn occupied(&self) -> io::Result<bool> {
        // A damaged manifest also reserves its slot.
        match fs::symlink_metadata(&self.manifest) {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }

    fn tape(&self, picture: &str) -> PathBuf {
        // Derived only from our numeric, validated slot and nonce.
        self.data
            .join("SessionSaves")
            .join(Path::new(picture).file_name().unwrap())
            .with_extension("lct")
    }
    fn remove_media(&self, data: &[u8], picture: &str) {
        if let Ok(v) = serde_json::from_slice::<J>(data)
            && v["timeline"]["version"] == 1
        {
            let _ = fs::remove_file(self.tape(picture));
        }
        let _ = fs::remove_file(self.data.join(picture));
    }
    pub(super) fn delete(&self, expected: &str) -> i32 {
        let Some((data, old)) = self.read() else {
            return 0;
        };
        if expected != old {
            return 0;
        }
        if fs::remove_file(&self.manifest).is_err() {
            return -1;
        }
        self.remove_media(&data, &old);
        1
    }

    fn commit(
        &self,
        manifest: &[u8],
        jpg: &[u8],
        mut nonce: u128,
        prefix: PrefixWriter,
    ) -> io::Result<()> {
        if manifest.len() > MAX_BYTES || jpg.is_empty() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let input: J = serde_json::from_slice(manifest).map_err(|_| io::ErrorKind::InvalidData)?;
        if input.get("timeline").is_some() || input.get("image_id").is_some() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let old = self.read();
        let pictures = self.data.join("Textures/SessionSaves");
        fs::create_dir_all(&pictures)?;
        fs::create_dir_all(self.data.join("SessionSaves"))?;
        let mut picture = image(self.slot, &nonce.to_string());
        while old.as_ref().is_some_and(|(_, p)| p == &picture)
            || self.data.join(&picture).try_exists()?
            || self.tape(&picture).try_exists()?
        {
            nonce = nonce.checked_add(1).ok_or(io::ErrorKind::InvalidData)?;
            picture = image(self.slot, &nonce.to_string());
        }
        // Preserve JsonCpp's original numeric spellings in the gameplay state.
        // CaptureFrame produces a fresh compact object with no image_id.
        let body = manifest
            .strip_prefix(b"{")
            .ok_or(io::ErrorKind::InvalidData)?;
        let mut record = format!("{{\"image_id\":\"{nonce}\",").into_bytes();
        record.extend_from_slice(body);
        if record.len() > MAX_BYTES {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if validate_header(&record).as_deref() != Some(nonce.to_string().as_str()) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let tape = self.tape(&picture);
        let picture = self.data.join(picture);
        let tmp = self.manifest.with_extension(format!("json.{nonce}.tmp"));
        write_new(&picture, jpg)?;
        // The old card remains usable until a complete manifest replaces it.
        let mut attached = false;
        let result = (|| {
            if let Some((ticks, id)) = prefix(&tape, input["map"].as_str().unwrap())? {
                attached = true;
                let timeline = json!({"version":1,"ticks":ticks,"digest":blake3::Hash::from_bytes(id).to_hex().as_str()});
                record.splice(1..1, format!("\"timeline\":{timeline},").bytes());
                if record.len() > MAX_BYTES {
                    return Err(io::ErrorKind::InvalidData.into());
                }
            }
            write_new(&tmp, &record)?;

            if self.slot == 0
                && let Some((bytes, _)) = &old
            {
                self.retain_previous(bytes).inspect_err(|_| {
                    let _ = fs::remove_file(&tmp);
                })?;
            }
            fs::rename(&tmp, &self.manifest).inspect_err(|_| {
                let _ = fs::remove_file(&tmp);
            })
        })();
        if result.is_err() {
            let _ = fs::remove_file(&picture);
            if attached {
                let _ = fs::remove_file(tape);
            }
        } else if self.slot == 0 {
            self.rotate();
        } else if let Some((data, old)) = old {
            self.remove_media(&data, &old);
        }
        result
    }
}

/// List only the canonical manual manifests. Read full world data on demand
/// for visible cards. Missing numbers, temp files and replay files cost no rows.
pub(super) fn manual_slots(root: &Path) -> Vec<i32> {
    let mut cards = Vec::new();
    if root.as_os_str().is_empty() {
        return Vec::new();
    }
    if let Ok(entries) = fs::read_dir(root.join("Data/SessionSaves")) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(digits) = name
                .to_str()
                .and_then(|s| s.strip_prefix("slot")?.strip_suffix(".json"))
            else {
                continue;
            };
            if digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let Ok(slot) = digits.parse::<i32>() else {
                continue;
            };
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_file() {
                cards.push((meta.modified().unwrap_or(UNIX_EPOCH), slot));
            }
        }
    }
    cards.sort_unstable_by(|a, b| b.cmp(a));
    cards.into_iter().map(|(_, slot)| slot).collect()
}

/// Resolve only the locally generated filename. A card from another user
/// cannot make the replay browser open a path from its JSON fields.
pub fn recordings(root: &Path) -> impl Iterator<Item = (i32, PathBuf, [u8; 32], u64)> + '_ {
    std::iter::once(0)
        .chain(manual_slots(root))
        .filter_map(move |slot| {
            let (path, id, ticks) = recording(root, slot)?;
            Some((slot, path, id, ticks))
        })
}

pub fn recording(root: &Path, slot: i32) -> Option<(PathBuf, [u8; 32], u64)> {
    let card = Card::new(root, slot)?;
    let (_, v, image) = card.read_record()?;
    card.recording_data(&v, &image)
}

impl Card {
    fn recording_data(&self, v: &J, image: &str) -> Option<(PathBuf, [u8; 32], u64)> {
        let t = &v["timeline"];
        if t["version"] != 1 {
            return None;
        }
        let digest = blake3::Hash::from_hex(t["digest"].as_str()?).ok()?;
        Some((self.tape(image), *digest.as_bytes(), t["ticks"].as_u64()?))
    }
}

use serde_json::{Value as J, json};
const MAX_STAT: i64 = 1_000_000;

fn number(v: &J, lo: i64, hi: i64) -> bool {
    v.as_i64().is_some_and(|n| (lo..=hi).contains(&n))
}
fn sized(v: &J, n: usize) -> bool {
    v.as_str().is_some_and(|s| s.len() <= n)
}
fn flag(v: &J, key: &str) -> bool {
    v.get(key).is_none_or(J::is_boolean)
}
fn validate_header(bytes: &[u8]) -> Option<String> {
    header_id(&serde_json::from_slice(bytes).ok()?).map(str::to_owned)
}
fn header_id(v: &J) -> Option<&str> {
    let id = v["image_id"].as_str()?;
    if id.is_empty()
        || id.len() > 24
        || !id.bytes().all(|c| c.is_ascii_digit())
        || !valid_map(v["map"].as_str()?.as_bytes())
        || !sized(&v["mode"], 256)
        || !v["date"].is_string()
    {
        return None;
    }
    if v["version"] == history::RUN_VERSION {
        let t = &v["timeline"];
        blake3::Hash::from_hex(t["digest"].as_str()?).ok()?;
        return (t["version"] == 1 && t["ticks"].as_u64()? > 1).then_some(id);
    }
    if !sized(&v["campaign"], 256)
        || !v["lobby"].is_boolean()
        || !flag(v, "local_only")
        || !flag(v, "single_player")
        || !v["rules"].is_object()
        || !v["world"].is_object()
        || v.get("layout").is_some_and(|n| !number(n, 0, 3))
    {
        return None;
    }
    match v["version"].as_i64()? {
        1 if v["progression"].is_object() && v["rules"]["challenge"].is_object() => {}
        2 if v["session_mods"].is_object() => {}
        _ => return None,
    }
    Some(id)
}

fn stat(v: &J) -> bool {
    v.as_f64().is_some_and(|f| f.abs() <= MAX_STAT as f64)
}
fn vector(v: &J) -> bool {
    v.as_array()
        .is_some_and(|a| a.len() == 3 && a.iter().all(stat))
}
fn item(v: &J) -> bool {
    v.as_str()
        .is_some_and(|s| s.is_empty() || asset(s, "Data/Items/", 4095))
}
fn valid_arena(v: &J) -> bool {
    if v["version"] != 1
        || !number(&v["round"], 1, MAX_STAT)
        || !number(&v["phase"], 0, 7)
        || !number(&v["max_points"], 1, MAX_STAT)
        || !number(&v["match_size"], 1, 4096)
        || !v["weapons"].is_boolean()
        || !v["ffa"].is_boolean()
        || !number(&v["challenge_serial"], 0, MAX_STAT)
        || ["battle", "intro", "challenge_match", "challenge_round"]
            .iter()
            .any(|k| !sized(&v[*k], 4096))
    {
        return false;
    }
    let mut keys = BTreeSet::new();
    for field in ["spots", "items", "weights", "fighters"] {
        let Some(rows) = v[field].as_array() else {
            return false;
        };
        if rows.len() > 4096 || (rows.is_empty() && field != "items") {
            return false;
        }
        for row in rows {
            let valid = match field {
                "spots" => {
                    vector(&row["pos"]) && item(&row["weapon"]) && number(&row["team"], 0, 4096)
                }
                "items" => vector(&row["pos"]) && item(&row["path"]),
                "weights" => number(row, 1, 4096),
                _ => {
                    row["key"].as_str().is_some_and(|key| {
                        (5..=24).contains(&key.len())
                            && (key.starts_with("seat") || key.starts_with("fill"))
                            && key.as_bytes()[4..].iter().all(u8::is_ascii_digit)
                            && keys.insert(key)
                    }) && number(&row["points"], 0, MAX_STAT)
                        && number(&row["team"], 1, 4096)
                        && number(&row["spot"], 0, MAX_STAT)
                        && row["winner"].is_boolean()
                }
            };
            if !valid {
                return false;
            }
        }
    }
    true
}

fn rows(v: &J, max: usize, check: impl FnMut(&J) -> bool) -> bool {
    v.is_null()
        || v.as_object()
            .is_some_and(|o| o.len() <= max && o.values().all(check))
}

fn valid_world(v: &J) -> bool {
    if !number(&v["round"], 0, MAX_STAT)
        || (!v["arena"].is_null() && !valid_arena(&v["arena"]))
        || (!v["campaign_transition"].is_null()
            && !v["campaign_transition"]
                .as_str()
                .is_some_and(|s| s.len() <= 4096 && !s.contains(['\r', '\n', '\0'])))
        || !rows(&v["points"], 8192, |p| number(p, 0, MAX_STAT))
        || !rows(&v["goals"], 4096, |g| {
            g.as_str().is_some_and(|s| {
                s.len() <= 65536
                    && s.bytes()
                        .all(|c| c.is_ascii_digit() || c == b'-' || c == b' ')
            })
        })
    {
        return false;
    }
    rows(&v["actors"], 8192, |a| {
        if !a["enabled"].is_boolean()
            || !number(&a["ko"], 0, 2)
            || !vector(&a["pos"])
            || !vector(&a["facing"])
        {
            return false;
        }
        if let Some(s) = a.get("spawn_scaling")
            && (!s["pressure"]
                .as_f64()
                .is_some_and(|f| (-0.25..=1.5).contains(&f))
                || !number(&s["humans"], 1, 4096)
                || !number(&s["bots"], 0, 4096))
        {
            return false;
        }
        if a.get("inventory").is_some() {
            for (k, max) in [("pending_weapons", 3), ("pending_sockets", 15)] {
                if !a[k].is_null() && !number(&a[k], 0, max) {
                    return false;
                }
            }
        }
        ["temp_health", "blood_health", "permanent_health"]
            .iter()
            .all(|k| a[*k].is_null() || stat(&a[*k]))
    })
}

pub(super) fn validate(data: &[u8], world: bool) -> bool {
    data.len() <= MAX_BYTES
        && serde_json::from_slice::<J>(data).is_ok_and(|v| {
            if world {
                valid_world(&v)
            } else {
                valid_arena(&v)
            }
        })
}

// Legacy cards represented PvP teams as a separate mode. Existing free-for-all
// choices must survive when the two modes are merged.
fn migrate(save: &mut J) {
    let team = save["mode"] == "team_deathmatch";
    let dm = team || save["mode"] == "deathmatch";
    if !save["rules"].is_object() {
        return;
    }
    let modes = &mut save["rules"]["mode_settings"];
    if let Some(all) = modes.as_object_mut()
        && let Some(waves) = all.get_mut("survival").and_then(J::as_object_mut)
        && waves.remove("og-online-survival.continuous") == Some(json!(1))
    {
        if waves.get("@variant") == Some(&json!("Wolfire Survivors")) {
            waves.insert("@variant".into(), json!("Standard"));
        }
        if !all.contains_key("wolfire_survivors")
            && let Some(options) = all.remove("survival")
        {
            all.insert("wolfire_survivors".into(), options);
        }
        if save["mode"] == "survival" {
            save["mode"] = json!("wolfire_survivors");
            save["mode_name"] = json!("Wolfire Survivors");
        }
    }
    let modes = &mut save["rules"]["mode_settings"];
    if dm
        && (modes.is_null() || modes.is_object())
        && (modes["deathmatch"].is_null() || modes["deathmatch"].is_object())
    {
        const FFA: &str = "og-online-deathmatch.ffa";
        if team {
            if let Some(old) = modes
                .as_object_mut()
                .and_then(|m| m.remove("team_deathmatch"))
                .filter(J::is_object)
            {
                modes["deathmatch"] = old;
            }
            modes["deathmatch"][FFA] = json!(0);
            save["rules"]["force_teams"] = json!(true);
            save["mode"] = json!("deathmatch");
        } else if modes["deathmatch"].get(FFA).is_none() {
            modes["deathmatch"][FFA] = json!(1);
        }
    }
    if save["session_mods"]["og-online-survival"]["version"] == "1" {
        save["session_mods"]["og-online-survival"]["version"] = json!("2");
    }
    const ID: &str = "og-online-progression";
    let Some(id) = save["image_id"].as_str().map(|s| format!("save-{s}")) else {
        return;
    };
    if !save["session_mods"][ID].is_object() {
        return;
    }
    let p = &mut save["session_mods"][ID];
    if let Some(runtime) = p["runtime"].as_object_mut() {
        let missing = ["profile_run", "profile_event", "profile_completion"]
            .iter()
            .all(|key| !runtime.contains_key(*key));
        let empty = runtime.get("profile_run").is_some_and(|s| s == "")
            && runtime.get("profile_event").is_some_and(|s| s == "")
            && runtime.get("profile_completion").is_some_and(|v| v == 0);
        if missing || empty {
            runtime.insert("profile_run".into(), json!(id));
            runtime.insert("profile_event".into(), json!(""));
            runtime.insert("profile_completion".into(), json!(0));
        }
    }
    let Some(version) = p["version"]
        .as_str()
        .filter(|s| matches!(s.as_bytes(), [b'1'..=b'9'] | b"10" | b"11"))
    else {
        return;
    };
    let split = version == "1";
    let old_defaults = version.len() == 1;
    p["version"] = json!("12");
    if let Some(modes) = save["rules"]["mode_settings"].as_object_mut() {
        for (mode, prefs) in modes {
            let Some(p) = prefs.as_object_mut() else {
                continue;
            };
            if split && p.contains_key("progression_combat") {
                let Some(n @ 0..=1) = p["progression_combat"].as_i64() else {
                    continue;
                };
                if mode == "com-wolfire-arena" {
                    p.insert("progression_gain_kill".into(), json!(1 - n));
                    p.insert("progression_gain_damage".into(), json!(n));
                    p.insert("progression_loss_damage".into(), json!(n));
                }
                p.remove("progression_combat");
            }
            if old_defaults && p.get("progression").is_some_and(|v| v == 1) {
                for key in [
                    "progression_shared",
                    "progression_gain_damage",
                    "progression_gain_round",
                    "progression_gain_match",
                ] {
                    p.entry(key).or_insert(json!(0));
                }
            }
            if let Some(old) = p.remove("progression_free_buffs") {
                if old == 1 {
                    let shared = p.get("progression_shared").cloned().unwrap_or(json!(1));
                    p.entry("progression_shared_choices").or_insert(shared);
                }
                p.entry("progression_levels").or_insert(old);
            }
        }
    }
}

pub(in crate::online) fn migrate_card(bytes: &[u8], providers: LegacyMods) -> Option<Vec<u8>> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let mut value = serde_json::from_slice::<J>(bytes).ok()?;
    migrate_legacy(&mut value, providers);
    migrate(&mut value);
    serde_json::to_vec(&value)
        .ok()
        .filter(|v| v.len() <= MAX_BYTES)
}

// Version 1 always stored both built-in ledgers. An unused ledger must
// not require its provider to be installed to resume an offline game.
#[derive(Default, Clone, Copy)]
pub(in crate::online) struct LegacyMods {
    pub scaling: bool,
    pub progression: bool,
    pub challenge_valid: bool,
    pub ledger_valid: bool,
}

fn populated(v: &J) -> bool {
    match v {
        J::Null => false,
        J::Array(a) => !a.is_empty(),
        J::Object(o) => !o.is_empty(),
        _ => true,
    }
}

fn migrate_legacy(save: &mut J, providers: LegacyMods) {
    if save["version"] != 1
        || !save["rules"]["challenge"].is_object()
        || !save["progression"].is_object()
    {
        return;
    }
    let mut challenge = save["rules"]
        .as_object_mut()
        .unwrap()
        .remove("challenge")
        .unwrap();
    let ledger = save.as_object_mut().unwrap().remove("progression").unwrap();
    let modes = challenge
        .as_object_mut()
        .unwrap()
        .remove("modes")
        .unwrap_or_default();
    save["rules"]["mode_settings"] = modes;
    let enemy = &challenge["enemy_difficulty"];
    let mut scaling_used = !providers.challenge_valid
        || challenge.get("pressure").is_some()
            && (["pressure", "seconds"]
                .iter()
                .any(|k| challenge[*k].as_f64().unwrap_or(0.0) != 0.0)
                || challenge["loop"].as_u64().unwrap_or(0) != 0
                || ["completions", "encounters", "wipes", "foes"]
                    .iter()
                    .any(|k| populated(&challenge[*k]))
                || ["stats", "ai", "armor", "weapons"]
                    .iter()
                    .any(|k| enemy[*k] == true));
    let mut progression_used = !providers.ledger_valid
        || populated(&ledger["players"])
        || populated(&ledger["teams"])
        || ["open", "loop", "final"]
            .iter()
            .any(|k| ledger[*k] != false)
        || ledger["shop"].as_u64().unwrap_or(0) != 0;
    if let Some(modes) = save["rules"]["mode_settings"].as_object_mut() {
        for prefs in modes.values_mut().filter_map(J::as_object_mut) {
            prefs.retain(|key, value| {
                let scaling = key.starts_with("challenge_");
                let progression = key.starts_with("progression");
                let inherited = if scaling && key != "challenge_performance" {
                    2
                } else {
                    0
                };
                if *value != inherited {
                    scaling_used |= scaling;
                    progression_used |= progression;
                    true
                } else {
                    (!scaling || providers.scaling) && (!progression || providers.progression)
                }
            });
        }
    }
    if let Some(settings) = save["rules"]["match"].as_object_mut() {
        settings.retain(|k, v| {
            let default = match k.as_str() {
                "difficulty_scaling" => *v == "0" || *v == "false",
                "campaign_ai_scaling_rate" => *v == "2",
                "campaign_mp_scaling"
                | "campaign_mp_nightmare"
                | "campaign_ai_scaling"
                | "campaign_armor_scaling"
                | "campaign_weapon_scaling" => *v == "1" || *v == "true",
                _ => return true,
            };
            scaling_used |= !default;
            !default || providers.scaling
        });
    }
    save["session_mods"] = json!({});
    for (id, runtime, used) in [
        (
            "og-online-scaling",
            challenge,
            providers.scaling || scaling_used,
        ),
        (
            "og-online-progression",
            ledger,
            providers.progression || progression_used,
        ),
    ] {
        if used {
            save["session_mods"][id] = json!({"version":"1","data":{},"runtime":runtime});
        }
    }
    save["version"] = json!(2);
}

// Slot ownership, saved mode and active-session routing are orthogonal.
// Reject impossible combinations before replacing a live lobby.
pub(super) fn route(single: bool, lobby: bool, pvp: bool, slots: bool, network: bool) -> i32 {
    if single && (lobby || pvp) {
        return -1;
    }
    i32::from(lobby || single && slots) | (i32::from(lobby || network) << 1)
}

#[derive(Eq, PartialEq, Clone, Copy)]
pub(super) struct Selection<'a> {
    pub mode: &'a [u8],
    pub campaign: &'a [u8],
    pub map: &'a [u8],
    pub build: bool,
    pub layout: i32,
}

pub(super) fn matching_slot(slot: i32, saved: Selection<'_>, current: Selection<'_>) -> i32 {
    if slot >= 0 && saved == current {
        slot
    } else {
        -1
    }
}

pub(super) fn phase(phase: i32) -> i32 {
    // Older arena saves could be in a shop at a round boundary.
    if phase == 5 { 3 } else { phase }
}

pub(super) const WIDTH: usize = 256;
pub(super) const HEIGHT: usize = 144;
pub(super) fn thumbnail(pixels: &[u8], width: usize, height: usize) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width.checked_mul(height)?.checked_mul(4)? != pixels.len() {
        return None;
    }
    let mut rgb = vec![0; WIDTH * HEIGHT * 3];
    for (row, dest) in rgb
        .as_chunks_mut::<{ WIDTH * 3 }>()
        .0
        .iter_mut()
        .enumerate()
    {
        let line =
            (height - 1 - ((row as u128 * height as u128) / HEIGHT as u128) as usize) * width;
        for (col, pixel) in dest.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            let start = (line + ((col as u128 * width as u128) / WIDTH as u128) as usize) * 4;
            pixel.copy_from_slice(&pixels[start..start + 3]);
        }
    }
    Some(rgb)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn record() -> J {
        json!({"version":2,"lobby":true,"map":"Data/Levels/a.xml","mode":"survival","campaign":"",
            "world":{"round":0},"rules":{},"session_mods":{},"date":"2026-12-15"})
    }

    #[test]
    fn rolling_checkpoints_preserve_their_own_media_and_continue() {
        let dir = std::env::temp_dir().join(format!(
            "lich-rotating-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let live = Card::new(&dir, 0).unwrap();
        let bytes = serde_json::to_vec(&record()).unwrap();
        live.commit(&bytes, b"first", 11, |path, _| {
            write_new(path, b"first prefix")?;
            Ok(Some((17, [1; 32])))
        })
        .unwrap();
        let old = history::checkpoints(&dir).pop().unwrap();
        assert!(
            live.commit(&bytes, b"failed", 12, |_, _| Err(
                io::ErrorKind::WouldBlock.into()
            ))
            .is_err()
        );
        assert_eq!(history::checkpoints(&dir).len(), 1);
        live.commit(&bytes, b"next", 11, |_, _| Ok(None)).unwrap();
        let all = history::checkpoints(&dir);
        assert_eq!(all.len(), 2);
        assert!(old.remove(&dir).is_err());
        assert!(old.keep(&dir).is_err());
        let first = all.iter().find(|f| !f.current).unwrap();
        let last = all.iter().find(|f| f.current).unwrap();
        let keep = first.keep(&dir).unwrap();
        first.remove(&dir).unwrap();
        assert!(first.keep(&dir).is_err());
        assert_eq!(
            fs::read(dir.join("Data").join(image(keep, "11"))).unwrap(),
            b"first"
        );
        let (tape, digest, ticks) = recording(&dir, keep).unwrap();
        assert_eq!((digest, ticks), ([1; 32], 17));
        assert_eq!(fs::read(tape).unwrap(), b"first prefix");
        let latest = last.keep(&dir).unwrap();
        assert_ne!(latest, keep);
        assert_eq!(live.read().unwrap().1, image(0, "12"));
        assert_eq!(history::checkpoints(&dir).len(), 1);
        live.commit(&bytes, b"third", 13, |_, _| Ok(None)).unwrap();
        assert_eq!(
            fs::read(dir.join("Data").join(image(latest, "12"))).unwrap(),
            b"next"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cards_and_recordings_discover_sparse_ids_without_aliases() {
        let root = std::env::temp_dir().join(format!(
            "lich-sparse-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let dir = root.join("Data/SessionSaves");
        fs::create_dir_all(&dir).unwrap();
        let mut row = record();
        row["image_id"] = json!("112");
        row["timeline"] = json!({"version":1, "digest":"00".repeat(32),"ticks":144});
        let bytes = serde_json::to_vec(&row).unwrap();
        for file in [
            "slot0.json",
            "slot01.json",
            "slot-3.json",
            "slot6.json.tmp",
            "slot36.json",
            "slot8.lct",
            "slot500001.json",
            "slot2147483648.json",
            "slot+2.json",
        ] {
            fs::write(dir.join(file), &bytes).unwrap();
        }
        fs::create_dir(dir.join("slot31.json")).unwrap();
        let mut ids = manual_slots(&root);
        ids.sort_unstable();
        assert_eq!(ids, [36, 500001]);
        let mut replays = recordings(&root).map(|entry| entry.0).collect::<Vec<_>>();
        replays.sort_unstable();
        assert_eq!(replays, [0, 36, 500001]);
        let card = Card::new(&root, 500001).unwrap();
        assert!(card.occupied().unwrap());
        let preview: J = serde_json::from_str(&card.field("summary").unwrap()).unwrap();
        assert_eq!(preview["image"], "Textures/SessionSaves/slot500001-112.jpg");
        assert_eq!(preview["map"], card.field("map").unwrap());
        assert!(preview.get("world").is_none());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn manifest_exchange_and_stale_selection() {
        let dir = std::env::temp_dir().join(format!(
            "lich-card-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let card = Card::new(&dir, 3).unwrap();
        let bytes = serde_json::to_vec(&record()).unwrap();
        const PREFIX: &[u8] = b"confirmed prefix";
        card.commit(&bytes, b"picture", 48, |path, level| {
            assert_eq!(level, "Data/Levels/a.xml");
            write_new(path, PREFIX)?;
            Ok(Some((726, [11; 32])))
        })
        .unwrap();
        let tape = card.tape(&image(3, "48"));
        assert_eq!(
            recordings(&dir).collect::<Vec<_>>(),
            vec![(3, tape.clone(), [11; 32], 726)]
        );
        let retry = card.commit(&bytes, b"discarded", 48, |_, _| {
            Err(io::ErrorKind::WouldBlock.into())
        });
        assert_eq!(retry.unwrap_err().kind(), io::ErrorKind::WouldBlock);
        assert!(!card.data.join(image(3, "49")).exists());
        assert_eq!(fs::read(&tape).unwrap(), PREFIX);
        let (first, path) = card.read().unwrap();
        assert_eq!(path, image(3, "48"));
        assert_eq!(card.delete("Textures/SessionSaves/slot3-2.jpg"), 0);
        // Force a failed replacement after the new thumbnail was written.
        let temp = card.manifest.with_extension("json.49.tmp");
        fs::write(&temp, b"another writer").unwrap();
        let failure = card.commit(&bytes, b"unused", 48, |path, _| {
            write_new(path, b"unpublished")?;
            Ok(Some((740, [2; 32])))
        });
        assert!(failure.is_err());
        assert!(!card.tape(&image(3, "49")).exists());
        assert_eq!(fs::read(&tape).unwrap(), PREFIX);
        assert_eq!(card.read().unwrap().0, first);
        assert_eq!(fs::read(&temp).unwrap(), b"another writer");
        assert!(!card.data.join(image(3, "49")).exists());
        fs::remove_file(temp).unwrap();
        card.commit(&bytes, b"new", 48, |_, _| Ok(None)).unwrap();
        assert_eq!(card.delete(&path), 0);
        assert!(!card.data.join(path).exists());
        assert!(!tape.exists());
        assert_eq!(recordings(&dir).count(), 0);
        assert_eq!(card.delete(&image(3, "49")), 1);
        assert!(card.read().is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn custom_map_paths_stay_in_level_directories() {
        assert!(valid_map(b"Data/Custom/team/pack/Levels/Old Fort.xml"));
        for path in [
            "Data/Custom/pack/Items/weapon.xml",
            "Data/Custom/pack/Levels/../../settings.xml",
            "Data/Custom/pack/Levels/./level.xml",
            "Data/Custom/pack/Levels//level.xml",
            "Data/Custom/pack/Levels/other#setting.xml",
            "Data/Custom/pack/Levels/bad\nkey.xml",
            "Data/Other/pack/Levels/level.xml",
        ] {
            assert!(!valid_map(path.as_bytes()), "{path}");
        }
    }

    #[test]
    fn header_constrains_paths_versions_and_layout() {
        let mut value = record();
        value["image_id"] = json!("1");
        assert_eq!(
            validate_header(value.to_string().as_bytes()).as_deref(),
            Some("1")
        );
        for (key, n) in [
            ("map", json!("Data/Levels/../test.xml")),
            ("map", json!("Data/Levels/x\0y.xml")),
            ("image_id", json!("../../x")),
            ("layout", json!(4)),
            ("version", json!(1)),
            ("lobby", json!(1)),
            ("local_only", J::Null),
        ] {
            let mut bad = value.clone();
            bad[key] = n;
            assert!(
                validate_header(bad.to_string().as_bytes()).is_none(),
                "{bad}"
            );
        }
    }

    #[test]
    fn autosave_manual_slots_and_route() {
        assert!(Card::new(Path::new("root"), -1).is_none());
        assert!(Card::new(Path::new("root"), i32::MAX).is_some());
        use crate::timeline::Access;
        for access in [Access::Live, Access::Branch, Access::Host] {
            assert!(writable(false, false, false, false, true, access));
            assert!(!writable(false, false, true, false, true, access));
            assert!(!writable(false, true, false, false, true, access));
            assert!(!writable(false, false, false, true, true, access));
            assert!(!writable(true, false, false, false, true, access));
            assert!(!writable(false, false, false, false, false, access));
        }
        for access in [Access::Guest, Access::Playback] {
            assert!(!writable(false, false, false, false, true, access));
        }
        assert_eq!(route(true, true, false, false, false), -1);
        assert_eq!(route(true, false, true, false, false), -1);
        assert_eq!(route(true, false, false, true, false), 1);
        assert_eq!(route(false, true, false, false, false), 3);
        assert_eq!(route(false, false, false, false, true), 2);
        let sel = Selection {
            mode: b"a",
            campaign: b"b",
            map: b"a",
            build: true,
            layout: 1,
        };
        assert_eq!(matching_slot(5, sel, sel), 5);
        assert_eq!(matching_slot(5, sel, Selection { map: b"b", ..sel }), -1);
        assert_eq!(matching_slot(70_001, sel, sel), 70_001);
        assert_eq!(matching_slot(-1, sel, sel), -1);
    }

    #[test]
    fn legacy_defaults_drop_unneeded_mods_and_keep_actual_dependencies() {
        let mut save = json!({"version":1,"mode":"team_deathmatch","image_id":"81",
            "rules":{"challenge":{"pressure":0,"modes":{"team_deathmatch":{"challenge_ai":2,"progression":0}}},
            "match":{"difficulty_scaling":"0"}},"progression":{"open":false,"loop":false,"final":false}});
        let mut used = save.clone();
        let providers = LegacyMods {
            challenge_valid: true,
            ledger_valid: true,
            ..LegacyMods::default()
        };
        migrate_legacy(&mut save, providers);
        migrate(&mut save);
        assert_eq!(save["version"], 2);
        assert_eq!(save["mode"], "deathmatch");
        assert_eq!(save["rules"]["force_teams"], true);
        assert_eq!(
            save["rules"]["mode_settings"]["deathmatch"],
            json!({"og-online-deathmatch.ffa":0})
        );
        assert_eq!(save["session_mods"], json!({}));
        used["progression"]["open"] = json!(true);
        used["rules"]["challenge"]["pressure"] = json!(0.25);
        migrate_legacy(&mut used, providers);
        migrate(&mut used);
        assert_eq!(used["session_mods"]["og-online-scaling"]["version"], "1");
        assert_eq!(
            used["session_mods"]["og-online-progression"]["runtime"]["profile_run"],
            "save-81"
        );
    }

    #[test]
    fn arena_combat_split_is_idempotent() {
        let mut save = json!({"image_id":"5","mode":"deathmatch","rules":{"mode_settings":{
            "com-wolfire-arena":{"progression":1,"progression_combat":1,"progression_shared":1}}},
            "session_mods":{"og-online-progression":{"version":"1","runtime":{}}}});
        migrate(&mut save);
        let choices = &save["rules"]["mode_settings"];
        assert_eq!(choices["deathmatch"]["og-online-deathmatch.ffa"], 1);
        let arena = &choices["com-wolfire-arena"];
        assert_eq!(arena["progression_gain_kill"], 0);
        assert_eq!(arena["progression_gain_damage"], 1);
        assert_eq!(arena["progression_shared"], 1);
        assert_eq!(
            save["session_mods"]["og-online-progression"]["version"],
            "12"
        );
        let prior = save.clone();
        migrate(&mut save);
        assert_eq!(prior, save);
        assert_eq!(phase(5), 3);
        assert_eq!(phase(6), 6);
    }

    #[test]
    fn continuous_saves_keep_their_rules_when_the_mode_splits() {
        let mut save = json!({"version":2,"image_id":"3","mode":"survival",
            "rules":{"mode_settings":{"survival":{"@variant":"Wolfire Survivors",
                "og-online-survival.continuous":1,"og-online-survival.arrival_delay":3}}},
            "session_mods":{"og-online-survival":{"version":"2"}}});
        migrate(&mut save);
        assert_eq!(save["mode"], "wolfire_survivors");
        assert_eq!(
            save["rules"]["mode_settings"],
            json!({"wolfire_survivors":{
            "@variant":"Standard","og-online-survival.arrival_delay":3}})
        );
        let prior = save.clone();
        migrate(&mut save);
        assert_eq!(save, prior);
    }

    #[test]
    fn legacy_save_retains_player_choices_and_leaves_wave_batteries_enabled() {
        let mut save = json!({"version":2, "image_id":"old", "mode":"survival",
            "rules":{"mode_settings":{"survival":{"progression":1,
                "progression_shared":0, "progression_free_buffs":1}}},
            "session_mods":{"og-online-progression":{"version":"11","runtime":{}},
                "og-online-survival":{"version":"1"}}});
        migrate(&mut save);
        let rules = &save["rules"]["mode_settings"]["survival"];
        assert_eq!(rules["progression_levels"], 1);
        assert_eq!(rules["progression_shared_choices"], 0);
        assert!(rules.get("progression_free_buffs").is_none());
        assert!(rules.get("og-online-survival.continuous").is_none());
        assert_eq!(save["session_mods"]["og-online-survival"]["version"], "2");
        let once = save.clone();
        migrate(&mut save);
        assert_eq!(save, once);
    }

    #[test]
    fn arena_fighters_and_actor_bounds() {
        let mut a = json!({"version":1,"round":1,"phase":3,"max_points":5,"match_size":1,"weapons":false,"ffa":false,
            "battle":"","intro":"","challenge_match":"","challenge_round":"","challenge_serial":0,
            "spots":[{"pos":[0,0,0],"weapon":"","team":0}],"items":[],"weights":[1],
            "fighters":[{"key":"seat1","points":0,"team":1,"spot":0,"winner":false}]});
        assert!(valid_arena(&a));
        let clone = a["fighters"][0].clone();
        a["fighters"].as_array_mut().unwrap().push(clone);
        assert!(!valid_arena(&a));
        let mut w = json!({"round":0,"actors":{"seat1":{"enabled":true,"ko":0,"pos":[1,2,3],"facing":[0,1,0],
            "spawn_scaling":{"humans":2,"bots":0,"pressure":1.5}}}});
        assert!(valid_world(&w));
        w["actors"]["seat1"]["spawn_scaling"]["humans"] = json!(0);
        assert!(!valid_world(&w));
    }

    #[test]
    fn thumbnail_flips_rows_and_discards_alpha() {
        assert!(thumbnail(&[], usize::MAX, 2).is_none());
        assert!(thumbnail(&[], 0, 0).is_none());
        let out = thumbnail(&[1, 2, 3, 4, 5, 6, 7, 8], 1, 2).unwrap();
        assert_eq!(&out[..3], &[5, 6, 7]);
        assert_eq!(&out[out.len() - 3..], &[1, 2, 3]);
    }
}
