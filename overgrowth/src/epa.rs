/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2008 Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the
use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
claim that you wrote the original software. If you use this software in a
product, an acknowledgment in the product documentation would be appreciated
but is not required.
2. Altered source versions must be plainly marked as such, and must not be
misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

/*
GJK-EPA collision solver by Nathanael Presson, 2008
*/
/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2006 Erwin Coumans  http://continuousphysics.com/Bullet/

EPA Copyright (c) Ricardo Padrela 2006

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Altered version of Bullet 2.89 btGjkEpa2.cpp and
//! btGjkEpaPenetrationDepthSolver.cpp. Shapes stay native. The simplex,
//! expanding polytope and witness calculations use fixed Rust storage.

use super::dynamics::{Matrix, Transform, V, add, apply, multiply, rows, scale, transpose};
use crate::collision::{cross, dot, sub};

const ZERO: V = [0.0; 3];
const X: V = [1.0, 0.0, 0.0];
const Y: V = [0.0, 1.0, 0.0];
const Z: V = [0.0, 0.0, 1.0];
const GJK_EPS: f32 = 0.0001;
const EPA_EPS: f32 = 0.0001;
const PLANE_EPS: f32 = 0.00001;
const MAX_VERTICES: usize = 128;
const MAX_FACES: usize = 2 * MAX_VERTICES;

fn neg(v: V) -> V {
    v.map(|x| -x)
}
fn length2(v: V) -> f32 {
    dot(v, v)
}
fn length(v: V) -> f32 {
    length2(v).sqrt()
}
fn divide(v: V, d: f32) -> V {
    scale(v, 1.0 / d)
}
fn determinant([x, y, z]: V, [p, q, r]: V, [a, b, c]: V) -> f32 {
    y * r * a + z * p * b - x * r * b - y * p * c + x * q * c - z * q * a
}

trait Support {
    fn sample(&self, side: usize, direction: V, margins: bool) -> V;
}

// Both shape supports are expressed in the coordinate space of shape A.
struct Pair<S> {
    shapes: S,
    world: Transform,
    to_b: Matrix,
    to_a: Matrix,
    offset: V,
    margins: bool,
}

impl<S: Support> Pair<S> {
    fn new(shapes: S, a: &Transform, b: &Transform) -> Self {
        let ma = rows(&a.basis);
        let mb = rows(&b.basis);
        Self {
            shapes,
            world: *a,
            to_b: multiply(transpose(mb), ma),
            to_a: multiply(transpose(ma), mb),
            offset: apply(transpose(ma), sub(b.origin.xyz, a.origin.xyz)),
            margins: false,
        }
    }
    fn world_point(&self, p: V) -> V {
        add(apply(rows(&self.world.basis), p), self.world.origin.xyz)
    }
    fn first(&self, d: V) -> V {
        self.shapes.sample(0, d, self.margins)
    }
    fn second(&self, d: V) -> V {
        let out = self.shapes.sample(1, apply(self.to_b, d), self.margins);
        add(apply(self.to_a, out), self.offset)
    }
    fn vertex(&self, direction: V) -> Vertex {
        let d = divide(direction, length(direction));
        Vertex {
            d,
            w: sub(self.first(d), self.second(neg(d))),
        }
    }
}

#[derive(Copy, Clone, Default)]
struct Vertex {
    d: V,
    w: V,
}

#[derive(Default)]
struct Simplex {
    vertices: [Vertex; 4],
    weights: [f32; 4],
    rank: usize,
}

#[derive(Copy, Clone)]
struct Projection {
    squared: f32,
    weights: [f32; 4],
    mask: u8,
}

impl Projection {
    const INVALID: Self = Self {
        squared: -1.0,
        weights: [0.0; 4],
        mask: 0,
    };

    // Convert the weights and active-vertex mask from a sub-simplex into
    // the index order of its parent triangle or tetrahedron.
    fn remap(self, indices: &[usize]) -> Self {
        let mut out = Self {
            squared: self.squared,
            ..Self::INVALID
        };
        for (i, &j) in indices.iter().enumerate() {
            out.weights[j] = self.weights[i];
            if self.mask & (1 << i) != 0 {
                out.mask |= 1 << j;
            }
        }
        out
    }
}

