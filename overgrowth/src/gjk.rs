// Altered Rust port of Bullet 2.89 btGjkPairDetector.cpp.
// Copyright (c) 2003-2006 Erwin Coumans. See ../BULLET-LICENSE.txt.
//! Bullet runs two searches on each pair. The intersection search can force
//! a penetration query even if the distance simplex already found a normal.
//! Their stopping rules, starting directions and vertex orders differ.

use crate::collision::{cross, dot, sub};
use std::{array::from_fn, ffi::c_void};

type V = [f32; 3];
const ZERO: V = [0.; 3];
const EPS: f32 = f32::EPSILON;
const REL: f32 = 1e-6;
const MAX_ITER: i32 = 1000;

fn add(a: V, b: V) -> V {
    from_fn(|i| a[i] + b[i])
}
fn scale(a: V, k: f32) -> V {
    a.map(|x| x * k)
}
fn neg(v: V) -> V {
    v.map(|x| -x)
}
fn sq(v: V) -> f32 {
    dot(v, v)
}
fn near(x: f32) -> bool {
    x.abs() < EPS
}
fn same(x: f32, y: f32) -> bool {
    let d = (x - y).abs();
    near(d) || d < EPS * x.abs().max(y.abs())
}
fn sign(x: f32) -> i32 {
    if near(x) {
        0
    } else if x < 0. {
        -1
    } else {
        1
    }
}

// The first edge in btVec3PointTriDist2 has no witness. The other two
// construct the witness first, then subtract p. This affects degeneracy.
fn segment_sq(p: V, x: V, y: V, witness: bool) -> f32 {
    let d = sub(y, x);
    let a = sub(x, p);
    let t = -dot(a, d) / sq(d);
    if t < 0. || near(t) {
        sq(a)
    } else if t > 1. || same(t, 1.) {
        sq(sub(y, p))
    } else if witness {
        sq(sub(add(scale(d, t), x), p))
    } else {
        sq(add(scale(d, t), a))
    }
}

fn triangle_sq(p: V, x: V, b: V, c: V) -> f32 {
    let (d, e, a) = (sub(b, x), sub(c, x), sub(x, p));
    // Bullet promotes the six *rounded single-precision* dot products.
    let [u, v, w, l, q, r] = [sq(a), sq(d), sq(e), dot(a, d), dot(a, e), dot(d, e)].map(f64::from);
    let s = (q * r - w * l) / (w * v - r * r);
    let t = (-s * r - q) / w;
    let lower = |x: f64| near(x as f32) || x > 0.;
    let upper = |x: f64| same(x as f32, 1.) || x < 1.;
    if lower(s) && upper(s) && lower(t) && upper(t) && upper(t + s) {
        (s * s * v + t * t * w + 2. * s * t * r + 2. * s * l + 2. * t * q + u) as f32
    } else {
        let mut dist = segment_sq(p, x, b, false);
        for d in [segment_sq(p, x, c, true), segment_sq(p, b, c, true)] {
            if d < dist {
                dist = d;
            }
        }
        dist
    }
}

#[derive(Clone, Copy)]
enum Search {
    Continue(V),
    Overlap,
    Separate,
}

struct Simplex {
    v: [V; 4],
    len: usize,
}

impl Simplex {
    fn line(&mut self) -> Search {
        let [b, a, _, _] = self.v;
        let (ab, ao) = (sub(b, a), neg(a));
        let along = dot(ab, ao);
        let normal = cross(ab, ao);
        if near(sq(normal)) && along > 0. {
            return Search::Overlap;
        }
        if near(along) || along < 0. {
            self.v[0] = a;
            self.len = 1;
            Search::Continue(ao)
        } else {
            Search::Continue(cross(normal, ab))
        }
    }

    fn triangle(&mut self) -> Search {
        let [c, b, a, _] = self.v;
        if near(triangle_sq(ZERO, a, b, c)) {
            return Search::Overlap;
        }
        if [b, c].iter().any(|v| (0..3).all(|i| same(a[i], v[i]))) {
            return Search::Separate;
        }
        let (ao, ab, ac) = (neg(a), sub(b, a), sub(c, a));
        let abc = cross(ab, ac);
        let towards = |axis| {
            let d = dot(axis, ao);
            near(d) || d > 0.
        };
        let outside_ac = towards(cross(abc, ac));
        if outside_ac && towards(ac) {
            self.len = 2;
            self.v[1] = a;
            Search::Continue(cross(cross(ac, ao), ac))
        } else if outside_ac || towards(cross(ab, abc)) {
            if towards(ab) {
                self.len = 2;
                self.v[..2].copy_from_slice(&[b, a]);
                Search::Continue(cross(cross(ab, ao), ab))
            } else {
                self.len = 1;
                self.v[0] = a;
                Search::Continue(ao)
            }
        } else if towards(abc) {
            Search::Continue(abc)
        } else {
            self.v.swap(0, 1);
            Search::Continue(neg(abc))
        }
    }

