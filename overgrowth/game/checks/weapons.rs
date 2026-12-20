// SPDX-License-Identifier: Apache-2.0
//! Exercise the production catalog and its exported SDK view. Only file
//! resolution, the external mod list and the log sink belong to the fixture.
#![allow(dead_code, unused_imports, unused_macros)]
#[path = "game/diagnostics.rs"]
mod diagnostics;
#[path = "game/storage.rs"]
mod storage;
use storage::{Ptr, Storage, c_text};
const NULL: Ptr = std::ptr::null_mut();
#[path = "game/online/online_utility/discovery.rs"]
mod discovery;
#[path = "game/text.rs"]
mod text;
#[macro_use]
#[path = "game/member.rs"]
mod member;
use member::Member;
pub use text::EngineText;
#[path = "game/internal/path/record.rs"]
mod record;
pub use record::AssetPath;
#[path = "game/xml/document/parse.rs"]
pub(crate) mod events;
mod xml {
    pub(crate) use crate::events;
}
mod internal {
    pub(crate) mod modloading {
        use crate::Ptr;
        unsafe extern "C" {
            pub(crate) fn mod_loading_get_mods(loader: Ptr) -> Ptr;
            pub(crate) fn mod_instance_is_active(entry: Ptr) -> bool;
        }
        pub(crate) fn mod_loading_instance() -> Ptr {
            crate::NULL
        }
    }
    pub(crate) mod filesystem {
        use crate::AssetPath;
        use std::ffi::{CStr, c_char};
        unsafe extern "C" {
            fn locate_catalog_asset(
                name: *const c_char,
                flags: i32,
                out: *mut u8,
                cap: usize,
            ) -> bool;
        }
        pub(crate) fn locate(name: &CStr, flags: i32, _required: bool) -> AssetPath {
            AssetPath::resolve(name, |out, _, _| unsafe {
                locate_catalog_asset(name.as_ptr(), flags, out.as_mut_ptr(), out.len())
            })
        }
    }
}
mod logging {
    pub(crate) struct Line;
    impl Line {
        pub fn new(_: u32, _: &[u8], _: &[u8], _: i32) -> Self {
            Self
        }
        pub fn bytes(self, message: &[u8]) -> Self {
            unsafe extern "C" {
                fn weapon_warning(ptr: *const u8, len: usize);
            }
            unsafe { weapon_warning(message.as_ptr(), message.len()) }
            self
        }
        pub fn newline(self) {}
    }
}
mod view {
    use super::Ptr;
    unsafe fn cursor(s: Ptr) -> Ptr {
        unsafe { s.cast::<Ptr>().read() }
    }
    unsafe fn set_pointer(s: Ptr, v: Ptr) {
        unsafe { s.cast::<Ptr>().write(v) }
    }
    mod deque;
    mod iter;
    mod pair;
    mod scan;
    mod tree;
    pub(crate) use contiguous::{Elements, elements};
    pub(crate) mod contiguous;
    pub(crate) mod element;
    pub(crate) mod owners;
    pub(crate) mod vector;
}
mod weapon_categories;

// Only this standalone probe exports the names used by the C++ comparison.
macro_rules! entry {
    ($name:literal, $call:ident($($arg:ident:$ty:ty),*) -> $result:ty) => {
        #[unsafe(export_name=concat!("_ZN16WeaponCategories",$name))]
        pub unsafe extern "C" fn $call($($arg:$ty),*) -> $result {
            unsafe { weapon_categories::$call($($arg),*) }
        }
    };
}
entry!("7CatalogEv",weapon_categories_catalog()->Ptr);
entry!(
    "4FindERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
    weapon_categories_find(id: Ptr) -> Ptr
);
entry!(
    "7ForItemERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPPKNS_4SkinE",
    weapon_categories_for_item(path: Ptr, skin: Ptr) -> Ptr
);
entry!(
    "10AppearanceERKNS_8CategoryERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
    weapon_categories_appearance(category: Ptr, skin: Ptr) -> Ptr
);
entry!("10InvalidateEv",weapon_categories_invalidate()->());
entry!(
    "10FromLegacyB5cxx11Ei",
    weapon_categories_from_legacy(out: Ptr, n: i32) -> Ptr
);
entry!(
    "8ToLegacyERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
    weapon_categories_to_legacy(category: Ptr) -> i32
);
entry!(
    "11OldPurchaseERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
    weapon_categories_old_purchase(out: Ptr, key: Ptr) -> Ptr
);
entry!(
    "11OldItemPathERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
    weapon_categories_old_item_path(out: Ptr, key: Ptr) -> Ptr
);

// Unused stream operation in the low-level string module.
mod sdk {
    use crate::Ptr;
    unsafe extern "C" {
        pub(crate) fn basic_ostream_append_v3(dst: Ptr, value: f32) -> Ptr;
        pub(crate) fn std_append(dst: Ptr, literal: Ptr) -> Ptr;
    }
}
