// SPDX-License-Identifier: Apache-2.0
//! CameraObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;
unsafe extern "C" fn ignore_input(_: Ptr, _: bool) {}
unsafe extern "C" fn ignore_mouse_input(_: Ptr, _: bool) {}
crate::objects::prototype::scene_class!("12CameraObject", 728, 2, "6Object", crate::objects::object::lifetime, 76, 78;
    5=>super::camera_object_get_display_name,
    25=>super::camera_object_update,
    27=>super::camera_object_initialize,
    69=>super::camera_object_draw,
    72=>super::camera_object_reload,
    76=>ignore_input,
    77=>ignore_mouse_input,
);
crate::objects::prototype::constructor!();

unsafe fn setup(this: Ptr) {
    unsafe {
        this.add(648).write_bytes(0, 76);
        this.add(672).cast::<f32>().write(5.);
        this.add(713).write(1);
        this.add(40).cast::<u32>().write(0);
        this.add(227).write(1);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        super::destroy_camera_object_camera_object(this);
    }
}
