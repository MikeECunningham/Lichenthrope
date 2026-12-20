// SPDX-License-Identifier: Apache-2.0
//! Each decal reserves separate colour and normal slots. A node reference
//! with tree ID -1 never participates in deallocation.
use crate::{
    Ptr,
    view::{AtlasNodeRef, WindowSize, allocations},
};

unsafe extern "C" {
    #[link_name = "_ZN13AtlasNodeTreeC1E5ivec2j"]
    fn initialize_tree(tree: Ptr, size: WindowSize, minimum: u32);
    #[link_name = "_ZN13AtlasNodeTree12RetrieveNodeE5ivec2"]
    fn retrieve(tree: Ptr, size: WindowSize) -> AtlasNodeRef;
}

pub(crate) unsafe fn new_atlas_node_tree(size: Ptr, minimum: u32) -> Ptr {
    unsafe {
        let tree = allocations::new_scalar::<24>();
        initialize_tree(tree, size.cast::<WindowSize>().read(), minimum);
        tree
    }
}

pub(crate) unsafe fn atlas_node_tree_retrieve_node(out: Ptr, tree: Ptr, size: Ptr) {
    unsafe {
        out.cast::<AtlasNodeRef>()
            .write(retrieve(tree, size.cast::<WindowSize>().read()));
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
