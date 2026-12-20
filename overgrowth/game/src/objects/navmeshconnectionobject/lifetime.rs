// SPDX-License-Identifier: Apache-2.0
//! NavmeshConnectionObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;
use crate::view::nodes::{Array, Field};
crate::objects::prototype::default_object!("23NavmeshConnectionObject", 672, 40;
    25=>super::navmesh_connection_object_update,
    27=>super::navmesh_connection_object_initialize,
    31=>super::navmesh_connection_object_accept_connections_from,
    32=>super::navmesh_connection_object_connect_to,
    33=>super::navmesh_connection_object_disconnect,
    38=>super::navmesh_connection_object_get_desc,
    39=>super::navmesh_connection_object_notify_deleted,
    49=>super::navmesh_connection_object_set_from_desc,
    57=>super::navmesh_connection_object_get_connection_i_ds,
    58=>super::navmesh_connection_object_remap_references,
    68=>super::navmesh_connection_object_moved,
    69=>super::navmesh_connection_object_draw,
    73=>super::navmesh_connection_object_finalize_loaded_connections,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        Array::<12>::init(this.add(648));
        super::initialize_navmesh_connection_object_navmesh_connection_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        Array::<12>::release(this.add(648));
    }
}