    fn tetrahedron(&mut self) -> Search {
        let [d, c, b, a] = self.v;
        if near(triangle_sq(a, b, c, d)) {
            return Search::Separate;
        }
        for [x, y, z] in [[a, b, c], [a, c, d], [a, b, d], [b, c, d]] {
            if near(triangle_sq(ZERO, x, y, z)) {
                return Search::Overlap;
            }
        }
        let (ao, ab, ac, ad) = (neg(a), sub(b, a), sub(c, a), sub(d, a));
        let opposite = |n, e| sign(dot(n, ao)) != sign(dot(n, e));
        let face = if opposite(cross(ac, ad), ab) {
            [d, c, a]
        } else if opposite(cross(ad, ab), ac) {
            [b, d, a]
        } else if opposite(cross(ab, ac), ad) {
            [c, b, a]
        } else {
            return Search::Overlap;
        };
        self.v[..3].copy_from_slice(&face);
        self.len = 3;
        self.triangle()
    }
}

fn intersects(support: impl Fn(V) -> V) -> bool {
    let mut simplex = Simplex {
        v: [ZERO; 4],
        len: 1,
    };
    simplex.v[0] = support([1., 0., 0.]);
    let mut dir = neg(simplex.v[0]);
    for _ in 0..MAX_ITER {
        let w = support(dir);
        if dot(w, dir) < 0. {
            return false;
        }
        simplex.v[simplex.len] = w;
        simplex.len += 1;
        let next = match simplex.len {
            2 => simplex.line(),
            3 => simplex.triangle(),
            _ => simplex.tetrahedron(),
        };
        match next {
            Search::Overlap => return true,
            Search::Separate => return false,
            Search::Continue(d) => dir = d,
        }
        if sq(dir) < EPS {
            return false;
        }
    }
    false
}

type Context = *mut c_void;
#[derive(Default)]
#[repr(C)]
pub struct Support {
    a: V,
    b: V,
    w: V,
}
#[repr(C)]
pub struct Query {
    context: Context,
    support: extern "C" fn(Context, &V, i32, &mut Support),
    reset: extern "C" fn(Context),
    contains: extern "C" fn(Context, &V) -> i32,
    add_closest: extern "C" fn(Context, &Support, &mut V) -> i32,
    full: extern "C" fn(Context) -> i32,
    points: extern "C" fn(Context, &mut V),
    penetration: extern "C" fn(Context, &mut V, &mut V, &mut V) -> i32,
    margin_a: f32,
    margin_b: f32,
    max_sq: f32,
    tolerance: f32,
    has_depth: i32,
    catch_degenerate: i32,
}
#[repr(C)]
#[derive(Default)]
pub struct Result {
    axis: V,
    cached_distance: f32,
    iterations: i32,
    degenerate: i32,
    method: i32,
    normal: V,
    point: V,
    distance: f32,
}

impl Query {
    fn vertex(&self, dir: V, flatten: bool) -> Support {
        let mut v = Support::default();
        (self.support)(self.context, &dir, flatten.into(), &mut v);
        v
    }

    // Keep the concrete support and simplex callbacks visible to the
    // optimizer in the native pair solver, even without whole-program LTO.
    #[inline(always)]
    fn distance_search(&self, out: &mut Result) -> bool {
        let mut squared = 1e18_f32;
        let mut check = true;
        out.degenerate = loop {
            let v = self.vertex(neg(out.axis), true);
            let delta = dot(out.axis, v.w);
            if delta > 0. && delta * delta > squared * self.max_sq {
                break 10;
            }
            if (self.contains)(self.context, &v.w) != 0 {
                break 1;
            }
            let progress = squared - delta;
            if progress <= squared * REL {
                break if progress <= 0. { 2 } else { 11 };
            }
            let mut next = ZERO;
            if (self.add_closest)(self.context, &v, &mut next) == 0 {
                break 3;
            }
            if sq(next) < REL {
                out.axis = next;
                break 6;
            }
            let prev = squared;
            squared = sq(next);
            if prev - squared <= EPS * prev {
                break 12;
            }
            out.axis = next;
            out.iterations += 1;
            if out.iterations > MAX_ITER + 1 {
                check = false;
                break 0;
            }
            if (self.full)(self.context) != 0 {
                check = false;
                break 13;
            }
        };
        if !check {
            return false;
        }
        (self.points)(self.context, &mut out.point);
        let len = sq(out.axis);
        if len < REL {
            out.degenerate = 5;
        }
        if len > EPS * EPS {
            let inv = 1. / len.sqrt();
            out.normal = scale(out.axis, inv);
            out.point = add(out.point, scale(out.axis, self.margin_b / squared.sqrt()));
            out.distance = 1. / inv - (self.margin_a + self.margin_b);
            out.method = 1;
            true
        } else {
            out.method = 2;
            false
        }
    }

