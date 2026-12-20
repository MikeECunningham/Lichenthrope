// Altered Rust translation of Bullet 2.89 btGImpactCollisionAlgorithm.
// Copyright Francisco Leon Najera and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw, field, read, store},
    bullet_array::{Array, method},
    dispatcher::tables::lich_bt_gimpact_override,
    gimpact_bvh::api as trees,
    gimpact_shape::api::stream,
    gimpact_triangle as triangles,
    manifold::{
        algorithms::Info,
        api::{Manifold, Output, Wrapper},
    },
    mesh_bvh::{decode, vertex},
    shapes::api::{auxiliary::tetra, mesh_triangle},
};
use super::*;
use std::ptr::{self, null, null_mut};
type Body = *const Wrapper;
type Cache = *mut Manifold;
type ResultPtr = *mut Output;
#[repr(C)]
struct Algorithm {
    table: *const (),
    dispatcher: Raw,
    convex: Raw,
    manifold: Cache,
    out: ResultPtr,
    info: Object,
    ids: [[i32; 2]; 2],
}
type Owner = *mut Algorithm;
const _: () = assert!(size_of::<Algorithm>() == 64);
unsafe fn drop_algo(d: Raw, p: Raw) {
    unsafe {
        method::<extern "C" fn(Raw)>(p, 0)(p);
        method::<extern "C" fn(Raw, Raw)>(d, 15)(d, p)
    }
}
unsafe fn clear(p: Owner) {
    unsafe {
        let d = (*p).dispatcher;
        if !(*p).manifold.is_null() {
            method::<extern "C" fn(Raw, Cache)>(d, 4)(d, (*p).manifold);
            (*p).manifold = null_mut()
        }
        if !(*p).convex.is_null() {
            drop_algo(d, (*p).convex);
            (*p).convex = null_mut()
        }
        (*p).ids = [[-1; 2]; 2]
    }
}
unsafe fn bind(p: Owner, a: Body, b: Body) {
    unsafe {
        if (*p).manifold.is_null() {
            let d = (*p).dispatcher;
            (*p).manifold = method::<extern "C" fn(Raw, Object, Object) -> Cache>(d, 3)(
                d,
                (*a).body.cast(),
                (*b).body.cast(),
            )
        }
        (*(*p).out).manifold = (*p).manifold
    }
}
unsafe fn find(p: Owner, a: Body, b: Body) -> Raw {
    unsafe {
        bind(p, a, b);
        let d = (*p).dispatcher;
        method::<extern "C" fn(Raw, Body, Body, Cache, i32) -> Raw>(d, 2)(d, a, b, (*p).manifold, 1)
    }
}
unsafe fn ids(p: Owner) {
    unsafe {
        let out = (*p).out;
        for i in 0..2 {
            let [face, part] = (*p).ids[i];
            method::<extern "C" fn(ResultPtr, i32, i32)>(out.cast(), 2 + i)(out, part, face)
        }
    }
}
unsafe fn wrap(parent: Body, shape: Object, t: &Frame, [index, part]: [i32; 2]) -> Wrapper {
    unsafe {
        Wrapper {
            parent,
            shape,
            world: ptr::from_ref(t).cast(),
            body: (*parent).body,
            pre_transform: null(),
            index,
            part,
        }
    }
}
unsafe fn with_child(out: ResultPtr, child: &Wrapper, f: impl FnOnce()) {
    unsafe {
        let index = |out: ResultPtr| usize::from((*(*out).bodies[0]).body != child.body);
        let slot = index(out);
        let saved = (*out).bodies[slot];
        (*out).bodies[slot] = child;
        f();
        (*out).bodies[index(out)] = saved;
    }
}
unsafe fn frame<'a>(body: Body) -> &'a Frame {
    unsafe { &*(*body).world.cast() }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm15addContactPointEPK24btCollisionObjectWrapperS2_RK9btVector3S5_f")]
unsafe extern "C" fn point(p: Owner, a: Body, b: Body, x: &Vector, n: &Vector, d: f32) {
    unsafe {
        ids(p);
        bind(p, a, b);
        let out = (*p).out;
        method::<extern "C" fn(ResultPtr, &Vector, &Vector, f32)>(out.cast(), 4)(out, n, x, d)
    }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm24shape_vs_shape_collisionEPK24btCollisionObjectWrapperS2_PK16btCollisionShapeS5_")]
unsafe extern "C" fn shape_pair(p: Owner, a: Body, b: Body, _: Object, _: Object) {
    unsafe {
        let algo = find(p, a, b);
        ids(p);
        method::<extern "C" fn(Raw, Body, Body, Object, ResultPtr)>(algo, 2)(
            algo,
            a,
            b,
            (*p).info,
            (*p).out,
        );
        drop_algo((*p).dispatcher, algo)
    }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm26convex_vs_convex_collisionEPK24btCollisionObjectWrapperS2_PK16btCollisionShapeS5_")]
unsafe extern "C" fn convex_pair(p: Owner, a: Body, b: Body, x: Object, y: Object) {
    unsafe {
        ids(p);
        let a = wrap(a, x, frame(a), (*p).ids[0]);
        let b = wrap(b, y, frame(b), (*p).ids[1]);
        if (*p).convex.is_null() {
            (*p).convex = find(p, &a, &b)
        }
        let algo = (*p).convex;
        method::<extern "C" fn(Raw, Body, Body, Object, ResultPtr)>(algo, 2)(
            algo,
            &a,
            &b,
            (*p).info,
            (*p).out,
        )
    }
}
unsafe fn scalar(s: Object, slot: usize) -> i32 {
    unsafe { method::<extern "C" fn(Object) -> i32>(s, slot)(s) }
}
unsafe fn flag(s: Object, slot: usize) -> bool {
    unsafe { method::<extern "C" fn(Object) -> bool>(s, slot)(s) }
}
unsafe fn margin(s: Object) -> f32 {
    unsafe { method::<extern "C" fn(Object) -> f32>(s, 12)(s) }
}
unsafe fn lock(s: Object, value: bool) {
    unsafe { method::<extern "C" fn(Object)>(s, if value { 28 } else { 29 })(s) }
}
unsafe fn parts(s: Object) -> i32 {
    unsafe {
        if scalar(s, 20) == 2 {
            (*s.byte_add(192).cast::<Array<Raw>>()).len
        } else {
            -1
        }
    }
}
unsafe fn part(s: Object, i: i32) -> Object {
    unsafe {
        if i < 0 {
            s
        } else {
            *(*s.byte_add(192).cast::<Array<Raw>>()).data.add(i as usize)
        }
    }
}
unsafe fn face(s: Object, i: i32) -> Option<[Vector; 3]> {
    unsafe { decode(&stream(s.byte_add(184)), i, true).map(|v| v.map(Vector::new)) }
}
unsafe fn bounds(s: Object, t: &Frame, out: *mut Aabb) {
    unsafe {
        method::<extern "C" fn(Object, &Frame, *mut Vector, *mut Vector)>(s, 2)(
            s,
            t,
            &raw mut (*out).min,
            &raw mut (*out).max,
        )
    }
}
struct SearchJob {
    s: [Object; 2],
    t: [*const Frame; 2],
    both: bool,
    output: Raw,
}
extern "C" fn count(ctx: Raw, rhs: bool) -> i32 {
    unsafe { scalar((*ctx.cast::<SearchJob>()).s[rhs as usize], 22) }
}
extern "C" fn box_child(ctx: Raw, rhs: bool, i: i32, t: &Frame, out: *mut Aabb) {
    unsafe {
        let j = &*ctx.cast::<SearchJob>();
        let s = j.s[rhs as usize];
        if !j.both && rhs {
            return bounds(s, t, out);
        }
        if scalar(s, 20) == 1 {
            lock(s, true);
            let v = face(s, i);
            lock(s, false);
            if v.is_none() {
                out.write(Aabb {
                    min: Vector::new([f32::MAX; 3]),
                    max: Vector::new([-f32::MAX; 3]),
                });
                return;
            }
        }
        method::<extern "C" fn(Object, i32, &Frame, *mut Vector, *mut Vector)>(s, 30)(
            s,
            i,
            t,
            &raw mut (*out).min,
            &raw mut (*out).max,
        )
    }
}
extern "C" fn push(ctx: Raw, a: i32, b: i32) {
    unsafe {
        let j = &*ctx.cast::<SearchJob>();
        if j.both {
            (*j.output.cast::<Array<[i32; 2]>>()).push([a, b])
        } else {
            (*j.output.cast::<Array<i32>>()).push(a)
        }
    }
}
extern "C" fn search_trees(ctx: Raw, q: *const Aabb) {
    unsafe {
        let j = &*ctx.cast::<SearchJob>();
        let [x, y] = j.s;
        if j.both {
            trees::query_pairs(
                x.byte_add(88),
                j.t[0].cast(),
                y.byte_add(88),
                j.t[1].cast(),
                j.output,
            )
        } else {
            trees::search(
                x.byte_add(88),
                (*q).min.0,
                (*q).max.0,
                false,
                &mut *j.output.cast(),
            )
        }
    }
}
unsafe fn search(a: &Frame, b: &Frame, x: Object, y: Object, output: Raw, both: bool) {
    unsafe {
        let mut job = SearchJob {
            s: [x, y],
            t: [a, b],
            both,
            output,
        };
        let accelerated = read::<i32>(x, 88) != 0 && (!both || read::<i32>(y, 88) != 0);
        lich_gimpact_find(&Search {
            ctx: (&raw mut job).cast(),
            a,
            b,
            both_meshes: both,
            accelerated,
            count,
            bounds: box_child,
            push,
            trees: search_trees,
        })
    }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm27gimpact_vs_shape_find_pairsERK11btTransformS2_PK23btGImpactShapeInterfacePK16btCollisionShapeR20btAlignedObjectArrayIiE")]
unsafe extern "C" fn shape_find(_: Owner, a: &Frame, b: &Frame, x: Object, y: Object, out: Raw) {
    unsafe { search(a, b, x, y, out, false) }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm29gimpact_vs_gimpact_find_pairsERK11btTransformS2_PK23btGImpactShapeInterfaceS5_R9btPairSet")]
unsafe extern "C" fn mesh_find(_: Owner, a: &Frame, b: &Frame, x: Object, y: Object, out: Raw) {
    unsafe { search(a, b, x, y, out, true) }
}

#[derive(Clone, Copy)]
struct Job {
    p: Owner,
    w: [Body; 2],
    s: [Object; 2],
    swapped: bool,
}
impl Job {
    fn batch(self, ctx: Raw, pairs: *const [i32; 2], count: i32) -> Pairs {
        unsafe {
            Pairs {
                ctx,
                pairs,
                count,
                faces: [&raw mut (*self.p).ids[0][0], &raw mut (*self.p).ids[1][0]],
            }
        }
    }
}
#[repr(C)]
struct Primitive {
    vertices: [Vector; 3],
    plane: [f32; 4],
    margin: f32,
    extra: f32,
}
#[repr(C)]
struct PairJob {
    job: Job,
    tri: [MaybeUninit<Primitive>; 2],
}
extern "C" fn load(ctx: Raw, a: i32, b: i32) -> bool {
    unsafe {
        let q = &mut *ctx.cast::<PairJob>();
        for ((s, dst), id) in q.job.s.into_iter().zip(&mut q.tri).zip([a, b]) {
            let Some(vertices) = face(s, id) else {
                return false;
            };
            dst.write(Primitive {
                vertices,
                plane: [0.; 4],
                margin: margin(s),
                extra: 0.,
            });
        }
        true
    }
}
extern "C" fn test(a: &Frame, b: &Frame, x: Raw, y: Raw, out: *mut TriangleContact) -> i32 {
    unsafe {
        triangles::intersect(
            ptr::from_ref(a).cast(),
            ptr::from_ref(b).cast(),
            x,
            y,
            out.cast(),
        )
    }
}
extern "C" fn submit(ctx: Raw, x: &Vector, n: &Vector, d: f32) {
    unsafe {
        let job = &*ctx.cast::<Job>();
        point(job.p, job.w[0], job.w[1], x, n, d)
    }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm21collide_sat_trianglesEPK24btCollisionObjectWrapperS2_PK22btGImpactMeshShapePartS5_PKii")]
unsafe extern "C" fn sat(
    p: Owner,
    a: Body,
    b: Body,
    x: Object,
    y: Object,
    pairs: *const [i32; 2],
    n: i32,
) {
    unsafe {
        let job = Job {
            p,
            w: [a, b],
            s: [x, y],
            swapped: false,
        };
        let mut q = PairJob {
            job,
            tri: [const { MaybeUninit::uninit() }; 2],
        };
        let batch = job.batch((&raw mut q).cast(), pairs, n);
        let mut result = MaybeUninit::uninit();
        let sat = Sat {
            transforms: [(*a).world.cast(), (*b).world.cast()],
            triangles: [q.tri[0].as_mut_ptr().cast(), q.tri[1].as_mut_ptr().cast()],
            result: result.as_mut_ptr(),
            load,
            test,
            submit,
        };
        for s in job.s {
            lock(s, true)
        }
        lich_gimpact_sat(&batch, &sat);
        for s in job.s {
            lock(s, false)
        }
    }
}

// Retrievers hold scratch triangle and tetrahedron storage across one
// locked batch, including its optionally computed polyhedral features.
struct Retriever {
    shape: Object,
    kind: i32,
    scratch: MaybeUninit<[u64; 24]>,
}
impl Retriever {
    unsafe fn new(s: Object) -> Self {
        unsafe {
            let tri = flag(s, 24);
            let kind = lich_gim_retriever(tri, !tri && flag(s, 25), tri && scalar(s, 20) == 1);
            let mut scratch = MaybeUninit::<[u64; 24]>::uninit();
            let p = scratch.as_mut_ptr().cast();
            match kind {
                1 | 2 => mesh_triangle(p, [Vector::new([0.; 3]); 3].as_ptr().cast(), 0.04),
                3 => {
                    tetra::init(p);
                    store(p, 116, 4_i32)
                }
                _ => {}
            }
            Self {
                shape: s,
                kind,
                scratch,
            }
        }
    }
    unsafe fn get(&mut self, i: i32) -> Object {
        unsafe {
            let s = self.shape;
            let p = self.scratch.as_mut_ptr().cast();
            match self.kind {
                1 => {
                    let Some(vertices) = face(s, i) else {
                        return null();
                    };
                    store(p, 60, margin(s));
                    store(p, 80, vertices)
                }
                2 | 3 => {
                    method::<extern "C" fn(Object, i32, Raw)>(s, 24 + self.kind as usize)(s, i, p)
                }
                _ => return method::<extern "C" fn(Object, i32) -> Object>(s, 32)(s, i),
            }
            p
        }
    }
}
impl Drop for Retriever {
    fn drop(&mut self) {
        if self.kind != 0 {
            unsafe {
                let p = self.scratch.as_mut_ptr().cast();
                method::<extern "C" fn(Raw)>(p, 0)(p)
            }
        }
    }
}
struct Children {
    job: Job,
    retrievers: [Retriever; 2],
    transforms: [bool; 2],
    frames: [Frame; 2],
}
extern "C" fn pair_child(ctx: Raw, a: i32, b: i32) {
    unsafe {
        let c = &mut *ctx.cast::<Children>();
        let j = c.job;
        let x = c.retrievers[0].get(a);
        let y = c.retrievers[1].get(b);
        if x.is_null() || y.is_null() {
            return;
        }
        let [ta, tb] = [0, 1].map(|i| {
            if c.transforms[i] {
                let s = j.s[i];
                let t = method::<extern "C" fn(Object, i32) -> Frame>(s, 33)(s, [a, b][i]);
                c.frames[i].compose(t)
            } else {
                *frame(j.w[i])
            }
        });
        let left = wrap(j.w[0], x, &ta, [a, (*j.p).ids[0][1]]);
        let right = wrap(j.w[1], y, &tb, [b, (*j.p).ids[1][1]]);
        convex_pair(j.p, &left, &right, x, y)
    }
}
extern "C" fn triangle_child(ctx: Raw, a: i32, b: i32) {
    unsafe {
        let c = &mut *ctx.cast::<Children>();
        let j = c.job;
        let x = c.retrievers[0].get(a);
        let y = c.retrievers[1].get(b);
        if !x.is_null() && !y.is_null() && triangles::conservative(x, y) {
            convex_pair(j.p, j.w[0], j.w[1], x, y)
        }
    }
}
unsafe fn general(job: Job, pairs: *const [i32; 2], n: i32, gjk: bool) {
    unsafe {
        for s in job.s {
            lock(s, true)
        }
        let mut c = Children {
            job,
            retrievers: job.s.map(|s| Retriever::new(s)),
            transforms: job.s.map(|s| !gjk && flag(s, 23)),
            frames: job.w.map(|x| *frame(x)),
        };
        let batch = job.batch((&raw mut c).cast(), pairs, n);
        lich_gimpact_pairs(&batch, gjk, if gjk { triangle_child } else { pair_child });
        for s in job.s {
            lock(s, false)
        }
    }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm21collide_gjk_trianglesEPK24btCollisionObjectWrapperS2_PK22btGImpactMeshShapePartS5_PKii")]
unsafe extern "C" fn gjk(
    p: Owner,
    a: Body,
    b: Body,
    x: Object,
    y: Object,
    pairs: *const [i32; 2],
    n: i32,
) {
    unsafe {
        general(
            Job {
                p,
                w: [a, b],
                s: [x, y],
                swapped: false,
            },
            pairs,
            n,
            true,
        )
    }
}
extern "C" fn mesh_part(ctx: Raw, a: i32, b: i32) {
    unsafe {
        let mut j = *ctx.cast::<Job>();
        let [wa, wb] = j.w;
        j.s = [part(j.s[0], a), part(j.s[1], b)];
        let [x, y] = j.s;
        let mut pairs = Array::<[i32; 2]>::default();
        mesh_find(j.p, frame(wa), frame(wb), x, y, (&raw mut pairs).cast());
        if pairs.len > 0 {
            if scalar(x, 20) == 1 && scalar(y, 20) == 1 {
                sat(j.p, wa, wb, x, y, pairs.data, pairs.len)
            } else {
                general(j, pairs.data, pairs.len, false)
            }
        }
        pairs.clear()
    }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm18gimpact_vs_gimpactEPK24btCollisionObjectWrapperS2_PK23btGImpactShapeInterfaceS5_")]
unsafe extern "C" fn meshes(p: Owner, a: Body, b: Body, x: Object, y: Object) {
    unsafe {
        let mut j = Job {
            p,
            w: [a, b],
            s: [x, y],
            swapped: false,
        };
        lich_gimpact_parts(&Parts {
            ctx: (&raw mut j).cast(),
            counts: [parts(x), parts(y)],
            slots: [&raw mut (*p).ids[0][1], &raw mut (*p).ids[1][1]],
            visit: mesh_part,
        })
    }
}
struct Selected {
    job: Job,
    source: Retriever,
}
extern "C" fn shape_child(ctx: Raw, i: i32) {
    unsafe {
        let c = &mut *ctx.cast::<Selected>();
        let j = c.job;
        let shape = c.source.get(i);
        if shape.is_null() {
            return;
        }
        let [a, b] = j.w;
        let child = wrap(a, shape, frame(a), (*j.p).ids[0]);
        with_child((*j.p).out, &child, || {
            if j.swapped {
                shape_pair(j.p, b, &child, j.s[1], shape)
            } else {
                shape_pair(j.p, &child, b, shape, j.s[1])
            }
        })
    }
}
extern "C" fn shape_part(ctx: Raw, index: i32, _: i32) {
    unsafe {
        let mut j = *ctx.cast::<Job>();
        let [a, b] = j.w;
        j.s[0] = part(j.s[0], index);
        let [x, y] = j.s;
        let kind = read::<i32>(y, 8);
        match lich_gimpact_route(
            scalar(x, 20) == 1,
            kind == 28,
            kind == 31,
            (21..30).contains(&kind),
        ) {
            1 => return plane(j.p, a, b, x, y, j.swapped),
            2 => return compound(j.p, a, b, x, y, j.swapped),
            3 => return concave(j.p, a, b, x, y, j.swapped),
            _ => {}
        }
        let mut list = Array::<i32>::default();
        shape_find(j.p, frame(a), frame(b), x, y, (&raw mut list).cast());
        if list.len > 0 {
            lock(x, true);
            let mut c = Selected {
                job: j,
                source: Retriever::new(x),
            };
            lich_gimpact_children(
                (&raw mut c).cast(),
                list.len,
                list.data,
                &raw mut (*j.p).ids[j.swapped as usize][0],
                shape_child,
            );
            lock(x, false)
        }
        list.clear()
    }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm16gimpact_vs_shapeEPK24btCollisionObjectWrapperS2_PK23btGImpactShapeInterfacePK16btCollisionShapeb")]
unsafe extern "C" fn shape(p: Owner, a: Body, b: Body, x: Object, y: Object, swapped: bool) {
    unsafe {
        let mut j = Job {
            p,
            w: [a, b],
            s: [x, y],
            swapped,
        };
        lich_gimpact_parts(&Parts {
            ctx: (&raw mut j).cast(),
            counts: [parts(x), -1],
            slots: [&raw mut (*p).ids[swapped as usize][1], null_mut()],
            visit: shape_part,
        })
    }
}
extern "C" fn compound_child(ctx: Raw, i: i32) {
    unsafe {
        let (j, t) = &*ctx.cast::<(Job, Frame)>();
        let s = j.s[1];
        let list = field::<Array<u8>>(s.cast_mut(), 32);
        let p = (*list).data.add(i as usize * 88).cast();
        let tr = t.compose(read(p, 0));
        let child = read::<Object>(p, 64);
        let w = wrap(j.w[1], child, &tr, [i, -1]);
        with_child((*j.p).out, &w, || {
            shape(j.p, j.w[0], &w, j.s[0], child, j.swapped)
        })
    }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm24gimpact_vs_compoundshapeEPK24btCollisionObjectWrapperS2_PK23btGImpactShapeInterfacePK15btCompoundShapeb")]
unsafe extern "C" fn compound(p: Owner, a: Body, b: Body, x: Object, y: Object, swapped: bool) {
    unsafe {
        let mut j = (
            Job {
                p,
                w: [a, b],
                s: [x, y],
                swapped,
            },
            *frame(b),
        );
        let count = (*field::<Array<u8>>(y.cast_mut(), 32)).len;
        lich_gimpact_children(
            (&raw mut j).cast(),
            count,
            null(),
            null_mut(),
            compound_child,
        )
    }
}
extern "C" fn start(ctx: Raw, m: *mut f32) -> i32 {
    unsafe {
        let x = (*ctx.cast::<Job>()).s[0];
        lock(x, true);
        m.write(margin(x));
        stream(x.byte_add(184)).vertex_count
    }
}
extern "C" fn get(ctx: Raw, i: i32, out: *mut Vector) {
    unsafe {
        let x = (*ctx.cast::<Job>()).s[0];
        out.write(Vector::new(
            vertex(&stream(x.byte_add(184)), i, true).unwrap_or([0.; 3]),
        ))
    }
}
extern "C" fn unlock(ctx: Raw) {
    unsafe { lock((*ctx.cast::<Job>()).s[0], false) }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm37gimpacttrimeshpart_vs_plane_collisionEPK24btCollisionObjectWrapperS2_PK22btGImpactMeshShapePartPK18btStaticPlaneShapeb")]
unsafe extern "C" fn plane(p: Owner, a: Body, b: Body, x: Object, y: Object, swapped: bool) {
    unsafe {
        let mut j = Job {
            p,
            w: if swapped { [b, a] } else { [a, b] },
            s: [x, y],
            swapped,
        };
        let mut span = MaybeUninit::uninit();
        bounds(x, frame(a), span.as_mut_ptr());
        lich_gimpact_plane(&Plane {
            ctx: (&raw mut j).cast(),
            mesh: *frame(a),
            plane: *frame(b),
            normal: read(y, 64),
            bounds: span.assume_init(),
            constant: read(y, 80),
            margin: margin(y),
            swapped,
            lock: start,
            vertex: get,
            submit,
            unlock,
        })
    }
}
#[repr(C)]
struct Callback {
    table: *const (),
    job: Job,
    margin: f32,
}
extern "C" fn noop(_: Raw) {}
unsafe extern "C" fn triangle(cb: &Callback, v: *const Vector, part: i32, index: i32) {
    unsafe {
        let j = cb.job;
        let mut tri = MaybeUninit::<[u64; 16]>::uninit();
        let x = tri.as_mut_ptr().cast();
        mesh_triangle(x, v.cast(), cb.margin);
        (*j.p).ids[(!j.swapped) as usize] = [index, part];
        let w = wrap(j.w[1], x, frame(j.w[1]), [index, part]);
        with_child((*j.p).out, &w, || {
            shape(j.p, j.w[0], &w, j.s[0], x, j.swapped)
        });
        method::<extern "C" fn(Raw)>(x, 0)(x)
    }
}
static CALLBACK: Pointers<3> =
    Pointers([noop as *const (), noop as *const (), triangle as *const ()]);
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm18gimpact_vs_concaveEPK24btCollisionObjectWrapperS2_PK23btGImpactShapeInterfacePK14btConcaveShapeb")]
unsafe extern "C" fn concave(p: Owner, a: Body, b: Body, x: Object, y: Object, swapped: bool) {
    unsafe {
        let mut cb = Callback {
            table: CALLBACK.0.as_ptr().cast(),
            job: Job {
                p,
                w: [a, b],
                s: [x, y],
                swapped,
            },
            margin: margin(y),
        };
        let t = frame(b).inverse().compose(*frame(a));
        let mut span = MaybeUninit::uninit();
        bounds(x, &t, span.as_mut_ptr());
        let span = span.assume_init();
        method::<extern "C" fn(Object, *mut Callback, &Vector, &Vector)>(y, 16)(
            y, &mut cb, &span.min, &span.max,
        )
    }
}
extern "C" fn dispatch(ctx: Raw, both: bool, swapped: bool) -> bool {
    unsafe {
        let j = &*ctx.cast::<Job>();
        let [i, k] = if swapped { [1, 0] } else { [0, 1] };
        if both {
            meshes(j.p, j.w[i], j.w[k], j.s[i], j.s[k])
        } else {
            shape(j.p, j.w[i], j.w[k], j.s[i], j.s[k], swapped)
        }
        !(*j.p).manifold.is_null()
    }
}
extern "C" fn refresh(ctx: Raw) {
    unsafe { (*(*(*ctx.cast::<Job>()).p).out).refresh() }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm16processCollisionEPK24btCollisionObjectWrapperS2_RK16btDispatcherInfoP16btManifoldResult")]
unsafe extern "C" fn process(p: Owner, a: Body, b: Body, info: Object, out: ResultPtr) {
    unsafe {
        clear(p);
        (*p).out = out;
        (*p).info = info;
        let mut job = Job {
            p,
            w: [a, b],
            s: [(*a).shape, (*b).shape],
            swapped: false,
        };
        let [x, y] = job.s.map(|s| read::<i32>(s, 8) == 25);
        lich_gimpact_process((&raw mut job).cast(), x, y, dispatch, refresh)
    }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm21calculateTimeOfImpactEP17btCollisionObjectS1_RK16btDispatcherInfoP16btManifoldResult")]
extern "C" fn impact(_: Raw, _: Raw, _: Raw, _: Object, _: ResultPtr) -> f32 {
    1.
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithmC1ERK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS5_")]
unsafe extern "C" fn init(p: Owner, ci: &Info, _: Body, _: Body) {
    unsafe {
        p.write(Algorithm {
            table: VIRTUALS,
            dispatcher: ci.dispatcher,
            convex: null_mut(),
            manifold: null_mut(),
            out: null_mut(),
            info: null(),
            ids: [[-1; 2]; 2],
        })
    }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithmC2ERK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS5_")]
unsafe extern "C" fn base(p: Owner, ci: &Info, a: Body, b: Body) {
    unsafe { init(p, ci, a, b) }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithmD0Ev")]
unsafe extern "C" fn dispose(p: Owner) {
    unsafe {
        clear(p);
        bt_abi::delete(p.cast(), 64)
    }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithmD1Ev")]
unsafe extern "C" fn destroy(p: Owner) {
    unsafe { clear(p) }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithmD2Ev")]
unsafe extern "C" fn destroy_base(p: Owner) {
    unsafe { clear(p) }
}
unsafe extern "C" fn list(p: &Algorithm, dst: &mut Array<Cache>) {
    if !p.manifold.is_null() {
        unsafe { dst.push(p.manifold) }
    }
}
bt_class!("27btGImpactCollisionAlgorithm","30btActivatingCollisionAlgorithm";5,[];0=>destroy,1=>dispose,2=>process,3=>impact,4=>list);
mod factory {
    use super::*;
    bt_class!("N27btGImpactCollisionAlgorithm10CreateFuncE","30btCollisionAlgorithmCreateFunc";3,[];0=>noop,1=>dispose,2=>create);
    pub(super) static INSTANCE: Pointers<2> = Pointers([VIRTUALS, null()]);
    unsafe extern "C" fn dispose(p: Raw) {
        unsafe { bt_abi::delete(p.cast(), 16) }
    }
    unsafe extern "C" fn create(_: Raw, ci: &Info, a: Body, b: Body) -> Raw {
        unsafe {
            let p = method::<extern "C" fn(Raw, i32) -> Raw>(ci.dispatcher, 14)(ci.dispatcher, 64);
            init(p.cast(), ci, a, b);
            p
        }
    }
}
use super::super::dispatcher::api::set_contact;
extern "C" fn register(d: Raw, a: i32, b: i32, f: Raw) {
    unsafe { set_contact(d, a, b, f) }
}
#[unsafe(export_name = "_ZN27btGImpactCollisionAlgorithm17registerAlgorithmEP21btCollisionDispatcher")]
extern "C" fn install(d: Raw) {
    lich_bt_gimpact_override(
        d,
        (&raw const factory::INSTANCE).cast_mut().cast(),
        register,
    )
}
