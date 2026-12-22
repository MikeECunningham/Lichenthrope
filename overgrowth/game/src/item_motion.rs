// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Item simulation from Source/Objects/itemobject.cpp. The live scene owns
//! bodies, item assets and contacts. Re-read mutable state after each sweep
//! sample because a hit can run scripts, change velocity or attach the item.
use crate::movement::affine::inverse_view;
use crate::movement::affine::{point, product, translated};
use crate::movement::rotation::matrix_from_quaternion;
use crate::movement::rotation::{normalize, relative_rotation};
use crate::movement::{Quaternion, Vec3};
use crate::physics::scalar::{acos, pow, sin};
use crate::quaternions::lich_q_axis;

pub(crate) type Matrix = [f32; 16];

pub(crate) fn origin(m: &Matrix) -> Vec3 {
    Vec3(m[12], m[13], m[14])
}

fn rotated(m: &Matrix, Vec3(x, y, z): Vec3) -> Vec3 {
    let row = |i: usize| x * m[i] + y * m[i + 4] + z * m[i + 8];
    Vec3(row(0), row(1), row(2))
}

fn squared(v: Vec3) -> f32 {
    v.dot(v)
}

pub(crate) fn transform(m: &Matrix, offset: &Vec3, to_body: bool, out: &mut Matrix) {
    let delta = rotated(m, *offset);
    *out = translated(*m, origin(m) + if to_body { delta } else { delta * -1. });
}

// Timestamps in the incoming stream are single precision seconds. Use the
// original double intermediates when translating to/from milliseconds.
pub(crate) struct Sample {
    pub stamp: u32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub rotation: Quaternion,
}
pub(crate) fn snapshot(time: f32, model: &Matrix, previous: Option<(u32, Vec3)>) -> Option<Sample> {
    if !time.is_finite() {
        return None;
    }
    let stamp = (f64::from(time) * 1000.) as u32;
    let position = origin(model);
    let mut velocity = Vec3::ZERO;
    if let Some((last_ms, last)) = previous {
        if stamp <= last_ms {
            return None;
        }
        let elapsed = f64::from(stamp - last_ms) / 1000.;
        if elapsed < 1. {
            velocity = (position - last) / (elapsed as f32);
            if squared(velocity) > 120. * 120. {
                velocity = Vec3::ZERO;
            }
        }
    }
    Some(Sample {
        stamp,
        position,
        velocity,
        rotation: normalize(relative_rotation(model)),
    })
}

pub(crate) struct Timers {
    pub impact: f32,
    pub wind: f32,
    pub age: f32,
}
pub(crate) struct Adjustment {
    pub margin: f32,
    pub spin: Option<Vec3>,
}
#[derive(Clone, Copy)]
pub(crate) struct Motion {
    pub linear: Vec3,
    pub angular: Vec3,
    pub active: bool,
}

pub(crate) fn tick(
    dt: f32,
    body: Motion,
    embedded: bool,
    airborne: bool,
    timers: &mut Timers,
) -> Option<Adjustment> {
    timers.impact = (timers.impact - dt).max(0.);
    timers.wind = (timers.wind - dt).max(0.);
    if !body.active {
        timers.age = 0.;
        return None;
    }
    timers.age += dt;
    let margin = if embedded {
        0.
    } else {
        (squared(body.linear).sqrt() * 0.02 - 0.02).clamp(0., 0.05)
    };
    let spin =
        (!airborne && squared(body.angular) > 15. * 15.).then(|| body.angular.normalized() * 15.);
    Some(Adjustment { margin, spin })
}

pub(crate) fn align(
    rot: &Matrix,
    velocity: &Vec3,
    start: &Vec3,
    end: &Vec3,
    out: &mut Matrix,
) -> bool {
    let target = velocity.normalized();
    if squared(target) == 0. {
        return false;
    }
    let dir = point(rot, (*end - *start).normalized());
    // The original packed vec4 constructor retains the length of cross().
    // Normalizing this axis produces very different motion over several ticks.
    let q = lich_q_axis(&dir.cross(target), acos(dir.dot(target)), false);
    *out = product(&matrix_from_quaternion(q), rot);
    true
}