fn segment(a: V, b: V) -> Projection {
    let d = sub(b, a);
    let l = length2(d);
    if l > 0.0 {
        let t = -dot(a, d) / l;
        if t >= 1.0 {
            Projection {
                squared: length2(b),
                weights: [0.0, 1.0, 0.0, 0.0],
                mask: 2,
            }
        } else if t <= 0.0 {
            Projection {
                squared: length2(a),
                weights: [1.0, 0.0, 0.0, 0.0],
                mask: 1,
            }
        } else {
            Projection {
                squared: length2(add(a, scale(d, t))),
                weights: [1.0 - t, t, 0.0, 0.0],
                mask: 3,
            }
        }
    } else {
        Projection::INVALID
    }
}

fn triangle(a: V, b: V, c: V) -> Projection {
    let points = [a, b, c];
    let edges = [sub(a, b), sub(b, c), sub(c, a)];
    let normal = cross(edges[0], edges[1]);
    let l = length2(normal);
    let mut best = Projection::INVALID;
    if l > 0.0 {
        for i in 0..3 {
            if dot(points[i], cross(edges[i], normal)) > 0.0 {
                let j = (i + 1) % 3;
                let p = segment(points[i], points[j]);
                if best.squared < 0.0 || p.squared < best.squared {
                    best = p.remap(&[i, j]);
                }
            }
        }
        if best.squared < 0.0 {
            let p = scale(normal, dot(a, normal) / l);
            let s = l.sqrt();
            let u = length(cross(edges[1], sub(b, p))) / s;
            let v = length(cross(edges[2], sub(c, p))) / s;
            best = Projection {
                squared: length2(p),
                weights: [u, v, 1.0 - (u + v), 0.0],
                mask: 7,
            };
        }
    }
    best
}

fn tetrahedron(a: V, b: V, c: V, d: V) -> Projection {
    let points = [a, b, c];
    let edges = [sub(a, d), sub(b, d), sub(c, d)];
    let volume = determinant(edges[0], edges[1], edges[2]);
    let mut best = Projection::INVALID;
    if volume * dot(a, cross(sub(b, c), sub(a, b))) <= 0.0 && volume.abs() > 0.0 {
        for i in 0..3 {
            let j = (i + 1) % 3;
            if volume * dot(d, cross(edges[i], edges[j])) > 0.0 {
                let p = triangle(points[i], points[j], d);
                if best.squared < 0.0 || p.squared < best.squared {
                    best = p.remap(&[i, j, 3]);
                }
            }
        }
        if best.squared < 0.0 {
            let u = determinant(c, b, d) / volume;
            let v = determinant(a, c, d) / volume;
            let w = determinant(b, a, d) / volume;
            best = Projection {
                squared: 0.0,
                weights: [u, v, w, 1.0 - (u + v + w)],
                mask: 15,
            };
        }
    }
    best
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Separated = 0,
    Penetrating = 1,
    Failed = 2,
}

struct Gjk {
    simplex: Simplex,
    #[cfg(not(feature = "game"))]
    ray: V,
    status: Status,
}

impl Simplex {
    fn reduce(&mut self, p: Projection) -> V {
        let mut ray = ZERO;
        let mut n = 0;
        for i in 0..self.rank {
            if p.mask & (1 << i) != 0 {
                self.vertices[n] = self.vertices[i];
                self.weights[n] = p.weights[i];
                ray = add(ray, scale(self.vertices[i].w, p.weights[i]));
                n += 1;
            }
        }
        self.rank = n;
        ray
    }
    fn volume(&self) -> f32 {
        let [a, b, c, d] = self.vertices.map(|v| v.w);
        determinant(sub(a, d), sub(b, d), sub(c, d))
    }
    fn enclose(&mut self, shape: &Pair<impl Support>) -> bool {
        let mut trials = [X, Y, Z];
        let [a, b, c, _] = self.vertices.map(|v| v.w);
        let count = match self.rank {
            1 => 3,
            2 => {
                trials = trials.map(|axis| cross(sub(b, a), axis));
                3
            }
            3 => {
                trials[0] = cross(sub(b, a), sub(c, a));
                1
            }
            _ => return self.volume().abs() > 0.0,
        };
        for &axis in &trials[..count] {
            if length2(axis) > 0.0 {
                for d in [axis, neg(axis)] {
                    self.vertices[self.rank] = shape.vertex(d);
                    self.rank += 1;
                    if self.enclose(shape) {
                        return true;
                    }
                    self.rank -= 1;
                }
            }
        }
        false
    }
    fn witnesses(&self, shape: &Pair<impl Support>) -> [V; 2] {
        let mut a = ZERO;
        let mut b = ZERO;
        for i in 0..self.rank {
            let d = self.vertices[i].d;
            a = add(a, scale(shape.first(d), self.weights[i]));
            b = add(b, scale(shape.second(neg(d)), self.weights[i]));
        }
        [a, b]
    }
}

