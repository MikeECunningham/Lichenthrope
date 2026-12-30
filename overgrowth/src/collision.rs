// Port of Overgrowth Source/Internal/collisiondetection.cpp by David Rosen.
// Copyright 2022 Wolfire Games LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Overgrowth's segment, triangle and box queries. The C++ adapters pass
//! pointers to three consecutive floats (`vec3::entries` or `float[3]`) and
//! separate initialized storage for outputs. No C++ object layout is assumed.
//! Return flags as int to keep the full register defined across this ABI.
//! Keep the original operation order: rounding changes hits on shared edges.

use std::array::from_fn;

type V = [f32; 3];
type Triangle = [V; 3];
const EDGES: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 0)];

#[inline]
pub fn sub(a: V, b: V) -> V {
    from_fn(|i| a[i] - b[i])
}

#[inline]
pub fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
pub fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length_squared(v: V) -> f32 {
    dot(v, v)
}

#[inline]
pub fn normalize(v: V) -> V {
    let sq = length_squared(v);
    if sq == 0.0 {
        [0.0; 3]
    } else {
        let len = sq.sqrt();
        v.map(|x| x / len)
    }
}

fn along(origin: V, delta: V, scale: f32) -> V {
    from_fn(|i| origin[i] + scale * delta[i])
}

