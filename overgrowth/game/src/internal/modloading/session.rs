// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! The multiplayer contract in mod.xml. Borrow the document until all
//! declarations have passed validation, then publish a single new contract.
//! Never expose a partial schema to the lobby, a handshake or a save.
use super::*;
use crate::{online::pvp_settings, text};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::CStr,
};

#[path = "contract_store.rs"]
mod store;
pub(super) use store::{destroy, reset};

struct Adapter<'a> {
    id: &'a [u8],
    version: &'a [u8],
    host_hooks: bool,
}

struct Setting<'a> {
    key: &'a [u8],
    label: &'a [u8],
    description: &'a [u8],
    modes: &'a [u8],
    dependency: &'a [u8],
    placement: &'a [u8],
    choices: Vec<&'a [u8]>,
    common: usize,
    default: i32,
    even_default: i32,
    live: bool,
    path: &'a [u8],
    is_trait: bool,
}

#[derive(Default)]
struct Contract<'a> {
    network: &'a [u8],
    save: &'a [u8],
    feature: &'a [u8],
    adapters: Vec<Adapter<'a>>,
    settings: Vec<Setting<'a>>,
    rules: BTreeMap<&'a [u8], f64>,
}

trait Element<'a>: Copy {
    fn attribute(self, key: &'static CStr) -> Option<&'a CStr>;
    fn text(self) -> &'a [u8];
    fn first(self, name: &'static CStr) -> Option<Self>;
    fn next(self, name: &'static CStr) -> Option<Self>;

    fn children(self, name: &'static CStr) -> impl Iterator<Item = Self> {
        std::iter::successors(self.first(name), move |row| row.next(name))
    }

    fn get(self, key: &'static CStr) -> &'a [u8] {
        self.attribute(key).map_or(&[], CStr::to_bytes)
    }

    fn number(self, key: &'static CStr, fallback: i32) -> Option<i32> {
        let Some(raw) = self.attribute(key) else {
            return Some(fallback);
        };
        // TinyXML's QueryIntAttribute accepts a decimal prefix (including
        // leading whitespace), even when the attribute has trailing text.
        let mut value = 0_i32;
        let n = unsafe { libc::sscanf(raw.as_ptr(), c"%d".as_ptr(), &raw mut value) };
        (n == 1).then_some(value)
    }
}

fn token(word: &[u8], limit: usize) -> bool {
    (1..=limit).contains(&word.len())
        && word
            .iter()
            .all(|&b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.'))
}
fn owns(id: &[u8], key: &[u8]) -> bool {
    if key
        .strip_prefix(id)
        .is_some_and(|suffix| suffix.starts_with(b".") && suffix.len() > 1)
    {
        return true;
    }
    match id {
        b"og-online-scaling" => matches!(
            key,
            b"challenge_time"
                | b"challenge_round"
                | b"challenge_performance"
                | b"challenge_performance_rate"
        ),
        b"og-online-progression" => {
            key == b"progression" || (key.starts_with(b"progression_") && !key.contains(&b'.'))
        }
        b"og-online-survival" => matches!(key, b"survival_seed" | b"survival_starting_race"),
        _ => false,
    }
}
fn supports(feature: &[u8], id: &[u8]) -> bool {
    match feature {
        b"scaling" => id == b"og-online-scaling",
        b"progression" => id == b"og-online-progression",
        b"ctf" => id == b"og-online-ctf",
        b"survival" => id == b"og-online-survival",
        _ => true,
    }
}
fn mode(word: &[u8]) -> bool {
    matches!(
        word,
        b"campaign" | b"arena" | b"sandbox" | b"survival" | b"pvp"
    ) || std::str::from_utf8(word).is_ok_and(pvp_settings::is_mode)
}
fn flag(word: &[u8]) -> Option<bool> {
    match word {
        b"" | b"false" => Some(false),
        b"true" => Some(true),
        _ => None,
    }
}
fn rule(raw: &CStr) -> Option<f64> {
    if raw.is_empty() {
        return None;
    }
    let mut end = std::ptr::null_mut();
    // Preserve the accepted strtod notation, including hexadecimal
    // fractions, while rejecting trailing data, infinity and NaN.
    let value = unsafe { libc::strtod(raw.as_ptr(), &raw mut end) };
    (end.cast_const() == raw.to_bytes().as_ptr_range().end.cast()
        && (0.0..=100_000.0).contains(&value))
    .then_some(value)
}

impl<'a> Setting<'a> {
    fn read(row: impl Element<'a>, id: &[u8]) -> Option<Self> {
        let key = row.get(c"key");
        let label = row.get(c"label");
        let description = row.get(c"description");
        let placement = row.get(c"placement");
        let path = row.get(c"path");
        let modes = row.get(c"modes");
        if !token(key, 96)
            || !owns(id, key)
            || !(1..=96).contains(&label.len())
            || description.len() > 512
            || path.len() > 192
            || path.starts_with(b"/")
            || path.ends_with(b"/")
            || path.windows(2).any(|w| w == b"//")
            || !(matches!(placement, b"" | b"team")
                || placement == b"difficulty" && id == b"og-online-scaling")
            || !modes.is_empty() && !modes.split(|&b| b == b',').all(mode)
        {
            return None;
        }
        let is_trait = match row.attribute(c"trait").map(CStr::to_bytes) {
            None | Some(b"false") => false,
            Some(b"true")
                if [c"placement", c"type", c"depends_on"]
                    .iter()
                    .all(|k| row.attribute(k).is_none()) =>
            {
                true
            }
            _ => return None,
        };
        let live = flag(row.get(c"live"))?;
        let seed = match row.get(c"type") {
            b"" => false,
            b"seed" => true,
            _ => return None,
        };
        let mut choices = Vec::new();
        let mut common = 0;
        for choice in row.children(c"Choice") {
            let name = choice.text();
            if !(1..=96).contains(&name.len()) || choices.len() >= 32 {
                return None;
            }
            // The shared prefix is an ABI. Survival-only entries cannot
            // renumber the choices in existing campaigns and arena saves.
            match choice.get(c"modes") {
                b"" if choices.len() == common => common += 1,
                b"survival" => {}
                _ => return None,
            }
            choices.push(name);
        }
        let default = row.number(c"default", 0)?;
        if default < 0
            || if seed {
                !choices.is_empty() || placement == b"team"
            } else {
                common < 2 || default as usize >= common
            }
        {
            return None;
        }
        let even_default = if row.attribute(c"even_default").is_some() {
            let n = row.number(c"even_default", -1)?;
            if placement != b"team" || n < 0 || n as usize >= common {
                return None;
            }
            n
        } else {
            -1
        };
        Some(Self {
            key,
            label,
            description,
            modes,
            dependency: row.get(c"depends_on"),
            placement,
            choices,
            common,
            default,
            even_default,
            live,
            path,
            is_trait,
        })
    }
}

impl<'a> Contract<'a> {
    fn read(node: impl Element<'a>, id: &[u8], version: &'a [u8]) -> Option<Self> {
        let mut out = Self {
            network: node.get(c"network_version"),
            save: node.get(c"save_version"),
            feature: node.get(c"feature"),
            ..Self::default()
        };
        if node.next(c"Session").is_some()
            || !supports(out.feature, id)
            || [out.network, out.save, out.feature]
                .iter()
                .any(|s| !s.is_empty() && !token(s, 32))
        {
            return None;
        }
        for row in node.children(c"OnlineAdapter") {
            let target = row.get(c"mod");
            let version = row.get(c"version");
            // Adapter limits include the extra byte used in the SDK arrays.
            if target == id || !token(target, 65) || !token(version, 33) || out.adapters.len() >= 64
            {
                return None;
            }
            out.adapters.push(Adapter {
                id: target,
                version,
                host_hooks: flag(row.get(c"host_level_hooks"))?,
            });
        }
        for row in node.children(c"Rule") {
            let key = row.get(c"key");
            let number = rule(row.attribute(c"value")?)?;
            if !token(key, 64) || out.rules.len() >= 128 || out.rules.insert(key, number).is_some()
            {
                return None;
            }
        }
        let mut keys = BTreeSet::new();
        for row in node.children(c"LobbySetting") {
            if keys.len() >= 64 {
                return None;
            }
            let setting = Setting::read(row, id)?;
            if !keys.insert(setting.key) {
                return None;
            }
            out.settings.push(setting);
        }
        // A dependency may refer to a later declaration.
        for setting in &out.settings {
            let dep = setting.dependency;
            if !dep.is_empty() && (dep == setting.key || !keys.contains(dep)) {
                return None;
            }
        }
        if !out.adapters.is_empty()
            || !out.settings.is_empty()
            || matches!(out.feature, b"scaling" | b"progression")
        {
            if out.network.is_empty() {
                out.network = version
            }
            if out.save.is_empty() {
                out.save = version
            }
        }
        Some(out)
    }
}

// The TinyXML document is immutable and outlives all of these cursors.
// A successful publication copies every borrowed byte into the mod instance.
#[derive(Clone, Copy)]
struct Xml<'doc>(Ptr, std::marker::PhantomData<&'doc CStr>);
impl<'a> Xml<'a> {
    fn child(self, p: Ptr) -> Option<Self> {
        (!p.is_null()).then_some(Self(p, self.1))
    }
}
impl<'a> Element<'a> for Xml<'a> {
    fn attribute(self, key: &'static CStr) -> Option<&'a CStr> {
        unsafe {
            let value = ffi::ti_xml_element_attribute(self.0, c_text(key));
            (!value.is_null()).then(|| CStr::from_ptr(value.cast()))
        }
    }
    fn text(self) -> &'a [u8] {
        unsafe {
            let p = ffi::ti_xml_element_get_text(self.0);
            if p.is_null() {
                &[]
            } else {
                CStr::from_ptr(p.cast()).to_bytes()
            }
        }
    }
    fn first(self, key: &'static CStr) -> Option<Self> {
        self.child(unsafe { ffi::ti_xml_node_first_child_element(self.0, c_text(key)) })
    }
    fn next(self, key: &'static CStr) -> Option<Self> {
        self.child(unsafe { ffi::ti_xml_node_next_sibling_element(self.0, c_text(key)) })
    }
}

/// Both fields are NUL-terminated fixed strings on the owning instance.
pub(super) unsafe fn load(element: Ptr, owner: Ptr) -> bool {
    unsafe {
        let id = CStr::from_ptr(owner.add(MOD_INSTANCE_ID).cast()).to_bytes();
        let version = CStr::from_ptr(owner.add(MOD_INSTANCE_VERSION).cast()).to_bytes();
        let xml = Xml(element, std::marker::PhantomData);
        let Some(schema) = Contract::read(xml, id, version) else {
            return false;
        };
        store::publish(owner.add(MOD_INSTANCE_SESSION), &schema);
        true
    }
}

#[cfg(test)]
#[path = "session_test.rs"]
mod tests;