fn gjk(shape: &Pair<impl Support>, guess: V) -> Gjk {
    let mut simplex = Simplex::default();
    simplex.vertices[0] = shape.vertex(if length2(guess) > 0.0 { neg(guess) } else { X });
    simplex.weights[0] = 1.0;
    simplex.rank = 1;
    let mut ray = simplex.vertices[0].w;
    let mut last = [ray; 4];
    let mut alpha = 0.0;
    let mut status = Status::Separated;
    for iteration in 1..=128 {
        let r = length(ray);
        if r < GJK_EPS {
            status = Status::Penetrating;
            break;
        }
        let support = shape.vertex(neg(ray));
        let w = support.w;
        if last.iter().any(|&v| length2(sub(w, v)) < GJK_EPS) {
            break;
        }
        last[iteration & 3] = w;
        let omega = dot(ray, w) / r;
        if omega > alpha {
            alpha = omega;
        }
        if (r - alpha) - GJK_EPS * r <= 0.0 {
            break;
        }
        let [a, b, c, _] = simplex.vertices.map(|v| v.w);
        let p = match simplex.rank {
            1 => segment(a, w),
            2 => triangle(a, b, w),
            _ => tetrahedron(a, b, c, w),
        };
        if p.squared < 0.0 || p.squared.is_nan() {
            break;
        }
        simplex.vertices[simplex.rank] = support;
        simplex.rank += 1;
        ray = simplex.reduce(p);
        if iteration == 128 {
            status = Status::Failed;
            break;
        }
        if p.mask == 15 {
            status = Status::Penetrating;
            break;
        }
    }
    Gjk {
        simplex,
        #[cfg(not(feature = "game"))]
        ray,
        status,
    }
}

// EPA's intrusive face list is represented by indices. Both lists prepend
// new entries. This matters when multiple faces are exactly equidistant.
const END: u16 = MAX_FACES as u16;
#[derive(Default, Copy, Clone)]
struct Edge {
    face: u8,
    slot: u8,
}
#[derive(Default, Copy, Clone)]
struct Face {
    normal: V,
    distance: f32,
    corners: [u8; 3],
    links: [Edge; 3],
    prev: u16,
    next: u16,
    pass: u8,
}

#[derive(Default)]
struct Horizon {
    first: u8,
    last: u8,
    count: usize,
}

struct Hull {
    vertices: [Vertex; MAX_VERTICES + 4],
    faces: [Face; MAX_FACES],
    root: u16,
    free: u16,
}

fn edge_distance(a: V, b: V, normal: V) -> Option<f32> {
    let edge = sub(b, a);
    if dot(a, cross(edge, normal)) < 0.0 {
        if dot(a, edge) > 0.0 {
            return Some(length(a));
        }
        if dot(b, edge) < 0.0 {
            return Some(length(b));
        }
        let ab = dot(a, b);
        let d = (length2(a) * length2(b) - ab * ab) / length2(edge);
        return Some(if d > 0.0 { d.sqrt() } else { 0.0 });
    }
    None
}