fn components(Vec3(x, y, z): Vec3) -> [f32; 3] {
    [x, y, z]
}

fn axis(i: usize) -> Vec3 {
    [Vec3(1., 0., 0.), Vec3::UP, Vec3(0., 0., 1.)][i]
}

pub(crate) struct Bounds {
    pub lo: Vec3,
    pub hi: Vec3,
    pub offset: Vec3,
}
#[derive(Default)]
pub(crate) struct Mix {
    pub pitch: f32,
    pub volume: f32,
}
pub(crate) struct Wind {
    pub position: Vec3,
    pub velocity: Vec3,
    pub mix: Mix,
}

pub(crate) fn wind(
    bounds: &Bounds,
    rot: &Matrix,
    body: &Matrix,
    motion: Motion,
    camera: Vec3,
    mass: f32,
    previous: Mix,
) -> Wind {
    let Bounds { lo, hi, offset } = bounds;
    let d = components(*hi - *lo);
    let i = if d[0] > d[1] && d[0] > d[2] {
        0
    } else if d[1] > d[2] {
        1
    } else {
        2
    };
    let mut tip = axis(i) * (d[i] * 0.5);
    if components(*offset)[i] > 0. {
        tip = tip * -1.;
    }
    tip = tip - *offset;
    let position = point(body, tip);
    let v = motion.angular.cross(point(rot, tip)) + motion.linear;
    let velocity = v * 2.;
    let speed = squared(v).sqrt().min(squared(v - camera).sqrt());
    let next = 0.1 / mass * (1. + speed * 5.);
    let pitch = (next * (1. - 0.9) + previous.pitch * 0.9).min(20.);
    let volume =
        (speed * 0.05 * if motion.active { 1. } else { 0.12 }) * (1. - 0.9) + previous.volume * 0.9;
    Wind {
        position,
        velocity,
        mix: Mix { pitch, volume },
    }
}

#[derive(Default)]
pub(crate) struct Flash {
    pub delay: f32,
    pub progress: f32,
    pub flashing: bool,
}

impl Flash {
    pub(crate) fn advance(
        &mut self,
        dt: f32,
        held: bool,
        position: Vec3,
        camera: Vec3,
        roll: impl FnOnce() -> i32,
    ) -> bool {
        if self.flashing {
            self.progress += dt * 8.;
            if self.progress > 1. {
                self.flashing = false;
                self.delay = 4.;
            }
        } else {
            self.delay -= dt;
            // Roll before testing distance, but not while held or cooling down.
            if !held && self.delay <= 0. && roll() % 200 == 0 && squared(camera - position) > 0. {
                self.flashing = true;
                self.progress = 0.;
            }
        }
        self.flashing
    }
}
#[allow(clippy::approx_constant)] // Authored as 3.1415f, including the residual at t=1.
pub(crate) fn glint(bounds: &Bounds, body: &Matrix, camera: Vec3, t: f32) -> (Vec3, f32) {
    let Bounds { lo, hi, offset } = bounds;
    let dims = components(*hi - *lo);
    // Unlike the wind calculation, ties go to the first axis.
    let mut i = 0;
    for j in 1..3 {
        if dims[j] > dims[i] {
            i = j;
        }
    }
    let u = components(*lo)[i] * (1. - t) + components(*hi)[i] * t;
    let p = point(body, axis(i) * u - *offset);
    (p + (camera - p).normalized() * 0.05, sin(t * 3.1415))
}

/// A contact may run game scripts. Query velocity and topology between
/// samples without holding any references into the item across callbacks.
pub(crate) trait Sweep {
    fn cooldown(&mut self, dt: f32, active: bool) -> f32;
    fn inspect(&self) -> (usize, Vec3);
    fn contact(&mut self, line: i32, current: Matrix, sample: Matrix);
}

