// Altered Rust port of btGjkEpa2 and btGjkEpaPenetrationDepthSolver.
// Copyright Erwin Coumans, Nathanael Presson and contributors. Zlib license.
use super::*;
use super::super::shapes::api::SupportMap;

type Shape = *const c_void;
#[repr(C)]
pub(in super::super) struct Point(pub(in super::super) [f32; 4]);
unsafe extern "C" {
    #[link_name = "_ZNK13btConvexShape31localGetSupportVertexNonVirtualERK9btVector3"]
    fn hull(s: Shape, d: &Vector) -> Point;
    #[link_name = "_ZNK13btConvexShape44localGetSupportVertexWithoutMarginNonVirtualERK9btVector3"]
    fn core(s: Shape, d: &Vector) -> Point;
    #[link_name = "_ZNK13btConvexShape19getMarginNonVirtualEv"]
    pub(in super::super) fn margin(s: Shape) -> f32;
    #[link_name = "_ZN22btVoronoiSimplexSolver5resetEv"]
    fn reset_simplex(s: *mut c_void);
}
pub(in super::super) extern "C" fn support(shape: Shape, d: &V, with_margin: bool, out: &mut V) {
    let v = Vector::new(*d);
    let Point([x, y, z, _]) = unsafe {
        if with_margin {
            hull(shape, &v)
        } else {
            core(shape, &v)
        }
    };
    *out = [x, y, z];
}

// The solver can try multiple directions and then walk the polytope.
// Decode a pair of local shape views only once for that whole operation.
// No points or margins survive beyond the call, even on separating paths.
extern "C" fn cached_support(p: Shape, d: &V, with_margin: bool, out: &mut V) {
    // SAFETY: passed only the addresses of the two SupportMaps in solve.
    *out = unsafe { (&*p.cast::<SupportMap>()).sample(*d, with_margin) };
}
#[unsafe(export_name = "_ZN15btGjkEpaSolver220StackSizeRequirementEv")]
extern "C" fn stack_size() -> i32 {
    // Public legacy value: sizeof(gjkepa2_impl::GJK)+sizeof(gjkepa2_impl::EPA).
    29264
}
#[unsafe(export_name = "_ZN15btGjkEpaSolver28DistanceEPK13btConvexShapeRK11btTransformS2_S5_RK9btVector3RNS_8sResultsE")]
extern "C" fn separation(
    a: Shape,
    wa: &Transform,
    b: Shape,
    wb: &Transform,
    guess: &V,
    out: &mut Results,
) -> bool {
    lich_bt_epa(a, wa, b, wb, guess, support, out, 0, false) != 0
}
#[unsafe(export_name = "_ZN15btGjkEpaSolver211PenetrationEPK13btConvexShapeRK11btTransformS2_S5_RK9btVector3RNS_8sResultsEb")]
extern "C" fn depth(
    a: Shape,
    wa: &Transform,
    b: Shape,
    wb: &Transform,
    guess: &V,
    out: &mut Results,
    margins: bool,
) -> bool {
    lich_bt_epa(a, wa, b, wb, guess, support, out, 1, margins) != 0
}
#[unsafe(export_name = "_ZN15btGjkEpaSolver214SignedDistanceEPK13btConvexShapeRK11btTransformS2_S5_RK9btVector3RNS_8sResultsE")]
extern "C" fn signed(
    a: Shape,
    wa: &Transform,
    b: Shape,
    wb: &Transform,
    guess: &V,
    out: &mut Results,
) -> bool {
    lich_bt_epa(a, wa, b, wb, guess, support, out, 2, false) != 0
}

enum Sample {
    Object(Shape),
    Sphere(f32),
}
extern "C" fn surface(shape: Shape, d: &V, with_margin: bool, out: &mut V) {
    match unsafe { &*shape.cast::<Sample>() } {
        Sample::Object(obj) => support(*obj, d, with_margin, out),
        Sample::Sphere(radius) => {
            *out = if with_margin {
                scale(super::super::shapes::margin_direction(*d), *radius)
            } else {
                ZERO
            };
        }
    }
}
#[unsafe(export_name = "_ZN15btGjkEpaSolver214SignedDistanceERK9btVector3fPK13btConvexShapeRK11btTransformRNS_8sResultsE")]
unsafe extern "C" fn point(p: &V, radius: f32, a: Shape, wa: &Transform, out: &mut Results) -> f32 {
    let object = Sample::Object(a);
    let ball = Sample::Sphere(radius);
    let position = Transform {
        basis: [X, Y, Z].map(Vector::new),
        origin: Vector::new(*p),
    };
    let combined = unsafe { margin(a) } + radius;
    lich_bt_epa_point(
        (&raw const object).cast(),
        wa,
        (&raw const ball).cast(),
        &position,
        combined,
        surface,
        out,
    )
}
extern "C" fn reset(solver: *mut c_void) {
    unsafe { reset_simplex(solver) }
}
#[unsafe(export_name = "_ZN30btGjkEpaPenetrationDepthSolver12calcPenDepthER22btVoronoiSimplexSolverPK13btConvexShapeS4_RK11btTransformS7_R9btVector3S9_S9_P12btIDebugDraw")]
pub(in super::super) unsafe extern "C" fn solve(
    _this: Shape,
    solver: *mut c_void,
    a: Shape,
    b: Shape,
    wa: &Transform,
    wb: &Transform,
    normal: *mut Vector,
    pa: *mut Vector,
    pb: *mut Vector,
    _debug: *mut c_void,
) -> bool {
    let mut result = Results {
        status: MaybeUninit::uninit(),
        witnesses: MaybeUninit::uninit(),
        normal: MaybeUninit::uninit(),
        distance: MaybeUninit::uninit(),
    };
    let (left, right) = unsafe { (SupportMap::new(a), SupportMap::new(b)) };
    let ok = if left.is_primitive() && right.is_primitive() {
        lich_bt_epa_depth(
            (&raw const left).cast(), wa, (&raw const right).cast(), wb,
            cached_support, reset, solver, &mut result,
        )
    } else {
        lich_bt_epa_depth(a, wa, b, wb, support, reset, solver, &mut result)
    };
    // Even a separating fallback supplies both witnesses and a normal.
    unsafe {
        let [first, second] = result.witnesses.assume_init();
        pa.write(first);
        pb.write(second);
        normal.write(result.normal.assume_init());
    }
    ok != 0
}
