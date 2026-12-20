//! SDK member signatures for widget. See the member constants in game/abi.
use crate::Ptr;

dispatch! {
    "widget";
    im_mouse_click_behavior_clean_up[3](element: Ptr);
    im_mouse_over_behavior_clean_up[3](element: Ptr);
    im_update_behavior_clean_up[2](element: Ptr);
    im_container_do_relayout[64]();
    im_container_do_screen_resize[65]();
    im_container_find_element[90](a0: Ptr) -> Ptr;
    im_container_set_owner_parent[3](a0: Ptr, a1: Ptr);
    im_container_set_pause_behaviors[92](a0: bool);
    im_container_set_size_x[84](a0: f32);
    im_container_set_size_y[85](a0: f32);
    im_element_add_mouse_over_behavior[55](a0: Ptr, a1: Ptr);
    im_element_add_update_behavior[51](a0: Ptr, a1: Ptr);
    im_element_clear_color_effect[9]();
    im_element_clear_effect_alpha[29]();
    im_element_do_relayout[64]();
    im_element_do_screen_resize[65]();
    im_element_get_alpha[17]() -> f32;
    im_element_get_border_alpha[41]() -> f32;
    im_element_get_size_x[87]() -> f32;
    im_element_get_size_y[88]() -> f32;
    im_element_get_z_ordering[43]() -> i32;
    im_element_on_error[63](a0: Ptr);
    im_element_on_relayout[62]();
    im_element_send_message[89](a0: Ptr);
    im_element_set_border_alpha[40](a0: f32);
    im_element_set_effect_alpha[27](a0: f32);
    im_element_set_name[66](a0: Ptr);
    im_element_set_owner_parent[3](a0: Ptr, a1: Ptr);
    im_element_set_pause_behaviors[92](a0: bool);
    im_element_set_size_x[84](a0: f32);
    im_element_set_size_y[85](a0: f32);
    im_element_set_z_ordering[42](a0: i32);
    im_element_show_border[30](a0: bool);
    im_event_listener_destroyed_im_element[0](a0: Ptr);
    im_event_listener_destroyed_imgui[1](a0: Ptr);
    im_mouse_over_behavior_clone[4]() -> Ptr;
    im_mouse_click_behavior_clone[4]() -> Ptr;
    im_tween_compute[0](a0: f32, a1: f32, a2: f32, a3: f32) -> f32;
    im_update_behavior_clone[3]() -> Ptr;
    im_element_remove_left_mouse_click_behavior[59](a0: Ptr) -> bool;
    im_element_remove_mouse_over_behavior[56](a0: Ptr) -> bool;
    im_element_remove_update_behavior[52](a0: Ptr) -> bool;
    im_element_set_padding[68](a0: f32, a1: f32, a2: f32, a3: f32);
}

pub(crate) unsafe fn show_border(widget: Ptr) {
    unsafe { im_element_show_border(widget, true) }
}
