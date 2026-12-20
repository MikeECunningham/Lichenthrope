//! Lifetime of undo records, selectors and the scratch values used for
//! object manipulation and weapon attachment. Source/Editors/map_editor.h,
//! Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::{
    asset::{assetmanager::sync, assetref},
    editors::{editor_tools, save_state},
    gui::imui::imui,
    math::quaternions::initialize_quaternion_quaternion as identity,
    view::{
        nodes::{Byte, Field, Int, Ordered},
        owners,
        records::{ENTITY, WIDE, WORD},
    },
};

pub(crate) unsafe extern "C" fn init_control_editor_info(p: Ptr) {
    unsafe {
        p.write_bytes(0, 148);
        identity(p.add(100)); // tool_.trackball_accumulate
    }
}
pub(crate) unsafe extern "C" fn init_separated_transform(p: Ptr) {
    unsafe {
        p.write_bytes(0, 24);
        identity(p.add(24));
    }
}
pub(crate) unsafe extern "C" fn init_state_history(p: Ptr) {
    unsafe {
        owners::list(p);
        save_state::state_history_clear(p);
    }
}
pub(crate) unsafe extern "C" fn init_weap_connection_result(p: Ptr) {
    unsafe {
        p.write_bytes(0, 48);
        sync::attachment::init(p.add(16));
    }
}
pub(crate) unsafe extern "C" fn drop_weap_connection_result(p: Ptr) {
    unsafe { assetref::release(p.add(16)) }
}
pub(crate) unsafe extern "C" fn drop_csg_result_combined(p: Ptr) {
    for i in (0..4).rev() {
        unsafe {
            let result = p.add(i * 96);
            WIDE.free(result.add(72));
            WIDE.free(result.add(48));
            WORD.free(result.add(24));
            WORD.free(result);
        }
    }
}
pub(super) unsafe fn release(p: Ptr) {
    unsafe {
        ffi::drop_terrain_info(p.add(MAP_EDITOR_REAL_TERRAIN_INFO));
        WIDE.free(p.add(MAP_EDITOR_BOX_OBJECTS));
        WIDE.free(p.add(MAP_EDITOR_SELECTED));
        editor_tools::release_box_selector(p.add(MAP_EDITOR_BOX_SELECTOR));
        ENTITY.free(p.add(MAP_EDITOR_COPY_DESC_LIST));
        imui::destroy_imui_context_imui_context(p.add(MAP_EDITOR_IMUI_CONTEXT));
        ENTITY.free(p.add(MAP_EDITOR_ADD_DESC_LIST));
        save_state::state_history_clear(p.add(MAP_EDITOR_STATE_HISTORY));
        Ordered::<Int, Byte>::release(p.add(MAP_EDITOR_TYPE_VISIBLE));
        Ordered::<Int, Byte>::release(p.add(MAP_EDITOR_TYPE_ENABLE));
    }
}
