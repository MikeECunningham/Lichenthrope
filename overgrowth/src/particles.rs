// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Source/Graphics/particles.cpp. Each worker advances one private state,
//! including read-only scene queries. The main thread consumes the recorded
//! hits, draws random decal angles, and removes expired particles in reverse
//! list order. Rendering never changes that list's order.
use crate::movement::affine::{product, translated};
use crate::movement::rotation::relative_rotation;
use crate::movement::{Quaternion, Vec3};
use crate::physics::scalar::{acos, cos, sin, sqrt};
use crate::quaternions::lich_q_axis;
use std::ffi::c_void;
type Matrix = [f32; 16];
const IDENTITY: Matrix = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];
type Color = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    position: Vec3,
    size: f32,
    color: Color,
    rotation: f32,
}
#[repr(C)]
#[derive(Default)]
pub struct State {
    current: Sample,
    previous: Sample,
    velocity: Vec3,
    age: f32,
    spin: f32,
    initial_size: f32,
    initial_opacity: f32,
    collided: bool,
}
#[repr(C)]
pub struct Emitter {
    size: [f32; 2],
    speed: [f32; 2],
    low: Color,
    high: Color,
    ramp: f32,
    no_rotation: bool,
}
#[repr(C)]
#[derive(Default)]
pub struct Dynamics {
    inertia: f32,
    gravity: f32,
    wind: f32,
    size_decay: f32,
    opacity_decay: f32,
    ramp: f32,
    expansion: f32,
    dispersion: f32,
    expand: bool,
    disperse: bool,
    collision: bool,
    characters: bool,
    destroy: bool,
}
#[repr(C)]
#[derive(Default)]
pub struct Hit {
    point: Vec3,
    normal: Vec3,
    character: i32,
    kind: u8,
    first: bool,
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_particle_tint(color: &mut Color, tint: &Vec3) {
    color[0] *= tint.0;
    color[1] *= tint.1;
    color[2] *= tint.2;
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_particle_emit(
    state: &mut State,
    asset: &Emitter,
    pos: &Vec3,
    vel: &Vec3,
    tint: &Vec3,
    range: extern "C" fn(f32, f32) -> f32,
    random: extern "C" fn() -> i32,
) {
    let size = range(asset.size[0], asset.size[1]) * 0.5;
    let mut color = std::array::from_fn(|i| range(asset.low[i], asset.high[i]));
    lich_particle_tint(&mut color, tint);
    let initial_opacity = color[3];
    if asset.ramp > 0. {
        color[3] = 0.;
    }
    let (spin, rotation) = if asset.no_rotation {
        (0., 0.)
    } else {
        (
            range(asset.speed[0], asset.speed[1]),
            (random() % 720).abs() as f32 - 360.,
        )
    };
    let current = Sample {
        position: *pos,
        size,
        color,
        rotation,
    };
    *state = State {
        current,
        previous: current,
        velocity: *vel,
        age: 0.,
        spin,
        initial_size: size,
        initial_opacity,
        collided: false,
    };
}

type Wind = extern "C" fn(&Vec3, f32, &mut Vec3);
type Ray = extern "C" fn(*mut c_void, bool, &Vec3, &Vec3, &mut Vec3, &mut Vec3) -> i32;
#[unsafe(no_mangle)]
pub extern "C" fn lich_particle_step(
    s: &mut State,
    d: &Dynamics,
    gravity: &Vec3,
    dt: f32,
    time: f32,
    video_ended: bool,
    hit: &mut Hit,
    graph: *mut c_void,
    wind_at: Wind,
    trace: Ray,
) {
    s.previous = s.current;
    let p = &mut s.current;
    if video_ended {
        p.size = 0.;
        p.color[3] = 0.;
    }
    p.position = p.position + s.velocity * dt;
    s.age += dt;
    let mut wind = Vec3::ZERO;
    wind_at(&p.position, time, &mut wind);
    s.velocity = s.velocity * d.inertia + *gravity * d.gravity * dt + wind * d.wind * dt;
    p.size = if d.expand {
        s.initial_size * sqrt(s.age * d.expansion)
    } else {
        p.size - d.size_decay * dt
    };
    p.color[3] = if d.disperse {
        let f = s.initial_size / (p.size + s.initial_size);
        (f * f * d.dispersion).min(1.) * ((s.age + 0.05) * 10.).min(1.) * s.initial_opacity - 0.1
    } else {
        let mut opacity = s.initial_opacity - d.opacity_decay * s.age;
        if s.age < d.ramp {
            opacity *= s.age / d.ramp;
        }
        opacity
    };
    p.rotation += dt * s.spin * 0.3 / (p.size / s.initial_size);
    hit.kind = 0;
    if d.collision {
        let start = s.previous.position;
        let surface = trace(
            graph,
            false,
            &start,
            &p.position,
            &mut hit.point,
            &mut hit.normal,
        ) != -1;
        // A surface blocks character queries beyond its point. A nearer
        // character overrides the surface contact and its normal.
        let end = if surface { hit.point } else { p.position };
        let id = if d.characters {
            trace(graph, true, &start, &end, &mut hit.point, &mut hit.normal)
        } else {
            -1
        };
        if surface || id != -1 {
            if d.destroy {
                p.color[3] = 0.;
            }
            hit.kind = if id != -1 { 2 } else { 1 };
            hit.character = id;
            hit.first = !s.collided;
            s.collided = true;
        }
    }
    if s.age == dt {
        s.previous = *p;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_particle_interpolate(
    prev: &Sample,
    now: &Sample,
    t: f32,
    camera: &Vec3,
    out: &mut Sample,
) -> f32 {
    let mix = |a: f32, b: f32| a * (1. - t) + b * t;
    out.position = prev.position * (1. - t) + now.position * t;
    out.size = mix(prev.size, now.size);
    out.rotation = mix(prev.rotation, now.rotation);
    // Overgrowth's vec4 multiplication and addition preserve the left w.
    out.color = std::array::from_fn(|i| {
        if i == 3 {
            prev.color[3]
        } else {
            mix(prev.color[i], now.color[i])
        }
    });
    let delta = out.position - *camera;
    delta.dot(delta)
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_particle_expired(size: f32, opacity: f32) -> bool {
    crate::physics::abi_bool::canonical(opacity <= 0. || size <= 0.)
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_particle_gain(velocity: &Vec3, size: f32) -> f32 {
    (velocity.dot(*velocity) * 0.2 * size).min(1.)
}

fn length(v: Vec3) -> f32 {
    sqrt(v.dot(v))
}
fn axes(x: Vec3, y: Vec3, z: Vec3) -> Matrix {
    [
        x.0, x.1, x.2, 0., y.0, y.1, y.2, 0., z.0, z.1, z.2, 0., 0., 0., 0., 1.,
    ]
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_particle_normal(normal: &Vec3, rotation: &mut Quaternion) {
    let cosine = sqrt((1. + Vec3::UP.dot(*normal).min(1.)) / 2.);
    *rotation = Quaternion {
        axis: Vec3::UP.cross(*normal) * sqrt(1. - cosine * cosine),
        w: cosine,
    };
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_particle_decal(
    position: &Vec3,
    connected: &Vec3,
    normal: &Vec3,
    size: f32,
    mult: f32,
    center: &mut Vec3,
    scale: &mut Vec3,
    rotation: &mut Quaternion,
) {
    let mut dir = *connected - *position;
    let span = length(dir);
    if span < 0.01 {
        let Vec3(x, y, z) = *normal * -1.;
        dir = if x != 0. || y != 0. {
            Vec3(-y, x, z)
        } else {
            Vec3(x, -z, y)
        };
    }
    let width = size * mult;
    let height = span.min(width * 3.) + width;
    *center = (*position + *connected) * 0.5;
    *scale = Vec3(width, height, height);
    let right = normal.cross(dir.normalized()).normalized();
    let facing = normal.cross(right).normalized();
    *rotation = relative_rotation(&axes(right * -1., *normal, facing));
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_particle_spin(base: &Quaternion, angle: f32, out: &mut Quaternion) {
    *out = base.multiply(lich_q_axis(&Vec3::UP, angle, false));
}

#[repr(C)]
pub struct View {
    position: Vec3,
    facing: Vec3,
    up: Vec3,
    light: Vec3,
}
#[repr(C)]
pub struct Style {
    speed: f32,
    velocity_axis: bool,
    stretch: bool,
    squash: bool,
}
struct Billboard {
    pos: Vec3,
    right: Vec3,
    up: Vec3,
    facing: Vec3,
    size: f32,
}

fn rotate(p: Vec3, n: Vec3, angle: f32) -> Vec3 {
    // AngleAxisRotationRadian uses cross(point,axis).
    let c = cos(angle);
    p * c + n * p.dot(n) * (1. - c) + p.cross(n) * sin(angle)
}

fn billboard(p: &Sample, velocity: Vec3, view: &View, style: &Style) -> Billboard {
    let mut look = view.position - p.position;
    let distance = length(look);
    if distance > 0. {
        look = look / distance;
    }
    let mut facing = if style.velocity_axis || style.stretch {
        look
    } else {
        view.facing
    };
    let mut up = if !style.velocity_axis {
        rotate(
            view.up,
            facing,
            p.rotation * ((std::f64::consts::PI / 180.) as f32),
        )
    } else if style.stretch {
        velocity / sqrt(length(velocity)) * 2. * style.speed
    } else {
        velocity.normalized()
    };
    let right = up.cross(facing).normalized();
    if style.squash {
        if style.stretch {
            let speed = length(up);
            let v = 1. - 0.2 / speed / speed;
            if facing.normalized().dot(up.normalized()).abs() > v {
                up = rotate(facing * speed, right, acos(v.clamp(-1., 1.)));
            }
        } else if facing.dot(up).abs() > 0.8 {
            up = rotate(facing, right, acos(0.8));
        }
    }
    if style.velocity_axis {
        facing = up.cross(right).normalized();
    }
    let offset = p.size * 0.5;
    Billboard {
        pos: p.position + look * offset,
        right,
        up,
        facing,
        size: p.size * ((distance - offset) / distance),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_particle_instance(
    p: &Sample,
    velocity: &Vec3,
    view: &View,
    style: &Style,
    m: &mut Matrix,
) {
    let b = billboard(p, *velocity, view, style);
    let rotation = axes(b.right, b.up.normalized(), b.facing);
    let mut scale = IDENTITY;
    scale[0] = b.size;
    scale[5] = b.size * length(b.up);
    scale[10] = b.size;
    *m = product(&product(&translated(IDENTITY, b.pos), &rotation), &scale);
}

fn quad(out: &mut [f32; 44], corners: [Vec3; 4], Vec3(a, b, c): Vec3, Vec3(d, e, f): Vec3) {
    for (i, Vec3(x, y, z)) in corners.into_iter().enumerate() {
        let [u, v] = [[1., 1.], [0., 1.], [0., 0.], [1., 0.]][i];
        out[i * 11..i * 11 + 11].copy_from_slice(&[u, v, x, y, z, a, b, c, d, e, f]);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_particle_quad(
    p: &Sample,
    velocity: &Vec3,
    v: &View,
    style: &Style,
    color: bool,
    out: &mut [f32; 44],
) -> bool {
    let b = if color {
        if (v.position - p.position).dot(v.facing) > 0. {
            return false;
        }
        billboard(p, *velocity, v, style)
    } else {
        let facing = v.light.normalized();
        let right = facing.cross(Vec3(0., -1., 0.));
        Billboard {
            pos: p.position,
            right,
            up: right.cross(facing),
            facing,
            size: p.size,
        }
    };
    let a = (b.up + b.right) * b.size;
    let c = (b.up - b.right) * b.size;
    quad(
        out,
        [b.pos + a, b.pos + c, b.pos - a, b.pos - c],
        b.right,
        b.facing,
    );
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_particle_ribbon(
    a: &Vec3,
    b: &Vec3,
    width: f32,
    v: &View,
    color: bool,
    out: &mut [f32; 44],
) -> bool {
    let center = (*a + *b) * 0.5;
    let look = if color {
        (v.position - center).normalized()
    } else {
        v.light
    };
    if color && look.dot(v.facing) > 0. {
        return false;
    }
    let up = *b - *a;
    let right = up.normalized().cross(look).normalized();
    let across = right * width;
    quad(
        out,
        [
            center + up + across,
            center + up - across,
            center - up - across,
            center - up + across,
        ],
        right,
        up.cross(right).normalized(),
    );
    true
}

/// Draw-only descriptors. The opaque pointer follows its key, but never
/// participates in the ordering or gets dereferenced in Rust.
#[repr(C)]
pub struct Draw {
    asset: i32,
    id: u32,
    distance: f32,
    particle: *mut c_void,
}

/// # Safety
/// The scene supplies an exclusive contiguous slice of `count` descriptors
/// until this synchronous sort returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_particle_sort(items: *mut Draw, count: usize) {
    if count < 2 {
        return;
    }
    let items = unsafe { std::slice::from_raw_parts_mut(items, count) };
    items.sort_unstable_by(|a, b| {
        a.asset
            .cmp(&b.asset)
            .then_with(|| b.distance.total_cmp(&a.distance))
            .then_with(|| a.id.cmp(&b.id))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn render_order_uses_assets_then_back_to_front_then_creation_order() {
        let entry = |asset, id, distance| Draw {
            asset,
            id,
            distance,
            particle: std::ptr::null_mut(),
        };
        let mut list = [
            entry(2, 10, 30.),
            entry(3, 20, 60.),
            entry(2, 15, 35.),
            entry(2, 5, 30.),
        ];
        unsafe {
            lich_particle_sort(list.as_mut_ptr(), list.len());
        }
        assert_eq!(list.map(|e| e.id), [15, 5, 10, 20]);
    }

    #[test]
    fn transparency_uses_previous_sample_and_distance_uses_interpolated_position() {
        let a = Sample {
            color: [0., 0., 0., 0.8],
            ..Sample::default()
        };
        let b = Sample {
            color: [1., 1., 1., 0.2],
            position: Vec3(4., 0., 0.),
            ..Sample::default()
        };
        let mut out = Sample::default();
        let distance = lich_particle_interpolate(&a, &b, 0.25, &Vec3::ZERO, &mut out);
        assert_eq!(out.color, [0.25, 0.25, 0.25, 0.8]);
        assert_eq!(distance, 1.);
    }

    extern "C" fn wind(pos: &Vec3, _: f32, out: &mut Vec3) {
        *out = *pos;
    }
    extern "C" fn ray(
        _: *mut c_void,
        character: bool,
        from: &Vec3,
        to: &Vec3,
        point: &mut Vec3,
        normal: &mut Vec3,
    ) -> i32 {
        *point = (*from + *to) * 0.5;
        *normal = Vec3::UP;
        if character { 17 } else { 0 }
    }
    #[test]
    fn character_check_ends_at_first_surface_and_callbacks_fire_only_once() {
        let mut s = State {
            velocity: Vec3(8., 0., 0.),
            initial_size: 1.,
            initial_opacity: 1.,
            ..State::default()
        };
        s.current.size = 1.;
        let d = Dynamics {
            inertia: 1.,
            wind: 1.,
            collision: true,
            characters: true,
            destroy: true,
            ..Dynamics::default()
        };
        let mut hit = Hit::default();
        let advance = |s: &mut State, h: &mut Hit| {
            lich_particle_step(
                s,
                &d,
                &Vec3::ZERO,
                0.5,
                0.,
                false,
                h,
                std::ptr::null_mut(),
                wind,
                ray,
            )
        };
        advance(&mut s, &mut hit);
        assert_eq!((hit.character, hit.kind, hit.first), (17, 2, true));
        assert_eq!(hit.point, Vec3(1., 0., 0.));
        assert_eq!(s.velocity, Vec3(10., 0., 0.));
        assert_eq!(s.current, s.previous);
        assert!(lich_particle_expired(s.current.size, s.current.color[3]));
        advance(&mut s, &mut hit);
        assert!(!hit.first);
        assert_ne!(s.current, s.previous);
    }

    #[test]
    fn connections_behind_camera_are_skipped_in_color_but_emit_depth_geometry() {
        let view = View {
            position: Vec3::ZERO,
            facing: Vec3(0., 0., -1.),
            up: Vec3::UP,
            light: Vec3(0., 0., 1.),
        };
        let mut vertices = [0.; 44];
        let a = Vec3(0., 0., 1.);
        let b = Vec3(0., 1., 1.);
        assert!(!lich_particle_ribbon(
            &a,
            &b,
            0.25,
            &view,
            true,
            &mut vertices
        ));
        assert!(lich_particle_ribbon(
            &a,
            &b,
            0.25,
            &view,
            false,
            &mut vertices
        ));
        assert_eq!(&vertices[..5], &[1., 1., 0.25, 1.5, 1.]);
    }
}
