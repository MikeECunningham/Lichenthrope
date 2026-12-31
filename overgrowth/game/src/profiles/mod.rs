// SPDX-License-Identifier: Apache-2.0
//! Host-local profiles, active subprofile selection and mod settings.
//!
//! The game supplies XML attributes, active mod IDs and live catalog
//! rows. Only the redacted seat projection is forwarded to network peers.
#![forbid(unsafe_code)]
use serde_json::{Value as J, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, Read},
    path::{Path, PathBuf},
    sync::{
        LazyLock, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

pub mod appearance;
mod rewards;
mod seats;
pub use rewards::PendingAwards;
use rewards::{Draws, catalog};
use seats::Seat;

const PROGRESSION: &str = "og-online-progression";
const WALLET: &[&str] = &["mods", PROGRESSION, "collection"];
const UPGRADES: &[&str] = &["mods", PROGRESSION, "upgrades"];
const MAX_BYTES: usize = 16 * 1024 * 1024;

fn text(v: &J) -> &str {
    v.as_str().unwrap_or_default()
}
fn flag(v: &J) -> bool {
    v.as_bool().unwrap_or(false)
}
fn num(v: &J) -> u32 {
    v.as_u64().and_then(|x| u32::try_from(x).ok()).unwrap_or(0)
}
fn rows(v: &J) -> &[J] {
    v.as_array().map_or(&[], Vec::as_slice)
}
fn read<'a>(v: &'a J, path: &[&str]) -> &'a J {
    path.iter().fold(v, |v, &k| &v[k])
}
fn field<'a>(mut v: &'a mut J, path: &[&str]) -> &'a mut J {
    for &key in path {
        if !v.is_object() {
            *v = json!({});
        }
        v = &mut v[key];
    }
    v
}
fn entries(v: &J) -> impl Iterator<Item = (&String, &J)> {
    v.as_object().into_iter().flatten()
}
fn success() -> Option<String> {
    Some(String::new())
}
fn new_id() -> String {
    static COUNT: AtomicU64 = AtomicU64::new(1);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{}-{}", stamp, COUNT.fetch_add(1, Ordering::Relaxed))
}

fn archive() -> J {
    json!({"version":1,"profiles":{},"settings":{}})
}
fn migrate(data: &mut J) -> Option<bool> {
    if data["version"] != 1
        || !data["settings"].is_object()
        || data.get("primary").is_some_and(|s| !s.is_string())
    {
        return None;
    }
    let mut changed = false;
    let mut ids = BTreeSet::new();
    for profile in data["profiles"].as_object_mut()?.values_mut() {
        let id = profile["id"].as_str()?;
        if id.is_empty() || !ids.insert(id.to_owned()) {
            return None;
        }
        let owned = &read(profile, UPGRADES)["owned"];
        if owned["ai:4"] == true && owned["ai:insane"] != true {
            field(profile, UPGRADES)["owned"]["ai:insane"] = J::Bool(true);
            changed = true;
        }
        let keys = ["health", "bone_damage", "flesh_damage"];
        let owned = &read(profile, UPGRADES)["owned"];
        if !keys.iter().any(|k| owned.get(*k).is_some()) {
            continue;
        }
        let items = field(profile, UPGRADES)["owned"].as_object_mut()?;
        let [health, bone, flesh] = keys.map(|key| items.remove(key) == Some(J::Bool(true)));
        if health {
            items.insert("bone_health".into(), J::Bool(true));
            items.insert("flesh_health".into(), J::Bool(true));
        }
        if bone || flesh {
            items.insert("damage".into(), J::Bool(true));
        }
        changed = true;
    }
    if data.get("primary").is_none()
        && let Some(oldest) = ids.first()
    {
        data["primary"] = json!(oldest);
        changed = true;
    }
    Some(changed)
}

