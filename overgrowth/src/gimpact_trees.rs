// Altered Rust translation of Bullet 2.89 btGImpactBvh and btGImpactQuantizedBvh.
// Copyright Francisco Leon Najera and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{Object, field, read},
    bullet_array::{Array, method},
};
use super::*;
#[repr(C)]
struct Nodes<T> {
    count: i32,
    nodes: Array<T>,
}
type Full = Nodes<Primitive>;
#[repr(C)]
struct Quantized {
    list: Nodes<Node>,
    bounds: MaybeUninit<Bounds>,
    step: MaybeUninit<Vector>,
}
#[repr(C)]
struct Bvh<T> {
    tree: T,
    manager: Handle,
}
const _: () = {
    assert!(size_of::<Bvh<Full>>() == 48 && size_of::<Bvh<Quantized>>() == 96);
    assert!(std::mem::offset_of!(Quantized, bounds) == 40);
};

unsafe extern "C" {
    #[link_name = "_ZTIN22btGImpactMeshShapePart23TrimeshPrimitiveManagerE"]
    static MESH_TYPE: u8;
}
unsafe fn source(m: Handle) -> PrimitiveSource {
    unsafe {
        let count = method::<extern "C" fn(Handle) -> i32>(m, 3)(m);
        let mut input = PrimitiveSource {
            manager: m,
            fetch: None,
            mesh: std::mem::zeroed(),
            margin: 0.,
            count,
        };
        // A custom manager can override the box method. Its type must match
        // exactly before we borrow the locked triangle streams directly.
        if read::<*const *const u8>(m, 0).sub(1).read() == &raw const MESH_TYPE {
            input.margin = read(m, 8);
            if read::<i32>(m, 44) > 0 {
                input.mesh = MeshBuffer {
                    vertices: read(m, 48),
                    faces: read(m, 72),
                    scale: field(m, 24),
                    vertex_count: read(m, 56),
                    face_count: read(m, 84),
                    vertex_stride: read(m, 64),
                    index_stride: read(m, 80),
                    vertex_type: read(m, 60),
                    index_type: read(m, 88),
                };
            }
        } else {
            input.fetch = Some(method(m, 4))
        }
        input
    }
}
unsafe fn collect(m: Handle) -> Array<Primitive> {
    let mut a = Array::default();
    unsafe {
        let s = source(m);
        if (1..=0x3fff_ffff).contains(&s.count) {
            a.len = lich_gi_collect(&s, a.resize_raw(s.count))
        }
    }
    a
}
extern "C" fn hit(out: Handle, i: i32) {
    unsafe { (*out.cast::<Array<i32>>()).push(i) }
}
extern "C" fn pair(out: Handle, i: i32, j: i32) {
    unsafe { (*out.cast::<Array<[i32; 2]>>()).push([i, j]) }
}

