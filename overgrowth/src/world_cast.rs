// Altered Rust port of Bullet 2.89 btCollisionWorld ray, convex and
// contact queries. Copyright Erwin Coumans. See ../BULLET-LICENSE.txt.
use super::super::{
    casts::{self, api as cast, world_query::*},
    compound, dynamics, heightfield,
    manifold::{
        Point,
        api::{Output, Wrapper},
    },
    shapes::api::mesh::accelerated,
};
use super::*;
use std::ptr::{from_ref, null};

type T = Transform;
type V = [f32; 3];

// These base destructors have no state or owned members. Export the same
// entries even when the SDK emits a reference from a derived class vtable.
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN16btCollisionWorld17RayResultCallbackD2Ev")]
extern "C" fn drop_ray_base(_this: Raw) {}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN16btCollisionWorld21ContactResultCallbackD2Ev")]
extern "C" fn drop_contact_base(_this: Raw) {}

// The default virtual callbacks have different fields before their filter
// pair. Keep their overrides dispatchable for game-specific sweep queries.
macro_rules! query_filter {
    ($name:ident, $class:literal, $offset:literal) => {
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZNK16btCollisionWorld", $class, "14needsCollisionEP17btBroadphaseProxy")))]
        /// # Safety
        /// Pass a live callback of this kind and the broadphase proxy it is testing.
        pub unsafe extern "C" fn $name(this: *const u8, proxy: *const u8) -> bool {
            unsafe {
                let [group, mask] = this.add($offset).cast::<[i32;2]>().read();
                (*proxy.cast::<pair_cache::Proxy>()).admits(group, mask)
            }
        }
    }
}
query_filter!(ray_filter, "17RayResultCallback", 24);
query_filter!(convex_filter, "20ConvexResultCallback", 12);
query_filter!(contact_filter, "21ContactResultCallback", 8);

