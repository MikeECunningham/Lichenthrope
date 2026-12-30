// Altered Rust port of Bullet 2.89's linear and continuous convex casts.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_array::method, dynamics::Vector as Vec3, gjk::api::Detector,
    manifold::simplex::api as simplex,
};
use super::*;
use std::{ffi::c_void, mem::MaybeUninit, ptr::null_mut};
type Shape = *const c_void;
type Raw = *mut c_void;
type Solver = *mut simplex::Solver;

#[repr(C)]
struct Hit {
    table: *const (),
    transforms: [MaybeUninit<Transform>; 2],
    normal: MaybeUninit<Vec3>,
    point: MaybeUninit<Vec3>,
    fraction: f32,
    debug: Raw,
    allowed: f32,
    iterations: i32,
    epsilon: f32,
}
const _: () = assert!(size_of::<Hit>() == 200 && std::mem::offset_of!(Hit, allowed) == 184);
impl Hit {
    fn store(&mut self, hit: Sample) {
        self.normal.write(Vec3::new(hit.normal));
        self.point.write(Vec3::new(hit.point));
        self.fraction = hit.distance;
    }
}
unsafe fn draw(out: *mut Hit, t: f32) {
    unsafe { method::<extern "C" fn(*mut Hit, f32)>(out.cast(), 0)(out, t) }
}

fn sample((n, p, distance): (Vec3, Vec3, f32)) -> Sample {
    Sample {
        normal: n.xyz,
        point: p.xyz,
        distance,
    }
}

#[repr(C)]
struct Linear {
    table: *const (),
    solver: Solver,
    a: Shape,
    b: Shape,
}
extern "C" fn destroy(_p: Raw) {}
unsafe extern "C" fn free(p: Raw) {
    unsafe { super::bullet_abi::delete(p.cast(), size_of::<Linear>()) }
}