fn load(path: &Path) -> io::Result<(J, bool)> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((archive(), false)),
        Err(e) => return Err(e),
    };
    let mut bytes = vec![];
    file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut data = serde_json::from_slice(&bytes)?;
    let changed = migrate(&mut data).ok_or(io::ErrorKind::InvalidData)?;
    Ok((data, changed))
}
fn save(path: &Path, value: &J) -> io::Result<()> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    if bytes.len() > MAX_BYTES {
        return Err(io::ErrorKind::InvalidData.into());
    }
    crate::save_io::replace(path, &bytes)
}

fn name_ok(name: &str) -> bool {
    (3..=24).contains(&name.len())
        && !name.starts_with(' ')
        && !name.ends_with(' ')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b' ')
}
fn token(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}
fn count(setting: &J) -> i64 {
    if setting["type"] == "checkbox" {
        2
    } else {
        rows(&setting["options"]).len() as i64
    }
}
fn valid_declaration(a: &J) -> bool {
    let mut keys = BTreeSet::new();
    let mut subs = BTreeSet::new();
    !flag(&a["invalid"])
        && rows(&a["settings"]).iter().all(|s| {
            let id = text(&s["id"]);
            token(id)
                && keys.insert(id)
                && !text(&s["label"]).is_empty()
                && matches!(text(&s["type"]), "checkbox" | "choice")
                && count(s) <= 128
                && s["default"]
                    .as_i64()
                    .is_some_and(|v| (0..count(s)).contains(&v))
        })
        && rows(&a["subs"]).iter().all(|s| {
            let id = text(&s["id"]);
            let toggle = text(&s["toggle"]);
            token(id) && subs.insert(id) && (toggle.is_empty() || keys.contains(toggle))
        })
}
struct Layer<'a> {
    module: &'a str,
    sub: &'a str,
}
impl Layer<'_> {
    fn meta(&self) -> bool {
        self.module == PROGRESSION && self.sub == "collection"
    }
    fn get<'a>(&self, record: &'a J) -> &'a J {
        if self.module.is_empty() {
            &record["base"]
        } else {
            &record["mods"][self.module][self.sub]
        }
    }
    fn set(&self, record: &mut J, key: &str, value: &str) {
        let path = if self.module.is_empty() {
            &["base"][..]
        } else {
            &["mods", self.module, self.sub][..]
        };
        *field(field(record, path), &["selected", key]) = json!(value);
    }
}