#[cfg(test)]
#[test]
fn query_masks_are_mutual_and_use_the_callback_specific_layout() {
    use std::ptr::null_mut;
    let mut proxy = pair_cache::Proxy {
        client: null_mut(),
        group: 2,
        mask: 1,
        uid: 0,
    };
    for (check, offset) in [
        (ray_filter as unsafe extern "C" fn(_, _) -> _, 6),
        (convex_filter, 3),
        (contact_filter, 2),
    ] {
        let mut values = [0i32; 10];
        proxy.group = 2;
        proxy.mask = 1;
        values[offset] = 1;
        values[offset + 1] = -1;
        assert!(unsafe { check(values.as_ptr().cast(), (&raw const proxy).cast()) });
        values[offset + 1] = 4;
        assert!(!unsafe { check(values.as_ptr().cast(), (&raw const proxy).cast()) });
        values[offset + 1] = 2;
        proxy.mask = 8;
        assert!(!unsafe { check(values.as_ptr().cast(), (&raw const proxy).cast()) });
        proxy.group = i32::MIN;
        proxy.mask = -1;
        values[offset + 1] = i32::MIN;
        assert!(unsafe { check(values.as_ptr().cast(), (&raw const proxy).cast()) });
    }
}
fn as_pose(t: &T) -> &dynamics::Transform {
    unsafe { &*from_ref(t).cast() }
}
fn frame(t: &T) -> &casts::Transform {
    unsafe { &*from_ref(t).cast() }
}
fn at(pos: Vector) -> T {
    T {
        rows: [
            vector([1., 0., 0.]),
            vector([0., 1., 0.]),
            vector([0., 0., 1.]),
        ],
        origin: pos,
    }
}
#[repr(C)]
struct RayHit {
    body: Body,
    info: *const [i32; 2],
    normal: Vector,
    fraction: f32,
}
#[repr(C)]
pub(in super::super) struct ConvexHit {
    pub body: Body,
    pub info: *const [i32; 2],
    pub normal: Vector,
    pub point: Vector,
    pub fraction: f32,
}
struct Cast<'a> {
    from: &'a T,
    to: &'a T,
    shape: Object,
    cb: Raw,
    allowed: f32,
    body: Body,
    flags: u32,
}
impl Cast<'_> {
    fn limit(&self) -> f32 {
        unsafe { read(self.cb, 8) }
    }
    unsafe fn hit(&self, tag: Option<[i32; 2]>, normal: V, point: V, fraction: f32) -> f32 {
        unsafe {
            let info = tag.as_ref().map_or(null(), from_ref);
            if self.shape.is_null() {
                let mut r = RayHit {
                    body: self.body,
                    info,
                    normal: vector(normal),
                    fraction,
                };
                method::<extern "C" fn(Raw, &mut RayHit, bool) -> f32>(self.cb, 3)(
                    self.cb, &mut r, true,
                )
            } else {
                let mut r = ConvexHit {
                    body: self.body,
                    info,
                    normal: vector(normal),
                    point: vector(point),
                    fraction,
                };
                method::<extern "C" fn(Raw, &mut ConvexHit, bool) -> f32>(self.cb, 3)(
                    self.cb, &mut r, true,
                )
            }
        }
    }
    // For nested compounds only the innermost missing triangle ID is
    // synthesized. A material/triangle pair from a mesh takes precedence.
    unsafe fn test(&self, shape: Object, t: &T, child: Option<i32>) {
        unsafe {
            let ray = self.shape.is_null();
            let route = world_route(read(shape, 8), ray, self.flags);
            match route {
                Route::Skip => return,
                Route::Compound => {
                    compound::api::query_children(
                        shape.cast_mut(),
                        t,
                        self.from,
                        self.to,
                        self.shape.cast_mut(),
                        from_ref(self).cast_mut().cast(),
                        test_child,
                    );
                    return;
                }
                Route::Simplex | Route::Gjk | Route::Continuous | Route::Plane => {
                    let hit = if ray {
                        let mut sphere = MaybeUninit::<[u64; 16]>::uninit();
                        shape::sphere_shape(sphere.as_mut_ptr().cast(), 0.);
                        cast::sweep_pair(
                            [sphere.as_ptr().cast(), shape],
                            [self.from, self.to, t, t],
                            self.limit(),
                            0.,
                            route == Route::Gjk,
                        )
                    } else {
                        cast::sweep_continuous(
                            [self.shape, shape],
                            [as_pose(self.from), as_pose(self.to), as_pose(t)],
                            route == Route::Plane,
                            self.limit(),
                            self.allowed,
                        )
                    };
                    if let Some((fraction, mut normal, point)) = hit
                        && dispatcher::lich_bt_accept_cast(&mut normal, fraction, self.limit()) != 0
                    {
                        self.hit(child.map(|i| [-1, i]), normal, point, fraction);
                    }
                    return;
                }
                _ => (),
            }
            let scale = if route == Route::Scaled {
                Some(read::<Vector>(shape, 32))
            } else {
                None
            };
            let mut seg = Segment {
                start: [0.; 3],
                end: [0.; 3],
                low: [0.; 3],
                high: [0.; 3],
            };
            let extents = if ray {
                None
            } else {
                let mut rotation = MaybeUninit::uninit();
                compound::lich_world_cast_rotation(t, self.to, &mut rotation);
                Some(shape::aabb(self.shape, rotation.assume_init_ref()))
            };
            world_segment(
                frame(t),
                &self.from.origin.0,
                &self.to.origin.0,
                scale.as_ref().map(|x| &x.0),
                extents.as_ref().map(|b| &b[0].0),
                extents.as_ref().map(|b| &b[1].0),
                &mut seg,
            );
            let mut ctx = Mesh {
                cast: self,
                world: t,
            };
            let from = vector(seg.start);
            let to = vector(seg.end);
            let process = |cb: Raw| {
                type Process = extern "C" fn(Object, Raw, &Vector, &Vector);
                method::<Process>(shape, 16)(shape, cb, &vector(seg.low), &vector(seg.high))
            };
            if ray {
                cast::visit_ray(
                    seg.start,
                    seg.end,
                    self.flags,
                    self.limit(),
                    (&raw mut ctx).cast(),
                    mesh_hit,
                    |cb| match route {
                        Route::Mesh => accelerated::ray(shape, cb, &from, &to),
                        Route::Scaled => accelerated::ray(read(shape, 48), cb, &from, &to),
                        Route::Heightfield => heightfield::api::raycast(
                            &*shape.cast(),
                            cb,
                            &dynamics::Vector::new(seg.start),
                            &dynamics::Vector::new(seg.end),
                        ),
                        _ => process(cb),
                    },
                );
            } else {
                let margin = method::<extern "C" fn(Object) -> f32>(shape, 12)(shape);
                cast::visit_sweep(
                    self.shape,
                    [as_pose(self.from), as_pose(self.to), as_pose(t)],
                    self.limit(),
                    margin,
                    self.allowed,
                    ((&raw mut ctx).cast(), mesh_hit),
                    |cb| {
                        if let Some([lo, hi]) = extents
                            && route == Route::Mesh
                        {
                            accelerated::convex(shape, cb, &from, &to, &lo, &hi)
                        } else {
                            process(cb)
                        }
                    },
                );
            }
        }
    }
}
extern "C" fn test_child(ctx: Raw, index: i32, shape: Raw, t: &T) {
    unsafe { (*ctx.cast::<Cast>()).test(shape, t, Some(index)) }
}
struct Mesh<'a> {
    cast: &'a Cast<'a>,
    world: &'a T,
}
unsafe fn mesh_hit(ctx: Raw, normal: V, point: V, fraction: f32, part: i32, index: i32) -> f32 {
    unsafe {
        let m = &*ctx.cast::<Mesh>();
        let mut n = normal;
        if m.cast.shape.is_null() {
            world_normal(frame(m.world), &normal, &mut n)
        } else if !matches!(
            fraction.partial_cmp(&m.cast.limit()),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        ) {
            return fraction;
        }
        m.cast.hit(Some([part, index]), n, point, fraction)
    }
}

