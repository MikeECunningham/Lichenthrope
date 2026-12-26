// Altered Rust port of btGjkPairDetector. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_array::method,
    dynamics::{Transform, Vector, apply, rows, transpose},
    manifold::simplex::api as simplex,
    shapes::api::SupportMap,
};
use super::*;
use std::mem::MaybeUninit;
type Shape = *const c_void;
type Solver = *mut simplex::Solver;
#[repr(C)]
pub(in super::super) struct Detector {
    table: *const (),
    pub(in super::super) axis: Vector,
    depth: Context,
    simplex: Solver,
    a: Shape,
    b: Shape,
    kind_a: i32,
    kind_b: i32,
    margin_a: f32,
    margin_b: f32,
    ignore: bool,
    cached_distance: f32,
    method: i32,
    iterations: i32,
    degenerate: i32,
    catch: i32,
    fix: i32,
}
#[repr(C)]
struct Input {
    a: Transform,
    b: Transform,
    maximum: f32,
}
const _: () = assert!(size_of::<Detector>() == 104 && size_of::<Input>() == 132);
bt_table!("17btGjkPairDetector","36btDiscreteCollisionDetectorInterface";destroy,dispose,closest);
extern "C" fn destroy(_out: Context) {}
unsafe extern "C" fn dispose(p: Context) {
    unsafe { bt_abi::delete(p.cast(), size_of::<Detector>()) }
}
#[unsafe(export_name = "gGjkEpaPenetrationTolerance")]
static TOLERANCE: crate::physics::tuning::Float = crate::physics::tuning::Float::new(0.001);

