// SPDX-License-Identifier: Apache-2.0
//! DynamicLightObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;

crate::objects::prototype::default_object!("18DynamicLightObject", 672, 37;
    12=>super::dynamic_light_object_set_enabled,
    27=>super::dynamic_light_object_initialize,
    36=>super::dynamic_light_object_dispose,
    38=>super::dynamic_light_object_get_desc,
    40=>super::dynamic_light_object_receive_object_message_va_list,
    49=>super::dynamic_light_object_set_from_desc,
    68=>super::dynamic_light_object_moved,
    69=>super::dynamic_light_object_draw,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        this.add(652).cast::<[f32; 3]>().write([0.; 3]);
        super::initialize_dynamic_light_object_dynamic_light_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        super::destroy_dynamic_light_object_dynamic_light_object(this);
    }
}
