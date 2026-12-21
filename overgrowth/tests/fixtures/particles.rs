// SPDX-License-Identifier: Apache-2.0
// Reference executable only. Keep C++ callbacks and layouts out of the game.
use model::*;
use movement::{Quaternion, Vec3};
type Ray = extern "C" fn(Ptr, bool, &Vec3, &Vec3, &mut Vec3, &mut Vec3) -> i32;
type Range = extern "C" fn(f32, f32) -> f32;
type DrawNumber = extern "C" fn() -> i32;
const _: () = {
    assert!(size_of::<Sample>() == 36 && size_of::<State>() == 104);
    assert!(size_of::<Emitter>() == 56 && size_of::<Dynamics>() == 40);
    assert!(size_of::<Hit>() == 32 && size_of::<View>() == 48 && size_of::<Style>() == 8);
    assert!(size_of::<Draw<Ptr>>() == 24);
};

mod random {
    use super::*;
    use std::cell::Cell;
    thread_local! {
        pub static SOURCE: Cell<Option<(Range, DrawNumber)>> = const { Cell::new(None) };
    }
    pub fn range(min: f32, max: f32) -> f32 {
        SOURCE.get().unwrap().0(min, max)
    }
    pub fn draw() -> i32 {
        SOURCE.get().unwrap().1()
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_particle_emit(
    s: &mut State,
    e: &Emitter,
    p: &Vec3,
    v: &Vec3,
    c: &Vec3,
    range: Range,
    draw: DrawNumber,
) {
    random::SOURCE.set(Some((range, draw)));
    emit(s, e, p, v, c);
    random::SOURCE.set(None);
}

#[unsafe(no_mangle)]
extern "C" fn lich_particle_step(
    s: &mut State,
    d: &Dynamics,
    g: &Vec3,
    dt: f32,
    time: f32,
    ended: bool,
    hit: &mut Hit,
    scene: Ptr,
    _: extern "C" fn(&Vec3, f32, &mut Vec3),
    ray: Ray,
) {
    integrate(
        s,
        d,
        Field {
            gravity: *g,
            dt,
            time,
        },
        ended,
    );
    if !ended && d.collision {
        *hit = cast(
            s.previous.position,
            s.current.position,
            d.characters,
            |actors, a, b| {
                let (mut point, mut normal) = (Vec3::default(), Vec3::default());
                let id = ray(scene, actors, &a, &b, &mut point, &mut normal);
                (id >= 0).then_some((id, point, normal))
            },
        );
        resolve(s, dt, d.destroy, hit);
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_particle_sort(items: &mut [Draw<Ptr>; 4], n: usize) {
    assert_eq!(items.len(), n);
    sort(items);
}

#[unsafe(no_mangle)]
extern "C" fn lich_particle_decal(
    p: &Vec3,
    c: &Vec3,
    n: &Vec3,
    size: f32,
    mult: f32,
    center: &mut Vec3,
    scale: &mut Vec3,
    q: &mut Quaternion,
) {
    (*center, *scale, *q) = decal(p, c, n, size, mult);
}

#[unsafe(no_mangle)]
extern "C" fn lich_particle_normal(n: &Vec3, q: &mut Quaternion) {
    *q = normal(n);
}
#[unsafe(no_mangle)]
extern "C" fn lich_particle_spin(base: &Quaternion, angle: f32, q: &mut Quaternion) {
    *q = spin(base, angle);
}
#[unsafe(no_mangle)]
extern "C" fn lich_particle_tint(c: &mut Color, t: &Vec3) {
    tint(c, t);
}
#[unsafe(no_mangle)]
extern "C" fn lich_particle_gain(v: &Vec3, s: f32) -> f32 {
    gain(v, s)
}
#[unsafe(no_mangle)]
extern "C" fn lich_particle_interpolate(
    a: &Sample,
    b: &Sample,
    t: f32,
    cam: &Vec3,
    out: &mut Sample,
) -> f32 {
    interpolate(a, b, t, cam, out)
}
#[unsafe(no_mangle)]
extern "C" fn lich_particle_instance(
    p: &Sample,
    v: &Vec3,
    view: &View,
    style: &Style,
    out: &mut [f32; 16],
) {
    instance(p, v, view, style, out)
}
#[unsafe(no_mangle)]
extern "C" fn lich_particle_quad(
    p: &Sample,
    v: &Vec3,
    view: &View,
    style: &Style,
    color: bool,
    out: &mut [f32; 44],
) -> bool {
    draw_quad(p, v, view, style, color, out)
}
#[unsafe(no_mangle)]
extern "C" fn lich_particle_ribbon(
    a: &Vec3,
    b: &Vec3,
    width: f32,
    view: &View,
    color: bool,
    out: &mut [f32; 44],
) -> bool {
    ribbon(a, b, width, view, color, out)
}
