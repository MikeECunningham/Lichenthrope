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
//! Altered Rust port of RecastContour.cpp. A point owns the tags of
//! the outgoing edge after simplification and of the incoming edge before it.
use super::{Compact, Grid, regions::BORDER};
pub(super) type Vertex = [i32; 4];
pub(super) const EDGE_VERTEX: i32 = 0x10000;
const AREA_EDGE: i32 = 0x20000;
const REGION: i32 = 0xffff;

pub(crate) struct Contour {
    pub vertices: Vec<Vertex>,
    pub raw: Vec<Vertex>,
    pub region: u16,
    pub area: u8,
}
pub(crate) struct Outlines {
    pub grid: Grid,
    pub border: i32,
    pub error: f32,
    pub contours: Vec<Contour>,
}
pub(super) fn xz(p: Vertex) -> (i32, i32) {
    (p[0], p[2])
}
pub(super) fn distance(a: Vertex, b: Vertex) -> i32 {
    let (x, z) = (b[0] - a[0], b[2] - a[2]);
    x * x + z * z
}
pub(super) fn area(a: Vertex, b: Vertex, c: Vertex) -> i32 {
    (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2])
}
fn between(a: Vertex, b: Vertex, c: Vertex) -> bool {
    let axis = if a[0] != b[0] { 0 } else { 2 };
    a[axis].min(b[axis]) <= c[axis] && c[axis] <= a[axis].max(b[axis])
}
pub(super) fn intersect(a: Vertex, b: Vertex, c: Vertex, d: Vertex, strict: bool) -> bool {
    let v = [area(a, b, c), area(a, b, d), area(c, d, a), area(c, d, b)];
    if v.contains(&0) {
        return !strict
            && ((v[0] == 0 && between(a, b, c))
                || (v[1] == 0 && between(a, b, d))
                || (v[2] == 0 && between(c, d, a))
                || (v[3] == 0 && between(c, d, b)));
    }
    (v[0] < 0) != (v[1] < 0) && (v[2] < 0) != (v[3] < 0)
}
pub(super) fn inside(prev: Vertex, at: Vertex, next: Vertex, p: Vertex, loose: bool) -> bool {
    if area(prev, at, next) <= 0 {
        let bound = if loose { 0 } else { -1 };
        area(at, p, prev) <= bound && area(p, at, next) <= bound
    } else {
        !(area(at, p, next) <= 0 && area(p, at, prev) <= 0)
    }
}

impl Compact {
    fn corner(&self, col: usize, i: usize, d: usize, start_area: u8) -> Vertex {
        let mut y = 0;
        let mut codes = [0u32; 4];
        let mut record = |pos: usize, idx: usize| {
            let floor = self.floors[idx];
            codes[pos] = u32::from(floor.region) | (u32::from(floor.area) << 16);
            y = y.max(i32::from(floor.y));
        };
        record(0, i);
        for (slot, first, second) in [(1, d, d + 1), (3, d + 1, d)] {
            if let Some((other, j)) = self.adjacent(col, i, first) {
                record(slot, j);
                if let Some((_, k)) = self.adjacent(other, j, second) {
                    record(2, k);
                }
            }
        }
        let mut tag = 0;
        if let Some((_, adj)) = self.adjacent(col, i, d) {
            tag = i32::from(self.floors[adj].region);
            if self.floors[adj].area != start_area {
                tag |= AREA_EDGE;
            }
        }
        if !codes.contains(&0) {
            for _ in 0..4 {
                let [a, b, c, e] = codes;
                if a == b
                    && a & u32::from(BORDER) != 0
                    && (c | e) & u32::from(BORDER) == 0
                    && c >> 16 == e >> 16
                {
                    tag |= EDGE_VERTEX;
                    break;
                }
                codes.rotate_left(1);
            }
        }
        [
            (col % self.grid.width) as i32 + i32::from(d == 1 || d == 2),
            y,
            (col / self.grid.width) as i32 + i32::from(d < 2),
            tag,
        ]
    }
    fn trace(&self, mut col: usize, first: usize, edges: &mut [u8]) -> Vec<Vertex> {
        let start = edges[first].trailing_zeros() as usize;
        let (mut i, mut d) = (first, start);
        let mut points = Vec::new();
        for _ in 1..40000 {
            if edges[i] & (1 << d) != 0 {
                points.push(self.corner(col, i, d, self.floors[first].area));
                edges[i] &= !(1 << d);
                d = (d + 1) & 3;
            } else {
                let Some(next) = self.adjacent(col, i, d) else {
                    break;
                };
                (col, i) = next;
                d = (d + 3) & 3;
            }
            if i == first && d == start {
                break;
            }
        }
        points
    }

