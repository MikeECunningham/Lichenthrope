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
//! Altered Rust port of the Detour area and wall search used by the
//! inspector. A single priority queue supplies the ordered traversal for
//! both shape queries, the circle and the shrinking nearest-wall radius.
use super::*;

struct Results {
    ids: *mut Poly,
    parents: *mut Poly,
    costs: *mut f32,
    limit: i32,
    count: i32,
}
impl Results {
    /// All non-null outputs must each have capacity for `limit` elements.
    unsafe fn new(ids: *mut Poly, parents: *mut Poly, costs: *mut f32, limit: i32) -> Self {
        Self {
            ids,
            parents,
            costs,
            limit,
            count: 0,
        }
    }
    fn append(&mut self, id: Poly, parent: Poly, cost: f32) -> Status {
        if self.count >= self.limit {
            return FULL;
        }
        let i = self.count as usize;
        self.count += 1;
        unsafe {
            if !self.ids.is_null() {
                self.ids.add(i).write(id)
            }
            if !self.parents.is_null() {
                self.parents.add(i).write(parent)
            }
            if !self.costs.is_null() {
                self.costs.add(i).write(cost)
            }
        }
        0
    }
}

enum Target<'a> {
    Circle(f32),
    Shape(&'a [V]),
    Wall { radius: f32, point: Option<V> },
}

impl Target<'_> {
    fn scan_walls(&mut self, g: &Graph, cell: &Cell, p: V) {
        let Self::Wall { radius, point } = self else {
            return;
        };
        for j in edge_order(cell) {
            // At an external edge the reference tests just the first
            // portal on this side, including when the portal is partial.
            if cell
                .edges()
                .find(|l| l.edge as usize == j)
                .and_then(|l| g.cell(l.id))
                .is_some_and(|v| g.allowed(&v))
            {
                continue;
            }
            let (a, b) = cell.edge(j);
            let (distance, nearest) = projected(p, a, b);
            if distance <= *radius {
                *radius = distance;
                *point = Some(nearest);
            }
        }
    }
}

fn edge_order(cell: &Cell) -> impl Iterator<Item = usize> {
    let count = cell.count as usize;
    std::iter::once(count - 1).chain(0..count - 1)
}

