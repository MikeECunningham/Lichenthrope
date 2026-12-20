// SPDX-License-Identifier: Apache-2.0
//! NavmeshHintObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;
use crate::view::nodes::{Array, Field};
crate::objects::prototype::default_object!("17NavmeshHintObject", 688, 38;
    27=>super::navmesh_hint_object_initialize,
    38=>super::navmesh_hint_object_get_desc,
    49=>super::navmesh_hint_object_set_from_desc,
    69=>super::navmesh_hint_object_draw,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        crate::view::handles::vbo::new(this.add(648));
        Array::<12>::init(this.add(664));
        super::initialize_navmesh_hint_object_navmesh_hint_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        Array::<12>::release(this.add(664));
        crate::view::handles::vbo::destroy(this.add(648));
    }
}
