/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2010 Erwin Coumans  http://bulletphysics.org

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Altered version of Bullet 2.89 btInternalEdgeUtility.cpp and
//! btTriangleInfoMap.h. Keep the native BVH candidate order and triangle
//! map storage, including cumulative flags on edges with several neighbors.

use super::dynamics::{
    Quaternion, Transform, V, Vector, add, apply, rotate, rotation, rows, scale, transpose,
};
use super::scalar;
use crate::collision::{cross, dot, sub};
use std::{array::from_fn, f32::consts::PI, ffi::c_void};

type Triangle = [V; 3];
const LARGE: f32 = 1e18;
const CONVEX_BACKFACE: i32 = 1;
const CONCAVE_TWO_SIDED: i32 = 2;
const CONVEX_TWO_SIDED: i32 = 4;

#[repr(C)]
struct Info {
    flags: i32,
    angles: [f32; 3],
}

#[repr(C)]
struct MeshPart {
    vertices: *const u8,
    indices: *const u8,
    vertex_count: i32,
    face_count: i32,
    vertex_stride: i32,
    index_stride: i32,
    scalar_bytes: i32,
    index_bytes: i32,
}

#[repr(C, align(16))]
struct Query {
    vertices: [Vector; 3],
    minimum: Vector,
    maximum: Vector,
    part: i32,
    face: i32,
}

impl Query {
    fn new(vertices: [Vector; 3], part: i32, face: i32) -> Self {
        let mut minimum = [LARGE; 3];
        let mut maximum = [-LARGE; 3];
        for v in &vertices {
            for i in 0..3 {
                if v.xyz[i] < minimum[i] {
                    minimum[i] = v.xyz[i];
                }
                if v.xyz[i] > maximum[i] {
                    maximum[i] = v.xyz[i];
                }
            }
        }
        Self {
            vertices,
            minimum: Vector::new(minimum),
            maximum: Vector::new(maximum),
            part,
            face,
        }
    }
}

impl MeshPart {
    // Bullet's mesh lock guarantees face_count and vertex_count records
    // with these byte strides. Read only xyz, without trailing padding.
    unsafe fn triangle(&self, face: i32, scaling: V) -> Option<[Vector; 3]> {
        let base = unsafe { self.indices.add(face as usize * self.index_stride as usize) };
        let indices = match self.index_bytes {
            // The native BVH accepts byte indices too. Never read a
            // three-byte face through a pointer to three u32s.
            1 => unsafe { base.cast::<[u8; 3]>().read_unaligned() }.map(u32::from),
            2 => unsafe { base.cast::<[u16; 3]>().read_unaligned() }.map(u32::from),
            4 => unsafe { base.cast::<[u32; 3]>().read_unaligned() },
            _ => return None,
        };
        if indices.iter().any(|&i| i >= self.vertex_count as u32) {
            return None;
        }
        Some(indices.map(|index| {
            let v = unsafe {
                self.vertices
                    .add(index as usize * self.vertex_stride as usize)
            };
            let xyz = if self.scalar_bytes == 4 {
                let coords = unsafe { v.cast::<V>().read_unaligned() };
                from_fn(|i| coords[i] * scaling[i])
            } else {
                let coords = unsafe { v.cast::<[f64; 3]>().read_unaligned() };
                from_fn(|i| (coords[i] * f64::from(scaling[i])) as f32)
            };
            Vector::new(xyz)
        }))
    }
}

