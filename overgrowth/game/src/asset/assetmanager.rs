//! Asset/assetmanager from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: assetmanager.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/assetmanager.rs"]
mod ffi;
pub(crate) mod index;
mod loading;
pub(crate) mod sync;
use super::assetmanagerthreadhandler as workers;
use crate::{NULL, Ptr, Storage, array_element, c_text, view};

const ASSET_MANAGER_LOAD_WARNING_ACTIVATED: usize = 0;
const ASSET_MANAGER_LOAD_WARNING_INSTANCES: usize = 296;
const ASSET_MANAGER_ASSET_ID_COUNTER: usize = 352;
const ASSET_MANAGER_ASSET_LIST: usize = 360;
const ASSET_MANAGER_ASSET_LIST_COUNT: usize = 368;
const ASSET_MANAGER_ASSET_LIST_SIZE: usize = 376;
const ASSET_MANAGER_LOAD_ID_COUNTER: usize = 384;
const ASSET_MANAGER_LOADING_INSTANCES: usize = 392;
const ASSET_MANAGER_IO_THREAD_MANAGER: usize = 416;
const ASSET_MANAGER_LOADING_THREAD_MANAGER: usize = 512;
const ASSET_MANAGER_ASSET_WARNING_COUNT: usize = 736;
const ASSET_MANAGER_ASSET_HOLD_COUNT: usize = 740;
const ASSET_MANAGER_ASSET_TYPE_COUNT: usize = 608;
const ASSET_INSTANCE_COUNTER_COUNT: usize = 12;
const ASSET_INSTANCE_COUNTER_HOLD_LOAD_MASK: usize = 4;
const ASSET_INSTANCE_COUNTER_DEALLOCATE_ATTEMPTS: usize = 24;
const ASSET_INSTANCE_COUNTER_ASSET: usize = 40;
const ASSET_INSTANCE_COUNTER_LOAD_STATE: usize = 48;
const ASSET_INSTANCE_COUNTER_REL_NAME: usize = 52;
const ASSET_INSTANCE_COUNTER_LOAD_FLAGS: usize = 8;
const ASSET_INSTANCE_COUNTER_ID: usize = 0;
const ASSET_INSTANCE_COUNTER_LOAD_WARNING: usize = 2100;
const ASSET_INSTANCE_COUNTER_TYPE: usize = 28;
const ASSET_OWNER: usize = 48;
const ASSET_MANAGER_LOAD_WARNING_MODE_NAME: usize = 1;
const ASSET_MANAGER_LOAD_WARNING_LEVEL_NAME: usize = 33;
const ASSET_LOAD_WARNING_PARSER_ASSET_WARNINGS: usize = 8;
const ASSET_TYPE_FINAL: u32 = 29u32;
const FATAL: u32 = 32u32;
const INFO: u32 = 4u32;
const WARNING: u32 = 8u32;
const SKELETON_ASSET: u32 = 1u32;
const SYNCED_ANIMATION_GROUP_ASSET: u32 = 2u32;
const ANIMATION_ASSET: u32 = 3u32;
const OBJECT_FILE_ASSET: u32 = 4u32;
const MATERIAL_ASSET: u32 = 5u32;
const ATTACK_ASSET: u32 = 6u32;
const VOICE_FILE_ASSET: u32 = 7u32;
const SOUND_GROUP_INFO_ASSET: u32 = 9u32;
const CHARACTER_ASSET: u32 = 10u32;
const REACTION_ASSET: u32 = 11u32;
const DECAL_FILE_ASSET: u32 = 12u32;
const HOTSPOT_FILE_ASSET: u32 = 13u32;
const AMBIENT_SOUND_ASSET: u32 = 14u32;
const ACTOR_FILE_ASSET: u32 = 15u32;
const ITEM_ASSET: u32 = 16u32;
const LEVEL_SET_ASSET: u32 = 17u32;
const IMAGE_SAMPLER_ASSET: u32 = 18u32;
const SOUND_GROUP_ASSET: u32 = 19u32;
const PARTICLE_TYPE_ASSET: u32 = 20u32;
const AVERAGE_COLOR_ASSET: u32 = 21u32;
const FZX_ASSET: u32 = 22u32;
const ATTACHMENT_ASSET: u32 = 23u32;
const LIP_SYNC_FILE_ASSET: u32 = 24u32;
const TEXTURE_DUMMY_ASSET: u32 = 25u32;
const TEXTURE_ASSET: u32 = 26u32;
const LEVEL_INFO_ASSET: u32 = 27u32;
const FILE_HASH_ASSET: u32 = 28u32;
const UNKNOWN: u32 = 0u32;
const ERROR: u32 = 16u32;
const OK_CANCEL_RETRY: u32 = 0u32;
const RETRY: u32 = 0u32;
const ASSET_LOADER_DISK_IO: u32 = 0u32;
const ASSET_LOADER_ASYNC_JOB: u32 = 1u32;
const ASSET_LOADER_SYNC_JOB: u32 = 2u32;
const ASSET_LOADING_LOADED: u32 = 2u32;