pub(crate) fn sweep(item: &mut impl Sweep, dt: f32, active: bool, old: Matrix, current: Matrix) {
    let delay = item.cooldown(dt, active);
    if !active || delay != 0. {
        return;
    }
    for j in 0..=8 {
        let (count, v) = item.inspect();
        if count == 0 || !matches!(squared(v),s if s>1.) {
            return;
        }
        let t = j as f32 * 0.125;
        let sample = std::array::from_fn(|i| old[i] * (1. - t) + current[i] * t);
        // A hit applies its cooldown on the next sample. Every line in
        // this sample can still make contact.
        for line in 0..count {
            item.contact(line as i32, current, sample);
        }
    }
}

pub(crate) fn cooldown(delay: f32, dt: f32, active: bool) -> f32 {
    if active { (delay - dt).max(0.) } else { 0. }
}

pub(crate) fn space(m: &Matrix, offset: &Vec3, p: &Vec3, to_local: bool, result: &mut Vec3) {
    *result = if to_local {
        point(&inverse_view(*m), *p) + *offset
    } else {
        point(m, *p - *offset)
    };
}

pub(crate) fn closest(coords: &[f32], local: &Vec3) -> i32 {
    let mut closest = -1;
    let mut best = 0.;
    for (i, &[x, y, z]) in coords.as_chunks::<3>().0.iter().enumerate() {
        let dist = squared(Vec3(x, y, z) - *local);
        if closest < 0 || dist < best {
            best = dist;
            closest = i as i32;
        }
    }
    closest
}

pub(crate) fn embed(
    sharpness: f32,
    world: &Vec3,
    body: &Vec3,
    velocity: &Vec3,
    normal: &Vec3,
) -> bool {
    let dir = (*world - *body).normalized();
    sharpness > 0.3 && dir.dot(velocity.normalized()) > 0.7 && dir.dot(*normal) < -0.5
}

pub(crate) fn anchor(
    pos: &Vec3,
    vertex: &Vec3,
    center: &Vec3,
    normal: &Vec3,
    mass: f32,
    out: &mut Vec3,
) {
    *out = *pos - (*vertex - *center) - *normal * 0.15 * pow(mass, 0.5);
}

pub(crate) struct Contact {
    pub start: Vec3,
    pub end: Vec3,
    pub position: Vec3,
    pub normal: Vec3,
    pub offset: Vec3,
}
pub(crate) struct Hit {
    pub direction: Vec3,
    pub decal: Vec3,
    pub attached: Option<Matrix>,
}
pub(crate) fn impact_class(result: Option<&Hit>) -> i32 {
    match result {
        None => 0,
        Some(Hit { attached: None, .. }) => 1,
        Some(Hit {
            attached: Some(_), ..
        }) => 2,
    }
}

pub(crate) fn hit(
    sharpness: f32,
    metal: bool,
    straight: bool,
    contact: Contact,
    current: &Matrix,
    sample: &Matrix,
) -> Option<Hit> {
    if !(metal && sharpness > 0.3) {
        return None;
    }
    let Contact {
        start,
        end,
        position,
        normal,
        offset,
    } = contact;
    let direction = (end - start).normalized();
    let decal = point(&product(current, &inverse_view(*sample)), position);
    let attached = (straight || direction.dot(normal).abs() > 0.4).then(|| {
        let pos =
            origin(sample) + (position - end) + rotated(sample, offset * -1.) + direction * 0.4;
        translated(*sample, pos)
    });
    Some(Hit {
        direction,
        decal,
        attached,
    })
}

pub(crate) fn rebound(
    velocity: &Vec3,
    mut draw: impl FnMut(f32, f32) -> f32,
    out: &mut Vec3,
    delay: &mut f32,
) {
    // Match the Linux build's right-to-left constructor argument evaluation
    // explicitly, independent of the compiler used for the native adapter.
    let random = loop {
        let z = draw(-1., 1.);
        let y = draw(-1., 1.);
        let x = draw(-1., 1.);
        let candidate = Vec3(x, y, z);
        if squared(candidate) <= 1. {
            break candidate;
        }
    };
    let r = if squared(random) > 1e-6 {
        random.normalized()
    } else {
        Vec3::UP
    };
    let v = if squared(*velocity) > 1e-6 {
        let mut n = velocity.normalized() * -1.;
        n.1 *= 0.2;
        n = r * (1. - 0.6) + n * 0.6;
        n = if squared(n) > 1e-6 { n.normalized() } else { r };
        *velocity - n * (2. * velocity.dot(n))
    } else {
        Vec3::ZERO
    };
    *out = v * draw(0.1, 0.25);
    *delay = 0.4;
}

