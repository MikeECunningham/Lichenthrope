// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Source/Graphics/particles.cpp. Each worker advances one private state,
//! including read-only scene queries. The main thread consumes the recorded
//! hits, draws random decal angles, and removes expired particles in reverse
//! list order. Rendering never changes that list's order.
#![forbid(unsafe_code)]
use crate::movement::affine::{product, translated};
use crate::movement::rotation::relative_rotation;
use crate::movement::{Quaternion, Vec3};
use crate::quaternions::lich_q_axis;
use lichenthrope_physics::physics::scalar::{acos, cos, sin, sqrt};
type Matrix = [f32; 16];
const IDENTITY: Matrix = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];
pub(super) type Color = [f32; 4];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Sample {
    pub(super) position: Vec3,
    pub(super) size: f32,
    pub(super) color: Color,
    pub(super) rotation: f32,
}
#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub(super) struct State {
    pub(super) current: Sample,
    pub(super) previous: Sample,
    pub(super) velocity: Vec3,
    pub(super) age: f32,
    pub(super) spin: f32,
    pub(super) initial_size: f32,
    pub(super) initial_opacity: f32,
    pub(super) collided: bool,
}
pub(super) struct Emitter {
    pub(super) size: [f32; 2],
    pub(super) speed: [f32; 2],
    pub(super) low: Color,
    pub(super) high: Color,
    pub(super) ramp: f32,
    pub(super) no_rotation: bool,
}
#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub(super) struct Dynamics {
    pub(super) inertia: f32,
    pub(super) gravity: f32,
    pub(super) wind: f32,
    pub(super) size_decay: f32,
    pub(super) opacity_decay: f32,
    pub(super) ramp: f32,
    pub(super) expansion: f32,
    pub(super) dispersion: f32,
    pub(super) expand: bool,
    pub(super) disperse: bool,
    pub(super) collision: bool,
    pub(super) characters: bool,
    pub(super) destroy: bool,
}
#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub(super) struct Hit {
    pub(super) point: Vec3,
    pub(super) normal: Vec3,
    pub(super) character: i32,
    pub(super) kind: u8,
    pub(super) first: bool,
}

