// SPDX-License-Identifier: Apache-2.0
//! AmbientSoundObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;

crate::objects::prototype::default_object!("18AmbientSoundObject", 680, 34;
    25=>super::ambient_sound_object_update,
    27=>super::ambient_sound_object_initialize,
    38=>super::ambient_sound_object_get_desc,
    49=>super::ambient_sound_object_set_from_desc,
    68=>super::ambient_sound_object_moved,
    69=>super::ambient_sound_object_draw,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        crate::asset::assetmanager::sync::ambient_sound::init(this.add(656));
        super::initialize_ambient_sound_object_ambient_sound_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        crate::asset::assetref::release(this.add(656));
    }
}
