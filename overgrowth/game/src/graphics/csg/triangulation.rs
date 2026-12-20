//! Unconstrained Delaunay triangulation for the editor's planar cuts.
//!
//! The order of both the faces and the corners matters to subsequent edge
//! splits. Divide on alternating medians, reserving output slots on the hull.
//! Joining two hulls fills those slots in place. A zero in-circle test keeps
//! the existing diagonal. No random state or tolerance depends on the scene.
use std::{
    cmp::Ordering,
    collections::{BTreeMap, VecDeque},
};

type Point = [f32; 2];
type Vertex = usize;
type Triangle = [Vertex; 3];

// Multiply finite f32 coordinates exactly in units of 2^-149. A four-factor
// monomial has <=96 significant bits, and its magnitude in these units fits
// in 1108 bits. A signed 1152-bit sum holds even 48 maximum-magnitude terms.
// We only need the sign. Products of a given determinant all have equal degree.
struct Sum([u64; 18]);

impl Sum {
    fn term<const N: usize>(&mut self, mut subtract: bool, factors: [f32; N]) {
        debug_assert!(N == 2 || N == 4);
        let mut shift = 0;
        let mut product = 1u128;
        for f in factors {
            let bits = f.to_bits();
            let e = (bits >> 23) & 255;
            subtract ^= bits >> 31 != 0;
            shift += e.saturating_sub(1) as usize;
            let significand = (bits & 0x7f_ffff) | (u32::from(e != 0) << 23);
            if significand == 0 {
                return;
            }
            product *= significand as u128;
        }
        let mut offset = shift % 64;
        let mut carry = false;
        for word in &mut self.0[shift / 64..] {
            let value = (product << offset) as u64;
            product >>= 64 - offset;
            let (out, c) = if subtract {
                word.borrowing_sub(value, carry)
            } else {
                word.carrying_add(value, carry)
            };
            *word = out;
            carry = c;
            if product == 0 && !carry {
                break;
            }
            // Only the low word is shifted. Continue with the next 64 bits.
            offset = 0;
        }
    }

    fn sign(&self) -> Ordering {
        if self.0[17] >> 63 != 0 {
            Ordering::Less
        } else if self.0 == [0; 18] {
            Ordering::Equal
        } else {
            Ordering::Greater
        }
    }
}

fn turn(a: Point, b: Point, c: Point) -> Ordering {
    let [x, y] = [a, b].map(|p| difference(p, c));
    let [u, v] = [x[0] * y[1], x[1] * y[0]];
    if (u - v).abs() > 8.0 * f64::EPSILON * (u.abs() + v.abs()) {
        return if u > v {
            Ordering::Greater
        } else {
            Ordering::Less
        };
    }
    let mut sum = Sum([0; 18]);
    for [a, b] in [[a, b], [b, c], [c, a]] {
        sum.term(false, [a[0], b[1]]);
        sum.term(true, [a[1], b[0]]);
    }
    sum.sign()
}

fn difference(a: Point, b: Point) -> [f64; 2] {
    [a[0] as f64 - b[0] as f64, a[1] as f64 - b[1] as f64]
}

// abc must wind counterclockwise. The fast path bounds rounding against the
// unsigned products before cancellation. Even four subnormal f32 coordinates
// cannot underflow binary64, nor can four maximum coordinates overflow it.
fn inside([a, b, c, d]: [Point; 4]) -> bool {
    let [x, y, z] = [a, b, c].map(|p| difference(p, d));
    let mut det = 0.0;
    let mut bound = 0.0;
    for [p, q, r] in [[x, y, z], [y, z, x], [z, x, y]] {
        let norm = p[0] * p[0] + p[1] * p[1];
        let (u, v) = (q[0] * r[1], q[1] * r[0]);
        det += norm * (u - v);
        bound += norm * (u.abs() + v.abs());
    }
    if det.abs() > 32.0 * f64::EPSILON * bound {
        return det > 0.0;
    }
    // Cofactors of the norm-squared column of [x, y, x*x + y*y, 1].
    let mut sum = Sum([0; 18]);
    let mut rows = [a, b, c, d];
    for i in 0..4 {
        let [origin, u, v, w] = rows;
        for f in origin {
            for [p, q] in [[u, v], [v, w], [w, u]] {
                sum.term(i % 2 != 0, [f, f, p[0], q[1]]);
                sum.term(i % 2 == 0, [f, f, p[1], q[0]]);
            }
        }
        rows.rotate_left(1);
    }
    sum.sign().is_gt()
}

