//! Process-local catalog. Only the list of installed mods owns instances.
//! References from menus and activation callbacks never own an instance.
//! Source/Internal/modloading.h, Copyright 2022 Wolfire Games LLC.
//! SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::view::{
    allocations,
    nodes::{Field, Ordered, Strings, Text},
    records::{WIDE, assets},
};

const BYTES: usize = 9208;
pub(super) unsafe fn initialize_instance(this: Ptr) {
    unsafe {
        this.write_bytes(0, BYTES);
        ffi::init_session_contract(this.add(MOD_INSTANCE_SESSION));
        copy_bytes(
            ffi::global_k_validity_unloaded(),
            this.add(MOD_INSTANCE_VALID),
            16,
        );
        *this.add(MOD_INSTANCE_ACTIVE).cast::<bool>() = false;
        this.add(MOD_INSTANCE_SID).cast::<i32>().write({
            let place = ffi::global_sid_counter();
            let previous = *place.cast::<i32>();
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            previous
        });
        init_empty_id(this.add(MOD_INSTANCE_UGC_ID));
        ffi::init_vector_2(this.add(MOD_INSTANCE_INVALID_ITEM_PATHS));
        *this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() = MOD_SOURCE_LOCAL_MOD_FOLDER;
        ffi::init_basic_string(this.add(MOD_INSTANCE_PATH));
        ffi::init_fixed_string_4(this.add(MOD_INSTANCE_ID));
        ffi::init_fixed_string_3(this.add(MOD_INSTANCE_NAME));
        ffi::init_fixed_string_4(this.add(MOD_INSTANCE_CATEGORY));
        ffi::init_fixed_string(this.add(MOD_INSTANCE_VERSION));
        ffi::init_fixed_string_3(this.add(MOD_INSTANCE_AUTHOR));
        ffi::init_fixed_string_5(this.add(MOD_INSTANCE_DESCRIPTION));
        ffi::init_fixed_string_3(this.add(MOD_INSTANCE_THUMBNAIL));
        ffi::init_vector_2(this.add(MOD_INSTANCE_PREVIEW_IMAGES));
        ffi::init_set(this.add(MOD_INSTANCE_TAGS));
        ffi::init_vector_2(this.add(MOD_INSTANCE_SUPPORTED_VERSIONS));
        ffi::init_vector_2(this.add(MOD_INSTANCE_LEVEL_HOOK_FILES));
        ffi::init_vector_3(this.add(MOD_INSTANCE_MOD_DEPENDENCIES));
        ffi::init_vector_4(this.add(MOD_INSTANCE_MAIN_MENU_ITEMS));
        ffi::init_vector_5(this.add(MOD_INSTANCE_ITEMS));
        ffi::init_vector_6(this.add(MOD_INSTANCE_LEVELS));
        ffi::init_vector_7(this.add(MOD_INSTANCE_CAMPAIGNS));
        ffi::init_vector_8(this.add(MOD_INSTANCE_POSES));
        ffi::init_vector_2(this.add(MOD_INSTANCE_OVERLOAD_FILES));
        ffi::init_vector_2(this.add(MOD_INSTANCE_MANIFEST));
        ffi::init_map(this.add(MOD_INSTANCE_LANGUAGE_DATA));
    }
}
pub(crate) unsafe extern "C" fn delete_mod_instance(p: Ptr) {
    if p.is_null() {
        return;
    }
    unsafe {
        translations::LANGUAGES.free(p.add(MOD_INSTANCE_LANGUAGE_DATA));
        Strings::release(p.add(MOD_INSTANCE_MANIFEST));
        Strings::release(p.add(MOD_INSTANCE_OVERLOAD_FILES));
        catalog::campaign::POSES.free(p.add(MOD_INSTANCE_POSES));
        catalog::campaign::CAMPAIGNS.free(p.add(MOD_INSTANCE_CAMPAIGNS));
        catalog::LEVELS.free(p.add(MOD_INSTANCE_LEVELS));
        catalog::ITEMS.free(p.add(MOD_INSTANCE_ITEMS));
        catalog::campaign::MENU_ITEMS.free(p.add(MOD_INSTANCE_MAIN_MENU_ITEMS));
        catalog::campaign::DEPENDENCIES.free(p.add(MOD_INSTANCE_MOD_DEPENDENCIES));
        Strings::release(p.add(MOD_INSTANCE_LEVEL_HOOK_FILES));
        Strings::release(p.add(MOD_INSTANCE_SUPPORTED_VERSIONS));
        Ordered::<Text>::release(p.add(MOD_INSTANCE_TAGS));
        Strings::release(p.add(MOD_INSTANCE_PREVIEW_IMAGES));
        Text::release(p.add(MOD_INSTANCE_PATH));
        Strings::release(p.add(MOD_INSTANCE_INVALID_ITEM_PATHS));
        session::destroy(p.add(MOD_INSTANCE_SESSION));
        allocations::delete_scalar::<BYTES>(p);
    }
}
unsafe extern "C" fn create(p: Ptr) {
    unsafe {
        p.write_bytes(0, 88);
        crate::xml::parsers::activemodsparser::interface::create(p.add(MOD_LOADING_ACP));
    }
}
unsafe extern "C" fn release(p: Ptr) {
    unsafe {
        assets::ACTIVE_MODS.free(p.add(MOD_LOADING_ACP + 16));
        WIDE.free(p.add(MOD_LOADING_CALLBACKS));
        let mods = p.add(MOD_LOADING_MODS);
        for row in view::elements::<8>(mods).iter() {
            delete_mod_instance(row.cast::<Ptr>().read());
        }
        WIDE.free(mods);
    }
}
pub(crate) unsafe extern "C" fn global_modloading_instance() -> Ptr {
    static CATALOG: OnceValue<88> = OnceValue::new(Some(release));
    unsafe { CATALOG.get(|p| create(p)) }
}
