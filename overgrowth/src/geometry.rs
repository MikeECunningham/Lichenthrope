/*
Copyright (c) 2003-2006 Gino van den Bergen / Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

/*
Stan Melax Convex Hull Computation
Copyright (c) 2003-2006 Stan Melax http://www.melax.com/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Altered version of Bullet 2.89 btGeometryUtil.cpp and btConvexHull.cpp.
//! Includes vertex compaction by John Ratcliff.
//! Plane conversion preserves the order of the input triples, both signs
//! of coplanar faces and the duplicate vertices emitted by intersecting planes.

use super::collision::{cross, dot, sub};
use super::dynamics::{V, Vector, add, scale};
use super::scalar;
use std::{ffi::c_void, slice};

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Plane {
    normal: V,
    offset: f32,
}

impl Plane {
    fn outside(self, point: V, margin: f32) -> bool {
        dot(self.normal, point) + self.offset - margin > 0.0
    }
}

fn inside(planes: &[Plane], point: V, margin: f32) -> bool {
    !planes.iter().any(|plane| plane.outside(point, margin))
}

fn behind(plane: Plane, vertices: &[Vector], margin: f32) -> bool {
    !vertices.iter().any(|v| plane.outside(v.xyz, margin))
}

fn distinct(normal: V, existing: &[Vector]) -> bool {
    !existing.iter().any(|v| dot(normal, v.xyz) > 0.999)
}

fn triples<T: Copy>(input: &[T], mut visit: impl FnMut(T, T, T)) {
    for (i, &a) in input.iter().enumerate() {
        for j in i + 1..input.len() {
            for &c in &input[j + 1..] {
                visit(a, input[j], c);
            }
        }
    }
}

fn supporting_planes(vertices: &[Vector], existing: &[Vector]) -> Vec<Plane> {
    let mut out = Vec::<Plane>::new();
    triples(vertices, |a, b, c| {
        let raw = cross(sub(b.xyz, a.xyz), sub(c.xyz, a.xyz));
        let length2 = dot(raw, raw);
        if length2 > 0.0001 {
            let inv = 1.0 / length2.sqrt();
            for sign in [1.0, -1.0] {
                let normal = scale(scale(raw, sign), inv);
                if distinct(normal, existing) && !out.iter().any(|p| dot(normal, p.normal) > 0.999)
                {
                    let plane = Plane {
                        normal,
                        offset: -dot(normal, a.xyz),
                    };
                    if behind(plane, vertices, 0.01) {
                        out.push(plane);
                    }
                }
            }
        }
    });
    out
}

fn intersections(planes: &[Plane]) -> Vec<Plane> {
    let mut out = Vec::new();
    triples(planes, |a, b, c| {
        let bc = cross(b.normal, c.normal);
        let ca = cross(c.normal, a.normal);
        let ab = cross(a.normal, b.normal);
        if dot(bc, bc) > 0.0001 && dot(ca, ca) > 0.0001 && dot(ab, ab) > 0.0001 {
            let det = dot(a.normal, bc);
            if det.abs() > 0.000001 {
                let sum = add(
                    add(scale(bc, a.offset), scale(ca, b.offset)),
                    scale(ab, c.offset),
                );
                let p = scale(sum, -1.0 / det);
                if inside(planes, p, 0.01) {
                    out.push(Plane {
                        normal: p,
                        offset: 0.0,
                    });
                }
            }
        }
    });
    out
}

/// btPolyhedralConvexShape's optional outward shift. Displace supporting
/// planes before reconstructing the corners, preserving duplicate intersections.
pub(super) fn offset_vertices(vertices: &[Vector], margin: f32) -> Vec<V> {
    let mut planes = supporting_planes(vertices, &[]);
    for plane in &mut planes {
        plane.offset -= margin;
    }
    intersections(&planes)
        .into_iter()
        .map(|p| p.normal)
        .collect()
}

// Bullet passes null for empty aligned arrays, otherwise count initialized
// elements. Ordinary points have an unused fourth lane, equations use all four.
unsafe fn array<'a, T>(data: *const T, count: i32) -> &'a [T] {
    if count <= 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(data, count as usize) }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_geometry_inside(
    planes: *const Plane,
    count: i32,
    point: &V,
    margin: f32,
) -> i32 {
    i32::from(inside(unsafe { array(planes, count) }, *point, margin))
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_geometry_behind(
    plane: &Plane,
    vertices: *const Vector,
    count: i32,
    margin: f32,
) -> i32 {
    i32::from(behind(*plane, unsafe { array(vertices, count) }, margin))
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_geometry_distinct(
    normal: &V,
    existing: *const Vector,
    count: i32,
) -> i32 {
    i32::from(distinct(*normal, unsafe { array(existing, count) }))
}

type Append = extern "C" fn(*mut c_void, *const Plane, usize);

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_geometry_planes(
    points: *const Vector,
    count: i32,
    existing: *const Vector,
    prior: i32,
    ctx: *mut c_void,
    append: Append,
) {
    let planes = unsafe { supporting_planes(array(points, count), array(existing, prior)) };
    append(ctx, planes.as_ptr(), planes.len());
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_geometry_vertices(
    planes: *const Plane,
    count: i32,
    ctx: *mut c_void,
    append: Append,
) {
    let vertices = intersections(unsafe { array(planes, count) });
    append(ctx, vertices.as_ptr(), vertices.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coplanar_faces_keep_both_signs_but_skip_existing_normal() {
        let vertices = [[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]].map(Vector::new);
        let planes = supporting_planes(&vertices, &[]);
        assert_eq!(planes.len(), 2);
        assert_eq!(planes[0].normal, [0., 0., 1.]);
        assert_eq!(planes[0].offset.to_bits(), (-0.0f32).to_bits());
        assert_eq!(planes[1].normal, [0., 0., -1.]);
        assert_eq!(
            supporting_planes(&vertices, &[Vector::new(planes[0].normal)]),
            planes[1..]
        );
    }

    #[test]
    fn three_planes_define_one_corner_and_duplicate_planes_repeat_it() {
        let [x, y, z] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(|normal| Plane {
            normal,
            offset: -2.,
        });
        let result = intersections(&[x, y, z, y]);
        assert_eq!(result.len(), 2);
        assert!(result.iter().all(|p| p.normal == [2.; 3] && p.offset == 0.));
        assert!(inside(&[x, y, z], [2.125, 0., 0.], 0.125));
        assert!(!inside(&[x, y, z], [2.126, 0., 0.], 0.125));
    }
}

// HullLibrary::CleanupVertices. Preserve the original axis scale so the
// deduplication epsilon operates on normalized coordinates.
const EPS: f32 = 1e-6;
fn bounds(points: &[V]) -> (V, V) {
    let mut min = [f32::MAX; 3];
    let mut max = [-f32::MAX; 3];
    for v in points {
        for i in 0..3 {
            if v[i] < min[i] {
                min[i] = v[i];
            }
            if v[i] > max[i] {
                max[i] = v[i];
            }
        }
    }
    let size = sub(max, min);
    (size, add(scale(size, 0.5), min))
}

fn fallback_box(center: V, mut size: V, pruned: bool) -> Vec<V> {
    let mut length = f32::MAX;
    for d in size {
        if (d > EPS || (pruned && d == EPS)) && d < length {
            length = d;
        }
    }
    if length == f32::MAX {
        size = [0.01; 3];
    } else {
        for d in &mut size {
            if *d < EPS {
                *d = length * 0.05;
            }
        }
    }
    let [x, y, z] = sub(center, size);
    let [u, v, w] = add(center, size);
    vec![
        [x, y, z],
        [u, y, z],
        [u, v, z],
        [x, v, z],
        [x, y, w],
        [u, y, w],
        [u, v, w],
        [x, v, w],
    ]
}

fn length(v: V) -> f32 {
    dot(v, v).sqrt()
}
fn unit(v: V) -> V {
    scale(v, 1.0 / length(v))
}
fn multiply(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] * b[i])
}

fn cleanup(points: &[V], epsilon: f32) -> (Vec<V>, Vec<i32>) {
    let (size, center) = bounds(points);
    if points.len() < 3 || size.iter().any(|&d| d < EPS) {
        return (fallback_box(center, size, false), Vec::new());
    }
    let inv = size.map(|x| 1.0 / x);
    let center = multiply(center, inv);
    let mut clean = Vec::<V>::with_capacity(points.len());
    let mut mapping = Vec::with_capacity(points.len());
    for &raw in points {
        let p = multiply(raw, inv);
        let index = clean
            .iter()
            .position(|&v| sub(v, p).iter().all(|x| x.abs() < epsilon));
        if let Some(i) = index {
            let d1 = sub(p, center);
            let d2 = sub(clean[i], center);
            if dot(d1, d1) > dot(d2, d2) {
                clean[i] = p;
            }
            mapping.push(i as i32);
        } else {
            mapping.push(clean.len() as i32);
            clean.push(p);
        }
    }
    let (extent, center) = bounds(&clean);
    if clean.len() < 3 || extent.iter().any(|&d| d < EPS) {
        clean = fallback_box(center, extent, true);
    }
    for v in &mut clean {
        *v = multiply(*v, size);
    }
    (clean, mapping)
}

fn longer(a: V, b: V) -> V {
    if length(a) > length(b) {
        unit(a)
    } else {
        unit(b)
    }
}

struct Support<'a> {
    points: &'a [V],
    // 0 rejected, 1 unknown, 3 confirmed by two adjacent samples.
    allow: Vec<u8>,
}

impl Support<'_> {
    fn best(&self, dir: V) -> Option<usize> {
        let mut m = None;
        let mut score = 0.0;
        for (i, &v) in self.points.iter().enumerate() {
            if self.allow[i] != 0 {
                let d = dot(v, dir);
                if m.is_none() || d > score {
                    m = Some(i);
                    score = d;
                }
            }
        }
        m
    }

    fn extreme(&mut self, dir: V) -> Option<usize> {
        loop {
            let m = self.best(dir)?;
            if self.allow[m] == 3 {
                return Some(m);
            }
            let u = longer(cross(dir, [0., 0., 1.]), cross(dir, [0., 1., 0.]));
            let v = cross(u, dir);
            let sample = |degrees: i32| {
                let angle = (std::f32::consts::TAU / 360.0) * (degrees as f32);
                let d = add(scale(u, scalar::sin(angle)), scale(v, scalar::cos(angle)));
                self.best(add(dir, scale(d, 0.025)))
            };
            let mut last = None;
            for angle in (0..=360).step_by(45) {
                let current = sample(angle)?;
                if last == Some(m) && current == m {
                    self.allow[m] = 3;
                    return Some(m);
                }
                if let Some(mut previous) = last
                    && previous != current
                {
                    for fine in (angle - 40..=angle).step_by(5) {
                        let next = sample(fine)?;
                        if previous == m && next == m {
                            self.allow[m] = 3;
                            return Some(m);
                        }
                        previous = next;
                    }
                }
                last = Some(current);
            }
            self.allow[m] = 0;
        }
    }

    fn simplex(&mut self) -> Option<[usize; 4]> {
        let v = self.points;
        let dir = [0.01, 0.02, 1.0];
        let a = self.extreme(dir)?;
        let b = self.extreme(scale(dir, -1.0))?;
        let axis = sub(v[a], v[b]);
        if a == b || axis == [0.; 3] {
            return None;
        }
        let second = longer(cross([1., 0.02, 0.], axis), cross([-0.02, 1., 0.], axis));
        let mut c = self.extreme(second)?;
        if c == a || c == b {
            c = self.extreme(scale(second, -1.))?;
        }
        if c == a || c == b {
            return None;
        }
        let third = unit(cross(sub(v[c], v[a]), axis));
        let mut d = self.extreme(third)?;
        if [a, b, c].contains(&d) {
            d = self.extreme(scale(third, -1.))?;
        }
        if [a, b, c].contains(&d) {
            return None;
        }
        if dot(sub(v[d], v[a]), cross(sub(v[b], v[a]), sub(v[c], v[a]))) < 0. {
            std::mem::swap(&mut c, &mut d);
        }
        Some([a, b, c, d])
    }
}

#[derive(Copy, Clone)]
struct Face {
    vertices: [usize; 3],
    // Each neighbor is opposite the vertex at the corresponding index.
    neighbors: [usize; 3],
    farthest: Option<usize>,
    rise: f32,
}
impl Face {
    fn new(vertices: [usize; 3], neighbors: [usize; 3]) -> Self {
        Self {
            vertices,
            neighbors,
            farthest: None,
            rise: 0.,
        }
    }
    fn opposite(self, a: usize, b: usize) -> Option<usize> {
        (0..3).find(|&i| {
            let x = self.vertices[(i + 1) % 3];
            let y = self.vertices[(i + 2) % 3];
            (x == a && y == b) || (x == b && y == a)
        })
    }
    fn area_vector(self, points: &[V]) -> V {
        let [a, b, c] = self.vertices.map(|i| points[i]);
        cross(sub(b, a), sub(c, b))
    }
    fn normal(self, points: &[V]) -> V {
        let raw = self.area_vector(points);
        let m = length(raw);
        if m == 0. {
            [1., 0., 0.]
        } else {
            scale(raw, 1.0 / m)
        }
    }
    fn above(self, points: &[V], p: V, eps: f32) -> bool {
        dot(self.normal(points), sub(p, points[self.vertices[0]])) > eps
    }
    fn update(&mut self, support: &mut Support<'_>, extreme: &[bool]) -> Option<()> {
        let n = self.normal(support.points);
        let v = support.extreme(n)?;
        if !extreme[v] {
            self.farthest = Some(v);
            self.rise = dot(n, sub(support.points[v], support.points[self.vertices[0]]));
        }
        Some(())
    }
}

// Stable triangle indices preserve the order of HullLibrary's m_tris.
// Removing opposite faces leaves holes until final vertex compaction.
struct Faces(Vec<Option<Face>>);
impl Faces {
    fn face(&self, id: usize) -> Option<Face> {
        *self.0.get(id)?
    }
    fn connect(&mut self, id: usize, a: usize, b: usize, neighbor: usize) -> Option<()> {
        let face = self.0.get_mut(id)?.as_mut()?;
        let i = face.opposite(a, b)?;
        face.neighbors[i] = neighbor;
        Some(())
    }
    fn remove_opposites(&mut self, s: usize, t: usize) -> Option<()> {
        let left = self.face(s)?;
        let right = self.face(t)?;
        for i in 0..3 {
            let a = left.vertices[(i + 1) % 3];
            let b = left.vertices[(i + 2) % 3];
            let l = left.neighbors[i];
            let r = right.neighbors[right.opposite(a, b)?];
            self.connect(l, a, b, r)?;
            self.connect(r, a, b, l)?;
        }
        self.0[s] = None;
        self.0[t] = None;
        Some(())
    }
    fn extrude(&mut self, id: usize, v: usize) -> Option<()> {
        let original = self.face(id)?;
        let start = self.0.len();
        for i in 0..3 {
            let j = (i + 1) % 3;
            let k = (i + 2) % 3;
            let a = original.vertices[j];
            let b = original.vertices[k];
            let neighbor = original.neighbors[i];
            self.0
                .push(Some(Face::new([v, a, b], [neighbor, start + j, start + k])));
            self.connect(neighbor, a, b, start + i)?;
        }
        for i in start..start + 3 {
            let neighbor = self.face(i)?.neighbors[0];
            if self.face(neighbor)?.vertices.contains(&v) {
                self.remove_opposites(i, neighbor)?;
            }
        }
        self.0[id] = None;
        Some(())
    }
    fn next(&self, epsilon: f32) -> Option<usize> {
        let mut best = None::<&Face>;
        for face in self.0.iter().flatten() {
            if best.is_none_or(|b| b.rise < face.rise) {
                best = Some(face);
            }
        }
        best.filter(|f| f.rise > epsilon)?.farthest
    }
    fn expand(&mut self, v: usize, points: &[V], center: V, epsilon: f32) -> Option<()> {
        for i in (0..self.0.len()).rev() {
            if let Some(face) = self.0[i]
                && face.above(points, points[v], 0.01 * epsilon)
            {
                self.extrude(i, v)?;
            }
        }
        // A new face can be inverted or very thin. Extrude its older
        // neighbor and restart from the newest face, as in calchullgen.
        let mut j = self.0.len();
        while j > 0 {
            j -= 1;
            let Some(face) = self.0[j] else { continue };
            if !face.vertices.contains(&v) {
                break;
            }
            if face.above(points, center, 0.01 * epsilon)
                || length(face.area_vector(points)) < epsilon * epsilon * 0.1
            {
                let neighbor = face.neighbors[0];
                if neighbor >= j || self.face(neighbor)?.vertices.contains(&v) {
                    return None;
                }
                self.extrude(neighbor, v)?;
                j = self.0.len();
            }
        }
        Some(())
    }
}

fn triangles(points: &[V], limit: u32) -> Option<Faces> {
    if points.len() < 4 {
        return None;
    }
    let epsilon = length(bounds(points).0) * 0.001;
    let mut support = Support {
        points,
        allow: vec![1; points.len()],
    };
    let [a, b, c, d] = support.simplex()?;
    let center = scale(
        add(add(add(points[a], points[b]), points[c]), points[d]),
        0.25,
    );
    let mut faces = Faces(vec![
        Some(Face::new([c, d, b], [2, 3, 1])),
        Some(Face::new([d, c, a], [3, 2, 0])),
        Some(Face::new([a, b, d], [0, 1, 3])),
        Some(Face::new([b, a, c], [1, 0, 2])),
    ]);
    let mut extreme = vec![false; points.len()];
    for t in faces.0.iter_mut().flatten() {
        t.update(&mut support, &extreme)?;
    }
    for i in [a, b, c, d] {
        extreme[i] = true;
    }
    let budget = if limit == 0 {
        1_000_000_000
    } else {
        limit as i32
    };
    for _ in 4..budget {
        let Some(v) = faces.next(epsilon) else { break };
        // Bullet asserts this before extrusion. With duplicate pruning
        // disabled, roundoff on a sliver can select its own vertex. The
        // resulting zero-length edges have no valid opposite neighbor.
        if extreme[v] {
            return None;
        }
        extreme[v] = true;
        faces.expand(v, points, center, epsilon)?;
        for t in faces.0.iter_mut().rev().flatten() {
            if t.farthest.is_some() {
                break;
            }
            t.update(&mut support, &extreme)?;
        }
    }
    Some(faces)
}

struct Hull {
    vertices: Vec<V>,
    indices: Vec<u32>,
    face_count: u32,
}

fn compact(faces: Faces, points: &[V], mapping: &mut [i32], flags: u32) -> Hull {
    let mut used = vec![None; points.len()];
    let mut hull = Hull {
        vertices: Vec::new(),
        indices: Vec::new(),
        face_count: 0,
    };
    for t in faces.0.into_iter().flatten() {
        // BringOutYourDead remaps in original traversal order. Reversing
        // the winding affects only the final index stream.
        let mut triangle = t.vertices.map(|i| {
            *used[i].get_or_insert_with(|| {
                let new_index = hull.vertices.len() as u32;
                hull.vertices.push(points[i]);
                new_index
            })
        });
        if flags & 1 == 0 {
            hull.indices.push(3);
        }
        if flags & 2 != 0 {
            triangle.reverse();
        }
        hull.indices.extend(triangle);
        hull.face_count += 1;
    }
    for index in mapping {
        if let Some(Some(new)) = used.get(*index as usize) {
            *index = *new as i32;
        }
    }
    hull
}

pub(super) fn triangle_surface(input: &[V]) -> Option<(Vec<V>, Vec<u32>)> {
    let (points, mut mapping) = cleanup(input, 0.001);
    let hull = compact(triangles(&points, 4096)?, &points, &mut mapping, 1);
    Some((hull.vertices, hull.indices))
}

type WriteHull =
    extern "C" fn(*mut c_void, *const i32, usize, *const V, usize, *const u32, usize, u32, i32);

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_geometry_hull(
    vertices: *const u8,
    count: u32,
    stride: u32,
    epsilon: f32,
    limit: u32,
    flags: u32,
    ctx: *mut c_void,
    write: WriteHull,
) -> i32 {
    if count == 0 || vertices.is_null() {
        return 0;
    }
    // HullDesc allows tightly packed xyz as well as padded btVector3 and
    // arbitrary larger strides. The caller guarantees the strided records.
    let input: Vec<_> = (0..count as usize)
        .map(|i| unsafe {
            vertices
                .add(i * stride as usize)
                .cast::<V>()
                .read_unaligned()
        })
        .collect();
    let (points, mut mapping) = cleanup(&input, epsilon);
    let Some(faces) = triangles(&points, limit) else {
        write(
            ctx,
            mapping.as_ptr(),
            mapping.len(),
            std::ptr::null(),
            0,
            std::ptr::null(),
            0,
            0,
            0,
        );
        return 0;
    };
    let hull = compact(faces, &points, &mut mapping, flags);
    write(
        ctx,
        mapping.as_ptr(),
        mapping.len(),
        hull.vertices.as_ptr(),
        hull.vertices.len(),
        hull.indices.as_ptr(),
        hull.indices.len(),
        hull.face_count,
        i32::from(flags & 1 == 0),
    );
    1
}

#[cfg(test)]
mod hull_tests {
    use super::*;

    const CUBE: [V; 10] = [
        [-1., -1., -1.],
        [1., -1., -1.],
        [1., 1., -1.],
        [-1., 1., -1.],
        [-1., -1., 1.],
        [1., -1., 1.],
        [1., 1., 1.],
        [-1., 1., 1.],
        [0., 0., 0.],
        [1., 1., 1.],
    ];

    #[test]
    fn cube_matches_bullet_triangle_order_and_mapping() {
        let (points, mut mapping) = cleanup(&CUBE, 0.001);
        let hull = compact(triangles(&points, 4096).unwrap(), &points, &mut mapping, 1);
        assert_eq!(mapping, [2, 1, 0, 5, 4, 6, 3, 7, 8, 3]);
        assert_eq!(hull.vertices, [2, 1, 0, 6, 4, 3, 5, 7].map(|i| CUBE[i]));
        assert_eq!(hull.face_count, 12);
        assert_eq!(
            hull.indices,
            [
                0, 1, 2, 1, 0, 3, 4, 2, 1, 5, 2, 4, 5, 3, 0, 5, 0, 2, 6, 1, 3, 6, 3, 4, 6, 4, 1, 7,
                4, 3, 7, 3, 5, 7, 5, 4
            ]
        );
    }

    #[test]
    fn reverse_polygon_output_keeps_vertex_order_and_respects_limit() {
        let (points, mut mapping) = cleanup(&CUBE, 0.001);
        let mut reversed = mapping.clone();
        let a = compact(triangles(&points, 5).unwrap(), &points, &mut mapping, 1);
        let b = compact(triangles(&points, 5).unwrap(), &points, &mut reversed, 2);
        assert_eq!(a.vertices.len(), 5);
        assert_eq!(a.vertices, b.vertices);
        assert_eq!(mapping, reversed);
        for (triangle, polygon) in a
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .zip(b.indices.as_chunks::<4>().0)
        {
            assert_eq!(*polygon, [3, triangle[2], triangle[1], triangle[0]]);
        }
    }

    #[test]
    fn flat_cloud_substitutes_box_using_shortest_nonzero_extent() {
        let (points, mapping) = cleanup(&[[1., 2., 3.], [5., 2., 3.], [1., 4., 3.]], 0.001);
        assert!(mapping.is_empty());
        assert_eq!(points.len(), 8);
        assert_eq!(points[0], [-1., 1., 2.9]);
        assert_eq!(points[6], [7., 5., 3.1]);
        assert_eq!(
            triangles(&points, 0).unwrap().0.iter().flatten().count(),
            12
        );
    }

    #[test]
    fn nearly_coincident_pairs_without_pruning_cannot_extrude_their_own_vertex() {
        let points = [
            [-1.252598, 1.04522, -0.950132],
            [-1.2526048, 1.0452272, -0.9501344],
            [-1.870963, -0.438997, -0.083087],
            [-1.8709545, -0.4390003, -0.08307746],
        ];
        assert!(triangles(&points, 10).is_none());
    }
}

#[cfg(not(feature = "game"))]
#[path = "hull_api.rs"]
mod api;
