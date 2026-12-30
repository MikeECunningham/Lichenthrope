// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Queries over a loader snapshot. Discovery order is authoritative for
//! hooks, diagnostics, and first-match queries, even for inactive duplicates.
#[cfg(test)]
#[path = "provider_test.rs"]
mod tests;
use super::*;
use crate::text;
use std::{cmp::Ordering, collections::BTreeSet, ffi::CStr, iter::from_fn};

/// Both inputs follow the loader's bytewise sort. Keep min(left, right)
/// copies of a path. Subtract the *singleton* manifest exemption just once.
fn collisions<'a>(
    left: impl Iterator<Item = &'a [u8]>,
    right: impl Iterator<Item = &'a [u8]>,
) -> impl Iterator<Item = &'a [u8]> {
    let (mut left, mut right) = (left.peekable(), right.peekable());
    let mut exempt = true;
    from_fn(move || {
        loop {
            match left.peek()?.cmp(right.peek()?) {
                Ordering::Less => {
                    left.next();
                }
                Ordering::Greater => {
                    right.next();
                }
                Ordering::Equal => {
                    let path = left.next()?;
                    right.next();
                    if exempt && path >= b"mod.xml".as_slice() {
                        exempt = false;
                        if path == b"mod.xml" {
                            continue;
                        }
                    }
                    return Some(path);
                }
            }
        }
    })
}

unsafe fn field<'a>(item: Ptr, offset: usize) -> &'a [u8] {
    unsafe { CStr::from_ptr(item.add(offset).cast()).to_bytes() }
}
unsafe fn manifest<'a>(item: Ptr) -> impl Iterator<Item = &'a [u8]> {
    unsafe {
        view::elements::<32>(item.add(MOD_INSTANCE_MANIFEST))
            .iter()
            .map(|s| text::bytes(s))
    }
}
unsafe fn campaigns<'a>(item: Ptr) -> impl Iterator<Item = &'a [u8]> {
    unsafe {
        view::elements::<1168>(item.add(MOD_INSTANCE_CAMPAIGNS))
            .iter()
            .map(|c| field(c, CAMPAIGN_ID))
    }
}
pub(super) unsafe fn catalog<'a>(loader: Ptr) -> &'a [Ptr] {
    unsafe { view::elements::<8>(loader.add(MOD_LOADING_MODS)).read_slice::<Ptr>() }
}
/// Public contracts form part of the recorded environment. Source paths
/// are local to this machine and never enter a replay or a command packet.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct Provider {
    pub id: String,
    pub release: String,
    pub network: String,
    pub save: String,
}

pub struct Sources {
    pub mods: Vec<Provider>,
    pub paths: Vec<std::path::PathBuf>,
    pub level: std::path::PathBuf,
}

impl Sources {
    /// # Safety
    /// Call from the simulation thread during a mount barrier, with the
    /// mod registry and filesystem initialized. The result owns all data.
    pub unsafe fn collect(name: &str) -> Result<Self, String> {
        use crate::internal::filesystem;
        use lichenthrope_storage::OsStrExt;
        use std::{ffi::OsStr, path::PathBuf};
        let path = |bytes: &[u8]| PathBuf::from(OsStr::from_bytes(bytes));
        let label = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        let mut paths = Vec::new();
        let mut mods = Vec::new();
        // The active mod order determines precedence for duplicate assets.
        unsafe {
            if !crate::session_saves::available_map(name.as_bytes()) {
                return Err(format!("No active mod declares the map {name}"));
            }
            for &item in catalog(mod_loading_instance()) {
                if !mod_instance_is_active(item) {
                    continue;
                }
                mods.push(Provider {
                    id: label(field(item, MOD_INSTANCE_ID)),
                    release: label(field(item, MOD_INSTANCE_VERSION)),
                    network: label(text::bytes(mod_instance_session_version(item, true))),
                    save: label(text::bytes(mod_instance_session_version(item, false))),
                });
                let root = text::bytes(item.add(MOD_INSTANCE_PATH));
                if !root.is_empty() {
                    paths.push(path(root));
                }
            }
        }
        for root in &filesystem::mounts().data {
            paths.push(path(root.path.to_bytes()));
        }
        let level = filesystem::resolve_file(name.as_bytes(), K_ANY_PATH as i32)
            .ok_or_else(|| format!("Cannot locate recording level {name}"))?;
        Ok(Self { mods, paths, level })
    }
}

