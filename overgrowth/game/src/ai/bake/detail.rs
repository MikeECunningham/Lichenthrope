//
// Copyright (c) 2009-2010 Mikko Mononen memon@inside.org
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.
//
//! Altered Rust port of RecastMeshDetail.cpp. Keep the exact order of
//! sampling, triangulation and coordinate conversion used by the game.
use super::{Compact, DIRECTIONS, Grid, V, dot, mesh::Mesh, sub};
use glam::Vec4;
use std::collections::VecDeque;

type Triangle = [usize; 3];
pub(crate) struct Detail {
    pub parts: Vec<[u32; 4]>,
    pub vertices: Vec<V>,
    pub triangles: Vec<[u8; 4]>,
}

fn inner(a: V, b: V) -> f32 {
    a[0] * b[0] + a[2] * b[2]
}
fn length(a: V, b: V) -> f32 {
    let d = sub(b, a);
    inner(d, d).sqrt()
}
fn orient(a: V, b: V, c: V) -> f32 {
    let (b, c) = (sub(b, a), sub(c, a));
    b[0] * c[2] - b[2] * c[0]
}
fn circle(a: V, b: V, c: V) -> (V, f32) {
    let (b, c) = (sub(b, a), sub(c, a));
    let cross = orient([0.; 3], b, c);
    if cross.abs() <= 1e-6 {
        return (a, 0.);
    }
    let (u, v) = (inner(b, b), inner(c, c));
    let x = (u * c[2] + v * (-b[2])) / (2. * cross);
    let z = (u * (-c[0]) + v * b[0]) / (2. * cross);
    ([x + a[0], a[1], z + a[2]], (x * x + z * z).sqrt())
}
// Each sample is tested against the same triangulation. Pack four faces
// per group and share the edge products across samples until retriangulation.
// Keep both the barycentric arithmetic and the tolerance of Recast's test.
struct Faces {
    a: [Vec4; 3],
    m: [Vec4; 3],
    n: [Vec4; 3],
    mm: Vec4,
    mn: Vec4,
    nn: Vec4,
    inv: Vec4,
}

impl Faces {
    fn pack(vertices: &[V], faces: &[Triangle]) -> Self {
        // Repeating a face in the short final group cannot change a minimum.
        let corner = |i: usize| -> [Vec4; 3] {
            std::array::from_fn(|axis| {
                Vec4::from_array(std::array::from_fn(|lane| {
                    vertices[faces.get(lane).unwrap_or(&faces[0])[i]][axis]
                }))
            })
        };
        let a = corner(0);
        let b = corner(1);
        let c = corner(2);
        let m: [_; 3] = std::array::from_fn(|i| c[i] - a[i]);
        let n: [_; 3] = std::array::from_fn(|i| b[i] - a[i]);
        let mm = m[0] * m[0] + m[2] * m[2];
        let mn = m[0] * n[0] + m[2] * n[2];
        let nn = n[0] * n[0] + n[2] * n[2];
        let inv = Vec4::ONE / (mm * nn - mn * mn);
        Self {
            a,
            m,
            n,
            mm,
            mn,
            nn,
            inv,
        }
    }

    fn error(&self, p: V) -> f32 {
        let x = Vec4::splat(p[0]) - self.a[0];
        let z = Vec4::splat(p[2]) - self.a[2];
        let mr = self.m[0] * x + self.m[2] * z;
        let nr = self.n[0] * x + self.n[2] * z;
        let u = (self.nn * mr - self.mn * nr) * self.inv;
        let v = (self.mm * nr - self.mn * mr) * self.inv;
        let inside = u.cmpge(Vec4::splat(-1e-4))
            & v.cmpge(Vec4::splat(-1e-4))
            & (u + v).cmple(Vec4::splat(1.0001));
        let d = (self.a[1] + self.m[1] * u + self.n[1] * v - Vec4::splat(p[1])).abs();
        // Match best.min(d), including NaNs on degenerate faces.
        let max = Vec4::splat(f32::MAX);
        Vec4::select(inside & d.cmplt(max), d, max).min_element()
    }
}