pub(in crate::physics) unsafe extern "C" fn ray_single(
    a: &T,
    b: &T,
    body: Body,
    shape: Object,
    t: &T,
    cb: Raw,
) {
    unsafe {
        Cast {
            from: a,
            to: b,
            shape: null(),
            cb,
            allowed: 0.,
            body,
            flags: read(cb, 32),
        }
        .test(shape, t, None)
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN16btCollisionWorld21rayTestSingleInternalERK11btTransformS2_PK24btCollisionObjectWrapperRNS_17RayResultCallbackE")]
unsafe extern "C" fn ray_internal(a: &T, b: &T, w: &Wrapper, cb: Raw) {
    unsafe { ray_single(a, b, w.body.cast_mut(), w.shape, &*w.world.cast(), cb) }
}

unsafe extern "C" fn convex_single(
    cast: Object,
    a: &T,
    b: &T,
    body: Body,
    shape: Object,
    t: &T,
    cb: Raw,
    allowed: f32,
) {
    unsafe {
        Cast {
            from: a,
            to: b,
            shape: cast,
            cb,
            allowed,
            body,
            flags: 0,
        }
        .test(shape, t, None)
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN16btCollisionWorld25objectQuerySingleInternalEPK13btConvexShapeRK11btTransformS5_PK24btCollisionObjectWrapperRNS_20ConvexResultCallbackEf")]
unsafe extern "C" fn convex_internal(
    cast: Object,
    a: &T,
    b: &T,
    w: &Wrapper,
    cb: Raw,
    allowed: f32,
) {
    unsafe {
        convex_single(
            cast,
            a,
            b,
            w.body.cast_mut(),
            w.shape,
            &*w.world.cast(),
            cb,
            allowed,
        )
    }
}

// The broadphase consumes the first 40 bytes through btBroadphaseRayCallback.
#[repr(C)]
struct Query {
    table: *const (),
    inverse: Vector,
    sign: [u32; 3],
    lambda: f32,
    world: W,
    from: T,
    to: T,
    shape: Object,
    cb: Raw,
    allowed: f32,
    exclude: Body,
}
extern "C" fn nop(_: Raw) {}
static TABLE: Pointers<3> = Pointers([nop as *const (), nop as *const (), candidate as *const ()]);
unsafe fn accept(q: &Query, b: Raw) -> bool {
    unsafe {
        let cb = q.cb;
        method::<extern "C" fn(Raw, Raw) -> bool>(cb, 2)(cb, (*b.cast::<State>()).proxy)
    }
}
unsafe fn visit(q: &Query, b: Raw) {
    unsafe {
        let b = b.cast::<State>();
        if !q.exclude.is_null() {
            test_pair(q.world, q.exclude, b, q.cb, false)
        } else if q.shape.is_null() {
            ray_single(&q.from, &q.to, b, (*b).shape, pose(b), q.cb)
        } else {
            convex_single(
                q.shape,
                &q.from,
                &q.to,
                b,
                (*b).shape,
                pose(b),
                q.cb,
                q.allowed,
            )
        }
    }
}
extern "C" fn candidate(q: *mut Query, p: *const pair_cache::Proxy) -> bool {
    unsafe {
        let f = if (*q).exclude.is_null() {
            read((*q).cb, 8)
        } else {
            1.
        };
        visit_candidate(
            (*p).client,
            (*q).exclude.cast(),
            f,
            |b| accept(&*q, b),
            |b| visit(&*q, b),
        )
    }
}
unsafe fn trace(w: W, from: T, to: T, shape: Object, cb: Raw, allowed: f32, [lo, hi]: Bounds) {
    unsafe {
        let mut inverse = ZERO;
        let mut sign = [0; 3];
        let lambda =
            dispatcher::lich_bt_ray_setup(&from.origin.0, &to.origin.0, &mut inverse.0, &mut sign);
        let mut q = Query {
            table: TABLE.0.as_ptr().cast(),
            inverse,
            sign,
            lambda,
            world: w,
            from,
            to,
            shape,
            cb,
            allowed,
            exclude: null_mut(),
        };
        let bp = (*w).broadphase;
        type Ray = extern "C" fn(Raw, &Vector, &Vector, *mut Query, &Vector, &Vector);
        method::<Ray>(bp, 6)(bp, &from.origin, &to.origin, &raw mut q, &lo, &hi)
    }
}
#[cfg_attr(
    not(feature = "game"),
    unsafe(export_name = "_ZNK16btCollisionWorld7rayTestERK9btVector3S2_RNS_17RayResultCallbackE")
)]
pub(super) unsafe extern "C" fn ray(w: W, a: &Vector, b: &Vector, cb: Raw) {
    let _env = Floating::canonical();
    unsafe { trace(w, at(*a), at(*b), null(), cb, 0., [ZERO; 2]) }
}
#[cfg_attr(
    not(feature = "game"),
    unsafe(
        export_name = "_ZNK16btCollisionWorld15convexSweepTestEPK13btConvexShapeRK11btTransformS5_RNS_20ConvexResultCallbackEf"
    )
)]
pub(in super::super) unsafe extern "C" fn sweep(
    w: W,
    shape: Object,
    a: &T,
    b: &T,
    cb: Raw,
    allowed: f32,
) {
    let _env = Floating::canonical();
    unsafe {
        let mut rot = MaybeUninit::uninit();
        let mut spin = MaybeUninit::uninit();
        dynamics::lich_bt_cast_envelope(as_pose(a), as_pose(b), &mut rot, &mut spin);
        let mut lo = ZERO;
        let mut hi = ZERO;
        shape::base::temporal(
            shape,
            &*rot.as_ptr().cast(),
            &ZERO,
            &vector(spin.assume_init().xyz),
            1.,
            &mut lo,
            &mut hi,
        );
        trace(w, *a, *b, shape, cb, allowed, [lo, hi])
    }
}

