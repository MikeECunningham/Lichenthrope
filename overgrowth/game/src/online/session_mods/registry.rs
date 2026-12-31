// SPDX-License-Identifier: Apache-2.0
//! SessionMods snapshot, transfer and delta contracts from Online/session_mods.cpp.
//! Provider order follows the mod loader. Received sections apply in bytewise key
//! order like JsonCpp, regardless of the host's enumeration order.
use crate::json::jsoncpp::{Value, reader, writer};
pub(crate) mod modifiers;
mod wallets;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};
pub(super) use wallets::Action;
pub(crate) use wallets::valid_key as valid_wallet_key;

pub(super) const NETWORK: i32 = 0;
pub(super) const SAVE: i32 = 1;
pub(super) const HANDOFF: i32 = 2;
const MAX_BYTES: usize = 64 * 1024;
const MAX_TOTAL: usize = 256 * 1024;
const EMPTY: &[u8] = b"{}\n";
const PROGRESSION: &str = "og-online-progression";

/// Quotas refer to the compact encoding, including FastWriter's newline.
/// Empty objects cost nothing, even for a provider created by a restore.
fn cost(b: &[u8]) -> usize {
    if b == EMPTY { 0 } else { b.len() }
}

#[derive(Clone, Default)]
struct Scripts(BTreeMap<String, Vec<u8>>, BTreeMap<u32, modifiers::Ranks>);
static STORE: Mutex<Scripts> = Mutex::new(Scripts(BTreeMap::new(), BTreeMap::new()));

fn owner(key: &str) -> &str {
    key.strip_prefix(wallets::PREFIX)
        .or_else(|| key.strip_prefix(modifiers::PREFIX))
        .unwrap_or(key)
}
fn scripts() -> MutexGuard<'static, Scripts> {
    STORE.lock().unwrap_or_else(|e| e.into_inner())
}

fn parse(bytes: &[u8]) -> Option<Value> {
    let mut doc = Value::default();
    reader::decode(bytes, &mut doc, false).ok()?;
    doc.is_object().then_some(doc)
}
fn valid(bytes: &[u8]) -> bool {
    bytes.len() <= MAX_BYTES && bytes.starts_with(b"{") && bytes.ends_with(b"}\n")
}

#[derive(Debug, PartialEq, Eq)]
enum Change {
    Rejected,
    Unchanged,
    Published,
}

impl Scripts {
    fn get(&self, id: &str) -> &[u8] {
        self.0.get(id).map_or(EMPTY, Vec::as_slice)
    }
    fn retained(&self, id: &str) -> usize {
        self.0
            .iter()
            .filter(|(key, _)| owner(key) != id)
            .map(|(_, data)| cost(data))
            .sum()
    }
    fn write(&mut self, id: &str, data: Vec<u8>) -> Change {
        let provider = owner(id);
        let size = cost(&data)
            + self
                .0
                .iter()
                .filter(|(k, _)| k.as_str() != id && owner(k) == provider)
                .map(|(_, b)| cost(b))
                .sum::<usize>();
        if !valid(&data) || size > MAX_BYTES || self.retained(provider) + size > MAX_TOTAL {
            return Change::Rejected;
        }
        if self.0.get(id) == Some(&data) {
            return Change::Unchanged;
        }
        if id != provider && data == EMPTY {
            self.0.remove(id);
        } else {
            self.0.insert(id.to_owned(), data);
        }
        if id.starts_with(modifiers::PREFIX) {
            self.refresh_modifiers();
        }
        Change::Published
    }
}

pub(super) fn clear() {
    *scripts() = Scripts::default();
}