#[cfg(test)]
fn triangle_error(p: V, [a, b, c]: [V; 3]) -> f32 {
    let (m, n, r) = (sub(c, a), sub(b, a), sub(p, a));
    let (mm, mn, mr, nn, nr) = (
        inner(m, m),
        inner(m, n),
        inner(m, r),
        inner(n, n),
        inner(n, r),
    );
    let inv = 1.0 / (mm * nn - mn * mn);
    let u = (nn * mr - mn * nr) * inv;
    let v = (mm * nr - mn * mr) * inv;
    if u >= -1e-4 && v >= -1e-4 && u + v <= 1.0001 {
        (a[1] + m[1] * u + n[1] * v - p[1]).abs()
    } else {
        f32::MAX
    }
}
fn segment_error(p: V, a: V, b: V, horizontal: bool) -> f32 {
    let product = if horizontal { inner } else { dot };
    let d = sub(b, a);
    let len = product(d, d);
    let mut t = product(d, sub(p, a));
    if len > 0. {
        t /= len;
    }
    t = t.clamp(0., 1.);
    let delta = std::array::from_fn(|i| a[i] + t * d[i] - p[i]);
    product(delta, delta)
}
fn pairs<T: Copy>(points: &[T]) -> impl Iterator<Item = (T, T)> + '_ {
    points
        .iter()
        .cycle()
        .skip(points.len().saturating_sub(1))
        .copied()
        .zip(points.iter().copied())
}
fn signed_distance(p: V, poly: &[V]) -> f32 {
    let (mut inside, mut closest) = (false, f32::MAX);
    for (a, b) in pairs(poly) {
        if (b[2] > p[2]) != (a[2] > p[2])
            && p[0] < (a[0] - b[0]) * (p[2] - b[2]) / (a[2] - b[2]) + b[0]
        {
            inside = !inside;
        }
        closest = closest.min(segment_error(p, a, b, true));
    }
    if inside { -closest } else { closest }
}

const OPEN: usize = usize::MAX;
const OUTSIDE: usize = usize::MAX - 1;
struct Edge {
    ends: [usize; 2],
    faces: [usize; 2],
}
fn claim(edges: &mut Vec<Edge>, a: usize, b: usize, face: usize, max: usize) {
    for edge in &mut *edges {
        if edge.ends == [a, b] || edge.ends == [b, a] {
            let side = usize::from(edge.ends[0] != a);
            if edge.faces[side] == OPEN {
                edge.faces[side] = face;
            }
            return;
        }
    }
    if edges.len() < max {
        edges.push(Edge {
            ends: [a, b],
            faces: [face, OPEN],
        });
    }
}
fn overlap(verts: &[V], edges: &[Edge], i: usize, j: usize) -> bool {
    for edge in edges {
        let [s, t] = edge.ends;
        if s == i || s == j || t == i || t == j {
            continue;
        }
        let (a, b, c, d) = (verts[s], verts[t], verts[i], verts[j]);
        let (u, v) = (orient(a, b, d), orient(a, b, c));
        if u * v < 0. {
            let w = orient(c, d, a);
            if w * (w + v - u) < 0. {
                return true;
            }
        }
    }
    false
}
fn facet(verts: &[V], edges: &[Edge], s: usize, t: usize) -> Option<usize> {
    let mut chosen = None;
    let (mut center, mut radius) = ([0.; 3], -1.);
    for (k, &p) in verts.iter().enumerate() {
        if k == s || k == t || orient(verts[s], verts[t], p) <= 1e-5 {
            continue;
        }
        if radius >= 0. {
            let d = length(center, p);
            if d > radius * 1.001
                || (d >= radius * 0.999
                    && (overlap(verts, edges, s, k) || overlap(verts, edges, t, k)))
            {
                continue;
            }
        }
        chosen = Some(k);
        (center, radius) = circle(verts[s], verts[t], p);
    }
    chosen
}
fn delaunay(verts: &[V], hull: &[usize]) -> Vec<Triangle> {
    let cap = verts.len() * 10;
    let mut edges = Vec::with_capacity(cap);
    for (a, b) in pairs(hull) {
        claim(&mut edges, a, b, OUTSIDE, cap);
    }
    let (mut current, mut count) = (0, 0);
    while current < edges.len() {
        for side in 0..2 {
            let edge = &edges[current];
            if edge.faces[side] != OPEN {
                continue;
            }
            let (a, b) = (edge.ends[side], edge.ends[1 - side]);
            if let Some(k) = facet(verts, &edges, a, b) {
                edges[current].faces[side] = count;
                claim(&mut edges, k, a, count, cap);
                claim(&mut edges, b, k, count, cap);
                count += 1;
            } else {
                edges[current].faces[side] = OUTSIDE;
            }
        }
        current += 1;
    }
    let mut triangles = vec![[OPEN; 3]; count];
    for Edge {
        ends: [a, b],
        faces: [l, r],
    } in edges
    {
        for (face, s, t) in [(r, a, b), (l, b, a)] {
            let Some(tri) = triangles.get_mut(face) else {
                continue;
            };
            if tri[0] == OPEN {
                tri[0] = s;
                tri[1] = t;
            } else if tri[0] == t {
                tri[2] = s;
            } else if tri[1] == s {
                tri[2] = t;
            }
        }
    }
    let mut i = 0;
    while i < triangles.len() {
        if triangles[i].contains(&OPEN) {
            triangles.swap_remove(i);
        } else {
            i += 1;
        }
    }
    triangles
}

