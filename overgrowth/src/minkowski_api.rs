// Altered Rust port of btMinkowskiPenetrationDepthSolver.cpp.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_array::method,
    dynamics, epa,
    gjk::api::{Detector, kind},
    manifold::simplex::api::Solver,
};
use super::*;
type Object = *const c_void;
type Raw = *mut c_void;
bt_table!("33btMinkowskiPenetrationDepthSolver","30btConvexPenetrationDepthSolver";destroy,dispose,penetration);
extern "C" fn destroy(_o: Raw) {}
unsafe extern "C" fn dispose(o: Raw) {
    unsafe { bt_abi::delete(o.cast(), size_of::<Raw>()) }
}

// The public array historically reserves room for 20 query-local axes.
// Queries work on private copies to avoid races between independent shapes.
const SPHERE: [Vector; SAMPLES] = [
    vector([0.0, -0.0, -1.0]),
    vector([0.723608, -0.525725, -0.447219]),
    vector([-0.276388, -0.850649, -0.447219]),
    vector([-0.894426, -0.0, -0.447216]),
    vector([-0.276388, 0.850649, -0.44722]),
    vector([0.723608, 0.525725, -0.447219]),
    vector([0.276388, -0.850649, 0.44722]),
    vector([-0.723608, -0.525725, 0.447219]),
    vector([-0.723608, 0.525725, 0.447219]),
    vector([0.276388, 0.850649, 0.447219]),
    vector([0.894426, 0.0, 0.447216]),
    vector([-0.0, 0.0, 1.0]),
    vector([0.425323, -0.309011, -0.850654]),
    vector([-0.162456, -0.499995, -0.850654]),
    vector([0.262869, -0.809012, -0.525738]),
    vector([0.425323, 0.309011, -0.850654]),
    vector([0.850648, -0.0, -0.525736]),
    vector([-0.52573, -0.0, -0.850652]),
    vector([-0.68819, -0.499997, -0.525736]),
    vector([-0.162456, 0.499995, -0.850654]),
    vector([-0.68819, 0.499997, -0.525736]),
    vector([0.262869, 0.809012, -0.525738]),
    vector([0.951058, 0.309013, 0.0]),
    vector([0.951058, -0.309013, 0.0]),
    vector([0.587786, -0.809017, 0.0]),
    vector([0.0, -1.0, 0.0]),
    vector([-0.587786, -0.809017, 0.0]),
    vector([-0.951058, -0.309013, -0.0]),
    vector([-0.951058, 0.309013, -0.0]),
    vector([-0.587786, 0.809017, -0.0]),
    vector([-0.0, 1.0, -0.0]),
    vector([0.587786, 0.809017, -0.0]),
    vector([0.68819, -0.499997, 0.525736]),
    vector([-0.262869, -0.809012, 0.525738]),
    vector([-0.850648, 0.0, 0.525736]),
    vector([-0.262869, 0.809012, 0.525738]),
    vector([0.68819, 0.499997, 0.525736]),
    vector([0.52573, 0.0, 0.850652]),
    vector([0.162456, -0.499995, 0.850654]),
    vector([-0.425323, -0.309011, 0.850654]),
    vector([-0.425323, 0.309011, 0.850654]),
    vector([0.162456, 0.499995, 0.850654]),
];
#[unsafe(export_name = "_ZN33btMinkowskiPenetrationDepthSolver24getPenetrationDirectionsEv")]
extern "C" fn directions() -> *mut Vector {
    const INITIAL: [Vector; LIMIT] = {
        let mut axes = [vector(ZERO); LIMIT];
        let mut i = 0;
        while i < SAMPLES {
            axes[i] = SPHERE[i];
            i += 1
        }
        axes
    };
    // The SDK appends preferred directions in the spare tail. Keep the
    // returned pointer stable for this worker and private to its queries.
    thread_local! {
        static AXES: std::cell::Cell<[Vector; LIMIT]> = const { std::cell::Cell::new(INITIAL) };
    }
    AXES.with(|axes| axes.as_ptr().cast())
}
struct Context<'a> {
    solver: *mut Solver,
    objects: [Object; 2],
    a: &'a Transform,
    b: &'a Transform,
    debug: Raw,
}
unsafe extern "C" fn closest(
    ctx: Raw,
    origin: &Vector,
    axis: &Vector,
    witness: &mut Vector,
    distance: &mut f32,
) -> bool {
    let q = unsafe { &*ctx.cast::<Context>() };
    let mut detector =
        unsafe { Detector::new(q.objects[0], q.objects[1], q.solver, std::ptr::null_mut()) };
    detector.axis = dynamics::Vector::new(axis.0);
    let mut a = unsafe { std::ptr::from_ref(q.a).cast::<dynamics::Transform>().read() };
    let b = unsafe { std::ptr::from_ref(q.b).cast::<dynamics::Transform>().read() };
    a.origin = dynamics::Vector::new(origin.0);
    if let Some((_, point, depth)) = unsafe { detector.query(a, b, q.debug) } {
        *witness = vector(point.xyz);
        *distance = depth;
        true
    } else {
        false
    }
}
#[unsafe(export_name = "_ZN33btMinkowskiPenetrationDepthSolver12calcPenDepthER22btVoronoiSimplexSolverPK13btConvexShapeS4_RK11btTransformS7_R9btVector3S9_S9_P12btIDebugDraw")]
unsafe extern "C" fn penetration(
    _o: Raw,
    solver: *mut Solver,
    sa: Object,
    sb: Object,
    a: &Transform,
    b: &Transform,
    normal: *mut Vector,
    pa: *mut Vector,
    pb: *mut Vector,
    debug: Raw,
) -> bool {
    let _ = VIRTUALS;
    let objects = [sa, sb];
    let shapes = objects.map(|object| unsafe {
        Shape {
            object,
            preferred: method(object, 22),
            support: method(object, 19),
            count: method::<extern "C" fn(Object) -> i32>(object, 21)(object),
            margin: epa::api::margin(object),
        }
    });
    let mut context = Context {
        solver,
        objects,
        a,
        b,
        debug,
    };
    let flat = objects
        .into_iter()
        .all(|s| matches!(unsafe { kind(s) }, 17 | 18));
    unsafe {
        lich_minkowski_penetration(
            &SPHERE,
            &shapes,
            a,
            b,
            flat,
            (&raw mut context).cast(),
            closest,
            normal,
            pa,
            pb,
        )
    }
}
pub(in super::super) fn table() -> *const () {
    VIRTUALS
}
