// SPDX-License-Identifier: Apache-2.0
//! Prefab construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;

crate::objects::prototype::scene_class!("6Prefab", 4800, 43, "5Group", crate::objects::group::lifetime, 79, 79;
    5=>super::prefab_get_display_name,
    26=>super::prefab_infrequent_update,
    27=>super::prefab_initialize,
    38=>super::prefab_get_desc,
    49=>super::prefab_set_from_desc,
    56=>super::prefab_locked_children,
    65=>super::prefab_get_sanity,
    76=>super::prefab_init_shape,
);
crate::objects::prototype::constructor!();

unsafe fn setup(this: Ptr) {
    unsafe {
        this.add(676)
            .cast::<crate::internal::path::AssetPath>()
            .write(Default::default());
        this.add(4784).cast::<[f32; 3]>().write([0.; 3]);
        super::initialize_prefab_prefab(this);
    }
}
unsafe fn cleanup(_: Ptr) {}