pub(super) unsafe fn active(loader: Ptr, matches: impl Fn(Ptr) -> bool) -> bool {
    unsafe {
        catalog(loader)
            .iter()
            .copied()
            .find(|&m| matches(m))
            .is_some_and(|m| mod_instance_is_active(m))
    }
}

pub(super) unsafe fn adapter(loader: Ptr, target: Ptr) -> Ptr {
    unsafe {
        let id = field(target, MOD_INSTANCE_ID);
        let version = field(target, MOD_INSTANCE_VERSION);
        let mut fallback = NULL;
        for &item in catalog(loader) {
            if !mod_instance_is_active(item) {
                continue;
            }
            let session = item.add(MOD_INSTANCE_SESSION);
            for row in view::elements::<72>(session.add(SESSION_CONTRACT_ADAPTERS)).iter() {
                if text::bytes(row.add(ONLINE_ADAPTER_MOD_ID)) != id
                    || text::bytes(row.add(ONLINE_ADAPTER_VERSION)) != version
                {
                    continue;
                }
                // Prefer the first provider owning hooks. Without one,
                // admission uses the last matching passive descriptor.
                if row
                    .add(ONLINE_ADAPTER_HOST_LEVEL_HOOKS)
                    .cast::<bool>()
                    .read()
                {
                    return row;
                }
                fallback = row;
            }
        }
        fallback
    }
}

pub(super) unsafe fn files(output: Ptr, lhs: Ptr, rhs: Ptr) -> Ptr {
    unsafe {
        let paths = collisions(manifest(lhs), manifest(rhs)).collect::<Vec<_>>();
        view::vector::collect::<32, _>(output, &paths, |dst, path| {
            text::from_bytes(dst, path.as_ptr().cast_mut(), path.len() as u64)
        });
        output
    }
}

/// Publish the full ordered list for the mod browser. Validity checks
/// pass a short-circuiting visitor, without constructing SDK containers.
unsafe fn visit<const IDS: bool>(
    item: Ptr,
    mods: &[Ptr],
    mut found: impl FnMut(i32) -> bool,
) -> bool {
    unsafe {
        let sid = mod_instance_get_sid(item);
        let mut own = BTreeSet::new();
        if IDS {
            for name in campaigns(item) {
                if !own.insert(name) && found(sid) {
                    return true;
                }
            }
        }
        for &other in mods {
            let key = mod_instance_get_sid(other);
            if key == sid || !mod_instance_is_active(other) {
                continue;
            }
            let hit = if IDS {
                field(item, MOD_INSTANCE_ID) == field(other, MOD_INSTANCE_ID)
                    || campaigns(other).any(|name| own.contains(name))
            } else {
                collisions(manifest(item), manifest(other)).next().is_some()
            };
            if hit && found(key) {
                return true;
            }
        }
        false
    }
}

pub(super) unsafe fn validity(item: Ptr, mods: &[Ptr]) -> Validity {
    unsafe {
        let mut result = item.add(MOD_INSTANCE_VALID).cast::<Validity>().read();
        if visit::<true>(item, mods, |_| true) {
            result = result.union(mask(ffi::global_k_validity_id_collision()));
        }
        if visit::<false>(item, mods, |_| true) {
            result = result.union(mask(ffi::global_k_validity_active_mod_collision()));
        }
        if !item
            .add(MOD_INSTANCE_EXPLICIT_VERSION_SUPPORT)
            .cast::<bool>()
            .read()
        {
            result = result.union(mask(ffi::global_k_validity_unsupported_overgrowth_version()));
        }
        result
    }
}
