//! SDK member signatures for world. See the member constants in game/abi.
use crate::Ptr;

dispatch! {
    "world";
    camera_object_ignore_mouse_input[77](ignore: bool);
    camera_object_update[25](a0: f32);
    color_tint_component_add_to_description[6](a0: Ptr);
    color_tint_component_receive_object_message_va_list[3](a0: u32, a1: Ptr);
    color_tint_component_set_from_description[0](a0: Ptr);
    decal_object_dispose[36]();
    env_object_update[25](a0: f32);
    group_get_bottom_up_complete_children[42](a0: Ptr);
    group_get_top_down_complete_children[43](a0: Ptr);
    group_init_rel_mats[77]();
    group_init_shape[76]();
    group_propagate_transforms_down[16](a0: bool);
    group_set_translation_rotation_fast[3](a0: Ptr, a1: Ptr);
    hotspot_accept_connections_to[76](a0: Ptr) -> bool;
    hotspot_draw[69]();
    item_object_reset[74]();
    movement_object_apply_palette[45](a0: Ptr, a1: bool);
    movement_object_disconnect[33](a0: Ptr, a1: bool, a2: bool) -> bool;
    movement_object_get_display_name[5](a0: Ptr, a1: i32);
    movement_object_get_palette[46]() -> Ptr;
    movement_object_update_script_params[50]();
    prefab_init_shape[76]();
    rigged_object_get_shader_names[66](a0: Ptr);
    rigged_object_initialize[27]() -> bool;
    rigged_object_pre_draw_camera[54](a0: f32);
    rigged_object_pre_draw_frame[53](a0: f32);
    terrain_object_line_check[30](a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr) -> i32;
}