    pub(crate) fn contours(&self, error: f32, max_edge: i32) -> Outlines {
        let mut grid = self.grid;
        let border = self.border;
        if border > 0 {
            for k in [0, 2] {
                grid.low[k] += border as f32 * grid.size;
                grid.high[k] -= border as f32 * grid.size;
            }
            grid.width = grid.width.saturating_sub(2 * border as usize);
            grid.depth = grid.depth.saturating_sub(2 * border as usize);
        }
        let mut edges = vec![0u8; self.floors.len()];
        for (col, column) in self.columns.iter().enumerate() {
            for i in column.range() {
                let region = self.floors[i].region;
                if region == 0 || region & BORDER != 0 {
                    continue;
                }
                for d in 0..4 {
                    if self
                        .adjacent(col, i, d)
                        .is_none_or(|(_, j)| self.floors[j].region != region)
                    {
                        edges[i] |= 1 << d;
                    }
                }
            }
        }
        let mut contours = Vec::new();
        for (col, column) in self.columns.iter().enumerate() {
            for i in column.range() {
                if edges[i] == 0 || edges[i] == 15 {
                    edges[i] = 0;
                    continue;
                }
                let mut raw = self.trace(col, i, &mut edges);
                let mut vertices = simplify(&raw, error, max_edge);
                if vertices.len() < 3 {
                    continue;
                }
                if border > 0 {
                    for p in raw.iter_mut().chain(&mut vertices) {
                        p[0] -= border;
                        p[2] -= border;
                    }
                }
                let floor = self.floors[i];
                contours.push(Contour {
                    vertices,
                    raw,
                    region: floor.region,
                    area: floor.area,
                });
            }
        }
        merge_holes(&mut contours);
        Outlines {
            grid,
            border,
            error,
            contours,
        }
    }
}

fn error2(p: Vertex, a: Vertex, b: Vertex) -> f32 {
    let x = (b[0] - a[0]) as f32;
    let z = (b[2] - a[2]) as f32;
    let d = x * x + z * z;
    let mut t = x * (p[0] - a[0]) as f32 + z * (p[2] - a[2]) as f32;
    if d > 0.0 {
        t /= d;
    }
    t = t.clamp(0., 1.);
    let dx = a[0] as f32 + t * x - p[0] as f32;
    let dz = a[2] as f32 + t * z - p[2] as f32;
    dx * dx + dz * dz
}

fn simplify(raw: &[Vertex], error: f32, max_edge: i32) -> Vec<Vertex> {
    let n = raw.len();
    if n < 3 {
        return Vec::new();
    }
    let mut ids = Vec::new();
    if raw.iter().any(|p| p[3] & REGION != 0) {
        ids.extend(
            (0..n).filter(|&i| (raw[i][3] ^ raw[(i + 1) % n][3]) & (AREA_EDGE | REGION) != 0),
        );
    }
    if ids.is_empty() {
        let (mut lo, mut hi) = (0, 0);
        for i in 1..n {
            if xz(raw[i]) < xz(raw[lo]) {
                lo = i;
            }
            if xz(raw[i]) > xz(raw[hi]) {
                hi = i;
            }
        }
        ids.extend([lo, hi]);
    }
    // Always test a shared edge in the same spatial order so adjacent
    // regions choose identical corners when point distances tie.
    let mut i = 0;
    while i < ids.len() {
        let (a, b) = (ids[i], ids[(i + 1) % ids.len()]);
        let (start, end, inc) = if xz(raw[a]) < xz(raw[b]) {
            (a, b, 1)
        } else {
            (b, a, n - 1)
        };
        let mut c = (start + inc) % n;
        let (mut worst, mut idx) = (0., 0);
        if raw[c][3] & REGION == 0 || raw[c][3] & AREA_EDGE != 0 {
            while c != end {
                let d = error2(raw[c], raw[start], raw[end]);
                if d > worst {
                    (worst, idx) = (d, c);
                }
                c = (c + inc) % n;
            }
        }
        if worst > error * error {
            ids.insert(i + 1, idx);
        } else {
            i += 1;
        }
    }
    i = 0;
    while max_edge > 0 && i < ids.len() {
        let (a, b) = (ids[i], ids[(i + 1) % ids.len()]);
        let gap = (b + n - a) % n;
        if gap > 1
            && raw[(a + 1) % n][3] & REGION == 0
            && distance(raw[a], raw[b]) > max_edge * max_edge
        {
            let k = if xz(raw[a]) < xz(raw[b]) {
                gap / 2
            } else {
                gap.div_ceil(2)
            };
            ids.insert(i + 1, (a + k) % n);
        } else {
            i += 1;
        }
    }
    let mut points = ids
        .into_iter()
        .map(|j| {
            let mut p = raw[j];
            p[3] = (raw[(j + 1) % n][3] & (REGION | AREA_EDGE)) | (p[3] & EDGE_VERTEX);
            p
        })
        .collect::<Vec<_>>();
    i = 0;
    while i < points.len() {
        if xz(points[i]) == xz(points[(i + 1) % points.len()]) {
            points.remove(i);
        }
        i += 1;
    }
    points
}

