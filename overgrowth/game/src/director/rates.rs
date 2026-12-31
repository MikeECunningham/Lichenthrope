//! Saved price curves keep party income at bit 18. The archetype price
//! occupies the next three bits, leaving all earlier fields in place.
//! SPDX-License-Identifier: Apache-2.0
pub(crate) const AI: usize = 0;
pub(crate) const STATS: usize = 1;
pub(crate) const ARMOR: usize = 2;
pub(crate) const WEAPONS: usize = 3;
pub(crate) const COUNT: usize = 4;
pub(crate) const SPECIES: usize = 5;
pub(crate) const PARTY: usize = 6;
pub(crate) const ARCHETYPE: usize = 7;
pub(crate) const STANDARD: i32 = 2;

pub(crate) fn pack(fields: [i32; 8]) -> i32 {
    fields.into_iter().rev().fold(0, |word, n| (word << 3) | n)
}
pub(crate) fn get(word: i32, field: usize) -> i32 {
    if word == -1 {
        STANDARD
    } else {
        (word >> (field * 3)) & 7
    }
}
pub(crate) fn valid(word: i32) -> bool {
    (0..1 << 24).contains(&word) && (0..=ARCHETYPE).all(|i| get(word, i) <= 4)
}
pub(super) fn tier(base: i32, rate: i32) -> i32 {
    if !(1..=4).contains(&rate) {
        return -1;
    }
    1 + (2 * (base - 1) + rate - 1) / rate
}
pub(super) fn premium(ranks: i32, rate: i32) -> i32 {
    super::CREDIT * ranks * (ranks - 1) / [1, 2, 6, 12, 24][rate as usize]
}
pub(crate) fn crowding(planned: i32, rate: i32, battery: i32) -> i32 {
    if planned <= 0 {
        return 0;
    }
    if !(1..=4).contains(&rate) {
        return i32::MAX;
    }
    let width = ((23 + 3 * (battery.clamp(11, 34) - 11)) * rate) as u64;
    let exponent = planned as u64 * 46;
    if exponent / width >= 31 {
        return i32::MAX;
    }
    let power = 1u64 << (exponent / width);
    (power - 1 + (power * (exponent % width)).div_ceil(width)).min(i32::MAX as u64) as i32
}