// AssetManager::AssetManager
pub(crate) unsafe extern "C" fn initialize_asset_manager_asset_manager(this: Ptr) {
    unsafe {
        *this
            .add(ASSET_MANAGER_LOAD_WARNING_ACTIVATED)
            .cast::<bool>() = false;
        ffi::init_asset_load_warning_parser(this.add(ASSET_MANAGER_LOAD_WARNING_INSTANCES));
        *this.add(ASSET_MANAGER_ASSET_ID_COUNTER).cast::<u32>() = 1i32 as u32;
        *this.add(ASSET_MANAGER_ASSET_LIST).cast::<Ptr>() = NULL;
        *this.add(ASSET_MANAGER_ASSET_LIST_COUNT).cast::<u64>() = 0i32 as u64;
        *this.add(ASSET_MANAGER_ASSET_LIST_SIZE).cast::<u64>() = 0i32 as u64;
        *this.add(ASSET_MANAGER_LOAD_ID_COUNTER).cast::<u32>() = 1i32 as u32;
        loading::init(this.add(ASSET_MANAGER_LOADING_INSTANCES));
        workers::init(this.add(ASSET_MANAGER_IO_THREAD_MANAGER));
        workers::init(this.add(ASSET_MANAGER_LOADING_THREAD_MANAGER));
        *this.add(ASSET_MANAGER_ASSET_WARNING_COUNT).cast::<i32>() = 0i32;
        *this.add(ASSET_MANAGER_ASSET_HOLD_COUNT).cast::<i32>() = 0i32;
        if !((ASSET_TYPE_FINAL as i32) < 32i32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"assetmanager.cpp", 84)
                    .bytes(b"Failed assert \x22(int)ASSET_TYPE_FINAL < MAX_ASSET_TYPE_COUNT\x22")
                    .newline();
            }
        }
        ffi::memset(
            this.add(ASSET_MANAGER_ASSET_TYPE_COUNT),
            0i32,
            4u64.wrapping_mul(32i32 as u64),
        );
    }
}

// AssetManager::~AssetManager
pub(crate) unsafe extern "C" fn destroy_asset_manager_asset_manager(this: Ptr) {
    unsafe {
        workers::close(this.add(ASSET_MANAGER_IO_THREAD_MANAGER));
        workers::close(this.add(ASSET_MANAGER_LOADING_THREAD_MANAGER));
        loading::cancel_pending(this.add(ASSET_MANAGER_LOADING_INSTANCES));
        ffi::free(*this.add(ASSET_MANAGER_ASSET_LIST).cast::<Ptr>());
        *this.add(ASSET_MANAGER_ASSET_LIST).cast::<Ptr>() = NULL;
        *this.add(ASSET_MANAGER_ASSET_LIST_COUNT).cast::<u64>() = 0i32 as u64;
        *this.add(ASSET_MANAGER_ASSET_LIST_SIZE).cast::<u64>() = 0;
        ffi::asset_load_warning_parser_clear(this.add(ASSET_MANAGER_LOAD_WARNING_INSTANCES));
    }
}

// AssetManager::Initialize
pub(crate) unsafe extern "C" fn asset_manager_initialize(_this: Ptr) {
    {}
}

// AssetManager::UnloadUnreferenced
pub(crate) unsafe extern "C" fn asset_manager_unload_unreferenced(
    this: Ptr,
    limit: i32,
    required_attempts: u32,
) -> bool {
    unsafe {
        let mut removed = 0;
        // Last to first, so moving later slots cannot skip older entries.
        for i in (0..index::count(this)).rev() {
            if i >= index::count(this) {
                continue;
            }
            let row = index::entry(this, i);
            if !index::can_evict(row, required_attempts) {
                continue;
            }
            let (id, asset, flags) = ((*row).id, (*row).asset, (*row).flags);
            let path = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let name = path.create(|dst| {
                ffi::init_basic_string(dst, (&raw mut (*row).path).cast());
            });
            let loader = ffi::asset_new_loader(asset);
            ffi::asset_loader_base_initialize(loader, name, flags, asset);
            let mut step = 0;
            while step < ffi::asset_loader_base_get_asset_unload_step_count(loader) {
                ffi::asset_loader_base_do_unload_step(loader, step as i32);
                step += 1;
            }
            ffi::delete_asset_loader_base(loader);
            asset_manager_deallocate_asset(this, id, i as u32);
            removed += 1;
            if limit > 0 && removed >= limit {
                break;
            }
        }
        removed != 0
    }
}