fn crosses(a: Vertex, b: Vertex, skip: Option<usize>, ring: &[Vertex]) -> bool {
    (0..ring.len()).any(|i| {
        let j = (i + 1) % ring.len();
        let (p, q) = (ring[i], ring[j]);
        skip != Some(i)
            && skip != Some(j)
            && xz(a) != xz(p)
            && xz(a) != xz(q)
            && xz(b) != xz(p)
            && xz(b) != xz(q)
            && intersect(a, b, p, q, false)
    })
}
fn bridge(
    outer: &[Vertex],
    holes: &[(usize, usize)],
    index: usize,
    rings: &[Contour],
) -> Option<(usize, usize)> {
    let (id, first) = holes[index];
    let hole = &rings[id].vertices;
    let n = outer.len();
    let mut options = Vec::with_capacity(n);
    for offset in 0..hole.len() {
        let k = (first + offset) % hole.len();
        let p = hole[k];
        options.clear();
        for j in 0..n {
            if inside(
                outer[(j + n - 1) % n],
                outer[j],
                outer[(j + 1) % n],
                p,
                false,
            ) {
                options.push((distance(outer[j], p), j));
            }
        }
        options.sort_unstable();
        // This Recast revision skips the diagonal indexed by the hole.
        // An absent candidate must never turn into a read of stale memory.
        let skip = options.get(index).map(|pair| pair.1);
        for &(_, j) in &options {
            if !crosses(outer[j], p, skip, outer)
                && !holes[index..]
                    .iter()
                    .any(|&(h, _)| crosses(outer[j], p, None, &rings[h].vertices))
            {
                return Some((j, k));
            }
        }
    }
    None
}
fn merge_holes(rings: &mut [Contour]) {
    #[derive(Default)]
    struct Group {
        outer: Option<usize>,
        holes: Vec<(usize, usize)>,
    }
    let mut groups = std::collections::BTreeMap::<u16, Group>::new();
    for (i, ring) in rings.iter().enumerate() {
        let vertices = &ring.vertices;
        let mut winding = 0;
        let mut prev = vertices[vertices.len() - 1];
        let mut first = 0;
        for (j, &p) in vertices.iter().enumerate() {
            if xz(p) < xz(vertices[first]) {
                first = j;
            }
            winding += p[0] * prev[2] - prev[0] * p[2];
            prev = p;
        }
        let group = groups.entry(ring.region).or_default();
        if (winding + 1) / 2 < 0 {
            group.holes.push((i, first));
        } else {
            group.outer = Some(i);
        }
    }
    for Group { outer, mut holes } in groups.into_values() {
        let Some(id) = outer else { continue };
        if holes.is_empty() {
            continue;
        }
        holes.sort_by_key(|&(i, j)| xz(rings[i].vertices[j]));
        let mut outer = std::mem::take(&mut rings[id].vertices);
        for (k, &(h, _)) in holes.iter().enumerate() {
            let Some((a, b)) = bridge(&outer, &holes, k, rings) else {
                continue;
            };
            let mut hole = std::mem::take(&mut rings[h].vertices);
            outer.rotate_left(a);
            outer.push(outer[0]);
            hole.rotate_left(b);
            hole.push(hole[0]);
            outer.extend(hole);
        }
        rings[id].vertices = outer;
    }
}
