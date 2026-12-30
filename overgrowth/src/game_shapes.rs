// Altered Rust translation of Bullet 2.89 shape construction and access.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! The engine still lends these handles to animation and script bindings.
//! Match allocation class and size as well as layout, so a shape can safely
//! be released by either owner. Tests in game/checks compare with the headers.
use super::{Ptr, Quaternion, aligned};
use crate::physics::{
    bullet_abi::{field, read},
    compound::api as compound,
    scalar,
    shapes::api::{mesh, points, primitives, sphere_shape},
};

/// # Safety
/// Supply writable box storage and a live half-extents vector.
pub unsafe fn init_box(dst: Ptr, dimensions: Ptr) {
    unsafe { primitives::obb::init(dst.cast(), &*dimensions.cast()) }
}

/// # Safety
/// Supply writable cylinder storage and a live half-extents vector.
pub unsafe fn init_cylinder(dst: Ptr, dimensions: Ptr) {
    unsafe { primitives::cylinder::init(dst.cast(), &*dimensions.cast()) }
}

/// # Safety
/// Pass a completed ray callback. Its hit body is a non-owning reference.
pub unsafe fn ray_hit(callback: Ptr) -> bool {
    unsafe { !read::<Ptr>(callback.cast(), 16).is_null() }
}

/// # Safety
/// Pass writable vec3 storage and a readable btVector3. Do not copy the
/// unused fourth lane into whatever follows the three-component vector.
pub unsafe fn to_vec3(dst: Ptr, src: Ptr) {
    unsafe { std::ptr::copy(src, dst, 12) }
}

/// # Safety
/// Pass two initialized quaternions, a readable scalar and writable output.
pub unsafe fn slerp(dst: Ptr, a: Ptr, b: Ptr, t: Ptr) {
    fn dot(a: Quaternion, b: Quaternion) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
    }
    let (a, b, t) = unsafe {
        (
            a.cast::<Quaternion>().read(),
            b.cast::<Quaternion>().read(),
            t.cast::<f32>().read(),
        )
    };
    let product = dot(a, b) / (dot(a, a) * dot(b, b)).sqrt();
    // Bullet returns the first operand for parallel and degenerate inputs.
    // Deliberately retain non-unit lengths and times outside the interval.
    let q = if product.abs() < 1.0 - f32::EPSILON {
        let theta = scalar::acos(product.abs());
        let denominator = scalar::sin(theta);
        let a_weight = scalar::sin((1.0 - t) * theta) / denominator;
        let b_weight = scalar::sin(if product < 0.0 { -t } else { t } * theta) / denominator;
        std::array::from_fn(|i| a[i] * a_weight + b[i] * b_weight)
    } else {
        a
    };
    unsafe { dst.cast::<Quaternion>().write(q) }
}

/// # Safety
/// Supply a readable vector of half extents. The result is caller-owned.
pub unsafe fn new_box(half: Ptr) -> Ptr {
    let p = aligned::<[u8; 80]>();
    unsafe { primitives::obb::init(p.cast(), &*half.cast()) }
    p.cast()
}

/// # Safety
/// Supply two readable arrays of at least count elements each.
pub unsafe fn new_multi_sphere(centers: Ptr, radii: Ptr, count: i32) -> Ptr {
    let p = aligned::<[u8; 168]>();
    unsafe { points::multi::init(p.cast(), centers.cast(), radii.cast(), count) }
    p.cast()
}

/// # Safety
/// Pass a live multi-sphere and a valid index. The result is borrowed.
pub unsafe fn sphere_center(p: Ptr, index: i32) -> Ptr {
    let points = unsafe { read::<Ptr>(p.cast(), 120) };
    unsafe { points.add(index as usize * 16) }
}

/// # Safety
/// The triangle must remain live and unmoved for the duration of the borrow.
pub unsafe fn triangle_vertex(p: Ptr, index: i32) -> Ptr {
    assert!((0..3).contains(&index));
    unsafe { field::<u8>(p.cast(), 80 + index as usize * 16) }
}

/// # Safety
/// Pass uninitialized, aligned storage for a sphere.
pub unsafe fn init_sphere(p: Ptr, radius: f32) {
    unsafe { sphere_shape(p.cast(), radius) }
}

pub fn new_sphere(radius: f32) -> Ptr {
    let p = aligned::<[u8; 72]>();
    unsafe { init_sphere(p.cast(), radius) }
    p.cast()
}

pub fn new_compound() -> Ptr {
    let p = aligned::<compound::Compound>();
    unsafe { compound::init(p, true, 0) }
    p.cast()
}

/// # Safety
/// Supply a readable normal. The resulting plane is caller-owned.
pub unsafe fn new_plane(normal: Ptr, constant: f32) -> Ptr {
    let p = aligned::<[u8; 104]>();
    unsafe { mesh::plane::init(p.cast(), &*normal.cast(), constant) }
    p.cast()
}

/// Borrow a hull's original, unscaled coordinates for a checkpoint.
/// Bullet keeps a fourth alignment lane. Only the first three coordinates
/// carry data in a saved query.
///
/// # Safety
/// Supply a live convex hull. The pointer expires when the shape is
/// changed or released. A zero count does not require an allocation.
pub unsafe fn unscaled_hull_points(p: Ptr) -> (*const [f32; 4], i32) {
    unsafe {
        let points = points::hull::array(p.cast());
        ((*points).data.cast(), (*points).len)
    }
}

pub fn new_hull() -> Ptr {
    unsafe { hull_from_vertices::<16>(std::ptr::null_mut(), 0) }
}