pub(crate) fn weight(mass: f32) -> i32 {
    if mass >= 3. {
        2
    } else if mass >= 1. {
        1
    } else {
        0
    }
}

pub(crate) fn impact(velocity: &Vec3, delay: f32, impulse: f32) -> i32 {
    if squared(*velocity) < 0.1 {
        0
    } else if delay <= 0. && impulse > 0.1 {
        2
    } else {
        1
    }
}

pub(crate) fn spatial(
    position: &Vec3,
    normal: &Vec3,
    camera: &Vec3,
    play_delay: &mut u32,
    occlusion: &mut Vec3,
) -> f32 {
    let distance = squared(*position - *camera).sqrt();
    // This event path truncates to whole seconds *before* scaling to ms.
    *play_delay = ((distance / 340.29) as u32).wrapping_mul(1000);
    *occlusion = *position + *normal * 0.3;
    (distance * 0.1 - 0.4).clamp(0., 1.)
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Item motion",
        dropped_limits_spin_while_straight_and_ordinary_throws_keep_it,
        streaming_rejects_stale_samples_and_bounds_extrapolation,
        display_offset_round_trip_and_nearest_vertex_ties,
        sweeps_complete_current_sample_then_observe_new_cooldown,
        object_flash_keeps_wind_and_glint_axis_tie_breaks_distinct,
        no_random_draws_while_held_or_cooling_down,
        stopped_item_consumes_same_random_draws_and_resets_impact_delay,
    );

    use super::*;
    use crate::movement::BoneTransform;
    fn identity() -> Matrix {
        matrix_from_quaternion(BoneTransform::IDENTITY.rotation)
    }
    #[cfg_attr(test, test)]
    fn dropped_limits_spin_while_straight_and_ordinary_throws_keep_it() {
        let mut timers = Timers {
            impact: 0.2,
            wind: 0.1,
            age: 0.,
        };
        let mut step = |active, embedded, airborne| {
            let body = Motion {
                active,
                linear: Vec3(10., 0., 0.),
                angular: Vec3(0., 20., 0.),
            };
            let next = tick(0.125, body, embedded, airborne, &mut timers);
            (next.map(|x| (x.spin, x.margin)), timers.age)
        };
        assert_eq!(
            step(true, false, false),
            (Some((Some(Vec3(0., 15., 0.)), 0.05)), 0.125)
        );
        assert_eq!(step(true, false, true), (Some((None, 0.05)), 0.25));
        assert_eq!(step(true, true, true), (Some((None, 0.)), 0.375));
        assert_eq!(step(false, false, false), (None, 0.));
        assert_eq!((timers.impact, timers.wind), (0., 0.));
    }

    #[cfg_attr(test, test)]
    fn streaming_rejects_stale_samples_and_bounds_extrapolation() {
        let sample = |time, x| {
            let m = translated(identity(), Vec3(x, 0., 0.));
            snapshot(time, &m, Some((1000, Vec3::ZERO))).map(|s| s.velocity)
        };
        assert_eq!(sample(1., 8.), None);
        assert_eq!(sample(1.25, 30.), Some(Vec3(120., 0., 0.)));
        assert_eq!(sample(1.25, 31.), Some(Vec3::ZERO));
        assert_eq!(sample(2., 4.), Some(Vec3::ZERO));
        assert_eq!(sample(0.99, 10.), None);
    }

    #[cfg_attr(test, test)]
    fn display_offset_round_trip_and_nearest_vertex_ties() {
        let mut m = identity();
        m[0] = 0.;
        m[1] = 1.;
        m[4] = -1.;
        m[5] = 0.;
        let offset = Vec3(0., 2., 0.);
        let mut body = identity();
        transform(&m, &offset, true, &mut body);
        assert_eq!(origin(&body), Vec3(-2., 0., 0.));
        let mut render = identity();
        transform(&body, &offset, false, &mut render);
        assert_eq!(render, m);
        let vertices = [-1., 0., 0., 1., 0., 0., 0., 3., 0.];
        assert_eq!(closest(&vertices, &Vec3::ZERO), 0);
        assert_eq!(closest(&[], &Vec3::ZERO), -1);
    }

    struct Probe {
        delay: f32,
        velocity: Vec3,
        samples: Vec<(i32, f32)>,
        stop: usize,
    }
    impl Sweep for Probe {
        fn cooldown(&mut self, dt: f32, active: bool) -> f32 {
            self.delay = cooldown(self.delay, dt, active);
            self.delay
        }
        fn inspect(&self) -> (usize, Vec3) {
            (if self.delay > 0. { 0 } else { 2 }, self.velocity)
        }
        fn contact(&mut self, line: i32, _: Matrix, m: Matrix) {
            self.samples.push((line, m[12]));
            if self.samples.len() == self.stop {
                self.delay = 0.4;
            }
        }
    }
    #[cfg_attr(test, test)]
    fn sweeps_complete_current_sample_then_observe_new_cooldown() {
        let mut p = Probe {
            delay: 0.,
            velocity: Vec3(2., 0., 0.),
            samples: Vec::new(),
            stop: 5,
        };
        let sweep = |p: &mut Probe, active| {
            sweep(
                p,
                0.125,
                active,
                identity(),
                translated(identity(), Vec3(8., 0., 0.)),
            );
        };
        sweep(&mut p, true);
        assert_eq!(
            p.samples,
            [(0, 0.), (1, 0.), (0, 1.), (1, 1.), (0, 2.), (1, 2.)]
        );
        p.samples.clear();
        sweep(&mut p, true);
        assert!(p.samples.is_empty());
        sweep(&mut p, false);
        assert_eq!(p.delay, 0.);
        p.stop = 0;
        p.velocity = Vec3::UP;
        sweep(&mut p, true);
        assert!(p.samples.is_empty());
        p.velocity = Vec3(0., 1.1, 0.);
        sweep(&mut p, true);
        assert_eq!(p.samples.len(), 18);
        assert_eq!(p.samples[17], (1, 8.));
    }

    #[cfg_attr(test, test)]
    fn object_flash_keeps_wind_and_glint_axis_tie_breaks_distinct() {
        let bounds = Bounds {
            lo: Vec3::ZERO,
            hi: Vec3(2., 2., 2.),
            offset: Vec3::ZERO,
        };
        let body = Motion {
            active: true,
            linear: Vec3::ZERO,
            angular: Vec3::UP,
        };
        let wind = wind(
            &bounds,
            &identity(),
            &identity(),
            body,
            Vec3::ZERO,
            1.,
            Mix::default(),
        );
        assert_eq!(wind.position, Vec3(0., 0., 1.));
        assert_eq!(wind.velocity, Vec3(2., 0., 0.));
        let (position, _) = glint(&bounds, &identity(), Vec3::ZERO, 0.5);
        assert_eq!(position, Vec3(0.95, 0., 0.));
    }

    #[cfg_attr(test, test)]
    fn no_random_draws_while_held_or_cooling_down() {
        let mut rolls = 0;
        let mut roll = || {
            rolls += 1;
            0
        };
        let mut flash = Flash::default();
        let mut step = |held| flash.advance(0.125, held, Vec3::ZERO, Vec3::UP, &mut roll);
        assert!(!step(true));
        assert!(step(false));
        assert!(step(false));
        assert!(!step(false));
        assert!(!step(false));
        assert_eq!(rolls, 1);
    }

    #[cfg_attr(test, test)]
    fn stopped_item_consumes_same_random_draws_and_resets_impact_delay() {
        let mut draws = 0;
        let draw = |lo: f32, hi: f32| {
            draws += 1;
            if draws <= 3 { hi } else { (lo + hi) * 0.5 }
        };
        let mut out = Vec3::UP;
        let mut delay = 0.;
        rebound(&Vec3::ZERO, draw, &mut out, &mut delay);
        assert_eq!(out, Vec3::ZERO);
        assert_eq!(delay, 0.4);
        assert_eq!(draws, 7);
    }
}
