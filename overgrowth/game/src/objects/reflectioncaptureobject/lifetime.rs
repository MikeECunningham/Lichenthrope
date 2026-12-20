// SPDX-License-Identifier: Apache-2.0
//! ReflectionCaptureObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;
use crate::graphics::textureref::{
    destroy_texture_ref_texture_ref, initialize_texture_ref_texture_ref,
};
crate::objects::prototype::default_object!("23ReflectionCaptureObject", 736, 41;
    5=>super::reflection_capture_object_get_display_name,
    27=>super::reflection_capture_object_initialize,
    36=>super::reflection_capture_object_dispose,
    38=>super::reflection_capture_object_get_desc,
    49=>super::reflection_capture_object_set_from_desc,
    68=>super::reflection_capture_object_moved,
    69=>super::reflection_capture_object_draw,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        initialize_texture_ref_texture_ref(this.add(652));
        this.add(656).write_bytes(0, 72);
        super::initialize_reflection_capture_object_reflection_capture_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        destroy_texture_ref_texture_ref(this.add(652));
    }
}