fn extent(poly: &[V]) -> f32 {
    let mut result = f32::MAX;
    for i in 0..poly.len() {
        let j = (i + 1) % poly.len();
        let mut farthest = 0.0f32;
        for (k, &p) in poly.iter().enumerate() {
            if k == i || k == j {
                continue;
            }
            farthest = farthest.max(segment_error(p, poly[i], poly[j], true));
        }
        result = result.min(farthest);
    }
    result.sqrt()
}
fn triangulate(verts: &[V], hull: &[usize]) -> Vec<Triangle> {
    // Recast initializes the minimum perimeter to zero, so its chosen
    // first triangle always starts at index zero.
    let (mut l, mut r) = (1, hull.len() - 1);
    let mut out = vec![[hull[0], hull[l], hull[r]]];
    while l + 1 != r {
        let (a, b, c, d) = (
            verts[hull[l]],
            verts[hull[l + 1]],
            verts[hull[r]],
            verts[hull[r - 1]],
        );
        if length(a, b) + length(b, c) < length(c, d) + length(a, d) {
            out.push([hull[l], hull[l + 1], hull[r]]);
            l += 1;
        } else {
            out.push([hull[l], hull[r - 1], hull[r]]);
            r -= 1;
        }
    }
    out
}
fn jitter(index: usize, factor: u32) -> f32 {
    ((index as u32).wrapping_mul(factor) & 65535) as f32 / 65535. * 2. - 1.
}

