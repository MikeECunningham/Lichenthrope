//! Online/weapon_categories from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

// Price families understood by the economy. Check the borrowed bytes
// directly without constructing a process-global ordered string set.
fn price_family(value: &[u8]) -> bool {
    matches!(
        value,
        b"dagger"
            | b"stick"
            | b"tool"
            | b"machete"
            | b"staff"
            | b"spear"
            | b"sword"
            | b"hammer"
            | b"broadsword"
    )
}

mod cache;
mod catalog;
mod files;
mod mechanics;
mod read;
mod storage;

use crate::{NULL, Ptr, text, view};
use std::{cell::RefCell, sync::Arc};
use storage::{Published, SKINS, WIDTH, string};
pub(super) const CATEGORY_ID: usize = 0;

static CATALOG: cache::Cache<Published> = cache::Cache::new();
thread_local! {
    // SDK callers borrow Category and Skin addresses. Keep their generation
    // alive until this thread looks up a catalog after mod invalidation.
    static PIN:RefCell<Option<(u64,Arc<Published>)>> = const {RefCell::new(None)};
}
fn catalog<R>(get: impl FnOnce(&Published) -> R) -> R {
    let revision = CATALOG.revision();
    // An input ID can itself be a borrowed string in the old generation.
    // Release that generation only after the lookup consumes its arguments.
    let _prior = if !PIN.with_borrow(|pin| pin.as_ref().is_some_and(|(n, _)| *n == revision)) {
        let published = CATALOG.get(|| Published::new(files::load()));
        PIN.replace(Some(published))
    } else {
        None
    };
    PIN.with_borrow(|pin| get(&pin.as_ref().unwrap().1))
}

pub(super) fn profile_catalog() -> Option<serde_json::Value> {
    catalog(|published| published.choices.clone())
}

pub(crate) unsafe extern "C" fn weapon_categories_catalog() -> Ptr {
    catalog(Published::rows)
}

pub(crate) unsafe extern "C" fn weapon_categories_find(id: Ptr) -> Ptr {
    unsafe {
        let id = text::bytes(id);
        catalog(|c| c.index.category.get(id).map_or(NULL, |&i| c.category(i)))
    }
}

pub(crate) unsafe extern "C" fn weapon_categories_for_item(path: Ptr, skin: Ptr) -> Ptr {
    unsafe {
        let path = text::bytes(path);
        catalog(|c| {
            let Some(&(row, slot)) = c.index.paths.get(path) else {
                return NULL;
            };
            let category = c.category(row);
            if !skin.is_null() {
                skin.cast::<Ptr>()
                    .write(view::elements::<WIDTH>(category.add(SKINS)).get(slot as u64));
            }
            category
        })
    }
}

pub(crate) unsafe extern "C" fn weapon_categories_appearance(category: Ptr, skin: Ptr) -> Ptr {
    unsafe {
        let skins = view::elements::<WIDTH>(category.add(SKINS));
        let id = text::bytes(skin);
        skins
            .iter()
            .find(|&s| text::bytes(s) == id)
            .unwrap_or(skins.first)
    }
}

pub(crate) unsafe extern "C" fn weapon_categories_invalidate() {
    CATALOG.invalidate();
}

pub(crate) unsafe extern "C" fn weapon_categories_from_legacy(output: Ptr, selection: i32) -> Ptr {
    unsafe {
        catalog(|c| {
            string(
                output,
                c.index.legacy.get(&selection).map_or(&[], Vec::as_slice),
            )
        })
    }
}

pub(crate) unsafe extern "C" fn weapon_categories_to_legacy(category: Ptr) -> i32 {
    unsafe {
        let key = text::bytes(category);
        catalog(|c| c.index.selection.get(key).copied().unwrap_or(-1))
    }
}

pub(crate) unsafe extern "C" fn weapon_categories_old_purchase(output: Ptr, key_value: Ptr) -> Ptr {
    unsafe {
        let key = text::bytes(key_value);
        catalog(|c| {
            string(
                output,
                c.index.old_items.get(key).map_or(key, |p| p.0.as_slice()),
            )
        })
    }
}

pub(crate) unsafe extern "C" fn weapon_categories_old_item_path(
    output: Ptr,
    key_value: Ptr,
) -> Ptr {
    unsafe {
        let key = text::bytes(key_value);
        catalog(|c| {
            string(
                output,
                c.index.old_items.get(key).map_or(&[], |p| p.1.as_slice()),
            )
        })
    }
}