/// Build once from packed xyz or Bullet's padded vectors. Incrementally
/// adding N points with bounds refresh does six scans after every point.
///
/// # Safety
/// Each record must contain three readable floats at the specified byte
/// stride. The constructor copies them and never reads the padding lane.
pub unsafe fn hull_from_vertices<const STRIDE: usize>(first: Ptr, count: usize) -> Ptr {
    const { assert!(STRIDE == 12 || STRIDE == 16) }
    let count = i32::try_from(count).expect("too many hull vertices");
    let p = aligned::<[u8; 152]>();
    unsafe { points::hull::init(p.cast(), first.cast(), count, STRIDE as i32) }
    p.cast()
}

/// # Safety
/// Supply a live exclusive convex hull and a valid point to copy.
pub unsafe fn add_vertex(p: Ptr, point: Ptr) {
    unsafe { points::hull::push(p.cast(), &*point.cast(), true) }
}

/// # Safety
/// Supply a live mesh interface that outlives the new shape.
pub unsafe fn convex_mesh(source: Ptr) -> Ptr {
    let p = aligned::<[u8; 128]>();
    unsafe { mesh::convex_mesh::init(p.cast(), source.cast(), true) }
    p.cast()
}

/// # Safety
/// Supply a live mesh interface that outlives the new acceleration structure.
pub unsafe fn triangle_mesh(source: Ptr, quantized: bool) -> Ptr {
    let p = aligned::<[u8; 104]>();
    unsafe { mesh::accelerated::init(p.cast(), source.cast(), quantized, true) }
    p.cast()
}

/// # Safety
/// Pass a live triangle mesh shape. The returned interface is borrowed.
pub unsafe fn mesh_source(p: Ptr) -> Ptr {
    unsafe { read(p.cast(), 64) }
}

/// # Safety
/// Supply readable scaling factors and a triangle mesh that outlives the new shape.
pub unsafe fn scaled_mesh(child: Ptr, scale: Ptr) -> Ptr {
    let p = aligned::<[u8; 56]>();
    unsafe { mesh::scaled::init(p.cast(), child.cast(), &*scale.cast()) }
    p.cast()
}

/// # Safety
/// Pass a live scaled mesh. Its child is borrowed.
pub unsafe fn mesh_child(p: Ptr) -> Ptr {
    unsafe { read(p.cast(), 48) }
}

/// Create a box owned by the caller. Bullet keeps the half-extents as a
/// four-lane vector even though the game supplies just three components.
pub fn box_part(half: [f32; 3]) -> Ptr {
    let mut extent = super::Vector::new(half);
    unsafe { new_box((&raw mut extent).cast()) }
}

/// Preserve the original two-sphere representation of a skeletal capsule.
/// It can have a different collision margin from a btCapsuleShape.
pub fn capsule_part(half_height: f32, radius: f32) -> Ptr {
    let mut ends = [[0.0, -half_height, 0.0], [0.0, half_height, 0.0]].map(super::Vector::new);
    let mut radii = [radius; 2];
    unsafe { new_multi_sphere(ends.as_mut_ptr().cast(), radii.as_mut_ptr().cast(), 2) }
}

/// A scaled point sphere uses the same collision dispatch as the pairs.
pub fn ellipsoid_part(mut radius: f32, scale: [f32; 3]) -> Ptr {
    let mut origin = super::Vector::new([0.; 3]);
    let mut scale = super::Vector::new(scale);
    unsafe {
        let shape = new_multi_sphere((&raw mut origin).cast(), (&raw mut radius).cast(), 1);
        super::set_scaling(shape, (&raw mut scale).cast());
        shape
    }
}

/// # Safety
/// The compound must be exclusively accessible. The caller remains the
/// owner of the child and must keep it alive for the compound's lifetime.
pub unsafe fn attach_part(compound: Ptr, child: Ptr, position: [f32; 3], rotation: [f32; 4]) {
    use crate::physics::shapes::{Transform, vector};
    let pose = Transform {
        rows: super::rotation(rotation).map(vector),
        origin: vector(position),
    };
    unsafe { compound::add_child(&mut *compound.cast(), &pose, child.cast()) }
}

#[test]
fn bulk_hull_preserves_points_and_bounds_at_both_strides() {
    use crate::physics::shapes::{Transform, api, vector};
    let mut xyz = [
        [-0.0_f32, 3., 4.],
        [5., -6., 2.],
        [-0.0, 3., 4.],
        [0.25, 3., -19.],
        [-4., 5., 10.],
    ];
    let mut padded = xyz.map(|[x, y, z]| [x, y, z, f32::NAN]);
    let pose = Transform {
        rows: [[0.6, 0.8, 0.], [-0.8, 0.6, 0.], [0., 0., 1.]].map(vector),
        origin: vector([-1., 2., -3.]),
    };
    // Each input remains valid for the whole copy. Read only the initialized
    // xyz lanes of the output and release each owning handle exactly once.
    unsafe {
        let incremental = new_hull();
        for count in 0..=xyz.len() {
            if count > 0 {
                add_vertex(incremental, padded[count - 1].as_mut_ptr().cast());
            }
            let bounds = |p: Ptr| api::aabb(p.cast(), &pose).map(|v| v.0.map(f32::to_bits));
            for bulk in [
                hull_from_vertices::<12>(xyz.as_mut_ptr().cast(), count),
                hull_from_vertices::<16>(padded.as_mut_ptr().cast(), count),
            ] {
                let (points, len) = unscaled_hull_points(bulk);
                assert_eq!(len as usize, count);
                for (i, expected) in xyz[..count].iter().enumerate() {
                    let point = points.add(i).cast::<[f32; 3]>().read();
                    assert_eq!(point.map(f32::to_bits), expected.map(f32::to_bits));
                }
                assert_eq!(bounds(bulk), bounds(incremental));
                super::delete(bulk);
            }
        }
        super::delete(incremental);
    }
}
