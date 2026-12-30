// Copyright 2022 Wolfire Games LLC. Original ColorWheel by Phillip Isola.
// SPDX-License-Identifier: Apache-2.0
//! Direct replacements for the atlas, byte colours, colour wheel, GL state and renderer IDs.
//! Native clients keep their existing types and references, including pointers
//! into the atlas arena retained by TextureAtlas between upload calls.

#[cfg(not(lich_client))]
use std::ffi::c_void;
use std::ptr::{null_mut, slice_from_raw_parts_mut};
use std::sync::atomic::{AtomicI32, Ordering};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Size(i32, i32);

#[repr(C)]
#[derive(Default)]
pub(crate) struct Node {
    allocated: bool,
    suballocated: bool,
    children: [*mut Node; 4],
    parent: *mut Node,
    pos: Size,
    dim: Size,
    id: i32,
    uv_start: [f32; 2],
    uv_end: [f32; 2],
}

#[repr(C)]
pub(crate) struct Tree {
    count: i32,
    data: *mut Node,
    id: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct NodeRef {
    tree_id: i32,
    pub(crate) node: *mut Node,
}

// Constructors in the editor and renderer used two counters. Reserve one
// contiguous range per atlas to keep its depth-first IDs in memory order.
static TREE_ID: AtomicI32 = AtomicI32::new(0);
static NODE_ID: AtomicI32 = AtomicI32::new(1);

fn node_count(dim: Size, minimum: u32) -> Option<i32> {
    if dim.0 <= 0 || dim.1 <= 0 || minimum == 0 {
        return None;
    }
    let mut width = dim.0.min(dim.1) as u32;
    let mut count = 1i32;
    while width > minimum {
        width >>= 1;
        count = count.checked_mul(4)?.checked_add(1)?;
    }
    Some(count)
}

struct Branch {
    pos: Size,
    dim: Size,
    top: Size,
    parent: *mut Node,
    address: *mut Node,
    id: i32,
}

impl Branch {
    // SAFETY: 'children' is the range of slots owned by this branch. The
    // parent points to its final address even if the C++ constructor is
    // writing a temporary that will later be copied into the arena.
    unsafe fn build(self, children: *mut Node, count: i32) -> Node {
        let Size(x, y) = self.pos;
        let Size(w, h) = self.dim;
        let Size(tw, th) = self.top;
        let mut node = Node {
            pos: self.pos,
            dim: self.dim,
            parent: self.parent,
            id: self.id,
            uv_start: [x as f32 / tw as f32, y as f32 / th as f32],
            // The shader adds uv_start. uv_end is the region's extent.
            uv_end: [w as f32 / tw as f32, h as f32 / th as f32],
            ..Node::default()
        };
        if count >= 4 {
            let stride = count / 4;
            let half = Size(w / 2, h / 2);
            for (i, child) in node.children.iter_mut().enumerate() {
                let offset = i as i32 * stride;
                let x = x.wrapping_add(if i & 1 == 0 { 0 } else { half.0 });
                let y = y.wrapping_add(if i & 2 == 0 { 0 } else { half.1 });
                unsafe {
                    let address = children.add(offset as usize);
                    *child = address;
                    let branch = Branch {
                        pos: Size(x, y),
                        dim: half,
                        top: self.top,
                        parent: self.address,
                        address,
                        id: self.id.wrapping_add(1 + offset),
                    };
                    address.write(branch.build(address.add(1), stride - 1));
                }
            }
        }
        node
    }
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree9AtlasNodeC1Ev"))]
unsafe extern "C" fn default_node(out: *mut Node) {
    unsafe {
        out.write(Node {
            id: -1,
            ..Node::default()
        })
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree9AtlasNodeC2Ev"))]
unsafe extern "C" fn default_node_base(out: *mut Node) {
    unsafe { default_node(out) }
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree9AtlasNodeC1E5ivec2S1_S1_PS0_iS2_S2_"))]
unsafe extern "C" fn node_ctor(
    out: *mut Node,
    pos: Size,
    dim: Size,
    top: Size,
    mem: *mut Node,
    count: i32,
    parent: *mut Node,
    address: *mut Node,
) {
    let id = NODE_ID.fetch_add(count.saturating_add(1), Ordering::Relaxed);
    let root = Branch {
        pos,
        dim,
        top,
        parent,
        address,
        id,
    };
    unsafe { out.write(root.build(mem, count)) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree9AtlasNodeC2E5ivec2S1_S1_PS0_iS2_S2_"))]
unsafe extern "C" fn node_ctor_base(
    out: *mut Node,
    pos: Size,
    dim: Size,
    top: Size,
    mem: *mut Node,
    count: i32,
    parent: *mut Node,
    address: *mut Node,
) {
    unsafe { node_ctor(out, pos, dim, top, mem, count, parent, address) }
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTreeC1E5ivec2j"))]
pub(crate) unsafe extern "C" fn tree_ctor(out: *mut Tree, dim: Size, minimum: u32) {
    let id = TREE_ID.fetch_add(1, Ordering::Relaxed);
    let Some(count) = node_count(dim, minimum) else {
        unsafe {
            out.write(Tree {
                count: 0,
                data: null_mut(),
                id,
            })
        }
        return;
    };
    // A complete quadtree has 1 + 4 * child_count slots. build() writes every
    // slot exactly once, without reallocating or moving any parent pointers.
    let arena = Box::<[Node]>::new_uninit_slice(count as usize);
    let data = Box::into_raw(arena).cast::<Node>();
    unsafe {
        node_ctor(
            data,
            Size(0, 0),
            dim,
            dim,
            data.add(1),
            count - 1,
            null_mut(),
            data,
        );
        out.write(Tree { count, data, id });
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTreeC2E5ivec2j"))]
unsafe extern "C" fn tree_ctor_base(out: *mut Tree, dim: Size, minimum: u32) {
    unsafe { tree_ctor(out, dim, minimum) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTreeD1Ev"))]
pub(crate) unsafe extern "C" fn tree_drop(tree: &mut Tree) {
    if !tree.data.is_null() {
        // Only this destructor owns the arena, including on the native side.
        let raw = slice_from_raw_parts_mut(tree.data, tree.count as usize);
        unsafe { drop(Box::from_raw(raw)) };
        tree.count = 0;
        tree.data = null_mut();
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTreeD2Ev"))]
unsafe extern "C" fn tree_drop_base(tree: &mut Tree) {
    unsafe { tree_drop(tree) }
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree12AtlasNodeRefC1EiPNS_9AtlasNodeE"))]
unsafe extern "C" fn reference(out: *mut NodeRef, tree_id: i32, node: *mut Node) {
    unsafe { out.write(NodeRef { tree_id, node }) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree12AtlasNodeRefC2EiPNS_9AtlasNodeE"))]
unsafe extern "C" fn reference_base(out: *mut NodeRef, id: i32, node: *mut Node) {
    unsafe { reference(out, id, node) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree12AtlasNodeRefC1Ev"))]
unsafe extern "C" fn default_reference(out: *mut NodeRef) {
    unsafe { reference(out, -1, null_mut()) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree12AtlasNodeRefC2Ev"))]
unsafe extern "C" fn default_reference_base(out: *mut NodeRef) {
    unsafe { default_reference(out) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree12AtlasNodeRef5validEv"))]
pub(crate) extern "C" fn valid(reference: &NodeRef) -> bool {
    !reference.node.is_null() && reference.tree_id != -1
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree9AtlasNode6IsUsedEv"))]
extern "C" fn used(node: &Node) -> bool {
    node.suballocated && node.allocated
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree9AtlasNode17LiftSubAllocationEv"))]
unsafe extern "C" fn lift(mut node: *mut Node) {
    while !node.is_null() {
        unsafe {
            (*node).suballocated = true;
            node = (*node).parent;
        }
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree9AtlasNode14SinkAllocationEv"))]
unsafe extern "C" fn sink(node: *mut Node) {
    unsafe {
        (*node).allocated = true;
        for child in (*node).children {
            if !child.is_null() {
                sink(child)
            }
        }
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree12RetrieveNodeE5ivec2"))]
pub(crate) unsafe extern "C" fn retrieve(tree: &mut Tree, dim: Size) -> NodeRef {
    let needed = dim.0.wrapping_mul(dim.1);
    let mut best = i32::MAX;
    let mut chosen = null_mut();
    // Native callers rely on taking the first slot among equally good fits.
    for i in 0..tree.count {
        let ptr = unsafe { tree.data.add(i as usize) };
        let node = unsafe { &*ptr };
        if node.allocated || node.suballocated || dim.0 > node.dim.0 || dim.1 > node.dim.1 {
            continue;
        }
        let area = node.dim.0.wrapping_mul(node.dim.1);
        if area < best {
            best = area;
            chosen = ptr;
            if area == needed {
                break;
            }
        }
    }
    if !chosen.is_null() {
        unsafe {
            sink(chosen);
            lift(chosen);
        }
    }
    NodeRef {
        tree_id: tree.id,
        node: chosen,
    }
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree8FreeNodeERKNS_12AtlasNodeRefE"))]
pub(crate) unsafe extern "C" fn free(tree: &mut Tree, reference: &NodeRef) {
    use std::io::Write;
    let offset = reference.node.addr().wrapping_sub(tree.data.addr());
    if tree.id != reference.tree_id {
        let _ = writeln!(
            std::io::stderr(),
            "You're trying to free a node that did not come from this tree"
        );
    } else if reference.node.is_null() {
        let _ = writeln!(std::io::stderr(), "Trying to free node already free");
    } else if offset.is_multiple_of(size_of::<Node>())
        && offset / size_of::<Node>() < tree.count as usize
    {
        // FreeNode releases just the chosen slot. Descendants and ancestors
        // stay reserved until Clear, which affects subsequent packing.
        let node = unsafe { &mut *tree.data.add(offset / size_of::<Node>()) };
        node.allocated = false;
        node.suballocated = false;
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN13AtlasNodeTree5ClearEv"))]
pub(crate) unsafe extern "C" fn clear(tree: &mut Tree) {
    for i in 0..tree.count {
        let node = unsafe { &mut *tree.data.add(i as usize) };
        node.allocated = false;
        node.suballocated = false;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Triple([f32; 3]);
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Rgba([f32; 4]);

#[path = "../game/src/images/colour.rs"]
#[allow(dead_code)]
mod colour;
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z8RGBtoHSVRK4vec3"))]
extern "C" fn rgb_to_hsv(rgb: &Triple) -> Triple {
    Triple(colour::hsv(rgb.0))
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z8RGBtoHSVRK4vec4RfS2_S2_"))]
unsafe extern "C" fn rgba_to_hsv(rgb: *const Rgba, h: *mut f32, s: *mut f32, v: *mut f32) {
    // Channels may be written into the input colour.
    let [r, g, b, _] = unsafe { (*rgb).0 };
    let Triple([hue, sat, value]) = rgb_to_hsv(&Triple([r, g, b]));
    unsafe {
        *h = hue;
        *s = sat;
        *v = value;
    }
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_Z8HSVtoRGBRK4vec3"))]
extern "C" fn hsv_to_rgb(hsv: &Triple) -> Triple {
    let [mut h, s, v] = hsv.0;
    while h < 0. {
        let next = h + 360.;
        if next == h {
            return Triple([0.; 3]);
        }
        h = next;
    }
    let sector = (h / 60.) as i32;
    let f = h / 60. - sector as f32;
    let p = v * (1. - s);
    let q = v * (1. - f * s);
    let t = v * (1. - (1. - f) * s);
    Triple(match sector % 6 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        5 => [v, p, q],
        _ => [0.; 3],
    })
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z8HSVtoRGBfff"))]
extern "C" fn hsv_channels(h: f32, s: f32, v: f32) -> Rgba {
    let Triple([r, g, b]) = hsv_to_rgb(&Triple([h, s, v]));
    Rgba([r, g, b, 0.])
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z12RotateHueRGBRK4vec4f"))]
extern "C" fn rotate_rgb(rgb: &Rgba, angle: f32) -> Rgba {
    let [r, g, b, _] = rgb.0;
    let Triple([h, s, v]) = rgb_to_hsv(&Triple([r, g, b]));
    hsv_channels(h + angle, s, v)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z16GetComplementRGBRK4vec4"))]
extern "C" fn complement_rgb(rgb: &Rgba) -> Rgba {
    rotate_rgb(rgb, 180.)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z12RotateHueHSVRff"))]
extern "C" fn rotate_hsv(h: &mut f32, angle: f32) {
    *h += angle;
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z16GetComplementHSVRfS_S_"))]
extern "C" fn complement_hsv(h: &mut f32, _s: *mut f32, _v: *mut f32) {
    rotate_hsv(h, 180.);
}

type ByteColor = [u8; 3];
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN9ByteColor3SetEhhh"))]
unsafe extern "C" fn set(out: *mut ByteColor, r: u8, g: u8, b: u8) {
    unsafe { out.write([r, g, b]) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN9ByteColorC1Ev"))]
pub(crate) unsafe extern "C" fn byte_default(out: *mut ByteColor) {
    unsafe { set(out, 0, 0, 0) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN9ByteColorC2Ev"))]
unsafe extern "C" fn byte_default_base(out: *mut ByteColor) {
    unsafe { byte_default(out) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN9ByteColorC1Ehhh"))]
unsafe extern "C" fn byte_ctor(out: *mut ByteColor, r: u8, g: u8, b: u8) {
    unsafe { set(out, r, g, b) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN9ByteColorC2Ehhh"))]
unsafe extern "C" fn byte_ctor_base(out: *mut ByteColor, r: u8, g: u8, b: u8) {
    unsafe { set(out, r, g, b) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN9ByteColoraSERKS_"))]
unsafe extern "C" fn byte_assign(out: *mut ByteColor, other: *const ByteColor) -> *const ByteColor {
    // Self assignment is legal.
    unsafe { out.write(other.read()) }
    out
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z16distance_squaredRK9ByteColorS1_"))]
extern "C" fn distance_squared(a: &ByteColor, b: &ByteColor) -> u32 {
    let d = |i: usize| (i32::from(a[i]) - i32::from(b[i])).pow(2) as u32;
    d(0) + d(1) + d(2)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z31hue_saturation_distance_squaredRK9ByteColorS1_"))]
extern "C" fn hue_distance_squared(a: &ByteColor, b: &ByteColor) -> f32 {
    colour::distance(colour::hsv_bytes(*a), colour::hsv_bytes(*b))
}

// The C++ comparison passes an original TextureData object. The game
// computes RGBA offsets directly from its Rust texture planes.
#[cfg(not(lich_client))]
unsafe extern "C" {
    #[link_name = "_ZNK11TextureData8GetWidthEv"]
    fn texture_width(data: *const c_void) -> u32;
}
#[cfg(not(lich_client))]
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z11WeightIndexRK11TextureDataii"))]
unsafe extern "C" fn weight_index(data: *const c_void, x: i32, y: i32) -> i32 {
    // C++ promotes coordinates to unsigned on multiplication by texture width.
    let width = unsafe { texture_width(data) };
    (x as u32)
        .wrapping_add((y as u32).wrapping_mul(width))
        .wrapping_mul(4) as i32
}

// The standalone renderer comparison and the full game share the same
// defaults. Only the game uses the HUD, actor and line presets.
#[allow(dead_code)]
#[path = "../game/src/graphics/state.rs"]
mod state;
use state::GlState;

#[cfg(any(lich_client, test))]
use state::next_render_id;

#[cfg(lich_client)]
pub use tests::CHECKS;
#[cfg(any(lich_client, test))]
mod tests {
    #[cfg(lich_client)]
    crate::diagnostics::suite!(
        "AtlasNodeTree",
        native_layout,
        quadtree_depth_first_layout_and_uv_extents,
        non_square_requests_preserve_original_best_fit_order,
        free_releases_the_selected_slot_and_clear_unlocks_its_subtree,
        reject_out_of_arena_address_even_if_tree_id_matches,
        colour_wheel_respects_red_truncation_and_transparent_alpha,
        terrain_colour_weight_uses_byte_scale_and_short_hue_arc,
        parallel_render_ids_share_a_single_namespace,
    );
    use super::*;
    use std::mem::MaybeUninit;

    struct Atlas(Tree);
    impl Atlas {
        fn new(side: i32, minimum: u32) -> Self {
            let mut out = MaybeUninit::<Tree>::uninit();
            unsafe {
                tree_ctor(out.as_mut_ptr(), Size(side, side), minimum);
                Self(out.assume_init())
            }
        }
        fn request(&mut self, width: i32, height: i32) -> NodeRef {
            unsafe { retrieve(&mut self.0, Size(width, height)) }
        }
        fn nodes(&self) -> &[Node] {
            if self.0.count == 0 {
                return &[];
            }
            unsafe { std::slice::from_raw_parts(self.0.data, self.0.count as usize) }
        }
    }
    impl Drop for Atlas {
        fn drop(&mut self) {
            unsafe { tree_drop(&mut self.0) }
        }
    }

    #[cfg_attr(test, test)]
    fn native_layout() {
        assert_eq!(size_of::<Node>(), 88);
        assert_eq!(std::mem::offset_of!(Node, children), 8);
        assert_eq!(std::mem::offset_of!(Node, parent), 40);
        assert_eq!(std::mem::offset_of!(Node, uv_start), 68);
        assert_eq!(size_of::<Tree>(), 24);
        assert_eq!(size_of::<NodeRef>(), 16);
        assert_eq!(size_of::<GlState>(), 20);
    }

    #[cfg_attr(test, test)]
    fn quadtree_depth_first_layout_and_uv_extents() {
        let a = Atlas::new(1024, 64);
        let nodes = a.nodes();
        assert_eq!(nodes.len(), 341);
        assert!(nodes.windows(2).all(|pair| pair[0].id + 1 == pair[1].id));
        assert!(nodes[0].parent.is_null());
        for (quadrant, child) in nodes[0].children.iter().enumerate() {
            let branch = &nodes[1 + 85 * quadrant];
            assert!(std::ptr::eq(*child, branch));
            assert_eq!(branch.parent, a.0.data);
            assert_eq!(
                branch.uv_start,
                [(quadrant % 2) as f32 * 0.5, (quadrant / 2) as f32 * 0.5]
            );
            assert_eq!(branch.uv_end, [0.5, 0.5]);
        }
        let corner = nodes.last().unwrap();
        assert_eq!(corner.pos, Size(960, 960));
        assert_eq!(corner.uv_start, [15. / 16.; 2]);
        assert_eq!(corner.uv_end, [1. / 16.; 2]);
    }

    #[cfg_attr(test, test)]
    fn non_square_requests_preserve_original_best_fit_order() {
        // Original Source/UnitTests/atlastest.cpp, rectangular placement case.
        let mut a = Atlas::new(1024, 64);
        let expected = [
            (500, 512, 0, 0, 512),
            (64, 128, 512, 0, 128),
            (100, 64, 640, 0, 128),
            (128, 100, 512, 128, 128),
            (512, 500, 0, 512, 512),
            (512, 512, 512, 512, 512),
        ];
        for (w, h, x, y, side) in expected {
            let slot = a.request(w, h);
            assert!(valid(&slot));
            let node = unsafe { &*slot.node };
            assert_eq!(node.pos, Size(x, y));
            assert_eq!(node.dim, Size(side, side));
            assert!(used(node));
        }
        assert!(!valid(&a.request(512, 512)));
        assert_eq!(a.nodes().iter().filter(|n| used(n)).count(), expected.len());
    }

    #[cfg_attr(test, test)]
    fn free_releases_the_selected_slot_and_clear_unlocks_its_subtree() {
        let mut a = Atlas::new(128, 32);
        let selected = a.request(60, 51);
        assert!(a.nodes()[0].suballocated);
        assert!(a.nodes()[2].allocated);
        assert!(!used(&a.nodes()[2]));
        unsafe { free(&mut a.0, &selected) };
        assert!(!used(&a.nodes()[1]));
        assert!(a.nodes()[2].allocated);
        let next = a.request(32, 32);
        assert!(valid(&next));
        assert_eq!(unsafe { (*next.node).pos }, Size(64, 0));
        assert_eq!(a.request(64, 64).node, selected.node);
        unsafe { clear(&mut a.0) };
        assert!(a.nodes().iter().all(|n| !n.allocated && !n.suballocated));
        assert_eq!(a.request(128, 128).node, a.0.data);
        assert!(!valid(&a.request(1, 1)));
    }

    #[cfg_attr(test, test)]
    fn reject_out_of_arena_address_even_if_tree_id_matches() {
        let mut a = Atlas::new(128, 32);
        let mut b = Atlas::new(128, 32);
        let mut foreign = b.request(64, 64);
        assert_ne!(a.0.id, b.0.id);
        foreign.tree_id = a.0.id;
        unsafe { free(&mut a.0, &foreign) };
        assert!(used(&b.nodes()[1]));
        assert_eq!(node_count(Size(1 << 30, 1 << 30), 1), None);
        assert!(!valid(&Atlas::new(128, 0).request(32, 32)));
    }

    #[cfg_attr(test, test)]
    fn colour_wheel_respects_red_truncation_and_transparent_alpha() {
        assert_eq!(rgb_to_hsv(&Triple([1., 0., 0.321])).0, [-19., 1., 1.]);
        assert_eq!(hsv_channels(-420., 1., 1.).0, [1., 0., 1., 0.]);
        assert_eq!(complement_rgb(&Rgba([1., 0., 0., 1.])).0, [0., 1., 1., 0.]);
        assert_eq!(hsv_channels(125., 0., 0.6).0, [0.6, 0.6, 0.6, 0.]);
        assert_eq!(rgb_to_hsv(&Triple([0.; 3])).0, [0.; 3]);
    }

    #[cfg_attr(test, test)]
    fn terrain_colour_weight_uses_byte_scale_and_short_hue_arc() {
        let white = [255; 3];
        assert_eq!(distance_squared(&[0; 3], &white), 195075);
        assert_eq!(
            hue_distance_squared(&[0; 3], &white),
            (255f32 / 256.).powi(2)
        );
        let a = [255, 0, 255];
        let b = [254, 0, 255];
        assert!(hue_distance_squared(&a, &b) < 0.0001);
        assert_eq!(hue_distance_squared(&a, &a), 0.);
    }

    #[cfg_attr(test, test)]
    fn parallel_render_ids_share_a_single_namespace() {
        let mut ids = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..4)
                .map(|_| scope.spawn(|| (0..128).map(|_| next_render_id()).collect::<Vec<_>>()))
                .collect();
            workers
                .into_iter()
                .flat_map(|w| w.join().unwrap())
                .collect::<Vec<_>>()
        });
        ids.sort_unstable();
        assert_eq!(ids.len(), 512);
        assert!(ids.windows(2).all(|pair| pair[0] + 1 == pair[1]));
    }
}
