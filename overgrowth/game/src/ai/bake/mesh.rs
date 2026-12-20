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
//! Altered Rust port of RecastMesh.cpp. Polygon order, portal side codes
//! and the first minimum diagonal are observable by the pathfinder.
use super::{
    Grid,
    contour::{EDGE_VERTEX, Outlines, Vertex, area, distance, inside, intersect, xz},
};
use std::collections::BTreeMap;

const UNSET: u16 = u16::MAX;
type Position = [u16; 3];
fn vertex([x, y, z]: Position) -> Vertex {
    [x as i32, y as i32, z as i32, 0]
}
pub(crate) struct Mesh {
    pub grid: Grid,
    pub border: i32,
    pub max_error: f32,
    pub nvp: usize,
    pub vertices: Vec<Position>,
    pub polygons: Vec<u16>,
    pub regions: Vec<u16>,
    pub areas: Vec<u8>,
}
struct Poly {
    ids: Vec<u16>,
    region: u16,
    area: u8,
}

fn diagonal(points: &[Vertex], ids: &[usize], i: usize, loose: bool) -> bool {
    let n = ids.len();
    let at = |k: usize| points[ids[k % n]];
    let (a, b) = (at(i), at(i + 2));
    if !inside(at(i + n - 1), a, at(i + 1), b, loose) {
        return false;
    }
    for k in 0..n {
        let (p, q) = (at(k), at(k + 1));
        if xz(p) == xz(a) || xz(q) == xz(a) || xz(p) == xz(b) || xz(q) == xz(b) {
            continue;
        }
        if intersect(a, b, p, q, loose) {
            return false;
        }
    }
    true
}
fn triangulate(points: &[Vertex]) -> Vec<[usize; 3]> {
    let mut n = points.len();
    if n < 3 {
        return Vec::new();
    }
    let mut faces = Vec::with_capacity(n - 2);
    let mut ids = (0..n).collect::<Vec<_>>();
    let mut ear = vec![false; n];
    for i in 0..n {
        ear[(i + 1) % n] = diagonal(points, &ids, i, false);
    }
    while n > 3 {
        let len = |i: usize, step: usize| distance(points[ids[i]], points[ids[(i + step) % n]]);
        let best = (0..n)
            .filter(|i| ear[(i + 1) % n])
            .min_by_key(|&i| len(i, 2))
            .or_else(|| {
                // The original loose fallback tests i+2 but ranks by i+3.
                (0..n)
                    .filter(|&i| diagonal(points, &ids, i, true))
                    .min_by_key(|&i| len(i, 3))
            });
        let Some(i) = best else { return faces };
        let j = (i + 1) % n;
        faces.push([ids[i], ids[j], ids[(i + 2) % n]]);
        ids.remove(j);
        ear.remove(j);
        n -= 1;
        for k in [(j + n - 1) % n, j % n] {
            ear[k] = diagonal(points, &ids, (k + n - 1) % n, false);
        }
    }
    faces.push([ids[0], ids[1], ids[2]]);
    faces
}

fn join(a: &[u16], b: &[u16], vertices: &[Position], limit: usize) -> Option<(i32, usize, usize)> {
    if a.len() + b.len() - 2 > limit {
        return None;
    }
    let edge = |ids: &[u16], i: usize| {
        let (x, y) = (ids[i], ids[(i + 1) % ids.len()]);
        (x.min(y), x.max(y))
    };
    let mut shared = None;
    for i in 0..a.len() {
        if let Some(j) = (0..b.len()).find(|&j| edge(b, j) == edge(a, i)) {
            shared = Some((i, j));
        }
    }
    let (i, j) = shared?;
    let at = |p: &[u16], k: usize| vertex(vertices[p[k % p.len()] as usize]);
    if area(at(a, i + a.len() - 1), at(a, i), at(b, j + 2)) >= 0
        || area(at(b, j + b.len() - 1), at(b, j), at(a, i + 2)) >= 0
    {
        return None;
    }
    Some((distance(at(a, i), at(a, i + 1)), i, j))
}
fn merge(polys: &mut Vec<Poly>, vertices: &[Position], nvp: usize) {
    if nvp == 3 {
        return;
    }
    loop {
        let mut best = 0;
        let mut pair = None;
        for (i, a) in polys.iter().enumerate() {
            for (j, b) in polys.iter().enumerate().skip(i + 1) {
                if let Some((weight, x, y)) = join(&a.ids, &b.ids, vertices, nvp)
                    && weight > best
                {
                    best = weight;
                    pair = Some((i, j, x, y));
                }
            }
        }
        let Some((i, j, x, y)) = pair else { break };
        let mut b = polys.swap_remove(j);
        let a = &mut polys[i];
        if a.region != b.region {
            a.region = 0;
        }
        a.ids.rotate_left(x + 1);
        b.ids.rotate_left(y + 1);
        a.ids.pop();
        b.ids.pop();
        a.ids.extend(b.ids);
    }
}

