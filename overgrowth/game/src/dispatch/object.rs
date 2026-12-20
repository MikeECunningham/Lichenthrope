//! Polymorphic scene operations. References are passed as borrowed pointers.
//! Qualified base calls, varargs and owned C++ values have a different ABI.
use crate::Ptr;

dispatch! {
    "object";
    get_type[6]() -> u32;
    // The caller owns this by-value map until the overriding method returns.
    remap_references[58](ids: Ptr);
    set_translation[0](trans: Ptr);
    set_parent[9](new_parent: Ptr);
    set_rotation[2](trans: Ptr);
    selected[64]() -> u32;
    set_scale[1](trans: Ptr);
    set_enabled[12](val: bool);
    is_group_derived[55]() -> bool;
    get_desc[38](desc: Ptr);
    select[63](val: bool);
    dispose[36]();
    connect_to[32](other: Ptr, checking_other: bool) -> bool;
    disconnect[33](other: Ptr, from_socket: bool, checking_other: bool) -> bool;
    set_collision_enabled[13](val: bool);
    child_lost[51](obj: Ptr);
    handle_transformation_occurred[14]();
    update_script_params[50]();
    pre_draw_frame[53](curr_game_time: f32);
    get_children[41](children: Ptr);
    receive_object_message_va_list[40](kind: u32, args: Ptr);
    line_check[30](start: Ptr, end: Ptr, point: Ptr, normal: Ptr) -> i32;
    get_connection_ids[57](cons: Ptr);
    set_script_params[44](spm: Ptr);
    get_palette[46]() -> Ptr;
    get_group_depth[60]() -> i32;
    apply_palette[45](palette: Ptr, from_socket: bool);
    get_display_name[5](buf: Ptr, buf_size: i32);
    pre_draw_camera[54](curr_game_time: f32);
    initialize[27]() -> bool;
    set_transformation_matrix[4](transform: Ptr);
    get_bottom_up_complete_children[42](ret_children: Ptr);
    set_translation_rotation_fast[3](trans: Ptr, rotation: Ptr);
    update_parent_hierarchy[15]();
    connected_from[34](other: Ptr);
    disconnected_from[35](other: Ptr);
    get_prefab_parent[61]() -> Ptr;
    set_from_desc[49](desc: Ptr) -> bool;
    notify_deleted[39](o: Ptr);
    accept_connections_from[31](kind: u32, other: Ptr) -> bool;
    save_history_state[48](chunk_list: Ptr, state_id: i32);
    has_parent[10]() -> bool;
    save_to_xml[37](parent: Ptr);
    set_imposter[28](set: bool);
    get_material_event[18](the_event: Ptr, event_pos: Ptr, tri: Ptr) -> Ptr;
    get_material_event_with_modifier[19](the_event: Ptr, event_pos: Ptr, modifier: Ptr, tri: Ptr) -> Ptr;
    draw_imgui_editor[59]();
    get_shader_names[66](shaders: Ptr);
    get_material_decal[20](kind: Ptr, pos: Ptr, tri: Ptr) -> Ptr;
    get_material_particle[21](kind: Ptr, pos: Ptr, tri: Ptr) -> Ptr;
    draw_depth_map[52](proj_view_matrix: Ptr, cull_planes: Ptr, num_cull_planes: i32, draw_type: u32);
    get_top_down_complete_children[43](ret_children: Ptr);
    propagate_transforms_down[16](deep: bool);
    locked_children[56]() -> bool;
    toggle_imposter[75]();
    reset[74]();
    reload[72]();
    finalize_loaded_connections[73]();
    draw[69]();
    update[25](timestep: f32);
    infrequent_update[26]();
    child_moved[17](kind: u32);
    moved[68](kind: u32);
    collided[11](pos: Ptr, impulse: f32, collide_info: Ptr, obj: Ptr);
    receive_as_vec3_message[47](kind: i32, vec_a: Ptr, vec_b: Ptr);
}

// Match the omitted parameters at the original call sites.
pub(crate) unsafe fn connect(object: Ptr, other: Ptr) -> bool {
    unsafe { connect_to(object, other, false) }
}

pub(crate) unsafe fn disconnect_local(object: Ptr, other: Ptr) -> bool {
    unsafe { disconnect(object, other, false, false) }
}

pub(crate) unsafe fn disconnect_origin(object: Ptr, other: Ptr, from_socket: bool) -> bool {
    unsafe { disconnect(object, other, from_socket, false) }
}

pub(crate) unsafe fn apply_local_palette(object: Ptr, palette: Ptr) {
    unsafe { apply_palette(object, palette, false) }
}

pub(crate) unsafe fn material_event(object: Ptr, event: Ptr, position: Ptr) -> Ptr {
    unsafe { get_material_event(object, event, position, crate::NULL) }
}
