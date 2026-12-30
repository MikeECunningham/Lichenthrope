//! Player input decisions from Data/Scripts/playercontrol.as. Wolfire Games
//! LLC, Apache-2.0. SDL bindings and character queries stay with the actor.
//! Latches live on that actor, so a split-screen peer never shares them.
use crate::collision::{dot, normalize};
use std::array::from_fn;
type V = [f32; 3];

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_player_hold(
    grab: bool,
    dt: f32,
    ledge: bool,
    crouch: bool,
    timer: &mut f32,
    armed: &mut bool,
    pressed: &mut bool,
) {
    *timer = if grab { *timer + dt } else { 0. };
    if !ledge {
        *armed = false;
        *pressed = false;
    } else if !crouch {
        *armed = true;
    } else if *armed {
        *pressed = true;
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_player_pickup(primary: i32, secondary: i32, duck: f32) -> bool {
    primary == -1 || secondary == -1 && duck < 0.5
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_player_drop(
    pickup: bool,
    low: bool,
    no_target: bool,
    pitch: f32,
    grab: bool,
    choke: bool,
) -> i32 {
    if pickup {
        1
    } else if low && no_target && pitch < -60. || grab && !choke {
        2
    } else {
        3
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_player_item(
    current: i32,
    down: bool,
    long: bool,
    primary: i32,
    left: i32,
    right: i32,
) -> i32 {
    if !down || long {
        0
    } else if current != 0 {
        current
    } else if primary == -1 || left != -1 && right != -1 {
        2
    } else {
        1
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_player_draw(
    left: bool,
    right: bool,
    prefer_left: bool,
    slot_l: i32,
    slot_r: i32,
) -> i32 {
    if left && (!right || prefer_left) {
        slot_l
    } else if right {
        slot_r
    } else {
        -1
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_player_velocity(
    facing: &V,
    y: f32,
    x: f32,
    walk: bool,
    speed: f32,
    approach: bool,
    pickup: &V,
    out: &mut V,
) {
    if approach {
        *out = *pickup;
        return;
    }
    let lateral = [-facing[2], facing[1], facing[0]];
    let v = from_fn(|i| 0. - y * facing[i] + x * lateral[i]);
    let limit = if walk { speed } else { 1. };
    *out = if dot(v, v) > limit * limit {
        normalize(v).map(|s| s * limit)
    } else {
        v
    };
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_player_attack(ground: bool, crouch: bool, front: bool) -> i32 {
    if !ground {
        3
    } else if crouch {
        2
    } else {
        i32::from(!front)
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_player_ledge(auto: bool, release: bool, grab: bool) -> bool {
    if auto { !release } else { grab }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_player_item_action(
    controlled: bool,
    wolf: bool,
    current: i32,
    action: i32,
) -> bool {
    controlled
        && if wolf && action != 3 {
            action == 2
        } else {
            current == action
        }
}
#[cfg(lich_client)]
pub use tests::CHECKS;
#[cfg(any(lich_client, test))]
mod tests {
    #[cfg(lich_client)]
    crate::diagnostics::suite!(
        "Player",
        crouch_held_before_attach_needs_a_release_then_repress,
        item_action_priority_and_button_latch,
        movement_retains_analog_magnitude_and_pickup_override,
    );
    use super::*;
    #[cfg_attr(test, test)]
    fn crouch_held_before_attach_needs_a_release_then_repress() {
        let (mut held, mut armed, mut pressed) = (0., false, false);
        for (ledge, crouch, result) in [
            (true, true, false),
            (true, false, false),
            (true, true, true),
            (true, false, true),
            (false, false, false),
        ] {
            lich_player_hold(
                true,
                0.125,
                ledge,
                crouch,
                &mut held,
                &mut armed,
                &mut pressed,
            );
            assert_eq!(pressed, result);
            assert_eq!(lich_player_ledge(true, pressed, false), !result);
        }
        assert_eq!(held, 0.625);
        assert!(lich_player_ledge(false, true, true));
    }
    #[cfg_attr(test, test)]
    fn item_action_priority_and_button_latch() {
        assert_eq!(lich_player_drop(true, true, true, -75., true, false), 1);
        assert_eq!(lich_player_drop(false, true, true, -60., false, false), 3);
        assert_eq!(lich_player_drop(false, true, true, -60.01, false, false), 2);
        assert_eq!(lich_player_drop(false, false, false, 0., true, true), 3);
        assert_eq!(lich_player_item(0, true, false, 7, -1, 1), 1);
        assert_eq!(lich_player_item(1, true, false, -1, 3, 1), 1);
        assert_eq!(lich_player_item(1, true, true, 7, 3, 1), 0);
        assert_eq!(lich_player_item(0, true, false, -1, 3, 1), 2);
        assert_eq!(lich_player_draw(true, true, false, 5, 2), 2);
        assert!(lich_player_item_action(true, true, 0, 2));
        assert!(!lich_player_item_action(true, true, 1, 1));
        assert!(!lich_player_item_action(false, true, 2, 2));
    }
    #[cfg_attr(test, test)]
    fn movement_retains_analog_magnitude_and_pickup_override() {
        let mut out = [0.; 3];
        let f = [0., 0., -1.];
        let aim = [-1., 2., 3.];
        lich_player_velocity(&f, -0.21, 0.38, false, 0.2, false, &aim, &mut out);
        assert_eq!(out, [0.38, 0., -0.21]);
        lich_player_velocity(&f, 1., 1., true, 0.2, false, &aim, &mut out);
        assert!((dot(out, out) - 0.04).abs() < 1e-7);
        lich_player_velocity(&f, 1., 1., true, 0.2, true, &aim, &mut out);
        assert_eq!(out, aim);
    }
}
