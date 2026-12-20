// SPDX-License-Identifier: Apache-2.0
//! DecalObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;

crate::objects::prototype::default_object!("11DecalObject", 720, 24;
    5=>super::decal_object_get_display_name,
    27=>super::decal_object_initialize,
    36=>super::decal_object_dispose,
    38=>super::decal_object_get_desc,
    40=>super::decal_object_receive_object_message_va_list,
    49=>super::decal_object_set_from_desc,
    53=>super::decal_object_pre_draw_frame,
    69=>super::decal_object_draw,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        crate::game::color_tint_component::lifetime::init(
            this.add(super::DECAL_OBJECT_COLOR_TINT_COMPONENT),
        );
        crate::view::handles::decal::new(this.add(super::DECAL_OBJECT_TEXTURE));
        crate::asset::assetmanager::sync::decal_file::init(
            this.add(super::DECAL_OBJECT_DECAL_FILE_REF),
        );
        super::initialize_decal_object_decal_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        crate::asset::assetref::release(this.add(super::DECAL_OBJECT_DECAL_FILE_REF));
        crate::view::handles::decal::destroy(this.add(super::DECAL_OBJECT_TEXTURE));
    }
}