type Search = extern "C" fn(*mut c_void, &Query);

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_edges_mesh(
    mesh: &MeshPart,
    scaling: &V,
    part: i32,
    ctx: *mut c_void,
    search: Search,
) {
    if mesh.vertices.is_null()
        || mesh.indices.is_null()
        || mesh.vertex_count <= 0
        || !matches!(mesh.scalar_bytes, 4 | 8)
        || mesh.vertex_stride < 0
        || mesh.index_stride < 0
    {
        return;
    }
    for face in 0..mesh.face_count {
        if let Some(triangle) = unsafe { mesh.triangle(face, *scaling) } {
            search(ctx, &Query::new(triangle, part, face));
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_edges_terrain(
    vertices: &[Vector; 3],
    part: i32,
    face: i32,
    ctx: *mut c_void,
    search: Search,
) {
    search(ctx, &Query::new(*vertices, part, face));
}

#[unsafe(no_mangle)]
extern "C" fn lich_edge_key(part: i32, face: i32) -> i32 {
    (part << 21) | face
}

fn unit(v: V) -> V {
    scale(v, 1.0 / dot(v, v).sqrt())
}

fn face_cross([a, b, c]: Triangle) -> V {
    cross(sub(b, a), sub(c, a))
}

fn axis_angle(axis: V, angle: f32) -> Quaternion {
    let half = angle * 0.5;
    let [x, y, z] = scale(axis, scalar::sin(half) / dot(axis, axis).sqrt());
    [x, y, z, scalar::cos(half)]
}

fn angle(edge: V, normal_a: V, normal_b: V) -> f32 {
    scalar::atan2(dot(normal_b, edge), dot(normal_b, normal_a))
}

fn inward(edge: V, normal: V, to_opposite: V) -> V {
    let n = unit(cross(edge, normal));
    if dot(n, to_opposite) < 0.0 {
        scale(n, -1.0)
    } else {
        n
    }
}

#[derive(Debug, PartialEq)]
struct Edge {
    slot: usize,
    angle: f32,
    flags: i32,
}

fn connected(a: Triangle, b: Triangle, equal: f32, planar: f32) -> Option<Edge> {
    // Bullet checks the squared area against the *vertex* threshold too.
    let cross_b = face_cross(b);
    if dot(cross_b, cross_b) < equal {
        return None;
    }
    let cross_a = face_cross(a);
    if dot(cross_a, cross_a) < equal {
        return None;
    }

    let mut matches = [(0, 0); 2];
    let mut count = 0;
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            let delta = sub(x, y);
            if dot(delta, delta) < equal {
                if count == 2 {
                    return None;
                } // duplicate triangle
                matches[count] = (i, j);
                count += 1;
            }
        }
    }
    if count != 2 {
        return None;
    }
    // The closing edge runs from 2 to 0. Reverse its neighbor too.
    if matches[0].0 == 0 && matches[1].0 == 2 {
        matches.swap(0, 1);
    }
    let [(i, k), (j, l)] = matches;
    // Two matches to the same endpoint do not form an edge.
    if i == j || k == l {
        return None;
    }
    let other_a = a[3 - i - j];
    let other_b = b[3 - k - l];
    let normal_a = unit(cross_a);
    let normal_b = unit(face_cross([b[l], b[k], other_b]));
    let edge = unit(sub(a[j], a[i]));
    let inward_a = inward(edge, normal_a, sub(other_a, a[i]));
    let inward_b = inward(edge, normal_b, sub(other_b, b[k]));
    let calculated_edge = cross(inward_a, inward_b);

    let (corrected, convex) = if dot(calculated_edge, calculated_edge) < planar {
        (0.0, false)
    } else {
        let calculated_normal = unit(cross(unit(calculated_edge), inward_a));
        let bend = PI - angle(calculated_normal, inward_a, inward_b);
        let convex = dot(normal_a, inward_b) < 0.0;
        (if convex { bend } else { -bend }, convex)
    };
    let computed_b = rotate(axis_angle(sub(a[i], a[j]), -corrected), normal_a);
    let swap = dot(computed_b, normal_b) < 0.0;
    Some(Edge {
        slot: i,
        angle: -corrected,
        flags: (i32::from(convex) << i) | (i32::from(swap) << (3 + i)),
    })
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_edges_connect(
    query: &Query,
    vertices: &[Vector; 3],
    part: i32,
    face: i32,
    equal: f32,
    planar: f32,
    map: *mut c_void,
    get_or_insert: extern "C" fn(*mut c_void, i32) -> *mut Info,
) {
    if (query.part, query.face) == (part, face) {
        return;
    }
    let a = query.vertices.map(|v| v.xyz);
    let b = vertices.map(|v| v.xyz);
    if let Some(edge) = connected(a, b, equal, planar) {
        let key = lich_edge_key(query.part, query.face);
        // The native map owns this record until its next insertion.
        let info = unsafe { &mut *get_or_insert(map, key) };
        info.angles[edge.slot] = edge.angle;
        info.flags |= edge.flags;
    }
}

fn segment(point: V, start: V, end: V) -> Option<V> {
    let delta = sub(end, start);
    let squared = dot(delta, delta);
    if squared < f32::EPSILON * f32::EPSILON {
        return None;
    }
    let t = dot(sub(point, start), delta) / squared;
    Some(add(start, scale(delta, t.clamp(0.0, 1.0))))
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_edge_nearest(
    point: *const Vector,
    start: *const Vector,
    end: *const Vector,
    out: *mut Vector,
) {
    // Copy inputs first, as the public Bullet helper permits aliasing.
    unsafe {
        let nearest = segment((*point).xyz, (*start).xyz, (*end).xyz);
        out.write(nearest.map(Vector::new).unwrap_or(*start));
    }
}

fn clamp_normal(edge: V, normal: V, contact: V, limit: f32) -> Option<V> {
    let current = angle(unit(cross(edge, normal)), normal, contact);
    if (limit < 0.0 && current < limit) || (limit >= 0.0 && current > limit) {
        Some(apply(rotation(axis_angle(edge, limit - current)), contact))
    } else {
        None
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_edge_clamp(
    edge: *const V,
    normal: *const V,
    contact: *const V,
    limit: f32,
    out: *mut Vector,
) -> i32 {
    if let Some(v) = unsafe { clamp_normal(*edge, *normal, *contact, limit) } {
        unsafe { out.write(Vector::new(v)) };
        1
    } else {
        0
    }
}

#[repr(C)]
struct Settings {
    convex_epsilon: f32,
    distance: f32,
    max_angle: f32,
    flags: i32,
}

fn nearest_edge(tri: Triangle, info: &Info, contact: V, settings: &Settings) -> Option<usize> {
    let mut best = None;
    let mut distance = LARGE;
    for i in 0..3 {
        if info.angles[i].abs() < settings.max_angle {
            let p = segment(contact, tri[i], tri[(i + 1) % 3]).unwrap_or(tri[i]);
            let delta = sub(contact, p);
            let d = dot(delta, delta).sqrt();
            if d < distance {
                distance = d;
                best = Some(i);
            }
        }
    }
    best.filter(|_| distance < settings.distance)
}

fn adjust_normal(tri: Triangle, info: &Info, point: V, local: V, settings: &Settings) -> Option<V> {
    let i = nearest_edge(tri, info, point, settings)?;
    let front = if settings.flags & CONVEX_BACKFACE == 0 {
        1.0
    } else {
        -1.0
    };
    let normal = unit(face_cross(tri));
    let contact = unit(local);
    let angle = info.angles[i];
    if angle != 0.0 {
        let edge = sub(tri[i], tri[(i + 1) % 3]);
        let sign = if info.flags & (1 << i) != 0 {
            1.0
        } else {
            -1.0
        };
        let n_a = scale(normal, sign);
        let mut neighbor = rotate(axis_angle(edge, angle), normal);
        if info.flags & (8 << i) != 0 {
            neighbor = scale(neighbor, -1.0);
        }
        let n_b = scale(neighbor, sign);
        let back = dot(contact, n_a) < settings.convex_epsilon
            && dot(contact, n_b) < settings.convex_epsilon;
        if !back {
            // Bullet recomputes the unnormalized local normal for the
            // second and third edges when clamping a convex contact.
            let v = if i == 0 { contact } else { local };
            let clamped = clamp_normal(edge, n_a, v, angle)?;
            return (settings.flags & CONVEX_TWO_SIDED != 0
                || dot(clamped, scale(normal, front)) > 0.0)
                .then_some(clamped);
        }
    }
    if settings.flags & CONCAVE_TWO_SIDED != 0 {
        Some(if dot(normal, contact) < 0.0 {
            scale(normal, -1.0)
        } else {
            normal
        })
    } else {
        let facing = scale(normal, front);
        if dot(facing, contact) < 0.0 {
            None
        } else {
            Some(facing)
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_edges_adjust(
    vertices: &[Vector; 3],
    info: &Info,
    settings: &Settings,
    transform: &Transform,
    normal: &mut Vector,
    point: &mut Vector,
    world_a: *const Vector,
    distance: f32,
    world_b: *mut Vector,
) {
    let basis = rows(&transform.basis);
    let inverse = transpose(basis);
    let local = apply(inverse, normal.xyz);
    if let Some(v) = adjust_normal(vertices.map(|v| v.xyz), info, point.xyz, local, settings) {
        *normal = Vector::new(apply(basis, v));
        let projected = sub(unsafe { (*world_a).xyz }, scale(normal.xyz, distance));
        unsafe { world_b.write(Vector::new(projected)) };
        *point = Vector::new(apply(inverse, sub(projected, transform.origin.xyz)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const O: V = [0.0, 0.0, 0.0];
    const X: V = [1.0, 0.0, 0.0];
    const Y: V = [0.0, 1.0, 0.0];
    const Z: V = [0.0, 0.0, 1.0];
    const XY: Triangle = [O, X, Y];

    #[test]
    fn closing_edge_keeps_winding_and_convex_bit() {
        let down = [0.0, 0.0, -1.0];
        let convex = connected(XY, [O, Y, down], 1e-8, 1e-4).unwrap();
        let flipped = connected(XY, [Y, O, down], 1e-8, 1e-4).unwrap();
        assert_eq!(convex, flipped);
        assert_eq!(convex.slot, 2);
        assert_eq!(convex.flags, 4);
        assert_eq!(convex.angle, -std::f32::consts::FRAC_PI_2);
        let concave = connected(XY, [O, Z, Y], 1e-8, 1e-4).unwrap();
        assert_eq!(concave.angle, -convex.angle);
        assert_eq!(concave.flags, 0);
    }

    #[test]
    fn shared_coplanar_edge_retains_negative_zero() {
        let edge = connected(XY, [X, O, [0.0, -1.0, 0.0]], 1e-8, 1e-4).unwrap();
        assert_eq!(edge.slot, 0);
        assert_eq!(edge.flags, 0);
        assert_eq!(edge.angle.to_bits(), (-0.0f32).to_bits());
        let overlapping = connected(XY, [O, X, [1.0, 1.0, 0.0]], 1e-8, 1e-4).unwrap();
        assert_eq!(overlapping.flags, 8);
    }

    #[test]
    fn duplicates_single_points_and_degenerate_faces_are_ignored() {
        for triangle in [
            [Y, X, O],
            [O, X, O],
            [O, Z, [2.0, 1.0, 1.0]],
            [X, O, [0.5, 1e-6, 0.0]],
        ] {
            assert_eq!(connected(XY, triangle, 1e-8, 1e-4), None);
        }
    }

    #[test]
    fn mesh_decodes_strided_records_and_scales_before_narrowing() {
        let verts = [
            [0.0f64, 1.0, 2.0, 30.0],
            [3.0, 4.0, 5.0, 40.0],
            [6.0, 7.0, 8.000_000_32, 50.0],
        ];
        let indices = [[3u16, 0, 1, 999], [2, 0, 1, 999]];
        let mesh = MeshPart {
            vertices: verts.as_ptr().cast(),
            indices: indices.as_ptr().cast(),
            vertex_count: 3,
            face_count: 2,
            vertex_stride: 32,
            index_stride: 8,
            index_bytes: 2,
            scalar_bytes: 8,
        };
        let scaling = [0.5, -2.0, 3.0];
        assert!(unsafe { mesh.triangle(0, scaling) }.is_none());
        let tri = unsafe { mesh.triangle(1, scaling) }.unwrap();
        let query = Query::new(tri, 3, 1);
        let z = 24.0f32.next_up();
        assert_eq!(query.vertices[0].xyz, [3.0, -14.0, z]);
        assert_eq!(query.minimum.xyz, [0.0, -14.0, 6.0]);
        assert_eq!(query.maximum.xyz, [3.0, -2.0, z]);
        assert_eq!(lich_edge_key(query.part, query.face), 0x00600001);
        let bytes = [2u8, 0, 1];
        let packed = MeshPart {
            indices: bytes.as_ptr(),
            index_bytes: 1,
            index_stride: 3,
            face_count: 1,
            ..mesh
        };
        let tri = unsafe { packed.triangle(0, scaling) }.unwrap();
        assert_eq!(tri.map(|v| v.xyz), query.vertices.map(|v| v.xyz));
    }

    #[test]
    fn nearest_edge_is_strict_at_distance_and_angle_limits() {
        let info = Info {
            flags: 0,
            angles: [-0.0, 2.0 * PI, 2.0 * PI],
        };
        let mut settings = Settings {
            convex_epsilon: 0.0,
            distance: 0.125,
            max_angle: 2.0 * PI,
            flags: 0,
        };
        assert_eq!(nearest_edge(XY, &info, [0.5, 0.125, 0.0], &settings), None);
        assert_eq!(nearest_edge(XY, &info, [0.5, 0.5, 0.0], &settings), None);
        let position = [0.5, 0.0625, 0.0];
        let back = [0.0, 0.0, -1.0];
        assert_eq!(adjust_normal(XY, &info, position, back, &settings), None);
        settings.flags = CONCAVE_TWO_SIDED;
        assert_eq!(
            adjust_normal(XY, &info, position, back, &settings),
            Some(back)
        );
    }

    #[test]
    fn projection_and_normal_helpers_allow_aliased_outputs() {
        let start = Vector::new(O);
        let end = Vector::new(X);
        let mut p = Vector::new([2.0, 0.5, -1.0]);
        unsafe { lich_edge_nearest(&raw const p, &start, &end, &raw mut p) };
        assert_eq!(p.xyz, X);
        unsafe { lich_edge_nearest(&raw const p, &start, &start, &raw mut p) };
        assert_eq!(p.xyz, O);
        p = Vector::new(Z);
        let did_clamp = unsafe { lich_edge_clamp(&X, &Y, &raw const p.xyz, 0.0, &raw mut p) };
        assert_eq!(did_clamp, 1);
        assert!(dot(p.xyz, Y) > 0.99999);
    }
}
#[path = "edges_api.rs"]
pub(super) mod api;
