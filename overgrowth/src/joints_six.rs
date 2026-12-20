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
//! Altered port of btGeneric6DofConstraint.cpp. Bullet stores linear axes
//! in parallel vectors and angular axes as three independent motors. Both
//! paths submit the same projected rows, with per-axis parameter overrides.

use super::*;

#[repr(C)]
struct Angular {
    lo: f32,
    hi: f32,
    target: f32,
    max_force: f32,
    max_limit: f32,
    damping: f32,
    softness: f32,
    normal_cfm: f32,
    stop_erp: f32,
    stop_cfm: f32,
    bounce: f32,
    enabled: bool,
    error: f32,
    position: MaybeUninit<f32>,
    limit: i32,
    accumulated: f32,
}

#[repr(C)]
struct Linear {
    lo: Vector,
    hi: Vector,
    accumulated: Vector,
    softness: f32,
    damping: f32,
    restitution: f32,
    normal_cfm: Vector,
    stop_erp: Vector,
    stop_cfm: Vector,
    enabled: [bool; 3],
    target: Vector,
    max_force: Vector,
    error: MaybeUninit<Vector>,
    position: MaybeUninit<Vector>,
    limit: MaybeUninit<[i32; 3]>,
}

const _: () = {
    assert!(size_of::<Angular>() == 64);
    assert!(size_of::<Linear>() == 188);
};

impl Angular {
    fn test(&mut self, angle: f32) -> bool {
        let position = lich_bt_adjust_angle(angle, self.lo, self.hi);
        self.position.write(position);
        let mut error = MaybeUninit::new(self.error);
        self.limit = lich_bt_six_limit(true, position, self.lo, self.hi, &mut error);
        // The free angular limit case preserves the previous error.
        self.error = unsafe { error.assume_init() };
        self.enabled || self.limit != 0
    }

    fn row(&mut self, info: &Rows, flags: i32) -> Option<Motor> {
        if self.limit == 0 && !self.enabled {
            return None;
        }
        // Bullet reads the first row's *current* CFM on every iteration.
        // An override in row zero changes the defaults for later axes.
        let cfm = unsafe { *info.cfm };
        if flags & 1 == 0 {
            self.normal_cfm = cfm;
        }
        if flags & 2 == 0 {
            self.stop_cfm = cfm;
        }
        if flags & 4 == 0 {
            self.stop_erp = info.erp;
        }
        Some(Motor {
            lo: self.lo,
            hi: self.hi,
            position: unsafe { self.position.assume_init() },
            error: self.error,
            target: self.target,
            max_force: self.max_force,
            bounce: self.bounce,
            normal_cfm: self.normal_cfm,
            stop_cfm: self.stop_cfm,
            stop_erp: self.stop_erp,
            limit: self.limit,
            enabled: self.enabled,
        })
    }
}

