//! aschar.as active guard and dodge timing (Wolfire Games LLC, Apache-2.0).
//! Keep script-side input calls in their original order. Some controllers
//! update intent during the first check or while reading the dodge vector.
use crate::physics::scalar::pow;
type V = [f32; 3];

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_can_block(
    awake: bool,
    knife: i32,
    state: i32,
    thrown: bool,
    stun: f32,
    grounded: bool,
    flipping: bool,
) -> bool {
    let state_allows = match state {
        0 | 1 | 4 => true, // movement, ground, ragdoll
        2 => stun > 0.,    // an interrupted attack
        3 => !thrown,
        _ => false,
    };
    awake && knife == -1 && state_allows && grounded && !flipping
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_active_block(
    allowed: bool,
    wants: bool,
    now: f32,
    dt: f32,
    window: f32,
    active: &mut bool,
    start: &mut f32,
    remaining: &mut f32,
    recharge: &mut f32,
) {
    if allowed && wants {
        if *recharge <= 0. {
            *start = now;
            *active = true;
            *remaining = window;
        }
        *recharge = 0.2;
    }
    // A block consumes its first frame immediately. Recharge does not
    // consume the frame on which the guard expires.
    if *active {
        *remaining -= dt;
        if *remaining <= 0. {
            *active = false;
        }
    } else if *recharge > 0. {
        *recharge -= dt;
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_active_dodge(
    moving: bool,
    ground: bool,
    flip: bool,
    free: bool,
    wants: bool,
    last: f32,
    now: f32,
) -> bool {
    moving && ground && !flip && free && wants && last <= now - 0.2
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_flinch(
    now: f32,
    last: f32,
    plant: f32,
    speed: f32,
    stiffness: &mut f32,
    target: &mut f32,
    damping: &mut f32,
) {
    let recent = last > now - 0.3;
    *stiffness = if recent { 300. } else { 150. };
    *damping = if recent { 0.8 } else { 0.86 };
    *target = (plant * speed.min(1.)).max(if recent { 1. } else { 0. });
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_impact_orientation(impact: &V, dir: &V, out: &mut V) {
    *out = [
        impact[0] * (-dir[2]) + impact[2] * dir[0],
        0.,
        impact[0] * dir[0] + impact[2] * dir[2],
    ];
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_tilt(ground: bool, frames: i32, current: &mut V, target: &V) {
    let inertia = pow(if ground { 0.9 } else { 0.95 }, frames as f32);
    *current = std::array::from_fn(|i| current[i] * inertia + target[i] * (1. - inertia));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cooldown_freezes_through_last_frame() {
        let (mut active, mut start, mut remaining, mut cooldown) = (false, -10., 0., 0.);
        for (tick, press, expect, ready) in [
            (0, true, true, 0.2),
            (1, false, false, 0.2),
            (2, true, false, 0.075),
        ] {
            lich_active_block(
                true,
                press,
                tick as f32,
                0.125,
                0.25,
                &mut active,
                &mut start,
                &mut remaining,
                &mut cooldown,
            );
            assert_eq!(active, expect);
            assert_eq!(start, 0.);
            assert!((cooldown - ready).abs() < 1e-7);
        }
    }
    #[test]
    fn interruption_is_blockable_unless_airborne() {
        let can = |state, stun, thrown, on_ground| {
            lich_can_block(true, -1, state, thrown, stun, on_ground, false)
        };
        assert!(!can(2, 0., false, true));
        assert!(can(2, 0.1, false, true));
        assert!(!can(2, 0.1, false, false));
        assert!(!can(3, 0., true, true));
        assert!(can(4, 0., true, true));
        assert!(lich_active_dodge(true, true, false, true, true, 0.8, 1.));
        assert!(!lich_active_dodge(
            true, true, false, true, true, 0.8001, 1.
        ));
    }
    #[test]
    fn flinch_strict_boundary_and_plant() {
        let (mut k, mut t, mut d) = (0., 0., 0.);
        lich_flinch(1., 0.7, 0.4, 2., &mut k, &mut t, &mut d);
        assert_eq!((k, t, d), (150., 0.4, 0.86));
        lich_flinch(1., 0.71, 0., 0., &mut k, &mut t, &mut d);
        assert_eq!((k, t, d), (300., 1., 0.8));
    }
}