impl Full {
    fn view(&self) -> FullView {
        FullView {
            nodes: self.nodes.data,
            count: self.count,
        }
    }
}
impl Quantized {
    fn view(&self) -> View {
        View {
            nodes: self.list.nodes.data,
            count: self.list.count,
            bounds: self.bounds.as_ptr(),
            step: self.step.as_ptr().cast(),
        }
    }
}
impl<T> Nodes<T> {
    unsafe fn prepare(&mut self, n: i32) -> bool {
        self.count = 0;
        // Empty trees retain a zero sentinel for getGlobalBox.
        unsafe {
            if n == 0 {
                self.nodes.resize_raw(1).write_bytes(0, 1);
                return false;
            }
            self.nodes
                .resize_raw(n.checked_mul(2).expect("too many mesh faces"));
        }
        true
    }
}
#[unsafe(export_name = "_ZN12btGImpactBvh14find_collisionEPS_RK11btTransformS0_S3_R9btPairSet")]
unsafe extern "C" fn pairs(x: &Full, a: &Transform, y: &Full, b: &Transform, out: Handle) {
    if x.count > 0 && y.count > 0 {
        unsafe { lich_gi_full_pairs(&x.view(), a, &y.view(), b, out, pair) }
    }
}
#[unsafe(export_name = "_ZN12btGImpactBvh5refitEv")]
unsafe extern "C" fn refit(b: &mut Bvh<Full>) {
    unsafe {
        if b.tree.count == 0 || !lich_gi_full_refit(&b.tree.view(), &source(b.manager)) {
            build(b)
        }
    }
}
#[unsafe(export_name = "_ZN12btGImpactBvh8buildSetEv")]
unsafe extern "C" fn build(b: &mut Bvh<Full>) {
    unsafe {
        let mut faces = collect(b.manager);
        build_tree(&mut b.tree, &mut faces);
        faces.clear()
    }
}
#[unsafe(export_name = "_ZN9btBvhTree10build_treeER18GIM_BVH_DATA_ARRAY")]
unsafe extern "C" fn build_tree(t: &mut Full, faces: &mut Array<Primitive>) {
    unsafe {
        if t.prepare(faces.len) {
            subtree(t, faces, 0, faces.len)
        }
    }
}
#[unsafe(export_name = "_ZN9btBvhTree15_build_sub_treeER18GIM_BVH_DATA_ARRAYii")]
unsafe extern "C" fn subtree(t: &mut Full, faces: &mut Array<Primitive>, start: i32, end: i32) {
    if start < end {
        unsafe {
            t.count += lich_gi_full_build(
                faces.data.add(start as usize),
                end - start,
                t.nodes.data.add(t.count as usize).cast(),
            );
        }
    }
}
#[unsafe(export_name = "_ZN9btBvhTree20_calc_splitting_axisER18GIM_BVH_DATA_ARRAYii")]
unsafe extern "C" fn split_axis(_p: Object, faces: &Array<Primitive>, a: i32, b: i32) -> i32 {
    unsafe { lich_gi_axis(faces.data.add(a as usize), b - a) }
}
#[unsafe(export_name = "_ZN9btBvhTree30_sort_and_calc_splitting_indexER18GIM_BVH_DATA_ARRAYiii")]
unsafe extern "C" fn split_index(
    _p: Object,
    faces: &mut Array<Primitive>,
    a: i32,
    b: i32,
    axis: i32,
) -> i32 {
    unsafe { a + lich_gi_partition(faces.data.add(a as usize), b - a, axis) }
}
#[unsafe(export_name = "_ZNK12btGImpactBvh8boxQueryERK6btAABBR20btAlignedObjectArrayIiE")]
unsafe extern "C" fn box_query(t: &Full, b: &Bounds, out: *mut Array<i32>) -> bool {
    unsafe {
        if t.count > 0 {
            lich_gi_full_box(&t.view(), b, out.cast(), hit)
        }
        (*out).len > 0
    }
}
#[unsafe(export_name = "_ZNK12btGImpactBvh8rayQueryERK9btVector3S2_R20btAlignedObjectArrayIiE")]
unsafe extern "C" fn ray_query(t: &Full, d: &V, o: &V, out: *mut Array<i32>) -> bool {
    unsafe {
        if t.count > 0 {
            lich_gi_full_ray(&t.view(), d, o, out.cast(), hit)
        }
        (*out).len > 0
    }
}
#[unsafe(export_name = "_ZN18btQuantizedBvhTree10build_treeER18GIM_BVH_DATA_ARRAY")]
unsafe extern "C" fn quantized_tree(t: &mut Quantized, faces: &mut Array<Primitive>) {
    unsafe {
        if t.list.prepare(faces.len) {
            quantize(t, faces, 1.);
            q_subtree(t, faces, 0, faces.len)
        } else {
            t.bounds.write(Bounds::new([0.; 3], [0.; 3]));
            t.step.write(Vector::new([1.; 3]));
        }
    }
}
#[unsafe(export_name = "_ZN18btQuantizedBvhTree15_build_sub_treeER18GIM_BVH_DATA_ARRAYii")]
unsafe extern "C" fn q_subtree(
    t: &mut Quantized,
    faces: &mut Array<Primitive>,
    start: i32,
    end: i32,
) {
    if start < end {
        let list = &mut t.list;
        unsafe {
            list.count += lich_gi_build(
                faces.data.add(start as usize),
                end - start,
                list.nodes.data.add(list.count as usize).cast(),
                t.bounds.assume_init_ref(),
                &t.step.assume_init_ref().xyz,
            );
        }
    }
}
#[unsafe(export_name = "_ZN18btQuantizedBvhTree17calc_quantizationER18GIM_BVH_DATA_ARRAYf")]
unsafe extern "C" fn quantize(t: &mut Quantized, faces: &Array<Primitive>, margin: f32) {
    if faces.len > 0 {
        unsafe { lich_gi_grid(faces.data, faces.len, margin, &mut t.bounds, &mut t.step) }
    }
}
#[unsafe(export_name = "_ZN18btQuantizedBvhTree20_calc_splitting_axisER18GIM_BVH_DATA_ARRAYii")]
unsafe extern "C" fn q_split(p: Object, faces: &Array<Primitive>, a: i32, b: i32) -> i32 {
    unsafe { split_axis(p, faces, a, b) }
}
#[unsafe(export_name = "_ZN18btQuantizedBvhTree30_sort_and_calc_splitting_indexER18GIM_BVH_DATA_ARRAYiii")]
unsafe extern "C" fn q_index(
    p: Object,
    faces: &mut Array<Primitive>,
    a: i32,
    b: i32,
    axis: i32,
) -> i32 {
    unsafe { split_index(p, faces, a, b, axis) }
}
#[unsafe(export_name = "_ZN21btGImpactQuantizedBvh14find_collisionEPKS_RK11btTransformS1_S4_R9btPairSet")]
unsafe extern "C" fn q_pairs(
    x: &Quantized,
    a: &Transform,
    y: &Quantized,
    b: &Transform,
    out: Handle,
) {
    if x.list.count > 0 && y.list.count > 0 {
        unsafe { lich_gi_pairs(&x.view(), a, &y.view(), b, out, pair) }
    }
}
#[unsafe(export_name = "_ZN21btGImpactQuantizedBvh5refitEv")]
unsafe extern "C" fn q_refit(b: &mut Bvh<Quantized>) {
    unsafe {
        if b.tree.list.count == 0 || !lich_gi_refit(&b.tree.view(), &source(b.manager)) {
            q_build(b)
        }
    }
}
#[unsafe(export_name = "_ZN21btGImpactQuantizedBvh8buildSetEv")]
unsafe extern "C" fn q_build(b: &mut Bvh<Quantized>) {
    unsafe {
        let mut faces = collect(b.manager);
        quantized_tree(&mut b.tree, &mut faces);
        faces.clear()
    }
}
#[unsafe(export_name = "_ZNK21btGImpactQuantizedBvh8boxQueryERK6btAABBR20btAlignedObjectArrayIiE")]
unsafe extern "C" fn q_box(t: &Quantized, b: &Bounds, out: *mut Array<i32>) -> bool {
    unsafe {
        if t.list.count > 0 {
            lich_gi_box(&t.view(), b, out.cast(), hit)
        }
        (*out).len > 0
    }
}
#[unsafe(export_name = "_ZNK21btGImpactQuantizedBvh8rayQueryERK9btVector3S2_R20btAlignedObjectArrayIiE")]
unsafe extern "C" fn q_ray(t: &Quantized, d: &V, o: &V, out: *mut Array<i32>) -> bool {
    unsafe {
        if t.list.count > 0 {
            lich_gi_ray(&t.view(), d, o, out.cast(), hit)
        }
        (*out).len > 0
    }
}