// Preserve the C++ comparisons for unordered projections, including 0 / 0.
#[allow(clippy::manual_range_contains)]
fn outside_segment(t: f32) -> bool {
    t < 0.0 || t > 1.0
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_distance_point_line(
    point: &V,
    start: &V,
    end: &V,
    distance: &mut f32,
    closest: &mut V,
) -> i32 {
    let dir = sub(*end, *start);
    let offset = sub(*point, *start);
    let length = length_squared(dir).sqrt();
    let t = dot(offset, dir) / (length * length);
    let inside = !outside_segment(t);
    *closest = if inside {
        along(*start, dir, t)
    } else if length_squared(offset) < length_squared(sub(*point, *end)) {
        *start
    } else {
        *end
    };
    *distance = length_squared(sub(*point, *closest)).sqrt();
    i32::from(inside)
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_sphere_line(
    start: &V,
    end: &V,
    center: &V,
    radius: f32,
    intersection: Option<&mut V>,
) -> i32 {
    for i in 0..3 {
        let high = center[i] + radius;
        let low = center[i] - radius;
        if (start[i] > high && end[i] > high) || (start[i] < low && end[i] < low) {
            return 0;
        }
    }
    let dir = sub(*end, *start);
    let a = length_squared(dir);
    let b = 2.0 * dot(dir, sub(*start, *center));
    let c =
        length_squared(*center) + start[0] * start[0] + start[1] * start[1] + start[2] * start[2]
            - 2.0 * dot(*center, *start)
            - radius * radius;
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0.0 {
        return 0;
    }
    if let Some(out) = intersection {
        // The broad phase tests the segment bounds, then returns the first
        // root on the infinite line even when the segment starts inside.
        *out = along(*start, dir, (-b - discriminant.sqrt()) / (2.0 * a));
    }
    1
}

fn barycentric(point: V, normal: V, [p, q, r]: Triangle) -> V {
    let [x, y, z] = normal.map(f32::abs);
    let mut largest = if x > y { x } else { y };
    if largest < z {
        largest = z;
    }
    // The last matching axis wins a tie in the original projection.
    let (i, j) = if largest == z {
        (0, 1)
    } else if largest == y {
        (0, 2)
    } else if largest == x {
        (1, 2)
    } else {
        (0, 0)
    };
    let (u0, v0) = (point[i] - p[i], point[j] - p[j]);
    let (u1, v1) = (q[i] - p[i], q[j] - p[j]);
    let (u2, v2) = (r[i] - p[i], r[j] - p[j]);
    let (a, b) = if u1.abs() < 1.0e-5 {
        let b = u0 / u2;
        ((v0 - b * v2) / v1, b)
    } else {
        let b = (v0 * u1 - u0 * v1) / (v2 * u1 - u2 * v1);
        ((u0 - b * u2) / u1, b)
    };
    [1.0 - a - b, a, b]
}

fn in_triangle(point: V, normal: V, tri: Triangle) -> bool {
    let [_, a, b] = barycentric(point, normal, tri);
    (0.0..=1.0).contains(&b) && a >= 0.0 && a + b <= 1.0
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_barycentric(point: &V, normal: &V, a: &V, b: &V, c: &V, out: &mut V) {
    *out = barycentric(*point, *normal, [*a, *b, *c]);
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_in_triangle(point: &V, normal: &V, a: &V, b: &V, c: &V) -> i32 {
    i32::from(in_triangle(*point, *normal, [*a, *b, *c]))
}

/// -1 leaves the output untouched. A plane crossing writes its position
/// even if the point misses the facet (0). A triangle hit returns 1.
#[unsafe(no_mangle)]
pub extern "C" fn lich_line_facet(
    start: &V,
    end: &V,
    a: &V,
    b: &V,
    c: &V,
    normal: Option<&V>,
    cull_back: bool,
    intersection: &mut V,
) -> i32 {
    let n = normal
        .copied()
        .unwrap_or_else(|| normalize(cross(sub(*b, *a), sub(*c, *a))));
    let dir = sub(*end, *start);
    let denom = dot(n, dir);
    if (cull_back && denom > 0.0) || denom.abs() < 1.0e-7 {
        return -1;
    }
    let d = -n[0] * a[0] - n[1] * a[1] - n[2] * a[2];
    let t = -(d + n[0] * start[0] + n[1] * start[1] + n[2] * start[2]) / denom;
    if outside_segment(t) {
        return -1;
    }
    *intersection = along(*start, dir, t);
    i32::from(in_triangle(*intersection, n, [*a, *b, *c]))
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_line_box(start: &V, end: &V, low: &V, high: &V, time: &mut f32) -> i32 {
    let (mut first, mut last) = (0.0, 1.0);
    for i in 0..3 {
        let (s, e, min, max) = (start[i], end[i], low[i], high[i]);
        let delta = e - s;
        let (enter, leave) = if s < e {
            if s > max || e < min {
                return 0;
            }
            (
                if s < min { (min - s) / delta } else { 0.0 },
                if e > max { (max - s) / delta } else { 1.0 },
            )
        } else {
            if e > max || s < min {
                return 0;
            }
            (
                if s > max { (max - s) / delta } else { 0.0 },
                if e < min { (min - s) / delta } else { 1.0 },
            )
        };
        if enter > first {
            first = enter;
        }
        if leave < last {
            last = leave;
        }
        if last < first {
            return 0;
        }
    }
    *time = first;
    1
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_plane_box(normal: &V, d: f32, half: &V) -> i32 {
    let far: V = from_fn(|i| if normal[i] > 0.0 { half[i] } else { -half[i] });
    if dot(*normal, far.map(|v| -v)) + d > 0.0 {
        return 0;
    }
    i32::from(dot(*normal, far) + d >= 0.0)
}

fn separated(a: f32, b: f32, radius: f32) -> bool {
    let (low, high) = if a < b { (a, b) } else { (b, a) };
    low > radius || high < -radius
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_tri_box(low: &V, high: &V, a: &V, b: &V, c: &V) -> i32 {
    let center = from_fn(|i| (low[i] + high[i]) / 2.0);
    let h = sub(*high, *low).map(|x| x / 2.0);
    let [p, q, r] = [*a, *b, *c].map(|v| sub(v, center));
    let edges = [sub(q, p), sub(r, q), sub(p, r)];

    // Nine separating axes from triangle edges crossed with box axes.
    // Keep the original pair of projected vertices for each edge.
    for (i, [x, y, z]) in edges.into_iter().enumerate() {
        let s = if i == 2 { q } else { r };
        let t = if i == 1 { p } else { r };
        let project_x = |v: V| z * v[1] - y * v[2];
        let project_y = |v: V| -z * v[0] + x * v[2];
        let project_z = |v: V| y * v[0] - x * v[1];
        if separated(project_x(p), project_x(s), z.abs() * h[1] + y.abs() * h[2])
            || separated(project_y(p), project_y(s), z.abs() * h[0] + x.abs() * h[2])
            || separated(project_z(t), project_z(q), y.abs() * h[0] + x.abs() * h[1])
        {
            return 0;
        }
    }

    // Box axes followed by the triangle plane.
    for i in 0..3 {
        let (mut min, mut max) = (p[i], p[i]);
        for x in [q[i], r[i]] {
            if x < min {
                min = x;
            }
            if x > max {
                max = x;
            }
        }
        if min > h[i] || max < -h[i] {
            return 0;
        }
    }
    let n = cross(edges[0], edges[1]);
    lich_plane_box(&n, -dot(n, p), &h)
}

// Tomas Möller, "A Fast Triangle-Triangle Intersection Test", Journal of
// Graphics Tools 2(2), 1997, including the 2001 intersection line extension.
// The projected edge test follows Franklin Antonio, Graphics Gems III.
fn coplanar(normal: V, v: Triangle, u: Triangle) -> bool {
    let [x, y, z] = normal.map(f32::abs);
    let (i, j) = if x > y {
        if x > z { (1, 2) } else { (0, 1) }
    } else if z > y {
        (0, 1)
    } else {
        (0, 2)
    };
    for (s, t) in EDGES {
        let a = sub(v[t], v[s]);
        for (p, q) in EDGES {
            let b = sub(u[p], u[q]);
            let c = sub(v[s], u[p]);
            let f = a[j] * b[i] - a[i] * b[j];
            let d = b[j] * c[i] - b[i] * c[j];
            let e = a[i] * c[j] - a[j] * c[i];
            if (f > 0.0 && d >= 0.0 && d <= f && e >= 0.0 && e <= f)
                || (f < 0.0 && d <= 0.0 && d >= f && e <= 0.0 && e >= f)
            {
                return true;
            }
        }
    }

    let contains = |tri: Triangle, point: V| {
        let [d0, d1, d2] = EDGES.map(|(p, q)| {
            let a = tri[q][j] - tri[p][j];
            let b = -(tri[q][i] - tri[p][i]);
            let c = -a * tri[p][i] - b * tri[p][j];
            a * point[i] + b * point[j] + c
        });
        d0 * d1 > 0.0 && d0 * d2 > 0.0
    };
    contains(u, v[0]) || contains(v, u[0])
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_coplanar_triangles(n: &V, a: &V, b: &V, c: &V, d: &V, e: &V, f: &V) -> i32 {
    i32::from(coplanar(*n, [*a, *b, *c], [*d, *e, *f]))
}

// Reject a triangle entirely on one side of the other triangle's plane.
fn plane_distances([a, b, c]: Triangle, tri: Triangle) -> Option<(V, [f32; 3])> {
    let normal = cross(sub(b, a), sub(c, a));
    let offset = -dot(normal, a);
    let distances = tri.map(|point| {
        let d = dot(normal, point) + offset;
        // EPSILON in the original is an unsuffixed double literal.
        if f64::from(d.abs()) < 0.000001 {
            0.0
        } else {
            d
        }
    });
    let [x, y, z] = distances;
    if x * y > 0.0 && x * z > 0.0 {
        return None;
    }
    Some((normal, distances))
}

/// Two intersections of triangle edges with the other triangle's plane.
/// Store the factors separately for the divided and division-free variants.
struct Cut {
    origin: V,
    edges: [V; 2],
    distance: f32,
    denominators: [f32; 2],
}

impl Cut {
    fn new(tri: Triangle, distances: [f32; 3]) -> Option<Self> {
        let [x, y, z] = distances;
        let (i, j, k) = if x * y > 0.0 {
            (2, 0, 1)
        } else if x * z > 0.0 {
            (1, 0, 2)
        } else if y * z > 0.0 || x != 0.0 {
            (0, 1, 2)
        } else if y != 0.0 {
            (1, 0, 2)
        } else if z != 0.0 {
            (2, 0, 1)
        } else {
            return None;
        };
        Some(Self {
            origin: tri[i],
            edges: [j, k].map(|other| sub(tri[other], tri[i])),
            distance: distances[i],
            denominators: [j, k].map(|other| distances[i] - distances[other]),
        })
    }

    fn projected(&self, axis: usize) -> [f32; 2] {
        from_fn(|i| self.origin[axis] + self.edges[i][axis] * self.distance / self.denominators[i])
    }

    fn endpoints(&self, axis: usize) -> [V; 2] {
        let mut pts = from_fn(|i| {
            along(
                self.origin,
                self.edges[i],
                self.distance / self.denominators[i],
            )
        });
        if pts[0][axis] > pts[1][axis] {
            pts.swap(0, 1);
        }
        pts
    }
}

struct PlanePair {
    normal: V,
    axis: usize,
    left: Option<Cut>,
    right: Option<Cut>,
}

fn intersect_planes(v: Triangle, u: Triangle) -> Option<PlanePair> {
    let (n1, du) = plane_distances(v, u)?;
    let (n2, dv) = plane_distances(u, v)?;
    let direction = cross(n1, n2).map(f32::abs);
    let mut axis = if direction[1] > direction[0] { 1 } else { 0 };
    if direction[2] > direction[axis] {
        axis = 2;
    }
    Some(PlanePair {
        normal: n1,
        axis,
        left: Cut::new(v, dv),
        right: Cut::new(u, du),
    })
}

fn scaled_intervals(left: &Cut, right: &Cut, axis: usize) -> [[f32; 2]; 2] {
    // Scale both intervals by the same product of four denominators.
    // The two different multiplication orders affect near-touching edges.
    let [x0, x1] = left.denominators;
    let [y0, y1] = right.denominators;
    let xx = x0 * x1;
    let yy = y0 * y1;
    let common = xx * yy;
    let a = left.origin[axis] * common;
    let [b, c] = left.edges.map(|edge| edge[axis] * left.distance);
    let d = right.origin[axis] * common;
    let [e, f] = right.edges.map(|edge| edge[axis] * right.distance);
    [
        [a + b * x1 * yy, a + c * x0 * yy],
        [d + e * xx * y1, d + f * xx * y0],
    ]
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_triangles(
    a: &V,
    b: &V,
    c: &V,
    d: &V,
    e: &V,
    f: &V,
    no_division: bool,
) -> i32 {
    let (v, u) = ([*a, *b, *c], [*d, *e, *f]);
    let Some(pair) = intersect_planes(v, u) else {
        return 0;
    };
    let (Some(left), Some(right)) = (pair.left, pair.right) else {
        return i32::from(coplanar(pair.normal, v, u));
    };
    let intervals = if no_division {
        scaled_intervals(&left, &right, pair.axis)
    } else {
        [left.projected(pair.axis), right.projected(pair.axis)]
    };
    let [[lo1, hi1], [lo2, hi2]] = intervals.map(|[a, b]| if a > b { [b, a] } else { [a, b] });
    i32::from(!(hi1 < lo2 || hi2 < lo1))
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_triangle_segment(
    a: &V,
    b: &V,
    c: &V,
    d: &V,
    e: &V,
    f: &V,
    same_plane: &mut i32,
    start: &mut V,
    end: &mut V,
) -> i32 {
    let (v, u) = ([*a, *b, *c], [*d, *e, *f]);
    let Some(pair) = intersect_planes(v, u) else {
        return 0; // The caller's coplanar flag remains untouched.
    };
    let Some(left) = pair.left else {
        *same_plane = 1;
        return i32::from(coplanar(pair.normal, v, u));
    };
    *same_plane = 0;
    let i = pair.axis;
    let [lo1, hi1] = left.endpoints(i);
    // The original initializes the second interval to zero if only its
    // three signed distances are rounded to zero.
    let [lo2, hi2] = pair.right.map_or([[0.0; 3]; 2], |cut| cut.endpoints(i));
    if hi1[i] < lo2[i] || hi2[i] < lo1[i] {
        return 0;
    }
    // Preserve which triangle supplies the end point when projections tie.
    if lo2[i] < lo1[i] {
        *start = lo1;
        *end = if hi2[i] < hi1[i] { hi2 } else { hi1 };
    } else {
        *start = lo2;
        *end = if hi2[i] > hi1[i] { hi1 } else { hi2 };
    }
    1
}

// Overgrowth's 2D terrain queries use X and Z. They intentionally differ
// from the inclusive, winding-independent barycentric test above.
fn inside_xz(point: V, tri: Triangle) -> bool {
    EDGES.into_iter().all(|(i, j)| {
        let edge = sub(tri[j], tri[i]);
        let delta = sub(tri[i], point);
        edge[2] * delta[0] - edge[0] * delta[2] < 0.0
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_point_in_triangle_xz(point: &V, a: &V, b: &V, c: &V) -> i32 {
    i32::from(inside_xz(*point, [*a, *b, *c]))
}

// Based on Paul Bourke's "Intersection point of two line segments in 2 dimensions".
#[unsafe(no_mangle)]
pub extern "C" fn lich_lines_xz(a: &V, b: &V, c: &V, d: &V) -> i32 {
    let left = sub(*b, *a);
    let right = sub(*d, *c);
    let diff = sub(*a, *c);
    let denom = right[2] * left[0] - right[0] * left[2];
    let t = (right[0] * diff[2] - right[2] * diff[0]) / denom;
    let u = (left[0] * diff[2] - left[2] * diff[0]) / denom;
    i32::from((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u))
}

fn outside_xz(min: V, max: V, points: &[V]) -> bool {
    [0, 2]
        .into_iter()
        .any(|i| points.iter().all(|p| p[i] < min[i]) || points.iter().all(|p| p[i] > max[i]))
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_line_square_xz(min: &V, max: &V, start: &V, end: &V) -> i32 {
    if outside_xz(*min, *max, &[*start, *end]) {
        return 0;
    }
    // Test crossings of the perimeter. A wholly interior segment misses.
    for (axis, other) in [(0, 2), (2, 0)] {
        for boundary in [max[axis], min[axis]] {
            if (start[axis] > boundary) != (end[axis] > boundary) {
                let mut p = [0.0; 3];
                p[axis] = boundary;
                let mut q = p;
                p[other] = min[other];
                q[other] = max[other];
                if lich_lines_xz(&p, &q, start, end) != 0 {
                    return 1;
                }
            }
        }
    }
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_triangle_square_xz(min: &V, max: &V, a: &V, b: &V, c: &V) -> i32 {
    let tri = [*a, *b, *c];
    if outside_xz(*min, *max, &tri) {
        return 0;
    }
    i32::from(
        tri.iter()
            .any(|p| p[0] < max[0] && p[2] < max[2] && p[0] > min[0] && p[2] > min[2])
            || inside_xz(*min, tri)
            || lich_line_square_xz(min, max, a, b) != 0
            || lich_line_square_xz(min, max, b, c) != 0
            || lich_line_square_xz(min, max, a, c) != 0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const O: V = [0.0; 3];
    const X: V = [1.0, 0.0, 0.0];
    const Y: V = [0.0, 1.0, 0.0];
    const Z: V = [0.0, 0.0, 1.0];

    #[test]
    fn point_projection_reports_segment_membership_and_clamps_to_endpoints() {
        let (mut d, mut p) = (0.0, O);
        assert_eq!(
            lich_distance_point_line(&[2.0, 0.0, 0.0], &O, &X, &mut d, &mut p),
            0
        );
        assert_eq!((p, d), (X, 1.0));
        assert_eq!(
            lich_distance_point_line(&[0.5, 3.0, 0.0], &O, &X, &mut d, &mut p),
            1
        );
        assert_eq!((p, d), ([0.5, 0.0, 0.0], 3.0));
        assert_eq!(lich_distance_point_line(&X, &O, &O, &mut d, &mut p), 1);
        assert!(d.is_nan() && p.into_iter().all(f32::is_nan));
    }

    #[test]
    fn sphere_query_uses_first_root_and_accepts_optional_output() {
        let mut hit = O;
        assert_eq!(lich_sphere_line(&O, &X, &O, 1.0, Some(&mut hit)), 1);
        assert_eq!(hit, [-1.0, 0.0, 0.0]);
        assert_eq!(lich_sphere_line(&O, &X, &Y, 1.0, None), 1);
        assert_eq!(lich_sphere_line(&O, &X, &Y, 0.25, Some(&mut hit)), 0);
        assert_eq!(hit, [-1.0, 0.0, 0.0]);
    }

    #[test]
    fn barycentric_projection_handles_vertical_edge_and_tied_axis() {
        let p = [0.25, 0.5, 100.0];
        assert_eq!(barycentric(p, [1.0; 3], [O, Y, X]), [0.25, 0.5, 0.25]);
        assert_eq!(lich_in_triangle(&X, &Z, &O, &X, &Y), 1);
        assert_eq!(lich_in_triangle(&X, &Z, &O, &O, &O), 0);
    }

    #[test]
    fn facet_writes_a_plane_crossing_even_when_it_misses_the_triangle() {
        let mut hit = Y;
        let below = [0.0, 0.0, -1.0];
        assert_eq!(
            lich_line_facet(&below, &Z, &O, &X, &Y, Some(&Z), true, &mut hit),
            -1
        );
        assert_eq!(hit, Y);
        assert_eq!(
            lich_line_facet(&Z, &below, &O, &X, &Y, None, false, &mut hit),
            1
        );
        assert_eq!(hit, O);
        let outside = [4.0, 0.0, -1.0];
        assert_eq!(
            lich_line_facet(&Z, &outside, &O, &X, &Y, Some(&Z), false, &mut hit),
            0
        );
        assert_eq!(hit, [2.0, 0.0, 0.0]);
    }

    #[test]
    fn boxes_include_face_contact_and_preserve_miss_time() {
        let hi = [1.0; 3];
        let mut t = -1.0;
        assert_eq!(lich_line_box(&[2.0, 0.0, 0.0], &O, &O, &hi, &mut t), 1);
        assert_eq!(t, 0.5);
        assert_eq!(lich_line_box(&[2.0; 3], &[3.0; 3], &O, &hi, &mut t), 0);
        assert_eq!(t, 0.5);
        assert_eq!(lich_tri_box(&O, &hi, &O, &X, &Y), 1);
        assert_eq!(lich_tri_box(&[0.75; 3], &hi, &X, &Y, &Z), 0);
    }

    #[test]
    fn triangles_report_segment_coplanarity_and_early_rejection() {
        let (p, q, r) = ([0.25, 0.0, -1.0], [0.25, 0.0, 1.0], [0.25, 1.0, 0.0]);
        for no_division in [false, true] {
            assert_eq!(lich_triangles(&O, &X, &Y, &p, &q, &r, no_division), 1);
        }
        let (mut same, mut a, mut b) = (7, X, Y);
        let mut segment = |p: V, q: V, r: V| {
            let hit = lich_triangle_segment(&O, &X, &Y, &p, &q, &r, &mut same, &mut a, &mut b);
            (hit, same, a, b)
        };
        assert_eq!(segment(Z, Z, Z), (0, 7, X, Y));
        assert_eq!(segment(O, X, Y), (1, 1, X, Y));
        assert_eq!(
            segment(p, q, r),
            (1, 0, [0.25, 0.0, 0.0], [0.25, 0.75, 0.0])
        );
    }

    #[test]
    fn terrain_respects_winding_and_checks_square_perimeter() {
        let p = [0.25, 7.0, 0.25];
        assert_eq!(lich_point_in_triangle_xz(&p, &O, &Z, &X), 1);
        assert_eq!(lich_point_in_triangle_xz(&p, &O, &X, &Z), 0);
        let max = [1.0; 3];
        assert_eq!(lich_line_square_xz(&O, &max, &p, &[0.75; 3]), 0);
        assert_eq!(lich_line_square_xz(&O, &max, &p, &[2.0; 3]), 1);
        assert_eq!(lich_triangle_square_xz(&O, &max, &p, &X, &Z), 1);
    }
}
