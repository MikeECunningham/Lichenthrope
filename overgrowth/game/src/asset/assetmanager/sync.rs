//! Synchronous loader and asset allocation from Asset/assetmanager.h.
//! Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//!
//! Assets are cached by type, flags and sanitized relative path. Different
//! load sites share an entry. Dependencies may recursively load additional
//! assets and grow the manager's table. Never keep an entry reference over
//! an operation which can invoke a loader.
use super::{
    index::{self, Entry, PATH_SIZE},
    *,
};
use crate::{asset::assetref, internal::filesystem::sanitize_path};
use std::{cell::RefCell, ffi::CStr};

const UNLOADED: u32 = 0;
const LOADING: u32 = 1;
const LOADED: u32 = ASSET_LOADING_LOADED;
pub(super) const FAILED: u32 = 3;

struct Factory {
    construct: unsafe fn(Ptr, u32) -> Ptr,
    name: &'static CStr,
    warns: bool,
    kind: u32,
}

use crate::internal::asset_io::modified;

thread_local! {
    static LOADING_STACK: RefCell<Vec<(usize, u32)>> = const { RefCell::new(Vec::new()) };
}

// An async job may be pumped to completion. A dependency that requests a
// loader already on this same call stack can never complete by pumping it.
struct Request(usize, u32);
impl Request {
    fn enter(manager: Ptr, id: u32) -> Option<Self> {
        LOADING_STACK.with_borrow_mut(|stack| {
            let key = (manager.addr(), id);
            if stack.contains(&key) {
                return None;
            }
            stack.push(key);
            Some(Self(key.0, key.1))
        })
    }
}
impl Drop for Request {
    fn drop(&mut self) {
        LOADING_STACK.with_borrow_mut(|stack| {
            let popped = stack.pop();
            debug_assert_eq!(popped, Some((self.0, self.1)));
        });
    }
}

struct Loader(Ptr);
impl Drop for Loader {
    fn drop(&mut self) {
        unsafe { ffi::delete_asset_loader_base(self.0) }
    }
}

unsafe fn allocate(manager: Ptr, path: Ptr, key: &[u8], flags: u32, factory: &Factory) -> usize {
    unsafe {
        let len = index::count(manager);
        if let Some(i) = index::lookup(manager, factory.kind, flags, key) {
            return i;
        }

        let capacity = manager
            .add(ASSET_MANAGER_ASSET_LIST_SIZE)
            .cast::<u64>()
            .read();
        assert!(len as u64 <= capacity, "invalid asset list size");
        if len as u64 == capacity {
            asset_manager_realloc_asset_instance_counter(
                manager,
                get_next_asset_list_size(capacity),
            );
        }

        let name = c_text(factory.name);
        let warning = manager
            .add(ASSET_MANAGER_LOAD_WARNING_ACTIVATED)
            .cast::<bool>()
            .read()
            && factory.warns;
        if warning {
            crate::xml::parsers::assetloadwarningparser::record(
                manager.add(ASSET_MANAGER_LOAD_WARNING_INSTANCES),
                path,
                flags,
                name,
                manager.add(ASSET_MANAGER_LOAD_WARNING_LEVEL_NAME),
            );
        }
        let counter = manager.add(ASSET_MANAGER_ASSET_ID_COUNTER).cast::<u32>();
        let id = counter.read();
        counter.write(id.wrapping_add(1));
        let asset = (factory.construct)(manager, id);
        assert!(!asset.is_null());
        let slot = index::count(manager);
        let mut entry = Entry {
            id,
            hold: 0,
            flags,
            count: 0,
            modified: 0,
            attempts: 0,
            kind: factory.kind,
            name,
            asset,
            state: UNLOADED,
            path: [0; PATH_SIZE],
            warning,
        };
        entry.path[..key.len()].copy_from_slice(key);
        index::entry(manager, slot).write(entry);
        assert!(factory.kind < ASSET_TYPE_FINAL);
        *manager
            .add(ASSET_MANAGER_ASSET_TYPE_COUNT)
            .cast::<i32>()
            .add(factory.kind as usize) += 1;
        if warning {
            *manager.add(ASSET_MANAGER_ASSET_WARNING_COUNT).cast::<i32>() += 1;
        }
        manager
            .add(ASSET_MANAGER_ASSET_LIST_COUNT)
            .cast::<usize>()
            .write(slot + 1);
        slot
    }
}