struct Store {
    archive: J,
    path: Option<PathBuf>,
    readonly: bool,
    declarations: BTreeMap<i64, J>,
    seats: BTreeMap<u32, Seat>,
    solo: Option<Seat>,
    rejections: BTreeMap<u32, u32>,
    remote: J,
    playback: Option<appearance::Appearance>,
    match_pool: Option<UpgradePool>,
    suspended: Option<Bindings>,
    revision: u32,
    serial: u32,
    draws: Draws,
}
impl Store {
    fn new() -> Self {
        Self {
            archive: archive(),
            path: None,
            readonly: false,
            declarations: BTreeMap::new(),
            seats: BTreeMap::new(),
            solo: None,
            rejections: BTreeMap::new(),
            remote: J::Null,
            playback: None,
            match_pool: None,
            suspended: None,
            revision: 1,
            serial: 0,
            draws: Draws::new(),
        }
    }
    fn bump(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
    fn ensure(&mut self, file: &str) {
        if file.is_empty() || self.path.is_some() {
            return;
        }
        let path = PathBuf::from(file);
        self.path = Some(path.clone());
        match load(&path) {
            Ok((value, migrated)) => {
                self.archive = value;
                if migrated {
                    self.commit(self.archive.clone());
                }
            }
            Err(e) => {
                self.readonly = true;
                eprintln!(
                    "Profile archive {} is unreadable and will be left untouched ({e})",
                    path.display()
                );
            }
        }
    }
    fn commit(&mut self, next: J) -> bool {
        if crate::timeline::access().isolated() {
            return false;
        }
        if self.readonly {
            return false;
        }
        let Some(path) = self.path.as_ref() else {
            return false;
        };
        if let Err(e) = save(path, &next) {
            eprintln!("Failed to commit {} ({e})", path.display());
            return false;
        }
        self.archive = next;
        self.bump();
        true
    }
    fn records(&self) -> &J {
        &self.archive["profiles"]
    }
    fn names(&self) -> J {
        J::Array(entries(self.records()).map(|(k, _)| json!(k)).collect())
    }
    fn name(&self, id: &str) -> &str {
        if id.is_empty() {
            return "";
        }
        entries(self.records())
            .find(|(_, r)| r["id"] == id)
            .map_or("", |(k, _)| k)
    }
    fn solo_record(&self) -> Option<(bool, &J)> {
        if let Some(seat) = &self.solo {
            if let Some(profile) = self.records().get(self.name(&seat.profile)) {
                return Some((false, profile));
            }
            return Some((true, &seat.temporary));
        }
        self.records().get(self.primary()).map(|r| (false, r))
    }

    fn primary(&self) -> &str {
        self.name(text(&self.archive["primary"]))
    }
    fn mods<'a, 'b>(&'a self, a: &'b J) -> impl Iterator<Item = (&'b J, &'a J)> {
        rows(&a["mods"])
            .iter()
            .filter_map(|row| Some((row, self.declarations.get(&row["sid"].as_i64()?)?)))
    }
    fn definition(&self, a: &J, id: &str) -> Option<&J> {
        self.mods(a).find(|(m, _)| m["id"] == id).map(|(_, d)| d)
    }
    fn setting(&self, a: &J, id: &str, key: &str) -> Option<&J> {
        rows(&self.definition(a, id)?["settings"])
            .iter()
            .find(|s| s["id"] == key)
    }
    fn value(&self, a: &J, id: &str, key: &str) -> i64 {
        let Some(s) = self.setting(a, id, key) else {
            return 0;
        };
        self.archive["settings"][id][key]
            .as_i64()
            .filter(|v| (0..count(s)).contains(v))
            .unwrap_or_else(|| s["default"].as_i64().unwrap_or_default())
    }
    fn upgrades(&self, a: &J) -> bool {
        self.value(a, PROGRESSION, "upgrade_progression") != 0
    }
    fn layer<'a>(&'a self, a: &'a J) -> Layer<'a> {
        let mut first = None;
        for (m, d) in self.mods(a) {
            let id = text(&m["id"]);
            for sub in rows(&d["subs"]) {
                let key = text(&sub["toggle"]);
                if key.is_empty() || self.value(a, id, key) == 0 {
                    continue;
                }
                let pair = (id, text(&sub["id"]));
                if pair == (PROGRESSION, "collection") {
                    return Layer {
                        module: pair.0,
                        sub: pair.1,
                    };
                }
                first = Some(first.map_or(pair, |old| std::cmp::min(pair, old)));
            }
        }
        let (module, sub) = first.unwrap_or_default();
        Layer { module, sub }
    }
    fn settings(&self, a: &J) -> J {
        let mut mods = vec![];
        for (m, d) in self.mods(a) {
            let mut settings = rows(&d["settings"]).to_vec();
            if settings.is_empty() {
                continue;
            }
            for s in &mut settings {
                s["value"] = json!(self.value(a, text(&m["id"]), text(&s["id"])));
            }
            mods.push(json!({"id":m["id"],"label":m["label"],"settings":settings}));
        }
        json!({"names":self.names(),"primary":self.primary(),"mods":mods,"categories":catalog(a)})
    }
    fn create(&self, a: &J) -> J {
        let mut p = json!({"id":new_id(),"base":{}});
        for (m, d) in self.mods(a) {
            for sub in rows(&d["subs"]) {
                p["mods"][text(&m["id"])][text(&sub["id"])] = json!({});
            }
        }
        p
    }
    fn edit(&mut self, a: &J, name: &str) -> Option<String> {
        let (action, key, value) = (text(&a["action"]), text(&a["key"]), text(&a["value"]));
        if action != "primary" && !name_ok(name) {
            return None;
        }
        let mut next = self.archive.clone();
        match action {
            "primary" => {
                next["primary"] = json!(if name.is_empty() {
                    ""
                } else {
                    self.records()[name]["id"].as_str()?
                });
            }
            "create" if self.records().get(name).is_none() => {
                let p = self.create(a);
                if entries(self.records()).next().is_none() {
                    next["primary"] = p["id"].clone()
                }
                next["profiles"][name] = p;
            }
            _ if self.records().get(name).is_none() => return None,
            "delete" => {
                if next["primary"] == next["profiles"][name]["id"] {
                    next.as_object_mut()?.remove("primary");
                }
                next["profiles"].as_object_mut()?.remove(name)?;
            }
            "rename" if name_ok(value) && self.records().get(value).is_none() => {
                let p = next["profiles"].as_object_mut()?.remove(name)?;
                next["profiles"][value] = p;
            }
            "set" => {
                let layer = self.layer(a);
                let p = &mut next["profiles"][name];
                if !rewards::allowed(&catalog(a), layer.get(p), key, value, layer.meta()) {
                    return None;
                }
                layer.set(p, key, value);
            }
            "roll" | "roll_upgrade" => return self.spend(a, name, None),
            _ => return None,
        }
        self.commit(next).then(String::new)
    }
    fn dispatch(&mut self, op: &str, a: &J) -> Option<String> {
        if matches!(op, "outfit" | "skin")
            && let Some(appearance) = &self.playback
        {
            return appearance.lookup(op, a);
        }
        self.ensure(text(&a["file"]));
        let (name, module, key) = (text(&a["name"]), text(&a["mod"]), text(&a["key"]));
        match op {
            "register" => {
                let sid = a["sid"].as_i64()?;
                self.declarations.remove(&sid);
                self.bump();
                if !valid_declaration(a) {
                    return None;
                }
                self.declarations.insert(sid, a.clone());
            }
            "id" => return Some(new_id()),
            "mods_changed" => self.bump(),
            "primary" => return (!self.primary().is_empty()).then(String::new),
            "use_primary" => {
                if let Some(seat) = &self.solo {
                    // A local controller joined after the private game began.
                    self.seats.insert(num(&a["id"]), seat.clone());
                } else if !self.primary().is_empty() {
                    self.seats.entry(num(&a["id"])).or_default().profile =
                        text(&self.archive["primary"]).into();
                }
            }
            "settings" => return Some(self.settings(a).to_string()),
            "setting" => return Some(self.value(a, module, key).to_string()),
            "set_setting" => {
                if !(0..count(self.setting(a, module, key)?)).contains(&a["value"].as_i64()?) {
                    return None;
                }
                let mut next = self.archive.clone();
                *field(&mut next, &["settings", module, key]) = a["value"].clone();
                return self.commit(next).then(String::new);
            }
            "data" | "set_data" => {
                let d = self.definition(a, module)?;
                if !rows(&d["subs"]).iter().any(|s| s["id"] == key) {
                    return None;
                }
                let path = &["mods", module, key, "data"];
                let record = self.records().get(name)?;
                if op == "data" {
                    return Some(read(record, path).to_string());
                }
                let value = a["value"].as_str()?;
                if value.len() > 65536 {
                    return None;
                }
                let mut next = self.archive.clone();
                *field(&mut next["profiles"][name], path) = serde_json::from_str(value).ok()?;
                return self.commit(next).then(String::new);
            }
            "view" => return Some(self.view(a, name).to_string()),
            "edit" => return self.edit(a, name),
            "award" => self.award(a, crate::timeline::access()),
            "pool" => return Some(self.pool(a).to_string()),
            _ => return self.lobby(op, a),
        }
        success()
    }
}

/// A screening temporarily installs the recorded party, even when its
/// player IDs happen to match those of the live lobby.
#[derive(Default)]
struct Bindings {
    seats: BTreeMap<u32, Seat>,
    solo: Option<Seat>,
    rejections: BTreeMap<u32, u32>,
    remote: J,
}

pub struct SavedSeats(());
impl Store {
    fn swap_bindings(&mut self) {
        if let Some(other) = self.suspended.as_mut() {
            std::mem::swap(&mut self.seats, &mut other.seats);
            std::mem::swap(&mut self.solo, &mut other.solo);
            std::mem::swap(&mut self.rejections, &mut other.rejections);
            std::mem::swap(&mut self.remote, &mut other.remote);
        }
    }
}
pub(crate) fn swap_bindings() {
    PROFILES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .swap_bindings();
}
pub fn suspend_seats() -> Result<SavedSeats, String> {
    let mut store = PROFILES.lock().unwrap_or_else(|e| e.into_inner());
    if store.suspended.is_some() {
        return Err("The lobby is already in use.".into());
    }
    store.suspended = Some(Bindings::default());
    store.swap_bindings();
    Ok(SavedSeats(()))
}
impl SavedSeats {
    pub fn restore(self) {
        drop(self);
    }
}
impl Drop for SavedSeats {
    fn drop(&mut self) {
        let mut store = PROFILES.lock().unwrap_or_else(|e| e.into_inner());
        store.swap_bindings();
        store.suspended = None;
        store.match_pool = None;
        store.bump();
    }
}

/// Installed upgrade IDs available to the party for this map. A player's
/// profile name, token balance and private progression are never exported.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpgradePool {
    enabled: bool,
    pool: BTreeSet<String>,
}
impl UpgradePool {
    pub fn valid(&self) -> bool {
        (self.enabled || self.pool.is_empty())
            && self.pool.len() <= 4096
            && self
                .pool
                .iter()
                .all(|id| !id.is_empty() && id.len() <= 192 && !id.chars().any(char::is_control))
    }
}
pub fn use_pool(pool: Option<&UpgradePool>) {
    PROFILES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .match_pool = pool.cloned();
}