mod linear {
    use super::*;
    bt_table!("15btGjkConvexCast", crate::physics::bullet_callbacks::cast::INFO;destroy,free,cast);
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN15btGjkConvexCastC1EPK13btConvexShapeS2_P22btVoronoiSimplexSolver")]
    unsafe extern "C" fn init(s: *mut Linear, a: Shape, b: Shape, solver: Solver) {
        unsafe {
            s.write(Linear {
                table: VIRTUALS,
                solver,
                a,
                b,
            })
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN15btGjkConvexCastC2EPK13btConvexShapeS2_P22btVoronoiSimplexSolver")]
    unsafe extern "C" fn base(s: *mut Linear, a: Shape, b: Shape, solver: Solver) {
        unsafe { init(s, a, b, solver) }
    }

    pub(super) unsafe extern "C" fn cast(
        s: &Linear,
        a: &Transform,
        ta: &Transform,
        b: &Transform,
        tb: &Transform,
        out: *mut Hit,
    ) -> bool {
        unsafe {
            simplex::reset(s.solver);
            let mut detector = Detector::new(s.a, s.b, s.solver, null_mut());
            let (mut ca, mut cb) = (*a, *b);
            // Bullet reuses its closest point across all advances.
            let mut best = None;
            let query = |step, time, pa: &V, pb: &V| {
                if step != 0 {
                    draw(out, time);
                    ca.origin = Vec3::new(*pa);
                    cb.origin = Vec3::new(*pb);
                }
                if let Some(hit) = detector.query(ca, cb, null_mut()).map(sample)
                    && hit.distance < best.map_or(1e18, |h: Sample| h.distance)
                {
                    best = Some(hit);
                }
                best
            };
            let Some(hit) = cast_gjk(
                query,
                &a.origin.xyz,
                &ta.origin.xyz,
                &b.origin.xyz,
                &tb.origin.xyz,
                || (*out).allowed,
            ) else {
                return false;
            };
            (*out).store(hit);
            true
        }
    }
}
unsafe fn support(s: Shape, dir: V) -> V {
    type Get = extern "C" fn(Shape, &Vec3) -> Vec3;
    unsafe { method::<Get>(s, 16)(s, &Vec3::new(dir)).xyz }
}
mod sub_simplex {
    use super::*;
    bt_table!("22btSubsimplexConvexCast", crate::physics::bullet_callbacks::cast::INFO;destroy,free,cast);
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN22btSubsimplexConvexCastC1EPK13btConvexShapeS2_P22btVoronoiSimplexSolver")]
    unsafe extern "C" fn init(s: *mut Linear, a: Shape, b: Shape, solver: Solver) {
        unsafe {
            s.write(Linear {
                table: VIRTUALS,
                solver,
                a,
                b,
            })
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN22btSubsimplexConvexCastC2EPK13btConvexShapeS2_P22btVoronoiSimplexSolver")]
    unsafe extern "C" fn base(s: *mut Linear, a: Shape, b: Shape, solver: Solver) {
        unsafe { init(s, a, b, solver) }
    }
    pub(super) unsafe extern "C" fn cast(
        s: &Linear,
        a: &Transform,
        ta: &Transform,
        b: &Transform,
        tb: &Transform,
        out: &mut Hit,
    ) -> bool {
        let mut active = unsafe { simplex::Active::start(s.solver) };
        let shapes = [s.a, s.b];
        let Some(hit) = cast_simplex(
            |i, dir| unsafe { support(shapes[i], dir) },
            |w, a, b| {
                if active.contains(w) {
                    active.closest()
                } else {
                    active.project(w, a, b)
                }
            },
            a,
            &ta.origin.xyz,
            b,
            &tb.origin.xyz,
            out.allowed,
            out.epsilon,
            out.iterations,
        ) else {
            return false;
        };
        out.fraction = hit.fraction;
        out.normal.write(Vec3::new(hit.normal));
        if hit.accepted {
            out.point.write(Vec3::new(active.witness().unwrap_or(ZERO)));
        }
        hit.accepted
    }
}

#[repr(C)]
struct Continuous {
    table: *const (),
    solver: Solver,
    depth: Raw,
    a: Shape,
    b: Shape,
    plane: Shape,
}
mod continuous {
    use super::*;
    bt_table!("27btContinuousConvexCollision", crate::physics::bullet_callbacks::cast::INFO;destroy,dispose,cast);
    unsafe extern "C" fn dispose(p: Raw) {
        unsafe { bt_abi::delete(p.cast(), size_of::<Continuous>()) }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN27btContinuousConvexCollisionC1EPK13btConvexShapePK18btStaticPlaneShape")]
    unsafe extern "C" fn plane(s: *mut Continuous, a: Shape, plane: Shape) {
        unsafe {
            s.write(Continuous {
                table: VIRTUALS,
                solver: null_mut(),
                depth: null_mut(),
                a,
                b: std::ptr::null(),
                plane,
            })
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN27btContinuousConvexCollisionC2EPK13btConvexShapePK18btStaticPlaneShape")]
    unsafe extern "C" fn plane_base(s: *mut Continuous, a: Shape, p: Shape) {
        unsafe { plane(s, a, p) }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN27btContinuousConvexCollisionC1EPK13btConvexShapeS2_P22btVoronoiSimplexSolverP30btConvexPenetrationDepthSolver")]
    unsafe extern "C" fn init(s: *mut Continuous, a: Shape, b: Shape, solver: Solver, depth: Raw) {
        unsafe {
            s.write(Continuous {
                table: VIRTUALS,
                solver,
                depth,
                a,
                b,
                plane: std::ptr::null(),
            })
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN27btContinuousConvexCollisionC2EPK13btConvexShapeS2_P22btVoronoiSimplexSolverP30btConvexPenetrationDepthSolver")]
    unsafe extern "C" fn base(s: *mut Continuous, a: Shape, b: Shape, solver: Solver, depth: Raw) {
        unsafe { init(s, a, b, solver, depth) }
    }
    unsafe fn closest(c: &Continuous, a: &Transform, b: &Transform) -> Option<Sample> {
        let hit = if c.b.is_null() {
            unsafe {
                let plane = c.plane.cast::<u8>().add(64).cast::<Vec3>();
                cast_plane(
                    |v| support(c.a, v),
                    a,
                    b,
                    &(*plane).xyz,
                    plane.add(1).cast::<f32>().read(),
                )
            }
        } else {
            unsafe {
                simplex::reset(c.solver);
                let mut detector = Detector::new(c.a, c.b, c.solver, c.depth);
                sample(detector.query(*a, *b, null_mut())?)
            }
        };
        (hit.distance < 1e18).then_some(hit)
    }
    struct Context<'a> {
        cast: &'a Continuous,
        out: *mut Hit,
    }
    unsafe fn sphere(debug: Raw, point: V, color: V) {
        if !debug.is_null() {
            type Sphere = extern "C" fn(Raw, &Vec3, f32, &Vec3);
            unsafe { method::<Sphere>(debug, 7)(debug, &Vec3::new(point), 0.2, &Vec3::new(color)) }
        }
    }
    impl MotionQuery for Context<'_> {
        fn trace(&mut self, code: i32, step: i32, point: V) {
            let out = self.out;
            if code != 0 {
                unsafe {
                    method::<extern "C" fn(*mut Hit, i32, i32)>(out.cast(), 2)(out, code, step)
                }
            } else {
                unsafe { sphere((*out).debug, point, [1.; 3]) }
            }
        }
        fn closest(&mut self, a: &Transform, b: &Transform, time: f32) -> Option<Sample> {
            if time > 0. {
                unsafe {
                    sphere((*self.out).debug, a.origin.xyz, [1., 0., 0.]);
                    draw(self.out, time);
                }
            }
            unsafe { closest(self.cast, a, b) }
        }
        fn allowed(&self) -> f32 {
            unsafe { (*self.out).allowed }
        }
    }
    #[cfg_attr(
        not(feature = "game"),
        unsafe(
            export_name = "_ZN27btContinuousConvexCollision16calcTimeOfImpactERK11btTransformS2_S2_S2_RN12btConvexCast10CastResultE"
        )
    )]
    pub(super) unsafe extern "C" fn cast(
        c: &Continuous,
        a: &Transform,
        ta: &Transform,
        b: &Transform,
        tb: &Transform,
        out: *mut Hit,
    ) -> bool {
        let radius = |s: Shape| {
            if s.is_null() {
                0.
            } else {
                unsafe { method::<extern "C" fn(Shape) -> f32>(s, 4)(s) }
            }
        };
        let mut ctx = Context { cast: c, out };
        let Some(hit) = cast_continuous(&mut ctx, a, ta, b, tb, radius(c.a), radius(c.b)) else {
            return false;
        };
        unsafe { (*out).store(hit) }
        true
    }
}

#[repr(C)]
struct Ray {
    table: *const (),
    from: Vector,
    to: Vector,
    flags: u32,
    limit: f32,
}
mod ray {
    use super::*;
    #[cfg(not(feature = "game"))]
    const EMPTY: *const () = std::ptr::null();
    #[cfg(not(feature = "game"))]
    bt_table!("25btTriangleRaycastCallback", crate::physics::bullet_callbacks::triangle::INFO;EMPTY,EMPTY,process,lichenthrope_storage::abstract_method);
    pub(super) unsafe extern "C" fn process(
        p: *mut Ray,
        triangle: &[Vector; 3],
        part: i32,
        index: i32,
    ) {
        let mut hit = Sample::default();
        unsafe {
            if cast_ray(
                triangle,
                &(*p).from.xyz,
                &(*p).to.xyz,
                (*p).flags,
                (*p).limit,
                &mut hit,
            ) != 0
            {
                type Report = extern "C" fn(*mut Ray, &Vec3, f32, i32, i32) -> f32;
                (*p).limit = method::<Report>(p.cast(), 3)(
                    p,
                    &Vec3::new(hit.normal),
                    hit.distance,
                    part,
                    index,
                );
            }
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN25btTriangleRaycastCallbackC1ERK9btVector3S2_j")]
    unsafe extern "C" fn init(p: *mut Ray, a: &Vector, b: &Vector, flags: u32) {
        unsafe {
            p.write(Ray {
                table: VIRTUALS,
                from: *a,
                to: *b,
                flags,
                limit: 1.,
            })
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN25btTriangleRaycastCallbackC2ERK9btVector3S2_j")]
    unsafe extern "C" fn base(p: *mut Ray, a: &Vector, b: &Vector, flags: u32) {
        unsafe { init(p, a, b, flags) }
    }
}

#[repr(C)]
struct Sweep {
    table: *const (),
    shape: Shape,
    from: Transform,
    to: Transform,
    world: Transform,
    limit: f32,
    margin: f32,
    allowed: f32,
}
mod sweep {
    use super::super::super::{bullet_callbacks::depth_table, shapes::api::triangle_shape};
    use super::super::bullet_abi::Pointers as Hooks;
    use super::*;
    const EMPTY: *const () = std::ptr::null();
    #[cfg(not(feature = "game"))]
    bt_table!("28btTriangleConvexcastCallback", crate::physics::bullet_callbacks::triangle::INFO;EMPTY,EMPTY,process,lichenthrope_storage::abstract_method);
    extern "C" fn debug(_p: *mut Hit, _time: f32) {}
    extern "C" fn fail(_p: *mut Hit, _code: i32, _iteration: i32) {}
    pub(super) static REPORT: Hooks<3> = Hooks([debug as *const (), EMPTY, fail as *const ()]);
    pub(super) unsafe extern "C" fn process(
        p: *mut Sweep,
        triangle: *const c_void,
        part: i32,
        index: i32,
    ) {
        let mut tri = MaybeUninit::<[u64; 16]>::uninit();
        let mut solver = simplex::new_solver();
        let mut depth = depth_table();
        unsafe {
            triangle_shape(tri.as_mut_ptr().cast(), triangle, (*p).margin);
            let caster = Continuous {
                table: continuous::VIRTUALS,
                solver: &mut solver,
                depth: (&raw mut depth).cast(),
                a: (*p).shape,
                b: tri.as_ptr().cast(),
                plane: std::ptr::null(),
            };
            let mut hit = Hit {
                table: REPORT.0.as_ptr().cast(),
                transforms: [MaybeUninit::uninit(); 2],
                normal: MaybeUninit::uninit(),
                point: MaybeUninit::uninit(),
                fraction: 1.,
                debug: null_mut(),
                allowed: (*p).allowed,
                iterations: 32,
                epsilon: 0.0001,
            };
            if continuous::cast(
                &caster,
                &(*p).from,
                &(*p).to,
                &(*p).world,
                &(*p).world,
                &mut hit,
            ) {
                let n = hit.normal.assume_init_mut();
                if cast_triangle(&mut n.xyz, hit.fraction, (*p).limit) != 0 {
                    type Report = extern "C" fn(*mut Sweep, &Vec3, &Vec3, f32, i32, i32) -> f32;
                    method::<Report>(p.cast(), 3)(
                        p,
                        n,
                        hit.point.assume_init_ref(),
                        hit.fraction,
                        part,
                        index,
                    );
                }
            }
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN28btTriangleConvexcastCallbackC1EPK13btConvexShapeRK11btTransformS5_S5_f")]
    unsafe extern "C" fn init(
        p: *mut Sweep,
        shape: Shape,
        from: &Transform,
        to: &Transform,
        t: &Transform,
        m: f32,
    ) {
        unsafe {
            p.write(Sweep {
                table: VIRTUALS,
                shape,
                from: *from,
                to: *to,
                world: *t,
                limit: 1.,
                margin: m,
                allowed: 0.,
            })
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN28btTriangleConvexcastCallbackC2EPK13btConvexShapeRK11btTransformS5_S5_f")]
    unsafe extern "C" fn base(
        p: *mut Sweep,
        shape: Shape,
        from: &Transform,
        to: &Transform,
        t: &Transform,
        m: f32,
    ) {
        unsafe { init(p, shape, from, to, t, m) }
    }
}

// Cast on stack-owned shapes. The same simplex implementation handles
// fast moving convex bodies, swept spheres against triangles and rays.
pub(in super::super) unsafe fn sweep_pair(
    shapes: [Shape; 2],
    frames: [&super::super::shapes::Transform; 4],
    limit: f32,
    allowed: f32,
    gjk: bool,
) -> Option<(f32, V, V)> {
    let mut simplex = simplex::new_solver();
    let cast = Linear {
        table: if gjk {
            linear::VIRTUALS
        } else {
            sub_simplex::VIRTUALS
        },
        solver: &raw mut simplex,
        a: shapes[0],
        b: shapes[1],
    };
    let mut hit = Hit {
        table: sweep::REPORT.0.as_ptr().cast(),
        transforms: [MaybeUninit::uninit(); 2],
        normal: MaybeUninit::uninit(),
        point: MaybeUninit::uninit(),
        fraction: limit,
        debug: null_mut(),
        allowed,
        iterations: 32,
        epsilon: 0.0001,
    };
    unsafe {
        let [a, b, c, d] = frames.map(|v| &*std::ptr::from_ref(v).cast::<Transform>());
        let success = if gjk {
            linear::cast(&cast, a, b, c, d, &mut hit)
        } else {
            sub_simplex::cast(&cast, a, b, c, d, &mut hit)
        };
        success.then(|| {
            (
                hit.fraction,
                hit.normal.assume_init().xyz,
                hit.point.assume_init().xyz,
            )
        })
    }
}

pub(in super::super) unsafe fn sweep_continuous(
    shapes: [Shape; 2],
    frames: [&Transform; 3],
    plane: bool,
    limit: f32,
    allowed: f32,
) -> Option<(f32, V, V)> {
    let mut simplex = simplex::new_solver();
    let mut depth = super::super::bullet_callbacks::depth_table();
    let cast = Continuous {
        table: continuous::VIRTUALS,
        solver: if plane { null_mut() } else { &raw mut simplex },
        depth: if plane {
            null_mut()
        } else {
            (&raw mut depth).cast()
        },
        a: shapes[0],
        b: if plane { std::ptr::null() } else { shapes[1] },
        plane: if plane { shapes[1] } else { std::ptr::null() },
    };
    let mut hit = Hit {
        table: sweep::REPORT.0.as_ptr().cast(),
        transforms: [MaybeUninit::uninit(); 2],
        normal: MaybeUninit::uninit(),
        point: MaybeUninit::uninit(),
        fraction: limit,
        debug: null_mut(),
        allowed,
        iterations: 32,
        epsilon: 0.0001,
    };
    let [a, b, w] = frames;
    unsafe {
        continuous::cast(&cast, a, b, w, w, &mut hit).then(|| {
            (
                hit.fraction,
                hit.normal.assume_init().xyz,
                hit.point.assume_init().xyz,
            )
        })
    }
}

// A mesh streams triangles into these visitors. They borrow the result
// sink only for the traversal, including recursive compound queries.
type Report = unsafe fn(Raw, V, V, f32, i32, i32) -> f32;
#[repr(C)]
struct Visitor<T> {
    base: T,
    ctx: Raw,
    report: Report,
}
unsafe extern "C" fn report_ray(
    cb: *mut Visitor<Ray>,
    normal: &Vec3,
    f: f32,
    part: i32,
    index: i32,
) -> f32 {
    unsafe { ((*cb).report)((*cb).ctx, normal.xyz, ZERO, f, part, index) }
}
unsafe extern "C" fn report_sweep(
    cb: *mut Visitor<Sweep>,
    normal: &Vec3,
    point: &Vec3,
    f: f32,
    part: i32,
    index: i32,
) -> f32 {
    unsafe { ((*cb).report)((*cb).ctx, normal.xyz, point.xyz, f, part, index) }
}
type Hooks = super::super::bullet_abi::Pointers<4>;
pub(in super::super) unsafe fn visit_ray(
    from: V,
    to: V,
    flags: u32,
    limit: f32,
    ctx: Raw,
    report: Report,
    visit: impl FnOnce(Raw),
) {
    static TABLE: Hooks = super::super::bullet_abi::Pointers([
        std::ptr::null(),
        std::ptr::null(),
        ray::process as *const (),
        report_ray as *const (),
    ]);
    let mut cb = Visitor {
        base: Ray {
            table: TABLE.0.as_ptr().cast(),
            from: Vector::new(from),
            to: Vector::new(to),
            flags,
            limit,
        },
        ctx,
        report,
    };
    visit((&raw mut cb).cast())
}
pub(in super::super) unsafe fn visit_sweep(
    shape: Shape,
    frames: [&Transform; 3],
    limit: f32,
    margin: f32,
    allowed: f32,
    (ctx, report): (Raw, Report),
    visit: impl FnOnce(Raw),
) {
    static TABLE: Hooks = super::super::bullet_abi::Pointers([
        std::ptr::null(),
        std::ptr::null(),
        sweep::process as *const (),
        report_sweep as *const (),
    ]);
    let [from, to, world] = frames;
    let mut cb = Visitor {
        base: Sweep {
            table: TABLE.0.as_ptr().cast(),
            shape,
            from: *from,
            to: *to,
            world: *world,
            limit,
            margin,
            allowed,
        },
        ctx,
        report,
    };
    visit((&raw mut cb).cast())
}
