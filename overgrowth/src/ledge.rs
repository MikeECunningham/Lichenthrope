// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Ledge detection, hand and foot animation, and climbing from ledgegrab.as.
//! Keep movement in two steps because the input script samples velocity and
//! position after the vertical spring. The engine owns world collision queries.
use crate::movement::Vec3;
use crate::physics::scalar;
use std::ffi::c_void;

fn blend(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a * (1. - t) + b * t
}
fn length(v: Vec3) -> f32 {
    v.dot(v).sqrt()
}
fn horizontal(Vec3(x, _, z): Vec3) -> f32 {
    (x * x + z * z).sqrt()
}

// Only the xyz position and custom normal are read. Match the 44 byte
// script CollisionPoint layout, including the unused surface IDs.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Contact {
    position: Vec3,
    normal: Vec3,
    custom: Vec3,
    id: i32,
    tri: i32,
}

#[repr(C)]
pub struct Query {
    scene: *mut c_void,
    cast:
        extern "C" fn(*mut c_void, i32, &Vec3, &Vec3, f32, &mut Vec3, &mut usize) -> *const Contact,
}
impl Query {
    fn sweep(&mut self, kind: i32, a: Vec3, b: Vec3, radius: f32) -> (Vec3, &[Contact]) {
        let (mut result, mut count) = (Vec3::ZERO, 0);
        let points = (self.cast)(self.scene, kind, &a, &b, radius, &mut result, &mut count);
        // SAFETY: the adapter owns the result until the next cast. The
        // exclusive borrow prevents invalidating an outstanding contact list.
        (
            result,
            if count == 0 {
                &[]
            } else {
                unsafe { std::slice::from_raw_parts(points, count) }
            },
        )
    }
}

#[repr(C)]
#[derive(Default)]
pub struct Candidate {
    dir: Vec3,
    closest: Vec3,
    down: bool,
}