fn removable(polys: &[Poly], id: u16) -> bool {
    let mut remaining = 0i32;
    let mut counts = BTreeMap::new();
    for p in polys {
        let n = p.ids.len();
        let used = p.ids.iter().filter(|&&i| i == id).count();
        if used == 0 {
            continue;
        }
        remaining += n as i32 - used as i32 - 1;
        for j in 0..n {
            let (a, b) = (p.ids[(j + n - 1) % n], p.ids[j]);
            if a == id || b == id {
                *counts.entry(if a == id { b } else { a }).or_insert(0) += 1;
            }
        }
    }
    remaining > 2 && counts.values().filter(|&&n| n < 2).count() <= 2
}

fn erase(
    polys: &mut Vec<Poly>,
    vertices: &mut Vec<Position>,
    id: u16,
    nvp: usize,
    capacity: usize,
) {
    // Retain the exposed boundary of the removed fan. Filling this hole
    // may connect two regions, which makes its region code multiple (0).
    let shift = |i: u16| i - u16::from(i > id);
    let mut edges = Vec::new();
    let mut i = 0;
    while i < polys.len() {
        if !polys[i].ids.contains(&id) {
            for v in &mut polys[i].ids {
                *v = shift(*v);
            }
            i += 1;
            continue;
        }
        let removed = polys.swap_remove(i);
        let mut a = *removed.ids.last().unwrap();
        for b in removed.ids {
            if a != id && b != id {
                edges.push((shift(a), shift(b), removed.region, removed.area));
            }
            a = b;
        }
    }
    vertices.remove(id as usize);
    let Some(&(first, _, region, area)) = edges.first() else {
        return;
    };
    let mut hole = vec![(first, region, area)];
    while !edges.is_empty() {
        let prior = edges.len();
        let mut i = 0;
        while i < edges.len() {
            let (a, b, r, zone) = edges[i];
            if b == hole[0].0 {
                hole.insert(0, (a, r, zone));
            } else if a == hole[hole.len() - 1].0 {
                hole.push((b, r, zone));
            } else {
                i += 1;
                continue;
            }
            edges.swap_remove(i);
        }
        if prior == edges.len() {
            break;
        }
    }
    let points = hole
        .iter()
        .map(|&(i, _, _)| vertex(vertices[i as usize]))
        .collect::<Vec<_>>();
    let mut added = Vec::new();
    for face in triangulate(&points) {
        let [a, b, c] = face.map(|i| hole[i]);
        let region = if a.1 == b.1 && a.1 == c.1 { a.1 } else { 0 };
        added.push(Poly {
            ids: vec![a.0, b.0, c.0],
            region,
            area: a.2,
        });
    }
    merge(&mut added, vertices, nvp);
    polys.extend(added.into_iter().take(capacity.saturating_sub(polys.len())));
}