// A clockwise rim edge reserves the slot [a,b,_], rotated right by first.
// Filling the empty corner creates a counterclockwise triangle. An exposed
// interior triangle can itself become a new rim edge during a merge.
#[derive(Clone, Copy, Debug)]
struct Edge {
    a: Vertex,
    b: Vertex,
    slot: usize,
    first: usize,
}

type Hull = VecDeque<Edge>;

struct Mesh<'a> {
    points: &'a [Point],
    faces: Vec<Option<Triangle>>,
    // Only the face across a particular directed edge is ever queried.
    interior: BTreeMap<(Vertex, Vertex), usize>,
}

impl Mesh<'_> {
    fn cmp(&self, a: Vertex, b: Vertex, axis: usize) -> Ordering {
        let [p, q] = [self.points[a], self.points[b]];
        p[axis]
            .partial_cmp(&q[axis])
            .unwrap()
            .then_with(|| p[axis ^ 1].partial_cmp(&q[axis ^ 1]).unwrap())
    }

    fn orient(&self, a: Vertex, b: Vertex, c: Vertex) -> Ordering {
        turn(self.points[a], self.points[b], self.points[c])
    }

    fn contains(&self, ids: [Vertex; 4]) -> bool {
        inside(ids.map(|i| self.points[i]))
    }

    fn reserve(&mut self, a: Vertex, b: Vertex, first: usize) -> Edge {
        let slot = self.faces.len();
        self.faces.push(None);
        Edge { a, b, slot, first }
    }

    fn fill(&mut self, edge: Edge, c: Vertex) {
        let Edge { a, b, slot, first } = edge;
        let mut face = [a, b, c];
        face.rotate_right(first);
        self.faces[slot] = Some(face);
        for pair in [(a, b), (b, c), (c, a)] {
            let prior = self.interior.insert(pair, slot);
            debug_assert!(prior.is_none());
        }
    }

    fn divide(&mut self, ids: &mut [Vertex], axis: usize) -> Hull {
        // At the leaves construct a clockwise perimeter, including a
        // different outward edge on each side of a straight line.
        if ids.len() <= 3 {
            ids.sort_unstable_by(|&a, &b| self.cmp(a, b, 0));
            let [a, b] = [ids[0], ids[1]];
            if ids.len() == 2 {
                return Hull::from([self.reserve(a, b, 0), self.reserve(b, a, 0)]);
            }
            let c = ids[2];
            let (b, c) = match self.orient(a, b, c) {
                Ordering::Less => (c, b),
                Ordering::Greater => (b, c),
                Ordering::Equal => {
                    let out = self.reserve(a, b, 0);
                    let back = self.reserve(b, a, 0);
                    let left = self.reserve(c, b, 0);
                    let right = self.reserve(b, c, 0);
                    return Hull::from([out, right, left, back]);
                }
            };
            let center = self.reserve(a, b, 0);
            self.fill(center, c);
            let ab = self.reserve(b, a, 0);
            let bc = self.reserve(c, b, 0);
            let ca = self.reserve(a, c, 0);
            return Hull::from([ab, ca, bc]);
        }

        let mid = ids.len() / 2;
        ids.select_nth_unstable_by(mid, |&a, &b| self.cmp(a, b, axis));
        let (a, b) = ids.split_at_mut(mid);
        let first = self.divide(a, axis ^ 1);
        let second = self.divide(b, axis ^ 1);
        self.join(first, second, axis)
    }

    // Remove an edge which would violate Delaunay if connected across the
    // divide. Peel the interior face back onto the perimeter. Which corner
    // stays in its slot depends on the direction we travel around the rim.
    fn peel(&mut self, side: &mut Hull, left: bool, base: [Vertex; 2]) {
        loop {
            let Edge { a, b, slot, first } = if left { *side.back().unwrap() } else { side[0] };
            let Some(&across) = self.interior.get(&(b, a)) else {
                return;
            };
            let tri = self.faces[across].unwrap();
            let j = tri.iter().position(|&p| p == b).unwrap();
            let c = tri[(j + 2) % 3];
            if !self.contains([base[0], base[1], if left { a } else { b }, c]) {
                return;
            }
            self.faces[across] = None;
            for pair in [(b, a), (a, c), (c, b)] {
                self.interior.remove(&pair);
            }
            if left {
                side.pop_back();
                side.push_back(Edge {
                    a,
                    b: c,
                    slot: across,
                    first: (j + 2) % 3,
                });
                side.push_back(Edge {
                    a: c,
                    b,
                    slot,
                    first: (first + 1) % 3,
                });
            } else {
                side.pop_front();
                side.push_front(Edge {
                    a: c,
                    b,
                    slot: across,
                    first: (j + 1) % 3,
                });
                side.push_front(Edge {
                    a,
                    b: c,
                    slot,
                    first: (first + 2) % 3,
                });
            }
        }
    }

    fn join(&mut self, mut left: Hull, mut right: Hull, axis: usize) -> Hull {
        // Pivot the two rings around the lower common tangent. The clockwise
        // edge ending at L and the one starting at R face the gap.
        let extremum = |ring: &Hull, direction: Ordering| {
            (1..ring.len()).fold(0, |best, i| {
                if self.cmp(ring[i].a, ring[best].a, axis) == direction {
                    i
                } else {
                    best
                }
            })
        };
        left.rotate_left(extremum(&left, Ordering::Greater));
        right.rotate_left(extremum(&right, Ordering::Less));
        loop {
            let mut moved = false;
            if self.orient(left[0].a, left[0].b, right[0].a).is_gt() {
                left.rotate_left(1);
                moved = true;
            }
            if self
                .orient(right.back().unwrap().a, right[0].a, left[0].a)
                .is_gt()
            {
                right.rotate_right(1);
            } else if !moved {
                break;
            }
        }

        let [mut l, mut r] = [left[0].a, right[0].a];
        let bottom = self.reserve(r, l, 2);
        loop {
            let can_left = left.back().is_some_and(|e| self.orient(l, r, e.a).is_gt());
            let can_right = right
                .front()
                .is_some_and(|e| self.orient(l, r, e.b).is_gt());
            if !can_left && !can_right {
                break;
            }
            if can_left {
                self.peel(&mut left, true, [l, r]);
            }
            if can_right {
                self.peel(&mut right, false, [l, r]);
            }
            if can_left
                && (!can_right || !self.contains([l, r, left.back().unwrap().a, right[0].b]))
            {
                let edge = left.pop_back().unwrap();
                self.fill(edge, r);
                l = edge.a;
            } else {
                let edge = right.pop_front().unwrap();
                self.fill(edge, l);
                r = edge.b;
            }
        }

        left.push_back(self.reserve(l, r, 0));
        left.append(&mut right);
        left.push_back(bottom);
        left
    }

    fn unique(&self) -> Vec<Vertex> {
        let mut ids = (0..self.points.len()).collect::<Vec<_>>();
        ids.sort_unstable_by(|&a, &b| self.cmp(a, b, 0));
        if ids
            .windows(2)
            .any(|w| self.points[w[0]] == self.points[w[1]])
        {
            // The old editor kept the first coincident vertex after a
            // seeded Hoare partition. Reproduce that tie break locally.
            for (index, id) in ids.iter_mut().enumerate() {
                *id = index;
            }
            let mut stack = vec![ids.as_mut_slice()];
            let mut seed = 1u64;
            while let Some(v) = stack.pop() {
                if v.len() <= 2 {
                    if v.len() == 2 && self.cmp(v[0], v[1], 0).is_gt() {
                        v.swap(0, 1);
                    }
                    continue;
                }
                seed = (1366 * seed + 150889) % 714025;
                let pivot = v[(seed / (714025 / v.len() as u64 + 1)) as usize];
                let (mut l, mut r) = (0, v.len());
                loop {
                    while l < r && self.cmp(v[l], pivot, 0).is_lt() {
                        l += 1;
                    }
                    while l < r && self.cmp(v[r - 1], pivot, 0).is_gt() {
                        r -= 1;
                    }
                    if r - l <= 1 {
                        break;
                    }
                    r -= 1;
                    v.swap(l, r);
                    l += 1;
                }
                let (front, back) = v.split_at_mut(r);
                stack.push(back);
                stack.push(&mut front[..l]);
            }
            ids.dedup_by(|a, b| self.points[*a] == self.points[*b]);
        }
        ids
    }
}