fn nearest(pos: Vec3, contacts: &[Contact]) -> Option<Candidate> {
    let (mut closest, mut horizontal) = (None, None);
    let (mut d, mut h) = (0., 0.);
    for contact in contacts {
        let delta = contact.position - pos;
        let dist = delta.dot(delta);
        if closest.is_none() || dist < d {
            closest = Some(contact.position);
            d = dist;
        }
        if (horizontal.is_none() || dist < h) && delta.normalized().1 >= -0.7 {
            horizontal = Some(contact.position);
            h = dist;
        }
    }
    let closest = closest?;
    Some(Candidate {
        dir: (horizontal.unwrap_or(closest) - pos).normalized(),
        closest,
        down: (closest - pos).normalized().1 < -0.7,
    })
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_ledge_probe(
    q: &mut Query,
    pos: &Vec3,
    radius: f32,
    out: &mut Candidate,
) -> bool {
    let (_, contacts) = q.sweep(0, *pos, *pos, radius * 1.5);
    if let Some(hit) = nearest(*pos, contacts) {
        *out = hit;
        true
    } else {
        false
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_ledge_height(
    q: &mut Query,
    pos: &Vec3,
    dir: &Vec3,
    radius: f32,
    out: &mut f32,
) -> bool {
    let start = *pos + Vec3::UP * 2.5 + *dir * 0.5;
    let end = *pos + Vec3::UP * 0.5 + *dir * 0.5;
    let (surface, hits) = q.sweep(1, start, end, radius);
    if hits.is_empty() {
        return false;
    }
    *out = surface.1 - 0.5;
    q.sweep(2, surface + Vec3::UP * 0.07, surface, radius)
        .1
        .is_empty()
}

// 0 = no grabbable material, 1 = found but out of reach, 2 = hang,
// 3 = scramble. Pure probes also succeed for out-of-reach surfaces.
fn reach(y: f32, ledge: f32, vy: f32) -> i32 {
    let mut height = 1.;
    if vy < 1.5 {
        height += if vy > 0. { 1.5 } else { 0.5 };
    }
    if y > ledge - height {
        if y < ledge - 1. { 3 } else { 2 }
    } else {
        1
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_ledge_depth(
    q: &mut Query,
    pos: &Vec3,
    dir: &Vec3,
    radius: f32,
    ledge: f32,
    vertical: f32,
) -> i32 {
    let mut end = *pos + *dir;
    end.1 = ledge;
    let (_, hits) = q.sweep(1, end + *dir * -1., end, radius);
    if hits.iter().any(|p| matches!(p.custom.1 as i32, 0 | 6)) {
        reach(pos.1, ledge, vertical)
    } else {
        0
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_grip_lead(pos: &Vec3, velocity: &Vec3, out: &mut Vec3) {
    *out = *pos + Vec3(velocity.0, 0., velocity.2) * 0.1;
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_grip_clock(time: &mut f32, speed: f32, step: f32, end: f32) -> bool {
    *time += speed * step;
    if *time >= end {
        *time -= 1.;
        true
    } else {
        false
    }
}

// Preserve the original 3.14f value. The swing also runs outside the
// weight-bearing window, while the linear position stays clamped.
#[allow(clippy::approx_constant)]
fn arc(time: f32, start: f32, duration: f32) -> f32 {
    scalar::sin((time - start) / duration * 3.14)
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_grip_weight(time: f32, start: f32, end: f32, duration: f32) -> f32 {
    if time <= start || time >= end {
        return 1.;
    }
    let weight = 1. - arc(time, start, duration);
    weight * weight
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_grip_sample(
    a: &Vec3,
    b: &Vec3,
    time: f32,
    start: f32,
    end: f32,
    duration: f32,
    offset: Option<&Vec3>,
    out: &mut Vec3,
) {
    *out = if let Some(axis) = offset {
        *axis * arc(time, start, duration) * length(*a - *b)
    } else if time <= start {
        *a
    } else if time >= end {
        *b
    } else {
        blend(*a, *b, (time - start) / duration)
    };
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_grip_speed(velocity: &Vec3, lag: &mut Vec3, frames: i32) -> f32 {
    *lag = blend(*velocity, *lag, scalar::pow(0.95, frames as f32));
    (horizontal(*velocity) * 3.).clamp(1., 3.)
}

#[repr(C)]
#[derive(Default)]
pub struct Shimmy {
    target: [Vec3; 4],
    grip: [Vec3; 4],
    arc: [Vec3; 4],
    weight: [f32; 4],
    pos: Vec3,
    velocity: Vec3,
    dir: Vec3,
    lag: Vec3,
    origin: Vec3,
    leg: f32,
    ik: f32,
    height: f32,
    transition: f32,
    last: [Vec3; 2],
    old: [Vec3; 2],
    shift: Vec3,
    body: Vec3,
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_ledge_ik(q: &mut Query, s: &mut Shimmy) {
    let transition = s.origin - s.pos;
    let mut offset = s.grip.map(|grip| grip - s.pos);
    let old = offset;
    let check = (Vec3(0., -1., 0.) + s.dir * 0.5).normalized();
    for i in 0..2 {
        offset[i + 2].1 *= s.leg;
        let p = s.target[i] + offset[i] + s.dir * 0.1;
        let (surface, hits) = q.sweep(3, p - check * 0.2, p + check * 0.4, 0.05);
        if !hits.is_empty() {
            s.last[i] = surface + Vec3(0., -0.15, 0.);
            offset[i] = offset[i] + (surface - p);
            offset[i].1 -= 0.10;
        } else if s.last[i] != Vec3::ZERO {
            offset[i] = s.last[i] - s.target[i];
        }
        s.old[i] = blend(offset[i] - old[i], s.old[i], 0.8);
        offset[i] = old[i] + s.old[i];
    }
    let shift = (offset[0] - old[0] + offset[1] - old[1]) * 0.5;
    s.shift = blend(shift, s.shift, 0.9);
    for i in 0..2 {
        offset[i + 2].1 += s.shift.1;
        // Original script adds each foot swing to the corresponding hand.
        offset[i] = offset[i] + s.arc[i] + s.arc[i + 2];
    }
    let total = s.weight.iter().sum::<f32>();
    let mut body = Vec3::ZERO;
    for (target, w) in s.target.into_iter().zip(s.weight) {
        body = body + target * (w / total);
    }
    body = body - s.pos;
    body = body - s.dir * s.dir.dot(body);
    let movement = horizontal(s.velocity) * 0.4;
    body = body * ((movement - 0.1).clamp(0., 1.) * 0.5);
    body.1 = 0.;
    body = body + (s.lag - s.velocity) * 0.1;
    body.1 += 0.3 * movement;
    body = body + s.dir * movement * 0.3;
    body.1 += s.shift.1;
    body.0 += s.shift.0 * 0.5;
    body.2 += s.shift.2 * 0.5;
    body = body - s.dir * 0.1;
    let apply = |v: Vec3| {
        let mut value = v * s.ik;
        value.1 += s.height * (1. - s.ik);
        value
    };
    body = apply(body);
    s.body = blend(transition, body, s.transition);
    for (out, value) in s.grip.iter_mut().zip(offset) {
        let mut delta = value - body;
        if delta.dot(delta) > 0.4 * 0.4 {
            delta = delta.normalized() * 0.4
        }
        *out = blend(transition, apply(delta + body), s.transition);
    }
}

#[repr(C)]
#[derive(Default)]
pub struct Motion {
    pos: Vec3,
    vel: Vec3,
    leg: f32,
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_ledge_spring(
    m: &mut Motion,
    dir: &Vec3,
    ledge: f32,
    under: f32,
    pull: bool,
    playing: bool,
    dt: f32,
    frames: i32,
) -> f32 {
    let frames = frames as f32;
    if pull {
        m.vel = m.vel + *dir * 0.1 * frames;
    }
    let height = ledge - under;
    m.vel.1 += (height - m.pos.1) * 0.8 * frames;
    m.vel.1 *= scalar::pow(0.92, frames);
    m.pos.1 = m.pos.1.min(height + 0.5).max(height - 0.1);
    if !playing {
        m.leg = (m.leg + dt * 5.).min(1.)
    }
    height
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_ledge_steer(
    velocity: &mut Vec3,
    input: &Vec3,
    dir: &Vec3,
    step: f32,
    dt: f32,
    speed: f32,
    damping: f32,
    frames: i32,
    playing: bool,
) {
    let push = input.dot(*dir);
    let mut tangent = *input - *dir * push;
    if push > 0. {
        tangent.1 += push * step * speed * 70.
    }
    if playing {
        tangent.1 = 0.
    }
    *velocity = *velocity + tangent * dt * speed;
    let damp = scalar::pow(damping, frames as f32);
    velocity.0 *= damp;
    velocity.2 *= damp;
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_ledge_finish(
    y: f32,
    vy: f32,
    target: f32,
    controlled: bool,
    frames: i32,
) -> i32 {
    if controlled && !(vy >= 0. && y > target + 0.4) {
        0
    } else if vy >= 3. + frames as f32 * 0.25 {
        2
    } else {
        1
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_ledge_inertia(dir: &Vec3, display: &Vec3, frames: i32) -> f32 {
    let v = dir.dot(*display) * 0.5 + 0.5;
    let t = scalar::pow(v, 4.);
    scalar::pow(0.95 * (1. - t) + 0.8 * t, frames as f32)
}

#[cfg(lich_client)]
pub use tests::CHECKS;
#[cfg(any(lich_client, test))]
mod tests {
    #[cfg(lich_client)]
    crate::diagnostics::suite!(
        "Ledge",
        closest_for_impact_can_differ_from_wall_direction,
        scramble_uses_the_short_slow_ascent_window,
        cue_wraps_once_and_hand_relaxes_in_mid_swing,
        hang_spring_pulls_then_steering_adds_tangential_motion,
        unsupported_hands_reuse_the_last_surface_and_clamp_reach,
    );
    use super::*;

    #[cfg_attr(test, test)]
    fn closest_for_impact_can_differ_from_wall_direction() {
        let floor = Contact {
            position: Vec3(0., -0.2, 0.),
            ..Default::default()
        };
        let side = Contact {
            position: Vec3(0.4, 0., 0.),
            ..Default::default()
        };
        let other = Contact {
            position: Vec3(-0.4, 0., 0.),
            ..Default::default()
        };
        let candidate = nearest(Vec3::ZERO, &[floor, side, other]).unwrap();
        assert_eq!(candidate.closest, floor.position);
        assert_eq!(candidate.dir, Vec3(1., 0., 0.));
        assert!(candidate.down);
        assert!(nearest(Vec3::ZERO, &[]).is_none());
    }

    #[cfg_attr(test, test)]
    fn scramble_uses_the_short_slow_ascent_window() {
        assert_eq!(reach(0., 2., 0.01), 3);
        assert_eq!(reach(0., 2., 0.), 1);
        assert_eq!(reach(0., 2., 1.5), 1);
        assert_eq!(reach(0., 1., 1.5), 1);
        assert_eq!(reach(0., 1., 1.4), 2);
        assert_eq!(reach(0., 1.5, -1.), 1);
    }

    #[cfg_attr(test, test)]
    fn cue_wraps_once_and_hand_relaxes_in_mid_swing() {
        let mut time = 0.38;
        assert!(lich_grip_clock(&mut time, 2., 0.02, 0.4));
        assert!((time + 0.58).abs() < 0.00001);
        assert_eq!(lich_grip_weight(time, 0., 0.4, 0.4), 1.);
        assert!(lich_grip_weight(0.2, 0., 0.4, 0.4) < 1e-8);
    }

    #[cfg_attr(test, test)]
    fn hang_spring_pulls_then_steering_adds_tangential_motion() {
        let mut m = Motion::default();
        let dir = Vec3(0., 0., 1.);
        let height = lich_ledge_spring(&mut m, &dir, 2.05, 1.05, true, false, 0.01, 2);
        assert!((height - 1.).abs() < 0.000001);
        assert!((m.pos.1 - 0.9).abs() < 0.000001);
        assert!((m.vel.1 - 1.6 * 0.92 * 0.92).abs() < 0.000001);
        let vertical = m.vel.1;
        lich_ledge_steer(
            &mut m.vel,
            &Vec3(1., 0., 1.),
            &dir,
            0.01,
            0.02,
            10.,
            0.95,
            2,
            true,
        );
        assert_eq!(m.vel.1, vertical);
        assert!((m.vel.0 - 0.2 * 0.95 * 0.95).abs() < 0.000001);
        assert!((m.vel.2 - 0.2 * 0.95 * 0.95).abs() < 0.000001);
        assert_eq!(lich_ledge_finish(1.4, 3.5, 1., true, 2), 0);
        assert_eq!(lich_ledge_finish(1.5, 3.5, 1., true, 2), 2);
        assert_eq!(lich_ledge_finish(0., -2., 1., false, 2), 1);
    }

    #[cfg_attr(test, test)]
    fn unsupported_hands_reuse_the_last_surface_and_clamp_reach() {
        extern "C" fn miss(
            _: *mut c_void,
            _: i32,
            _: &Vec3,
            _: &Vec3,
            _: f32,
            _: &mut Vec3,
            _: &mut usize,
        ) -> *const Contact {
            std::ptr::null()
        }
        let mut q = Query {
            scene: std::ptr::null_mut(),
            cast: miss,
        };
        let mut s = Shimmy {
            weight: [1.; 4],
            last: [Vec3::UP * 5.; 2],
            ik: 1.,
            transition: 1.,
            ..Default::default()
        };
        lich_ledge_ik(&mut q, &mut s);
        assert!((s.old[0].1 - 1.).abs() < 0.000001);
        assert!((s.shift.1 - 0.1).abs() < 0.000001);
        assert!((s.grip[0].1 - s.body.1 - 0.4).abs() < 0.000001);
        assert_eq!(s.grip[2].1, s.shift.1);
    }
}
