//! Host shop recipients and per-region armor from friendly_progression.cpp
//! and armor_protection.h. Port of Overdone, Apache-2.0.
use std::{cmp::Reverse, ffi::c_char};

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_armor_guard(region: u32) -> bool {
    (3..9).contains(&region)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_material_next(region: u32, current: i32) -> i32 {
    if region >= 9 || current >= 4 {
        0
    } else if current == 0 && !lich_armor_guard(region) {
        2
    } else {
        current + 1
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_material_restore(region: u32, material: i32, legacy: bool) -> i32 {
    if !legacy {
        if material == 1 && !lich_armor_guard(region) {
            2
        } else {
            material
        }
    } else if matches!(material, 0 | 3) {
        material
    } else if lich_armor_guard(region) {
        1
    } else {
        3
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_material_name(m: i32) -> *const c_char {
    [c"", c"Wood", c"Chitin", c"Dog armor", c"Therium grey"][m.clamp(0, 4) as usize].as_ptr()
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_armor_rating(pieces: &[i32; 9]) -> f32 {
    let weights = [0.28, 0.20, 0.30, 0.065, 0.065, 0.09, 0.09, 0.095, 0.095];
    pieces.iter().zip(weights).fold(0., |acc, (&tier, weight)| {
        acc + weight * [0., 0.5, 0.85, 1.30, 1.75][tier.clamp(0, 4) as usize]
    })
}
fn material(path: &[u8], fallback: i32) -> i32 {
    let has = |s: &str| path.windows(s.len()).any(|w| w == s.as_bytes());
    if has("chitinarmour/") {
        2
    } else if has("dog_armour_grey/") {
        4
    } else if has("dog_armor/") {
        3
    } else if ["wood", "bone", "reinforced", "leather", "cloth"]
        .into_iter()
        .any(has)
    {
        1
    } else {
        fallback
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_material(path: *const u8, n: usize, fallback: i32) -> i32 {
    if n == 0 {
        return fallback;
    }
    // SAFETY: C++ lends the asset path for this call, without assuming UTF-8.
    material(unsafe { std::slice::from_raw_parts(path, n) }, fallback)
}

#[repr(C)]
#[derive(Default)]
pub(crate) struct Tier {
    next: i32,
    missing: i32,
    total: i32,
    recipient: u32,
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_team_tier(t: &mut Tier, id: u32, next: i32) {
    t.total += 1;
    if next == 0 {
        return;
    }
    if t.next == 0 || next < t.next {
        t.next = next;
        t.recipient = id;
        t.missing = 0;
    }
    if next == t.next {
        t.missing += 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub(crate) struct Member {
    seat: u32,
    bot: bool,
}
fn rotate(members: &mut [Member], last: u32) {
    // Members enter sorted by ID. Equal priorities retain rotation order.
    let offset = members.partition_point(|p| p.seat <= last);
    members.rotate_left(offset);
    members.sort_by_key(|p| p.bot);
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_team_rotate(p: *mut Member, n: usize, last: u32) {
    if n != 0 {
        // SAFETY: the native buffer consists of n initialized members.
        rotate(unsafe { std::slice::from_raw_parts_mut(p, n) }, last);
    }
}

#[derive(Clone, Copy, Default)]
#[repr(C)]
pub(crate) struct Recipient {
    id: u32,
    present: bool,
    main: bool,
    dagger: bool,
    free_belt: bool,
    free_hands: i32,
}
impl Recipient {
    fn priority(
        self,
        hands: i32,
        sheath: bool,
        offhand: bool,
    ) -> (bool, bool, bool, bool, Reverse<i32>) {
        let fits = self.free_hands >= hands || self.free_belt && sheath;
        (
            !self.present,
            !fits,
            self.main || self.dagger,
            if offhand { self.dagger } else { self.main },
            Reverse(self.free_hands),
        )
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_team_prefer(
    candidate: &Recipient,
    current: &Recipient,
    hands: i32,
    sheath: bool,
    offhand: bool,
) -> i32 {
    i32::from(candidate.priority(hands, sheath, offhand) < current.priority(hands, sheath, offhand))
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_assignment_fits(slot: i32, hands: i32, other: i32, sheath: bool) -> i32 {
    i32::from(match slot {
        0 | 1 => other < 0 || (other == 1 && hands == 1),
        2 | 3 => sheath,
        _ => false,
    })
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_auto_slot(
    allowed: u32,
    occupied: u32,
    free_hands: i32,
    required: i32,
    offhand: bool,
) -> i32 {
    let order = if offhand { [3, 2, 0, 1] } else { [2, 3, 1, 0] };
    for empty in [true, false] {
        for slot in order {
            if allowed & (1 << slot) == 0 {
                continue;
            }
            if empty && (occupied & (1 << slot) != 0 || (slot < 2 && free_hands < required)) {
                continue;
            }
            return slot;
        }
    }
    -1
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_floor_share(remaining: f64, recipients: usize) -> f64 {
    if recipients == 0 {
        0.
    } else {
        remaining.min((remaining / recipients as f64).ceil())
    }
}

#[cfg(lich_client)]
pub use tests::CHECKS;
#[cfg(any(lich_client, test))]
mod tests {
    #[cfg(lich_client)]
    crate::diagnostics::suite!(
        "Shop",
        authored_material_priority_and_migration,
        coverage_combines_distinct_slots_and_clamps_bad_tiers,
        serve_humans_in_rotation_and_track_missing_tier,
        spare_hands_then_named_socket_fallback,
        sale_remainder_goes_in_seat_order,
    );
    use super::*;
    #[cfg_attr(test, test)]
    fn authored_material_priority_and_migration() {
        assert_eq!(material(b"wood/chitinarmour/arm", 1), 2);
        assert_eq!(material(b"dog_armour_grey/chest", 3), 4);
        assert_eq!(material(b"dog_armor/wood", 1), 3);
        assert_eq!(material(b"cloth", 4), 1);
        assert_eq!(material(b"unknown", 3), 3);
        for r in 0..9 {
            let first = if r < 3 { 2 } else { 1 };
            assert_eq!(lich_material_next(r, 0), first);
            assert_eq!(lich_material_restore(r, 1, false), first);
            assert_eq!(lich_material_restore(r, 2, true), if r < 3 { 3 } else { 1 });
            assert_eq!(lich_material_next(r, 4), 0);
        }
    }
    #[cfg_attr(test, test)]
    fn coverage_combines_distinct_slots_and_clamps_bad_tiers() {
        let mut gear = [0; 9];
        gear[3] = 1;
        gear[5] = 2;
        assert_eq!(lich_armor_rating(&gear), 0.065 * 0.5 + 0.09 * 0.85);
        assert_eq!(lich_armor_rating(&[42; 9]), lich_armor_rating(&[4; 9]));
    }
    #[cfg_attr(test, test)]
    fn serve_humans_in_rotation_and_track_missing_tier() {
        let mut team = [1, 2, 3, 4, 5].map(|seat| Member {
            seat,
            bot: seat == 2 || seat == 4,
        });
        rotate(&mut team, 3);
        assert_eq!(team.map(|m| m.seat), [5, 1, 3, 4, 2]);
        let mut tier = Tier::default();
        for (member, next) in team.iter().zip([0, 3, 2, 2, 3]) {
            lich_team_tier(&mut tier, member.seat, next)
        }
        assert_eq!(
            (tier.recipient, tier.next, tier.missing, tier.total),
            (3, 2, 2, 5)
        );
    }
    #[cfg_attr(test, test)]
    fn spare_hands_then_named_socket_fallback() {
        assert_eq!(lich_assignment_fits(0, 2, 1, true), 0);
        assert_eq!(lich_assignment_fits(2, 2, 1, true), 1);
        assert_eq!(lich_auto_slot(15, 3, 0, 1, true), 3);
        assert_eq!(lich_auto_slot(3, 1, 1, 2, false), 1);
        assert_eq!(lich_auto_slot(0, 0, 2, 2, false), -1);
        let a = Recipient {
            present: true,
            free_hands: 2,
            ..Recipient::default()
        };
        let b = Recipient {
            main: true,
            free_hands: 0,
            ..a
        };
        assert_eq!(lich_team_prefer(&a, &b, 2, false, false), 1);
        assert_eq!(lich_team_prefer(&a, &a, 2, false, false), 0);
    }
    #[cfg_attr(test, test)]
    fn sale_remainder_goes_in_seat_order() {
        let mut pool = 8.;
        let parts = [3, 2, 1].map(|n| {
            let s = lich_floor_share(pool, n);
            pool -= s;
            s
        });
        assert_eq!(parts, [3., 3., 2.]);
        assert_eq!(pool, 0.);
    }
}