fn search(
    g: &Graph,
    first: Poly,
    p: V,
    target: &mut Target<'_>,
    mut output: Option<&mut Results>,
) -> Status {
    if g.budget <= 0 || g.cell(first).is_none() {
        return FAILURE;
    }
    let mut nodes = vec![Node {
        id: first,
        position: p,
        parent: None,
        open: true,
        cost: 0.,
        total: 0.,
    }];
    let mut open = Queue(vec![0]);
    let mut indices = HashMap::from([(first, 0)]);
    let mut status = SUCCESS;
    while let Some(i) = open.pop(&nodes) {
        nodes[i].open = false;
        let node = nodes[i];
        let Some(cell) = g.cell(node.id) else {
            return FAILURE;
        };
        let parent = node.parent.map_or(0, |j| nodes[j].id);
        if let Some(out) = output.as_mut() {
            status |= out.append(node.id, parent, node.total)
        }
        target.scan_walls(g, &cell, p);
        for link in cell.edges() {
            if link.id == parent || link.id == 0 {
                continue;
            }
            let Some(neighbor) = g.cell(link.id) else {
                continue;
            };
            if !g.allowed(&neighbor) {
                continue;
            }
            let Some([a, b]) = cell.portal(node.id, link.id, &neighbor) else {
                continue;
            };
            let (midpoint, weight) = match target {
                Target::Circle(radius) => {
                    if projected(p, a, b).0 > *radius {
                        continue;
                    }
                    (lerp(a, b, 0.5), cell.cost)
                }
                Target::Shape(points) => {
                    if clip(points, a, b).is_none() {
                        continue;
                    }
                    (lerp(a, b, 0.5), cell.cost)
                }
                Target::Wall { radius, .. } => {
                    if neighbor.kind == 1 || link.edge >= cell.count {
                        continue;
                    }
                    let (x, y) = cell.edge(link.edge as usize);
                    if projected(p, x, y).0 > *radius {
                        continue;
                    }
                    (from_fn(|k| (a[k] + b[k]) * 0.5), 1.)
                }
            };
            let j = if let Some(&j) = indices.get(&link.id) {
                if !nodes[j].open {
                    continue;
                }
                j
            } else {
                if nodes.len() >= g.budget as usize {
                    status |= EXHAUSTED;
                    continue;
                }
                let j = nodes.len();
                nodes.push(Node {
                    id: link.id,
                    position: midpoint,
                    parent: None,
                    cost: 0.,
                    total: 0.,
                    open: false,
                });
                indices.insert(link.id, j);
                j
            };
            let cost = node.total + distance2(node.position, nodes[j].position).sqrt() * weight;
            if nodes[j].open && cost >= nodes[j].total {
                continue;
            }
            nodes[j].parent = Some(i);
            nodes[j].total = cost;
            open.update(&nodes, j);
            nodes[j].open = true;
        }
    }
    status
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_query_circle(
    q: &Query,
    id: Poly,
    p: &V,
    r: f32,
    f: &Filter,
    ids: *mut Poly,
    parents: *mut Poly,
    costs: *mut f32,
    n: &mut i32,
    limit: i32,
) -> Status {
    let mut out = unsafe { Results::new(ids, parents, costs, limit) };
    let status = search(
        &q.graph(Some(f)),
        id,
        *p,
        &mut Target::Circle(r * r),
        Some(&mut out),
    );
    *n = out.count;
    status
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_query_shape(
    q: &Query,
    id: Poly,
    points: *const V,
    count: i32,
    f: &Filter,
    ids: *mut Poly,
    parents: *mut Poly,
    costs: *mut f32,
    n: &mut i32,
    limit: i32,
) -> Status {
    *n = 0;
    if points.is_null() || count < 3 {
        return FAILURE;
    }
    let vertices = unsafe { std::slice::from_raw_parts(points, count as usize) };
    let mut center = [0.; 3];
    for point in vertices {
        for k in 0..3 {
            center[k] += point[k]
        }
    }
    let scale = 1. / count as f32;
    let p = center.map(|v| v * scale);
    let mut out = unsafe { Results::new(ids, parents, costs, limit) };
    let status = search(
        &q.graph(Some(f)),
        id,
        p,
        &mut Target::Shape(vertices),
        Some(&mut out),
    );
    *n = out.count;
    status
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_query_wall(
    q: &Query,
    id: Poly,
    p: &V,
    r: f32,
    f: &Filter,
    distance: &mut f32,
    position: &mut V,
    normal: &mut V,
) -> Status {
    let mut target = Target::Wall {
        radius: r * r,
        point: None,
    };
    let status = search(&q.graph(Some(f)), id, *p, &mut target, None);
    if status & SUCCESS != 0
        && let Target::Wall { radius, point } = target
    {
        // The inspector keeps its previous hit when no closer wall is
        // found. It still asks for a direction from that retained point.
        if let Some(hit) = point {
            *position = hit;
        }
        let d = sub(*p, *position);
        let inv = 1. / dot(d, d).sqrt();
        *normal = d.map(|x| x * inv);
        *distance = radius.sqrt();
    }
    status
}

// Local searches in Detour use a separate, deliberately small pool. A
// rejected candidate still consumes a node, but is not necessarily closed.
const LOCAL: usize = 64;
const FRONTIER: usize = 48;
struct Local {
    ids: Vec<Poly>,
    closed: [bool; LOCAL],
    parents: [Option<usize>; LOCAL],
    pending: std::collections::VecDeque<usize>,
}
impl Local {
    fn new(first: Poly) -> Self {
        let mut closed = [false; LOCAL];
        closed[0] = true;
        Self {
            ids: vec![first],
            closed,
            parents: [None; LOCAL],
            pending: [0].into(),
        }
    }
    fn reserve(&mut self, id: Poly) -> Option<usize> {
        if let Some(i) = self.ids.iter().position(|v| *v == id) {
            return (!self.closed[i]).then_some(i);
        }
        if self.ids.len() == LOCAL {
            return None;
        }
        self.ids.push(id);
        Some(self.ids.len() - 1)
    }
}

fn overlap(a: &Cell, b: &Cell) -> bool {
    for cell in [a, b] {
        for j in edge_order(cell) {
            let (from, to) = cell.edge(j);
            let x = to[2] - from[2];
            let z = -(to[0] - from[0]);
            let interval = |poly: &Cell| {
                let (mut lo, mut hi) = (f32::MAX, f32::MIN);
                for point in &poly.points[..poly.count as usize] {
                    let projected = point[0] * x + point[2] * z;
                    lo = lo.min(projected);
                    hi = hi.max(projected);
                }
                (lo, hi)
            };
            let (lo, hi) = interval(a);
            let (l, r) = interval(b);
            if lo + 1e-4 > r || hi - 1e-4 < l {
                return false;
            }
        }
    }
    true
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_query_local(
    q: &Query,
    first: Poly,
    p: &V,
    radius: f32,
    f: &Filter,
    ids: *mut Poly,
    parents: *mut Poly,
    n: &mut i32,
    limit: i32,
) -> Status {
    *n = 0;
    let g = q.graph(Some(f));
    if g.cell(first).is_none() {
        return FAILURE;
    }
    let mut pool = Local::new(first);
    let mut out = unsafe { Results::new(ids, parents, ptr::null_mut(), limit) };
    let mut saved = Vec::new();
    let mut status = SUCCESS | out.append(first, 0, 0.);
    if out.count > 0 {
        saved.push(first)
    }
    while let Some(i) = pool.pending.pop_front() {
        let id = pool.ids[i];
        let Some(cell) = g.cell(id) else { continue };
        for link in cell.edges() {
            if link.id == 0 {
                continue;
            }
            let Some(next) = pool.reserve(link.id) else {
                continue;
            };
            let Some(other) = g.cell(link.id) else {
                continue;
            };
            if other.kind == 1 || !g.allowed(&other) {
                continue;
            }
            let Some([a, b]) = cell.portal(id, link.id, &other) else {
                continue;
            };
            if projected(*p, a, b).0 > radius * radius {
                continue;
            }
            pool.closed[next] = true;
            // Ignore direct neighbours of the current polygon. A different
            // floor overlapping an accepted polygon must not be included.
            if saved.iter().any(|&old| {
                !cell.edges().any(|l| l.id == old)
                    && g.cell(old).is_some_and(|past| overlap(&other, &past))
            }) {
                continue;
            }
            let flag = out.append(link.id, id, 0.);
            if flag == 0 {
                saved.push(link.id)
            }
            status |= flag;
            if pool.pending.len() < FRONTIER {
                pool.pending.push_back(next)
            }
        }
    }
    *n = out.count;
    status
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_query_move(
    q: &Query,
    first: Poly,
    start: *const V,
    end: *const V,
    f: &Filter,
    result: *mut V,
    visited: *mut Poly,
    n: &mut i32,
    limit: i32,
) -> Status {
    *n = 0;
    let g = q.graph(Some(f));
    if g.cell(first).is_none() || limit <= 0 || visited.is_null() {
        return FAILURE;
    }
    // In the inspector the destination can alias the input position.
    let (a, b) = unsafe { (start.read(), end.read()) };
    let middle = lerp(a, b, 0.5);
    let radius = distance2(a, b).sqrt() * 0.5 + 0.001;
    let mut pool = Local::new(first);
    let mut point = a;
    let mut best = f32::MAX;
    let mut closest = None;
    while let Some(i) = pool.pending.pop_front() {
        let Some(cell) = g.cell(pool.ids[i]) else {
            continue;
        };
        if cell.clamp_point(b).1 {
            point = b;
            closest = Some(i);
            break;
        }
        for edge in edge_order(&cell) {
            let (u, v) = cell.edge(edge);
            let mut neighbors = cell
                .edges()
                .filter(|l| {
                    l.edge as usize == edge
                        && l.id != 0
                        && g.cell(l.id).is_some_and(|other| g.allowed(&other))
                })
                .take(8)
                .peekable();
            if neighbors.peek().is_none() {
                let (distance, nearest) = projected(b, u, v);
                if distance < best {
                    best = distance;
                    point = nearest;
                    closest = Some(i)
                }
                continue;
            }
            for link in neighbors {
                let Some(next) = pool.reserve(link.id) else {
                    continue;
                };
                if projected(middle, u, v).0 > radius * radius {
                    continue;
                }
                if pool.pending.len() < FRONTIER {
                    pool.closed[next] = true;
                    pool.parents[next] = Some(i);
                    pool.pending.push_back(next);
                }
            }
        }
    }
    let mut route = [0; LOCAL];
    let mut cursor = LOCAL;
    while let Some(i) = closest {
        cursor -= 1;
        route[cursor] = pool.ids[i];
        closest = pool.parents[i];
    }
    let length = (LOCAL - cursor) as i32;
    *n = length.min(limit);
    unsafe {
        result.write(point);
        ptr::copy_nonoverlapping(route[cursor..].as_ptr(), visited, *n as usize);
    }
    if length >= limit {
        SUCCESS | FULL
    } else {
        SUCCESS
    }
}