// AssetManager::GetAsset
pub(crate) unsafe extern "C" fn asset_manager_get_asset(this: Ptr, asset_id: u32) -> u32 {
    unsafe { index::locate(this, asset_id, 0).map_or(u32::MAX, |at| at as u32) }
}

// AssetManager::DeallocateAsset
pub(crate) unsafe extern "C" fn asset_manager_deallocate_asset(
    this: Ptr,
    asset_id: u32,
    starting_id: u32,
) {
    unsafe {
        let Some(at) = index::locate(this, asset_id, starting_id as usize) else {
            return;
        };
        let row = index::entry(this, at);
        let kind = (*row).kind;
        if (*row).warning {
            *this.add(ASSET_MANAGER_ASSET_WARNING_COUNT).cast::<i32>() -= 1;
        }
        if (*row).hold != 0 {
            *this.add(ASSET_MANAGER_ASSET_HOLD_COUNT).cast::<i32>() -= 1;
        }
        ffi::delete_asset((*row).asset);
        *this
            .add(ASSET_MANAGER_ASSET_TYPE_COUNT)
            .cast::<i32>()
            .add(kind as usize) -= 1;
        index::remove_slot(this, at);
    }
}

// AssetManager::Dispose
pub(crate) unsafe extern "C" fn asset_manager_dispose(this: Ptr) {
    unsafe {
        workers::close(this.add(ASSET_MANAGER_IO_THREAD_MANAGER));
        workers::close(this.add(ASSET_MANAGER_LOADING_THREAD_MANAGER));
        loading::cancel_pending(this.add(ASSET_MANAGER_LOADING_INSTANCES));
        ffi::asset_manager_dump_load_warning_data(this, c_text(c"asset_manager_warnings.xml"));
        {
            crate::logging::Line::new(INFO, b"__", b"assetmanager.cpp", 169)
                .bytes(b"Releasing hold on all preloaded assets")
                .newline();
        }
        ffi::asset_manager_release_asset_hold_load(this, 1u64.wrapping_shr(0i32 as u32) as u32);
        {
            crate::logging::Line::new(INFO, b"__", b"assetmanager.cpp", 171)
                .bytes(b"Disposing asset manager")
                .newline();
        }
        while ffi::asset_manager_unload_unreferenced(this, 0i32, 0i32 as u32) {}
        if *this.add(ASSET_MANAGER_ASSET_LIST_COUNT).cast::<u64>() > (0i32 as u64) {
            {
                crate::logging::Line::new(WARNING, b"__", b"assetmanager.cpp", 176)
                    .bytes(b"Following assets are still loaded after assetmanager is called for disposal")
                    .newline();
            }
            {
                let mut i: u32 = 0i32 as u32;
                while (i as u64) < *this.add(ASSET_MANAGER_ASSET_LIST_COUNT).cast::<u64>() {
                    {
                        {
                            crate::logging::Line::new(WARNING, b"__", b"assetmanager.cpp", 179)
                                .bytes(b"References: ")
                                .number(
                                    ((array_element::<2104>(
                                        *this.add(ASSET_MANAGER_ASSET_LIST).cast::<Ptr>(),
                                        i as isize,
                                    ))
                                    .add(ASSET_INSTANCE_COUNTER_COUNT))
                                    .cast::<u16>()
                                    .read(),
                                )
                                .bytes(b" path: ")
                                .c_string(
                                    (array_element::<2104>(
                                        *this.add(ASSET_MANAGER_ASSET_LIST).cast::<Ptr>(),
                                        i as isize,
                                    ))
                                    .add(ASSET_INSTANCE_COUNTER_REL_NAME),
                                )
                                .newline();
                        }
                    }
                    i = i.wrapping_add(1u32);
                }
            }
            {
                crate::logging::Line::new(WARNING, b"__", b"assetmanager.cpp", 183)
                    .bytes(b"Marking them as orphans")
                    .newline();
            }
            {
                let mut i_2: u32 = 0i32 as u32;
                while (i_2 as u64) < *this.add(ASSET_MANAGER_ASSET_LIST_COUNT).cast::<u64>() {
                    {
                        *((*((array_element::<2104>(
                            *this.add(ASSET_MANAGER_ASSET_LIST).cast::<Ptr>(),
                            i_2 as isize,
                        ))
                        .add(ASSET_INSTANCE_COUNTER_ASSET))
                        .cast::<Ptr>())
                        .add(ASSET_OWNER))
                        .cast::<Ptr>() = NULL;
                    }
                    i_2 = i_2.wrapping_add(1u32);
                }
            }
        }
    }
}

