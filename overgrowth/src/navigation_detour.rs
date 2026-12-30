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
//! Altered Rust port of DetourNavMeshQuery, DetourCommon and DetourNode.
//! Only the entry points and options used by Overgrowth's NavMesh are
//! implemented. Links stay in native tile storage for the duration of a
//! synchronous query. The search frontier and all visited nodes are local.

use super::*;
use std::collections::HashMap;

const FAILURE: Status = (1 << 31) | (1 << 3);
const FULL: Status = 1 << 4;
const EXHAUSTED: Status = 1 << 5;
const START: u8 = 1;
const END: u8 = 2;
const OFF_MESH: u8 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
struct Link {
    id: Poly,
    next: u32,
    edge: u8,
    side: u8,
    low: u8,
    high: u8,
}

#[repr(C)]
#[derive(Default)]
struct Cell {
    points: [V; 6],
    links: *const Link,
    first: u32,
    capacity: u32,
    flags: u16,
    count: u8,
    kind: u8,
    cost: f32,
    detail: *const V,
    triangles: *const [u8; 4],
    vertices: u32,
    faces: u32,
}

#[path = "navigation_query.rs"]
pub(super) mod query;

#[path = "navigation_mesh.rs"]
pub(super) mod mesh;

/// Borrowed for a synchronous query. All pointers into Detour storage have
/// the same lifetime as the caller's immutable tile mesh.
#[repr(C)]
pub(crate) struct Graph {
    mesh: *const mesh::Mesh,
    budget: i32,
    include: u16,
    exclude: u16,
    costs: [f32; 64],
}

const _: () = {
    assert!(size_of::<Link>() == 12);
    assert!(size_of::<Graph>() == 272);
};

impl Graph {
    #[cfg(lich_client)]
    pub(crate) fn has_mesh(&self) -> bool {
        !self.mesh.is_null()
    }

    /// Query a live mesh using the engine's default unit cost for every area.
    ///
    /// # Safety
    /// The mesh and its tile storage must outlive this synchronous query.
    #[cfg(lich_client)]
    pub(crate) unsafe fn live(mesh: crate::Ptr, budget:i32, include:u16, exclude:u16) -> Self {
        Self { mesh:mesh.cast(), budget, include, exclude, costs: [1.;64] }
    }

    fn allowed(&self, cell: &Cell) -> bool {
        self.include & cell.flags != 0 && self.exclude & cell.flags == 0
    }
}

fn distance2(a: V, b: V) -> f32 {
    let d = sub(b, a);
    dot(d, d)
}

fn same(a: V, b: V) -> bool {
    const T: f32 = 1. / 16384.;
    distance2(a, b) < T * T
}

fn lerp(a: V, b: V, t: f32) -> V {
    from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn projected(point: V, a: V, b: V) -> (f32, V) {
    let d = sub(b, a);
    let offset = sub(point, a);
    let size = d[0] * d[0] + d[2] * d[2];
    let mut t = d[0] * offset[0] + d[2] * offset[2];
    if size > 0. {
        t /= size;
    }
    let nearest = lerp(a, b, t.clamp(0., 1.));
    let delta = sub(nearest, point);
    (delta[0] * delta[0] + delta[2] * delta[2], nearest)
}

impl Link {
    fn partial(self) -> bool {
        self.side != 0xff && (self.low != 0 || self.high != 255)
    }

    fn portal(self, a: V, b: V) -> [V; 2] {
        if self.partial() {
            [self.low, self.high].map(|t| lerp(a, b, t as f32 * (1. / 255.)))
        } else {
            [a, b]
        }
    }
}

impl Cell {
    fn edges(&self) -> impl Iterator<Item = Link> + '_ {
        let mut next = self.first;
        // Malformed linked lists cannot cycle forever or index beyond
        // the current tile. Never form a slice over unused link slots.
        std::iter::from_fn(move || {
            if next >= self.capacity || self.links.is_null() {
                return None;
            }
            let link = unsafe { self.links.add(next as usize).read() };
            next = link.next;
            Some(link)
        })
        .take(self.capacity as usize)
    }

    fn edge(&self, i: usize) -> (V, V) {
        (self.points[i], self.points[(i + 1) % self.count as usize])
    }

    fn entrance(&self, id: Poly) -> Option<Link> {
        self.edges().find(|l| l.id == id)
    }

    fn portal(&self, from: Poly, to: Poly, other: &Cell) -> Option<[V; 2]> {
        // For one-way jumps the reverse link of the off-mesh polygon
        // still identifies the physical endpoint at which the actor enters.
        let link = self.entrance(to)?;
        // The incoming ground link of an off-mesh jump uses edge 255.
        if self.kind != 1 && other.kind == 1 {
            let endpoint = other.entrance(from)?;
            if endpoint.edge >= other.count {
                return None;
            }
            return Some([other.points[endpoint.edge as usize]; 2]);
        }
        if link.edge >= self.count {
            return None;
        }
        if self.kind == 1 {
            return Some([self.points[link.edge as usize]; 2]);
        }
        let (a, b) = self.edge(link.edge as usize);
        Some(link.portal(a, b))
    }

    fn boundary(&self, p: V) -> V {
        self.clamp_point(p).0
    }

    fn clamp_point(&self, p: V) -> (V, bool) {
        let mut inside = false;
        let mut best = (f32::MAX, p);
        for i in 0..self.count as usize {
            let (a, b) = self.edge(i);
            if (b[2] > p[2]) != (a[2] > p[2])
                && p[0] < (a[0] - b[0]) * (p[2] - b[2]) / (a[2] - b[2]) + b[0]
            {
                inside = !inside;
            }
            let nearest = projected(p, a, b);
            if nearest.0 < best.0 {
                best = nearest;
            }
        }
        (if inside { p } else { best.1 }, inside)
    }
}

