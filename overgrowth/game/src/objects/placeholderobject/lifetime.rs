// SPDX-License-Identifier: Apache-2.0
//! PlaceholderObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;
use crate::{
    asset::assetref::Texture,
    text,
    view::nodes::{Array, Field},
};
crate::objects::prototype::default_object!("17PlaceholderObject", 872, 35;
    5=>super::placeholder_object_get_display_name,
    27=>super::placeholder_object_initialize,
    31=>super::placeholder_object_accept_connections_from,
    32=>super::placeholder_object_connect_to,
    33=>super::placeholder_object_disconnect,
    38=>super::placeholder_object_get_desc,
    39=>super::placeholder_object_notify_deleted,
    49=>super::placeholder_object_set_from_desc,
    57=>super::placeholder_object_get_connection_i_ds,
    58=>super::placeholder_object_remap_references,
    65=>super::placeholder_object_get_sanity,
    68=>super::placeholder_object_moved,
    69=>super::placeholder_object_draw,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        text::empty(this.add(648));
        Texture::init(this.add(688));
        text::empty(this.add(728));
        text::empty(this.add(760));
        Array::<8>::init(this.add(792));
        text::empty(this.add(816));
        this.add(856).cast::<[f32; 3]>().write([0.; 3]);
        super::initialize_placeholder_object_placeholder_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        super::destroy_placeholder_object_placeholder_object(this);
        text::destroy(this.add(816));
        Array::<8>::release(this.add(792));
        text::destroy(this.add(760));
        text::destroy(this.add(728));
        Texture::release(this.add(688));
        text::destroy(this.add(648));
    }
}
