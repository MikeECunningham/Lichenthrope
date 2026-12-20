// SPDX-License-Identifier: Apache-2.0
//! LightVolumeObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;

crate::objects::prototype::default_object!("17LightVolumeObject", 656, 42;
    27=>super::light_volume_object_initialize,
    36=>super::light_volume_object_dispose,
    38=>super::light_volume_object_get_desc,
    49=>super::light_volume_object_set_from_desc,
    68=>super::light_volume_object_moved,
    69=>super::light_volume_object_draw,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        super::initialize_light_volume_object_light_volume_object(this);
    }
}
unsafe fn cleanup(_: Ptr) {}