struct Patch {
    low: [i32; 2],
    width: i32,
    depth: i32,
    data: Vec<u16>,
    grid: Grid,
    radius: i32,
}
const EMPTY: u16 = u16::MAX;
const MAX_VERTICES: usize = 127;
impl Patch {
    fn index(&self, x: i32, z: i32) -> Option<usize> {
        (x >= 0 && x < self.width && z >= 0 && z < self.depth)
            .then(|| (x + z * self.width) as usize)
    }
    fn sample(&self, p: V) -> f32 {
        let inv = 1. / self.grid.size;
        let ix = (((p[0] * inv + 0.01).floor() as i32) - self.low[0]).clamp(0, self.width - 1);
        let iz = (((p[2] * inv + 0.01).floor() as i32) - self.low[1]).clamp(0, self.depth - 1);
        let mut y = self.data[(ix + iz * self.width) as usize];
        if y == EMPTY {
            // Visit complete rings so the first nearby elevation wins ties.
            let (mut x, mut z, mut dx, mut dz) = (1, 0, 1, 0);
            let mut best = f32::MAX;
            for radius in 1..=self.radius {
                for _ in 0..8 * radius {
                    if let Some(k) = self.index(ix + x, iz + z)
                        && self.data[k] != EMPTY
                    {
                        let h = self.data[k];
                        let d = (h as f32 * self.grid.rise - p[1]).abs();
                        if d < best {
                            y = h;
                            best = d;
                        }
                    }
                    if x == z || (x < 0 && x == -z) || (x > 0 && x == 1 - z) {
                        (dx, dz) = (-dz, dx);
                    }
                    x += dx;
                    z += dz;
                }
                if y != EMPTY {
                    break;
                }
            }
        }
        y as f32 * self.grid.rise
    }
    fn outline(&self, poly: &[V], verts: &mut Vec<V>, step: f32, error: f32) -> Vec<usize> {
        let mut hull = Vec::new();
        for (i, (mut a, mut b)) in pairs(poly).enumerate() {
            hull.push((i + poly.len() - 1) % poly.len());
            if step <= 0. {
                continue;
            }
            let swap = if (a[0] - b[0]).abs() < 1e-6 {
                a[2] > b[2]
            } else {
                a[0] > b[0]
            };
            if swap {
                std::mem::swap(&mut a, &mut b);
            }
            let delta = sub(b, a);
            let steps = (1 + (length(a, b) / step).floor() as usize)
                .min(31)
                .min(MAX_VERTICES - 1 - verts.len());
            if steps < 2 {
                continue;
            }
            let mut edge = [[0.; 3]; 32];
            for (k, dst) in edge[..=steps].iter_mut().enumerate() {
                let ratio = k as f32 / steps as f32;
                *dst = std::array::from_fn(|axis| a[axis] + delta[axis] * ratio);
                dst[1] = self.sample(*dst);
            }
            let mut selected = vec![0, steps];
            let mut k = 0;
            while k + 1 < selected.len() {
                let (l, r) = (selected[k], selected[k + 1]);
                let (mut deviation, mut idx) = (0., 0);
                for j in l + 1..r {
                    let d = segment_error(edge[j], edge[l], edge[r], false);
                    if d > deviation {
                        (deviation, idx) = (d, j);
                    }
                }
                if deviation > error * error {
                    selected.insert(k + 1, idx);
                } else {
                    k += 1;
                }
            }
            if swap {
                selected.reverse();
            }
            for &idx in &selected[1..selected.len() - 1] {
                hull.push(verts.len());
                verts.push(edge[idx]);
            }
        }
        hull
    }
    fn detail(&self, poly: &[V], step: f32, error: f32) -> (Vec<V>, Vec<Triangle>) {
        let mut verts = poly.to_vec();
        let hull = self.outline(poly, &mut verts, step, error);
        let mut faces = triangulate(&verts, &hull);
        if step <= 0. || extent(poly) < step * 2. {
            return (verts, faces);
        }
        let (mut low, mut high) = (poly[0], poly[0]);
        for &p in &poly[1..] {
            for i in 0..3 {
                low[i] = low[i].min(p[i]);
                high[i] = high[i].max(p[i]);
            }
        }
        let range = |i: usize| (low[i] / step).floor() as i32..(high[i] / step).ceil() as i32;
        let mut samples = Vec::new();
        for z in range(2) {
            for x in range(0) {
                let mut p = [x as f32 * step, (high[1] + low[1]) * 0.5, z as f32 * step];
                if signed_distance(p, poly) > -step / 2. {
                    continue;
                }
                let k = samples.len();
                p[1] = self.sample(p);
                p[0] += jitter(k, 0x8da6b343) * self.grid.size * 0.1;
                p[2] += jitter(k, 0xd8163841) * self.grid.size * 0.1;
                samples.push(Some(p));
            }
        }
        let mut tests = Vec::new();
        while verts.len() < MAX_VERTICES && !samples.is_empty() {
            tests.clear();
            tests.extend(faces.chunks(4).map(|group| Faces::pack(&verts, group)));
            let mut worst = error.max(0.);
            let mut winner = None;
            for (i, &sample) in samples.iter().enumerate() {
                let Some(p) = sample else { continue };
                let mut best = f32::MAX;
                for test in &tests {
                    best = best.min(test.error(p));
                    // More faces can only lower this sample's error. A tie
                    // retains the earlier sample, just as in the scalar walk.
                    if best <= worst {
                        break;
                    }
                }
                if best < f32::MAX && best > worst {
                    worst = best;
                    winner = Some((i, p));
                }
            }
            let Some((i, p)) = winner else { break };
            samples[i] = None;
            verts.push(p);
            faces = delaunay(&verts, &hull);
        }
        faces.truncate(255);
        (verts, faces)
    }
}