impl Outlines {
    pub(crate) fn mesh(&self, nvp: usize) -> Option<Mesh> {
        let capacity: usize = self
            .contours
            .iter()
            .map(|c| c.vertices.len().saturating_sub(2))
            .sum();
        if !(3..=6).contains(&nvp)
            || self
                .contours
                .iter()
                .map(|c| c.vertices.len())
                .sum::<usize>()
                >= 0xfffe
        {
            return None;
        }
        let mut vertices = Vec::<Position>::new();
        let mut columns = BTreeMap::<(u16, u16), Vec<u16>>::new();
        let mut flags = Vec::<bool>::new();
        let mut polys = Vec::<Poly>::new();
        for ring in &self.contours {
            if ring.vertices.len() < 3 {
                continue;
            }
            let faces = triangulate(&ring.vertices);
            let mut ids = Vec::with_capacity(ring.vertices.len());
            for &[x, y, z, tag] in &ring.vertices {
                let [x, y, z] = [x as u16, y as u16, z as u16];
                let entries = columns.entry((x, z)).or_default();
                let existing = entries
                    .iter()
                    .rev()
                    .copied()
                    .find(|&k| vertices[k as usize][1].abs_diff(y) <= 2);
                let id = existing.unwrap_or_else(|| {
                    let index = vertices.len() as u16;
                    vertices.push([x, y, z]);
                    flags.push(false);
                    entries.push(index);
                    index
                });
                flags[id as usize] |= tag & EDGE_VERTEX != 0;
                ids.push(id);
            }
            let mut parts = faces
                .into_iter()
                .map(|face| Poly {
                    ids: face.map(|i| ids[i]).to_vec(),
                    region: ring.region,
                    area: ring.area,
                })
                .collect::<Vec<_>>();
            merge(&mut parts, &vertices, nvp);
            polys.extend(parts);
        }
        let mut i = 0;
        while i < vertices.len() {
            if flags[i] && removable(&polys, i as u16) {
                erase(&mut polys, &mut vertices, i as u16, nvp, capacity);
                flags.remove(i);
            } else {
                i += 1;
            }
        }
        let mut mesh = Mesh {
            grid: self.grid,
            border: self.border,
            max_error: self.error,
            nvp,
            vertices,
            polygons: vec![UNSET; polys.len() * 2 * nvp],
            regions: Vec::with_capacity(polys.len()),
            areas: Vec::with_capacity(polys.len()),
        };
        mesh.connect(&polys);
        Some(mesh)
    }
}
impl Mesh {
    fn connect(&mut self, polys: &[Poly]) {
        let nvp = self.nvp;
        let mut forward = vec![Vec::<(u16, usize, usize)>::new(); self.vertices.len()];
        for (i, p) in polys.iter().enumerate() {
            self.regions.push(p.region);
            self.areas.push(p.area);
            for (j, &a) in p.ids.iter().enumerate() {
                let b = p.ids[(j + 1) % p.ids.len()];
                self.polygons[i * 2 * nvp + j] = a;
                if a < b {
                    forward[a as usize].push((b, i, j));
                }
            }
        }
        for (i, p) in polys.iter().enumerate() {
            for (j, &a) in p.ids.iter().enumerate() {
                let b = p.ids[(j + 1) % p.ids.len()];
                if a <= b {
                    continue;
                }
                let edges = &mut forward[b as usize];
                if let Some(idx) = edges.iter().rposition(|&(v, _, _)| v == a) {
                    let (_, other, k) = edges[idx];
                    if other == i {
                        continue;
                    }
                    edges.remove(idx);
                    self.polygons[i * 2 * nvp + nvp + j] = other as u16;
                    self.polygons[other * 2 * nvp + nvp + k] = i as u16;
                }
            }
        }
        if self.border <= 0 {
            return;
        }
        for (i, p) in polys.iter().enumerate() {
            for (j, &a) in p.ids.iter().enumerate() {
                let slot = &mut self.polygons[i * 2 * nvp + nvp + j];
                if *slot != UNSET {
                    continue;
                }
                let b = p.ids[(j + 1) % p.ids.len()];
                let (u, v) = (self.vertices[a as usize], self.vertices[b as usize]);
                *slot = if u[0] == 0 && v[0] == 0 {
                    0x8000
                } else if u[2] as usize == self.grid.depth && v[2] == u[2] {
                    0x8001
                } else if u[0] as usize == self.grid.width && v[0] == u[0] {
                    0x8002
                } else if u[2] == 0 && v[2] == 0 {
                    0x8003
                } else {
                    UNSET
                };
            }
        }
    }
}
