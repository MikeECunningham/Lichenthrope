// SPDX-License-Identifier: Apache-2.0
//! EditorCameraObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;

crate::objects::prototype::scene_class!("18EditorCameraObject", 728, 2, "12CameraObject", crate::objects::cameraobject::lifetime, 78, 78;
    5=>super::editor_camera_object_get_display_name,
    76=>super::editor_camera_object_ignore_input,
    77=>super::editor_camera_object_ignore_mouse_input,
);
crate::objects::prototype::constructor!();

unsafe fn setup(this: Ptr) {
    unsafe {
        this.add(672).cast::<f32>().write(12.);
    }
}
unsafe fn cleanup(_: Ptr) {}
