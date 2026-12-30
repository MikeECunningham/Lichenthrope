/*
Copyright (c) 2011 Ole Kniemeyer, MAXON, www.maxon.net

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Altered version of Bullet 2.89 btConvexHullComputer.cpp. Preparata and
//! Hong's divide-and-conquer hull, with the original quantization, exact
//! angle comparisons, coplanar face merging and half-edge traversal order.
//! Internal links use vector indices. Each reverse edge is its partner's
//! index XOR 1, so growing or recycling the arena cannot affect traversal.

use super::collision::{cross, dot, sub};
use super::dynamics::{V, Vector, add, scale};
use super::scalar;
use std::{array::from_fn, cmp::Ordering, ffi::c_void, ops::Sub};

const NONE: usize = usize::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    x: i64,
    y: i64,
    z: i64,
}

impl Point {
    fn xy(self) -> (i64, i64) {
        (self.x, self.y)
    }

    fn cross(self, b: Self) -> Self {
        Self {
            x: self.y * b.z - self.z * b.y,
            y: self.z * b.x - self.x * b.z,
            z: self.x * b.y - self.y * b.x,
        }
    }

    fn dot(self, b: Self) -> i64 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }
}

impl Sub for Point {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self {
            x: self.x - b.x,
            y: self.y - b.y,
            z: self.z - b.z,
        }
    }
}

// Signed 64-bit rational with positive denominator. Zero denominators
// represent the limiting angles. Ignore 0/0 when scanning a collinear edge.
#[derive(Clone, Copy)]
struct Ratio(i64, i64);
impl Ratio {
    fn new(n: i64, d: i64) -> Self {
        if d < 0 { Self(-n, -d) } else { Self(n, d) }
    }
    fn compare(self, other: Self) -> Ordering {
        self.0.signum().cmp(&other.0.signum()).then_with(|| {
            (i128::from(self.0) * i128::from(other.1))
                .cmp(&(i128::from(other.0) * i128::from(self.1)))
        })
    }
    fn negative_infinity(self) -> bool {
        self.1 == 0 && self.0 < 0
    }
}

struct Frame {
    axes: [usize; 3],
    center: V,
    scaling: V,
}

impl Frame {
    fn new(points: &[V]) -> Self {
        let mut min = [1.0e30_f32; 3];
        let mut max = [-1.0e30_f32; 3];
        for p in points {
            for i in 0..3 {
                if p[i] < min[i] {
                    min[i] = p[i];
                }
                if p[i] > max[i] {
                    max[i] = p[i];
                }
            }
        }
        let extent = sub(max, min);
        // btVector3::minAxis chooses the last tied axis, maxAxis the first.
        let mut high = 0;
        let mut low = 0;
        for i in 1..3 {
            if extent[i] > extent[high] {
                high = i;
            }
            if extent[i] <= extent[low] {
                low = i;
            }
        }
        if low == high {
            low = (high + 1) % 3;
        }
        let mid = 3 - high - low;
        let mut scaling = scale(extent, 1.0 / 10216.0);
        if (mid + 1) % 3 != high {
            scaling = scale(scaling, -1.0);
        }
        Self {
            axes: [mid, high, low],
            center: scale(add(min, max), 0.5),
            scaling,
        }
    }

    fn quantize(&self, points: &[V]) -> Vec<Vertex> {
        let inv = self.scaling.map(|s| if s != 0.0 { 1.0 / s } else { s });
        let mut quantized: Vec<_> = points
            .iter()
            .map(|p| {
                let [x, y, z] = self
                    .axes
                    .map(|i| i64::from(((p[i] - self.center[i]) * inv[i]) as i32));
                Point { x, y, z }
            })
            .collect();
        // Identical points must stay in the array until the recursive split.
        quantized.sort_unstable_by_key(|p| (p.y, p.x, p.z));
        quantized
            .into_iter()
            .enumerate()
            .map(|(i, p)| Vertex {
                p,
                prev: i,
                next: i,
                edge: NONE,
            })
            .collect()
    }
}

struct Vertex {
    p: Point,
    next: usize,
    prev: usize,
    edge: usize,
}

#[derive(Clone, Copy)]
struct Edge {
    target: usize,
    next: usize,
    prev: usize,
    stamp: i32,
    face: usize,
}

struct Hull {
    vertices: Vec<Vertex>,
    edges: Vec<Edge>,
    faces: Vec<Face>,
    cuts: Vec<Cut>,
    nearby: Vec<Vec<usize>>,
    free: usize,
    stamp: i32,
}

// Extremes of a circular, doubly linked projection onto the XY plane.
struct Projection {
    min_xy: usize,
    max_xy: usize,
    min_yx: usize,
    max_yx: usize,
}

impl Projection {
    fn single(v: usize) -> Self {
        Self {
            min_xy: v,
            max_xy: v,
            min_yx: v,
            max_yx: v,
        }
    }
}

impl Hull {
    fn p(&self, i: usize) -> Point {
        self.vertices[i].p
    }
    fn target(&self, e: usize) -> usize {
        self.edges[e].target
    }
    fn end(&self, e: usize) -> Point {
        self.p(self.target(e))
    }

    fn pair(&mut self, from: usize, to: usize) -> usize {
        let base = if self.free == NONE {
            self.edges.len()
        } else {
            let slot = self.free;
            self.free = self.edges[slot].next;
            slot
        };
        for (i, target) in [(base, to), (base + 1, from)] {
            let edge = Edge {
                target,
                next: i,
                prev: i,
                stamp: self.stamp,
                face: NONE,
            };
            if i == self.edges.len() {
                self.edges.push(edge);
            } else {
                self.edges[i] = edge;
            }
        }
        base
    }

    fn segment(&mut self, a: usize, b: usize) {
        let e = self.pair(a, b);
        self.vertices[a].edge = e;
        self.vertices[b].edge = e ^ 1;
    }

    fn link(&mut self, a: usize, b: usize) {
        self.edges[a].next = b;
        self.edges[b].prev = a;
    }

    fn remove(&mut self, e: usize) {
        for id in [e, e ^ 1] {
            let Edge { next, prev, .. } = self.edges[id];
            let source = self.target(id ^ 1);
            if id == next {
                self.vertices[source].edge = NONE;
            } else {
                self.link(prev, next);
                self.vertices[source].edge = next;
            }
        }
        self.edges[e & !1].next = self.free;
        self.free = e & !1;
    }

    fn ring(&self, v: usize) -> impl Iterator<Item = usize> + '_ {
        let start = self.vertices[v].edge;
        std::iter::successors((start != NONE).then_some(start), move |&e| {
            let next = self.edges[e].next;
            (next != start).then_some(next)
        })
    }

    fn build(&mut self, start: usize, end: usize) -> Projection {
        let n = end - start;
        if n <= 2 {
            let mut result = Projection::single(start);
            let b = start + 1;
            if n == 2 && self.p(start) != self.p(b) {
                // Vertices are sorted by (y,x,z). A vertical segment projects
                // to just its lower endpoint.
                if self.p(start).xy() != self.p(b).xy() {
                    self.vertices[start].next = b;
                    self.vertices[start].prev = b;
                    self.vertices[b].next = start;
                    self.vertices[b].prev = start;
                    result.max_yx = b;
                    if self.p(start).xy() < self.p(b).xy() {
                        result.max_xy = b;
                    } else {
                        result.min_xy = b;
                    }
                }
                self.segment(start, b);
            }
            return result;
        }
        let mid = start + n / 2;
        let mut next = mid;
        while next < end && self.p(next) == self.p(mid - 1) {
            next += 1;
        }
        let mut left = self.build(start, mid);
        if next < end {
            let right = self.build(next, end);
            self.stamp -= 1;
            self.merge(&mut left, right);
        }
        left
    }

    fn neighbor(&self, v: usize, forward: bool) -> usize {
        if forward {
            self.vertices[v].next
        } else {
            self.vertices[v].prev
        }
    }

    // Walk to a common supporting line of two projected hulls. Reverse the
    // direction of Y and exchange the roles of the hulls for a leftward span.
    fn tangent(&self, mut a: usize, mut b: usize, lower: bool) -> [usize; 2] {
        let sign = if lower { -1 } else { 1 };
        let dx = (self.p(b).x - self.p(a).x) * sign;
        if dx == 0 {
            for (v, forward, dir) in [(&mut a, lower, -1), (&mut b, !lower, 1)] {
                let start = *v;
                loop {
                    let w = self.neighbor(*v, forward);
                    let d = self.p(w) - self.p(*v);
                    if w == start || d.x != 0 || d.y * dir < 0 {
                        break;
                    }
                    *v = w;
                }
            }
            return [a, b];
        }
        let swap = dx < 0;
        if swap {
            std::mem::swap(&mut a, &mut b);
        }
        let forward = lower != swap;
        let y_sign = if swap { -1 } else { 1 };
        loop {
            let d = self.p(b) - self.p(a);
            let dx = d.x * sign;
            let dy = d.y * y_sign;
            let w = self.neighbor(a, forward);
            let u = self.p(w) - self.p(a);
            let (ux, uy) = (u.x * sign, u.y * y_sign);
            if w != a && uy <= 0 && (ux == 0 || (ux < 0 && uy * dx <= dy * ux)) {
                a = w;
                continue;
            }
            let w = self.neighbor(b, forward);
            let u = self.p(w) - self.p(b);
            let (ux, uy) = (u.x * sign, u.y * y_sign);
            if w != b && dx + ux > 0 && uy < 0 && (ux == 0 || (ux < 0 && uy * dx < dy * ux)) {
                b = w;
                continue;
            }
            break;
        }
        if swap { [b, a] } else { [a, b] }
    }

    fn project(&mut self, left: &mut Projection, mut right: Projection) -> ([usize; 2], bool) {
        let a = left.max_yx;
        let b = right.min_yx;
        if self.p(a).xy() == self.p(b).xy() {
            let prev = self.vertices[b].prev;
            if prev == b {
                let e = self.vertices[b].edge;
                return ([a, if e == NONE { b } else { self.target(e) }], false);
            }
            let next = self.vertices[b].next;
            self.vertices[prev].next = next;
            self.vertices[next].prev = prev;
            if right.min_xy == b {
                right.min_xy = if self.p(next).xy() < self.p(prev).xy() {
                    next
                } else {
                    prev
                };
            }
            if right.max_xy == b {
                right.max_xy = if self.p(next).xy() > self.p(prev).xy() {
                    next
                } else {
                    prev
                };
            }
        }
        let [a, b] = self.tangent(left.max_xy, right.max_xy, false);
        let [c, d] = self.tangent(left.min_xy, right.min_xy, true);
        self.vertices[c].prev = d;
        self.vertices[d].next = c;
        self.vertices[a].next = b;
        self.vertices[b].prev = a;
        if self.p(right.min_xy).x < self.p(left.min_xy).x {
            left.min_xy = right.min_xy;
        }
        if self.p(right.max_xy).x >= self.p(left.max_xy).x {
            left.max_xy = right.max_xy;
        }
        left.max_yx = right.max_yx;
        ([a, b], true)
    }
}

#[derive(PartialEq)]
enum Orientation {
    Cw,
    Ccw,
    Neither,
}

// The two sides of the seam splice new edges in opposite directions.
struct Seam {
    forward: bool,
    previous: usize,
    first: usize,
    head: usize,
    tail: usize,
}

impl Seam {
    fn new(forward: bool) -> Self {
        Self {
            forward,
            previous: NONE,
            first: NONE,
            head: NONE,
            tail: NONE,
        }
    }

    fn link(&self, h: &mut Hull, a: usize, b: usize) {
        if self.forward {
            h.link(a, b);
        } else {
            h.link(b, a);
        }
    }

    fn push(&mut self, h: &mut Hull, e: usize) {
        if self.tail == NONE {
            self.head = e;
        } else {
            self.link(h, self.tail, e);
        }
        self.tail = e;
    }

    fn trim(&self, h: &mut Hull, stop: usize) {
        if self.previous != NONE {
            let mut e = h.step(self.previous, self.forward);
            while e != stop {
                let next = h.step(e, self.forward);
                h.remove(e);
                e = next;
            }
        }
    }

    fn advance(&mut self, h: &mut Hull, minimum: usize, selected: usize) {
        self.trim(h, minimum);
        if self.tail != NONE {
            let before = if self.previous == NONE {
                self.first = self.head;
                h.step(minimum, !self.forward)
            } else {
                self.previous
            };
            self.link(h, before, self.head);
            self.link(h, self.tail, minimum);
            self.head = NONE;
            self.tail = NONE;
        } else if self.previous == NONE {
            self.first = minimum;
        }
        self.previous = selected ^ 1;
    }

    fn finish(&self, h: &mut Hull, v: usize) {
        if self.previous == NONE {
            self.link(h, self.tail, self.head);
            h.vertices[v].edge = self.tail;
        } else {
            self.trim(h, self.first);
            if self.tail != NONE {
                self.link(h, self.previous, self.head);
                self.link(h, self.tail, self.first);
            }
        }
    }
}

impl Hull {
    fn step(&self, e: usize, forward: bool) -> usize {
        if forward {
            self.edges[e].next
        } else {
            self.edges[e].prev
        }
    }

    fn orientation(&self, prev: usize, next: usize, s: Point, t: Point) -> Orientation {
        if self.edges[prev].next == next {
            if self.edges[prev].prev == next {
                let origin = self.end(next ^ 1);
                let m = (self.end(prev) - origin).cross(self.end(next) - origin);
                if t.cross(s).dot(m) <= 0 {
                    return Orientation::Cw;
                }
            }
            Orientation::Ccw
        } else if self.edges[prev].prev == next {
            Orientation::Cw
        } else {
            Orientation::Neither
        }
    }

    fn angle(&self, ccw: bool, v: usize, s: Point, normal: Point, perp: Point) -> (usize, Ratio) {
        let mut best = NONE;
        let mut value = Ratio(0, 0);
        for e in self.ring(v) {
            if self.edges[e].stamp <= self.stamp {
                continue;
            }
            let d = self.end(e) - self.p(v);
            let cot = Ratio::new(d.dot(perp), d.dot(normal));
            if cot.0 == 0 && cot.1 == 0 {
                continue;
            }
            let cmp = cot.compare(value);
            if best == NONE
                || cmp.is_lt()
                || (cmp.is_eq() && ccw == (self.orientation(best, e, s, d) == Orientation::Ccw))
            {
                best = e;
                value = cot;
            }
        }
        (best, value)
    }

    fn coplanar(&self, vertices: [usize; 2], start: [usize; 2]) -> [usize; 2] {
        let mut edges = start;
        let mut ends = vertices.map(|v| self.p(v));
        let s = ends[1] - ends[0];
        let normal =
            (self.end(if start[0] != NONE { start[0] } else { start[1] }) - ends[0]).cross(s);
        let dist = ends[0].dot(normal);
        let perp = s.cross(normal);
        for i in 0..2 {
            if edges[i] == NONE {
                continue;
            }
            ends[i] = self.end(edges[i]);
            loop {
                let e = self.step(edges[i] ^ 1, i == 1);
                let p = self.end(e);
                if p.dot(normal) < dist
                    || self.edges[e].stamp == self.stamp
                    || p.dot(perp) <= ends[i].dot(perp)
                {
                    break;
                }
                ends[i] = p;
                edges[i] = e;
            }
        }
        // Reflect across the supporting line for the opposite sign of dx.
        let dx = (ends[1] - ends[0]).dot(perp);
        if dx == 0 {
            return edges;
        }
        let i = usize::from(dx < 0);
        let j = 1 - i;
        let sign = dx.signum();
        loop {
            let d = ends[j] - ends[i];
            let slope = Ratio::new(d.dot(s) * sign, d.dot(perp));
            if edges[i] != NONE {
                let e = self.step(edges[i], i == 0) ^ 1;
                if self.edges[e].stamp > self.stamp {
                    let u = self.end(e) - ends[i];
                    let (x, y) = (u.dot(perp), u.dot(s) * sign);
                    if (x == 0 && y < 0) || (x < 0 && !Ratio::new(y, x).compare(slope).is_lt()) {
                        ends[i] = self.end(e);
                        edges[i] = if edges[i] == start[i] { NONE } else { e };
                        continue;
                    }
                }
            }
            if edges[j] != NONE {
                let e = self.step(edges[j] ^ 1, j == 1);
                if self.edges[e].stamp > self.stamp {
                    let u = self.end(e) - ends[j];
                    let (x, y) = (u.dot(perp), u.dot(s) * sign);
                    if u.dot(normal) == 0
                        && (self.end(e) - ends[i]).dot(perp) > 0
                        && ((x == 0 && y < 0) || (x < 0 && Ratio::new(y, x).compare(slope).is_gt()))
                    {
                        ends[j] = self.end(e);
                        edges[j] = e;
                        continue;
                    }
                }
            }
            return edges;
        }
    }

    fn adjust_start(&self, c: &mut [usize; 2]) {
        let s = self.p(c[1]) - self.p(c[0]);
        let down = Point { x: 0, y: 0, z: -1 };
        let normal = down.cross(s);
        let perp = s.cross(normal);
        let mut start = [NONE; 2];
        for (i, wanted) in [Orientation::Cw, Orientation::Ccw].into_iter().enumerate() {
            for e in self.ring(c[i]) {
                let u = self.end(e) - self.p(c[i]);
                if u.dot(normal) == 0
                    && u.dot(perp) > 0
                    && (start[i] == NONE || self.orientation(start[i], e, s, down) == wanted)
                {
                    start[i] = e;
                }
            }
        }
        if start != [NONE; 2] {
            for (i, e) in self.coplanar(*c, start).into_iter().enumerate() {
                if e != NONE {
                    c[i] = self.target(e);
                }
            }
        }
    }

    fn merge(&mut self, left: &mut Projection, right: Projection) {
        let (mut c, projected) = self.project(left, right);
        let mut prev = if projected {
            self.adjust_start(&mut c);
            let mut p = self.p(c[1]);
            p.z += 1;
            p
        } else {
            let mut p = self.p(c[1]);
            p.x += 1;
            p
        };
        let first = c;
        let mut seam = [Seam::new(false), Seam::new(true)];
        let mut first_run = true;
        loop {
            let s = self.p(c[1]) - self.p(c[0]);
            let normal = (prev - self.p(c[0])).cross(s);
            let perp = s.cross(normal);
            let (e0, cot0) = self.angle(false, c[0], s, normal, perp);
            let (e1, cot1) = self.angle(true, c[1], s, normal, perp);
            if e0 == NONE && e1 == NONE {
                self.segment(c[0], c[1]);
                return;
            }
            let cmp = if e0 == NONE {
                Ordering::Greater
            } else if e1 == NONE {
                Ordering::Less
            } else {
                cot0.compare(cot1)
            };
            let cot = if cmp.is_lt() { cot0 } else { cot1 };
            if first_run || !cot.negative_infinity() {
                let pair = self.pair(c[0], c[1]);
                seam[0].push(self, pair);
                seam[1].push(self, pair ^ 1);
            }
            let minimum = [e0, e1];
            let selected = if cmp.is_eq() {
                self.coplanar(c, minimum)
            } else {
                minimum
            };
            // When both hulls advance, the left point becomes the reference
            // for the following comparison, so advance the right side first.
            for (i, advance) in [(1, !cmp.is_lt()), (0, !cmp.is_gt())] {
                if advance && selected[i] != NONE {
                    seam[i].advance(self, minimum[i], selected[i]);
                    prev = self.p(c[i]);
                    c[i] = self.target(selected[i]);
                }
            }
            if c == first {
                seam[0].finish(self, c[0]);
                seam[1].finish(self, c[1]);
                return;
            }
            first_run = false;
        }
    }
}

// Positive shrink is a sequence of exact plane cuts. Keep the fractional
// vertices until publication, including the sign of each determinant.
#[derive(Clone, Copy)]
struct Cut {
    n: [i128; 3],
    d: i128,
}

// Int128::toScalar rounds each half before adding the low word.
fn scalar128(x: i128) -> f32 {
    let v = x.unsigned_abs();
    let value = (v >> 64) as f32 * 18_446_744_073_709_551_616.0 + (v as u64) as f32;
    if x < 0 { -value } else { value }
}

impl Cut {
    fn value(self) -> V {
        self.n.map(|n| scalar128(n) / scalar128(self.d))
    }
}

#[derive(Clone, Copy)]
struct ProjectionValue(i128, i128);

impl ProjectionValue {
    fn compare(self, other: Self) -> Ordering {
        // Compare both unsigned 256-bit cross products, high words first.
        let product = |a: i128, b: i128| {
            let (lo, hi) = a.unsigned_abs().carrying_mul(b.unsigned_abs(), 0);
            (hi, lo)
        };
        let sign = self.0.signum() * self.1.signum();
        let cmp = sign.cmp(&(other.0.signum() * other.1.signum()));
        if !cmp.is_eq() || sign == 0 {
            return cmp;
        }
        let cmp = product(self.0, other.1).cmp(&product(other.0, self.1));
        if sign < 0 { cmp.reverse() } else { cmp }
    }
}

#[derive(Clone, Copy)]
struct Face {
    origin: Point,
    a: Point,
    b: Point,
    near: usize,
}

impl Face {
    fn normal(self) -> Point {
        self.a.cross(self.b)
    }

    fn unit(self, frame: &Frame) -> V {
        let world = |p: Point| frame.vector(p.values());
        let n = cross(world(self.a), world(self.b));
        scale(n, 1.0 / scalar::sqrt(dot(n, n)))
    }
}

impl Point {
    fn components(self) -> [i64; 3] {
        [self.x, self.y, self.z]
    }
    fn values(self) -> V {
        self.components().map(|c| c as f32)
    }
}

impl Frame {
    fn permute(&self, v: V) -> V {
        let mut out = [0.; 3];
        for (i, j) in self.axes.into_iter().enumerate() {
            out[j] = v[i];
        }
        out
    }

    fn vector(&self, v: V) -> V {
        let p = self.permute(v);
        from_fn(|i| p[i] * self.scaling[i])
    }
}

impl Hull {
    fn cut(&self, v: usize) -> Option<Cut> {
        // New vertices are appended, preserving the source vertex indices.
        let count = self.vertices.len() - self.cuts.len();
        v.checked_sub(count).map(|i| self.cuts[i])
    }

    fn projection(&self, v: usize, axis: Point) -> ProjectionValue {
        if let Some(Cut { n: [x, y, z], d }) = self.cut(v) {
            ProjectionValue(
                x * i128::from(axis.x) + y * i128::from(axis.y) + z * i128::from(axis.z),
                d,
            )
        } else {
            ProjectionValue(i128::from(self.p(v).dot(axis)), 1)
        }
    }

    fn collect_faces(&mut self, root: usize, frame: &Frame) -> Option<V> {
        let mut stack = vec![root];
        let mut visited = vec![false; self.vertices.len()];
        self.nearby.resize_with(self.vertices.len(), Vec::new);
        visited[root] = true;
        let origin = self.p(root);
        let mut center = [0_i128; 3];
        let mut volume = 0_i128;
        while let Some(v) = stack.pop() {
            let start = self.vertices[v].edge;
            if start == NONE {
                continue;
            }
            let mut e = start;
            loop {
                let target = self.target(e);
                if !visited[target] {
                    stack.push(target);
                    visited[target] = true;
                }
                if self.edges[e].face == NONE {
                    let p = self.p(target);
                    let id = self.faces.len();
                    self.faces.push(Face {
                        origin: p,
                        a: self.end(self.edges[e ^ 1].prev) - p,
                        b: self.p(v) - p,
                        near: target,
                    });
                    self.nearby[target].push(id);
                    let mut f = e;
                    let (mut a, mut b) = (NONE, NONE);
                    loop {
                        if a != NONE {
                            let [v0, v1, v2] = [v, a, b].map(|i| self.p(i));
                            let vol = (v0 - origin).dot((v1 - origin).cross(v2 - origin));
                            volume += i128::from(vol);
                            let coord = [v0, v1, v2, origin].map(Point::components);
                            for i in 0..3 {
                                center[i] += i128::from(vol)
                                    * i128::from(coord.iter().map(|p| p[i]).sum::<i64>());
                            }
                        }
                        self.edges[f].face = id;
                        a = b;
                        b = self.target(f);
                        f = self.edges[f ^ 1].prev;
                        if f == e {
                            break;
                        }
                    }
                }
                e = self.edges[e].next;
                if e == start {
                    break;
                }
            }
        }
        if volume <= 0 {
            return None;
        }
        let center = scale(
            frame.permute(center.map(scalar128)),
            1.0 / (4.0 * scalar128(volume)),
        );
        Some(from_fn(|i| center[i] * frame.scaling[i]))
    }

    fn shrink(&mut self, root: &mut usize, frame: &Frame, mut amount: f32, clamp: f32) -> f32 {
        let Some(center) = self.collect_faces(*root, frame) else {
            return 0.0;
        };
        if clamp > 0.0 {
            let mut min = f32::MAX;
            for face in &self.faces {
                let normal = face.unit(frame);
                let dist = dot(normal, sub(frame.vector(face.origin.values()), center));
                if dist < min {
                    min = dist;
                }
            }
            if min <= 0.0 {
                return 0.0;
            }
            amount = amount.min(min * clamp);
        }
        // Preserve Bullet's seeded face permutation, including 32-bit overflow.
        let mut order: Vec<_> = (0..self.faces.len()).collect();
        let mut seed = 243703_u32;
        let n = order.len();
        for i in 0..n {
            order.swap(i, seed as usize % n);
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        }
        for id in order {
            if !self.shift(root, frame, id, amount) {
                return -amount;
            }
        }
        amount
    }

    // Walk along adjacent edges toward the plane. The returned half-edge
    // always points from inside to outside or exactly onto the plane.
    fn intersection(
        &self,
        near: usize,
        axis: Point,
        plane: ProjectionValue,
    ) -> Result<(usize, Ordering), bool> {
        let mut start = self.vertices[near].edge;
        let mut best = self.projection(near, axis);
        let mut cmp = best.compare(plane);
        let descending = !cmp.is_lt();
        let mut e = start;
        loop {
            let p = self.projection(self.target(e), axis);
            let change = p.compare(best);
            if (descending && change.is_lt()) || (!descending && change.is_gt()) {
                let next = p.compare(plane);
                if descending && next.is_lt() {
                    return Ok((e ^ 1, cmp));
                }
                if !descending && !next.is_lt() {
                    return Ok((e, next));
                }
                best = p;
                cmp = next;
                e ^= 1;
                start = e;
            }
            e = self.edges[e].prev;
            if e == start {
                return Err(!descending);
            }
        }
    }

    // Intersect the shifted plane with the two original faces bordering
    // this half-edge. The 2x2 determinant is shared by all three coordinates.
    fn cut_edge(&mut self, e: usize, face: Face, origin: Point, stack: &mut Vec<usize>) {
        let removed = self.target(e);
        let reverse = e ^ 1;
        let Edge { prev, next, .. } = self.edges[reverse];
        if prev == reverse {
            self.vertices[removed].edge = NONE;
        } else {
            self.vertices[removed].edge = prev;
            self.link(prev, next);
            self.link(reverse, reverse);
        }

        let [f0, f1] = [e, reverse].map(|i| self.faces[self.edges[i].face]);
        let (n0, n1) = (f0.normal(), f1.normal());
        let m00 = i128::from(face.a.dot(n0));
        let m01 = i128::from(face.b.dot(n0));
        let m10 = i128::from(face.a.dot(n1));
        let m11 = i128::from(face.b.dot(n1));
        let r0 = i128::from((f0.origin - origin).dot(n0));
        let r1 = i128::from((f1.origin - origin).dot(n1));
        let d = m00 * m11 - m01 * m10;
        let [a, b, o] = [face.a, face.b, origin].map(Point::components);
        let n = from_fn(|i| {
            i128::from(a[i]) * (r0 * m11 - r1 * m01)
                + i128::from(b[i]) * (r1 * m00 - r0 * m10)
                + d * i128::from(o[i])
        });
        let cut = Cut { n, d };
        let [x, y, z] = cut.value().map(|v| i64::from(v as i32));
        let v = self.vertices.len();
        self.vertices.push(Vertex {
            p: Point { x, y, z },
            edge: reverse,
            prev: v,
            next: v,
        });
        self.nearby.push(Vec::new());
        self.cuts.push(cut);
        self.edges[e].target = v;
        stack.extend([v, removed, NONE]);
    }

    fn trim_cut(&mut self, start: usize, end: usize, stack: &mut Vec<usize>) {
        if start == end {
            return;
        }
        stack.push(self.target(end ^ 1));
        while self.edges[start].next != end {
            let e = self.edges[start].next;
            let removed = self.target(e);
            self.remove(e);
            stack.push(removed);
        }
        stack.push(NONE);
    }

    fn discard(&mut self, mut stack: Vec<usize>) {
        // Each sequence consists of a retained vertex, removed vertices and a
        // sentinel. Transfer face search origins before deleting their edges.
        let mut pos = 0;
        while pos < stack.len() {
            let keep = stack[pos];
            pos += 1;
            let mut deeper = false;
            while stack[pos] != NONE {
                let removed = stack[pos];
                pos += 1;
                for face in std::mem::take(&mut self.nearby[removed]) {
                    self.faces[face].near = keep;
                    self.nearby[keep].push(face);
                }
                while self.vertices[removed].edge != NONE {
                    if !deeper {
                        stack.push(keep);
                        deeper = true;
                    }
                    let e = self.vertices[removed].edge;
                    stack.push(self.target(e));
                    self.remove(e);
                }
            }
            pos += 1;
            if deeper {
                stack.push(NONE);
            }
        }
    }

    fn shift(&mut self, root: &mut usize, frame: &Frame, id: usize, amount: f32) -> bool {
        let face = self.faces[id];
        let shift = scale(face.unit(frame), -amount);
        let [x, y, z] = frame.axes.map(|i| {
            let s = frame.scaling[i];
            i64::from((if s != 0.0 { shift[i] / s } else { shift[i] }) as i32)
        });
        if [x, y, z] == [0; 3] {
            return true;
        }
        let axis = face.normal();
        let origin = Point {
            x: face.origin.x + x,
            y: face.origin.y + y,
            z: face.origin.z + z,
        };
        let dist = origin.dot(axis);
        if dist >= face.origin.dot(axis) {
            return false;
        }
        let plane = ProjectionValue(i128::from(dist), 1);
        let (mut hit, mut cmp) = match self.intersection(face.near, axis, plane) {
            Ok(hit) => hit,
            Err(contained) => return contained,
        };
        if cmp.is_eq() {
            let mut e = self.edges[hit ^ 1].next;
            while !self.projection(self.target(e), axis).compare(plane).is_gt() {
                e = self.edges[e].next;
                if e == hit ^ 1 {
                    return true;
                }
            }
        }

        let mut stack = Vec::new();
        let mut first = NONE;
        let mut first_edge = NONE;
        let mut rim = NONE;
        loop {
            if cmp.is_eq() {
                let start = self.edges[hit ^ 1].next;
                let mut e = start;
                while self.projection(self.target(e), axis).compare(plane).is_lt() {
                    hit = e ^ 1;
                    e = self.edges[e].next;
                    if e == start {
                        return true;
                    }
                }
            }
            if first == NONE {
                first = hit;
            } else if first == hit {
                break;
            }

            let was_on = cmp.is_eq();
            let prev = hit;
            let previous_rim = rim;
            let mut e = hit ^ 1;
            loop {
                e = self.edges[e ^ 1].prev;
                cmp = self.projection(self.target(e), axis).compare(plane);
                if !cmp.is_lt() {
                    hit = e;
                    break;
                }
            }
            if cmp.is_gt() {
                self.cut_edge(hit, face, origin, &mut stack);
            }

            let adjacent = self.edges[prev ^ 1].next;
            if cmp.is_gt() || !was_on || self.target(adjacent) != self.target(hit) {
                rim = self.pair(self.target(prev), self.target(hit));
                if was_on {
                    self.link(rim, adjacent);
                }
                if was_on || previous_rim != NONE {
                    self.link(prev ^ 1, rim);
                }
                if cmp.is_eq() {
                    self.link(self.edges[hit ^ 1].prev, rim ^ 1);
                }
                self.link(rim ^ 1, hit ^ 1);
            } else {
                rim = adjacent;
            }
            if previous_rim != NONE {
                if !was_on {
                    self.link(rim, previous_rim ^ 1);
                } else {
                    self.trim_cut(rim, previous_rim ^ 1, &mut stack);
                }
            }
            self.edges[rim].face = id;
            self.edges[rim ^ 1].face = self.edges[hit].face;
            if first_edge == NONE {
                first_edge = rim;
            }
        }

        if cmp.is_gt() {
            self.edges[first_edge ^ 1].target = self.target(rim);
            self.link(first ^ 1, first_edge);
            self.link(first_edge, rim ^ 1);
        } else {
            self.trim_cut(first_edge, rim ^ 1, &mut stack);
        }
        *root = stack[0];
        self.discard(stack);
        self.faces[id].origin = origin;
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct OutputEdge {
    next: i32,
    reverse: i32,
    target: i32,
}

#[derive(Default)]
struct Output {
    vertices: Vec<Vector>,
    edges: Vec<OutputEdge>,
    faces: Vec<i32>,
}

impl Hull {
    fn output(&self, frame: &Frame, root: usize) -> Output {
        let mut out = Output::default();
        let mut vertices = vec![root];
        let mut ids = vec![NONE; self.vertices.len()];
        ids[root] = 0;
        let mut copies = vec![NONE; self.edges.len()];
        let mut index = 0;
        while index < vertices.len() {
            let v = vertices[index];
            let p = self.cut(v).map_or_else(|| self.p(v).values(), Cut::value);
            out.vertices
                .push(Vector::new(add(frame.vector(p), frame.center)));
            let mut first = NONE;
            let mut previous = NONE;
            for e in self.ring(v) {
                if copies[e] == NONE {
                    let target = self.target(e);
                    if ids[target] == NONE {
                        ids[target] = vertices.len();
                        vertices.push(target);
                    }
                    copies[e] = out.edges.len();
                    copies[e ^ 1] = out.edges.len() + 1;
                    out.edges.push(OutputEdge {
                        next: 0,
                        reverse: 1,
                        target: ids[target] as i32,
                    });
                    out.edges.push(OutputEdge {
                        next: 0,
                        reverse: -1,
                        target: index as i32,
                    });
                }
                let current = copies[e];
                if previous == NONE {
                    first = current;
                } else {
                    out.edges[current].next = previous as i32 - current as i32;
                }
                previous = current;
            }
            if first != NONE {
                out.edges[first].next = previous as i32 - first as i32;
            }
            index += 1;
        }
        for v in vertices {
            for e in self.ring(v) {
                if copies[e] != NONE {
                    out.faces.push(copies[e] as i32);
                    let mut f = e;
                    loop {
                        copies[f] = NONE;
                        f = self.edges[f ^ 1].prev;
                        if f == e {
                            break;
                        }
                    }
                }
            }
        }
        out
    }
}

#[cfg(not(feature = "game"))]
pub(super) fn hull_vertices(points: &[V]) -> Vec<Vector> {
    compute(points, 0., 0.).0.vertices
}

fn compute(points: &[V], shrink: f32, clamp: f32) -> (Output, f32) {
    if points.is_empty() {
        return (Output::default(), 0.0);
    }
    let frame = Frame::new(points);
    let mut hull = Hull {
        vertices: frame.quantize(points),
        edges: Vec::new(),
        faces: Vec::new(),
        cuts: Vec::new(),
        nearby: Vec::new(),
        free: NONE,
        stamp: -3,
    };
    let mut root = hull.build(0, points.len()).min_xy;
    let shift = if shrink > 0.0 {
        hull.shrink(&mut root, &frame, shrink, clamp)
    } else {
        0.0
    };
    if shift < 0.0 {
        (Output::default(), shift)
    } else {
        (hull.output(&frame, root), shift)
    }
}

// Altered btPolyhedralConvexShape::initializePolyhedralFeatures from Bullet
// 2.89, copyright (c) 2003-2009 Erwin Coumans. See BULLET-LICENSE.txt.
// Build a polygon for every counter-clockwise half-edge loop, without
// triangulating it. SAT uses the original edge and face order on equal depths.
struct Feature {
    indices: Vec<i32>,
    plane: [f32; 4],
}

impl Output {
    fn feature(&self, start: i32) -> Option<Feature> {
        let mut current = start as usize;
        let mut indices = Vec::new();
        loop {
            let edge = self.edges[current];
            let opposite = current.wrapping_add_signed(edge.reverse as isize);
            let reverse = self.edges[opposite];
            indices.push(reverse.target);
            current = opposite.wrapping_add_signed(reverse.next as isize);
            if current == start as usize {
                break;
            }
        }
        // The native implementation accesses two uninitialized directions
        // when handed a point or line. Neither can supply SAT face normals.
        if indices.len() < 3 {
            return None;
        }
        let point = |i: i32| self.vertices[i as usize].xyz;
        let unit = |d| {
            let length2 = dot(d, d);
            (length2 > 0.).then(|| scale(d, 1. / length2.sqrt()))
        };
        let a = unit(sub(point(indices[1]), point(indices[0])))?;
        let b = unit(sub(point(indices[2]), point(indices[1])))?;
        let normal = unit(cross(a, b))?;
        let mut distance = 1e30_f32;
        for &index in &indices {
            let candidate = dot(point(index), normal);
            if distance > candidate {
                distance = candidate;
            }
        }
        let [x, y, z] = normal;
        Some(Feature {
            indices,
            plane: [x, y, z, -distance],
        })
    }
}

// The callbacks borrow the native virtual shape and publish complete arrays
// into a fresh btConvexPolyhedron. No native pointers outlive this invocation.
#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_hull_features(
    shape: *const c_void,
    count: i32,
    get: extern "C" fn(*const c_void, i32, &mut Vector),
    shift: bool,
    margin: f32,
    destination: *mut c_void,
    vertices: extern "C" fn(*mut c_void, *const Vector, i32),
    face: extern "C" fn(*mut c_void, *const i32, i32, &[f32; 4]),
) -> bool {
    if count < 3 {
        return false;
    }
    let mut points = vec![Vector::new([0.; 3]); count as usize];
    for (index, point) in points.iter_mut().enumerate() {
        get(shape, index as i32, point);
        if !point.xyz.into_iter().all(f32::is_finite) {
            return false;
        }
    }
    let coordinates = if shift {
        super::geometry::offset_vertices(&points, margin)
    } else {
        points.into_iter().map(|v| v.xyz).collect()
    };
    let (hull, _) = compute(&coordinates, 0., 0.);
    if hull.faces.is_empty() {
        return false;
    }
    vertices(
        destination,
        hull.vertices.as_ptr(),
        hull.vertices.len() as i32,
    );
    for &start in &hull.faces {
        let Some(polygon) = hull.feature(start) else {
            return false;
        };
        face(
            destination,
            polygon.indices.as_ptr(),
            polygon.indices.len() as i32,
            &polygon.plane,
        );
    }
    true
}

type Publish =
    extern "C" fn(*mut c_void, *const Vector, i32, *const OutputEdge, i32, *const i32, i32);

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_hull_compute(
    coords: *const u8,
    doubles: i32,
    stride: i32,
    count: i32,
    shrink: f32,
    clamp: f32,
    object: *mut c_void,
    publish: Publish,
) -> f32 {
    // The native buffer may be strided and need not start on a vector boundary.
    let points: Vec<V> = (0..count)
        .map(|i| unsafe {
            let row = coords.offset(i as isize * stride as isize);
            if doubles != 0 {
                row.cast::<[f64; 3]>().read_unaligned().map(|x| x as f32)
            } else {
                row.cast::<V>().read_unaligned()
            }
        })
        .collect();
    let (out, shift) = compute(&points, shrink, clamp);
    publish(
        object,
        out.vertices.as_ptr(),
        out.vertices.len() as i32,
        out.edges.as_ptr(),
        out.edges.len() as i32,
        out.faces.as_ptr(),
        out.faces.len() as i32,
    );
    shift
}

// Publish the native half-edge layout directly. The integer hull and exact
// projected seam arithmetic live above. No second construction pass.
#[cfg(not(feature = "game"))]
#[repr(C)]
struct Computer {
    vertices: super::bullet_array::Array<Vector>,
    edges: super::bullet_array::Array<OutputEdge>,
    faces: super::bullet_array::Array<i32>,
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN20btConvexHullComputer7computeEPKvbiiff")]
unsafe extern "C" fn hull_compute(
    object: *mut Computer,
    coords: *const u8,
    doubles: bool,
    stride: i32,
    count: i32,
    shrink: f32,
    clamp: f32,
) -> f32 {
    extern "C" fn publish(
        target: *mut c_void,
        v: *const Vector,
        nv: i32,
        e: *const OutputEdge,
        ne: i32,
        f: *const i32,
        nf: i32,
    ) {
        unsafe {
            let out = &mut *target.cast::<Computer>();
            out.vertices.replace(v, nv);
            out.edges.replace(e, ne);
            out.faces.replace(f, nf);
        }
    }
    unsafe {
        lich_hull_compute(
            coords,
            doubles.into(),
            stride,
            count,
            shrink,
            clamp,
            object.cast(),
            publish,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected coordinates and traversal order from the supplied 2.89 library.
    fn cube() -> Vec<V> {
        let mut points: Vec<V> = (0..8)
            .map(|i| from_fn(|axis| if i & (1 << axis) == 0 { -1. } else { 1. }))
            .collect();
        points.extend([points[1], [0.; 3], [1., 1., 0.]]);
        points
    }

    #[test]
    fn faces_follow_half_edges_and_shift_planes_before_hulling() {
        for amount in [0., 0.125] {
            let points: Vec<_> = cube().into_iter().take(8).map(Vector::new).collect();
            let vertices = super::super::geometry::offset_vertices(&points, amount);
            let (hull, _) = compute(&vertices, 0., 0.);
            assert_eq!(hull.faces.len(), 6);
            for &start in &hull.faces {
                let face = hull.feature(start).unwrap();
                assert_eq!(face.indices.len(), 4);
                assert_eq!(face.plane[3], -(1. + amount));
                let [x, y, z, w] = face.plane;
                for (i, point) in hull.vertices.iter().enumerate() {
                    let d = dot([x, y, z], point.xyz) + w;
                    assert_eq!(face.indices.contains(&(i as i32)), d == 0.);
                    assert!(d <= 0.);
                }
            }
        }
        let (line, _) = compute(&[[0.; 3], [1.; 3], [2.; 3]], 0., 0.);
        for start in &line.faces {
            assert!(line.feature(*start).is_none());
        }
    }

    #[test]
    fn cube_discards_duplicates_and_interior_points_without_triangulating_faces() {
        let (out, shift) = compute(&cube(), 0., 0.);
        assert_eq!(shift, 0.);
        assert_eq!(out.vertices.len(), 8);
        assert_eq!(out.vertices[0].xyz, [1.; 3]);
        assert_eq!(out.faces, [0, 2, 4, 6, 10, 14]);
        assert_eq!(
            out.edges
                .iter()
                .map(|e| [e.next, e.target])
                .collect::<Vec<_>>(),
            [
                [4, 1],
                [7, 0],
                [-2, 2],
                [9, 0],
                [-2, 3],
                [11, 0],
                [-5, 4],
                [11, 1],
                [-2, 5],
                [2, 1],
                [-7, 5],
                [9, 2],
                [-2, 6],
                [2, 2],
                [-9, 6],
                [7, 3],
                [-2, 4],
                [-10, 3],
                [-1, 7],
                [2, 4],
                [-11, 7],
                [2, 5],
                [-9, 7],
                [-4, 6],
            ]
        );
        for &first in &out.faces {
            let mut edge = first;
            for corner in 0..4 {
                edge += out.edges[edge as usize].reverse;
                edge += out.edges[edge as usize].next;
                assert_eq!(edge == first, corner == 3);
            }
        }
    }

    #[test]
    fn degenerate_hulls_keep_bullets_point_segment_and_sheet_topology() {
        let (empty, _) = compute(&[], 1., 0.);
        assert!(empty.vertices.is_empty());
        let (point, _) = compute(&[[1., 1., 2.]; 2], 0.25, 0.);
        assert_eq!(point.vertices.len(), 1);
        assert!(point.edges.is_empty() && point.faces.is_empty());
        let (line, shift) = compute(&[[1.; 3], [5.; 3], [2.; 3]], 0.25, 0.);
        assert_eq!(shift, 0.);
        assert_eq!(line.vertices[0].xyz, [5.; 3]);
        assert_eq!(line.vertices[1].xyz, [1.; 3]);
        assert_eq!(line.edges.len(), 2);
        assert_eq!(line.faces, [0]);
        let (sheet, shift) = compute(
            &[
                [0.; 3],
                [1., 0., 0.],
                [1., 1., 0.],
                [0., 1., 0.],
                [0.5, 0.5, 0.],
            ],
            0.25,
            0.,
        );
        assert_eq!(shift, 0.);
        assert_eq!(sheet.vertices.len(), 4);
        assert_eq!(sheet.edges.len(), 8);
        assert_eq!(sheet.faces, [0, 2]);
    }

    #[test]
    fn clamp_limits_inward_motion_and_over_shrink_clears_every_output() {
        let (out, shift) = compute(&cube(), 4., 0.5);
        assert_eq!(shift, 0.5);
        assert_eq!(out.faces, [0, 2, 4, 6, 10, 16]);
        assert_eq!(
            out.vertices[0].xyz.map(f32::to_bits),
            [0xbf000001, 0x3f000001, 0x3f000001]
        );
        let (empty, shift) = compute(&cube(), 4., 0.);
        assert_eq!(shift, -4.);
        assert!(empty.vertices.is_empty() && empty.edges.is_empty() && empty.faces.is_empty());
    }

    #[test]
    fn oblique_plane_cuts_keep_fractional_coordinates_until_publication() {
        let (out, shift) = compute(
            &[
                [-2., -1., 3.],
                [3., -1., 0.],
                [1., 2., -1.],
                [-1., -1., -2.],
            ],
            0.135,
            0.,
        );
        assert_eq!(shift, 0.135);
        assert_eq!(out.faces, [0, 2, 4, 6]);
        assert_eq!(
            out.vertices
                .iter()
                .map(|p| p.xyz.map(f32::to_bits))
                .collect::<Vec<_>>(),
            [
                [0xbfd0bfa6, 0xbf5d7e82, 0x401f9e10],
                [0xbf488f8a, 0xbf5d7e82, 0xbfdee4ea],
                [0x4026b0b2, 0xbf5d7e82, 0xbd4057d0],
                [0x3f68fe74, 0x3fd687c7, 0xbf64da12],
            ]
        );
    }
}