// GImpact embeds its quantized tree in each shape. The aligned arrays are
// owned by that shape and can outlive individual mesh locks.
pub(in super::super) unsafe fn create(p: Handle, m: Handle) {
    unsafe {
        p.cast::<Bvh<Quantized>>().write(Bvh {
            manager: m,
            tree: Quantized {
                list: Nodes {
                    count: 0,
                    nodes: Array::default(),
                },
                bounds: MaybeUninit::uninit(),
                step: MaybeUninit::uninit(),
            },
        })
    }
}
pub(in super::super) unsafe fn clear(p: Handle) {
    unsafe { (*p.cast::<Bvh<Quantized>>()).tree.list.nodes.clear() }
}
pub(in super::super) unsafe fn global(p: Handle) -> [V; 2] {
    unsafe {
        let b = &mut *p.cast::<Bvh<Quantized>>();
        q_refit(b);
        let view = b.tree.view();
        let bounds = view.grid().decode(view.nodes.read());
        [bounds.low.xyz, bounds.high.xyz]
    }
}
pub(in super::super) unsafe fn search(p: Object, a: V, b: V, ray: bool, out: &mut Array<i32>) {
    unsafe {
        let t = &*p.cast::<Quantized>();
        if ray {
            q_ray(t, &b, &a, out);
        } else {
            q_box(t, &Bounds::new(a, b), out);
        }
    }
}
pub(in super::super) fn face_bounds(face: [V; 3], margin: f32) -> [V; 2] {
    let b = triangle_bounds(face, margin);
    [b.low.xyz, b.high.xyz]
}

pub(in super::super) unsafe fn query_pairs(
    x: Object,
    a: Object,
    y: Object,
    b: Object,
    out: Handle,
) {
    unsafe { q_pairs(&*x.cast(), &*a.cast(), &*y.cast(), &*b.cast(), out) }
}