/// The archive visitor must see the exact compact bytes at this tick. Replacement
/// is all or nothing and never invokes gameplay hooks or sends a network update.
pub fn checkpoint(
    loading: bool,
    visit: impl FnOnce(&mut BTreeMap<String, Vec<u8>>) -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    if !loading {
        return visit(&mut scripts().0);
    }
    let mut data = BTreeMap::new();
    visit(&mut data)?;
    if data.values().any(|b| !valid(b)) || data.values().map(|b| cost(b)).sum::<usize>() > MAX_TOTAL
    {
        return Err("invalid checkpoint mod payload");
    }
    let mut sizes = BTreeMap::new();
    for (id, encoded) in &data {
        let provider = owner(id);
        let bytes = sizes.entry(provider).or_insert(0usize);
        *bytes += cost(encoded);
        if provider.is_empty() || provider.contains('\0') || *bytes > MAX_BYTES {
            return Err("invalid checkpoint provider");
        }
        if id.starts_with(wallets::PREFIX)
            && !parse(encoded).is_some_and(|v| wallets::valid_book(&v))
        {
            return Err("invalid checkpoint wallets");
        }
        if id.starts_with(modifiers::PREFIX)
            && !parse(encoded).is_some_and(|v| modifiers::valid_rows(&v))
        {
            return Err("invalid checkpoint modifiers");
        }
    }
    let mut state = scripts();
    state.0 = data;
    state.refresh_modifiers();
    Ok(())
}

/// Missing and empty providers both return "{}" to scripts.
pub fn visit_publications(mut field: impl FnMut(&[u8])) {
    for (id, data) in &scripts().0 {
        if data != EMPTY {
            field(id.as_bytes());
            field(data);
        }
    }
}

pub(crate) struct Provider {
    pub id: String,
    pub feature: String,
    pub network: String,
    pub save: String,
    // Adapter compatibility versions participate in negotiation even when the
    // mod does not explicitly opt into script publication and delta sending.
    pub sends: bool,
    pub script: bool,
}

impl Provider {
    fn version(&self, scope: i32) -> Option<&str> {
        let value = match scope {
            NETWORK => &self.network,
            SAVE => &self.save,
            HANDOFF if self.network.is_empty() => &self.save,
            _ => return None,
        };
        (!value.is_empty()).then_some(value.as_str())
    }
    fn enabled(&self, scope: i32, survival: bool, ctf: bool) -> bool {
        scope != SAVE
            || match self.feature.as_str() {
                "survival" => survival,
                "ctf" => ctf,
                _ => true,
            }
    }
    fn runtime(&self) -> Option<Runtime> {
        match self.feature.as_str() {
            "progression" => Some(Runtime::Progression),
            "scaling" => Some(Runtime::Scaling),
            _ => None,
        }
    }

