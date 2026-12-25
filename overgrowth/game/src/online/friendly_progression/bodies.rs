//! SPDX-License-Identifier: Apache-2.0
//! Race ownership is per fighter, independent of purchase order. The old
//! profile and free-card keys identify the target body by index.
use super::*;
use crate::text;

const WOLF: i32 = 4;
const OTHER_BODIES: i32 = (1 << WOLF) - 1;
const ART: [&str; 5] = [
    "rat_actor",
    "turner",
    "male_cat_actor",
    "dog",
    "male_wolf_actor",
];

/// A zero mask represents a new character or an old contiguous ladder save.
fn owned(mask: i32, first: i32, highest: i32) -> i32 {
    if mask != 0 {
        return mask;
    }
    if highest < 0 {
        return 0;
    }
    (2 << highest) - (1 << if first < 0 { highest } else { first })
}

fn eligible(mask: i32, race: i32) -> bool {
    mask != 0 && mask & (1 << race) == 0 && (race != WOLF || mask & OTHER_BODIES == OTHER_BODIES)
}

pub(super) unsafe fn mask(seat: Ptr) -> i32 {
    unsafe {
        let high = friendly_progression_anonymous_namespace_highest_race(seat);
        if high < 0 {
            return 0;
        }
        let players = ffi::global_run().add(RUN_PLAYERS);
        let mut found = NULL;
        let mut end = NULL;
        ffi::map_find(
            (&raw mut found).cast(),
            players,
            seat.add(PLAYER_STATE_PLAYER_ID),
        );
        ffi::map_end((&raw mut end).cast(), players);
        if found == end {
            return 1 << high;
        }
        let account = ffi::rb_tree_iterator_get((&raw mut found).cast()).add(PAIR_SECOND_2);
        owned(
            *account.add(ACCOUNT_UNLOCKED_RACES).cast(),
            *account.add(ACCOUNT_FIRST_RACE).cast(),
            high,
        )
    }
}

pub(super) unsafe fn grant(account: Ptr, id: u32, race: i32) -> bool {
    unsafe {
        let seat = friendly_progression_anonymous_namespace_seat(id);
        if seat.is_null() {
            return false;
        }
        let have = mask(seat);
        if !eligible(have, race) {
            return false;
        }
        let high = friendly_progression_anonymous_namespace_highest_race(seat);
        let first = account.add(ACCOUNT_FIRST_RACE).cast::<i32>();
        if *first < 0 {
            *first = high
        }
        *account.add(ACCOUNT_UNLOCKED_RACES).cast::<i32>() = have | (1 << race);
        *account.add(ACCOUNT_RACE).cast::<i32>() = high.max(race);
        *account.add(ACCOUNT_EQUIPPED_RACE).cast::<i32>() = if race > high { -1 } else { race };
        true
    }
}

unsafe fn write(dst: Ptr, s: &str) {
    unsafe { text::from_bytes(dst, s.as_ptr().cast_mut(), s.len() as u64) }
}

pub(super) unsafe fn key(out: Ptr, tier: i32) {
    unsafe { write(out, &format!("race_upgrade:{tier}")) }
}

pub(super) unsafe fn profiles(list: Ptr) {
    unsafe {
        for (tier, race) in races::RACES.iter().enumerate() {
            let art = format!("Data/UI/spawner/thumbs/Character/{}.png", ART[tier]);
            let label = format!("Unlock {}", race.name.to_string_lossy());
            let record = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_upgrade_definition)));
            ffi::vector_push_back_13(
                list,
                record.create(|dst| {
                    zero_bytes(dst, 136);
                    key(dst.add(UPGRADE_DEFINITION_ID), tier as i32);
                    write(dst.add(UPGRADE_DEFINITION_LABEL), &label);
                    write(dst.add(UPGRADE_DEFINITION_ARTWORK), &art);
                    text::empty(dst.add(UPGRADE_DEFINITION_PREREQUISITE));
                    *dst.add(UPGRADE_DEFINITION_RARITY).cast::<i32>() = tier.max(1) as i32;
                }),
            );
        }
    }
}

pub(super) unsafe fn cards(offer: Ptr, offers: Ptr, choices: Ptr, free: bool) {
    unsafe {
        let candidates: Vec<_> = view::elements::<4>(choices)
            .read_slice::<u32>()
            .iter()
            .filter_map(|&id| {
                let seat = friendly_progression_anonymous_namespace_seat(id);
                let bits = mask(seat);
                (bits != 0).then_some((id, seat, bits))
            })
            .collect();
        let rule = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let price = friendly_progression_anonymous_namespace_rule(
            rule.create(|dst| text::from_c(dst, c_text(c"recruit_base"))),
        );
        for (tier, body) in races::RACES.iter().enumerate() {
            let count = candidates
                .iter()
                .filter(|(_, _, have)| have & (1 << tier) != 0)
                .count();
            if count == candidates.len() {
                continue;
            }
            // Choice order is the team's existing human-first rotation.
            let name = body.name.to_string_lossy();
            let (recipient, label, detail) = match candidates
                .iter()
                .find(|(_, _, have)| eligible(*have, tier as i32))
            {
                Some(&(id, seat, _)) => {
                    let member =
                        String::from_utf8_lossy(text::bytes(seat.add(PLAYER_STATE_PLAYERNAME)));
                    (
                        id,
                        format!("Unlock {name}"),
                        format!("Unlock and equip {name} for {member}."),
                    )
                }
                None if free => continue,
                None => (
                    u32::MAX,
                    "Wolf (locked)".into(),
                    "Unlock Mouse, Rabbit, Cat and Dog on the same character first.".into(),
                ),
            };
            let id = format!("race_{}", body.species.to_string_lossy());
            let k = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let l = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let d = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            friendly_progression_anonymous_namespace_catalog_offer(
                offer,
                k.create(|dst| write(dst, &id)),
                l.create(|dst| write(dst, &label)),
                d.create(|dst| write(dst, &detail)),
                libm::round(price * catalog::RACE_PRICE[tier]),
                tier as i32,
                recipient,
                count as i32,
                candidates.len() as i32,
            );
            *view::elements::<160>(offers)
                .back()
                .add(OFFER_NEXT_RACE)
                .cast::<i32>() = tier as i32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ladders_and_sparse_unlocks_preserve_the_starting_character() {
        assert_eq!(owned(0, -1, -1), 0);
        assert_eq!(owned(0, -1, 3), 8);
        assert_eq!(owned(0, 1, 3), 14);
        assert_eq!(owned(10, 1, 3), 10);
        assert_eq!(owned(10, 3, 3), 10);
        assert!(eligible(2, 3));
        assert!(eligible(8, 0));
        for mask in 0..32 {
            assert_eq!(eligible(mask, WOLF), mask == OTHER_BODIES);
            for tier in 0..WOLF {
                assert_eq!(eligible(mask, tier), mask != 0 && mask & (1 << tier) == 0);
            }
        }
    }
}
