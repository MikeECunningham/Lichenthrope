// Altered Rust port of btGjkPairDetector. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_array::method,
    dynamics::{Transform, Vector, apply, rows, transpose},
    manifold::simplex::api as simplex,
    shapes::api::SupportMap,
};
use super::*;
use std::{ffi::c_void, mem::MaybeUninit};
type Context = *mut c_void;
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
bt_table!("17btGjkPairDetector", super::super::bullet_callbacks::closest_points::INFO;destroy,dispose,closest);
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
#[cfg_attr(
    not(feature = "game"),
    unsafe(
        export_name = "_ZN17btGjkPairDetectorC1EPK13btConvexShapeS2_P22btVoronoiSimplexSolverP30btConvexPenetrationDepthSolver"
    )
)]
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
#[cfg(not(feature = "game"))]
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
#[cfg(not(feature = "game"))]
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
// Both support maps and the optional depth solver stay alive for one
// synchronous query. External support methods can have side effects.
pub(super) struct Pair<'a> {
    a: SupportMap<'a>,
    b: SupportMap<'a>,
    ta: Transform,
    tb: Transform,
    depth: Context,
    debug: Context,
    flat: bool,
}
#[inline]
fn support_point(shape: &SupportMap, pose: &Transform, dir: V) -> V {
    let matrix = rows(&pose.basis);
    let local = apply(transpose(matrix), dir);
    let point = shape.vertex(local);
    add(apply(matrix, point), pose.origin.xyz)
}
impl Pair<'_> {
    #[inline]
    pub(super) fn vertex(&self, d: V, flatten: bool) -> Support {
        let mut a = support_point(&self.a, &self.ta, d);
        let mut b = support_point(&self.b, &self.tb, neg(d));
        if flatten && self.flat {
            a[2] = 0.;
            b[2] = 0.;
        }
        Support { a, b, w: sub(a, b) }
    }

    pub(super) fn overlaps(&self) -> bool {
        intersects(|dir| self.vertex(dir, true).w)
    }

    pub(super) fn penetration(
        &self,
        simplex: &mut Active<'_>,
        axis: &mut V,
        a: &mut V,
        b: &mut V,
    ) -> bool {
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
        let mut normal = Vector::new(ZERO);
        let mut pa = normal;
        let mut pb = normal;
        let depth = unsafe { method::<Depth>(self.depth, 2) };
        let found = depth(
            self.depth,
            simplex.solver(),
            self.a.object(),
            self.b.object(),
            &self.ta,
            &self.tb,
            &mut normal,
            &mut pa,
            &mut pb,
            self.debug,
        );
        *axis = normal.xyz;
        *a = pa.xyz;
        *b = pb.xyz;
        found
    }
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
        depth: this.depth,
        debug,
        flat: planar(this.a) && planar(this.b),
    };
    let offset = scale(add(input.a.origin.xyz, input.b.origin.xyz), 0.5);
    state.ta.origin.xyz = sub(input.a.origin.xyz, offset);
    state.tb.origin.xyz = sub(input.b.origin.xyz, offset);
    // The overlap search uses its own simplex. On immutable shapes we can
    // delay it until the distance search needs its answer. External support
    // methods must run in the original order, even before reset.
    let overlap = (!state.a.is_primitive() || !state.b.is_primitive()).then(|| state.overlaps());
    let mut q = Query {
        pair: state,
        simplex: unsafe { Active::start(this.simplex) },
        margin_a: if this.ignore { 0. } else { this.margin_a },
        margin_b: if this.ignore { 0. } else { this.margin_b },
        max_sq: input.maximum,
        tolerance: TOLERANCE.get(),
        has_depth: !this.depth.is_null(),
        catch_degenerate: this.catch != 0,
    };
    let mut result = Result::default();
    let contact = q.contact(&mut result, overlap);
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

unsafe extern "C" fn detect(this: &mut Detector, input: &Input, output: Context, debug: Context) {
    if let Some((normal, point, depth)) = unsafe { solve(this, input, debug) } {
        let emit = unsafe { method::<extern "C" fn(Context, &Vector, &Vector, f32)>(output, 4) };
        emit(output, &normal, &point, depth)
    }
}
#[cfg_attr(
    not(feature = "game"),
    unsafe(
        export_name = "_ZN17btGjkPairDetector16getClosestPointsERKN36btDiscreteCollisionDetectorInterface17ClosestPointInputERNS0_6ResultEP12btIDebugDrawb"
    )
)]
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