    fn section(&self, version: &str, network: bool, engine: &mut impl Engine) -> Value {
        // Release this lock before calling hooks. They may publish recursively.
        let (data, wallets, modifiers) = {
            let state = scripts();
            (
                state.get(&self.id).to_owned(),
                state.0.get(&wallets::key(&self.id)).cloned(),
                state.0.get(&modifiers::key(&self.id)).cloned(),
            )
        };
        let mut section = Value::object();
        *section.member(b"version") = Value::string(version.as_bytes());
        *section.member(b"data") = parse(&data).unwrap_or_default();
        if let Some(book) = wallets {
            *section.member(b"wallets") = parse(&book).unwrap_or_default();
        }
        if let Some(rows) = modifiers {
            *section.member(b"modifiers") = parse(&rows).unwrap_or_default();
        }
        if let Some(runtime) = self.runtime() {
            *section.member(b"runtime") = engine.snapshot(runtime, network);
        }
        section
    }
    fn publish(&self, engine: &mut impl Engine) {
        if self.sends
            && let Some(version) = self.version(NETWORK)
        {
            let mut message = Value::object();
            *message.member(b"action") = Value::string(b"mod_state");
            *message.member(b"session_mods").member(self.id.as_bytes()) =
                self.section(version, true, engine);
            engine.send(&writer::encode(&message, false));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Runtime {
    Progression,
    Scaling,
}

pub(super) trait Engine {
    fn snapshot(&mut self, feature: Runtime, network: bool) -> Value;
    fn apply(&mut self, feature: Runtime, section: &Value, validate: bool) -> bool;
    fn reset(&mut self, feature: Runtime);
    fn resume(&mut self, run: &str);
    fn send(&mut self, bytes: &[u8]);
}

pub(crate) struct Registry(pub Vec<Provider>);
impl Registry {
    fn find(&self, id: &[u8]) -> Option<&Provider> {
        self.0.iter().find(|p| p.id.as_bytes() == id)
    }
    pub(super) fn get(&self, id: &[u8]) -> Vec<u8> {
        let Some(p) = self.find(id).filter(|p| p.script) else {
            return vec![];
        };
        let state = scripts();
        let bytes = state.get(&p.id);
        bytes.strip_suffix(b"\n").unwrap_or(bytes).to_vec()
    }
    pub(super) fn set(
        &self,
        id: &[u8],
        json: &[u8],
        hosting: bool,
        local: bool,
        engine: &mut impl Engine,
    ) -> bool {
        if (!hosting && !local) || json.len() > MAX_BYTES {
            return false;
        }
        let Some(p) = self.find(id).filter(|p| p.script) else {
            return false;
        };
        let Some(doc) = parse(json) else { return false };
        let change = scripts().write(&p.id, writer::encode(&doc, false));
        if change == Change::Published && hosting {
            p.publish(engine);
        }
        change != Change::Rejected
    }
    pub(super) fn publish(&self, feature: &[u8], engine: &mut impl Engine) {
        for p in &self.0 {
            if p.feature.as_bytes() == feature {
                p.publish(engine);
            }
        }
    }
    pub(super) fn snapshot(
        &self,
        scope: i32,
        survival: bool,
        ctf: bool,
        engine: &mut impl Engine,
    ) -> Value {
        let mut sections = Value::object();
        for p in &self.0 {
            if let Some(version) = p.version(scope)
                && p.enabled(scope, survival, ctf)
            {
                *sections.member(p.id.as_bytes()) = p.section(version, scope == NETWORK, engine);
            }
        }
        sections
    }
    pub(super) fn validate(
        &self,
        mods: &Value,
        scope: i32,
        partial: bool,
        engine: &mut impl Engine,
    ) -> Result<(), String> {
        if !mods.is_object() || (partial && (scope != NETWORK || mods.size() != 1)) {
            return Err("The session mod list is invalid.".into());
        }
        let mut total = 0;
        for (key, section) in mods.entries() {
            let id = String::from_utf8_lossy(key);
            let Some((p, expected)) = self.find(key).and_then(|p| Some((p, p.version(scope)?)))
            else {
                return Err(format!(
                    "Enable the required mod {id} to load this session."
                ));
            };
            if section.field_bytes(b"version") != expected.as_bytes() {
                let kind = if scope == NETWORK { "network" } else { "save" };
                return Err(format!("Incompatible {kind} version for mod {id}."));
            }
            let data = section.field(b"data");
            let bytes = writer::encode(data, false);
            if partial {
                let state = scripts();
                total = state.retained(&p.id);
            }
            let book = section.lookup(b"wallets");
            let rows = section.lookup(b"modifiers");
            let size = cost(&bytes)
                + book.map_or(0, |b| cost(&writer::encode(b, false)))
                + rows.map_or(0, |r| cost(&writer::encode(r, false)));
            total += size;
            if !data.is_object()
                || !valid(&bytes)
                || size > MAX_BYTES
                || book.is_some_and(|v| !wallets::valid_book(v))
                || rows.is_some_and(|v| !p.sends || !modifiers::valid_rows(v))
                || total > MAX_TOTAL
                || match p.runtime() {
                    Some(r) => !engine.apply(r, section.field(b"runtime"), true),
                    None => section.lookup(b"runtime").is_some(),
                }
            {
                return Err(format!("Invalid session data for mod {id}."));
            }
        }
        if scope == NETWORK && !partial {
            for p in &self.0 {
                if p.version(NETWORK).is_some() && mods.lookup(p.id.as_bytes()).is_none() {
                    return Err(format!("The host is missing mod {}.", p.id));
                }
            }
        }
        Ok(())
    }

    /// Validate a complete delta before applying either its script or runtime state.
    pub(super) fn update(&self, mods: &Value, engine: &mut impl Engine) -> bool {
        if self.validate(mods, NETWORK, true, engine).is_err() {
            return false;
        }
        self.restore(mods, NETWORK, engine);
        true
    }
    pub(super) fn restore(&self, mods: &Value, scope: i32, engine: &mut impl Engine) {
        if scope == SAVE {
            clear();
            for p in &self.0 {
                if mods.lookup(p.id.as_bytes()).is_none()
                    && let Some(r) = p.runtime()
                {
                    engine.reset(r);
                }
            }
        }
        self.apply(mods, true, engine);
    }
    fn apply(&self, mods: &Value, restore_data: bool, engine: &mut impl Engine) {
        for (key, section) in mods.entries() {
            let Some(p) = self.find(key) else {
                continue;
            };
            if restore_data {
                let mut state = scripts();
                state
                    .0
                    .insert(p.id.clone(), writer::encode(section.field(b"data"), false));
                for (field, key) in [
                    (b"wallets".as_slice(), wallets::key(&p.id)),
                    (b"modifiers", modifiers::key(&p.id)),
                ] {
                    let exists = state.0.contains_key(&key);
                    if let Some(value) = section.lookup(field).filter(|v| v.size() != 0) {
                        let bytes = writer::encode(value, false);
                        if bytes == state.get(&key) {
                            continue;
                        }
                        state.0.insert(key, bytes);
                    } else if exists {
                        state.0.remove(&key);
                    } else {
                        continue;
                    }
                    if field == b"modifiers" {
                        state.refresh_modifiers();
                    }
                }
            }
            if let Some(r) = p.runtime() {
                engine.apply(r, section.field(b"runtime"), false);
            }
        }
    }
    pub(super) fn restore_gameplay(&self, save: &Value, engine: &mut impl Engine) {
        let mods = save.field(b"session_mods");
        if mods.lookup(PROGRESSION.as_bytes()).is_none() {
            engine.resume(&format!(
                "save-{}",
                String::from_utf8_lossy(save.field_bytes(b"image_id"))
            ));
        }
        // Deployment can reset game-side runtime. Level scripts may already
        // have updated their own fields and must not be rolled back here.
        self.apply(mods, false, engine);
    }
    pub(super) fn shop(&self, mods: &mut Value, close: bool, engine: &mut impl Engine) {
        for (id, section) in mods.entries_mut() {
            if self.find(id).and_then(Provider::runtime) != Some(Runtime::Progression) {
                continue;
            }
            let runtime = section.member(b"runtime");
            if close {
                *runtime.member(b"open") = Value::boolean(false);
                *runtime.member(b"ms_left") = Value::real(-1.);
                *runtime.member(b"ready") = Value::array();
            } else {
                let timer = runtime.remove_key(b"ms_left").unwrap_or_default();
                *runtime = engine.snapshot(Runtime::Progression, false);
                *runtime.member(b"ms_left") = timer;
            }
        }
    }
}

/// Restore the publications on every exit from card capture, including
/// cancellation and a failing thumbnail or filesystem operation.
pub(crate) struct Export(Scripts);
impl Export {
    pub(crate) fn begin() -> Self {
        Self(scripts().clone())
    }
}
impl Drop for Export {
    fn drop(&mut self) {
        *scripts() = std::mem::take(&mut self.0);
    }
}

#[cfg(test)]
mod tests;