pub(super) fn tint(color: &mut Color, tint: &Vec3) {
    color[0] *= tint.0;
    color[1] *= tint.1;
    color[2] *= tint.2;
}
pub(super) fn emit(state: &mut State, asset: &Emitter, pos: &Vec3, vel: &Vec3, tint: &Vec3) {
    let range = crate::random::range;
    let size = range(asset.size[0], asset.size[1]) * 0.5;
    let mut color = std::array::from_fn(|i| range(asset.low[i], asset.high[i]));
    self::tint(&mut color, tint);
    let initial_opacity = color[3];
    if asset.ramp > 0. {
        color[3] = 0.;
    }
    let (spin, rotation) = if asset.no_rotation {
        (0., 0.)
    } else {
        (
            range(asset.speed[0], asset.speed[1]),
            (crate::random::draw() % 720).abs() as f32 - 360.,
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

/// The spatial field shared with grass and character scripts. Preserve
/// the original floating-point evaluation order and scalar functions.
pub fn wind_at(point: Vec3, time: f32, rate: f32) -> Vec3 {
    let Vec3(x, y, z) = point;
    let [x, y, z] = [
        x + time * 0.7 * rate,
        y + time * 0.3 * rate,
        z + time * 0.5 * rate,
    ];
    Vec3(
        sin(x) + cos(y * 1.3) + sin(z * 3.0),
        sin(x * 1.2) + cos(y * 1.8) + sin(z * 0.8),
        sin(x * 1.6) + cos(y * 0.5) + sin(z * 1.2),
    )
}

#[derive(Clone, Copy, Default)]
pub(super) struct Field {
    pub(super) gravity: Vec3,
    pub(super) dt: f32,
    pub(super) time: f32,
}

pub(super) fn integrate(
    s: &mut State,
    d: &Dynamics,
    Field { gravity, dt, time }: Field,
    video_ended: bool,
) {
    s.previous = s.current;
    let p = &mut s.current;
    if video_ended {
        p.size = 0.;
        p.color[3] = 0.;
        // Expansion and spin would revive the effect or divide by zero.
        return;
    }
    p.position = p.position + s.velocity * dt;
    s.age += dt;
    let wind = wind_at(p.position, time, 1.);
    s.velocity = s.velocity * d.inertia + gravity * d.gravity * dt + wind * d.wind * dt;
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
    if s.age == dt && !d.collision {
        s.previous = *p;
    }
}

/// A hit only references a stable character ID. Always clip the second
/// ray to the wall, even when the character query misses.
pub(super) fn cast(
    start: Vec3,
    end: Vec3,
    characters: bool,
    ray: impl Fn(bool, Vec3, Vec3) -> Option<(i32, Vec3, Vec3)>,
) -> Hit {
    let wall = ray(false, start, end);
    let end = wall.map_or(end, |(_, p, _)| p);
    if characters && let Some((character, point, normal)) = ray(true, start, end) {
        Hit {
            character,
            point,
            normal,
            kind: 2,
            first: false,
        }
    } else if let Some((_, point, normal)) = wall {
        Hit {
            character: -1,
            point,
            normal,
            kind: 1,
            first: false,
        }
    } else {
        Hit::default()
    }
}

pub(super) fn resolve(s: &mut State, dt: f32, destroy: bool, hit: &mut Hit) {
    if hit.kind != 0 {
        if destroy {
            s.current.color[3] = 0.;
        }
        hit.first = !s.collided;
        s.collided = true;
    }
    if s.age == dt {
        s.previous = s.current;
    }
}

pub(super) fn interpolate(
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

pub(super) fn expired(size: f32, opacity: f32) -> bool {
    opacity <= 0. || size <= 0.
}
pub(super) fn gain(velocity: &Vec3, size: f32) -> f32 {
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

pub(super) fn normal(normal: &Vec3) -> Quaternion {
    let cosine = sqrt((1. + Vec3::UP.dot(*normal).min(1.)) / 2.);
    Quaternion {
        axis: Vec3::UP.cross(*normal) * sqrt(1. - cosine * cosine),
        w: cosine,
    }
}

pub(super) fn decal(
    position: &Vec3,
    connected: &Vec3,
    normal: &Vec3,
    size: f32,
    mult: f32,
) -> (Vec3, Vec3, Quaternion) {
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
    let center = (*position + *connected) * 0.5;
    let scale = Vec3(width, height, height);
    let right = normal.cross(dir.normalized()).normalized();
    let facing = normal.cross(right).normalized();
    (
        center,
        scale,
        relative_rotation(&axes(right * -1., *normal, facing)),
    )
}
pub(super) fn spin(base: &Quaternion, angle: f32) -> Quaternion {
    base.multiply(lich_q_axis(&Vec3::UP, angle, false))
}

pub(super) struct View {
    pub(super) position: Vec3,
    pub(super) facing: Vec3,
    pub(super) up: Vec3,
    pub(super) light: Vec3,
}
pub(super) struct Style {
    pub(super) speed: f32,
    pub(super) velocity_axis: bool,
    pub(super) stretch: bool,
    pub(super) squash: bool,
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

pub(super) fn instance(p: &Sample, velocity: &Vec3, view: &View, style: &Style, m: &mut Matrix) {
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

pub(super) fn draw_quad(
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

pub(super) fn ribbon(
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

/// Material, distance and creation order are the only sort keys. Never
/// compare allocator addresses or Bevy's transient entity indices.
pub(super) struct Draw<T> {
    pub(super) asset: i32,
    pub(super) id: u32,
    pub(super) distance: f32,
    pub(super) particle: T,
}
pub(super) fn sort<T>(items: &mut [Draw<T>]) {
    items.sort_unstable_by(|a, b| {
        a.asset
            .cmp(&b.asset)
            .then_with(|| b.distance.total_cmp(&a.distance))
            .then_with(|| a.id.cmp(&b.id))
    });
}

pub(super) const INSTANCES: usize = 100;

pub(super) fn uniform_field(offset: i32, width: usize, words: usize) -> Option<usize> {
    let bytes = usize::try_from(offset).ok()?;
    let start = bytes / size_of::<f32>();
    let end = start.checked_add(INSTANCES.checked_mul(width)?)?;
    (bytes.is_multiple_of(size_of::<f32>()) && end <= words).then_some(start)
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
            particle: (),
        };
        let mut list = [
            entry(2, 10, 30.),
            entry(3, 20, 60.),
            entry(2, 15, 35.),
            entry(2, 5, 30.),
        ];
        sort(&mut list);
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
        let distance = interpolate(&a, &b, 0.25, &Vec3::ZERO, &mut out);
        assert_eq!(out.color, [0.25, 0.25, 0.25, 0.8]);
        assert_eq!(distance, 1.);
    }

    fn ray(character: bool, from: Vec3, to: Vec3) -> Option<(i32, Vec3, Vec3)> {
        Some((if character { 17 } else { 0 }, (from + to) * 0.5, Vec3::UP))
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
            integrate(
                s,
                &d,
                Field {
                    dt: 0.5,
                    ..Default::default()
                },
                false,
            );
            *h = cast(s.previous.position, s.current.position, d.characters, ray);
            resolve(s, 0.5, d.destroy, h);
        };
        advance(&mut s, &mut hit);
        assert_eq!((hit.character, hit.kind, hit.first), (17, 2, true));
        assert_eq!(hit.point, Vec3(1., 0., 0.));
        assert_eq!(
            s.velocity,
            Vec3(8., 0., 0.) + wind_at(Vec3(4., 0., 0.), 0., 1.) * 0.5
        );
        assert_eq!(s.current, s.previous);
        assert!(expired(s.current.size, s.current.color[3]));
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
        assert!(!ribbon(&a, &b, 0.25, &view, true, &mut vertices));
        assert!(ribbon(&a, &b, 0.25, &view, false, &mut vertices));
        assert_eq!(&vertices[..5], &[1., 1., 0.25, 1.5, 1.]);
    }
}
