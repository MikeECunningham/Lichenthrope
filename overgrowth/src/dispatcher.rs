// Altered Rust port of Bullet 2.89 btCollisionDispatcher, its MT counterpart
// and btCompoundCollisionAlgorithm. Copyright Erwin Coumans and contributors.
// See ../BULLET-LICENSE.txt.
//! The MT dispatcher discovers contacts on workers. Rebuild the manifold
//! array only after the join, using pair order, never worker completion order.

#[path = "dispatch_tables.rs"]
pub(super) mod tables;

use std::ffi::c_void;
type Ptr = *mut c_void;
type Visit = extern "C" fn(Ptr, i32);

// Native factory array order. Registration can still override individual
// cells of the two dispatch tables after construction, as GImpact does.
#[repr(i32)]
pub enum Factory {
    Empty,
    Spheres,
    SphereTriangle,
    TriangleSphere,
    Boxes,
    ConvexPlane,
    PlaneConvex,
    Convex,
    ConvexConcave,
    ConcaveConvex,
    Compounds,
    CompoundFirst,
    CompoundSecond,
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_factory(a: i32, b: i32, distance: bool) -> Factory {
    const BOX: i32 = 0;
    const TRIANGLE: i32 = 1;
    const SPHERE: i32 = 8;
    const PLANE: i32 = 28;
    const COMPOUND: i32 = 31;
    let convex = |n| n < 20;
    let concave = |n| (21..30).contains(&n);
    match (a, b) {
        (SPHERE, SPHERE) => Factory::Spheres,
        (SPHERE, TRIANGLE) => Factory::SphereTriangle,
        (TRIANGLE, SPHERE) => Factory::TriangleSphere,
        // Closest points use GJK even when contact generation uses the
        // dedicated oriented-box routine.
        (BOX, BOX) if !distance => Factory::Boxes,
        (_, PLANE) if convex(a) => Factory::ConvexPlane,
        (PLANE, _) if convex(b) => Factory::PlaneConvex,
        _ if convex(a) && convex(b) => Factory::Convex,
        _ if convex(a) && concave(b) => Factory::ConvexConcave,
        _ if concave(a) && convex(b) => Factory::ConcaveConvex,
        (COMPOUND, COMPOUND) => Factory::Compounds,
        (COMPOUND, _) => Factory::CompoundFirst,
        (_, COMPOUND) => Factory::CompoundSecond,
        _ => Factory::Empty,
    }
}

#[repr(C)]
struct CacheThresholds {
    breaking: f32,
    processing: f32,
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_thresholds(
    relative: bool,
    base: f32,
    a: *const c_void,
    b: *const c_void,
    limit_a: f32,
    limit_b: f32,
    shape: extern "C" fn(*const c_void, f32) -> f32,
) -> CacheThresholds {
    // btMin selects the second operand on ties, including signed zeros.
    let lower = |x, y| if x < y { x } else { y };
    CacheThresholds {
        breaking: if relative {
            lower(shape(a, base), shape(b, base))
        } else {
            base
        },
        processing: lower(limit_a, limit_b),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_response(flags_a: i32, flags_b: i32) -> i32 {
    const STATIC_OR_KINEMATIC: i32 = 3;
    const SENSOR: i32 = 4;
    i32::from(
        (flags_a | flags_b) & SENSOR == 0
            && (flags_a & STATIC_OR_KINEMATIC == 0 || flags_b & STATIC_OR_KINEMATIC == 0),
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_needs_pair(
    a: Ptr,
    b: Ptr,
    active_a: bool,
    active_b: bool,
    accepts: extern "C" fn(Ptr, Ptr) -> i32,
) -> i32 {
    ((active_a || active_b) && accepts(a, b) != 0 && accepts(b, a) != 0).into()
}

// Each pair caches its algorithm until broadphase separation. Discrete
// jobs must not even borrow the shared TOI slot mutably. The MT adapter
// dispatches continuous pairs serially, in their original cache order.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_bt_near(
    pair: Ptr,
    cached: bool,
    discrete: bool,
    create: extern "C" fn(Ptr) -> bool,
    process: extern "C" fn(Ptr),
    sweep: extern "C" fn(Ptr) -> f32,
    earliest: *mut f32,
) {
    if !cached && !create(pair) {
        return;
    }
    if discrete {
        process(pair);
    } else {
        let hit = sweep(pair);
        unsafe {
            if hit < *earliest {
                *earliest = hit;
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_dispatch_range(ctx: Ptr, start: i32, end: i32, visit: Visit) {
    for i in start..end {
        visit(ctx, i);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_dispatch_batch(
    ctx: Ptr,
    pairs: i32,
    discrete: bool,
    standard: bool,
    run: extern "C" fn(Ptr, bool),
    collect: Visit,
    size: extern "C" fn(Ptr) -> i32,
    index: Visit,
) {
    if pairs <= 0 {
        return;
    }
    // Continuous dispatch shares hit fractions. Custom callbacks may also
    // rely on visitation order. Both run serially before the cache rebuild.
    run(ctx, discrete && standard);
    for i in 0..pairs {
        collect(ctx, i);
    }
    for i in 0..size(ctx) {
        index(ctx, i);
    }
}

// A predictive contact can outlive the list reconstructed from broadphase
// pairs. A stale index must never remove the unrelated contact now there.
fn slot<T: PartialEq>(array: &[T], item: T, hint: i32) -> Option<usize> {
    let i = hint as usize;
    if array.get(i) == Some(&item) {
        Some(i)
    } else {
        array.iter().position(|p| p == &item)
    }
}
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_bt_object_slot(
    objects: *const Ptr,
    count: i32,
    object: Ptr,
    hint: i32,
) -> i32 {
    if count <= 0 {
        return -1;
    }
    // Do not remove another object just because it now occupies an old
    // index. Validate the index before destroying any proxy or pair.
    let entries = unsafe { std::slice::from_raw_parts(objects, count as usize) };
    slot(entries, object, hint).map_or(-1, |i| i as i32)
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_detect(
    world: Ptr,
    update: extern "C" fn(Ptr),
    compute: extern "C" fn(Ptr),
    dispatch: extern "C" fn(Ptr),
) {
    update(world);
    compute(world);
    dispatch(world);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bt_detach_manifold(
    array: *mut Ptr,
    count: usize,
    item: Ptr,
    hint: i32,
    renumber: extern "C" fn(Ptr, i32),
) -> i32 {
    if count == 0 {
        return 0;
    }
    // SAFETY: the dispatcher is outside a batch and owns the pointer array
    // exclusively. renumber writes only the moved manifold's index field.
    let array = unsafe { std::slice::from_raw_parts_mut(array, count) };
    if let Some(i) = slot(array, item, hint) {
        array.swap(i, count - 1);
        renumber(array[i], i as i32);
        1
    } else {
        0
    }
}

// btCollisionWorld normalizes the segment before inverting its components.
// The finite parallel-axis sentinel and the strict hit cutoff are significant
// for rays starting on a triangle or exactly at a broadphase boundary.
#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_ray_setup(
    from: &[f32; 3],
    to: &[f32; 3],
    inverse: &mut [f32; 3],
    sign: &mut [u32; 3],
) -> f32 {
    let v = crate::collision::sub(*to, *from);
    let scale = 1. / crate::collision::dot(v, v).sqrt();
    let unit = v.map(|x| x * scale);
    *inverse = unit.map(|x| if x == 0. { 1e18 } else { 1. / x });
    *sign = inverse.map(|x| u32::from(x < 0.));
    crate::collision::dot(unit, v)
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_accept_cast(normal: &mut [f32; 3], fraction: f32, closest: f32) -> i32 {
    let sq = crate::collision::dot(*normal, *normal);
    if sq > 0.0001 && fraction < closest {
        let k = 1. / sq.sqrt();
        *normal = normal.map(|x| x * k);
        1
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_object_bounds(
    w: Ptr,
    count: i32,
    all: bool,
    active: extern "C" fn(Ptr, i32) -> i32,
    update: Visit,
) {
    object_bounds(w, 0..count, all, active, update)
}

pub(super) fn object_bounds(
    w: Ptr,
    range: std::ops::Range<i32>,
    all: bool,
    active: extern "C" fn(Ptr, i32) -> i32,
    update: Visit,
) {
    for i in range {
        if all || active(w, i) != 0 {
            update(w, i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn processing_limits_and_shape_relative_thresholds_are_independent() {
        extern "C" fn relative(obj: *const c_void, base: f32) -> f32 {
            base * obj.addr() as f32
        }
        let a = std::ptr::without_provenance(3);
        let b = std::ptr::without_provenance(2);
        let limits = lich_bt_thresholds(true, 0.25, a, b, 4., 7., relative);
        assert_eq!((limits.breaking, limits.processing), (0.5, 4.));
        let fixed = lich_bt_thresholds(false, 0.25, a, b, 0., -0., relative);
        assert_eq!(fixed.breaking, 0.25);
        assert_eq!(fixed.processing.to_bits(), (-0_f32).to_bits());
    }

    #[test]
    fn detached_or_reordered_contacts() {
        assert_eq!(slot(&[7, 4, 2], 4, 1), Some(1));
        assert_eq!(slot(&[7, 4, 2], 7, 8), Some(0));
        assert_eq!(slot(&[7, 4, 2], 5, 1), None);
        assert_eq!(slot(&[], 3, 0), None);
    }
    #[test]
    fn static_and_sensor_pairs_do_not_respond() {
        assert_eq!(lich_bt_response(1, 2), 0);
        assert_eq!(lich_bt_response(2, 0), 1);
        assert_eq!(lich_bt_response(4, 0), 0);
        assert_eq!(lich_bt_response(0, 8), 1);
    }
}

#[path = "collision_config.rs"]
pub(in crate::physics) mod configuration;

#[path = "dispatcher_api.rs"]
pub(super) mod api;