#[repr(C)]
struct Bridge {
    base: Output,
    cb: Raw,
}
static CONTACTS: Pointers<5> = Pointers([
    nop as *const (),
    nop as *const (),
    contacts::id_a as *const (),
    contacts::id_b as *const (),
    report as *const (),
]);
unsafe extern "C" fn report(p: *mut Bridge, normal: &Vector, point: &Vector, depth: f32) {
    unsafe {
        let out = &(*p).base;
        let [a, b] = out.bodies.map(|w| (*w).body.cast_mut());
        let swapped = (*out.manifold).bodies[0] != a.cast();
        let mut tags = std::array::from_fn(|i| ShapeTag {
            wrapper: out.bodies[i].cast_mut().cast(),
            part: out.features[i].assume_init(),
            index: out.features[i + 2].assume_init(),
        });
        contact_order(&mut tags, swapped);
        let mut c = casts::world_query::Contact {
            point: [0.; 3],
            local_a: [0.; 3],
            local_b: [0.; 3],
        };
        world_contact(
            frame(pose(a)),
            frame(pose(b)),
            swapped,
            &normal.0,
            &point.0,
            depth,
            &mut c,
        );
        let [x, y] = tags;
        let mut hit = contacts::query_point(
            [c.local_a, c.local_b],
            [c.point, point.0],
            normal.0,
            depth,
            [x.part, y.part, x.index, y.index],
        );
        let cb = (*p).cb;
        type Hit = extern "C" fn(Raw, *mut Point, Raw, i32, i32, Raw, i32, i32) -> f32;
        method::<Hit>(cb, 3)(
            cb,
            &raw mut hit,
            x.wrapper,
            x.part,
            x.index,
            y.wrapper,
            y.part,
            y.index,
        );
    }
}
struct Pair {
    w: W,
    cb: Raw,
    wrap: [Wrapper; 2],
}
// Bullet owns the allocation. Keep the algorithm paired with the
// dispatcher and the exact wrappers that selected it.
struct Algorithm<'a> {
    pair: &'a Pair,
    instance: std::ptr::NonNull<std::ffi::c_void>,
}

