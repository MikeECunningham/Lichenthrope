// SPDX-License-Identifier: Apache-2.0
//! PathPointObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;
use crate::view::nodes::{Array, Field};
crate::objects::prototype::default_object!("15PathPointObject", 672, 33;
    27=>super::path_point_object_initialize,
    31=>super::path_point_object_accept_connections_from,
    32=>super::path_point_object_connect_to,
    33=>super::path_point_object_disconnect,
    38=>super::path_point_object_get_desc,
    39=>super::path_point_object_notify_deleted,
    49=>super::path_point_object_set_from_desc,
    57=>super::path_point_object_get_connection_i_ds,
    58=>super::path_point_object_remap_references,
    69=>super::path_point_object_draw,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        Array::<4>::init(this.add(648));
        super::initialize_path_point_object_path_point_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        Array::<4>::release(this.add(648));
    }
}
