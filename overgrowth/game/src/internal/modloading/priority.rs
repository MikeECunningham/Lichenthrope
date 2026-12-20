//! Absolute installation and profile names must not resolve a conflict.
//! A new discovery, a rescan and a manual reactivation all use the same
//! priority. Earlier providers win the engine's first-match file lookup.
use super::*;
use std::{collections::BTreeSet, ffi::CStr};

/// Keep the stock campaigns together and the bundled online providers
/// after player mods, as in the original development installation. Only
/// manifest identities select an order. They grant no permissions.
fn key(id: &[u8]) -> (u8, &[u8]) {
    let group = if id.starts_with(b"com-wolfire-") {
        0
    } else if id.starts_with(b"og-online-") {
        2
    } else {
        1
    };
    (group, id)
}

fn leaf(path: &[u8]) -> &[u8] {
    path.rsplit(|&c| matches!(c, b'/' | b'\\'))
        .find(|s| !s.is_empty())
        .unwrap_or_default()
}

struct Folder {
    path: Vec<u8>,
    id: Vec<u8>,
}

impl Folder {
    unsafe fn read(directory: Ptr) -> Self {
        // local_manifest_id handles the same encodings and missing-id case
        // as source/installed duplicate detection.
        unsafe {
            let id = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let value = id.create(|p| {
                local_manifest_id(p, directory);
            });
            Self {
                path: crate::text::bytes(directory).to_vec(),
                id: crate::text::bytes(value).to_vec(),
            }
        }
    }
}

fn sort_folders(folders: &mut [Folder]) {
    // The directory leaf only breaks ties between duplicate manifest IDs.
    // Keep root discovery order on an exact tie.
    folders.sort_by(|a, b| {
        key(&a.id)
            .cmp(&key(&b.id))
            .then_with(|| leaf(&a.path).cmp(leaf(&b.path)))
    });
}

unsafe fn local(item: Ptr) -> bool {
    unsafe {
        item.add(MOD_INSTANCE_MODSOURCE).cast::<u32>().read() == MOD_SOURCE_LOCAL_MOD_FOLDER
            && !crate::text::bytes(item.add(MOD_INSTANCE_PATH)).is_empty()
    }
}

unsafe fn compare(a: Ptr, b: Ptr) -> std::cmp::Ordering {
    unsafe {
        let id = |p: Ptr| CStr::from_ptr(p.add(MOD_INSTANCE_ID).cast()).to_bytes();
        let path = |p: Ptr| leaf(crate::text::bytes(p.add(MOD_INSTANCE_PATH)));
        key(id(a))
            .cmp(&key(id(b)))
            .then_with(|| path(a).cmp(path(b)))
    }
}

/// The activating instance may still be in its constructor. Its directory
/// is already mounted, but AddMod has yet to publish it in the catalogue.
pub(super) unsafe fn mounts(loader: Ptr, activating: Option<Ptr>) {
    unsafe {
        let mut items: Vec<_> = providers::catalog(loader)
            .iter()
            .copied()
            .filter(|&p| local(p) && mod_instance_is_active(p))
            .collect();
        if let Some(p) = activating
            && local(p)
            && mod_instance_is_active(p)
            && !items.contains(&p)
        {
            items.push(p);
        }
        items.sort_by(|&a, &b| compare(a, b));
        let ids: Vec<_> = items.into_iter().map(|p| mod_instance_get_sid(p)).collect();
        crate::internal::filesystem::prioritize_mods(&ids);
    }
}

/// Own the names across every callback. Removing a mod can invalidate
/// strings in the instance and the loader's vector of live instances.
pub(super) unsafe fn reconcile(loader: Ptr, folders: Ptr) {
    unsafe {
        let mut current: Vec<_> = providers::catalog(loader)
            .iter()
            .copied()
            .filter(|&p| local(p))
            .collect();
        current.sort_by(|&a, &b| compare(a, b));
        let current: Vec<_> = current
            .into_iter()
            .map(|p| crate::text::bytes(p.add(MOD_INSTANCE_PATH)).to_vec())
            .collect();
        let known: BTreeSet<_> = current.iter().map(Vec::as_slice).collect();
        let mut paths = BTreeSet::<Vec<u8>>::new();
        let mut added = vec![];
        for path in view::elements::<32>(folders).iter() {
            let name = crate::text::bytes(path);
            if paths.insert(name.to_vec()) && !known.contains(name) {
                added.push(Folder::read(path));
            }
        }
        sort_folders(&mut added);
        for path in &current {
            if !paths.contains(path) {
                crate::calls::with_text(path, |p| mod_loading_remove_mod(loader, p));
            }
        }
        for folder in &added {
            crate::calls::with_text(&folder.path, |p| mod_loading_add_mod(loader, p));
        }
        for path in &current {
            if paths.contains(path) {
                crate::calls::with_text(path, |p| mod_loading_reload_mod(loader, p));
            }
        }

        // A rescan can insert a mod between existing entries. Move only
        // local slots, leaving core and externally managed records in place.
        let entries = view::elements::<8>(loader.add(MOD_LOADING_MODS)).write_slice::<Ptr>();
        let mut locals: Vec<_> = entries.iter().copied().filter(|&p| local(p)).collect();
        locals.sort_by(|&a, &b| compare(a, b));
        for (slot, value) in entries.iter_mut().filter(|p| local(**p)).zip(locals) {
            *slot = value;
        }
        mounts(loader, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn location_and_user_folder_names_do_not_order_registered_mods() {
        let ids = [
            "com-wolfire-arena",
            "com-wolfire-overgrowth-core",
            "crxhvrd-overhaul",
            "session-rules",
            "og-online-ctf",
            "og-online-survival",
        ];
        for reverse in [false, true] {
            let mut folders: Vec<_> = ids
                .iter()
                .enumerate()
                .map(|(i, id)| {
                    let k = if reverse { ids.len() - i } else { i };
                    Folder {
                        path: format!("/drive{k}/Data/Mods/folder{k}").into_bytes(),
                        id: id.as_bytes().to_vec(),
                    }
                })
                .collect();
            if reverse {
                folders.reverse();
            }
            sort_folders(&mut folders);
            assert!(
                folders
                    .iter()
                    .map(|f| f.id.as_slice())
                    .eq(ids.map(str::as_bytes))
            );
        }
    }
}
