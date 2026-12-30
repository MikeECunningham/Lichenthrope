//! Situation awareness, guard detection and defensive escorts.
//! Ported from situationawareness.as and enemycontrol.as (Wolfire Games LLC,
//! Overgrowth Online and Overdone, Apache-2.0). Memories and target IDs are
//! per actor. Seeing a target never issues an attack order on its own.
use crate::collision::{dot, normalize, sub};
type V = [f32; 3];

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_interest(observer: &V, target: &V) -> f32 {
    let delta = sub(*observer, *target);
    (1. / dot(delta, delta).sqrt().max(0.01)).clamp(0., 1.)
}

fn pick(weights: &[f32], draw: f32) -> i32 {
    // Include the script's last (look at nothing) entry. A tiny interest
    // list is padded to one, so a draw can miss every entry.
    let mut value = weights.iter().copied().sum::<f32>().max(1.) * draw;
    for (index, &weight) in weights.iter().enumerate() {
        if value < weight {
            return index as i32;
        }
        value -= weight;
    }
    -1
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_pick_look(ptr: *const f32, len: usize, draw: f32) -> i32 {
    if len == 0 || ptr.is_null() {
        return -1;
    }
    pick(unsafe { std::slice::from_raw_parts(ptr, len) }, draw)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_focus(
    controlled: bool,
    origin: &V,
    facing: &V,
    target: &V,
    id: i32,
    best: &mut i32,
    score: &mut f32,
) {
    // Human focus uses angular error. The original's 7^2 cutoff applies
    // to that dot product, not to the distance from the player.
    let delta = sub(*target, *origin);
    let (distance, limit) = if controlled {
        (-dot(normalize(delta), *facing), 49.)
    } else {
        (dot(delta, delta), 900.)
    };
    if distance < limit && (*best == -1 || distance < *score) {
        *best = id;
        *score = distance;
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_attack_memory(
    friendly: bool,
    awake: bool,
    origin: &V,
    last: &V,
    id: i32,
    best: &mut i32,
    score: &mut f32,
) {
    if friendly || !awake {
        return;
    }
    let d = sub(*last, *origin);
    let dist = dot(d, d);
    if *best == -1 || dist < *score {
        *best = id;
        *score = dist;
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_guard_sight(
    patrol: bool,
    hidden: i32,
    duck: f32,
    speed_sq: f32,
    distance_sq: f32,
    range: f32,
    seen: &mut f32,
) -> bool {
    if hidden != 0 && !(speed_sq > 0.1 || duck < 0.5 || distance_sq < 4.) {
        return false;
    }
    let mut amount = if range == 0. {
        0.1
    } else {
        let t = distance_sq.sqrt() / range;
        0.5 * (1. - t) + 0.1 * t
    };
    if !patrol {
        amount *= 3.;
    }
    if hidden == 1 {
        amount *= 0.3;
    }
    *seen += amount;
    true
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_guard_threshold(seen: &mut f32, count: i32, fade: f32) -> i32 {
    if count == 0 {
        *seen = (*seen - 0.25 * fade).max(0.);
    }
    if *seen >= 1. {
        2
    } else if *seen > 0.5 {
        1
    } else {
        0
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_recent_damage(damage: f32, actor_time: f32) -> bool {
    damage > 0. && (0.0..1.).contains(&(actor_time - damage))
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_escort_poll(
    player: i32,
    time: f32,
    interval: f32,
    previous: &mut i32,
    aggressor: &mut i32,
    until: &mut f32,
    next: &mut f32,
) -> bool {
    if *previous != player {
        *previous = player;
        *aggressor = -1;
        *until = -1.;
        *next = -1.;
    }
    if time < *next {
        return false;
    }
    *next = time + interval;
    if time >= *until {
        *aggressor = -1;
    }
    true
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_escort_engage(
    fighting: bool,
    target: i32,
    time: f32,
    grace: f32,
    until: &mut f32,
    aggressor: &mut i32,
) -> bool {
    if !fighting {
        return false;
    }
    *until = time + grace;
    if target == -1 {
        return false;
    }
    *aggressor = target;
    true
}

#[cfg(lich_client)]
pub use tests::CHECKS;
#[cfg(any(lich_client, test))]
mod tests {
    #[cfg(lich_client)]
    crate::diagnostics::suite!(
        "Awareness",
        focus_preserves_ties_and_separate_camera_and_ai_policy,
        selection_uses_half_open_ranges,
        threat_prefers_last_known_position_of_conscious_enemy,
        guard_requires_crossing_the_suspicion_threshold,
        escort_keeps_defensive_order_until_combat,
    );
    use super::*;
    #[cfg_attr(test, test)]
    fn focus_preserves_ties_and_separate_camera_and_ai_policy() {
        let origin = [0.; 3];
        let forward = [0., 0., 1.];
        let mut id = -1;
        let mut score = 0.;
        for i in [8, 2] {
            lich_focus(
                false,
                &origin,
                &forward,
                &[0., 0., 30.],
                i,
                &mut id,
                &mut score,
            );
            assert_eq!(id, -1);
        }
        for i in [8, 2] {
            lich_focus(
                true,
                &origin,
                &forward,
                &[0., 0., 100.],
                i,
                &mut id,
                &mut score,
            );
        }
        assert_eq!(id, 8);
        lich_focus(
            true,
            &origin,
            &forward,
            &[0., 0., -1.],
            3,
            &mut id,
            &mut score,
        );
        assert_eq!(id, 8);
    }
    #[cfg_attr(test, test)]
    fn selection_uses_half_open_ranges() {
        assert_eq!(pick(&[0.5], 0.9), -1);
        assert_eq!(pick(&[0.5, 0.5], 0.5), 1);
        assert_eq!(pick(&[0.5, 1., 0.5], 0.25), 1);
        assert_eq!(pick(&[0.5, 1., 0.5], 1.), -1);
    }
    #[cfg_attr(test, test)]
    fn threat_prefers_last_known_position_of_conscious_enemy() {
        let mut id = -1;
        let mut score = 0.;
        for (candidate, friendly, awake, dist) in [
            (7, false, true, 40.),
            (4, true, true, 3.),
            (3, false, false, 1.),
            (1, false, true, 40.),
        ] {
            lich_attack_memory(
                friendly,
                awake,
                &[0.; 3],
                &[dist, 0., 0.],
                candidate,
                &mut id,
                &mut score,
            );
        }
        assert_eq!(id, 7);
        assert_eq!(score, 1600.);
    }
    #[cfg_attr(test, test)]
    fn guard_requires_crossing_the_suspicion_threshold() {
        let mut seen = 0.;
        assert!(!lich_guard_sight(true, 1, 0.5, 0., 4., 20., &mut seen));
        assert!(lich_guard_sight(true, 0, 1., 0., 0., 20., &mut seen));
        assert_eq!(lich_guard_threshold(&mut seen, 1, 1.), 0);
        assert!(lich_guard_sight(true, 1, 1., 0., 0., 20., &mut seen));
        assert_eq!(lich_guard_threshold(&mut seen, 1, 1.), 1);
        assert_eq!(lich_guard_threshold(&mut seen, 0, 1.), 0);
        assert!(lich_guard_sight(false, 0, 1., 0., 0., 20., &mut seen));
        assert_eq!(lich_guard_threshold(&mut seen, 1, 1.), 2);
    }
    #[cfg_attr(test, test)]
    fn escort_keeps_defensive_order_until_combat() {
        let (mut owner, mut target, mut until, mut next) = (1, 10, 60., 42.);
        assert!(lich_escort_poll(
            2,
            10.,
            0.5,
            &mut owner,
            &mut target,
            &mut until,
            &mut next
        ));
        assert_eq!((owner, target, until, next), (2, -1, -1., 10.5));
        assert!(!lich_escort_engage(
            false,
            8,
            10.,
            2.,
            &mut until,
            &mut target
        ));
        assert_eq!(target, -1);
        assert!(!lich_escort_poll(
            2,
            10.25,
            0.5,
            &mut owner,
            &mut target,
            &mut until,
            &mut next
        ));
        assert!(lich_escort_engage(
            true,
            8,
            10.,
            2.,
            &mut until,
            &mut target
        ));
        assert_eq!((target, until), (8, 12.));
        assert!(lich_escort_poll(
            2,
            12.,
            0.5,
            &mut owner,
            &mut target,
            &mut until,
            &mut next
        ));
        assert_eq!(target, -1);
        assert!(!lich_recent_damage(0., 0.8));
        assert!(!lich_recent_damage(15., 10.));
        assert!(lich_recent_damage(4., 4.5));
        assert!(!lich_recent_damage(4., 5.));
    }
}
