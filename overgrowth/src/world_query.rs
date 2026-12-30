/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2006 Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Altered port of btCollisionWorld.cpp. Keep the two ways of applying an
//! inverse transform separate. They round differently around mesh seams.

#![forbid(unsafe_code)]

use super::{Transform, V, add, from_fn, negate, scale, sub};

const MESH: i32 = 21;
const SCALED_MESH: i32 = 22;
const HEIGHTFIELD: i32 = 24;
const PLANE: i32 = 28;

#[repr(i32)]
#[derive(PartialEq, Eq, Debug)]
pub(in super::super) enum Route {
    Skip,
    Simplex,
    Gjk,
    Continuous,
    Plane,
    Mesh,
    Scaled,
    Heightfield,
    Triangles,
    Compound,
}

pub(in super::super) fn world_route(shape: i32, ray: bool, flags: u32) -> Route {
    match shape {
        ..=19 if !ray => Route::Continuous,
        ..=19 if flags & 8 != 0 => Route::Gjk,
        ..=19 => Route::Simplex,
        MESH => Route::Mesh,
        SCALED_MESH if ray => Route::Scaled,
        HEIGHTFIELD if ray && flags & 16 == 0 => Route::Heightfield,
        PLANE if !ray => Route::Plane,
        22..=29 => Route::Triangles,
        31 => Route::Compound,
        _ => Route::Skip,
    }
}

#[repr(C)]
pub(in super::super) struct Segment {
    pub(in super::super) start: V,
    pub(in super::super) end: V,
    pub(in super::super) low: V,
    pub(in super::super) high: V,
}

pub(in super::super) fn world_segment(
    world: &Transform,
    from: &V,
    to: &V,
    scaling: Option<&V>,
    cast_low: Option<&V>,
    cast_high: Option<&V>,
    out: &mut Segment,
) {
    // world.inverse() * endpoint. Scaled BVHs divide each component
    // separately, without applying the inverse scale to the hit normal.
    let translate = world.inverse_rotate(negate(world.origin.xyz));
    let project = |v: V| {
        let local = add(world.inverse_rotate(v), translate);
        if let Some(s) = scaling {
            from_fn(|i| local[i] / s[i])
        } else {
            local
        }
    };
    let a = project(*from);
    let b = project(*to);
    out.start = a;
    out.end = b;
    out.low = from_fn(|i| if b[i] < a[i] { b[i] } else { a[i] });
    out.high = from_fn(|i| if b[i] > a[i] { b[i] } else { a[i] });
    if let (Some(l), Some(h)) = (cast_low, cast_high) {
        out.low = add(out.low, *l);
        out.high = add(out.high, *h);
    }
}

pub(in super::super) fn world_normal(world: &Transform, local: &V, normal: &mut V) {
    *normal = world.rotate(*local);
}

#[repr(C)]
pub(in super::super) struct Contact {
    pub(in super::super) point: V,
    pub(in super::super) local_a: V,
    pub(in super::super) local_b: V,
}

// Callback-only contacts have no lifetime in a persistent manifold. In
// particular don't apply a breaking threshold or material combination.
pub(in super::super) fn world_contact(
    first: &Transform,
    second: &Transform,
    swapped: bool,
    normal: &V,
    point: &V,
    depth: f32,
    out: &mut Contact,
) {
    let (a, b) = if swapped {
        (second, first)
    } else {
        (first, second)
    };
    out.point = add(*point, scale(*normal, depth));
    out.local_a = a.inverse_rotate(sub(out.point, a.origin.xyz));
    out.local_b = b.inverse_rotate(sub(*point, b.origin.xyz));
}

type Object = *mut std::ffi::c_void;

// Ray and sweep callbacks terminate at zero even if the current candidate
// would not pass the filter. A contact query skips its own object without
// asking the user's filter to process it.
pub(in super::super) fn visit_candidate(
    object: Object,
    exclude: Object,
    fraction: f32,
    accept: impl FnOnce(Object) -> bool,
    visit: impl FnOnce(Object),
) -> bool {
    if fraction == 0. {
        return false;
    }
    if !object.is_null() && object != exclude && accept(object) {
        visit(object);
    }
    true
}

