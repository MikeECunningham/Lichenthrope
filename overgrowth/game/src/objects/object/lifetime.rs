// SPDX-License-Identifier: Apache-2.0
//! Live storage of the base scene object. Every concrete object constructs
//! this prefix before installing its own table, and unwinds in reverse order.
use super::*;
use crate::view::{
    nodes::{Array, Field},
    owners,
};

const SIZE: usize = 648;
const ENABLED: usize = 45;
const OBJ_FILE: usize = 144;
const EDITOR_LABEL: usize = 176;
const IDENTITY: [f32; 4] = [0., 0., 0., 1.];
const CONNECTIONS: [usize; 4] = [
    OBJECT_UNFINALIZED_CONNECTED_FROM,
    OBJECT_UNFINALIZED_CONNECTED_TO,
    OBJECT_CONNECTED_FROM,
    OBJECT_CONNECTED_TO,
];

pub(in crate::objects) unsafe extern "C" fn init(this: Ptr, scene: Ptr) {
    unsafe {
        // Also initialize the old indeterminate created_on_the_fly bit.
        // No byte in this prefix is owned by a derived class.
        this.write_bytes(0, SIZE);
        this.cast::<*const ()>().write(VIRTUALS);
        crate::text::empty(this.add(OBJECT_NAME));
        this.add(40).cast::<u32>().write(0x3f);
        this.add(OBJECT_SELECTABLE).write(1);
        this.add(ENABLED).write(1);
        this.add(48).cast::<[f32; 4]>().write([1.; 4]);
        this.add(88).write(1);
        this.add(116).cast::<[f32; 4]>().write(IDENTITY);
        crate::text::empty(this.add(OBJ_FILE));
        crate::text::empty(this.add(EDITOR_LABEL));
        this.add(220).cast::<f32>().write(10.);
        this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>().write(-1);
        for offset in CONNECTIONS {
            Array::<4>::init(this.add(offset));
        }
        this.add(OBJECT_SCENEGRAPH).cast::<Ptr>().write(scene);
        this.add(OBJECT_SP).cast::<u32>().write(u32::MAX);
        owners::tree(this.add(OBJECT_SP + 8));
        this.add(OBJECT_SCALE).cast::<[f32; 3]>().write([1.; 3]);
        this.add(OBJECT_LOADED_ROTATION)
            .cast::<[f32; 4]>()
            .write(IDENTITY);
        this.add(OBJECT_ID).cast::<i32>().write(-1);
        this.add(OBJECT_ROTATION_UPDATED).write(1);
        this.add(OBJECT_ROTATION).cast::<[f32; 4]>().write(IDENTITY);
        object_update_transform(this);
    }
}

pub(in crate::objects) unsafe extern "C" fn release(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        destroy_object_object(this);
        crate::scripting::scriptparams::owned::free(this.add(OBJECT_SP + 8));
        for offset in CONNECTIONS.into_iter().rev() {
            Array::<4>::release(this.add(offset));
        }
        crate::text::destroy(this.add(EDITOR_LABEL));
        crate::text::destroy(this.add(OBJ_FILE));
        crate::text::destroy(this.add(OBJECT_NAME));
    }
}