static PROFILES: LazyLock<Mutex<Store>> = LazyLock::new(|| Mutex::new(Store::new()));
// Only the current machine keeps the profile binding. A recording captures
// the redacted selection, and a controller joining late recovers the seat.
pub(crate) fn remember_solo(id: u32) {
    let mut store = PROFILES.lock().unwrap_or_else(|e| e.into_inner());
    store.solo = store.seats.get(&id).cloned();
}

pub(crate) fn forget_solo() {
    PROFILES.lock().unwrap_or_else(|e| e.into_inner()).solo = None;
}

pub(crate) fn tracks_unlocks(args: &J) -> bool {
    let mut store = PROFILES.lock().unwrap_or_else(|e| e.into_inner());
    store.ensure(text(&args["file"]));
    !store.primary().is_empty()
        && ["meta_progression", "upgrade_progression"]
            .iter()
            .any(|key| store.value(args, PROGRESSION, key) != 0)
}

/// Native game callers already have structured data. The archive and
/// private seat bindings stay in this module, even during a host transfer.
pub(crate) fn pool(args: &J) -> J {
    let mut store = PROFILES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(pool) = &store.match_pool {
        return json!(pool);
    }
    store.ensure(text(&args["file"]));
    store.pool(args)
}
pub(crate) fn sync(args: &J) -> J {
    let mut store = PROFILES.lock().unwrap_or_else(|e| e.into_inner());
    store.ensure(text(&args["file"]));
    store.sync(args)
}
pub(crate) fn bindings() -> J {
    PROFILES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .bindings()
}
pub(crate) fn receive(state: J) {
    PROFILES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .receive(state);
}
pub(crate) fn publish(args: &J) -> crate::json::jsoncpp::Value {
    let mut store = PROFILES.lock().unwrap_or_else(|e| e.into_inner());
    store.ensure(text(&args["file"]));
    let next = store.public(args);
    store.receive(next);
    crate::json::jsoncpp::Value::from_serde(&store.remote)
}