pub(super) fn faces(points: &[Point]) -> Vec<Triangle> {
    if points.len() < 3 || points.iter().flatten().any(|f| !f.is_finite()) {
        return vec![];
    }
    let mut mesh = Mesh {
        points,
        faces: Vec::with_capacity(points.len() * 2),
        interior: BTreeMap::new(),
    };
    let mut ids = mesh.unique();
    if ids.len() < 3 {
        return vec![];
    }
    mesh.divide(&mut ids, 0);
    mesh.faces.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cocircular_diagonal_and_corner_order_match_the_cut_editor() {
        assert_eq!(
            faces(&[[0., 0.], [1., 0.], [1., 1.], [0., 1.]]),
            [[3, 0, 1], [1, 2, 3]]
        );
        assert_eq!(
            faces(&[[0., 0.], [2., 0.], [2., 2.], [0., 2.], [1., 1.], [1., 1.]]),
            [[3, 0, 4], [4, 1, 2], [1, 4, 0], [4, 2, 3]]
        );
        assert_eq!(
            faces(&[
                [0., 0.],
                [1., 0.],
                [2., 0.],
                [3., 0.],
                [3., 1.],
                [2., 2.],
                [1., 3.]
            ]),
            [[0, 1, 6], [6, 1, 5], [2, 3, 4], [4, 5, 2], [2, 5, 1]]
        );
    }

    #[test]
    fn exact_predicates_keep_the_sign_even_across_the_full_binary32_range() {
        let d = f32::from_bits(1);
        let m = f32::MAX;
        // The first two points coincide numerically if the third
        // point is subtracted in binary64 before computing the determinant.
        assert!(turn([0., 0.], [d, 0.], [m, m]).is_gt());
        assert!(turn([0., 0.], [0., d], [m, m]).is_lt());
        assert_eq!(turn([0., 0.], [d, d], [m, m]), Ordering::Equal);
        let [a, b, c] = [[0., 0.], [m, 0.], [m, m]];
        assert!(!inside([a, b, c, [0., m]]));
        assert!(inside([a, b, c, [d, m]]));
        assert!(!inside([a, b, c, [-d, m]]));
    }

    #[test]
    fn flat_duplicate_or_invalid_cut_has_no_faces() {
        for input in [
            vec![],
            vec![[0., -0.]; 60],
            vec![[0., 0.], [1., 1.], [0., 0.]],
            vec![[0., 0.], [1., 0.], [1., f32::NAN]],
            (0..256).map(|x| [x as f32, x as f32]).collect(),
        ] {
            assert!(faces(&input).is_empty());
        }
    }
}