type Cell = (i32, i32, usize);
impl Patch {
    fn seed(&mut self, field: &Compact, poly: &[[u16; 3]], pad: i32) -> Option<Cell> {
        let mut best = EMPTY;
        let mut seed = None;
        let mut center = [0, 0];
        for &[px, py, pz] in poly {
            center[0] += i32::from(px);
            center[1] += i32::from(pz);
            for (dx, dz) in [
                (0, 0),
                (-1, -1),
                (0, -1),
                (1, -1),
                (1, 0),
                (1, 1),
                (0, 1),
                (-1, 1),
                (-1, 0),
            ] {
                if best == 0 {
                    break;
                }
                let (x, z) = (i32::from(px) + dx, i32::from(pz) + dz);
                if self.index(x - self.low[0], z - self.low[1]).is_none() {
                    continue;
                }
                let Some(col) = field.grid.index(x + pad, z + pad) else {
                    continue;
                };
                for i in field.columns[col].range() {
                    let delta = field.floors[i].y.abs_diff(py);
                    if delta < best {
                        best = delta;
                        seed = Some((x, z, i));
                    }
                }
            }
        }
        let [cx, cz] = center.map(|a| a / poly.len() as i32);
        let mut stack = vec![seed?];
        let mut last = seed;
        self.data.fill(0);
        while let Some((x, z, i)) = stack.pop() {
            last = Some((x, z, i));
            if x == cx && z == cz {
                break;
            }
            let primary = if x == cx {
                if cz > z { 1 } else { 3 }
            } else if cx > x {
                2
            } else {
                0
            };
            let mut order = [0, 1, 2, 3];
            order.swap(primary, 3);
            let col = field.grid.index(x + pad, z + pad)?;
            for d in order {
                let Some((_, j)) = field.adjacent(col, i, d) else {
                    continue;
                };
                let (dx, dz) = DIRECTIONS[d];
                let Some(k) = self.index(x + dx - self.low[0], z + dz - self.low[1]) else {
                    continue;
                };
                if self.data[k] != 0 {
                    continue;
                }
                self.data[k] = 1;
                stack.push((x + dx, z + dz, j));
            }
        }
        self.data.fill(EMPTY);
        let (x, z, i) = last?;
        let k = self.index(x - self.low[0], z - self.low[1])?;
        self.data[k] = field.floors[i].y;
        Some((x - self.low[0], z - self.low[1], i))
    }