    fn depth(&self, out: &mut Result, valid: bool) -> bool {
        let (mut a, mut b) = (ZERO, ZERO);
        out.axis = ZERO;
        let inside = (self.penetration)(self.context, &mut out.axis, &mut a, &mut b) != 0;
        let axis_sq = sq(out.axis);
        if axis_sq == 0. {
            return valid;
        }
        if inside {
            let mut normal = sub(b, a);
            if sq(normal) <= EPS * EPS {
                normal = out.axis;
            }
            if sq(normal) > EPS * EPS {
                let depth = -sq(sub(a, b)).sqrt();
                if !valid || depth < out.distance {
                    out.distance = depth;
                    out.point = b;
                    out.normal = scale(normal, 1. / sq(normal).sqrt());
                    out.method = 3;
                    return true;
                }
                out.method = 8;
            } else {
                out.method = 9;
            }
        } else if axis_sq > 0. {
            let d = sq(sub(a, b)).sqrt() - (self.margin_a + self.margin_b);
            if !valid || d < out.distance {
                out.distance = d;
                out.point = add(b, scale(out.axis, self.margin_b));
                out.normal = scale(out.axis, 1. / axis_sq.sqrt());
                out.method = 6;
                return true;
            }
            out.method = 5;
        }
        valid
    }

    // The in-engine path has known callbacks. Exposing them at the call site
    // avoids an indirect round trip for each vertex of each simplex.
    #[inline(always)]
    fn contact(&self, out: &mut Result, pure: bool) -> bool {
        *out = Result {
            method: -1,
            axis: [0., 1., 0.],
            ..Result::default()
        };
        // Bullet's overlap search has its own local simplex. On immutable
        // support maps it can wait until the distance test actually needs
        // the answer. Never reorder an external callback or guess overlap
        // from a different tolerance.
        let overlaps = || intersects(|dir| self.vertex(dir, true).w);
        let overlap = !pure && overlaps();
        (self.reset)(self.context);
        let mut valid = self.distance_search(out);
        let original = if valid { out.normal } else { ZERO };
        let margin = self.margin_a + self.margin_b;
        let ambiguous = self.catch_degenerate != 0
            && out.degenerate != 0
            && out.distance + margin < self.tolerance;
        if self.has_depth != 0 && (!valid || ambiguous || overlap || (pure && overlaps())) {
            valid = self.depth(out, valid);
        }
        if !valid || !(out.distance < 0. || out.distance * out.distance < self.max_sq) {
            return false;
        }
        // Cache the uncorrected separating axis. The published contact can
        // be flipped or restored to the original distance-search normal.
        out.axis = out.normal;
        out.cached_distance = out.distance;
        let depth = |n| dot(n, self.vertex(neg(n), false).w) - margin;
        // Unless penetration changed an existing normal, the third probe
        // cannot replace the result. Preserve signed zero in the comparison.
        let check_original =
            sq(original) != 0. && original.map(f32::to_bits) != out.normal.map(f32::to_bits);
        let d2 = if !pure || check_original {
            depth(original)
        } else {
            f32::NEG_INFINITY
        };
        let d1 = depth(neg(out.normal));
        let d0 = depth(out.normal);
        if d1 > d0 {
            out.method = 10;
            out.normal = neg(out.normal);
        }
        if sq(original) != 0. && d2 > d0 && d2 > d1 && d2 > out.distance {
            out.normal = original;
            out.distance = d2;
        }
        true
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_gjk(query: &Query, out: &mut Result) -> i32 {
    query.contact(out, false).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_and_triangle_containing_origin_end_the_first_search() {
        let mut simplex = Simplex {
            v: [[1., 0., 0.], [-1., 0., 0.], ZERO, ZERO],
            len: 2,
        };
        assert!(matches!(simplex.line(), Search::Overlap));
        simplex.v[..3].copy_from_slice(&[[1., -1., 0.], [-1., -1., 0.], [0., 1., 0.]]);
        simplex.len = 3;
        assert!(matches!(simplex.triangle(), Search::Overlap));
    }

    #[test]
    fn tetrahedron_discards_coplanar_apex() {
        let mut s = Simplex {
            v: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [-1., -1., -1.]],
            len: 4,
        };
        assert!(matches!(s.tetrahedron(), Search::Overlap));
        s.v[3] = [0.25, 0.25, 0.5];
        assert!(matches!(s.tetrahedron(), Search::Separate));
    }

    #[test]
    fn perpendicular_support_and_duplicate_separation() {
        let support = |d: V| d.map(|x| if x < 0. { -1. } else { 1. });
        assert!(intersects(support));
        assert!(!intersects(|d| add(support(d), [2., 0., 0.])));
        let mut s = Simplex {
            v: [[1., 0., 0.], [0., 1., 0.], [0., 1., 0.], ZERO],
            len: 3,
        };
        assert!(matches!(s.triangle(), Search::Separate));
    }
}

#[path = "gjk_api.rs"]
pub(super) mod api;
