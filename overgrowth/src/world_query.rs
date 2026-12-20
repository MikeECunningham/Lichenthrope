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

#[unsafe(no_mangle)]
pub(in super::super) extern "C" fn lich_bt_world_route(shape: i32, ray: bool, flags: u32) -> Route {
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

#[unsafe(no_mangle)]
pub(in super::super) extern "C" fn lich_bt_world_segment(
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
    let translate = world.inverse_rotate(negate(world.origin.0));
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

#[unsafe(no_mangle)]
pub(in super::super) extern "C" fn lich_bt_world_normal(
    world: &Transform,
    local: &V,
    normal: &mut V,
) {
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
#[unsafe(no_mangle)]
pub(in super::super) extern "C" fn lich_bt_world_contact(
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
    out.local_a = a.inverse_rotate(sub(out.point, a.origin.0));
    out.local_b = b.inverse_rotate(sub(*point, b.origin.0));
}

type Object = *mut std::ffi::c_void;

// Ray and sweep callbacks terminate at zero even if the current candidate
// would not pass the filter. A contact query skips its own object without
// asking the user's filter to process it.
#[unsafe(no_mangle)]
pub(in super::super) extern "C" fn lich_bt_candidate(
    ctx: Object,
    object: Object,
    exclude: Object,
    fraction: f32,
    accept: extern "C" fn(Object, Object) -> bool,
    visit: extern "C" fn(Object, Object),
) -> bool {
    if fraction == 0. {
        return false;
    }
    if !object.is_null() && object != exclude && accept(ctx, object) {
        visit(ctx, object);
    }
    true
}

#[repr(C)]
pub(in super::super) struct ShapeTag {
    pub(in super::super) wrapper: Object,
    pub(in super::super) part: i32,
    pub(in super::super) index: i32,
}
#[unsafe(no_mangle)]
pub(in super::super) extern "C" fn lich_bt_contact_order(tags: &mut [ShapeTag; 2], swapped: bool) {
    if swapped {
        tags.swap(0, 1);
    }
}

// An explicit pair receives the distance threshold, an AABB visitor
// uses the default of zero. Both release the temporary algorithm before
// the associated body wrappers go out of scope.
#[unsafe(no_mangle)]
pub(in super::super) extern "C" fn lich_bt_contact_pair(
    ctx: Object,
    direct: bool,
    distance: f32,
    find: extern "C" fn(Object) -> Object,
    test: extern "C" fn(Object, Object, f32),
    release: extern "C" fn(Object, Object),
) {
    let algorithm = find(ctx);
    if !algorithm.is_null() {
        test(ctx, algorithm, if direct { distance } else { 0. });
        release(ctx, algorithm);
    }
}

#[cfg(test)]
mod tests {
    use super::super::Vector;
    use super::*;
    use std::mem::MaybeUninit;
    fn at(x: f32) -> Transform {
        let v = |p| Vector(p, MaybeUninit::uninit());
        Transform {
            rows: [v([0., -1., 0.]), v([1., 0., 0.]), v([0., 0., 1.])],
            origin: v([x, 0., 0.]),
        }
    }

    #[test]
    fn candidate_exclusion_precedes_filters_and_zero_fraction_stops_walk() {
        extern "C" fn accept(ctx: Object, _: Object) -> bool {
            unsafe {
                (*ctx.cast::<Vec<u8>>()).push(1);
            }
            true
        }
        extern "C" fn exact(ctx: Object, _: Object) {
            unsafe {
                (*ctx.cast::<Vec<u8>>()).push(2);
            }
        }
        let mut log = Vec::<u8>::new();
        let ctx = (&raw mut log).cast();
        let none = std::ptr::null_mut();
        assert!(!lich_bt_candidate(ctx, ctx, none, -0., accept, exact));
        assert!(lich_bt_candidate(ctx, ctx, ctx, 1., accept, exact));
        assert!(log.is_empty());
        assert!(lich_bt_candidate(ctx, ctx, none, 1., accept, exact));
        assert_eq!(log, [1, 2]);
    }

    #[test]
    fn pair_dispatch_applies_threshold_only_to_explicit_requests() {
        extern "C" fn find(ctx: Object) -> Object {
            ctx
        }
        extern "C" fn no_algorithm(_: Object) -> Object {
            std::ptr::null_mut()
        }
        extern "C" fn test(ctx: Object, _: Object, limit: f32) {
            unsafe {
                (*ctx.cast::<Vec<f32>>()).push(limit);
            }
        }
        extern "C" fn release(ctx: Object, _: Object) {
            unsafe {
                (*ctx.cast::<Vec<f32>>()).push(-1.);
            }
        }
        let mut log = Vec::<f32>::new();
        let ctx = (&raw mut log).cast();
        lich_bt_contact_pair(ctx, false, 0.2, find, test, release);
        lich_bt_contact_pair(ctx, true, 0.2, no_algorithm, test, release);
        lich_bt_contact_pair(ctx, true, 0.2, find, test, release);
        assert_eq!(log, [0., -1., 0.2, -1.]);
    }

    #[test]
    fn ray_only_accelerators() {
        assert_eq!(lich_bt_world_route(0, true, 8), Route::Gjk);
        assert_eq!(lich_bt_world_route(0, false, 8), Route::Continuous);
        assert_eq!(lich_bt_world_route(SCALED_MESH, false, 0), Route::Triangles);
        assert_eq!(lich_bt_world_route(HEIGHTFIELD, true, 16), Route::Triangles);
        assert_eq!(
            lich_bt_world_route(HEIGHTFIELD, true, 0),
            Route::Heightfield
        );
        assert_eq!(lich_bt_world_route(PLANE, false, 0), Route::Plane);
    }
    #[test]
    fn scaled_cast_is_local_before_scaling() {
        let mut s = Segment {
            start: [0.; 3],
            end: [0.; 3],
            low: [0.; 3],
            high: [0.; 3],
        };
        lich_bt_world_segment(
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
        lich_bt_world_contact(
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