unsafe fn display_error(loader: Ptr, path: Ptr, mut code: i32) -> bool {
    unsafe {
        let name = ffi::asset_loader_base_get_type_name(loader);
        let reason = ffi::get_load_error_string((&raw mut code).cast());
        let detail = ffi::asset_loader_base_get_load_error_string(loader);
        let extended =
            crate::dispatch::resources::asset_loader_base_get_load_error_string_extended(loader);
        let describe = |p: Ptr| {
            if p.is_null() {
                c""
            } else {
                CStr::from_ptr(p.cast())
            }
        };
        eprintln!(
            "Error loading asset type {:?} from {:?}. Reason {:?}, {:?} {:?}",
            describe(name),
            describe(path),
            describe(reason),
            describe(detail),
            describe(extended)
        );
        ffi::display_format_error(
            OK_CANCEL_RETRY, true, c_text(c"Asset Load Error"),
            c_text(c"Error loading asset type: %s from path: %s.\n\nReason: %s, specifically: \"%s\", \nSee log output for more details (if available)"),
            name, path, reason, detail,
        ) == RETRY
    }
}

fn steps(
    mut count: impl FnMut() -> i32,
    mut run: impl FnMut(i32) -> i32,
    mut retry: impl FnMut(i32) -> bool,
) -> bool {
    'attempt: loop {
        let mut i = 0;
        while i < count() {
            let code = run(i);
            if code != 0 {
                if retry(code) {
                    continue 'attempt;
                }
                return false;
            }
            i += 1;
        }
        return true;
    }
}

unsafe fn load_steps(asset: Ptr, path: Ptr, flags: u32) -> bool {
    unsafe {
        let loader = Loader(ffi::asset_new_loader(asset));
        assert!(!loader.0.is_null(), "missing loader for registered asset");
        ffi::asset_loader_base_initialize(loader.0, path, flags, asset);
        steps(
            || ffi::asset_loader_base_get_asset_load_step_count(loader.0),
            |i| ffi::asset_loader_base_do_load_step(loader.0, i),
            |err| display_error(loader.0, view::characters(path).first, err),
        )
    }
}

unsafe fn obtain(manager: Ptr, input: Ptr, flags: u32, hold: u32, factory: &Factory) -> Ptr {
    unsafe {
        crate::job::check("AssetManager::LoadSync");
        let storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = storage.create(|dst| {
            sanitize_path(dst, input);
        });
        let c_path = view::characters(path).first;
        let name = CStr::from_ptr(c_path.cast());
        if name.to_bytes().len() >= PATH_SIZE {
            eprintln!("Asset path exceeds the {PATH_SIZE}-byte table entry");
            return NULL;
        }
        let at = allocate(manager, path, name.to_bytes(), flags, factory);
        let row = index::entry(manager, at);
        index::hold(manager, at, hold);
        let asset = (*row).asset;
        if (*row).state == LOADED {
            return asset;
        }
        if (*row).state == FAILED {
            return NULL;
        }
        let id = (*row).id;
        let Some(_request) = Request::enter(manager, id) else {
            eprintln!("Circular asset load at {name:?}");
            return NULL;
        };

        let locate = || {
            let n = index::count(manager);
            if at < n && (*index::entry(manager, at)).id == id {
                return Some(index::entry(manager, at));
            }
            let moved = asset_manager_get_asset(manager, id) as usize;
            (moved < n).then(|| index::entry(manager, moved))
        };
        while let Some(entry) = locate() {
            match (*entry).state {
                LOADING => asset_manager_update(manager),
                LOADED => return (*entry).asset,
                FAILED => return NULL,
                UNLOADED => {
                    (*entry).state = LOADING;
                    let success = load_steps(asset, path, flags);
                    if let Some(entry) = locate() {
                        (*entry).modified = modified(c_path);
                        // A second reference to a missing dependency must not
                        // expose a half-initialized asset after Continue.
                        (*entry).state = if success { LOADED } else { FAILED };
                        if success {
                            return asset;
                        }
                    }
                    return NULL;
                }
                _ => break,
            }
        }
        eprintln!("Lost asset {name:?} during synchronous loading");
        NULL
    }
}

