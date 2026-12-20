// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Resolve byte paths while the mod registry is stable. The catalog
//! builder owns all XML and does not hold references into the registry.
use super::{
    catalog::{Builder, Bytes, Catalog, Element, Source},
    read::document,
};
use crate::{
    Ptr,
    internal::{filesystem, modloading},
    text, view,
};
use lichenthrope_storage::OsStrExt;
use std::{
    collections::BTreeMap,
    ffi::{CStr, CString, OsStr},
    path::{Path, PathBuf},
};

const MOD_INSTANCE_ID: usize = 296;
const MOD_INSTANCE_PATH: usize = 264;
const DATA_PATHS: i32 = 1;
const ANY_PATH: i32 = 31;

fn find(path: &[u8], mask: i32) -> Option<PathBuf> {
    let name = CString::new(path).ok()?;
    let file = filesystem::locate(&name, mask, false);
    file.valid()
        .then(|| PathBuf::from(OsStr::from_bytes(file.resolved())))
}

struct Assets;
impl Source for Assets {
    fn available(&self, path: &[u8]) -> bool {
        find(path, ANY_PATH).is_some()
    }
    fn read(&self, path: &[u8], tag: &[u8]) -> Option<Element> {
        document(&find(path, ANY_PATH)?, tag)
    }
    fn warn(&self, path: &[u8], base: Option<&[u8]>) {
        let (message, line) = match base {
            Some(first) => (
                [
                    b"Weapon catalog: ".as_slice(),
                    path,
                    b" differs in gameplay from ",
                    first,
                ]
                .concat(),
                241,
            ),
            None => (
                [b"Weapon catalog: incomplete item ".as_slice(), path].concat(),
                230,
            ),
        };
        crate::logging::Line::new(8, b"__", b"weapon_categories.cpp", line)
            .bytes(&message)
            .newline();
    }
}

fn mod_paths() -> BTreeMap<Bytes, PathBuf> {
    let mut paths = BTreeMap::new();
    // SAFETY: the registry owns the entries and both strings for the duration
    // of this scan. No loading or invalidation happens inside the iterator.
    unsafe {
        let mods = view::elements::<8>(modloading::mod_loading_get_mods(
            modloading::mod_loading_instance(),
        ));
        for &entry in mods.read_slice::<Ptr>() {
            if entry.is_null() || !modloading::mod_instance_is_active(entry) {
                continue;
            }
            let folder = Path::new(OsStr::from_bytes(text::bytes(entry.add(MOD_INSTANCE_PATH))));
            let id = CStr::from_ptr(entry.add(MOD_INSTANCE_ID).cast()).to_bytes();
            paths.insert(id.to_vec(), folder.join("weapon_categories.xml"));
        }
    }
    paths
}

pub(super) fn load() -> Catalog {
    let stock = find(b"Data/weapon_categories.xml", DATA_PATHS)
        .and_then(|file| document(&file, b"WeaponCategories"));
    let mods = mod_paths()
        .into_iter()
        .filter_map(|(owner, path)| Some((owner, document(&path, b"WeaponCategories")?)))
        .collect();
    Builder::new(&Assets).build(stock, mods)
}
