// SPDX-License-Identifier: Apache-2.0
//! Hotspot construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;
use crate::{
    asset::assetref::Texture,
    view::{nodes::Field, records::TEXT},
};
crate::objects::prototype::scene_class!("7Hotspot", 928, 26, "6Object", crate::objects::object::lifetime, 76, 77;
    5=>super::hotspot_get_display_name,
    12=>super::hotspot_set_enabled,
    25=>super::hotspot_update,
    27=>super::hotspot_initialize,
    30=>super::hotspot_line_check,
    31=>super::hotspot_accept_connections_from,
    32=>super::hotspot_connect_to,
    33=>super::hotspot_disconnect,
    34=>super::hotspot_connected_from,
    35=>super::hotspot_disconnected_from,
    36=>super::hotspot_dispose,
    38=>super::hotspot_get_desc,
    39=>super::hotspot_notify_deleted,
    40=>super::hotspot_receive_object_message_va_list,
    44=>super::hotspot_set_script_params,
    49=>super::hotspot_set_from_desc,
    50=>super::hotspot_update_script_params,
    53=>super::hotspot_pre_draw_frame,
    59=>super::hotspot_draw_im_gui_editor,
    68=>super::hotspot_moved,
    69=>super::hotspot_draw,
    72=>super::hotspot_reload,
    74=>super::hotspot_reset,
    76=>super::hotspot_accept_connections_to,
);
crate::objects::prototype::constructor!();

unsafe fn setup(this: Ptr) {
    unsafe {
        this.add(648).cast::<Ptr>().write(crate::NULL);
        crate::graphics::hudimage::create_images(this.add(760));
        crate::text::empty(this.add(800));
        Texture::init(this.add(832));
        TEXT.deque_init(this.add(848));
        super::initialize_hotspot_hotspot(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        super::destroy_hotspot_hotspot(this);
        TEXT.deque_release(this.add(848));
        Texture::release(this.add(832));
        crate::text::destroy(this.add(800));
        crate::graphics::hudimage::release_images(this.add(760));
        crate::view::allocations::collisions::destroy(this.add(648));
    }
}