/// The editor performs two passes over animation assets. Changes to
/// character definitions can bring new animation dependencies into scope.
pub(crate) unsafe fn reload_changes(manager: Ptr) {
    use crate::asset::asset as data;
    // See Asset::path_ and Path in the game SDK. Offsets and sizes
    // are verified by the asset and filesystem layout checks.
    const ASSET_PATH: usize = 16;
    const DATA_MOD_AND_ABSOLUTE: i32 = 1 | 4 | 8;
    unsafe {
        for (factory, reload) in [
            (
                &attack::KIND,
                data::attacks::attack_reload as unsafe extern "C" fn(Ptr),
            ),
            (&reaction::KIND, data::reactions::reaction_reload),
            (
                &synced_animation_group::KIND,
                data::syncedanimation::synced_animation_group_reload,
            ),
            (&animation::KIND, data::animation::animation_reload),
            (&sound_group::KIND, data::soundgroup::sound_group_reload),
            (
                &particle_type::KIND,
                data::particletype::particle_type_reload,
            ),
            (&material::KIND, data::material::material_reload),
            (&character::KIND, data::character::character_reload),
            (&animation::KIND, data::animation::animation_reload),
            (&item::KIND, data::item::item_reload),
        ] {
            index::refresh(
                manager,
                factory.kind,
                |asset| {
                    // Asset::path_ may differ from the cache key for fallbacks.
                    let input = asset.add(ASSET_PATH);
                    if view::characters(input).len() >= PATH_SIZE as u64 {
                        return None;
                    }
                    let path = std::pin::pin!(Storage::<4108>::new(None));
                    let resolved = path.create(|p| {
                        crate::internal::filesystem::find_file_path(
                            p,
                            input,
                            DATA_MOD_AND_ABSOLUTE,
                            false,
                        );
                    });
                    Some(modified(crate::internal::path::full(resolved)))
                },
                |asset| reload(asset),
            );
        }
    }
}

// Each reference is an interface word and a retained asset. Calls from
// scripts or SDK holders can drop the value in place or delete the handle.
macro_rules! reference {
    ($id:literal,$kind:literal) => {
        crate::class::derived_class!(concat!("8AssetRefI",$id,"E"), "12AssetRefBase";
            finish,delete,asset_type
        );
        unsafe extern "C" fn asset_type(_:Ptr)->u32 { $kind }
        unsafe extern "C" fn finish(p:Ptr) {unsafe{ assetref::clear(p) }}
        unsafe extern "C" fn delete(p:Ptr) {
            unsafe{
                finish(p);
                crate::view::allocations::delete_scalar::<16>(p);
            }
        }
        pub(crate) unsafe fn init(dst: Ptr) {
            unsafe {
                dst.cast::<*const ()>().write(VIRTUALS);
                dst.add(8).cast::<Ptr>().write(NULL);
            }
        }
    }
}

macro_rules! factory {
    ($module:ident, $id:literal, $size:literal, $kind:literal, $name:literal, $warns:literal) => {
        pub(crate) mod $module {
            use super::*;
            reference!($id, $kind);
            pub(super) static KIND: Factory = Factory {
                construct,
                name: $name,
                warns: $warns,
                kind: $kind,
            };
            unsafe fn construct(manager: Ptr, id: u32) -> Ptr {
                unsafe extern "C" {
                    #[link_name=concat!("_ZN",$id,"C1EP12AssetManagerj")]
                    fn construct_at(asset: Ptr, manager: Ptr, id: u32);
                }
                unsafe {
                    let p = crate::view::allocations::new_scalar::<$size>();
                    construct_at(p, manager, id);
                    p
                }
            }
            pub(crate) unsafe fn open(dst: Ptr, manager: Ptr, input: Ptr) {
                unsafe { with_options(dst, manager, input, 0, 0) }
            }
            pub(crate) unsafe fn with_options(
                dst: Ptr,
                manager: Ptr,
                input: Ptr,
                flags: u32,
                hold: u32,
            ) {
                unsafe {
                    let asset = obtain(manager, input, flags, hold, &KIND);
                    init(dst);
                    assetref::retain_into_empty(dst, asset);
                }
            }
            pub(crate) unsafe fn copy(dst: Ptr, other: Ptr) {
                unsafe {
                    init(dst);
                    assetref::retain_into_empty(dst, assetref::get(other));
                }
            }
        }
    };
}