pub(in super::super) unsafe fn kind(s: Shape) -> i32 {
    // The polymorphic collision shape begins with the class descriptor.
    unsafe { s.cast::<i32>().add(2).read() }
}
pub(in super::super) unsafe fn margin(s: Shape) -> f32 {
    unsafe { method::<extern "C" fn(Shape) -> f32>(s, 12)(s) }
}
#[unsafe(export_name = "_ZN17btGjkPairDetectorC1EPK13btConvexShapeS2_iiffP22btVoronoiSimplexSolverP30btConvexPenetrationDepthSolver")]
unsafe extern "C" fn init(
    out: *mut Detector,
    a: Shape,
    b: Shape,
    kind_a: i32,
    kind_b: i32,
    margin_a: f32,
    margin_b: f32,
    simplex: Solver,
    depth: Context,
) {
    unsafe {
        out.write(Detector {
            table: VIRTUALS,
            axis: Vector::new([0., 1., 0.]),
            depth,
            simplex,
            a,
            b,
            kind_a,
            kind_b,
            margin_a,
            margin_b,
            ignore: false,
            cached_distance: 0.,
            method: -1,
            iterations: 0,
            degenerate: 0,
            catch: 1,
            fix: 1,
        });
    }
}
#[unsafe(export_name = "_ZN17btGjkPairDetectorC1EPK13btConvexShapeS2_P22btVoronoiSimplexSolverP30btConvexPenetrationDepthSolver")]
unsafe extern "C" fn create(
    out: *mut Detector,
    a: Shape,
    b: Shape,
    simplex: Solver,
    depth: Context,
) {
    unsafe {
        init(
            out,
            a,
            b,
            kind(a),
            kind(b),
            margin(a),
            margin(b),
            simplex,
            depth,
        )
    }
}
#[unsafe(export_name = "_ZN17btGjkPairDetectorC2EPK13btConvexShapeS2_iiffP22btVoronoiSimplexSolverP30btConvexPenetrationDepthSolver")]
unsafe extern "C" fn base_init(
    out: *mut Detector,
    a: Shape,
    b: Shape,
    ka: i32,
    kb: i32,
    ma: f32,
    mb: f32,
    simplex: Solver,
    depth: Context,
) {
    unsafe { init(out, a, b, ka, kb, ma, mb, simplex, depth) }
}
#[unsafe(export_name = "_ZN17btGjkPairDetectorC2EPK13btConvexShapeS2_P22btVoronoiSimplexSolverP30btConvexPenetrationDepthSolver")]
unsafe extern "C" fn base_create(
    out: *mut Detector,
    a: Shape,
    b: Shape,
    simplex: Solver,
    depth: Context,
) {
    unsafe { create(out, a, b, simplex, depth) }
}
struct Pair {
    a: SupportMap,
    b: SupportMap,
    ta: Transform,
    tb: Transform,
    simplex: Solver,
    depth: Context,
    debug: Context,
    flat: bool,
}
#[inline]
unsafe fn support_point(shape: &SupportMap, pose: &Transform, dir: V) -> V {
    let matrix = rows(&pose.basis);
    let local = apply(transpose(matrix), dir);
    let point = unsafe { shape.vertex(local) };
    add(apply(matrix, point), pose.origin.xyz)
}
extern "C" fn support(ctx: Context, d: &V, flatten: i32, out: &mut Support) {
    let p = unsafe { &*ctx.cast::<Pair>() };
    // Pair and both source shapes are borrowed for one synchronous solve.
    out.a = unsafe { support_point(&p.a, &p.ta, *d) };
    out.b = unsafe { support_point(&p.b, &p.tb, neg(*d)) };
    if flatten != 0 && p.flat {
        out.a[2] = 0.;
        out.b[2] = 0.;
    }
    out.w = sub(out.a, out.b);
}
extern "C" fn reset(ctx: Context) {
    unsafe { simplex::reset((*ctx.cast::<Pair>()).simplex) }
}
extern "C" fn contains(ctx: Context, w: &V) -> i32 {
    let v = Vector::new(*w);
    unsafe { simplex::contains(&*(*ctx.cast::<Pair>()).simplex, &*(&raw const v).cast()).into() }
}
extern "C" fn add_closest(ctx: Context, s: &Support, out: &mut V) -> i32 {
    let [w, a, b] = [s.w, s.a, s.b].map(Vector::new);
    unsafe {
        let solver = (*ctx.cast::<Pair>()).simplex;
        simplex::add(
            solver,
            (&raw const w).cast(),
            (&raw const a).cast(),
            (&raw const b).cast(),
        );
        let mut v = MaybeUninit::<Vector>::uninit();
        if !simplex::closest(solver, (&raw mut v).cast()) {
            return 0;
        }
        *out = v.assume_init().xyz;
    }
    1
}
extern "C" fn full(ctx: Context) -> i32 {
    unsafe { simplex::full((*ctx.cast::<Pair>()).simplex).into() }
}
extern "C" fn points(ctx: Context, out: &mut V) {
    let mut p = MaybeUninit::<Vector>::uninit();
    let mut q = MaybeUninit::<Vector>::uninit();
    unsafe {
        simplex::points(
            (*ctx.cast::<Pair>()).simplex,
            (&raw mut p).cast(),
            (&raw mut q).cast(),
        );
        *out = q.assume_init().xyz;
    }
}
extern "C" fn penetration(ctx: Context, axis: &mut V, a: &mut V, b: &mut V) -> i32 {
    type Depth = extern "C" fn(
        Context,
        Solver,
        Shape,
        Shape,
        &Transform,
        &Transform,
        &mut Vector,
        &mut Vector,
        &mut Vector,
        Context,
    ) -> bool;
    let p = unsafe { &*ctx.cast::<Pair>() };
    let mut normal = Vector::new(ZERO);
    let mut pa = normal;
    let mut pb = normal;
    let depth = unsafe { method::<Depth>(p.depth, 2) };
    let found = depth(
        p.depth,
        p.simplex,
        p.a.object,
        p.b.object,
        &p.ta,
        &p.tb,
        &mut normal,
        &mut pa,
        &mut pb,
        p.debug,
    );
    *axis = normal.xyz;
    *a = pa.xyz;
    *b = pb.xyz;
    found.into()
}
unsafe fn solve(
    this: &mut Detector,
    input: &Input,
    debug: Context,
) -> Option<(Vector, Vector, f32)> {
    this.cached_distance = 0.;
    let planar = |shape| matches!(unsafe { kind(shape) }, 17 | 18);
    let mut state = Pair {
        a: unsafe { SupportMap::new(this.a) },
        b: unsafe { SupportMap::new(this.b) },
        ta: input.a,
        tb: input.b,
        simplex: this.simplex,
        depth: this.depth,
        debug,
        flat: planar(this.a) && planar(this.b),
    };
    let offset = scale(add(input.a.origin.xyz, input.b.origin.xyz), 0.5);
    state.ta.origin.xyz = sub(input.a.origin.xyz, offset);
    state.tb.origin.xyz = sub(input.b.origin.xyz, offset);
    let q = Query {
        context: (&raw mut state).cast(),
        support,
        reset,
        contains,
        full,
        add_closest,
        points,
        penetration,
        margin_a: if this.ignore { 0. } else { this.margin_a },
        margin_b: if this.ignore { 0. } else { this.margin_b },
        max_sq: input.maximum,
        tolerance: TOLERANCE.get(),
        has_depth: (!this.depth.is_null()).into(),
        catch_degenerate: this.catch,
    };
    let mut result = Result::default();
    let contact = q.contact(
        &mut result,
        state.a.is_primitive() && state.b.is_primitive(),
    );
    this.axis = Vector::new(result.axis);
    this.cached_distance = result.cached_distance;
    this.iterations = result.iterations;
    this.degenerate = result.degenerate;
    this.method = result.method;
    contact.then(|| {
        (
            Vector::new(result.normal),
            Vector::new(add(offset, result.point)),
            result.distance,
        )
    })
}
#[unsafe(export_name = "_ZN17btGjkPairDetector26getClosestPointsNonVirtualERKN36btDiscreteCollisionDetectorInterface17ClosestPointInputERNS0_6ResultEP12btIDebugDraw")]
unsafe extern "C" fn detect(this: &mut Detector, input: &Input, output: Context, debug: Context) {
    if let Some((normal, point, depth)) = unsafe { solve(this, input, debug) } {
        let emit = unsafe { method::<extern "C" fn(Context, &Vector, &Vector, f32)>(output, 4) };
        emit(output, &normal, &point, depth)
    }
}
#[unsafe(export_name = "_ZN17btGjkPairDetector16getClosestPointsERKN36btDiscreteCollisionDetectorInterface17ClosestPointInputERNS0_6ResultEP12btIDebugDrawb")]
unsafe extern "C" fn closest(
    this: &mut Detector,
    input: &Input,
    output: Context,
    debug: Context,
    _swap: bool,
) {
    unsafe { detect(this, input, output, debug) }
}

// A cast reuses its detector, including the cached axis, for its full
// lifetime. The query and result pointers are borrowed only for this call.
impl Detector {
    pub(in super::super) unsafe fn new(
        a: Shape,
        b: Shape,
        simplex: Solver,
        depth: Context,
    ) -> Self {
        let mut out = MaybeUninit::uninit();
        unsafe {
            create(out.as_mut_ptr(), a, b, simplex, depth);
            out.assume_init()
        }
    }
    pub(in super::super) unsafe fn query(
        &mut self,
        a: Transform,
        b: Transform,
        debug: Context,
    ) -> Option<(Vector, Vector, f32)> {
        unsafe {
            solve(
                self,
                &Input {
                    a,
                    b,
                    maximum: 1e18,
                },
                debug,
            )
        }
    }
}

impl Detector {
    pub(in super::super) unsafe fn limited(
        &mut self,
        a: Transform,
        b: Transform,
        maximum: f32,
        debug: Context,
    ) -> Option<(Vector, Vector, f32)> {
        unsafe { solve(self, &Input { a, b, maximum }, debug) }
    }
}