pub(crate) fn revision() -> u32 {
    PROFILES.lock().unwrap_or_else(|e| e.into_inner()).revision
}

pub(crate) fn dispatch(command: &str, args: &J) -> Option<String> {
    PROFILES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .dispatch(command, args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    struct Files(PathBuf);
    impl Files {
        fn unique() -> Self {
            Self(std::env::temp_dir().join(format!("lichenthrope-profile-test-{}", new_id())))
        }
        fn path(&self) -> PathBuf {
            self.0.join("Data/player_profiles.json")
        }
        fn store(&self) -> Store {
            let mut store = Store::new();
            store.ensure(self.path().to_str().unwrap());
            register(&mut store);
            store
        }
    }
    impl Drop for Files {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn declaration() -> J {
        json!({"sid":7,"settings":[
            {"id":"meta_progression","type":"checkbox","label":"Cosmetics","default":0},
            {"id":"upgrade_progression","type":"checkbox","label":"Unlocks","default":1}],
            "subs":[{"id":"collection","toggle":"meta_progression"},{"id":"upgrades","toggle":""}]})
    }
    fn register(store: &mut Store) {
        store.dispatch("register", &declaration()).unwrap();
    }
    fn args(mut request: J) -> J {
        request["mods"] = json!([{"sid":7,"id":PROGRESSION,"label":"Progression"}]);
        request["mod"] = json!(PROGRESSION);
        request
    }
    fn make(store: &mut Store, name: &str) {
        store
            .dispatch("edit", &args(json!({"action":"create","name":name})))
            .unwrap();
    }
    fn enable(store: &mut Store, enabled: i32) {
        store
            .dispatch(
                "set_setting",
                &args(json!({"key":"meta_progression","value":enabled})),
            )
            .unwrap();
    }
    fn read_json(store: &mut Store, op: &str, a: J) -> J {
        serde_json::from_str(&store.dispatch(op, &args(a)).unwrap()).unwrap()
    }
    #[test]
    fn legacy_records_split_health_combine_damage_and_retain_mod_data() {
        let files = Files::unique();
        let mut data = archive();
        data["profiles"]["Rabbit"] = json!({"id":"010","base":{}});
        let original = json!({"opaque":[4,5],"secret":"Keep this value"});
        data["profiles"]["Rabbit"]["mods"]["other"] = original.clone();
        data["profiles"]["Mouse"] = json!({"id":"020","base":{}});
        let upgrades = field(&mut data["profiles"]["Rabbit"], UPGRADES);
        upgrades["owned"] = json!({"health":true,"bone_damage":false,"flesh_damage":true});
        save(&files.path(), &data).unwrap();
        let store = files.store();
        assert_eq!(store.primary(), "Rabbit");
        let p = &store.records()["Rabbit"];
        assert_eq!(
            read(p, UPGRADES)["owned"],
            json!({"bone_health":true,"flesh_health":true,"damage":true})
        );
        assert_eq!(p["mods"]["other"], original);
        assert_eq!(load(&files.path()).unwrap(), (store.archive, false));
    }
    #[test]
    fn damaged_archive_never_gets_replaced() {
        let files = Files::unique();
        fs::create_dir_all(files.path().parent().unwrap()).unwrap();
        fs::write(files.path(), "{broken").unwrap();
        let mut store = files.store();
        assert!(store.readonly);
        assert!(store.edit(&json!({"action":"create"}), "Ally").is_none());
        assert_eq!(fs::read_to_string(files.path()).unwrap(), "{broken");
        assert_eq!(store.archive, archive());
    }
    #[test]
    fn profile_rename_preserves_identity_and_subprofiles_through_restart() {
        let files = Files::unique();
        let mut store = files.store();
        make(&mut store, "Fox");
        make(&mut store, "Hare");
        let id = store.archive["primary"].clone();
        assert_eq!(store.primary(), "Fox");
        let payload = args(json!({"name":"Fox","key":"collection","value":"{\"payload\":99}"}));
        store.dispatch("set_data", &payload).unwrap();
        store
            .dispatch(
                "edit",
                &args(json!({"action":"rename","name":"Fox","value":"Swift"})),
            )
            .unwrap();
        let mut store = files.store();
        assert_eq!(store.archive["primary"], id);
        assert_eq!(store.primary(), "Swift");
        let data = read_json(
            &mut store,
            "data",
            json!({"name":"Swift","key":"collection"}),
        );
        assert_eq!(data, json!({"payload":99}));
        assert!(
            store
                .dispatch(
                    "data",
                    &json!({"name":"Swift","key":"collection","mod":PROGRESSION})
                )
                .is_none()
        );
        store
            .dispatch("edit", &json!({"action":"delete","name":"Swift"}))
            .unwrap();
        assert!(store.records().get("Swift").is_none());
    }
    #[test]
    fn mod_layers_have_distinct_appearance_and_unlock_rules() {
        let files = Files::unique();
        let mut store = files.store();
        make(&mut store, "Hare");
        let set = args(json!({"name":"Hare","action":"set","key":"outfit.rabbit","value":"guard"}));
        let outfit = args(json!({"solo":true,"key":"rabbit"}));
        store.dispatch("edit", &set).unwrap();
        assert_eq!(
            store.dispatch("outfit", &outfit).unwrap(),
            "Data/Characters/guard.xml"
        );
        enable(&mut store, 1);
        assert!(store.dispatch("edit", &set).is_none());
        assert_eq!(
            store.dispatch("outfit", &outfit).unwrap(),
            "Data/Characters/turner.xml"
        );
        enable(&mut store, 0);
        assert_eq!(
            store.dispatch("outfit", &outfit).unwrap(),
            "Data/Characters/guard.xml"
        );
        assert!(
            store
                .dispatch(
                    "set_setting",
                    &args(json!({"key":"meta_progression","value":2}))
                )
                .is_none()
        );
    }
    #[test]
    fn invalid_mod_metadata_cannot_keep_a_previous_declaration_alive() {
        let mut store = Store::new();
        register(&mut store);
        let mut bad = declaration();
        bad["settings"][1]["id"] = json!("meta_progression");
        assert!(store.dispatch("register", &bad).is_none());
        assert!(!store.declarations.contains_key(&7));
        bad = declaration();
        bad["subs"][0]["toggle"] = json!("missing");
        assert!(!valid_declaration(&bad));
        bad = declaration();
        bad["settings"][0]["default"] = json!(-1);
        assert!(!valid_declaration(&bad));
    }
    #[test]
    fn public_state_hides_private_mod_data_and_personal_wallet() {
        let files = Files::unique();
        let mut store = files.store();
        make(&mut store, "Hare");
        store
            .dispatch(
                "set_data",
                &args(json!({"name":"Hare","key":"collection","value":"\"private\""})),
            )
            .unwrap();
        let names = read_json(
            &mut store,
            "sync",
            json!({"players":[{"id":255,"host":true},{"id":3},{"id":4},{"id":5,"bot":true}]}),
        );
        assert_eq!(names["255"], "Hare");
        assert_ne!(names["3"], names["4"]);
        assert!(names.get("5").is_none());
        let state = read_json(
            &mut store,
            "public",
            json!({"waiting":false,"occupied":[255,3]}),
        );
        assert!(!state.to_string().contains("private"));
        assert!(state["players"]["255"].get("tokens").is_none());
        assert!(state["players"]["255"].get("unlocked").is_none());
        assert!(state["players"].get("4").is_none());
        assert_eq!(state["players"]["3"]["guest"], true);
        let bindings = read_json(&mut store, "bindings", json!({}));
        assert_eq!(bindings, json!({"255":store.archive["primary"]}));
        let rev = store.revision;
        store.dispatch("receive", &json!({"state":state})).unwrap();
        assert_eq!(store.revision, rev);
    }
    #[test]
    fn assignment_respects_occupied_seats_but_allows_disconnected_reservations() {
        let files = Files::unique();
        let mut store = files.store();
        make(&mut store, "Hare");
        let profile = store.archive["primary"].clone();
        store
            .dispatch(
                "load",
                &json!({"slots":[{"kind":"player","id":5,"profile":profile}]}),
            )
            .unwrap();
        let mut change =
            args(json!({"id":4,"action":"select","value":"Hare","occupied":[4,5],"waiting":true}));
        assert!(store.dispatch("change", &change).is_none());
        change["occupied"] = json!([4]);
        store.dispatch("change", &change).unwrap();
        assert_eq!(
            read_json(&mut store, "bindings", json!({})),
            json!({"4":profile})
        );
        store.dispatch("swap", &json!({"id":4,"other":5})).unwrap();
        assert_eq!(
            read_json(&mut store, "bindings", json!({})),
            json!({"5":profile})
        );
    }
    #[test]
    fn corrections_discard_profile_rewards_and_confirmed_awards_follow_profile_ids() {
        let files = Files::unique();
        let mut store = files.store();
        make(&mut store, "Hare");
        let mut a = args(json!({
            "players":[{"id":255,"host":true,"connected":true,"object":4},
                       {"id":7,"connected":true,"object":9}],
            "run":"rollback-test","kind":2,"completion":1
        }));
        store.dispatch("sync", &a).unwrap();
        use crate::timeline::Access;
        for mode in [Access::Guest, Access::Branch, Access::Playback] {
            PendingAwards::begin();
            store.award(&a, mode);
            PendingAwards::take().apply(&mut store);
        }
        // A command host outside its tick buffer must not write immediately.
        store.award(&a, Access::Host);
        PendingAwards::begin();
        store.award(&a, Access::Host);
        // A late command rolls the predicted win back.
        drop(PendingAwards::take());
        assert!(read(&store.records()["Hare"], WALLET)["clears"].is_null());
        assert!(store.seats[&7].temporary.is_null());
        assert!(read(&files.store().records()["Hare"], WALLET)["clears"].is_null());
        a["winners"] = json!([4]);
        PendingAwards::begin();
        store.award(&a, Access::Host);
        let result = PendingAwards::take();
        store
            .dispatch("swap", &json!({"id":255,"other":7}))
            .unwrap();
        result.apply(&mut store);
        let restored = files.store();
        let wallet = read(&restored.records()["Hare"], WALLET);
        assert_eq!(wallet["clear_counts"]["survival_batteries"], 1);
        assert_eq!(wallet["clears"]["rollback-test"], 1);
    }

    #[test]
    fn team_rewards_filter_winners_and_ignore_replayed_or_earlier_completions() {
        let files = Files::unique();
        let mut store = files.store();
        make(&mut store, "Hare");
        let mut a = args(
            json!({"players":[{"id":255,"host":true,"connected":true,"object":4},{"id":7,"connected":true,"object":9}],
            "run":"game-a","winners":[4],"kind":2}),
        );
        store.dispatch("sync", &a).unwrap();
        for completion in 1..=10 {
            a["completion"] = json!(completion);
            store.dispatch("award", &a).unwrap();
            store.dispatch("award", &a).unwrap();
        }
        a["completion"] = json!(1);
        store.dispatch("award", &a).unwrap();
        let wallet = read(&store.records()["Hare"], WALLET);
        assert_eq!(wallet["tokens"], 1);
        assert_eq!(wallet["clear_counts"]["survival_batteries"], 10);
        assert!(store.seats[&7].temporary.is_null());
        let mut restored = files.store();
        let view = read_json(&mut restored, "view", json!({"name":"Hare"}));
        assert_eq!(view["tokens"], 1);
    }
}