impl Hull {
    fn new(simplex: &Simplex) -> Self {
        let mut hull = Self {
            vertices: [Vertex::default(); MAX_VERTICES + 4],
            faces: [Face::default(); MAX_FACES],
            root: END,
            free: 0,
        };
        hull.vertices[..4].copy_from_slice(&simplex.vertices);
        for (i, f) in hull.faces.iter_mut().enumerate() {
            f.next = (i + 1) as u16;
        }
        hull
    }
    fn bind(&mut self, a: u8, i: usize, b: u8, j: usize) {
        self.faces[a as usize].links[i] = Edge {
            face: b,
            slot: j as u8,
        };
        self.faces[b as usize].links[j] = Edge {
            face: a,
            slot: i as u8,
        };
    }
    fn remove(&mut self, id: u8) {
        let Face { prev, next, .. } = self.faces[id as usize];
        if next != END {
            self.faces[next as usize].prev = prev;
        }
        if prev != END {
            self.faces[prev as usize].next = next;
        } else {
            self.root = next;
        }
        self.faces[id as usize].next = self.free;
        self.free = u16::from(id);
    }
    fn face(&mut self, corners: [u8; 3], forced: bool) -> Option<u8> {
        if self.free == END {
            return None;
        }
        let [a, b, c] = corners.map(|i| self.vertices[i as usize].w);
        let normal = cross(sub(b, a), sub(c, a));
        let size = length(normal);
        if size <= EPA_EPS || size.is_nan() {
            return None;
        }
        let distance = edge_distance(a, b, normal)
            .or_else(|| edge_distance(b, c, normal))
            .or_else(|| edge_distance(c, a, normal))
            .unwrap_or_else(|| dot(a, normal) / size);
        if !forced && (distance < -PLANE_EPS || distance.is_nan()) {
            return None;
        }
        let index = self.free;
        self.free = self.faces[index as usize].next;
        if self.root != END {
            self.faces[self.root as usize].prev = index;
        }
        self.faces[index as usize] = Face {
            normal: divide(normal, size),
            distance,
            corners,
            prev: END,
            next: self.root,
            ..Face::default()
        };
        self.root = index;
        Some(index as u8)
    }
    fn initialize(&mut self) -> Option<()> {
        let a = self.face([0, 1, 2], true)?;
        let b = self.face([1, 0, 3], true)?;
        let c = self.face([2, 1, 3], true)?;
        let d = self.face([0, 2, 3], true)?;
        self.bind(a, 0, b, 0);
        self.bind(a, 1, c, 0);
        self.bind(a, 2, d, 0);
        self.bind(b, 1, d, 2);
        self.bind(b, 2, c, 1);
        self.bind(c, 2, d, 1);
        Some(())
    }
    fn best(&self) -> u8 {
        let mut best = self.root;
        let mut f = self.faces[best as usize];
        let mut min = f.distance * f.distance;
        while f.next != END {
            let index = f.next;
            f = self.faces[index as usize];
            let distance = f.distance * f.distance;
            if distance < min {
                best = index;
                min = distance;
            }
        }
        best as u8
    }
    fn expand(&mut self, pass: u8, vertex: u8, edge: Edge, horizon: &mut Horizon) -> bool {
        let index = edge.face as usize;
        let face = self.faces[index];
        if face.pass == pass {
            return false;
        }
        let e = edge.slot as usize;
        let next = (e + 1) % 3;
        if dot(face.normal, self.vertices[vertex as usize].w) - face.distance < -PLANE_EPS {
            let Some(id) = self.face([face.corners[next], face.corners[e], vertex], false) else {
                return false;
            };
            self.bind(id, 0, edge.face, e);
            if horizon.count > 0 {
                self.bind(horizon.last, 1, id, 2);
            } else {
                horizon.first = id;
            }
            horizon.last = id;
            horizon.count += 1;
            true
        } else {
            self.faces[index].pass = pass;
            if !self.expand(pass, vertex, face.links[next], horizon) {
                return false;
            }
            let last = self.faces[index].links[(e + 2) % 3];
            if !self.expand(pass, vertex, last, horizon) {
                return false;
            }
            self.remove(edge.face);
            true
        }
    }
    fn closest(&mut self, shape: &Pair<impl Support>) -> Face {
        // The 128-vertex pool runs out before the 255-iteration ceiling.
        let mut best = self.best() as usize;
        let mut outer = self.faces[best];
        for i in 0..MAX_VERTICES {
            let pass = (i + 1) as u8;
            let vertex = (i + 4) as u8;
            self.faces[best].pass = pass;
            let support = shape.vertex(outer.normal);
            self.vertices[vertex as usize] = support;
            let gap = dot(outer.normal, support.w) - outer.distance;
            if gap <= EPA_EPS || gap.is_nan() {
                break;
            }
            let mut horizon = Horizon::default();
            let valid =
                (0..3).all(|j| self.expand(pass, vertex, self.faces[best].links[j], &mut horizon));
            // Bullet retains the last complete outer face on an invalid
            // horizon, a degenerate face, or exhaustion of either pool.
            if !valid || horizon.count < 3 {
                break;
            }
            self.bind(horizon.last, 1, horizon.first, 2);
            self.remove(best as u8);
            best = self.best() as usize;
            outer = self.faces[best];
        }
        outer
    }
    fn result(&mut self, shape: &Pair<impl Support>) -> Option<(V, f32, V)> {
        self.initialize()?;
        let face = self.closest(shape);
        let projection = scale(face.normal, face.distance);
        let vertices = face.corners.map(|i| self.vertices[i as usize]);
        let [a, b, c] = vertices.map(|v| sub(v.w, projection));
        let areas = [
            length(cross(b, c)),
            length(cross(c, a)),
            length(cross(a, b)),
        ];
        let sum = areas[0] + areas[1] + areas[2];
        let mut point = ZERO;
        for (vertex, area) in vertices.into_iter().zip(areas) {
            point = add(point, scale(shape.first(vertex.d), area / sum));
        }
        Some((face.normal, face.distance, point))
    }
}

