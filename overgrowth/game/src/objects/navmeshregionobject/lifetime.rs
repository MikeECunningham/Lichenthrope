// SPDX-License-Identifier: Apache-2.0
//! NavmeshRegionObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;

crate::objects::prototype::default_object!("19NavmeshRegionObject", 648, 39;
    27=>super::navmesh_region_object_initialize,
    38=>super::navmesh_region_object_get_desc,
    49=>super::navmesh_region_object_set_from_desc,
    69=>super::navmesh_region_object_draw,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        super::initialize_navmesh_region_object_navmesh_region_object(this);
    }
}
unsafe fn cleanup(_: Ptr) {}
