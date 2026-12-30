/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2006 Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/
// Altered for Lichenthrope. Rust translation of Bullet 2.89 contact generation and persistence.
// SPDX-License-Identifier: Zlib

//! Bullet stores contacts inside a fixed native array. Only occupied slots are
//! ever read. A callback can inspect that same array, so no reference to a
//! contact is held across a call to the application.

use std::ffi::c_void;
use std::mem::{MaybeUninit, align_of, offset_of, size_of};
use std::ops::{Add, Mul, Neg, Sub};
use std::ptr;

type Handle = *mut c_void;
const CAPACITY: usize = 4;
const ANCHOR: i32 = 16;
const STIFFNESS: i32 = 8;

// The fourth word of a btVector3 is not always initialized. Only copy it
// when copying the entire vector, never use it for geometry.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct V(f32, f32, f32, MaybeUninit<f32>);

impl V {
    const X: Self = Self::new(1., 0., 0.);

    pub(super) const fn new(x: f32, y: f32, z: f32) -> Self {
        Self(x, y, z, MaybeUninit::new(0.))
    }
    fn dot(self, b: Self) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    fn length2(self) -> f32 {
        self.dot(self)
    }
    fn cross(self, b: Self) -> Self {
        Self::new(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    fn components(self) -> [f32; 3] {
        [self.0, self.1, self.2]
    }
}

impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Neg for V {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.0, -self.1, -self.2)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        Self::new(self.0 * k, self.1 * k, self.2 * k)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Transform {
    rows: [V; 3],
    origin: V,
}

impl Transform {
    fn rotate(&self, v: V) -> V {
        V::new(
            self.rows[0].dot(v),
            self.rows[1].dot(v),
            self.rows[2].dot(v),
        )
    }
    fn world(&self, v: V) -> V {
        self.rotate(v) + self.origin
    }
    fn local(&self, v: V) -> V {
        let rel = v - self.origin;
        self.rows[0] * rel.0 + self.rows[1] * rel.1 + self.rows[2] * rel.2
    }
}

/// btManifoldPoint with single-precision Linux layout. Foreign contacts may
/// leave world positions, feature IDs and tangent directions unwritten until
/// their first refresh. Slots are copied byte-for-byte during cache compaction.
#[repr(C)]
pub struct Point {
    a: V,
    b: V,
    pub(super) world_b: MaybeUninit<V>,
    pub(super) world_a: MaybeUninit<V>,
    normal: V,
    pub(super) distance: f32,
    friction: f32,
    rolling: f32,
    spinning: f32,
    restitution: f32,
    features: [MaybeUninit<i32>; 4],
    user: Handle,
    flags: i32,
    pub(super) impulse: f32,
    previous_rhs: f32,
    lateral: [f32; 2],
    motion: [f32; 2],
    stiffness: f32,
    damping: f32,
    friction_cfm: f32,
    pub(super) lifetime: i32,
    tangents: [MaybeUninit<V>; 2],
}

const _: () = {
    assert!(size_of::<V>() == 16 && align_of::<V>() == 4);
    assert!(size_of::<Transform>() == 64 && offset_of!(Transform, origin) == 48);
    assert!(size_of::<Point>() == 208 && align_of::<Point>() == 8);
    assert!(offset_of!(Point, world_b) == 32 && offset_of!(Point, world_a) == 48);
    assert!(offset_of!(Point, distance) == 80 && offset_of!(Point, features) == 100);
    assert!(offset_of!(Point, user) == 120 && offset_of!(Point, impulse) == 132);
    assert!(offset_of!(Point, stiffness) == 156 && offset_of!(Point, lifetime) == 168);
    assert!(offset_of!(Point, tangents) == 172);
};

#[derive(Clone, Copy)]
struct Candidate {
    position: V,
    distance: f32,
}

impl Candidate {
    unsafe fn read(p: *const Point) -> Self {
        // SAFETY: callers pass a point with local A and signed depth set.
        unsafe {
            Self {
                position: (*p).a,
                distance: (*p).distance,
            }
        }
    }
}

fn coverage(p: V, a: V, b: V, c: V, three: bool) -> f32 {
    let area = |u: V, v: V| u.cross(v).length2();
    if three {
        return area(p - a, c - b);
    }
    let max = |a, b| if a > b { a } else { b };
    max(
        max(area(p - a, b - c), area(p - b, a - c)),
        area(p - c, a - b),
    )
}

fn replacement(cache: [Candidate; CAPACITY], incoming: Candidate, three: bool) -> usize {
    let mut deepest = None;
    let mut min_depth = incoming.distance;
    for (i, slot) in cache.iter().enumerate() {
        if slot.distance < min_depth {
            min_depth = slot.distance;
            deepest = Some(i);
        }
    }
    let mut best = 0;
    let mut largest = -1.;
    // closestAxis4 chooses the first maximum. Even the protected index
    // scores zero, so collinear contacts retain Bullet's exact tie behavior.
    for (i, [a, b, c]) in [[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]]
        .into_iter()
        .enumerate()
    {
        let score = if deepest == Some(i) {
            0.
        } else {
            coverage(
                incoming.position,
                cache[a].position,
                cache[b].position,
                cache[c].position,
                three,
            )
        };
        if score > largest {
            best = i;
            largest = score;
        }
    }
    best
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_manifold_sort(
    points: *const Point,
    new_point: *const Point,
    three: bool,
) -> i32 {
    // SAFETY: only a full four-point cache enters the eviction path.
    let current = std::array::from_fn(|i| unsafe { Candidate::read(points.add(i)) });
    replacement(current, unsafe { Candidate::read(new_point) }, three) as i32
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_manifold_match(
    points: *const Point,
    count: i32,
    new_point: *const Point,
    threshold: f32,
) -> i32 {
    let mut best = -1;
    let mut closest = threshold * threshold;
    for index in 0..count {
        // SAFETY: the native caller supplies the number of occupied entries.
        let d = unsafe { ((*points.add(index as usize)).a - (*new_point).a).length2() };
        if d < closest {
            best = index;
            closest = d;
        }
    }
    best
}

#[repr(C)]
pub struct Cache {
    owner: Handle,
    entries: *mut Point,
    count: *mut i32,
    threshold: *const f32,
    clear: extern "C" fn(Handle, *mut Point),
    ended: extern "C" fn(Handle),
    processed: extern "C" fn(Handle, *mut Point),
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_manifold_destroy(
    user: *mut Handle,
    callback: Option<extern "C" fn(Handle) -> bool>,
) {
    let data = unsafe { *user };
    if !data.is_null()
        && let Some(destroy) = callback
    {
        destroy(data);
        unsafe { *user = ptr::null_mut() };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_manifold_insert(
    cache: &Cache,
    incoming: *const Point,
    three: bool,
) -> i32 {
    // SAFETY: the native manifold has four storage slots. Its current count
    // is in 0..=4, and an incoming point may alias a slot.
    unsafe {
        let mut index = *cache.count;
        if index == CAPACITY as i32 {
            index = lich_manifold_sort(cache.entries, incoming, three);
            (cache.clear)(cache.owner, cache.entries.add(index as usize));
        } else {
            *cache.count += 1;
        }
        ptr::copy(incoming, cache.entries.add(index as usize), 1);
        index
    }
}

impl Cache {
    unsafe fn remove(&self, index: usize) {
        // SAFETY: called only for an occupied slot. The original callback
        // observes the old count. Only a moved slot has its warm start reset.
        unsafe {
            let removed = self.entries.add(index);
            (self.clear)(self.owner, removed);
            let last = *self.count - 1;
            if index != last as usize {
                let tail = self.entries.add(last as usize);
                ptr::copy_nonoverlapping(tail, removed, 1);
                (*tail).user = ptr::null_mut();
                (*tail).impulse = 0.;
                (*tail).previous_rhs = 0.;
                (*tail).flags = 0;
                (*tail).lateral = [0.; 2];
                (*tail).lifetime = 0;
            }
            *self.count = last;
            if last == 0 {
                (self.ended)(self.owner);
            }
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_manifold_refresh(
    cache: &Cache,
    a: *const Transform,
    b: *const Transform,
) {
    // Refresh the entire cache before any callbacks. A processed callback
    // can inspect other contacts and must see all of the new world points.
    unsafe {
        for i in (0..*cache.count).rev() {
            let p = cache.entries.add(i as usize);
            let wa = (*a).world((*p).a);
            let wb = (*b).world((*p).b);
            (*p).world_a.write(wa);
            (*p).world_b.write(wb);
            (*p).distance = (wa - wb).dot((*p).normal);
            (*p).lifetime = (*p).lifetime.wrapping_add(1);
        }
        for i in (0..*cache.count).rev() {
            let p = cache.entries.add(i as usize);
            let depth = (*p).distance;
            let margin = *cache.threshold;
            if depth <= margin {
                let projected = (*p).world_a.assume_init() - (*p).normal * depth;
                let tangent = (*p).world_b.assume_init() - projected;
                if tangent.length2().partial_cmp(&(margin * margin))
                    != Some(std::cmp::Ordering::Greater)
                {
                    (cache.processed)(cache.owner, p);
                    continue;
                }
            }
            cache.remove(i as usize);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_contact_friction(a: f32, b: f32) -> f32 {
    (a * b).clamp(-10., 10.)
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_contact_resistance(a: f32, b: f32, friction_a: f32, friction_b: f32) -> f32 {
    (a * friction_b + b * friction_a).clamp(-10., 10.)
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_contact_restitution(a: f32, b: f32) -> f32 {
    a * b
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_contact_damping(a: f32, b: f32) -> f32 {
    a + b
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_contact_stiffness(a: f32, b: f32) -> f32 {
    1. / (1. / a + 1. / b)
}

fn tangent_basis(n: V) -> [V; 2] {
    // btPlaneSpace1 constructs the two friction axes without normalizing n.
    if n.2.abs() > std::f32::consts::FRAC_1_SQRT_2 {
        let a = n.1 * n.1 + n.2 * n.2;
        let k = 1. / a.sqrt();
        let p = V::new(0., -n.2 * k, n.1 * k);
        [p, V::new(a * k, -n.0 * p.2, n.0 * p.1)]
    } else {
        let a = n.0 * n.0 + n.1 * n.1;
        let k = 1. / a.sqrt();
        let p = V::new(-n.1 * k, n.0 * k, 0.);
        [p, V::new(-n.2 * p.1, n.2 * p.0, a * k)]
    }
}

// Static plane faces are bounded by the query, not by the shape.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_plane_triangles(
    &n: &V,
    offset: f32,
    &lo: &V,
    &hi: &V,
    out: *mut [V; 6],
) {
    let radius = ((hi - lo) * 0.5).length2().sqrt();
    let center = (hi + lo) * 0.5;
    let [a, b] = tangent_basis(n).map(|v| v * radius);
    let c = center - n * (n.dot(center) - offset);
    let x = c + a + b;
    let y = c - a - b;
    unsafe { out.write([x, c + a - b, y, y, c - a + b, x]) };
}

unsafe fn replace_contact(previous: *mut Point, replacement: *const Point) {
    // SAFETY: only invoked for a matching occupied cache slot and a separate
    // fresh point. No callbacks occur while copying the solver's warm start.
    unsafe {
        let impulse = (*previous).impulse;
        let lateral = (*previous).lateral;
        if (*replacement).flags & ANCHOR != 0 {
            let force = lateral[0] * lateral[0] + lateral[1] * lateral[1];
            let limit = (*previous).friction * impulse;
            if force.partial_cmp(&(limit * limit)) != Some(std::cmp::Ordering::Greater) {
                return;
            }
        }
        let user = (*previous).user;
        let rhs = (*previous).previous_rhs;
        let lifetime = (*previous).lifetime;
        ptr::copy_nonoverlapping(replacement, previous, 1);
        (*previous).user = user;
        (*previous).impulse = impulse;
        (*previous).previous_rhs = rhs;
        (*previous).lateral = lateral;
        (*previous).lifetime = lifetime;
    }
}

#[repr(C)]
pub struct Contact {
    manifold: Handle,
    bodies: [*const c_void; 2],
    features: [*const MaybeUninit<i32>; 4],
    swapped: bool,
    first: bool,
}

#[repr(C)]
pub struct ResultApi {
    find: extern "C" fn(Handle, *const Point) -> i32,
    get: extern "C" fn(Handle, i32) -> *mut Point,
    insert: extern "C" fn(Handle, *const Point) -> i32,
    flags: extern "C" fn(&Contact) -> i32,
    combine: extern "C" fn(&Contact, usize) -> f32,
    added: extern "C" fn(&Contact, i32, *const Point),
    started: extern "C" fn(Handle),
}

const CUSTOM_MATERIAL: i32 = 8;
const HAS_STIFFNESS: i32 = 128;
const HAS_ANCHOR: i32 = 512;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_contact_point(
    ctx: &Contact,
    api: &ResultApi,
    fresh: *mut Point,
    a: *const Transform,
    b: *const Transform,
    normal: *const V,
    point: *const V,
    depth: f32,
) {
    // SAFETY: the bridge constructs a fresh point (empty impulse history and
    // flags) on its stack. Material callbacks may override the defaults. The
    // order here is observable by callbacks installed by the game.
    unsafe {
        let (ta, tb) = if ctx.swapped { (b, a) } else { (a, b) };
        let world_a = *point + *normal * depth;
        (*fresh).a = (*ta).local(world_a);
        (*fresh).b = (*tb).local(*point);
        (*fresh).world_a.write(world_a);
        (*fresh).world_b.write(*point);
        (*fresh).normal = *normal;
        (*fresh).distance = depth;

        let matched = (api.find)(ctx.manifold, fresh);
        (*fresh).friction = (api.combine)(ctx, 0);
        (*fresh).restitution = (api.combine)(ctx, 1);
        (*fresh).rolling = (api.combine)(ctx, 2);
        (*fresh).spinning = (api.combine)(ctx, 3);
        if (api.flags)(ctx) & HAS_STIFFNESS != 0 {
            (*fresh).damping = (api.combine)(ctx, 4);
            (*fresh).stiffness = (api.combine)(ctx, 5);
            (*fresh).flags |= STIFFNESS;
        }
        if (api.flags)(ctx) & HAS_ANCHOR != 0 {
            (*fresh).flags |= ANCHOR;
        }
        (*fresh).tangents = tangent_basis((*fresh).normal).map(MaybeUninit::new);

        // Some callers leave the shape indices unset. Copy the opaque words
        // without interpreting them. The feature order follows the manifold,
        // while the custom material combiners always use wrapper order.
        (*fresh).features = std::array::from_fn(|i| *ctx.features[i ^ usize::from(ctx.swapped)]);
        let index = if matched >= 0 {
            replace_contact((api.get)(ctx.manifold, matched), fresh);
            matched
        } else {
            (api.insert)(ctx.manifold, fresh)
        };
        if (api.flags)(ctx) & CUSTOM_MATERIAL != 0 {
            (api.added)(ctx, index, fresh);
        }
        if ctx.first {
            (api.started)(ctx.manifold);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub(super) point: V,
    pub(super) normal: V,
    pub(super) depth: f32,
}

const _: () = assert!(size_of::<Hit>() == 36);

fn spheres(a: V, b: V, ra: f32, rb: f32, threshold: f32) -> Option<Hit> {
    let delta = a - b;
    let length = delta.length2().sqrt();
    if length > ra + rb + threshold {
        return None;
    }
    let normal = if length > f32::EPSILON {
        delta * (1. / length)
    } else {
        V::X
    };
    Some(Hit {
        normal,
        point: b + normal * rb,
        depth: length - (ra + rb),
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_manifold_spheres(
    a: &V,
    b: &V,
    ra: f32,
    rb: f32,
    threshold: f32,
    out: *mut Hit,
) -> bool {
    let Some(hit) = spheres(*a, *b, ra, rb, threshold) else {
        return false;
    };
    unsafe { out.write(hit) };
    true
}

fn segment(from: V, to: V, point: V) -> (V, f32) {
    let mut diff = point - from;
    let edge = to - from;
    let mut t = edge.dot(diff);
    if t > 0. {
        let len2 = edge.length2();
        if t < len2 {
            t /= len2;
            diff = diff - edge * t;
        } else {
            t = 1.;
            diff = diff - edge;
        }
    } else {
        t = 0.;
    }
    (from + edge * t, diff.length2())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_manifold_segment(
    from: &V,
    to: &V,
    point: &V,
    nearest: *mut V,
) -> f32 {
    let (q, d) = segment(*from, *to, *point);
    unsafe { nearest.write(q) };
    d
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_manifold_contains(vertices: &[V; 3], normal: &V, point: &V) -> bool {
    let [a, b, c] = *vertices;
    let edges = [
        (b - a).cross(*normal).dot(*point - a),
        (c - b).cross(*normal).dot(*point - b),
        (a - c).cross(*normal).dot(*point - c),
    ];
    edges.iter().all(|&x| x > 0.) || edges.iter().all(|&x| x <= 0.)
}

fn triangle(center: V, vertices: &[V; 3], radius: f32, threshold: f32) -> Option<Hit> {
    let [a, b, c] = *vertices;
    let face = (b - a).cross(c - a);
    let length2 = face.length2();
    // Bullet uses epsilon squared for a degenerate face, but epsilon itself
    // for the center-to-contact squared distance below.
    if length2.is_nan() || length2 < f32::EPSILON * f32::EPSILON {
        return None;
    }
    let mut normal = face * (1. / length2.sqrt());
    let mut distance = (center - a).dot(normal);
    if distance < 0. {
        distance = -distance;
        normal = -normal;
    }
    let margin = radius + threshold;
    if distance.partial_cmp(&margin) != Some(std::cmp::Ordering::Less) {
        return None;
    }
    let margin2 = margin * margin;
    let point = if lich_manifold_contains(vertices, &normal, &center) {
        center - normal * distance
    } else {
        let mut min = margin2;
        let mut best = None;
        for (start, end) in [(a, b), (b, c), (c, a)] {
            let (on_edge, d) = segment(start, end, center);
            if d < min {
                min = d;
                best = Some(on_edge);
            }
        }
        best?
    };
    let delta = center - point;
    let dist2 = delta.length2();
    if dist2.partial_cmp(&margin2) != Some(std::cmp::Ordering::Less) {
        return None;
    }
    let depth = if dist2 > f32::EPSILON {
        let length = dist2.sqrt();
        normal = delta * (1. / length);
        -(radius - length)
    } else {
        -radius
    };
    Some(Hit {
        point,
        normal,
        depth,
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_manifold_triangle(
    center: &V,
    vertices: &[V; 3],
    radius: f32,
    threshold: f32,
    out: *mut Hit,
) -> bool {
    let Some(hit) = triangle(*center, vertices, radius, threshold) else {
        return false;
    };
    unsafe { out.write(hit) };
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_manifold_triangle_world(
    center: &V,
    frame: &Transform,
    vertices: &[V; 3],
    radius: f32,
    threshold: f32,
    swapped: bool,
    out: *mut Hit,
) -> bool {
    let Some(hit) = triangle(frame.local(*center), vertices, radius, threshold) else {
        return false;
    };
    let mut normal = frame.rotate(hit.normal);
    let mut point = frame.world(hit.point);
    if swapped {
        point = point + normal * hit.depth;
        normal = -normal;
    }
    unsafe {
        out.write(Hit {
            point,
            normal,
            depth: hit.depth,
        })
    };
    true
}

// The +X candidate is seeded with the caller's clamped point. Other faces
// use the sphere center directly. This matters just outside a box corner.
fn interior(half: V, relative: V) -> (usize, Hit) {
    let half = half.components();
    let relative = relative.components();
    let mut best = half[0] - relative[0];
    let mut face = 0;
    for id in 1..6 {
        let axis = id / 2;
        let dist = if id % 2 == 0 {
            half[axis] - relative[axis]
        } else {
            half[axis] + relative[axis]
        };
        if dist < best {
            best = dist;
            face = id;
        }
    }
    let mut normal = [0.; 3];
    normal[face / 2] = if face % 2 == 0 { 1. } else { -1. };
    let mut point = relative;
    point[face / 2] = half[face / 2] * normal[face / 2];
    (
        face,
        Hit {
            point: V::new(point[0], point[1], point[2]),
            normal: V::new(normal[0], normal[1], normal[2]),
            depth: best,
        },
    )
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_manifold_interior(
    half: &V,
    relative: &V,
    closest: *mut V,
    normal: *mut V,
) -> f32 {
    let (face, hit) = interior(*half, *relative);
    unsafe {
        if face == 0 {
            (*closest).0 = half.0;
        } else {
            closest.write(hit.point);
        }
        normal.write(hit.normal);
    }
    hit.depth
}

fn sphere_box(
    frame: &Transform,
    half: V,
    margin: f32,
    center: V,
    radius: f32,
    threshold: f32,
) -> Result<Hit, V> {
    let relative = frame.local(center);
    let bound = |value: f32, h: f32| {
        let high = if h < value { h } else { value };
        if -h > high { -h } else { high }
    };
    let mut closest = V::new(
        bound(relative.0, half.0),
        bound(relative.1, half.1),
        bound(relative.2, half.2),
    );
    let skin = radius + margin;
    let limit = skin + threshold;
    let mut normal = relative - closest;
    let dist2 = normal.length2();
    if dist2 > limit * limit {
        return Err(normal);
    }
    let distance = if dist2 <= f32::EPSILON {
        let (face, hit) = interior(half, relative);
        if face == 0 {
            closest.0 = half.0;
        } else {
            closest = hit.point;
        }
        normal = hit.normal;
        -hit.depth
    } else {
        let d = dist2.sqrt();
        normal = normal * (1. / d);
        d
    };
    Ok(Hit {
        point: frame.world(closest + normal * margin),
        normal: frame.rotate(normal),
        depth: distance - skin,
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_manifold_box(
    frame: &Transform,
    half: &V,
    margin: f32,
    center: &V,
    radius: f32,
    threshold: f32,
    point: *mut V,
    normal: *mut V,
    depth: *mut f32,
) -> bool {
    // On a miss Bullet still exposes the local separation and sentinel 1.
    unsafe {
        match sphere_box(frame, *half, margin, *center, radius, threshold) {
            Ok(hit) => {
                point.write(hit.point);
                normal.write(hit.normal);
                depth.write(hit.depth);
                true
            }
            Err(delta) => {
                normal.write(delta);
                depth.write(1.);
                false
            }
        }
    }
}

// Box-box collision adapted from Bullet's Zlib-licensed redistribution of
// Open Dynamics Engine, Copyright (C) 2001,2002 Russell L. Smith. All rights
// reserved. Email: russ@q12.org   Web: www.q12.org
mod boxes {
    use super::super::scalar;
    use super::{Hit, V};
    use std::f32::consts::{PI, TAU};

    const ZERO: V = V::new(0., 0., 0.);
    const EMPTY: Hit = Hit {
        point: ZERO,
        normal: ZERO,
        depth: 0.,
    };
    type XY = [f32; 2];
    const OTHER: [[usize; 2]; 3] = [[1, 2], [0, 2], [0, 1]];

    #[repr(C)]
    pub struct Contacts {
        pub(super) normal: V,
        pub(super) depth: f32,
        pub(super) code: i32,
        pub(super) hits: [Hit; 8],
    }

    #[derive(Clone, Copy)]
    struct BoxPose {
        center: V,
        axis: [V; 3],
        half: [f32; 3],
    }

    impl BoxPose {
        fn new(center: V, rows: &[V; 3], size: V) -> Self {
            let [x, y, z] = *rows;
            Self {
                center,
                axis: [
                    V::new(x.0, y.0, z.0),
                    V::new(x.1, y.1, z.1),
                    V::new(x.2, y.2, z.2),
                ],
                half: (size * 0.5).components(),
            }
        }
        fn corner(&self, normal: V, opposite: bool) -> V {
            let mut point = self.center;
            for (axis, radius) in self.axis.iter().zip(self.half) {
                let sign = if (normal.dot(*axis) > 0.) != opposite {
                    1.
                } else {
                    -1.
                };
                point = point + *axis * (sign * radius);
            }
            point
        }
    }

    fn closest_lines(pa: V, ua: V, pb: V, ub: V) -> [f32; 2] {
        let p = pb - pa;
        let dot = ua.dot(ub);
        let q1 = ua.dot(p);
        let q2 = -ub.dot(p);
        let d = 1. - dot * dot;
        if d <= 0.0001 {
            [0.; 2]
        } else {
            let scale = 1. / d;
            [(q1 + dot * q2) * scale, (dot * q1 + q2) * scale]
        }
    }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lich_box_lines(
        pa: &V,
        ua: &V,
        pb: &V,
        ub: &V,
        alpha: *mut f32,
        beta: *mut f32,
    ) {
        let [first, second] = closest_lines(*pa, *ua, *pb, *ub);
        unsafe {
            alpha.write(first);
            beta.write(second);
        }
    }

    // Clip the incident face by the four edges of the reference face.
    // Preserve the native winding and early exit at eight intersections.
    fn clip(half: XY, points: &mut [XY; 8]) -> usize {
        let mut count = 4;
        for dir in 0..2 {
            let other = 1 - dir;
            for sign in [-1., 1.] {
                let mut next = [[0.; 2]; 8];
                let mut len = 0;
                for i in 0..count {
                    let a = points[i];
                    let b = points[(i + 1) % count];
                    let inside = sign * a[dir] < half[dir];
                    if inside {
                        next[len] = a;
                        len += 1;
                        if len == 8 {
                            *points = next;
                            return len;
                        }
                    }
                    if inside != (sign * b[dir] < half[dir]) {
                        let cut = sign * half[dir];
                        next[len][other] =
                            a[other] + (b[other] - a[other]) / (b[dir] - a[dir]) * (cut - a[dir]);
                        next[len][dir] = cut;
                        len += 1;
                        if len == 8 {
                            *points = next;
                            return len;
                        }
                    }
                }
                *points = next;
                count = len;
            }
        }
        count
    }

    fn centroid(poly: &[XY]) -> XY {
        match poly {
            [] => [0.; 2],
            [a] => *a,
            [a, b] => [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5],
            _ => {
                let mut x = 0.;
                let mut y = 0.;
                let mut area = 0.;
                for i in 0..poly.len() {
                    let a = poly[i];
                    let b = poly[(i + 1) % poly.len()];
                    let q = a[0] * b[1] - b[0] * a[1];
                    area += q;
                    x += q * (a[0] + b[0]);
                    y += q * (a[1] + b[1]);
                }
                let scale = if area.abs() > f32::EPSILON {
                    1. / (3. * area)
                } else {
                    1e18
                };
                [scale * x, scale * y]
            }
        }
    }

    fn cull(poly: &[XY], seed: usize, order: &mut [usize]) {
        let [cx, cy] = centroid(poly);
        let mut angles = [0.; 8];
        for (i, p) in poly.iter().enumerate() {
            angles[i] = scalar::atan2(p[1] - cy, p[0] - cx);
        }
        order[0] = seed;
        let mut used = [false; 8];
        used[seed] = true;
        let increment = TAU / order.len() as f32;
        for (index, slot) in order.iter_mut().enumerate().skip(1) {
            let mut aim = index as f32 * increment + angles[seed];
            if aim > PI {
                aim -= TAU;
            }
            let mut min = 1e9;
            *slot = seed;
            for i in 0..poly.len() {
                if !used[i] {
                    let mut delta = (angles[i] - aim).abs();
                    if delta > PI {
                        delta = TAU - delta;
                    }
                    if delta < min {
                        min = delta;
                        *slot = i;
                    }
                }
            }
            used[*slot] = true;
        }
    }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lich_box_cull(
        n: i32,
        points: *const XY,
        m: i32,
        seed: i32,
        out: *mut i32,
    ) {
        if !(1..=8).contains(&n) || !(1..=n).contains(&m) || !(0..n).contains(&seed) {
            return;
        }
        let poly = unsafe { std::slice::from_raw_parts(points, n as usize) };
        let mut order = [0usize; 8];
        cull(poly, seed as usize, &mut order[..m as usize]);
        for (i, &slot) in order[..m as usize].iter().enumerate() {
            unsafe {
                out.add(i).write(slot as i32);
            }
        }
    }

    struct Axis {
        code: i32,
        normal: V,
        gap: f32,
    }

    // ODE's 15-axis test. Codes 1..=6 identify the six face axes. Codes
    // 7..=15 identify an edge on each box. The face-axis bias and epsilon
    // keep the chosen contact feature stable as the edges approach parallel.
    fn separating_axes(a: &BoxPose, b: &BoxPose) -> Option<Axis> {
        let delta = b.center - a.center;
        let local = a.axis.map(|axis| axis.dot(delta));
        let rotation = a.axis.map(|u| b.axis.map(|v| u.dot(v)));
        let mut q = rotation.map(|row| row.map(f32::abs));
        let mut chosen = Axis {
            code: 0,
            normal: ZERO,
            gap: -f32::MAX,
        };
        let [ax, ay, az] = a.half;
        let [bx, by, bz] = b.half;
        for i in 0..3 {
            let span = a.half[i] + bx * q[i][0] + by * q[i][1] + bz * q[i][2];
            let gap = local[i].abs() - span;
            if gap > 0. {
                return None;
            }
            if gap > chosen.gap {
                chosen = Axis {
                    code: i as i32 + 1,
                    gap,
                    normal: if local[i] < 0. { -a.axis[i] } else { a.axis[i] },
                };
            }
        }
        for (i, axis) in b.axis.iter().enumerate() {
            let projection = axis.dot(delta);
            let span = ax * q[0][i] + ay * q[1][i] + az * q[2][i] + b.half[i];
            let gap = projection.abs() - span;
            if gap > 0. {
                return None;
            }
            if gap > chosen.gap {
                chosen = Axis {
                    code: i as i32 + 4,
                    gap,
                    normal: if projection < 0. {
                        -b.axis[i]
                    } else {
                        b.axis[i]
                    },
                };
            }
        }
        for row in &mut q {
            for value in row {
                *value += 1e-5;
            }
        }
        for (i, &[a1, a2]) in OTHER.iter().enumerate() {
            let (u, v) = ((i + 1) % 3, (i + 2) % 3);
            for (j, &[b1, b2]) in OTHER.iter().enumerate() {
                let projection = local[v] * rotation[u][j] - local[u] * rotation[v][j];
                let span = a.half[a1] * q[a2][j]
                    + a.half[a2] * q[a1][j]
                    + b.half[b1] * q[i][b2]
                    + b.half[b2] * q[i][b1];
                let mut gap = projection.abs() - span;
                if gap > f32::EPSILON {
                    return None;
                }
                let mut axis = [0.; 3];
                axis[u] = -rotation[v][j];
                axis[v] = rotation[u][j];
                let length = V::new(axis[0], axis[1], axis[2]).length2().sqrt();
                if length > f32::EPSILON {
                    gap /= length;
                    if gap * 1.05 > chosen.gap {
                        let [x, y, z] = axis.map(|x| x / length);
                        let normal = a.axis[0] * x + a.axis[1] * y + a.axis[2] * z;
                        chosen = Axis {
                            code: 7 + (i * 3 + j) as i32,
                            gap,
                            normal: if projection < 0. { -normal } else { normal },
                        };
                    }
                }
            }
        }
        (chosen.code != 0).then_some(chosen)
    }

    fn face_contacts(
        reference: &BoxPose,
        incident: &BoxPose,
        axis: &Axis,
        max_contacts: usize,
        hits: &mut [Hit; 8],
    ) -> usize {
        let forward = axis.code <= 3;
        let normal = if forward { axis.normal } else { -axis.normal };
        let nr = incident.axis.map(|axis| axis.dot(normal));
        let [x, y, z] = nr.map(f32::abs);
        let largest = if y > x {
            if y > z { 1 } else { 2 }
        } else if x > z {
            0
        } else {
            2
        };
        let [a1, a2] = OTHER[largest];
        let offset = incident.axis[largest] * incident.half[largest];
        let center = incident.center - reference.center;
        let center = if nr[largest] < 0. {
            center + offset
        } else {
            center - offset
        };
        let face = (axis.code as usize - 1) % 3;
        let [u, v] = OTHER[face];
        let [c1, c2] = [center.dot(reference.axis[u]), center.dot(reference.axis[v])];
        let m11 = reference.axis[u].dot(incident.axis[a1]);
        let m12 = reference.axis[u].dot(incident.axis[a2]);
        let m21 = reference.axis[v].dot(incident.axis[a1]);
        let m22 = reference.axis[v].dot(incident.axis[a2]);
        let (k1, k2) = (m11 * incident.half[a1], m21 * incident.half[a1]);
        let (k3, k4) = (m12 * incident.half[a2], m22 * incident.half[a2]);
        let mut xy = [
            [c1 - k1 - k3, c2 - k2 - k4],
            [c1 - k1 + k3, c2 - k2 + k4],
            [c1 + k1 + k3, c2 + k2 + k4],
            [c1 + k1 - k3, c2 + k2 - k4],
            [0.; 2],
            [0.; 2],
            [0.; 2],
            [0.; 2],
        ];
        let n = clip([reference.half[u], reference.half[v]], &mut xy);
        if n == 0 {
            return 0;
        }
        let inv_det = 1. / (m11 * m22 - m12 * m21);
        let [m11, m12, m21, m22] = [m11, m12, m21, m22].map(|x| x * inv_det);
        let mut count = 0;
        let mut points = [ZERO; 8];
        let mut depth = [0.; 8];
        for j in 0..n {
            let x = xy[j][0] - c1;
            let y = xy[j][1] - c2;
            let x1 = m22 * x - m12 * y;
            let x2 = -m21 * x + m11 * y;
            let point = center + incident.axis[a1] * x1 + incident.axis[a2] * x2;
            let d = reference.half[face] - normal.dot(point);
            if d >= 0. {
                points[count] = point;
                depth[count] = d;
                xy[count] = xy[j];
                count += 1;
            }
        }
        let mut order = [0, 1, 2, 3, 4, 5, 6, 7];
        let used = count.min(max_contacts);
        if used < count {
            let mut deepest = 0;
            for i in 1..count {
                if depth[i] > depth[deepest] {
                    deepest = i;
                }
            }
            cull(&xy[..count], deepest, &mut order[..used]);
        }
        for (out, &i) in hits.iter_mut().zip(&order[..used]) {
            let point = points[i] + reference.center;
            let point = if forward {
                point
            } else {
                point - axis.normal * depth[i]
            };
            *out = Hit {
                point,
                normal: -axis.normal,
                depth: -depth[i],
            };
        }
        used
    }

    fn collide(a: BoxPose, b: BoxPose, max_contacts: usize, contacts: &mut Contacts) -> usize {
        let Some(axis) = separating_axes(&a, &b) else {
            return 0;
        };
        contacts.code = axis.code;
        contacts.normal = axis.normal;
        contacts.depth = -axis.gap;
        if axis.code > 6 {
            let pa = a.corner(axis.normal, false);
            let pb = b.corner(axis.normal, true);
            let edge = (axis.code - 7) as usize;
            let ua = a.axis[edge / 3];
            let ub = b.axis[edge % 3];
            let [_, beta] = closest_lines(pa, ua, pb, ub);
            contacts.hits[0] = Hit {
                point: pb + ub * beta,
                normal: -axis.normal,
                depth: axis.gap,
            };
            1
        } else if axis.code <= 3 {
            face_contacts(&a, &b, &axis, max_contacts, &mut contacts.hits)
        } else {
            face_contacts(&b, &a, &axis, max_contacts, &mut contacts.hits)
        }
    }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lich_manifold_boxes(
        a: &V,
        rows_a: &[V; 3],
        size_a: &V,
        b: &V,
        rows_b: &[V; 3],
        size_b: &V,
        max_contacts: i32,
        out: *mut Contacts,
    ) -> i32 {
        let mut contacts = Contacts {
            normal: ZERO,
            depth: 0.,
            code: 0,
            hits: [EMPTY; 8],
        };
        let count = collide(
            BoxPose::new(*a, rows_a, *size_a),
            BoxPose::new(*b, rows_b, *size_b),
            max_contacts.clamp(1, 8) as usize,
            &mut contacts,
        );
        unsafe { out.write(contacts) };
        count as i32
    }
}

fn transpose([u, v, w]: [V; 3]) -> [V; 3] {
    [
        V::new(u.0, v.0, w.0),
        V::new(u.1, v.1, w.1),
        V::new(u.2, v.2, w.2),
    ]
}

fn basis_product(a: [V; 3], b: [V; 3]) -> [V; 3] {
    a.map(|row| b[0] * row.0 + b[1] * row.1 + b[2] * row.2)
}

mod plane {
    use super::super::scalar;
    use super::{Handle, Hit, Transform, V, basis_product, tangent_basis, transpose};
    use std::f32::consts::{FRAC_PI_8, TAU};
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Quaternion(f32, f32, f32, f32);
    impl Quaternion {
        fn axis_angle(axis: V, angle: f32) -> Self {
            let h = angle * 0.5;
            let k = scalar::sin(h) / axis.length2().sqrt();
            Self(axis.0 * k, axis.1 * k, axis.2 * k, scalar::cos(h))
        }
        fn inverse(self) -> Self {
            Self(-self.0, -self.1, -self.2, self.3)
        }
        fn product(self, r: Self) -> Self {
            let Self(x, y, z, w) = self;
            Self(
                w * r.0 + x * r.3 + y * r.2 - z * r.1,
                w * r.1 + y * r.3 + z * r.0 - x * r.2,
                w * r.2 + z * r.3 + x * r.1 - y * r.0,
                w * r.3 - x * r.0 - y * r.1 - z * r.2,
            )
        }
        fn matrix(self) -> [V; 3] {
            let Self(x, y, z, w) = self;
            let s = 2. / (x * x + y * y + z * z + w * w);
            let (xs, ys, zs) = (x * s, y * s, z * s);
            [
                V::new(1. - (y * ys + z * zs), x * ys - w * zs, x * zs + w * ys),
                V::new(x * ys + w * zs, 1. - (x * xs + z * zs), y * zs - w * xs),
                V::new(x * zs - w * ys, y * zs + w * xs, 1. - (x * xs + y * ys)),
            ]
        }
    }

    #[repr(C)]
    pub struct Pair {
        pub(super) convex: *const Transform,
        pub(super) plane: *const Transform,
        pub(super) normal: *const V,
        pub(super) shape: *const c_void,
        pub(super) manifold: Handle,
        pub(super) result: Handle,
        pub(super) constant: f32,
    }
    #[repr(C)]
    pub struct Api {
        pub(super) support: extern "C" fn(&Pair, &V, *mut V),
        pub(super) threshold: extern "C" fn(&Pair, bool) -> f32,
        pub(super) submit: extern "C" fn(&Pair, &Hit, bool),
        pub(super) polyhedral: extern "C" fn(&Pair) -> bool,
        pub(super) count: extern "C" fn(&Pair) -> i32,
        pub(super) perturbation: extern "C" fn(&Pair) -> f32,
        pub(super) refresh: extern "C" fn(&Pair),
    }

    unsafe fn contact(pair: &Pair, api: &Api, rotation: Option<Quaternion>) {
        // Take value copies. Material callbacks are allowed to touch the
        // native bodies between perturbation samples.
        let (convex, plane, n) = unsafe { (*pair.convex, *pair.plane, *pair.normal) };
        // Keep the original plane-relative transform to project the vertex.
        // The perturbation affects only which local support point is chosen.
        let plane_inv = transpose(plane.rows);
        let convex_in_plane = Transform {
            rows: basis_product(plane_inv, convex.rows),
            origin: convex.origin.dot_rows(plane_inv) + (-plane.origin).dot_rows(plane_inv),
        };
        let basis = match rotation {
            Some(rot) => basis_product(convex.rows, rot.matrix()),
            None => convex.rows,
        };
        let direction = (-n).dot_rows(basis_product(transpose(basis), plane.rows));
        let mut vertex = V::new(0., 0., 0.);
        (api.support)(pair, &direction, &mut vertex);
        let vertex = convex_in_plane.world(vertex);
        let depth = n.dot(vertex) - pair.constant;
        let hit = Hit {
            normal: plane.rotate(n),
            point: plane.world(vertex - n * depth),
            depth,
        };
        (api.submit)(
            pair,
            &hit,
            depth < (api.threshold)(pair, rotation.is_some()),
        );
    }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lich_manifold_plane(
        pair: &Pair,
        api: &Api,
        rotation: *const Quaternion,
        iterations: i32,
        minimum: i32,
        owned: bool,
    ) {
        if !rotation.is_null() {
            unsafe { contact(pair, api, Some(*rotation)) };
            return;
        }
        unsafe { contact(pair, api, None) };
        // Avoid creating a persistent off-axis torque for rolling spheres,
        // cones or cylinders. Only a polyhedral support map is perturbed.
        if (api.polyhedral)(pair) && (api.count)(pair) < minimum {
            let normal = unsafe { *pair.normal };
            let tangent = tangent_basis(normal)[0];
            let mut angle = (api.perturbation)(pair);
            if angle > FRAC_PI_8 {
                angle = FRAC_PI_8;
            }
            let tilt = Quaternion::axis_angle(tangent, angle);
            for i in 0..iterations {
                let spin = Quaternion::axis_angle(normal, i as f32 * (TAU / iterations as f32));
                let delta = spin.inverse().product(tilt).product(spin);
                unsafe { contact(pair, api, Some(delta)) };
            }
        }
        if owned && (api.count)(pair) != 0 {
            (api.refresh)(pair);
        }
    }
}

impl V {
    fn dot_rows(self, rows: [V; 3]) -> Self {
        Self::new(self.dot(rows[0]), self.dot(rows[1]), self.dot(rows[2]))
    }
}

// Capsule-capsule and capsule-sphere fast paths from btConvexConvexAlgorithm.
// A sphere is a zero length capsule along its local Y axis.
#[repr(C)]
pub struct Capsule {
    pub(super) center: V,
    pub(super) axis: V,
    pub(super) half_height: f32,
    pub(super) radius: f32,
}

impl Capsule {
    // Bullet checks the lower bound first, including for signed zero.
    fn limit(&self, t: f32) -> f32 {
        if t < -self.half_height {
            -self.half_height
        } else if t > self.half_height {
            self.half_height
        } else {
            t
        }
    }

    fn contact(&self, other: &Self, threshold: f32) -> Option<Hit> {
        let translation = other.center - self.center;
        let dot = self.axis.dot(other.axis);
        let along_a = self.axis.dot(translation);
        let along_b = other.axis.dot(translation);
        let denom = 1. - dot * dot;
        let mut ta = if denom == 0. {
            0.
        } else {
            self.limit((along_a - along_b * dot) / denom)
        };
        let mut tb = ta * dot - along_b;
        if tb < -other.half_height || tb > other.half_height {
            tb = other.limit(tb);
            ta = self.limit(tb * dot + along_a);
        }
        let offset_b = other.axis * tb;
        let delta = translation - self.axis * ta + offset_b;
        let length_sq = delta.length2();
        let depth = length_sq.sqrt() - self.radius - other.radius;
        if depth < threshold {
            let normal = if length_sq <= f32::EPSILON * f32::EPSILON {
                tangent_basis(self.axis)[0]
            } else {
                delta * -(1. / length_sq.sqrt())
            };
            Some(Hit {
                normal,
                point: other.center + offset_b + normal * other.radius,
                depth,
            })
        } else {
            None
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_manifold_capsules(
    a: &Capsule,
    b: &Capsule,
    threshold: f32,
    output: *mut Hit,
) -> bool {
    if let Some(hit) = a.contact(b, threshold) {
        unsafe { output.write(hit) };
        true
    } else {
        false
    }
}

// Rust adaptation of btVoronoiSimplexSolver.cpp. Parts of the source are
// "from the book Real-Time Collision Detection by Christer Ericson,
// published by Morgan Kaufmann Publishers, (c) 2005 Elsevier Inc."
pub(crate) mod simplex {
    pub(crate) mod api {
        include!("simplex_api.rs");
    }

    use super::{MaybeUninit, V, offset_of, size_of};

    const ZERO: V = V::new(0., 0., 0.);
    const A: u8 = 1;
    const B: u8 = 2;
    const C: u8 = 4;
    const D: u8 = 8;

    /// Track which fields Bullet actually writes. A cached point can remain
    /// untouched on the line case. An interior tetrahedron has no barycentric
    /// coordinates to return to a direct caller.
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Projection {
        point: V,
        weights: [f32; 4],
        used: u8,
        has_point: bool,
        has_weights: bool,
        degenerate: bool,
    }

    impl Projection {
        const EMPTY: Self = Self {
            point: ZERO,
            weights: [0.; 4],
            used: 0,
            has_point: false,
            has_weights: false,
            degenerate: false,
        };

        fn face(point: V, mask: u8, a: f32, b: f32, c: f32) -> Self {
            Self {
                point,
                weights: [a, b, c, 0.],
                used: mask,
                has_point: true,
                has_weights: true,
                degenerate: false,
            }
        }

        fn triangle(p: V, a: V, b: V, c: V) -> Self {
            // Test Voronoi regions in Bullet's order. Shared boundaries and
            // collinear vertices need the same winning region as the native GJK.
            let ab = b - a;
            let ac = c - a;
            let ap = p - a;
            let d1 = ab.dot(ap);
            let d2 = ac.dot(ap);
            if d1 <= 0. && d2 <= 0. {
                return Self::face(a, A, 1., 0., 0.);
            }
            let bp = p - b;
            let d3 = ab.dot(bp);
            let d4 = ac.dot(bp);
            if d3 >= 0. && d4 <= d3 {
                return Self::face(b, B, 0., 1., 0.);
            }
            let vc = d1 * d4 - d3 * d2;
            if vc <= 0. && d1 >= 0. && d3 <= 0. {
                let t = d1 / (d1 - d3);
                return Self::face(a + ab * t, A | B, 1. - t, t, 0.);
            }
            let cp = p - c;
            let d5 = ab.dot(cp);
            let d6 = ac.dot(cp);
            if d6 >= 0. && d5 <= d6 {
                return Self::face(c, C, 0., 0., 1.);
            }
            let vb = d5 * d2 - d1 * d6;
            if vb <= 0. && d2 >= 0. && d6 <= 0. {
                let t = d2 / (d2 - d6);
                return Self::face(a + ac * t, A | C, 1. - t, 0., t);
            }
            let va = d3 * d6 - d5 * d4;
            if va <= 0. && d4 - d3 >= 0. && d5 - d6 >= 0. {
                let t = (d4 - d3) / ((d4 - d3) + (d5 - d6));
                return Self::face(b + (c - b) * t, B | C, 0., 1. - t, t);
            }
            let inv = 1. / (va + vb + vc);
            let v = vb * inv;
            let w = vc * inv;
            Self::face(a + ab * v + ac * w, A | B | C, 1. - v - w, v, w)
        }

        fn tetrahedron(&mut self, p: V, vertices: [V; 4]) -> bool {
            // ABC, ACD, ADB and BDC. Last index is the opposite vertex.
            const FACES: [[usize; 4]; 4] = [[0, 1, 2, 3], [0, 2, 3, 1], [0, 3, 1, 2], [1, 3, 2, 0]];
            *self = Self {
                point: p,
                has_point: true,
                used: A | B | C | D,
                ..Self::EMPTY
            };
            let sides = FACES
                .map(|[i, j, k, l]| outside(p, vertices[i], vertices[j], vertices[k], vertices[l]));
            if sides.contains(&-1) {
                self.degenerate = true;
                return false;
            }
            if !sides.contains(&1) {
                return false;
            }
            let mut best = f32::MAX;
            for ([i, j, k, _], side) in FACES.into_iter().zip(sides) {
                if side == 0 {
                    continue;
                }
                let face = Self::triangle(p, vertices[i], vertices[j], vertices[k]);
                let dist = (face.point - p).length2();
                if dist < best {
                    best = dist;
                    self.point = face.point;
                    self.has_weights = true;
                    self.weights = [0.; 4];
                    self.used = 0;
                    for (corner, index) in [i, j, k].into_iter().enumerate() {
                        self.weights[index] = face.weights[corner];
                        if face.used & (1 << corner) != 0 {
                            self.used |= 1 << index;
                        }
                    }
                }
            }
            true
        }
    }

    fn outside(p: V, a: V, b: V, c: V, d: V) -> i32 {
        let normal = (b - a).cross(c - a);
        let sign = (d - a).dot(normal);
        if sign * sign < 1e-4f32 * 1e-4f32 {
            -1
        } else {
            i32::from((p - a).dot(normal) * sign < 0.)
        }
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn lich_simplex_outside(p: &V, a: &V, b: &V, c: &V, d: &V) -> i32 {
        outside(*p, *a, *b, *c, *d)
    }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lich_simplex_triangle(
        p: &V,
        a: &V,
        b: &V,
        c: &V,
        result: *mut Projection,
    ) {
        unsafe { result.write(Projection::triangle(*p, *a, *b, *c)) };
    }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lich_simplex_tetrahedron(
        p: &V,
        a: &V,
        b: &V,
        c: &V,
        d: &V,
        result: *mut Projection,
    ) -> bool {
        let mut projection = Projection::EMPTY;
        let separate = projection.tetrahedron(*p, [*a, *b, *c, *d]);
        unsafe { result.write(projection) };
        separate
    }

    // Prefix of btVoronoiSimplexSolver. The C++ constructor leaves unused
    // entries and cached points indeterminate. Only slots below count may be
    // read, including after reduction. The suffix is defined in simplex_api.rs.
    type Vertices = [MaybeUninit<V>; 5];
    #[repr(C)]
    pub struct State {
        count: i32,
        w: Vertices,
        p: Vertices,
        q: Vertices,
        cached_a: MaybeUninit<V>,
        cached_b: MaybeUninit<V>,
        cached_delta: MaybeUninit<V>,
    }

    const _: () = {
        assert!(size_of::<State>() == 292 && offset_of!(State, cached_delta) == 276);
        assert!(size_of::<Projection>() == 36 && offset_of!(Projection, used) == 32);
    };

    impl State {
        fn push(&mut self, w: V, p: V, q: V) {
            let n = self.count as usize;
            self.w[n].write(w);
            self.p[n].write(p);
            self.q[n].write(q);
            self.count += 1;
        }

        // SAFETY: All entry points require a reset solver whose active
        // vertices were supplied with addVertex. Reduction preserves this.
        fn active<'a>(&'a self, data: &'a Vertices) -> &'a [V] {
            let count = self.count as usize;
            debug_assert!(count <= data.len());
            unsafe { std::slice::from_raw_parts(data.as_ptr().cast(), count) }
        }

        fn remove(&mut self, index: usize) {
            self.count -= 1;
            let last = self.count as usize;
            self.w[index] = self.w[last];
            self.p[index] = self.p[last];
            self.q[index] = self.q[last];
        }

        fn reduce(&mut self, mask: u8) {
            for i in (0..4).rev() {
                if self.count > i as i32 && mask & (1 << i) == 0 {
                    self.remove(i);
                }
            }
        }

        fn update(&mut self, result: &mut Projection) -> bool {
            let w = self.active(&self.w);
            let (a, b) = match w {
                [_] => {
                    result.weights[0] = 1.;
                    result.has_weights = true;
                    (self.active(&self.p)[0], self.active(&self.q)[0])
                }
                [from, to] => {
                    let v = *to - *from;
                    let along = v.dot(ZERO - *from);
                    let (t, mask) = if along > 0. {
                        let vv = v.length2();
                        if along < vv {
                            (along / vv, A | B)
                        } else {
                            (1., B)
                        }
                    } else {
                        (0., A)
                    };
                    result.used = mask;
                    result.weights = [1. - t, t, 0., 0.];
                    result.has_weights = true;
                    let interpolate = |pts: &[V]| pts[0] + (pts[1] - pts[0]) * t;
                    (
                        interpolate(self.active(&self.p)),
                        interpolate(self.active(&self.q)),
                    )
                }
                [a, b, c, ..] if w.len() <= 4 => {
                    if w.len() == 3 {
                        *result = Projection::triangle(ZERO, *a, *b, *c);
                    } else if !result.tetrahedron(ZERO, [*a, *b, *c, w[3]]) {
                        if result.degenerate {
                            return false;
                        }
                        // Penetrating. Keep the previous witness points.
                        self.cached_delta.write(ZERO);
                        return true;
                    }
                    let weight = result.weights;
                    let combine = |pts: &[V]| {
                        let v = pts[0] * weight[0] + pts[1] * weight[1] + pts[2] * weight[2];
                        if pts.len() == 4 {
                            v + pts[3] * weight[3]
                        } else {
                            v
                        }
                    };
                    (combine(self.active(&self.p)), combine(self.active(&self.q)))
                }
                _ => return false,
            };
            self.cached_a.write(a);
            self.cached_b.write(b);
            self.cached_delta.write(a - b);
            if self.count > 1 {
                self.reduce(result.used);
            }
            result.weights.iter().all(|&weight| weight >= 0.)
        }
    }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lich_simplex_add(
        state: *mut State,
        w: *const V,
        p: *const V,
        q: *const V,
    ) {
        // Inputs may alias the solver's own points.
        let (w, p, q) = unsafe { (*w, *p, *q) };
        let state = unsafe { &mut *state };
        state.push(w, p, q);
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn lich_simplex_remove(state: &mut State, index: i32) {
        state.remove(index as usize);
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn lich_simplex_reduce(state: &mut State, mask: u8) {
        state.reduce(mask);
    }
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lich_simplex_update(
        state: &mut State,
        output: *mut Projection,
    ) -> bool {
        let mut result = Projection::EMPTY;
        let valid = state.update(&mut result);
        unsafe { output.write(result) };
        valid
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn lich_simplex_max(state: &State) -> f32 {
        let mut largest = 0.;
        for vertex in state.active(&state.w) {
            let size = vertex.length2();
            if largest < size {
                largest = size;
            }
        }
        largest
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn lich_simplex_contains(state: &State, w: &V, threshold: f32) -> bool {
        state
            .active(&state.w)
            .iter()
            .any(|v| (*v - *w).length2() <= threshold)
    }
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lich_simplex_copy(
        state: *const State,
        p: *mut V,
        q: *mut V,
        w: *mut V,
    ) -> i32 {
        unsafe {
            let count = (*state).count;
            for i in 0..count as usize {
                w.add(i).write((*state).w[i].assume_init());
                p.add(i).write((*state).p[i].assume_init());
                q.add(i).write((*state).q[i].assume_init());
            }
            count
        }
    }

    #[test]
    fn face_order_maps_tetrahedron_weights_back_to_vertices() {
        let mut out = Projection::EMPTY;
        let vertices = [ZERO, V::X, V::new(0., 1., 0.), V::new(0., 0., 1.)];
        assert!(out.tetrahedron(V::new(-1., 0.25, 0.5), vertices));
        assert_eq!(out.used, A | C | D);
        assert_eq!(out.weights, [0.25, 0., 0.25, 0.5]);
        assert!(!out.tetrahedron(V::new(0.1, 0.1, 0.1), vertices));
        assert!(!out.degenerate);
        assert_eq!(out.used, A | B | C | D);
        assert!(!out.tetrahedron(ZERO, [ZERO, V::X, V::new(0., 1., 0.), ZERO]));
        assert!(out.degenerate);
    }

    #[test]
    fn witness_points_survive_reduction_and_penetration() {
        let blank = [MaybeUninit::uninit(); 5];
        let mut s = State {
            count: 0,
            w: blank,
            p: blank,
            q: blank,
            cached_a: MaybeUninit::uninit(),
            cached_b: MaybeUninit::uninit(),
            cached_delta: MaybeUninit::uninit(),
        };
        let mut out = Projection::EMPTY;
        unsafe {
            for v in [V::X * 2., V::X] {
                lich_simplex_add(&mut s, &v, &(v + V::X), &V::X);
            }
            assert!(s.update(&mut out));
            assert_eq!(s.count, 1);
            assert_eq!(out.used, B);
            assert_eq!(s.cached_delta.assume_init().components(), [1., 0., 0.]);
            for v in [
                V::new(0., 1., 0.),
                V::new(0., 0., 1.),
                V::new(-1., -1., -1.),
            ] {
                lich_simplex_add(&mut s, &v, &v, &ZERO);
            }
            assert!(s.update(&mut out));
            assert_eq!(s.cached_delta.assume_init().components(), [0.; 3]);
            assert_eq!(s.cached_a.assume_init().components(), [2., 0., 0.]);
            assert_eq!(s.cached_b.assume_init().components(), [1., 0., 0.]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ZERO: V = V::new(0., 0., 0.);
    const Y: V = V::new(0., 1., 0.);
    const Z: V = V::new(0., 0., 1.);
    const BASIS: [V; 3] = [V::X, Y, Z];

    #[test]
    fn cache_keeps_deepest_except_for_zero_area_tie() {
        let candidate = |position, distance| Candidate { position, distance };
        let a = candidate(ZERO, -2.);
        let new = candidate(V::X * 0.5, -1.);
        for mode in [false, true] {
            let cache = [
                a,
                candidate(V::X, 0.),
                candidate(Y, 0.),
                candidate(V::X + Y, 0.),
            ];
            assert_ne!(replacement(cache, new, mode), 0);
            assert_eq!(replacement([a; 4], new, mode), 0);
        }
    }

    #[test]
    fn friction_anchor_keeps_sticking_contact_and_reuses_sliding_impulse() {
        // Zeroed vectors, scalars and null native user pointer are valid.
        let mut old: Point = unsafe { std::mem::zeroed() };
        let mut new: Point = unsafe { std::mem::zeroed() };
        old.impulse = 2.;
        old.lateral = [1., 0.];
        old.friction = 0.5;
        old.lifetime = 42;
        old.previous_rhs = 3.;
        new.distance = -0.1;
        new.flags = ANCHOR;
        unsafe { replace_contact(&mut old, &new) };
        assert_eq!(old.distance, 0.);
        old.lateral[1] = 1.;
        unsafe { replace_contact(&mut old, &new) };
        assert_eq!(old.distance, -0.1);
        assert_eq!(
            (old.impulse, old.lateral, old.lifetime, old.previous_rhs),
            (2., [1., 1.], 42, 3.)
        );
        assert_eq!(lich_contact_friction(-3., 4.), -10.);
        assert_eq!(lich_contact_resistance(2., 3., 4., 5.), 10.);
        assert_eq!(lich_contact_stiffness(8., 8.), 4.);
    }

    #[test]
    fn sphere_and_triangle_thresholds_differ_at_tangency() {
        assert!(spheres(V::X * 2., ZERO, 1., 1., 0.).is_some());
        assert_eq!(
            spheres(ZERO, ZERO, 1., 0.5, 0.)
                .unwrap()
                .normal
                .components(),
            [1., 0., 0.]
        );
        let face = [ZERO, V::X, Y];
        assert!(triangle(Z, &face, 1., 0.).is_none());
        let edge = triangle(V::new(0.5, -0.25, 0.), &face, 0.5, 0.).unwrap();
        assert_eq!(edge.normal.components(), [0., -1., 0.]);
        assert_eq!(edge.point.components(), [0.5, 0., 0.]);
        assert!(triangle(ZERO, &[ZERO; 3], 1., 0.).is_none());
    }

    #[test]
    fn capsule_parallel_endpoints_and_coincident_axes() {
        let a = Capsule {
            center: ZERO,
            axis: Y,
            half_height: 1.,
            radius: 0.5,
        };
        let b = Capsule {
            center: Y * 3.,
            ..a
        };
        assert!(a.contact(&b, 0.).is_none());
        let contact = a.contact(&b, 0.1).unwrap();
        assert_eq!(contact.normal.components(), [0., -1., 0.]);
        assert_eq!(contact.point.components(), [0., 1.5, 0.]);
        assert_eq!(
            a.contact(&a, 0.).unwrap().normal.components(),
            [-1., 0., 0.]
        );
    }

    #[test]
    fn sphere_box_margin_and_box_face_reduction() {
        let size = V::new(2., 2., 2.);
        let frame = Transform {
            rows: BASIS,
            origin: Y,
        };
        let hit = sphere_box(&frame, size * 0.5, 0.125, Y * 2.5, 0.5, 0.).unwrap();
        assert_eq!(hit.depth, -0.125);
        assert_eq!(hit.point.components(), [0., 2.125, 0.]);
        let count = |x: f32, limit: i32| unsafe {
            let mut out = MaybeUninit::uninit();
            boxes::lich_manifold_boxes(
                &ZERO,
                &BASIS,
                &size,
                &(V::X * x),
                &BASIS,
                &size,
                limit,
                out.as_mut_ptr(),
            )
        };
        assert_eq!(count(1.5, 8), 4);
        assert_eq!(count(1.5, 2), 2);
        assert_eq!(count(2.1, 4), 0);
    }
}
#[path = "contact_cache.rs"]
pub(super) mod api;

#[path = "collision_api.rs"]
pub(super) mod algorithms;