    fn make(mesh: &Mesh, field: &Compact, poly: &[[u16; 3]], region: u16) -> Option<Self> {
        let bounds = |k: usize, limit: usize| {
            let lo = poly
                .iter()
                .map(|v| i32::from(v[k]))
                .min()?
                .saturating_sub(1)
                .max(0);
            let hi = (poly.iter().map(|v| i32::from(v[k])).max()? + 1).min(limit as i32);
            (hi > lo).then_some((lo, hi - lo))
        };
        let (left, width) = bounds(0, field.grid.width)?;
        let (top, depth) = bounds(2, field.grid.depth)?;
        let pad = mesh.border;
        let mut patch = Self {
            low: [left, top],
            width,
            depth,
            grid: field.grid,
            data: vec![EMPTY; (width * depth) as usize],
            radius: (mesh.max_error.ceil() as i32).max(1),
        };
        let column = |x, z| field.grid.index(x + left + pad, z + top + pad);
        let mut queue = VecDeque::new();
        let mut empty = true;
        if region != 0 {
            for z in 0..depth {
                for x in 0..width {
                    let Some(col) = column(x, z) else { continue };
                    for i in field.columns[col].range() {
                        if field.floors[i].region != region {
                            continue;
                        }
                        empty = false;
                        patch.data[(x + z * width) as usize] = field.floors[i].y;
                        if (0..4).any(|d| {
                            field
                                .adjacent(col, i, d)
                                .is_some_and(|(_, j)| field.floors[j].region != region)
                        }) {
                            queue.push_back((x, z, i));
                        }
                        break;
                    }
                }
            }
        }
        if empty {
            queue.push_back(patch.seed(field, poly, pad)?);
        }
        while let Some((x, z, i)) = queue.pop_front() {
            let col = column(x, z)?;
            for (d, &(dx, dz)) in DIRECTIONS.iter().enumerate() {
                let Some(k) = patch.index(x + dx, z + dz) else {
                    continue;
                };
                if patch.data[k] != EMPTY {
                    continue;
                }
                if let Some((_, j)) = field.adjacent(col, i, d) {
                    patch.data[k] = field.floors[j].y;
                    queue.push_back((x + dx, z + dz, j));
                }
            }
        }
        Some(patch)
    }
}
fn flags([a, b, c]: [V; 3], poly: &[V]) -> u8 {
    const LIMIT: f32 = 0.001 * 0.001;
    let edge = |p, q| {
        u8::from(pairs(poly).any(|(u, v)| {
            segment_error(p, u, v, true) < LIMIT && segment_error(q, u, v, true) < LIMIT
        }))
    };
    edge(a, b) | (edge(b, c) << 2) | (edge(c, a) << 4)
}
impl Mesh {
    pub(crate) fn detail(&self, field: &Compact, step: f32, error: f32) -> Option<Detail> {
        let mut detail = Detail {
            parts: Vec::with_capacity(self.regions.len()),
            vertices: Vec::new(),
            triangles: Vec::new(),
        };
        let size = self.grid.size;
        let rise = self.grid.rise;
        let origin = self.grid.low;
        for (ids, &region) in self.polygons.chunks_exact(self.nvp * 2).zip(&self.regions) {
            let indices = ids[..self.nvp].iter().take_while(|&&j| j != u16::MAX);
            let grid_poly = indices
                .map(|&j| self.vertices[j as usize])
                .collect::<Vec<_>>();
            if grid_poly.len() < 3 {
                return None;
            }
            let patch = Patch::make(self, field, &grid_poly, region)?;
            let mut poly = grid_poly
                .iter()
                .map(|&[x, y, z]| [x as f32 * size, y as f32 * rise, z as f32 * size])
                .collect::<Vec<_>>();
            let (mut verts, faces) = patch.detail(&poly, step, error);
            for v in &mut verts {
                v[0] += origin[0];
                v[1] += origin[1] + field.grid.rise;
                v[2] += origin[2];
            }
            for v in &mut poly {
                for i in 0..3 {
                    v[i] += origin[i];
                }
            }
            detail.parts.push([
                detail.vertices.len() as u32,
                verts.len() as u32,
                detail.triangles.len() as u32,
                faces.len() as u32,
            ]);
            for face in faces {
                let [a, b, c] = face.map(|j| j as u8);
                detail
                    .triangles
                    .push([a, b, c, flags(face.map(|j| verts[j]), &poly)]);
            }
            detail.vertices.extend(verts);
        }
        Some(detail)
    }
}

#[test]
fn packed_face_errors_match_scalar_including_edges_and_degenerate_faces() {
    let verts = [
        [0., 1., 0.],
        [1., 2., 0.],
        [0., 3., 1.],
        [1., 0., 1.],
        [0.7, 3.2, 1.9],
        [1.001, -5., 0.002],
        [0., -2., 0.],
    ];
    let faces = [[0, 6, 1], [0, 1, 2], [2, 3, 1], [4, 5, 6]];
    for count in 1..=faces.len() {
        let tris = &faces[..count];
        let packed = Faces::pack(&verts, tris);
        let check = |p| {
            let expected = tris.iter().fold(f32::MAX, |best, tri| {
                best.min(triangle_error(p, tri.map(|i| verts[i])))
            });
            assert_eq!(
                packed.error(p).to_bits(),
                expected.to_bits(),
                "{count}, {p:?}"
            );
        };
        for p in verts {
            check(p);
        }
        for x in -3..48 {
            for z in -3..48 {
                check([x as f32 / 35., 0.125, z as f32 / 39.]);
            }
        }
    }
}