// GetNextAssetListSize
pub(crate) unsafe extern "C" fn get_next_asset_list_size(current_size: u64) -> u64 {
    current_size.wrapping_add(1024i32 as u64)
}

// AssetManager::ReallocAssetInstanceCounter
pub(crate) unsafe extern "C" fn asset_manager_realloc_asset_instance_counter(
    this: Ptr,
    new_size: u64,
) {
    unsafe {
        let bytes = new_size
            .checked_mul(size_of::<index::Entry>() as u64)
            .filter(|n| *n <= isize::MAX as u64)
            .expect("asset table size");
        let dst = this.add(ASSET_MANAGER_ASSET_LIST).cast::<Ptr>();
        let new = ffi::realloc(dst.read(), bytes);
        if new.is_null() && bytes != 0 {
            std::alloc::handle_alloc_error(
                std::alloc::Layout::array::<index::Entry>(new_size as usize).unwrap(),
            );
        }
        dst.write(new);
        this.add(ASSET_MANAGER_ASSET_LIST_SIZE)
            .cast::<u64>()
            .write(new_size);
    }
}

// AssetManager::IncrementAsset
pub(crate) unsafe extern "C" fn asset_manager_increment_asset(this: Ptr, asset_id: u32) {
    unsafe {
        crate::job::check("an asset reference");
        index::adjust(this, asset_id, true);
    }
}

// AssetManager::DecrementAsset
pub(crate) unsafe extern "C" fn asset_manager_decrement_asset(this: Ptr, asset_id: u32) {
    unsafe {
        crate::job::check("an asset reference");
        index::adjust(this, asset_id, false);
    }
}

