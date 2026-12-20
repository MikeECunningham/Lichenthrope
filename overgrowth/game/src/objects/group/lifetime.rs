// SPDX-License-Identifier: Apache-2.0
//! Group construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;
use crate::view::nodes::{Array, Field};
unsafe extern "C" fn update(_: Ptr, _: f32) {}
unsafe extern "C" fn is_group(_: Ptr) -> bool {
    true
}

crate::objects::prototype::scene_class!("5Group", 680, 29, "6Object", crate::objects::object::lifetime, 76, 79;
    3=>super::group_set_translation_rotation_fast,
    5=>super::group_get_display_name,
    12=>super::group_set_enabled,
    15=>super::group_update_parent_hierarchy,
    16=>super::group_propagate_transforms_down,
    17=>super::group_child_moved,
    25=>update,
    27=>super::group_initialize,
    30=>super::group_line_check,
    38=>super::group_get_desc,
    40=>super::group_receive_object_message_va_list,
    41=>super::group_get_children,
    42=>super::group_get_bottom_up_complete_children,
    43=>super::group_get_top_down_complete_children,
    49=>super::group_set_from_desc,
    51=>super::group_child_lost,
    53=>super::group_pre_draw_frame,
    54=>super::group_pre_draw_camera,
    55=>is_group,
    58=>super::group_remap_references,
    65=>super::group_get_sanity,
    68=>super::group_moved,
    73=>super::group_finalize_loaded_connections,
    76=>super::group_init_shape,
    77=>super::group_init_rel_mats,
    78=>super::group_handle_transformation_occured,
);
crate::objects::prototype::constructor!();

unsafe fn setup(this: Ptr) {
    unsafe {
        Array::<48>::init(this.add(648));
        super::initialize_group_group(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        Array::<48>::release(this.add(648));
    }
}
