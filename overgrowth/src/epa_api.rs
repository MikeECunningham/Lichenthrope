// Altered Rust port of btGjkEpa2 and btGjkEpaPenetrationDepthSolver.
// Copyright Erwin Coumans, Nathanael Presson and contributors. Zlib license.
use super::super::shapes::api::SupportMap;
use super::*;

type Shape = *const c_void;
pub(in crate::physics) use crate::physics::shapes::api::convex::margin;
use crate::physics::{
    manifold::simplex,
    shapes::{api::convex, vector},
};

use super::super::dynamics::Vector;
use std::ffi::c_void;

enum Sources<'a> {
    Cached(&'a [SupportMap<'a>; 2]),
    Dynamic([Shape; 2]),
    #[cfg(not(feature = "game"))]
    Point(Shape, f32),
}

impl Support for Sources<'_> {
    #[inline]
    fn sample(&self, side: usize, d: V, with_margin: bool) -> V {
        // SAFETY: these views are constructed for a single synchronous
        // search. Only xyz are defined on all virtual support results.
        let shape = match self {
            Self::Cached(maps) => return maps[side].sample(d, with_margin),
            Self::Dynamic(shapes) => shapes[side],
            #[cfg(not(feature = "game"))]
            Self::Point(a, radius) => {
                if side == 1 {
                    return if with_margin {
                        scale(super::super::shapes::margin_direction(d), *radius)
                    } else {
                        ZERO
                    };
                }
                *a
            }
        };
        let dir = vector(d);
        unsafe {
            if with_margin {
                convex::support(shape, &dir).0
            } else {
                convex::core(shape, &dir).0
            }
        }
    }
}

#[cfg(not(feature = "game"))]
mod reference {
    use super::*;
    use std::mem::MaybeUninit;

    // The SDK sResults contract writes only status and witnesses on failure.
    #[repr(C)]
    struct Results {
        status: MaybeUninit<i32>,
        witnesses: MaybeUninit<[Vector; 2]>,
        normal: MaybeUninit<Vector>,
        distance: MaybeUninit<f32>,
    }
    impl Results {
        fn initialize(&mut self, status: Status) {
            self.status.write(status as i32);
            self.witnesses.write([Vector::new(ZERO); 2]);
        }

        fn store(&mut self, result: Result<(Status, Hit), Status>) -> bool {
            match result {
                Ok((status, hit)) => {
                    self.status.write(status as i32);
                    self.witnesses.write(hit.witnesses.map(Vector::new));
                    self.normal.write(Vector::new(hit.normal));
                    self.distance.write(hit.distance);
                    true
                }
                Err(status) => {
                    self.initialize(status);
                    false
                }
            }
        }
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
        let mut pair = Pair::new(Sources::Dynamic([a, b]), wa, wb);
        out.store(distance(&mut pair, *guess).map(|hit| (Status::Separated, hit)))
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
        let mut pair = Pair::new(Sources::Dynamic([a, b]), wa, wb);
        out.store(penetration(&mut pair, *guess, margins).map(|hit| (Status::Penetrating, hit)))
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
        let mut pair = Pair::new(Sources::Dynamic([a, b]), wa, wb);
        out.store(signed_distance(&mut pair, *guess))
    }

    #[unsafe(export_name = "_ZN15btGjkEpaSolver214SignedDistanceERK9btVector3fPK13btConvexShapeRK11btTransformRNS_8sResultsE")]
    unsafe extern "C" fn point(
        p: &V,
        radius: f32,
        a: Shape,
        wa: &Transform,
        out: &mut Results,
    ) -> f32 {
        let position = Transform {
            basis: [X, Y, Z].map(Vector::new),
            origin: Vector::new(*p),
        };
        let combined = unsafe { margin(a) } + radius;
        let mut pair = Pair::new(Sources::Point(a, radius), wa, &position);
        // The point overload returns the separating distance separately.
        out.initialize(Status::Separated);
        let search = gjk(&pair, [1.0; 3]);
        if search.status == Status::Separated {
            let [a, b] = search.simplex.witnesses(&pair).map(|p| pair.world_point(p));
            let delta = sub(b, a);
            let d = length(delta);
            let normal = divide(delta, d);
            out.normal.write(Vector::new(normal));
            out.witnesses
                .write([Vector::new(add(a, scale(normal, combined))), Vector::new(b)]);
            return d - combined;
        }
        if search.status == Status::Penetrating {
            match penetration(&mut pair, search.ray, true) {
                Ok(hit) => {
                    let [a, b] = hit.witnesses;
                    out.store(Ok((Status::Penetrating, hit)));
                    let delta = sub(a, b);
                    let d = length(delta);
                    if d >= f32::EPSILON {
                        out.normal.write(Vector::new(divide(delta, d)));
                    }
                    return -d;
                }
                Err(status) => out.initialize(status),
            }
        }
        f32::MAX
    }

    #[test]
    fn failure_preserves_the_callers_normal_and_distance() {
        let mut out = Results {
            status: MaybeUninit::uninit(),
            witnesses: MaybeUninit::uninit(),
            normal: MaybeUninit::new(Vector::new(Y)),
            distance: MaybeUninit::new(123.0),
        };
        assert!(!out.store(Err(Status::Separated)));
        // The caller supplies normal and distance. Store fills in the rest.
        unsafe {
            assert_eq!(out.witnesses.assume_init().map(|p| p.xyz), [ZERO; 2]);
            assert_eq!(out.normal.assume_init().xyz, Y);
            assert_eq!(out.distance.assume_init(), 123.);
            assert_eq!(out.status.assume_init(), Status::Separated as i32);
        }
    }
}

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
    let maps = unsafe { [SupportMap::new(a), SupportMap::new(b)] };
    let shapes = if maps.iter().all(SupportMap::is_primitive) {
        Sources::Cached(&maps)
    } else {
        Sources::Dynamic([a, b])
    };
    let (inside, hit) = solve_depth(shapes, wa, wb, || unsafe {
        simplex::api::reset(solver.cast())
    });
    let [first, second] = hit.witnesses.map(Vector::new);
    unsafe {
        pa.write(first);
        pb.write(second);
        normal.write(Vector::new(hit.normal));
    }
    inside
}