impl<'a> Algorithm<'a> {
    unsafe fn find(pair: &'a Pair) -> Option<Self> {
        type Find = extern "C" fn(Raw, &Wrapper, &Wrapper, Raw, i32) -> Raw;
        let instance = unsafe {
            let d = (*pair.w).dispatcher;
            method::<Find>(d, 2)(d, &pair.wrap[0], &pair.wrap[1], null_mut(), 2)
        };
        Some(Self {
            pair,
            instance: std::ptr::NonNull::new(instance)?,
        })
    }

    fn collide(&self, threshold: f32) {
        let c = self.pair;
        let alg = self.instance.as_ptr();
        unsafe {
            let [a, b] = &c.wrap;
            let mut out = Bridge {
                base: Output::new(a, b),
                cb: c.cb,
            };
            out.base.table = CONTACTS.0.as_ptr().cast();
            out.base.threshold = threshold;
            type Process = extern "C" fn(Raw, &Wrapper, &Wrapper, *const DispatchInfo, *mut Bridge);
            method::<Process>(alg, 2)(alg, a, b, &raw const (*c.w).info, &raw mut out);
        }
    }
}
impl Drop for Algorithm<'_> {
    fn drop(&mut self) {
        let alg = self.instance.as_ptr();
        unsafe {
            let d = (*self.pair.w).dispatcher;
            method::<extern "C" fn(Raw)>(alg, 0)(alg);
            method::<extern "C" fn(Raw, Raw)>(d, 15)(d, alg);
        }
    }
}
unsafe fn test_pair(w: W, a: Body, b: Body, cb: Raw, direct: bool) {
    unsafe {
        let wrap = [a, b].map(|body| Wrapper {
            parent: null(),
            shape: (*body).shape,
            body,
            world: (&raw const (*body).world).cast(),
            pre_transform: null(),
            part: -1,
            index: -1,
        });
        let pair = Pair { w, cb, wrap };
        let distance = read(cb, 16);
        dispatch_pair(Algorithm::find(&pair), direct, distance, Algorithm::collide);
    }
}
#[cfg_attr(
    not(feature = "game"),
    unsafe(
        export_name = "_ZN16btCollisionWorld11contactTestEP17btCollisionObjectRNS_21ContactResultCallbackE"
    )
)]
pub(in crate::physics) unsafe extern "C" fn contact_test(w: W, b: Body, cb: Raw) {
    let _env = Floating::canonical();
    unsafe {
        let [lo, hi] = bounds(b);
        let mut q = Query {
            table: TABLE.0.as_ptr().cast(),
            inverse: ZERO,
            sign: [0; 3],
            lambda: 0.,
            world: w,
            from: at(ZERO),
            to: at(ZERO),
            shape: null(),
            cb,
            allowed: 0.,
            exclude: b,
        };
        let bp = (*w).broadphase;
        method::<extern "C" fn(Raw, &Vector, &Vector, *mut Query)>(bp, 7)(bp, &lo, &hi, &raw mut q)
    }
}
#[cfg_attr(
    not(feature = "game"),
    unsafe(
        export_name = "_ZN16btCollisionWorld15contactPairTestEP17btCollisionObjectS1_RNS_21ContactResultCallbackE"
    )
)]
pub(in crate::physics) unsafe extern "C" fn contact_pair(w: W, a: Body, b: Body, cb: Raw) {
    let _env = Floating::canonical();
    unsafe { test_pair(w, a, b, cb, true) }
}
