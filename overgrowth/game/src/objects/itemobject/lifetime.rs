// SPDX-License-Identifier: Apache-2.0
//! ItemObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;
use crate::{
    asset::{assetmanager::sync, assetref},
    graphics::{bloodsurface, drawbatch},
    snapshot::buffer,
    view::{
        nodes::{Array, Field},
        records::{WIDE, online::Identity},
    },
};
crate::objects::prototype::default_object!("10ItemObject", 4272, 32;
    11=>super::item_object_collided,
    25=>super::item_object_update,
    27=>super::item_object_initialize,
    32=>super::item_object_connect_to,
    33=>super::item_object_disconnect,
    36=>super::item_object_dispose,
    38=>super::item_object_get_desc,
    40=>super::item_object_receive_object_message_va_list,
    49=>super::item_object_set_from_desc,
    52=>super::item_object_draw_depth_map,
    53=>super::item_object_pre_draw_frame,
    66=>super::item_object_get_shader_names,
    68=>super::item_object_moved,
    69=>super::item_object_draw,
    74=>super::item_object_reset,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        // Default fields on the item include the release clock and a
        // sentinel TAA frame. Never inherit either from an earlier allocation.
        this.add(648).write_bytes(0, 4272 - 648);
        this.add(648).cast::<f64>().write(-1e9);
        for offset in [
            super::ITEM_OBJECT_TRANSFORM,
            super::ITEM_OBJECT_TAA_TRANSFORMS,
            super::ITEM_OBJECT_TAA_TRANSFORMS + 64,
            super::ITEM_OBJECT_OLD_TRANSFORM,
            super::ITEM_OBJECT_STUCK_TRANSFORM,
        ] {
            Identity::init(this.add(offset));
        }
        this.add(super::ITEM_OBJECT_TAA_TRANSFORM_FRAME)
            .cast::<u64>()
            .write(u64::MAX);
        crate::game::color_tint_component::lifetime::init(
            this.add(super::ITEM_OBJECT_COLOR_TINT_COMPONENT),
        );
        let getter = this.add(944);
        super::vertex_source::init(getter, this);
        bloodsurface::initialize_blood_surface_blood_surface(
            this.add(super::ITEM_OBJECT_BLOOD_SURFACE),
            getter,
        );
        drawbatch::initialize_draw_batch_draw_batch(this.add(super::ITEM_OBJECT_BATCH));
        drawbatch::initialize_draw_batch_draw_batch(this.add(super::ITEM_OBJECT_DEPTH_BATCH));
        sync::object_file::init(this.add(super::ITEM_OBJECT_OFC));
        sync::item::init(this.add(super::ITEM_OBJECT_ITEM_REF));
        crate::view::owners::list(this.add(super::ITEM_OBJECT_READERS));
        sync::texture_asset::init(this.add(super::ITEM_OBJECT_TEXTURE_SPATTERDECAL));
        crate::text::empty(this.add(super::ITEM_OBJECT_SHADER));
        buffer::init(this.add(super::ITEM_OBJECT_NETWORK_ITEM_BUFFER));
        super::initialize_item_object_item_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        super::destroy_item_object_item_object(this);
        buffer::release(this.add(super::ITEM_OBJECT_NETWORK_ITEM_BUFFER));
        crate::text::destroy(this.add(super::ITEM_OBJECT_SHADER));
        assetref::release(this.add(super::ITEM_OBJECT_TEXTURE_SPATTERDECAL));
        WIDE.list_clear(this.add(super::ITEM_OBJECT_READERS));
        Array::<4>::release(this.add(super::ITEM_OBJECT_ATTACHED_SOUNDS));
        assetref::release(this.add(super::ITEM_OBJECT_ITEM_REF));
        assetref::release(this.add(super::ITEM_OBJECT_OFC));
        drawbatch::release_batch(this.add(super::ITEM_OBJECT_DEPTH_BATCH));
        drawbatch::release_batch(this.add(super::ITEM_OBJECT_BATCH));
        assetref::TEXTURES.free(this.add(super::ITEM_OBJECT_TEXTURES));
        bloodsurface::destroy_blood_surface_blood_surface(
            this.add(super::ITEM_OBJECT_BLOOD_SURFACE),
        );
    }
}