factory!(actor_file, "9ActorFile", 128, 15, c"ACTOR_FILE_ASSET", true);
factory!(
    ambient_sound,
    "12AmbientSound",
    104,
    14,
    c"AMBIENT_SOUND_ASSET",
    true
);
factory!(animation, "9Animation", 96, 3, c"ANIMATION_ASSET", true);
factory!(
    animation_effect,
    "15AnimationEffect",
    120,
    8,
    c"ANIMATION_EFFECT_ASSET",
    true
);
factory!(
    attachment,
    "10Attachment",
    128,
    23,
    c"ATTACHMENT_ASSET",
    true
);
factory!(attack, "6Attack", 448, 6, c"ATTACK_ASSET", true);
factory!(
    average_color,
    "12AverageColor",
    80,
    21,
    c"AVERAGE_COLOR_ASSET",
    true
);
factory!(character, "9Character", 712, 10, c"CHARACTER_ASSET", true);
factory!(decal_file, "9DecalFile", 160, 12, c"DECAL_FILE_ASSET", true);
factory!(fzx_asset, "8FZXAsset", 88, 22, c"FZX_ASSET", true);
factory!(
    file_hash_asset,
    "13FileHashAsset",
    80,
    28,
    c"FILE_HASH_ASSET",
    false
);
factory!(
    hotspot_file,
    "11HotspotFile",
    128,
    13,
    c"HOTSPOT_FILE_ASSET",
    true
);
factory!(
    image_sampler,
    "12ImageSampler",
    104,
    18,
    c"IMAGE_SAMPLER_ASSET",
    true
);
factory!(item, "4Item", 968, 16, c"ITEM_ASSET", true);
factory!(
    level_info_asset,
    "14LevelInfoAsset",
    352,
    27,
    c"LEVEL_INFO_ASSET",
    false
);
factory!(level_set, "8LevelSet", 88, 17, c"LEVEL_SET_ASSET", true);
factory!(
    lip_sync_file,
    "11LipSyncFile",
    96,
    24,
    c"LIP_SYNC_FILE_ASSET",
    true
);
factory!(material, "8Material", 232, 5, c"MATERIAL_ASSET", true);
factory!(
    object_file,
    "10ObjectFile",
    824,
    4,
    c"OBJECT_FILE_ASSET",
    true
);
factory!(
    particle_type,
    "12ParticleType",
    800,
    20,
    c"PARTICLE_TYPE_ASSET",
    true
);
factory!(reaction, "8Reaction", 88, 11, c"REACTION_ASSET", true);
factory!(
    skeleton_asset,
    "13SkeletonAsset",
    440,
    1,
    c"SKELETON_ASSET",
    true
);
factory!(
    sound_group,
    "10SoundGroup",
    112,
    19,
    c"SOUND_GROUP_ASSET",
    true
);
factory!(
    sound_group_info,
    "14SoundGroupInfo",
    72,
    9,
    c"SOUND_GROUP_INFO_ASSET",
    true
);
factory!(
    synced_animation_group,
    "20SyncedAnimationGroup",
    120,
    2,
    c"SYNCED_ANIMATION_GROUP_ASSET",
    true
);
factory!(
    texture_asset,
    "12TextureAsset",
    64,
    26,
    c"TEXTURE_ASSET",
    true
);
factory!(
    texture_dummy,
    "12TextureDummy",
    56,
    25,
    c"TEXTURE_DUMMY_ASSET",
    true
);
factory!(voice_file, "9VoiceFile", 136, 7, c"VOICE_FILE_ASSET", true);

pub(crate) mod animation_asset {
    use super::*;
    reference!("14AnimationAsset", 3);
    pub(crate) unsafe fn acquire(dst: Ptr, asset: Ptr) {
        unsafe {
            init(dst);
            assetref::retain_into_empty(dst, asset);
        }
    }
    pub(crate) unsafe fn copy(dst: Ptr, other: Ptr) {
        unsafe { acquire(dst, assetref::get(other)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_dependency_rejected_only_while_loading_on_same_stack() {
        let mut m = [0u8; 2];
        let asset_manager = m.as_mut_ptr();
        let other = asset_manager.wrapping_add(1);
        let one = Request::enter(asset_manager, 77).unwrap();
        let two = Request::enter(asset_manager, 32).unwrap();
        assert!(Request::enter(asset_manager, 77).is_none());
        assert!(Request::enter(other, 77).is_some());
        drop(two);
        assert!(Request::enter(asset_manager, 32).is_some());
        drop(one);
        assert!(Request::enter(asset_manager, 77).is_some());
        LOADING_STACK.with_borrow(|stack| assert!(stack.is_empty()));
    }

    #[test]
    fn retry_runs_from_step_zero_and_continue_returns_no_asset() {
        let mut calls = vec![];
        let mut failures = vec![];
        assert!(steps(
            || 3,
            |i| {
                calls.push(i);
                if calls.len() == 2 { 7 } else { 0 }
            },
            |err| {
                failures.push(err);
                true
            }
        ));
        assert_eq!(calls, [0, 1, 0, 1, 2]);
        assert_eq!(failures, [7]);
        calls.clear();
        assert!(!steps(
            || 2,
            |i| {
                calls.push(i);
                17
            },
            |err| {
                assert_eq!(err, 17);
                false
            }
        ));
        assert_eq!(calls, [0]);
        assert!(steps(|| 0, |_| panic!(), |_| panic!()));
    }
}

pub(crate) mod checks;