// AssetManager::LoadSync
pub(crate) unsafe extern "C" fn asset_manager_load_sync(
    this: Ptr,
    type_value: u32,
    str_value: Ptr,
    load_flags: u32,
    hold_load_mask: u32,
) {
    unsafe {
        {
            match type_value as i32 {
                key if key == (SKELETON_ASSET as i32) => {
                    let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                    tmp.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (SYNCED_ANIMATION_GROUP_ASSET as i32) => {
                    let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                    tmp_2.create(|dst| {
                        ffi::asset_manager_load_sync_2(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (ANIMATION_ASSET as i32) => {
                    let tmp_3 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                    tmp_3.create(|dst| {
                        ffi::asset_manager_load_sync_3(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (OBJECT_FILE_ASSET as i32) => {
                    let tmp_4 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
                    tmp_4.create(|dst| {
                        ffi::asset_manager_load_sync_4(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (MATERIAL_ASSET as i32) => {
                    let tmp_5 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_5)));
                    tmp_5.create(|dst| {
                        ffi::asset_manager_load_sync_5(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (ATTACK_ASSET as i32) => {
                    let tmp_6 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_6)));
                    tmp_6.create(|dst| {
                        ffi::asset_manager_load_sync_6(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (VOICE_FILE_ASSET as i32) => {
                    let tmp_7 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_7)));
                    tmp_7.create(|dst| {
                        ffi::asset_manager_load_sync_7(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (SOUND_GROUP_INFO_ASSET as i32) => {
                    let tmp_8 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_8)));
                    tmp_8.create(|dst| {
                        ffi::asset_manager_load_sync_8(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (CHARACTER_ASSET as i32) => {
                    let tmp_9 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_9)));
                    tmp_9.create(|dst| {
                        ffi::asset_manager_load_sync_9(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (REACTION_ASSET as i32) => {
                    let tmp_10 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_10)));
                    tmp_10.create(|dst| {
                        ffi::asset_manager_load_sync_10(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (DECAL_FILE_ASSET as i32) => {
                    let tmp_11 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_11)));
                    tmp_11.create(|dst| {
                        ffi::asset_manager_load_sync_11(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (HOTSPOT_FILE_ASSET as i32) => {
                    let tmp_12 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_12)));
                    tmp_12.create(|dst| {
                        ffi::asset_manager_load_sync_12(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (AMBIENT_SOUND_ASSET as i32) => {
                    let tmp_13 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_13)));
                    tmp_13.create(|dst| {
                        ffi::asset_manager_load_sync_13(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (ACTOR_FILE_ASSET as i32) => {
                    let tmp_14 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_14)));
                    tmp_14.create(|dst| {
                        ffi::asset_manager_load_sync_14(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (ITEM_ASSET as i32) => {
                    let tmp_15 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_15)));
                    tmp_15.create(|dst| {
                        ffi::asset_manager_load_sync_15(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (LEVEL_SET_ASSET as i32) => {
                    let tmp_16 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_16)));
                    tmp_16.create(|dst| {
                        ffi::asset_manager_load_sync_16(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (IMAGE_SAMPLER_ASSET as i32) => {
                    let tmp_17 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_17)));
                    tmp_17.create(|dst| {
                        ffi::asset_manager_load_sync_17(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (SOUND_GROUP_ASSET as i32) => {
                    let tmp_18 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_18)));
                    tmp_18.create(|dst| {
                        ffi::asset_manager_load_sync_18(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (PARTICLE_TYPE_ASSET as i32) => {
                    let tmp_19 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_19)));
                    tmp_19.create(|dst| {
                        ffi::asset_manager_load_sync_19(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (AVERAGE_COLOR_ASSET as i32) => {
                    let tmp_20 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_20)));
                    tmp_20.create(|dst| {
                        ffi::asset_manager_load_sync_20(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (FZX_ASSET as i32) => {
                    let tmp_21 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_21)));
                    tmp_21.create(|dst| {
                        ffi::asset_manager_load_sync_21(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (ATTACHMENT_ASSET as i32) => {
                    let tmp_22 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_22)));
                    tmp_22.create(|dst| {
                        ffi::asset_manager_load_sync_22(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (LIP_SYNC_FILE_ASSET as i32) => {
                    let tmp_23 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_23)));
                    tmp_23.create(|dst| {
                        ffi::asset_manager_load_sync_23(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (TEXTURE_DUMMY_ASSET as i32) => {
                    let tmp_24 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_24)));
                    tmp_24.create(|dst| {
                        ffi::asset_manager_load_sync_24(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (TEXTURE_ASSET as i32) => {
                    let tmp_25 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_25)));
                    tmp_25.create(|dst| {
                        ffi::asset_manager_load_sync_25(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (LEVEL_INFO_ASSET as i32) => {
                    let tmp_26 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_26)));
                    tmp_26.create(|dst| {
                        ffi::asset_manager_load_sync_26(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (FILE_HASH_ASSET as i32) => {
                    let tmp_27 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_27)));
                    tmp_27.create(|dst| {
                        ffi::asset_manager_load_sync_27(
                            dst,
                            this,
                            str_value,
                            load_flags,
                            hold_load_mask,
                        );
                    });
                }
                key if key == (UNKNOWN as i32) => {
                    crate::logging::Line::new(ERROR, b"__", b"assetmanager.cpp", 314)
                        .bytes(b"Cannot load UNKNOWN asset type")
                        .newline();
                }
                key if key == (ASSET_TYPE_FINAL as i32) => {
                    crate::logging::Line::new(ERROR, b"__", b"assetmanager.cpp", 317)
                        .bytes(b"Cannot load ASSET_TYPE_FINAL, it's not an actual asset type, just a marker in the enum")
                        .newline();
                }
                _ => {}
            }
        }
    }
}

// AssetManager::Update
pub(crate) unsafe extern "C" fn asset_manager_update(this: Ptr) {
    unsafe {
        ffi::asset_manager_unload_unreferenced(this, 1i32, 60i32.wrapping_mul(20i32) as u32);
        loading::update(this);
    }
}

// AssetManager::ReleaseAssetHoldLoad
pub(crate) unsafe extern "C" fn asset_manager_release_asset_hold_load(
    this: Ptr,
    hold_load_mask: u32,
) {
    unsafe {
        index::release(this, hold_load_mask);
    }
}

// AssetManager::SetLoadWarningMode
pub(crate) unsafe extern "C" fn asset_manager_set_load_warning_mode(
    this: Ptr,
    val: bool,
    mode_name: Ptr,
    level_name: Ptr,
) {
    unsafe {
        *this
            .add(ASSET_MANAGER_LOAD_WARNING_ACTIVATED)
            .cast::<bool>() = val;
        ffi::strscpy(
            this.add(ASSET_MANAGER_LOAD_WARNING_MODE_NAME),
            mode_name,
            32i32 as u64,
        );
        ffi::strscpy(
            this.add(ASSET_MANAGER_LOAD_WARNING_LEVEL_NAME),
            level_name,
            256i32 as u64,
        );
    }
}

// AssetManager::DumpLoadWarningData
pub(crate) unsafe extern "C" fn asset_manager_dump_load_warning_data(this: Ptr, destination: Ptr) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"assetmanager.cpp", 434)
                .bytes(b"Dumping asset manager warning data to ")
                .c_string(destination)
                .newline();
        }
        if ffi::set_size(
            this.add(ASSET_MANAGER_LOAD_WARNING_INSTANCES)
                .add(ASSET_LOAD_WARNING_PARSER_ASSET_WARNINGS),
        ) > (0i32 as u64)
        {
            let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let path = {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                path_storage.create(|dst| {
                    ffi::assemble_path(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                        }),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, destination);
                        }),
                    );
                })
            };
            if ffi::check_file_access(view::characters(path).first) {
                ffi::asset_load_warning_parser_load(
                    this.add(ASSET_MANAGER_LOAD_WARNING_INSTANCES),
                    path,
                );
            }
            ffi::asset_load_warning_parser_save(
                this.add(ASSET_MANAGER_LOAD_WARNING_INSTANCES),
                path,
            );
            ffi::asset_load_warning_parser_clear(this.add(ASSET_MANAGER_LOAD_WARNING_INSTANCES));
        }
    }
}

// AssetManager::GetLoadedAssetCount
pub(crate) unsafe extern "C" fn asset_manager_get_loaded_asset_count(this: Ptr) -> u64 {
    unsafe { *this.add(ASSET_MANAGER_ASSET_LIST_COUNT).cast::<u64>() }
}

// AssetManager::GetAssetTypeCount
pub(crate) unsafe extern "C" fn asset_manager_get_asset_type_count(this: Ptr, asset: u32) -> i32 {
    unsafe {
        *(array_element::<4>(
            this.add(ASSET_MANAGER_ASSET_TYPE_COUNT),
            (asset as i32) as isize,
        ))
        .cast::<i32>()
    }
}

// AssetManager::GetAssetWarningCount
pub(crate) unsafe extern "C" fn asset_manager_get_asset_warning_count(this: Ptr) -> i32 {
    unsafe { *this.add(ASSET_MANAGER_ASSET_WARNING_COUNT).cast::<i32>() }
}

// AssetManager::GetAssetHoldCount
pub(crate) unsafe extern "C" fn asset_manager_get_asset_hold_count(this: Ptr) -> i32 {
    unsafe { *this.add(ASSET_MANAGER_ASSET_HOLD_COUNT).cast::<i32>() }
}

// AssetManager::GetAssetName
pub(crate) unsafe extern "C" fn asset_manager_get_asset_name(this: Ptr, index: u32) -> Ptr {
    unsafe {
        if (index as usize) < index::count(this) {
            (&raw mut (*index::entry(this, index as usize)).path).cast()
        } else {
            c_text(c"")
        }
    }
}

// AssetManager::GetAssetType
pub(crate) unsafe extern "C" fn asset_manager_get_asset_type(this: Ptr, index: u32) -> u32 {
    unsafe {
        if (index as usize) < index::count(this) {
            (*index::entry(this, index as usize)).kind
        } else {
            0
        }
    }
}

// AssetManager::GetAssetHoldFlags
pub(crate) unsafe extern "C" fn asset_manager_get_asset_hold_flags(this: Ptr, index: u32) -> u32 {
    unsafe {
        if (index as usize) < index::count(this) {
            (*index::entry(this, index as usize)).hold
        } else {
            0
        }
    }
}

// AssetManager::GetAssetRefCount
pub(crate) unsafe extern "C" fn asset_manager_get_asset_ref_count(this: Ptr, index: u32) -> u16 {
    unsafe {
        if (index as usize) < index::count(this) {
            (*index::entry(this, index as usize)).count
        } else {
            0
        }
    }
}

// AssetManager::GetAssetLoadWarning
pub(crate) unsafe extern "C" fn asset_manager_get_asset_load_warning(
    this: Ptr,
    index: u32,
) -> bool {
    unsafe {
        if (index as usize) < index::count(this) {
            (*index::entry(this, index as usize)).warning
        } else {
            false
        }
    }
}