fn epa(shape: &Pair<impl Support>, mut simplex: Simplex, guess: V) -> (V, f32, V) {
    if simplex.rank > 1 && simplex.enclose(shape) {
        if simplex.volume() < 0.0 {
            simplex.vertices.swap(0, 1);
        }
        if let Some(result) = Hull::new(&simplex).result(shape) {
            return result;
        }
    }
    let n = neg(guess);
    let l = length(n);
    let normal = if l > 0.0 { divide(n, l) } else { X };
    let point = add(ZERO, scale(shape.first(simplex.vertices[0].d), 1.0));
    (normal, 0.0, point)
}

// The simulation always receives complete witnesses. Only the standalone
// SDK probe needs to merge partial results into caller-owned storage.
#[derive(Debug)]
struct Hit {
    witnesses: [V; 2],
    normal: V,
    #[cfg(any(test, not(feature = "game")))]
    distance: f32,
}

fn distance(pair: &mut Pair<impl Support>, guess: V) -> Result<Hit, Status> {
    pair.margins = false;
    let search = gjk(pair, guess);
    if search.status != Status::Separated {
        return Err(search.status);
    }
    let points = search.simplex.witnesses(pair);
    let delta = sub(points[0], points[1]);
    let d = length(delta);
    Ok(Hit {
        witnesses: points.map(|p| pair.world_point(p)),
        normal: divide(delta, if d > GJK_EPS { d } else { 1.0 }),
        #[cfg(any(test, not(feature = "game")))]
        distance: d,
    })
}

fn penetration(pair: &mut Pair<impl Support>, guess: V, margins: bool) -> Result<Hit, Status> {
    pair.margins = margins;
    let search = gjk(pair, neg(guess));
    if search.status != Status::Penetrating {
        return Err(search.status);
    }
    let (normal, depth, point) = epa(pair, search.simplex, neg(guess));
    Ok(Hit {
        witnesses: [point, sub(point, scale(normal, depth))].map(|p| pair.world_point(p)),
        normal: neg(normal),
        #[cfg(any(test, not(feature = "game")))]
        distance: -depth,
    })
}

#[cfg(any(test, not(feature = "game")))]
fn signed_distance(pair: &mut Pair<impl Support>, guess: V) -> Result<(Status, Hit), Status> {
    distance(pair, guess)
        .map(|hit| (Status::Separated, hit))
        .or_else(|_| penetration(pair, guess, false).map(|hit| (Status::Penetrating, hit)))
}

fn safe_unit(v: V) -> V {
    let l2 = length2(v);
    if l2 >= f32::EPSILON * f32::EPSILON {
        divide(v, l2.sqrt())
    } else {
        X
    }
}