impl Linear {
    fn row(&self, info: &Rows, flags: i32, i: usize) -> Option<Motor> {
        // calculateTransforms initializes all these fields before solving.
        let limit = unsafe { self.limit.assume_init()[i] };
        if limit == 0 && !self.enabled[i] {
            return None;
        }
        let cfm = unsafe { *info.cfm };
        Some(Motor {
            lo: self.lo.xyz[i],
            hi: self.hi.xyz[i],
            position: unsafe { self.position.assume_init().xyz[i] },
            error: unsafe { self.error.assume_init().xyz[i] },
            target: self.target.xyz[i],
            max_force: self.max_force.xyz[i],
            bounce: 0.,
            normal_cfm: if flags & 1 != 0 {
                self.normal_cfm.xyz[i]
            } else {
                cfm
            },
            stop_cfm: if flags & 2 != 0 {
                self.stop_cfm.xyz[i]
            } else {
                cfm
            },
            stop_erp: if flags & 4 != 0 {
                self.stop_erp.xyz[i]
            } else {
                info.erp
            },
            limit,
            enabled: self.enabled[i],
        })
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_translate(m: &mut Linear, delta: &Vector) {
    let mut error = [0.; 3];
    let limits = from_fn(|i| {
        let mut out = MaybeUninit::uninit();
        let kind = lich_bt_six_limit(false, delta.xyz[i], m.lo.xyz[i], m.hi.xyz[i], &mut out);
        // Linear tests always define the error, including a free axis.
        error[i] = unsafe { out.assume_init() };
        kind
    });
    m.limit.write(limits);
    m.error.write(Vector::new(error));
    m.position.write(*delta);
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_angular(m: &mut Angular, angle: f32) -> bool {
    m.test(angle)
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_active(linear: &Linear, angular: &mut [Angular; 3], angles: &V) -> i32 {
    let mut count = 0;
    let limits = unsafe { linear.limit.assume_init() };
    for i in 0..3 {
        count += i32::from(linear.enabled[i] || limits[i] != 0);
        count += i32::from(angular[i].test(angles[i]));
    }
    count
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_rows(
    info: &mut Rows,
    mut row: i32,
    mask: i32,
    body_a: &Transform,
    body_b: &Transform,
    frame_a: &Transform,
    frame_b: &Transform,
    lin_a: &V,
    lin_b: &V,
    ang_a: &V,
    ang_b: &V,
    axes: &Basis,
    linear: &Linear,
    angular: &mut [Angular; 3],
    flags: i32,
    offset: bool,
    fixed: bool,
    fa: f32,
    fb: f32,
) -> i32 {
    // The offset solver corrects angular violations first. The old frame
    // convention retains linear-first order. The two protected entry points
    // can also request just one set of axes with a nonzero row offset.
    for rotation in [offset, !offset] {
        if mask & (1 << i32::from(rotation)) == 0 {
            continue;
        }
        for i in 0..3 {
            let bits = flags >> ((i + if rotation { 3 } else { 0 }) * 3);
            let (motor, axis, va, vb, allowed) = if rotation {
                let Some(motor) = angular[i].row(info, bits) else {
                    continue;
                };
                (motor, axes[i].xyz, ang_a, ang_b, true)
            } else {
                let Some(motor) = linear.row(info, bits, i) else {
                    continue;
                };
                let allowed =
                    !offset || angular[(i + 1) % 3].limit == 0 || angular[(i + 2) % 3].limit == 0;
                (motor, column(frame_a, i), lin_a, lin_b, allowed)
            };
            row += lich_bt_six_motor(
                info, row, &motor, &axis, rotation, body_a, body_b, frame_a, frame_b, va, vb,
                offset, fixed, allowed, fa, fb,
            );
        }
    }
    row
}

fn param(number: i32, axis: i32) -> Option<(usize, i32)> {
    if !(0..6).contains(&axis) {
        return None;
    }
    let bit = match number {
        3 => 1,
        4 => 2,
        2 => 4,
        _ => return None,
    };
    Some((axis as usize, bit))
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_set(
    linear: &mut Linear,
    angular: &mut [Angular; 3],
    flags: &mut i32,
    number: i32,
    axis: i32,
    value: f32,
) {
    let Some((i, bit)) = param(number, axis) else {
        return;
    };
    let field = if i < 3 {
        match bit {
            1 => &mut linear.normal_cfm.xyz[i],
            2 => &mut linear.stop_cfm.xyz[i],
            _ => &mut linear.stop_erp.xyz[i],
        }
    } else {
        let motor = &mut angular[i - 3];
        match bit {
            1 => &mut motor.normal_cfm,
            2 => &mut motor.stop_cfm,
            _ => &mut motor.stop_erp,
        }
    };
    *field = value;
    *flags |= bit << (i * 3);
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_get(
    linear: &Linear,
    angular: &[Angular; 3],
    number: i32,
    axis: i32,
) -> f32 {
    let Some((i, bit)) = param(number, axis) else {
        return 0.;
    };
    if i < 3 {
        match bit {
            1 => linear.normal_cfm.xyz[i],
            2 => linear.stop_cfm.xyz[i],
            _ => linear.stop_erp.xyz[i],
        }
    } else {
        let motor = &angular[i - 3];
        match bit {
            1 => motor.normal_cfm,
            2 => motor.stop_cfm,
            _ => motor.stop_erp,
        }
    }
}

// The obsolete motor API is still public. Preserve its impulse clipping
// (overflow clears the accumulator instead of clamping to the endpoint).
fn accumulate(total: &mut f32, add: f32, lo: f32, hi: f32) -> f32 {
    let before = *total;
    let sum = before + add;
    *total = if sum > hi || sum < lo { 0. } else { sum };
    *total - before
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_torque(
    m: &mut Angular,
    step: f32,
    jac: f32,
    axis: &V,
    va: &V,
    vb: &V,
) -> f32 {
    if !m.enabled && m.limit == 0 {
        return 0.;
    }
    let (target, max) = if m.limit != 0 {
        (-m.stop_erp * m.error / step, m.max_limit)
    } else {
        (m.target, m.max_force)
    };
    let max = max * step;
    let correction = m.softness * (target - m.damping * dot(*axis, sub(*va, *vb)));
    if correction.abs() < f32::EPSILON {
        return 0.;
    }
    let impulse = (1. + m.bounce) * correction * jac;
    let clipped = if impulse > 0. {
        if impulse > max { max } else { impulse }
    } else if impulse < -max {
        -max
    } else {
        impulse
    };
    accumulate(&mut m.accumulated, clipped, -1e18, 1e18)
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_push(
    m: &mut Linear,
    i: i32,
    step: f32,
    jac: f32,
    axis: &V,
    a: &V,
    b: &V,
    va: &V,
    vb: &V,
) -> f32 {
    let i = i as usize;
    if i >= 3 {
        return 0.;
    }
    let velocity = dot(*axis, sub(*va, *vb));
    let mut depth = -dot(sub(*a, *b), *axis);
    let (mut lo, mut hi) = (-1e18, 1e18);
    if m.lo.xyz[i] < m.hi.xyz[i] {
        if depth > m.hi.xyz[i] {
            depth -= m.hi.xyz[i];
            lo = 0.;
        } else if depth < m.lo.xyz[i] {
            depth -= m.lo.xyz[i];
            hi = 0.;
        } else {
            return 0.;
        }
    }
    let impulse = m.softness * (m.restitution * depth / step - m.damping * velocity) * jac;
    accumulate(&mut m.accumulated.xyz[i], impulse, lo, hi)
}
#[path = "six_api.rs"]
pub(in super::super) mod public;
