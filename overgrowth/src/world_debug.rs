// Rust port of Bullet 2.89 dynamics debug views for Overgrowth's joints.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::super::{
    cone_twist::api as cone,
    joints::{
        api::{pivot, point_joint},
        six::public as six,
    },
    scalar,
};
use super::*;
use dynamics::{add, apply, multiply, rows};
const BLACK: Vector = Vector::new([0.; 3]);
fn point(t: &Transform, v: Vector) -> Vector {
    Vector::new(add(t.origin.xyz, apply(rows(&t.basis), v.xyz)))
}
fn frame(a: &Transform, b: &Transform) -> Transform {
    Transform {
        basis: multiply(rows(&a.basis), rows(&b.basis)).map(Vector::new),
        origin: point(a, b.origin),
    }
}
fn axis(t: &Transform, i: usize) -> Vector {
    Vector::new(t.basis.map(|v| v.xyz[i]))
}
type Arc = extern "C" fn(Raw, &Vector, &Vector, &Vector, f32, f32, f32, f32, &Vector, bool, f32);
type Line = extern "C" fn(Raw, &Vector, &Vector, &Vector);
type Patch =
    extern "C" fn(Raw, &Vector, &Vector, &Vector, f32, f32, f32, f32, f32, &Vector, f32, bool);
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld14debugDrawWorldEv")]
pub(super) unsafe extern "C" fn draw(w: W) {
    unsafe {
        collision::draw(w.cast());
        let d = drawer(w);
        if d.is_null() {
            return;
        }
        let mode = collision::display::mode(d);
        if mode & 0x1800 != 0 {
            let n = method::<extern "C" fn(W) -> i32>(w.cast(), 27)(w);
            for i in (0..n).rev() {
                let j = method::<extern "C" fn(W, i32) -> C>(w.cast(), 28)(w, i);
                method::<extern "C" fn(W, C)>(w.cast(), 44)(w, j)
            }
        }
        if mode & 0x4003 != 0 {
            for i in 0..(*w).actions.len as usize {
                let a = *(*w).actions.data.add(i);
                method::<extern "C" fn(Raw, Raw)>(a, 3)(a, (*w).scene.debug)
            }
        }
        method::<extern "C" fn(Raw)>(d, 26)(d)
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld19debugDrawConstraintEP17btTypedConstraint")]
pub(super) unsafe extern "C" fn draw_joint(w: W, j: C) {
    unsafe {
        let d = drawer(w);
        let len = (*j).size;
        if len <= 0. || d.is_null() {
            return;
        }
        let mode = collision::display::mode(d);
        let frames = mode & 2048 != 0;
        let limits = mode & 4096 != 0;
        let [a, b] = [(*j).a, (*j).b].map(|x| (*x).co.world);
        let show = |t: &Transform| method::<extern "C" fn(Raw, &Transform, f32)>(d, 16)(d, t, len);
        let arc = |o: &Vector, n: Vector, x: Vector, [lo, hi]: [f32; 2], sector: bool| {
            method::<Arc>(d, 17)(d, o, &n, &x, len, len, lo, hi, &BLACK, sector, 10.)
        };
        let both = |[x, y]: [Transform; 2]| {
            let x = frame(&a, &x);
            let y = frame(&b, &y);
            if frames {
                show(&x);
                show(&y)
            }
            [x, y]
        };
        match (*j).kind {
            3 => {
                let [x, y] = point_joint::pivots(j);
                show(&Transform {
                    origin: point(&a, x),
                    ..bodies::INITIAL
                });
                if frames {
                    show(&Transform {
                        origin: point(&b, y),
                        ..bodies::INITIAL
                    })
                }
            }
            4 => {
                let (pair, [lo, hi], sector) = pivot::draw_info(j);
                let [_, t] = both(pair);
                if limits && lo != hi {
                    let bounds = if sector {
                        [lo, hi]
                    } else {
                        [0., std::f32::consts::TAU]
                    };
                    arc(&t.origin, axis(&t, 2), axis(&t, 0), bounds, sector);
                }
            }
            5 => {
                let (pair, angle, span) = cone::draw_info(j);
                let [x, y] = both(pair);
                if !limits {
                    return;
                }
                let p = |i: i32| {
                    point(
                        &y,
                        cone::draw_point(j, f32::from_bits(0x40c90fda) * i as f32 / 32., len),
                    )
                };
                let mut last = p(31);
                let line = method::<Line>(d, 4);
                for i in 0..32 {
                    let next = p(i);
                    line(d, &last, &next, &BLACK);
                    if i % 4 == 0 {
                        line(d, &y.origin, &next, &BLACK)
                    }
                    last = next
                }
                let t = if (*(*j).b).inv_mass > 0. { y } else { x };
                arc(
                    &t.origin,
                    axis(&t, 0),
                    axis(&t, 1),
                    [-angle - span, -angle + span],
                    true,
                );
            }
            6 | 9 => {
                let info = six::draw_info(j);
                let x = info.a;
                let y = info.b;
                if frames {
                    show(&x);
                    show(&y)
                }
                if !limits {
                    return;
                }
                let [[lo, hi], [m, n], [r, s]] = info.limits;
                method::<Patch>(d, 18)(
                    d,
                    &y.origin,
                    &axis(&x, 2),
                    &axis(&x, 0),
                    len * 0.9,
                    m,
                    n,
                    r,
                    s,
                    &BLACK,
                    10.,
                    true,
                );
                let [_, ay, az] = info.angle.xyz;
                let (cy, sy, cz, sz) = (
                    scalar::cos(ay),
                    scalar::sin(ay),
                    scalar::cos(az),
                    scalar::sin(az),
                );
                let [u, v, w] = axis(&x, 1).xyz;
                let base = Vector::new([
                    cy * cz * u + cy * sz * v - sy * w,
                    -sz * u + cz * v,
                    cz * sy * u + sz * sy * v + cy * w,
                ]);
                let normal = Vector::new(axis(&y, 0).xyz.map(|f| -f));
                if lo > hi {
                    arc(
                        &y.origin,
                        normal,
                        base,
                        [-std::f32::consts::PI, std::f32::consts::PI],
                        false,
                    )
                } else if lo < hi {
                    arc(&y.origin, normal, base, [lo, hi], true)
                }
                let [l, h] = info.linear;
                method::<extern "C" fn(Raw, &Vector, &Vector, &Transform, &Vector)>(d, 20)(
                    d, &l, &h, &x, &BLACK,
                )
            }
            _ => (),
        }
    }
}