#[repr(C)]
pub(in super::super) struct ShapeTag {
    pub(in super::super) wrapper: Object,
    pub(in super::super) part: i32,
    pub(in super::super) index: i32,
}
pub(in super::super) fn contact_order(tags: &mut [ShapeTag; 2], swapped: bool) {
    if swapped {
        tags.swap(0, 1);
    }
}

// An AABB visitor uses the default distance of zero. The algorithm is
// dropped here while the body wrappers used to create it are still live.
pub(in super::super) fn dispatch_pair<A>(
    algorithm: Option<A>,
    direct: bool,
    distance: f32,
    test: impl FnOnce(&A, f32),
) {
    if let Some(algorithm) = algorithm {
        test(&algorithm, if direct { distance } else { 0. });
    }
}

#[cfg(test)]
mod tests {
    use super::super::Vector;
    use super::*;

    fn at(x: f32) -> Transform {
        let v = Vector::new;
        Transform {
            basis: [v([0., -1., 0.]), v([1., 0., 0.]), v([0., 0., 1.])],
            origin: v([x, 0., 0.]),
        }
    }

    #[test]
    fn candidate_exclusion_precedes_filters_and_zero_fraction_stops_walk() {
        let log = std::cell::RefCell::new(Vec::new());
        let accept = |_| {
            log.borrow_mut().push(1);
            true
        };
        let exact = |_| log.borrow_mut().push(2);
        let object = std::ptr::dangling_mut();
        let none = std::ptr::null_mut();
        assert!(!visit_candidate(object, none, -0., accept, exact));
        assert!(visit_candidate(object, object, 1., accept, exact));
        assert!(log.borrow().is_empty());
        assert!(visit_candidate(object, none, 1., accept, exact));
        assert_eq!(log.into_inner(), [1, 2]);
    }

    #[test]
    fn pair_dispatch_applies_threshold_only_to_explicit_requests() {
        use std::cell::RefCell;
        struct Lease<'a>(&'a RefCell<Vec<f32>>);
        impl Drop for Lease<'_> {
            fn drop(&mut self) {
                self.0.borrow_mut().push(-1.);
            }
        }
        let log = RefCell::new(Vec::new());
        let test = |_: &Lease<'_>, limit| log.borrow_mut().push(limit);
        dispatch_pair(Some(Lease(&log)), false, 0.2, test);
        dispatch_pair(None, true, 0.2, test);
        dispatch_pair(Some(Lease(&log)), true, 0.2, test);
        assert_eq!(log.into_inner(), [0., -1., 0.2, -1.]);
    }

    #[test]
    fn ray_only_accelerators() {
        assert_eq!(world_route(0, true, 8), Route::Gjk);
        assert_eq!(world_route(0, false, 8), Route::Continuous);
        assert_eq!(world_route(SCALED_MESH, false, 0), Route::Triangles);
        assert_eq!(world_route(HEIGHTFIELD, true, 16), Route::Triangles);
        assert_eq!(world_route(HEIGHTFIELD, true, 0), Route::Heightfield);
        assert_eq!(world_route(PLANE, false, 0), Route::Plane);
    }
    #[test]
    fn scaled_cast_is_local_before_scaling() {
        let mut s = Segment {
            start: [0.; 3],
            end: [0.; 3],
            low: [0.; 3],
            high: [0.; 3],
        };
        world_segment(
            &at(2.),
            &[5., 4., 0.],
            &[2., 1., 1.],
            Some(&[2., -3., 1.]),
            None,
            None,
            &mut s,
        );
        assert_eq!(s.start, [2., 1., 0.]);
        assert_eq!(s.end, [0.5, 0., 1.]);
        assert_eq!(s.low, [0.5, 0., 0.]);
        assert_eq!(s.high, [2., 1., 1.]);
    }
    #[test]
    fn swapped_contact_follows_manifold_body_order() {
        let mut c = Contact {
            point: [0.; 3],
            local_a: [0.; 3],
            local_b: [0.; 3],
        };
        world_contact(
            &at(2.),
            &at(6.),
            true,
            &[1., 0., 0.],
            &[4., 0., 0.],
            -1.,
            &mut c,
        );
        assert_eq!(c.point, [3., 0., 0.]);
        assert_eq!(c.local_a, [0., 3., 0.]);
        assert_eq!(c.local_b, [0., -2., 0.]);
    }
}
