// Altered Rust port of Bullet 2.89 btQuantizedBvh.cpp.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Pointers, allocate, finish, read, store, unique},
    bullet_array::{Array, method},
    bullet_memory::release,
};
use super::*;
use std::{
    ffi::c_char,
    ptr::{null, null_mut},
};
type Object = *const c_void;
type Raw = *mut c_void;
type Name = *const c_char;
#[repr(C)]
pub(in super::super) struct Bvh {
    table: *const (),
    grid: Grid,
    version: i32,
    count: i32,
    packed: bool,
    leaves: Array<Original>,
    nodes: Array<Original>,
    short_leaves: Array<Quantized>,
    short_nodes: Array<Quantized>,
    mode: i32,
    headers: Array<Header>,
    header_count: i32,
}
const _: () = assert!(size_of::<Bvh>() == 248 && offset_of!(Bvh, headers) == 208);
bt_class!("14btQuantizedBvh";7,[];0=>destroy,1=>dispose,2=>save,3=>data_size,4=>serialize,5=>load_float,6=>load_double);

impl Bvh {
    fn new(table: *const ()) -> Self {
        Self {
            table,
            grid: Grid {
                min: Vector::new([-f32::MAX; 3]),
                max: Vector::new([f32::MAX; 3]),
                scale: Vector::new([0.; 3]),
            },
            version: 289,
            count: 0,
            packed: false,
            leaves: Array::default(),
            nodes: Array::default(),
            short_leaves: Array::default(),
            short_nodes: Array::default(),
            mode: 0,
            headers: Array::default(),
            header_count: 0,
        }
    }
    fn builder(&mut self) -> Builder {
        let (leaves, nodes) = if self.packed {
            (self.short_leaves.data.cast(), self.short_nodes.data.cast())
        } else {
            (self.leaves.data.cast(), self.nodes.data.cast())
        };
        Builder {
            leaves,
            nodes,
            headers: (&raw mut self.headers).cast(),
            append: add_header,
            grid: self.grid,
            compressed: self.packed,
        }
    }
    unsafe fn add_root(&mut self, i: i32, small_only: bool) {
        unsafe {
            let Some(q) = self.short_nodes.get(i as usize) else {
                return;
            };
            let n = if q.index >= 0 { 1 } else { -q.index };
            if !small_only || n <= SUBTREE_LIMIT as i32 {
                add_header((&raw mut self.headers).cast(), &q.bounds, i, n)
            }
        }
    }
    unsafe fn build_all(&mut self) {
        let n = if self.packed {
            self.short_leaves.len
        } else {
            self.leaves.len
        };
        let size = n.checked_mul(2).expect("BVH exceeds index range");
        unsafe {
            // The last node is reserved in the legacy layout. It is never
            // traversed but can be included in a serialized array.
            if self.packed {
                let dest = self.short_nodes.resize_raw(size);
                if size > 0 {
                    dest.add(size as usize - 1).write_bytes(0, 1)
                }
            } else {
                let dest = self.nodes.resize_raw(size);
                if size > 0 {
                    dest.add(size as usize - 1).write_bytes(0, 1)
                }
            }
            self.count = 0;
            build(self, 0, n);
            if self.packed && n > 0 && self.headers.len == 0 {
                self.add_root(0, false)
            }
            self.header_count = self.headers.len;
            self.short_leaves.clear();
            self.leaves.clear()
        }
    }
    unsafe fn tree(&self, callback: Handle, packed: bool) -> Tree {
        let (nodes, n) = if packed {
            (self.short_nodes.data.cast(), self.short_nodes.len)
        } else {
            (self.nodes.data.cast(), self.nodes.len)
        };
        Tree {
            nodes,
            count: self.count.min(n),
            callback,
            emit,
        }
    }
}
extern "C" fn add_header(p: Handle, b: &Compressed, i: i32, len: i32) {
    unsafe {
        (*p.cast::<Array<Header>>()).push(Header {
            bounds: *b,
            root: i,
            len,
            padding: [MaybeUninit::new(0); 3],
        })
    }
}
extern "C" fn emit(cb: Handle, part: i32, face: i32) {
    unsafe { method::<extern "C" fn(Handle, i32, i32)>(cb, 2)(cb, part, face) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvh13buildInternalEv")]
unsafe extern "C" fn build_internal(p: &mut Bvh) {
    p.packed = true;
    unsafe { p.build_all() }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvh13swapLeafNodesEii")]
unsafe extern "C" fn swap(p: &mut Bvh, i: i32, j: i32) {
    unsafe {
        if p.packed {
            std::ptr::swap(
                p.short_leaves.data.add(i as usize),
                p.short_leaves.data.add(j as usize),
            )
        } else {
            std::ptr::swap(p.leaves.data.add(i as usize), p.leaves.data.add(j as usize))
        }
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvh17calcSplittingAxisEii")]
unsafe extern "C" fn axis(p: &mut Bvh, first: i32, end: i32) -> i32 {
    unsafe { lich_bvh_build(&p.builder(), first, end, 1, 0, 0) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvh20updateSubtreeHeadersEii")]
unsafe extern "C" fn subtrees(p: &mut Bvh, left: i32, right: i32) {
    unsafe {
        p.add_root(left, true);
        p.add_root(right, true)
    }
    p.header_count = p.headers.len;
}

extern "C" fn quantize(p: &mut Bvh, a: &Vector, b: &Vector, m: f32) {
    p.grid = Grid::new(a.0, b.0, m);
    p.packed = true;
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvh25sortAndCalcSplittingIndexEiii")]
unsafe extern "C" fn split(p: &mut Bvh, first: i32, end: i32, axis: i32) -> i32 {
    unsafe { lich_bvh_build(&p.builder(), first, end, 2, axis, 0) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvh30assignInternalNodeFromLeafNodeEii")]
unsafe extern "C" fn assign(p: &mut Bvh, into: i32, from: i32) {
    unsafe {
        if p.packed {
            p.short_nodes
                .data
                .add(into as usize)
                .write(*p.short_leaves.data.add(from as usize))
        } else {
            p.nodes
                .data
                .add(into as usize)
                .write(*p.leaves.data.add(from as usize))
        }
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvh32getAlignmentSerializationPaddingEv")]
extern "C" fn padding() -> u32 {
    0
}

unsafe extern "C" fn build(p: &mut Bvh, first: i32, end: i32) {
    if end > first {
        p.count = unsafe { lich_bvh_build(&p.builder(), first, end, 0, 0, p.count) };
        p.header_count = p.headers.len;
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvhC1ERS_b")]
unsafe extern "C" fn in_place(p: *mut Bvh, src: *const Bvh, _owns: bool) {
    // Placement constructor only. The caller has already restored the
    // scalar fields; uninitialized array storage must not be read.
    unsafe {
        let grid = (&raw const (*src).grid).read();
        (&raw mut (*p).table).write(VIRTUALS);
        (&raw mut (*p).grid).write(grid);
        (&raw mut (*p).version).write(289);
        (&raw mut (*p).leaves).write(Array::default());
        (&raw mut (*p).nodes).write(Array::default());
        (&raw mut (*p).short_leaves).write(Array::default());
        (&raw mut (*p).short_nodes).write(Array::default());
        (&raw mut (*p).headers).write(Array::default())
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvhC1Ev")]
unsafe extern "C" fn init(p: *mut Bvh) {
    unsafe { p.write(Bvh::new(VIRTUALS)) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvhC2ERS_b")]
unsafe extern "C" fn in_place_base(p: *mut Bvh, src: *const Bvh, owns: bool) {
    unsafe { in_place(p, src, owns) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvhC2Ev")]
unsafe extern "C" fn init_base(p: *mut Bvh) {
    unsafe { init(p) }
}

unsafe extern "C" fn dispose(p: *mut Bvh) {
    unsafe {
        destroy(&mut *p);
        release(p.cast())
    }
}

unsafe extern "C" fn destroy(p: &mut Bvh) {
    unsafe {
        p.headers.clear();
        p.short_nodes.clear();
        p.short_leaves.clear();
        p.nodes.clear();
        p.leaves.clear()
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvhD2Ev")]
unsafe extern "C" fn destroy_base(p: &mut Bvh) {
    unsafe { destroy(p) }
}

unsafe extern "C" fn walk(p: &Bvh, cb: Raw, a: &Vector, b: &Vector) {
    unsafe {
        lich_bvh_steps(lich_bvh_report(
            &p.tree(cb, false),
            null(),
            a,
            b,
            0,
            null(),
            0,
        ))
    }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK14btQuantizedBvh25reportRayOverlappingNodexEP21btNodeOverlapCallbackRK9btVector3S4_"))]
pub(in super::super) unsafe extern "C" fn ray(p: &Bvh, cb: Raw, a: &Vector, b: &Vector) {
    let zero = Vector::new([0.; 3]);
    unsafe { sweep(p, cb, a, b, &zero, &zero) }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK14btQuantizedBvh26reportAabbOverlappingNodexEP21btNodeOverlapCallbackRK9btVector3S4_"))]
pub(in super::super) unsafe extern "C" fn query(p: &Bvh, cb: Raw, a: &Vector, b: &Vector) {
    unsafe {
        if p.packed {
            lich_bvh_steps(lich_bvh_report(
                &p.tree(cb, true),
                &p.grid,
                a,
                b,
                p.mode,
                p.headers.data,
                p.headers.len,
            ))
        } else {
            walk(p, cb, a, b)
        }
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZNK14btQuantizedBvh26walkStacklessQuantizedTreeEP21btNodeOverlapCallbackPtS2_ii")]
unsafe extern "C" fn packed(p: &Bvh, cb: Raw, a: &Packed, b: &Packed, i: i32, j: i32) {
    unsafe { lich_bvh_steps(lich_bvh_packed(&p.tree(cb, true), a, b, i, j, null(), -1)) }
}

unsafe extern "C" fn sweep_full(
    p: &Bvh,
    cb: Raw,
    a: &Vector,
    b: &Vector,
    lo: &Vector,
    hi: &Vector,
    i: i32,
    j: i32,
) {
    unsafe {
        lich_bvh_steps(lich_bvh_sweep(
            &p.tree(cb, false),
            null(),
            a,
            b,
            lo,
            hi,
            i,
            j,
        ))
    }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK14btQuantizedBvh29reportBoxCastOverlappingNodexEP21btNodeOverlapCallbackRK9btVector3S4_S4_S4_"))]
pub(in super::super) unsafe extern "C" fn sweep(
    p: &Bvh,
    cb: Raw,
    a: &Vector,
    b: &Vector,
    lo: &Vector,
    hi: &Vector,
) {
    unsafe {
        if p.packed {
            sweep_packed(p, cb, a, b, lo, hi, 0, p.count)
        } else {
            sweep_full(p, cb, a, b, lo, hi, 0, p.count)
        }
    }
}

unsafe extern "C" fn sweep_packed(
    p: &Bvh,
    cb: Raw,
    a: &Vector,
    b: &Vector,
    lo: &Vector,
    hi: &Vector,
    i: i32,
    j: i32,
) {
    unsafe {
        lich_bvh_steps(lich_bvh_sweep(
            &p.tree(cb, true),
            &p.grid,
            a,
            b,
            lo,
            hi,
            i,
            j,
        ))
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZNK14btQuantizedBvh39walkStacklessQuantizedTreeCacheFriendlyEP21btNodeOverlapCallbackPtS2_")]
unsafe extern "C" fn cache_walk(p: &Bvh, cb: Raw, a: &Packed, b: &Packed) {
    unsafe {
        lich_bvh_steps(lich_bvh_packed(
            &p.tree(cb, true),
            a,
            b,
            0,
            0,
            p.headers.data,
            p.headers.len,
        ))
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZNK14btQuantizedBvh42walkRecursiveQuantizedTreeAgainstQueryAabbEPK18btQuantizedBvhNodeP21btNodeOverlapCallbackPtS5_")]
unsafe extern "C" fn recursive(_p: &Bvh, q: *const Quantized, cb: Raw, a: &Packed, b: &Packed) {
    unsafe {
        let n = if (*q).index >= 0 { 1 } else { -(*q).index };
        let tree = Tree {
            nodes: q.cast(),
            count: n,
            callback: cb,
            emit,
        };
        lich_bvh_packed(&tree, a, b, 0, n, null(), -1);
    }
}

// Legacy in-place records include space for the object's ABI header, but
// only the grid and scalar fields carry meaning. Never persist a vptr,
// allocator state, stale pointers or the padding bytes of an interior node.
fn encoded_len(n: i32, packed: bool, headers: i32) -> Option<u32> {
    u32::try_from(n)
        .ok()?
        .checked_mul(if packed { 16 } else { 64 })?
        .checked_add(u32::try_from(headers).ok()?.checked_mul(32)?)?
        .checked_add(size_of::<Bvh>() as u32)
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK14btQuantizedBvh28calculateSerializeBufferSizeEv"))]
extern "C" fn byte_count(p: &Bvh) -> u32 {
    encoded_len(p.count, p.packed, p.headers.len).unwrap_or(0)
}

fn endian(x: i32, swap: bool) -> i32 {
    if swap { x.swap_bytes() } else { x }
}
fn swap_vec(v: Vector) -> Vector {
    Vector::new(v.0.map(|f| f32::from_bits(f.to_bits().swap_bytes())))
}
fn convert(b: Compressed, swap: bool) -> Compressed {
    if swap {
        Compressed {
            min: b.min.map(u16::swap_bytes),
            max: b.max.map(u16::swap_bytes),
        }
    } else {
        b
    }
}
fn grid_bytes(g: Grid, swap: bool) -> Grid {
    if swap {
        Grid {
            min: swap_vec(g.min),
            max: swap_vec(g.max),
            scale: swap_vec(g.scale),
        }
    } else {
        g
    }
}
fn packed_bytes(q: Quantized, swap: bool) -> Quantized {
    Quantized {
        bounds: convert(q.bounds, swap),
        index: endian(q.index, swap),
    }
}
fn header_bytes(h: Header, swap: bool) -> Header {
    Header {
        bounds: convert(h.bounds, swap),
        root: endian(h.root, swap),
        len: endian(h.len, swap),
        padding: [MaybeUninit::new(0); 3],
    }
}
fn full_bytes(n: Original, swap: bool) -> Original {
    let mut out = n;
    if swap {
        out.bounds.min = swap_vec(n.bounds.min);
        out.bounds.max = swap_vec(n.bounds.max);
        out.escape = n.escape.swap_bytes();
    }
    out.padding = [MaybeUninit::new(0); 20];
    // Index fields are only initialized on leaves. -1 is byte-order invariant.
    if n.escape == -1 {
        unsafe {
            out.part.write(endian(n.part.assume_init(), swap));
            out.triangle.write(endian(n.triangle.assume_init(), swap));
        }
    } else {
        out.part.write(0);
        out.triangle.write(0);
    }
    out
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK14btQuantizedBvh9serializeEPvjb"))]
unsafe extern "C" fn save(p: &Bvh, buf: Raw, len: u32, swap: bool) -> bool {
    let size = byte_count(p);
    let active = if p.packed {
        p.short_nodes.len
    } else {
        p.nodes.len
    };
    if buf.is_null()
        || !buf.cast::<Bvh>().is_aligned()
        || size == 0
        || len < size
        || p.count > active
    {
        return false;
    }
    unsafe {
        buf.write_bytes(0, size_of::<Bvh>());
        store(buf, 8, grid_bytes(p.grid, swap));
        store(buf, 60, endian(p.count, swap));
        store(buf, 64, u8::from(p.packed));
        store(buf, 200, endian(p.mode, swap));
        store(buf, 240, endian(p.headers.len, swap));
        let mut dst = buf.cast::<u8>().add(size_of::<Bvh>());
        if p.packed {
            for i in 0..p.count as usize {
                dst.cast::<Quantized>()
                    .write(packed_bytes(*p.short_nodes.data.add(i), swap));
                dst = dst.add(16)
            }
        } else {
            for i in 0..p.count as usize {
                dst.cast::<Original>()
                    .write(full_bytes(*p.nodes.data.add(i), swap));
                dst = dst.add(64)
            }
        }
        for i in 0..p.headers.len as usize {
            dst.cast::<Header>()
                .write(header_bytes(*p.headers.data.add(i), swap));
            dst = dst.add(32)
        }
    }
    true
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btQuantizedBvh18deSerializeInPlaceEPvjb")]
unsafe extern "C" fn restore(buf: Raw, len: u32, swap: bool) -> *mut Bvh {
    if buf.is_null() || !buf.cast::<Bvh>().is_aligned() || (len as usize) < size_of::<Bvh>() {
        return null_mut();
    }
    unsafe {
        let n = endian(read(buf, 60), swap);
        let packed = read::<u8>(buf, 64) != 0;
        let headers = endian(read(buf, 240), swap);
        if !matches!(encoded_len(n,packed,headers),Some(size) if size<=len) {
            return null_mut();
        }
        let mut tree = Bvh::new(VIRTUALS);
        tree.grid = grid_bytes(read(buf, 8), swap);
        tree.packed = packed;
        tree.count = n;
        tree.mode = endian(read(buf, 200), swap);
        tree.header_count = headers;
        let data = buf.cast::<u8>().add(size_of::<Bvh>());
        if packed {
            tree.short_nodes = Array::borrowed(data.cast(), n);
            if swap {
                for i in 0..n as usize {
                    let ptr = tree.short_nodes.data.add(i);
                    ptr.write(packed_bytes(*ptr, true))
                }
            }
        } else {
            tree.nodes = Array::borrowed(data.cast(), n);
            if swap {
                for i in 0..n as usize {
                    let ptr = tree.nodes.data.add(i);
                    ptr.write(full_bytes(*ptr, true))
                }
            }
        }
        let sub = data.add(n as usize * if packed { 16 } else { 64 });
        tree.headers = Array::borrowed(sub.cast(), headers);
        if swap {
            for i in 0..headers as usize {
                let ptr = tree.headers.data.add(i);
                ptr.write(header_bytes(*ptr, true))
            }
        }
        buf.cast::<Bvh>().write(tree);
        buf.cast()
    }
}

// The DNA representation uses arrays in separate chunks, unlike the
// in-place view above. Read both supported precisions, emit btScalar=f32.
extern "C" fn data_size(_p: Object) -> i32 {
    96
}
unsafe fn read_vec(p: Object, offset: usize, double: bool) -> Vector {
    unsafe {
        if double {
            Vector::new(read::<[f64; 3]>(p, offset).map(|x| x as f32))
        } else {
            read(p, offset)
        }
    }
}
unsafe fn decode(p: &mut Bvh, src: Object, double: bool) {
    let width = if double { 32 } else { 16 };
    let base = 3 * width;
    unsafe {
        p.grid = Grid {
            min: read_vec(src, 0, double),
            max: read_vec(src, width, double),
            scale: read_vec(src, 2 * width, double),
        };
        p.count = read(src, base);
        p.packed = read::<i32>(src, base + 4) != 0;
        let n = read::<i32>(src, base + 8).max(0);
        let m = read::<i32>(src, base + 12).max(0);
        let full = read::<Object>(src, base + 16);
        let packed = read::<*const Quantized>(src, base + 24);
        let (mode, sub) = if double { (128, 136) } else { (88, 80) };
        p.mode = read(src, mode);
        p.header_count = read::<i32>(src, mode + 4).max(0);
        let headers = read::<Object>(src, sub);
        let dest = p.nodes.resize_raw(n);
        for i in 0..n as usize {
            let start = (2 * width + 16) * i;
            let tags = start + 2 * width;
            dest.add(i).write(Original {
                bounds: Bounds {
                    min: read_vec(full, start, double),
                    max: read_vec(full, start + width, double),
                },
                escape: read(full, tags),
                part: read(full, tags + 4),
                triangle: read(full, tags + 8),
                padding: [MaybeUninit::new(0); 20],
            });
        }
        p.short_nodes.replace(packed, m);
        let dest = p.headers.resize_raw(p.header_count);
        for i in 0..p.header_count as usize {
            dest.add(i).write(Header {
                root: read(headers, 20 * i),
                len: read(headers, 20 * i + 4),
                bounds: read(headers, 20 * i + 8),
                padding: [MaybeUninit::new(0); 3],
            })
        }
    }
}

unsafe extern "C" fn load_float(p: &mut Bvh, src: Object) {
    unsafe { decode(p, src, false) }
}

unsafe extern "C" fn load_double(p: &mut Bvh, src: Object) {
    unsafe { decode(p, src, true) }
}

unsafe extern "C" fn serialize(p: &Bvh, data: Raw, s: Raw) -> Name {
    unsafe {
        store(data, 0, p.grid);
        store(data, 48, p.count);
        store(data, 52, i32::from(p.packed));
        store(data, 56, p.nodes.len);
        store(data, 60, p.short_nodes.len);
        store(data, 88, p.mode);
        store(data, 92, p.headers.len);
        for (slot, width, n, source, label) in [
            (
                64,
                48,
                p.nodes.len,
                p.nodes.data.cast::<c_void>(),
                c"btOptimizedBvhNodeData",
            ),
            (
                72,
                16,
                p.short_nodes.len,
                p.short_nodes.data.cast(),
                c"btQuantizedBvhNodeData",
            ),
            (
                80,
                20,
                p.headers.len,
                p.headers.data.cast(),
                c"btBvhSubtreeInfoData",
            ),
        ] {
            let id = if n > 0 { unique(s, source) } else { null_mut() };
            store(data, slot, id);
            if id.is_null() {
                continue;
            }
            let (chunk, dst) = allocate(s, width, n);
            match slot {
                64 => {
                    for i in 0..n as usize {
                        let node = full_bytes(*p.nodes.data.add(i), false);
                        std::ptr::copy_nonoverlapping(
                            (&raw const node).cast::<u8>(),
                            dst.cast::<u8>().add(i * width),
                            width,
                        );
                    }
                }
                72 => std::ptr::copy_nonoverlapping(p.short_nodes.data, dst.cast(), n as usize),
                _ => {
                    for i in 0..n as usize {
                        let header = &*p.headers.data.add(i);
                        store(dst, 20 * i, header.root);
                        store(dst, 20 * i + 4, header.len);
                        store(dst, 20 * i + 8, header.bounds);
                    }
                }
            }
            finish(s, chunk, label.as_ptr(), b"ARAY", source)
        }
    }
    c"btQuantizedBvhFloatData".as_ptr()
}
pub(in super::super) mod optimized {
    use super::*;
    bt_class!("14btOptimizedBvh", super::INFO;8,super::SLOTS;
        0=>drop_self,1=>free,7=>save);
    #[cfg(not(feature = "game"))]
    extern "C" fn acquire(mesh: Handle, index: i32, out: *mut MeshBuffer) {
        unsafe {
            let scale = &*mesh.cast::<u8>().add(8).cast::<Vector>();
            out.write(striding::lock(mesh, index, scale))
        }
    }
    #[cfg(not(feature = "game"))]
    extern "C" fn unlock(mesh: Handle, index: i32) {
        unsafe { striding::unlock(mesh, index) }
    }
    #[cfg(not(feature = "game"))]
    fn view(p: &mut Bvh, mesh: Handle) -> Refit {
        Refit {
            grid: p.grid,
            nodes: p.short_nodes.data,
            count: p.count,
            header_count: p.headers.len,
            headers: p.headers.data,
            mesh,
            lock: acquire,
            unlock,
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN14btOptimizedBvh12refitPartialEP23btStridingMeshInterfaceRK9btVector3S4_")]
    pub(in super::super::super) unsafe extern "C" fn partial(
        p: &mut Bvh,
        mesh: Handle,
        a: &Vector,
        b: &Vector,
    ) {
        if p.packed {
            unsafe { lich_bvh_refit(&view(p, mesh), a, b, -1, 0) }
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN14btOptimizedBvh14updateBvhNodesEP23btStridingMeshInterfaceiii")]
    unsafe extern "C" fn update(p: &mut Bvh, mesh: Handle, start: i32, end: i32, _index: i32) {
        if p.packed {
            unsafe { lich_bvh_refit(&view(p, mesh), null(), null(), start, end) }
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN14btOptimizedBvh18deSerializeInPlaceEPvjb")]
    unsafe extern "C" fn deserialize(buf: Raw, n: u32, swap: bool) -> *mut Bvh {
        unsafe { restore(buf, n, swap) }
    }
    #[repr(C)]
    struct Source {
        table: *const (),
        tree: *mut Bvh,
    }
    unsafe extern "C" fn visit(ctx: &Source, tri: &[Vector; 3], part: i32, face: i32) {
        let p = unsafe { &mut *ctx.tree };
        unsafe {
            if p.packed {
                let mut q = MaybeUninit::uninit();
                lich_bvh_leaf(tri, part, face, &p.grid, (&raw mut q).cast());
                p.short_leaves.push(q.assume_init());
            } else {
                let mut q = MaybeUninit::uninit();
                lich_bvh_leaf(tri, part, face, null(), (&raw mut q).cast());
                p.leaves.push(q.assume_init());
            }
        }
    }
    #[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN14btOptimizedBvh5buildEP23btStridingMeshInterfacebRK9btVector3S4_"))]
    pub(in super::super::super) unsafe extern "C" fn construct(
        p: &mut Bvh,
        mesh: Handle,
        packed: bool,
        a: &Vector,
        b: &Vector,
    ) {
        static TABLE: Pointers<3> = Pointers([null(), null(), visit as *const ()]);
        p.packed = packed;
        let (lo, hi) = if packed {
            quantize(p, a, b, 1.);
            (p.grid.min, p.grid.max)
        } else {
            (Vector::new([-1e18; 3]), Vector::new([1e18; 3]))
        };
        let mut sink = Source {
            table: TABLE.0.as_ptr().cast(),
            tree: p,
        };
        unsafe {
            striding::walk(mesh, (&raw mut sink).cast(), &lo, &hi);
            p.build_all()
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN14btOptimizedBvh5refitEP23btStridingMeshInterfaceRK9btVector3S4_")]
    pub(in super::super::super) unsafe extern "C" fn refit(
        p: &mut Bvh,
        mesh: Handle,
        a: &Vector,
        b: &Vector,
    ) {
        if p.packed {
            quantize(p, a, b, 1.);
            unsafe { lich_bvh_refit(&view(p, mesh), null(), null(), -1, 0) }
        }
    }
    #[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN14btOptimizedBvhC1Ev"))]
    pub(in super::super::super) unsafe extern "C" fn init(p: *mut Bvh) {
        unsafe { p.write(Bvh::new(VIRTUALS)) }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN14btOptimizedBvhC2Ev")]
    unsafe extern "C" fn init_base(p: *mut Bvh) {
        unsafe { init(p) }
    }
    pub(in super::super::super) unsafe extern "C" fn free(p: *mut Bvh) {
        unsafe { dispose(p) }
    }
    #[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN14btOptimizedBvhD1Ev"))]
    unsafe extern "C" fn drop_self(p: &mut Bvh) {
        unsafe { destroy(p) }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN14btOptimizedBvhD2Ev")]
    unsafe extern "C" fn drop_base(p: &mut Bvh) {
        unsafe { destroy(p) }
    }
}