// Header defaults remain callable by SDK extensions even when Rust can
// dispatch directly. Parameters passed by invisible reference stay owned
// by the caller.
unsafe extern "C" fn collided(_: Ptr, _: Ptr, _: f32, _: Ptr, _: Ptr) {}
unsafe extern "C" fn set_enabled(this: Ptr, value: bool) {
    unsafe { this.add(ENABLED).write(u8::from(value)) }
}
unsafe extern "C" fn set_collision_enabled(_: Ptr, _: bool) {}
unsafe extern "C" fn update_parent_hierarchy(_: Ptr) {}
unsafe extern "C" fn propagate_transforms_down(_: Ptr, _: bool) {}
unsafe extern "C" fn child_moved(_: Ptr, _: u32) {}
unsafe extern "C" fn handle_material_event(_: Ptr, _: Ptr, _: Ptr, _: Ptr) {}
unsafe extern "C" fn update(_: Ptr, _: f32) {}
unsafe extern "C" fn set_imposter(_: Ptr, _: bool) {}
unsafe extern "C" fn draw_shadow(_: Ptr, _: crate::view::Components<3>, _: f32) {}
unsafe extern "C" fn accept_connections_from(_: Ptr, _: u32, _: Ptr) -> bool {
    false
}
unsafe extern "C" fn dispose(_: Ptr) {}
unsafe extern "C" fn get_children(_: Ptr, _: Ptr) {}
unsafe extern "C" fn get_bottom_up_complete_children(_: Ptr, _: Ptr) {}
unsafe extern "C" fn get_top_down_complete_children(_: Ptr, _: Ptr) {}
unsafe extern "C" fn apply_palette(_: Ptr, _: Ptr, _: bool) {}
unsafe extern "C" fn receive_asvec3message(_: Ptr, _: i32, _: Ptr, _: Ptr) {}
unsafe extern "C" fn update_script_params(_: Ptr) {}
unsafe extern "C" fn child_lost(_: Ptr, _: Ptr) {}
unsafe extern "C" fn draw_depth_map(_: Ptr, _: Ptr, _: Ptr, _: i32, _: u32) {}
unsafe extern "C" fn pre_draw_frame(_: Ptr, _: f32) {}
unsafe extern "C" fn pre_draw_camera(_: Ptr, _: f32) {}
unsafe extern "C" fn is_group_derived(_: Ptr) -> bool {
    false
}
unsafe extern "C" fn locked_children(this: Ptr) -> bool {
    unsafe { this.add(OBJECT_SELECTABLE).read() == 0 }
}
unsafe extern "C" fn get_connection_ids(_: Ptr, _: Ptr) {}
unsafe extern "C" fn remap_references(_: Ptr, _: Ptr) {}
unsafe extern "C" fn get_shader_names(_: Ptr, _: Ptr) {}
unsafe extern "C" fn is_multiplayer_supported(_: Ptr) -> bool {
    true
}
unsafe extern "C" fn draw(_: Ptr) {}
unsafe extern "C" fn save_shadow(_: Ptr) {}
unsafe extern "C" fn load_shadow(_: Ptr) {}
unsafe extern "C" fn reload(_: Ptr) {}
unsafe extern "C" fn reset(_: Ptr) {}
unsafe extern "C" fn toggle_imposter(_: Ptr) {}

// The abstract class has no concrete complete/deleting destructor slots.
crate::class::root_class!("6Object";
    object_set_translation,
    object_set_scale,
    object_set_rotation,
    object_set_translation_rotation_fast,
    object_set_transformation_matrix,
    object_get_display_name,
    lichenthrope_storage::abstract_method,
    std::ptr::null::<()>(),
    std::ptr::null::<()>(),
    object_set_parent,
    object_has_parent,
    collided,
    set_enabled,
    set_collision_enabled,
    object_handle_transformation_occurred,
    update_parent_hierarchy,
    propagate_transforms_down,
    child_moved,
    object_get_material_event,
    object_get_material_event_2,
    object_get_material_decal,
    object_get_material_particle,
    object_get_material,
    object_get_color_at_point,
    handle_material_event,
    update,
    object_infrequent_update,
    lichenthrope_storage::abstract_method,
    set_imposter,
    draw_shadow,
    object_line_check,
    accept_connections_from,
    object_connect_to,
    object_disconnect,
    object_connected_from,
    object_disconnected_from,
    dispose,
    object_save_to_xml,
    object_get_desc,
    object_notify_deleted,
    object_receive_object_message_va_list,
    get_children,
    get_bottom_up_complete_children,
    get_top_down_complete_children,
    object_set_script_params,
    apply_palette,
    object_get_palette,
    receive_asvec3message,
    object_save_history_state,
    object_set_from_desc,
    update_script_params,
    child_lost,
    draw_depth_map,
    pre_draw_frame,
    pre_draw_camera,
    is_group_derived,
    locked_children,
    get_connection_ids,
    remap_references,
    object_draw_im_gui_editor,
    object_get_group_depth,
    object_get_prefab_parent,
    object_is_in_prefab,
    object_select,
    object_selected,
    object_get_sanity,
    get_shader_names,
    is_multiplayer_supported,
    object_moved,
    draw,
    save_shadow,
    load_shadow,
    reload,
    object_finalize_loaded_connections,
    reset,
    toggle_imposter,
);
pub(in crate::objects) const fn entry(index: usize) -> *const () {
    TABLE.0[index + 2]
}
