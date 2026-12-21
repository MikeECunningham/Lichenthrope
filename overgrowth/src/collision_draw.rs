// Altered Rust port of btCollisionWorld debug drawing.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    compound,
    polyhedron::api::Hull,
    shapes::{add as plus, scale},
};
use super::*;
use crate::collision::{cross, dot, sub};
const YELLOW: Vector = vector([1., 1., 0.]);
pub(in super::super) unsafe fn mode(d: Raw) -> i32 {
    unsafe { method::<extern "C" fn(Raw) -> i32>(d, 14)(d) }
}
fn apply(t: &Transform, p: Vector) -> Vector {
    vector(plus(t.rows.map(|r| dot(r.0, p.0)), t.origin.0))
}
unsafe fn line(d: Raw, a: Vector, b: Vector, c: &Vector) {
    unsafe { method::<extern "C" fn(Raw, &Vector, &Vector, &Vector)>(d, 4)(d, &a, &b, c) }
}
#[repr(C)]
struct Mesh {
    table: *const (),
    debug: Raw,
    world: Transform,
    color: Vector,
}
extern "C" fn nop(_: Raw) {}
static TRI: Pointers<3> = Pointers([nop as *const (), nop as *const (), triangle as *const ()]);
unsafe extern "C" fn triangle(m: &Mesh, v: &[Vector; 3], _part: i32, _index: i32) {
    unsafe {
        let [a, b, c] = v.map(|x| apply(&m.world, x));
        let d = m.debug;
        if mode(d) & (1 << 14) != 0 {
            let center = scale(plus(plus(a.0, b.0), c.0), 1. / 3.);
            let normal = cross(sub(b.0, a.0), sub(c.0, a.0));
            let end = plus(center, scale(normal, 1. / dot(normal, normal).sqrt()));
            line(d, vector(center), vector(end), &YELLOW)
        }
        for (p, q) in [(a, b), (b, c), (c, a)] {
            line(d, p, q, &m.color)
        }
    }
}
unsafe fn poly(d: Raw, s: Object, t: &Transform, c: &Vector) {
    unsafe {
        let hull = read::<*const Hull>(s, 72);
        if hull.is_null() {
            let count = method::<extern "C" fn(Object) -> i32>(s, 26)(s);
            for i in 0..count {
                let mut a = ZERO;
                let mut b = ZERO;
                method::<extern "C" fn(Object, i32, *mut Vector, *mut Vector)>(s, 27)(
                    s, i, &mut a, &mut b,
                );
                line(d, apply(t, a), apply(t, b), c)
            }
            return;
        }
        let h = &*hull;
        for i in 0..h.faces.len as usize {
            let f = &*h.faces.data.add(i);
            let n = f.indices.len as usize;
            if n == 0 {
                continue;
            }
            let vert = |i: usize| *h.vertices.data.add(*f.indices.data.add(i) as usize);
            let mut last = vert(n - 1);
            let mut total = [0.; 3];
            for j in 0..n {
                let p = vert(j);
                total = plus(total, p.0);
                line(d, apply(t, last), apply(t, p), c);
                last = p
            }
            if mode(d) & (1 << 14) != 0 {
                let center = scale(total, 1. / n as f32);
                let [x, y, z, _] = f.plane;
                line(
                    d,
                    apply(t, vector(center)),
                    apply(t, vector(plus(center, [x, y, z]))),
                    &YELLOW,
                )
            }
        }
    }
}
type Draw = extern "C" fn(W, &Transform, Object, &Vector);
type Solid = extern "C" fn(Raw, f32, f32, i32, &Transform, &Vector);
#[unsafe(export_name = "_ZN16btCollisionWorld15debugDrawObjectERK11btTransformPK16btCollisionShapeRK9btVector3")]
pub(super) unsafe extern "C" fn draw_object(w: W, t: &Transform, s: Object, c: &Vector) {
    unsafe {
        let d = method::<extern "C" fn(W) -> Raw>(w.cast(), 5)(w);
        if d.is_null() {
            return;
        }
        if mode(d) & (1 << 15) != 0 {
            method::<extern "C" fn(Raw, &Transform, f32)>(d, 16)(d, t, 0.1)
        }
        let kind = read::<i32>(s, 8);
        let margin = || method::<extern "C" fn(Object) -> f32>(s, 12)(s);
        let dims = || read::<Vector>(s, 44).0;
        let sphere = |r: f32, t: &Transform| {
            method::<extern "C" fn(Raw, f32, &Transform, &Vector)>(d, 6)(d, r, t, c)
        };
        match kind {
            31 => compound::api::each_reverse(s, t, |child, x| {
                method::<Draw>(w.cast(), 7)(w, x, child, c)
            }),
            0 => {
                let hi = vector(plus(dims(), [margin(); 3]));
                let lo = vector(hi.0.map(|x| -x));
                method::<extern "C" fn(Raw, &Vector, &Vector, &Transform, &Vector)>(d, 20)(
                    d, &lo, &hi, t, c,
                )
            }
            8 => sphere(margin(), t),
            9 => {
                let centers = &*bt_abi::field::<Array<Vector>>(s.cast_mut(), 104);
                let radii = &*bt_abi::field::<Array<f32>>(s.cast_mut(), 136);
                for i in (0..centers.len as usize).rev() {
                    let child = Transform {
                        origin: apply(t, *centers.data.add(i)),
                        ..*t
                    };
                    sphere(*radii.data.add(i), &child)
                }
            }
            10 | 13 => {
                let up = read::<i32>(s, 68);
                let (r, h, slot) = if kind == 10 {
                    let v = dims();
                    (v[(up as usize + 2) % 3], v[up as usize], 21)
                } else {
                    let v = plus(dims(), [margin(); 3]);
                    (v[(up == 0) as usize], v[up as usize], 22)
                };
                method::<Solid>(d, slot)(d, r, h, up, t, c)
            }
            11 => method::<Solid>(d, 23)(d, read(s, 72), read(s, 76), read(s, 84), t, c),
            28 => method::<extern "C" fn(Raw, &Vector, f32, &Transform, &Vector)>(d, 24)(
                d,
                &read(s, 64),
                read(s, 80),
                t,
                c,
            ),
            _ => {
                if (0..7).contains(&kind) {
                    poly(d, s, t, c)
                }
                if (21..30).contains(&kind) || kind == 3 {
                    let mut mesh = Mesh {
                        table: TRI.0.as_ptr().cast(),
                        debug: d,
                        world: *t,
                        color: *c,
                    };
                    let (target, slot) = if kind == 3 {
                        (read::<Object>(s, 120), 2)
                    } else {
                        (s, 16)
                    };
                    method::<extern "C" fn(Object, *mut Mesh, &Vector, &Vector)>(target, slot)(
                        target,
                        &mut mesh,
                        &vector([-1e18; 3]),
                        &vector([1e18; 3]),
                    );
                }
            }
        }
    }
}
#[repr(C)]
struct Colors([Vector; 7]);
#[unsafe(export_name = "_ZN16btCollisionWorld14debugDrawWorldEv")]
pub(in super::super) unsafe extern "C" fn draw(w: W) {
    unsafe {
        let d = method::<extern "C" fn(W) -> Raw>(w.cast(), 5)(w);
        if d.is_null() {
            return;
        }
        method::<extern "C" fn(Raw)>(d, 25)(d);
        let colors = method::<extern "C" fn(Raw) -> Colors>(d, 2)(d).0;
        let mode = mode(d);
        let dispatcher = (*w).dispatcher;
        if mode & 8 != 0 && !dispatcher.is_null() {
            let count = method::<extern "C" fn(Raw) -> i32>(dispatcher, 9)(dispatcher);
            for i in 0..count {
                let m = method::<extern "C" fn(Raw, i32) -> *const Manifold>(dispatcher, 10)(
                    dispatcher, i,
                );
                for j in 0..(*m).count as usize {
                    let p = (*m).points[j].as_ptr().cast();
                    type Contact = extern "C" fn(Raw, &Vector, &Vector, f32, i32, &Vector);
                    method::<Contact>(d, 10)(
                        d,
                        &read(p, 32),
                        &read(p, 64),
                        read(p, 80),
                        read(p, 168),
                        &colors[6],
                    );
                }
            }
        }
        if mode & 3 == 0 {
            return;
        }
        for i in 0..(*w).objects.len as usize {
            let b = *(*w).objects.data.add(i);
            if (*b).flags & 32 != 0 {
                continue;
            }
            if mode & 1 != 0 {
                let c = if (*b).flags & 256 != 0 {
                    read(b.cast(), 356)
                } else if (1..=5).contains(&(*b).activation) {
                    colors[(*b).activation as usize - 1]
                } else {
                    vector([0.3; 3])
                };
                method::<Draw>(w.cast(), 7)(w, pose(b), (*b).shape, &c)
            }
            if mode & 2 != 0 {
                let [mut lo, mut hi] = bounds(b);
                let continuous = (*w).info.continuous && (*b).kind == 2 && (*b).flags & 3 == 0;
                let [l, h] = if continuous {
                    shape::aabb((*b).shape, &*(&raw const (*b).previous).cast())
                } else {
                    [ZERO; 2]
                };
                dbvt::lich_bt_world_bounds(
                    &mut lo.0,
                    &mut hi.0,
                    &l.0,
                    &h.0,
                    continuous,
                    contacts::BREAKING.get(),
                    true,
                );
                method::<extern "C" fn(Raw, &Vector, &Vector, &Vector)>(d, 15)(
                    d, &lo, &hi, &colors[5],
                )
            }
        }
    }
}