#[derive(Clone, Copy)]
struct Node {
    id: Poly,
    position: V,
    cost: f32,
    total: f32,
    parent: Option<usize>,
    open: bool,
}

// Match dtNodeQueue even on exactly equal priorities. Pop descends to
// a leaf first and then bubbles back up. A standard library heap chooses
// different corridors through symmetric branches.
#[derive(Default)]
struct Queue(Vec<usize>);

impl Queue {
    fn bubble(&mut self, nodes: &[Node], mut slot: usize, entry: usize) {
        while slot > 0 {
            let parent = (slot - 1) / 2;
            if nodes[self.0[parent]].total <= nodes[entry].total {
                break;
            }
            self.0[slot] = self.0[parent];
            slot = parent;
        }
        self.0[slot] = entry;
    }
    fn update(&mut self, nodes: &[Node], entry: usize) {
        let index = if nodes[entry].open {
            self.0.iter().position(|&v| v == entry).unwrap()
        } else {
            self.0.push(entry);
            self.0.len() - 1
        };
        self.bubble(nodes, index, entry);
    }
    fn pop(&mut self, nodes: &[Node]) -> Option<usize> {
        let top = *self.0.first()?;
        let last = self.0.pop()?;
        if !self.0.is_empty() {
            let mut slot = 0;
            while 2 * slot + 1 < self.0.len() {
                let mut child = 2 * slot + 1;
                if child + 1 < self.0.len()
                    && nodes[self.0[child]].total > nodes[self.0[child + 1]].total
                {
                    child += 1;
                }
                self.0[slot] = self.0[child];
                slot = child;
            }
            self.bubble(nodes, slot, last);
        }
        Some(top)
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_detour_path(
    g: &Graph,
    start_ref: Poly,
    end_ref: Poly,
    start: &V,
    end: &V,
    out: &mut Corridor,
    count: &mut i32,
) -> Status {
    *count = 0;
    let Some(mut search) = Search::begin(g, start_ref, end_ref, *start, *end) else {
        return FAILURE;
    };
    search.advance::<false>(g, i32::MAX, &mut 0);
    search.route(out, count, false)
}

const PROGRESS: Status = 1 << 29;
const ABORTED: Status = 1 << 31;
fn estimate(p: V, end: V) -> f32 {
    distance2(p, end).sqrt() * 0.999
}

struct Search {
    end_ref: Poly,
    end: V,
    best: usize,
    closest: f32,
    nodes: Vec<Node>,
    open: Queue,
    // The lookup table never participates in iteration or tie breaking.
    indices: HashMap<(Poly, u8), usize>,
    status: Status,
}

impl Search {
    fn begin(g: &Graph, start_ref: Poly, end_ref: Poly, start: V, end: V) -> Option<Self> {
        g.cell(start_ref)?;
        g.cell(end_ref)?;
        if g.budget <= 0 {
            return None;
        }
        let closest = estimate(start, end);
        let first = Node {
            id: start_ref,
            position: start,
            cost: 0.,
            total: closest,
            parent: None,
            open: true,
        };
        Some(Self {
            end_ref,
            end,
            best: 0,
            closest,
            nodes: vec![first],
            open: Queue(vec![0]),
            indices: HashMap::from([((start_ref, 0), 0)]),
            status: if start_ref == end_ref {
                SUCCESS
            } else {
                PROGRESS
            },
        })
    }

    fn fail(&mut self) -> Status {
        self.status = ABORTED;
        ABORTED
    }
    fn advance<const SLICED: bool>(&mut self, g: &Graph, limit: i32, done: &mut i32) -> Status {
        if self.status & PROGRESS == 0 {
            return self.status;
        }
        let end_ref = self.end_ref;
        if SLICED && (g.cell(self.nodes[0].id).is_none() || g.cell(end_ref).is_none()) {
            return self.fail();
        }
        let (nodes, open, indices) = (&mut self.nodes, &mut self.open, &mut self.indices);
        *done = 0;
        while *done < limit {
            let Some(i) = open.pop(nodes) else { break };
            *done += 1;
            nodes[i].open = false;
            let node = nodes[i];
            if node.id == end_ref {
                self.best = i;
                self.status = (self.status & !PROGRESS) | SUCCESS;
                break;
            }
            if SLICED
                && let Some(parent) = node.parent
                && (g.cell(nodes[parent].id).is_none()
                    || nodes[parent]
                        .parent
                        .is_some_and(|gp| g.cell(nodes[gp].id).is_none()))
            {
                return self.fail();
            }
            let Some(cell) = g.cell(node.id) else {
                return self.fail();
            };
            let parent = node.parent.map_or(0, |p| nodes[p].id);
            for link in cell.edges() {
                if link.id == 0 || link.id == parent {
                    continue;
                }
                let Some(other) = g.cell(link.id) else {
                    continue;
                };
                if !g.allowed(&other) {
                    continue;
                }
                let side = if SLICED || link.side == 0xff {
                    0
                } else {
                    link.side >> 1
                };
                let key = (link.id, side);
                let previous = indices.get(&key).copied();
                // The sliced query prunes a neighbour sharing a parent with
                // the current node. A regular search keeps its side states.
                if SLICED
                    && node.parent.is_some()
                    && previous.is_some_and(|j| nodes[j].parent == node.parent)
                {
                    continue;
                }
                // A node keeps the first portal midpoint even if a later
                // relaxation reaches the same polygon from another direction.
                let pos = if let Some(index) = previous {
                    nodes[index].position
                } else {
                    if nodes.len() >= g.budget as usize {
                        self.status |= EXHAUSTED;
                        continue;
                    }
                    let Some([a, b]) = cell.portal(node.id, link.id, &other) else {
                        continue;
                    };
                    from_fn(|k| (a[k] + b[k]) * 0.5)
                };
                let mut cost = node.cost + distance2(node.position, pos).sqrt() * cell.cost;
                let h = if link.id == end_ref {
                    cost += distance2(pos, self.end).sqrt() * other.cost;
                    0.
                } else {
                    estimate(pos, self.end)
                };
                let total = cost + h;
                let index = if let Some(index) = previous {
                    if total >= nodes[index].total {
                        continue;
                    }
                    index
                } else {
                    indices.insert(key, nodes.len());
                    nodes.push(Node {
                        id: link.id,
                        position: pos,
                        cost,
                        total,
                        parent: None,
                        open: false,
                    });
                    nodes.len() - 1
                };
                nodes[index].parent = Some(i);
                nodes[index].cost = cost;
                nodes[index].total = total;
                open.update(nodes, index);
                nodes[index].open = true;
                if h < self.closest {
                    self.closest = h;
                    self.best = index;
                }
            }
        }
        if open.0.is_empty() {
            self.status = (self.status & !PROGRESS) | SUCCESS
        }
        self.status
    }
    fn route(&self, out: &mut [Poly], count: &mut i32, sliced: bool) -> Status {
        *count = 0;
        if self.status & ABORTED != 0 {
            return ABORTED;
        }
        if out.is_empty() {
            return FAILURE;
        }
        let nodes = &self.nodes;
        let best = self.best;
        let end_ref = self.end_ref;
        let mut status = (self.status & !PROGRESS) | SUCCESS;
        if nodes[best].id != end_ref {
            status |= PARTIAL;
        }
        let mut cursor = Some(best);
        let mut length = 0;
        while let Some(i) = cursor {
            length += 1;
            if length > nodes.len() {
                return FAILURE;
            }
            cursor = nodes[i].parent;
        }
        // Truncation preserves the beginning of a route, not the destination.
        if length > out.len() || (sliced && nodes.len() > 1 && length == out.len()) {
            status |= FULL;
        }
        *count = length.min(out.len()) as i32;
        cursor = Some(best);
        while let Some(i) = cursor {
            length -= 1;
            if length < out.len() {
                out[length] = nodes[i].id;
            }
            cursor = nodes[i].parent;
        }
        status
    }
}

fn area(a: V, b: V, c: V) -> f32 {
    let ab = sub(b, a);
    let ac = sub(c, a);
    ac[0] * ab[2] - ab[0] * ac[2]
}

struct Funnel<'a> {
    output: &'a mut Path,
    refs: Option<&'a mut Corridor>,
    capacity: i32,
}
impl Funnel<'_> {
    fn append(&mut self, p: V, flag: u8, id: Poly) -> Option<Status> {
        let out = &mut self.output;
        let i = out.count as usize;
        let repeated = i > 0 && same(out.points[i - 1], p);
        let slot = if repeated { i - 1 } else { i };
        if let Some(refs) = &mut self.refs {
            refs[slot] = id;
        }
        if repeated {
            out.flags[i - 1] = flag;
            return None;
        }
        out.points[i] = p;
        out.flags[i] = flag;
        out.count += 1;
        if out.count == self.capacity {
            Some(SUCCESS | FULL)
        } else if flag == END {
            Some(SUCCESS)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy)]
struct Side {
    id: Poly,
    point: V,
    index: usize,
    flag: u8,
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_detour_straight(
    g: &Graph,
    start: &V,
    end: &V,
    polys: &Corridor,
    count: i32,
    out: &mut Path,
) -> Status {
    funnel(
        g,
        start,
        end,
        polys,
        count,
        Funnel {
            output: out,
            refs: None,
            capacity: LIMIT as i32,
        },
    )
}

fn funnel(
    g: &Graph,
    start: &V,
    end: &V,
    polys: &Corridor,
    count: i32,
    mut out: Funnel<'_>,
) -> Status {
    out.output.count = 0;
    if !(1..=LIMIT as i32).contains(&count) {
        return FAILURE;
    }
    let path = &polys[..count as usize];
    let (Some(first), Some(last)) = (g.cell(path[0]), g.cell(path[path.len() - 1])) else {
        return FAILURE;
    };
    let mut apex = first.boundary(*start);
    let finish = last.boundary(*end);
    if let Some(status) = out.append(apex, START, path[0]) {
        return status;
    }
    if path.len() > 1 {
        let mut sides = [Side {
            point: apex,
            id: path[0],
            index: 0,
            flag: 0,
        }; 2];
        let mut i = 0;
        while i < path.len() {
            let (gate, flag) = if i + 1 < path.len() {
                let Some(current) = g.cell(path[i]) else {
                    return FAILURE;
                };
                let next = g.cell(path[i + 1]);
                let Some(gate) = next
                    .as_ref()
                    .and_then(|n| current.portal(path[i], path[i + 1], n))
                else {
                    return out
                        .append(current.boundary(*end), 0, path[i])
                        .unwrap_or(SUCCESS)
                        | PARTIAL;
                };
                if i == 0 && projected(apex, gate[0], gate[1]).0 < 0.001f32 * 0.001 {
                    i += 1;
                    continue;
                }
                (
                    gate,
                    if next.is_some_and(|n| n.kind == 1) {
                        OFF_MESH
                    } else {
                        0
                    },
                )
            } else {
                ([finish; 2], END)
            };
            // Tighten the right edge before the left. If a side crosses
            // its opposite, emit the opposite corner and resume there.
            for j in [1, 0] {
                let side = sides[j];
                let other = sides[1 - j];
                let direction = if j == 1 { 1. } else { -1. };
                if area(apex, side.point, gate[j]) * direction <= 0. {
                    if same(apex, side.point) || area(apex, other.point, gate[j]) * direction > 0. {
                        sides[j] = Side {
                            point: gate[j],
                            id: path.get(i + 1).copied().unwrap_or(0),
                            index: i,
                            flag,
                        };
                    } else {
                        apex = other.point;
                        if let Some(status) = out.append(apex, other.flag, other.id) {
                            return status;
                        }
                        sides = [other; 2];
                        i = other.index;
                        break;
                    }
                }
            }
            i += 1;
        }
    }
    out.append(finish, END, 0).unwrap_or(SUCCESS)
}

fn perp(a: V, b: V) -> f32 {
    a[2] * b[0] - a[0] * b[2]
}

fn exit(cell: &Cell, start: V, end: V) -> Option<(f32, Option<usize>)> {
    clip(&cell.points[..cell.count as usize], start, end)
}

fn clip(points: &[V], start: V, end: V) -> Option<(f32, Option<usize>)> {
    let direction = sub(end, start);
    let (mut lo, mut hi, mut exit) = (0., 1., None);
    let mut j = points.len() - 1;
    for i in 0..points.len() {
        let edge = sub(points[i], points[j]);
        let n = perp(edge, sub(start, points[j]));
        let d = perp(direction, edge);
        if d.abs() < 1e-8 {
            if n < 0. {
                return None;
            }
        } else {
            let t = n / d;
            if d < 0. && t > lo {
                lo = t;
            }
            if d > 0. && t < hi {
                hi = t;
                exit = Some(j);
            }
            if lo > hi {
                return None;
            }
        }
        j = i;
    }
    Some((hi, exit))
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_detour_cast(
    g: &Graph,
    mut current: Poly,
    start: &V,
    end: &V,
    t: &mut f32,
    normal: &mut V,
    out: &mut Corridor,
    count: &mut i32,
) -> Status {
    *count = 0;
    *t = 0.;
    *normal = [0.; 3];
    loop {
        let Some(cell) = g.cell(current) else {
            return FAILURE;
        };
        let Some((hi, index)) = exit(&cell, *start, *end) else {
            return SUCCESS;
        };
        if hi > *t {
            *t = hi;
        }
        // The game's caller discards any truncated cast. Stop here also
        // bounding traversal of a cyclic or otherwise corrupt link chain.
        if *count == LIMIT as i32 {
            return SUCCESS | FULL;
        }
        out[*count as usize] = current;
        *count += 1;
        let Some(i) = index else {
            *t = f32::MAX;
            return SUCCESS;
        };
        let (a, b) = cell.edge(i);
        let mut next = 0;
        for link in cell.edges().filter(|l| l.edge as usize == i) {
            let Some(candidate) = g.cell(link.id) else {
                continue;
            };
            if candidate.kind == 1 || !g.allowed(&candidate) {
                continue;
            }
            if link.partial() {
                let k = match link.side {
                    0 | 4 => 2,
                    2 | 6 => 0,
                    _ => continue,
                };
                let [left, right] = link.portal(a, b).map(|p| p[k]);
                let p = start[k] + (end[k] - start[k]) * hi;
                if p < left.min(right) || p > left.max(right) {
                    continue;
                }
            }
            next = link.id;
            break;
        }
        if next == 0 {
            let d = sub(b, a);
            let n = [d[2], 0., -d[0]];
            let size = dot(n, n).sqrt();
            if size > 0. {
                *normal = n.map(|x| x * (1. / size));
            }
            return SUCCESS;
        }
        current = next;
    }
}

fn height_on_triangle(p: V, a: V, b: V, c: V) -> Option<f32> {
    let x = sub(c, a);
    let y = sub(b, a);
    let z = sub(p, a);
    let dot2 = |a: V, b: V| a[0] * b[0] + a[2] * b[2];
    let xx = dot2(x, x);
    let xy = dot2(x, y);
    let xz = dot2(x, z);
    let yy = dot2(y, y);
    let yz = dot2(y, z);
    let inv = 1. / (xx * yy - xy * xy);
    let u = (yy * xz - xy * yz) * inv;
    let v = (xx * yz - xy * xz) * inv;
    const EPS: f32 = 1e-4;
    (u >= -EPS && v >= -EPS && u + v <= 1. + EPS).then(|| a[1] + x[1] * u + y[1] * v)
}

impl Cell {
    fn height(&self, p: V) -> Option<f32> {
        let vertex = |i: u8| -> Option<V> {
            if i < self.count {
                return Some(self.points[i as usize]);
            }
            let index = u32::from(i - self.count);
            if index >= self.vertices || self.detail.is_null() {
                return None;
            }
            Some(unsafe { *self.detail.add(index as usize) })
        };
        for i in 0..self.faces as usize {
            let [a, b, c, _] = unsafe { *self.triangles.add(i) };
            if let Some(h) = height_on_triangle(p, vertex(a)?, vertex(b)?, vertex(c)?) {
                return Some(h);
            }
        }
        None
    }
    // Detour projects a jump using the ratio of endpoint distances.
    // getPolyHeight ignores the vertical axis but closestPoint uses it.
    fn jump(&self, p: V, horizontal: bool) -> V {
        let distance = |v: V| {
            let d = sub(v, p);
            if horizontal {
                (d[0] * d[0] + d[2] * d[2]).sqrt()
            } else {
                dot(d, d).sqrt()
            }
        };
        let (a, b) = self.edge(0);
        let (x, y) = (distance(a), distance(b));
        lerp(a, b, if x + y > 0. { x / (x + y) } else { 0. })
    }
    fn closest(&self, p: V) -> (V, bool) {
        if self.kind == 1 {
            return (self.jump(p, false), false);
        }
        let (mut result, inside) = self.clamp_point(p);
        if let Some(height) = self.height(result) {
            result[1] = height;
        }
        (result, inside)
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_detour_height(g: &Graph, id: Poly, p: &V, out: &mut f32) -> Status {
    let Some(cell) = g.cell(id) else {
        return FAILURE;
    };
    if cell.kind == 1 {
        *out = cell.jump(*p, true)[1];
    } else if let Some(height) = cell.height(*p) {
        *out = height;
    } else {
        return FAILURE;
    }
    SUCCESS
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_detour_closest(g: &Graph, id: Poly, p: &V, out: &mut V) -> Status {
    let Some(cell) = g.cell(id) else {
        return FAILURE;
    };
    *out = cell.closest(*p).0;
    SUCCESS
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_detour_nearest(graph: &Graph, p: &V, extents: &V, out: &mut Poly) -> Status {
    let Some(id) = graph.nearest_id(*p, *extents) else {
        return FAILURE;
    };
    *out = id;
    SUCCESS
}

impl Routes for Graph {
    fn nearest(&self, point: &V, extents: &V) -> (Status, Poly) {
        let mut p = 0;
        let status = lich_detour_nearest(self, point, extents, &mut p);
        (status, p)
    }
    fn path(
        &self,
        first: Poly,
        last: Poly,
        start: &V,
        end: &V,
        out: &mut Corridor,
        count: &mut i32,
    ) -> Status {
        lich_detour_path(self, first, last, start, end, out, count)
    }
    fn straight(&self, start: &V, end: &V, path: &Corridor, n: i32, out: &mut Path) -> Status {
        lich_detour_straight(self, start, end, path, n, out)
    }
    fn cast(
        &self,
        first: Poly,
        start: &V,
        end: &V,
        t: &mut f32,
        normal: &mut V,
        out: &mut Corridor,
        count: &mut i32,
    ) -> Status {
        lich_detour_cast(self, first, start, end, t, normal, out, count)
    }
    fn closest(&self, id: Poly, p: &V, out: &mut V) -> Status {
        lich_detour_closest(self, id, p, out)
    }
    fn height(&self, id: Poly, p: &V, out: &mut f32) -> Status {
        lich_detour_height(self, id, p, out)
    }
    fn visit(&self, id: Poly, mut yield_link: impl FnMut(Poly), surface: &mut Surface) {
        let Some(cell) = self.cell(id) else { return };
        if cell.flags == 0 {
            return;
        }
        for link in cell.edges() {
            yield_link(link.id)
        }
        if cell.kind == 0 {
            surface.add_polygon(&cell.points[..cell.count as usize]);
        }
    }
}