fn solve_depth(
    shapes: impl Support,
    wa: &Transform,
    wb: &Transform,
    mut reset: impl FnMut(),
) -> (bool, Hit) {
    let mut pair = Pair::new(shapes, wa, wb);
    let forward = safe_unit(sub(wb.origin.xyz, wa.origin.xyz));
    let backward = safe_unit(sub(wa.origin.xyz, wb.origin.xyz));
    for guess in [
        forward,
        backward,
        Z,
        Y,
        X,
        [1.0, 1.0, 0.0],
        [1.0; 3],
        [0.0, 1.0, 1.0],
        [1.0, 0.0, 1.0],
    ] {
        reset();
        if let Ok(hit) = penetration(&mut pair, guess, true) {
            return (true, hit);
        }
        if let Ok(hit) = distance(&mut pair, guess) {
            return (false, hit);
        }
    }
    (
        false,
        Hit {
            witnesses: [ZERO; 2],
            normal: ZERO,
            #[cfg(any(test, not(feature = "game")))]
            distance: 0.,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::super::dynamics::Vector;
    use super::*;

    fn transform(origin: V) -> Transform {
        Transform {
            basis: [X, Y, Z].map(Vector::new),
            origin: Vector::new(origin),
        }
    }

    struct Boxes;
    impl Support for Boxes {
        fn sample(&self, _: usize, direction: V, _: bool) -> V {
            direction.map(|value| if value >= 0.0 { 1.0 } else { -1.0 })
        }
    }

    #[test]
    fn projection_masks_keep_only_the_nearest_features() {
        assert_eq!(segment(X, X).squared, -1.0);
        assert_eq!(segment(X, scale(X, 2.0)).mask, 1);
        assert_eq!(segment(neg(X), X).weights, [0.5, 0.5, 0.0, 0.0]);
        let face = triangle(X, Y, Z);
        assert_eq!(face.mask, 7);
        assert!((face.squared - 1.0 / 3.0).abs() < 1.0e-6);
        assert_eq!(
            triangle([1.0, 1.0, 0.0], [1.0, -1.0, 0.0], [2.0, 0.0, 0.0]).mask,
            3
        );
        let inside = tetrahedron(X, Y, Z, [-1.0; 3]);
        assert_eq!(inside.mask, 15);
        assert_eq!(inside.weights, [0.25; 4]);
    }

    #[test]
    fn separated_shapes_fall_back_to_the_distance_witnesses() {
        let a = transform(ZERO);
        let b = transform([3.0, 0.125, -0.25]);
        let mut pair = Pair::new(Boxes, &a, &b);
        assert_eq!(
            penetration(&mut pair, X, false).unwrap_err(),
            Status::Separated
        );
        let out = distance(&mut pair, X).unwrap();
        assert_eq!(out.distance, 1.);
        assert_eq!(out.normal, neg(X));
        assert_eq!(
            out.witnesses,
            [[1.0, 0.0625, -0.125], [2.0, 0.0625, -0.125]]
        );
        let mut attempts = 0;
        let (inside, out) = solve_depth(Boxes, &a, &b, || attempts += 1);
        assert!(!inside);
        assert_eq!(attempts, 1);
        assert_eq!(out.distance, 1.);
    }

    #[test]
    fn signed_distance_matches_bullets_last_complete_hull_face() {
        // Recorded from btGjkEpaSolver2::SignedDistance with two margin-free
        // btBoxShapes, half extents (1,1,1). Face ordering affects this result.
        let mut pair = Pair::new(Boxes, &transform(ZERO), &transform([1.5, 0.125, -0.25]));
        let (status, out) = signed_distance(&mut pair, X).unwrap();
        assert_eq!(status, Status::Penetrating);
        assert_eq!(out.distance.to_bits(), 0xbea79762);
        assert_eq!(
            out.normal.map(f32::to_bits),
            [0xbe5f7482, 0x3f5f7482, 0xbedf7482]
        );
        assert_eq!(
            out.witnesses.map(|p| p.map(f32::to_bits)),
            [
                [0x3f492493, 0x3f56db6f, 0x3f56db6f],
                [0x3f36db6e, 0x3f900000, 0x3f324926]
            ]
        );
    }

    #[test]
    fn touching_boxes_keep_zero_depth_and_the_original_guess_direction() {
        let mut pair = Pair::new(Boxes, &transform(ZERO), &transform([2.0, 0.125, -0.25]));
        let out = penetration(&mut pair, X, false).unwrap();
        assert_eq!(out.distance.to_bits(), (-0.0_f32).to_bits());
        assert_eq!(out.normal, neg(X));
        assert_eq!(out.witnesses, [[1.0, 1.0, 0.75]; 2]);
    }
}

#[path = "epa_api.rs"]
pub(super) mod api;
