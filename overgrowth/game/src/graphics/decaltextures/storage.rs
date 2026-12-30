// SPDX-License-Identifier: Apache-2.0
//! Each decal reserves separate colour and normal slots. A node reference
//! with tree ID -1 never participates in deallocation.
use crate::{
    Ptr,
    presentation::Size,
    view::{AtlasNodeRef, allocations},
};

use crate::presentation::tree_ctor as initialize_tree;
use crate::presentation::retrieve;

pub(crate) unsafe fn new_atlas_node_tree(size: Ptr, minimum: u32) -> Ptr {
    unsafe {
        let tree = allocations::new_scalar::<24>();
        initialize_tree(tree.cast(), size.cast::<Size>().read(), minimum);
        tree
    }
}

pub(crate) unsafe fn atlas_node_tree_retrieve_node(out: Ptr, tree: Ptr, size: Ptr) {
    unsafe {
        out.cast::<AtlasNodeRef>()
            .write(retrieve(&mut *tree.cast(), size.cast::<Size>().read()));
    }
}
pub(crate) unsafe fn texture_atlas_ref_assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        std::ptr::copy(src, dst, 40);
    }
    dst
}

pub(crate) unsafe extern "C" fn init_decal(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 112);
        for offset in [0, 16] {
            dst.add(offset).cast::<i32>().write(-1);
        }
    }
}
