// SPDX-License-Identifier: Apache-2.0
// Port of Overgrowth Online's Source/Online/weapon_inventory.cpp.

//! Four-slot inventory for game avatars. Script entries are authoritative
//! during swaps. The rig supplies attachments that have yet to reach the
//! host through script updates. Pointers are borrowed identity tokens only.

use std::ffi::c_void;

type Item = *const c_void;
type Slots = [Item; 4];
#[cfg(not(lich_client))]
mod fixture {
    use super::{Item, Slots};
    type Cost = extern "C" fn(Item) -> i32;
    #[unsafe(no_mangle)]
    extern "C" fn lich_inventory_free(slots:&Slots,cost:Cost)->i32{
        super::lich_inventory_free(slots,|item| cost(item))
    }
    #[unsafe(no_mangle)]
    extern "C" fn lich_inventory_support(slots:&Slots,slot:i32,cost:Cost)->i32{
        super::lich_inventory_support(slots,slot,|item| cost(item))
    }
    #[unsafe(no_mangle)]
    extern "C" fn lich_inventory_can_place(slots:&Slots,index:i32,candidate:Item,required:Cost,cost:Cost)->i32 {
        super::lich_inventory_can_place(slots,index,candidate,|item|required(item),|item|cost(item))
    }
    #[unsafe(no_mangle)]
    extern "C" fn lich_inventory_choose(slots:&Slots,available:u32,prefer_mirrored:bool,required:i32,cost:Cost)->i32 {
        super::lich_inventory_choose(slots,available,prefer_mirrored,required, |item|cost(item))
    }
}
const HAND: i32 = 0;
const BELT: i32 = 1;

fn socket(kind: i32, mirrored: bool) -> Option<usize> {
    match (kind, mirrored) {
        (HAND, true) => Some(0),
        (HAND, false) => Some(1),
        (BELT, false) => Some(2),
        (BELT, true) => Some(3),
        _ => None,
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_inventory_socket(kind: i32, mirrored: bool) -> i32 {
    socket(kind, mirrored).map_or(-1, |index| index as i32)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_inventory_mirrored(index: i32) -> i32 {
    i32::from(matches!(index, 0 | 3))
}

/// Process script entries in array order, then rig entries in attachment
/// order. A negative script index marks a rig entry.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_inventory_record(
    slots: &mut Slots,
    item: Item,
    script_index: i32,
    kind: i32,
    mirrored: bool,
) {
    if item.is_null() || slots.contains(&item) {
        return;
    }
    let index = if script_index >= 0 {
        script_index as usize
    } else {
        let Some(preferred) = socket(kind, mirrored) else {
            return;
        };
        if kind == HAND && !slots[preferred].is_null() {
            1 - preferred
        } else {
            preferred
        }
    };
    if let Some(slot) = slots.get_mut(index)
        && slot.is_null()
    {
        *slot = item;
    }
}

pub(crate) fn lich_inventory_free(slots: &Slots, cost: impl Fn(Item) -> i32) -> i32 {
    let mut free = 2;
    for &item in &slots[..2] {
        if !item.is_null() {
            free -= cost(item);
        }
    }
    free.max(0)
}

pub(crate) fn lich_inventory_support(slots: &Slots, slot: i32, cost: impl Fn(Item) -> i32) -> i32 {
    if !(0..2).contains(&slot) || !slots[slot as usize].is_null() {
        return -1;
    }
    let other = slots[1 - slot as usize];
    if !other.is_null() && cost(other) == 2 {
        1 - slot
    } else {
        -1
    }
}

pub(crate) fn lich_inventory_can_place(
    slots: &Slots,
    index: i32,
    candidate: Item,
    required: impl Fn(Item) -> i32,
    cost: impl Fn(Item) -> i32,
) -> i32 {
    i32::from(
        (0..4).contains(&index)
            && slots[index as usize].is_null()
            && (index >= 2 || required(candidate) <= lich_inventory_free(slots, cost)),
    )
}

/// Exact socket lookup and preferred placement are distinct. Restoring
/// a known slot only needs the matching socket on the current character.
pub(crate) fn lich_inventory_choose(
    slots: &Slots,
    available: u32,
    prefer_mirrored: bool,
    required: i32,
    cost: impl Fn(Item) -> i32,
) -> i32 {
    for kind in [BELT, HAND] {
        if kind == HAND && required > lich_inventory_free(slots, &cost) {
            continue;
        }
        for mirror in [prefer_mirrored, !prefer_mirrored] {
            if let Some(i) = socket(kind, mirror)
                && slots[i].is_null()
                && available & (1 << i) != 0
            {
                return i as i32;
            }
        }
    }
    -1
}

/// Legacy saves stored two category bits. The current format records each
/// applicable character slot, including multiple slots of the same category.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_inventory_pending(
    mut pending: i32,
    legacy: i32,
    categories: &[i32; 4],
) -> i32 {
    for (i, &mask) in categories.iter().enumerate() {
        if legacy & mask != 0 {
            pending |= 1 << i;
        }
    }
    pending
}

/// For an unbound saved entry, search the actor's original slots starting
/// at the saved index. The engine omits used and explicitly reserved items.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_inventory_reuse(start: u32, eligible: u32) -> i32 {
    for offset in 0..4 {
        let index = (start + offset) % 4;
        if eligible & (1 << index) != 0 {
            return index as i32;
        }
    }
    -1
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_inventory_transform(values: &[f64; 4], rotation: bool) -> i32 {
    let mut norm = 0.0;
    for &value in &values[..if rotation { 4 } else { 3 }] {
        if !value.is_finite() || value.abs() > 1_000_000.0 {
            return 0;
        }
        norm += value * value;
    }
    i32::from(!rotation || (norm - 1.0).abs() <= 0.01)
}

#[cfg(lich_client)]
pub use tests::CHECKS;
#[cfg(any(lich_client, test))]
mod tests {
    #[cfg(lich_client)]
    crate::diagnostics::suite!(
        "CampaignEquipment",
        scripted_slots_win_and_a_duplicate_does_not_consume_a_slot,
        simultaneous_rig_updates_can_share_a_preferred_side,
        placement_honors_capacity_and_invalid_indices,
        available_slots_follow_character_mirror_preference,
        saved_items_reuse_starters_in_circular_order_and_expand_legacy_bits,
        floor_save_accepts_bounded_positions_and_unit_rotations,
    );
    use super::*;

    const EMPTY: Slots = [std::ptr::null(); 4];
    // Opaque fixture tokens. Neither the solver nor the test dereferences them.
    const ONE: Item = std::ptr::without_provenance(1);
    const TWO: Item = std::ptr::without_provenance(2);
    const THIRD: Item = std::ptr::without_provenance(3);

    fn cost(item: Item) -> i32 {
        if item == TWO { 2 } else { 1 }
    }

    #[cfg_attr(test, test)]
    fn scripted_slots_win_and_a_duplicate_does_not_consume_a_slot() {
        let mut slots = EMPTY;
        lich_inventory_record(&mut slots, ONE, 3, 0, false);
        lich_inventory_record(&mut slots, ONE, -1, HAND, false);
        lich_inventory_record(&mut slots, TWO, -1, BELT, true);
        lich_inventory_record(&mut slots, THIRD, -1, 2, true);
        assert_eq!(slots, [EMPTY[0], EMPTY[1], EMPTY[2], ONE]);
    }

    #[cfg_attr(test, test)]
    fn simultaneous_rig_updates_can_share_a_preferred_side() {
        let mut slots = EMPTY;
        for item in [ONE, THIRD, TWO] {
            lich_inventory_record(&mut slots, item, -1, HAND, false);
        }
        assert_eq!(slots, [THIRD, ONE, EMPTY[2], EMPTY[3]]);
        assert_eq!(lich_inventory_free(&slots, cost), 0);
        assert_eq!(lich_inventory_support(&slots, 0, cost), -1);
    }

    #[cfg_attr(test, test)]
    fn placement_honors_capacity_and_invalid_indices() {
        let mut slots = EMPTY;
        slots[0] = TWO;
        assert_eq!(lich_inventory_free(&slots, cost), 0);
        assert_eq!(lich_inventory_support(&slots, 1, cost), 0);
        assert_eq!(lich_inventory_can_place(&slots, 1, ONE, cost, cost), 0);
        assert_eq!(lich_inventory_can_place(&slots, 2, TWO, cost, cost), 1);
        for i in [-1, 4, i32::MAX] {
            assert_eq!(lich_inventory_support(&slots, i, cost), -1);
            assert_eq!(lich_inventory_can_place(&slots, i, ONE, cost, cost), 0);
        }
    }

    #[cfg_attr(test, test)]
    fn available_slots_follow_character_mirror_preference() {
        assert_eq!(lich_inventory_choose(&EMPTY, 15, true, 1, cost), 3);
        assert_eq!(lich_inventory_choose(&EMPTY, 15, false, 1, cost), 2);
        assert_eq!(lich_inventory_choose(&EMPTY, 3, true, 1, cost), 0);
        assert_eq!(lich_inventory_choose(&EMPTY, 2, true, 1, cost), 1);
        assert_eq!(lich_inventory_choose(&EMPTY, 0, false, 1, cost), -1);
        for slot in 0..4 {
            let kind = if slot < 2 { HAND } else { BELT };
            assert_eq!(
                lich_inventory_socket(kind, lich_inventory_mirrored(slot) != 0),
                slot
            );
        }
    }

    #[cfg_attr(test, test)]
    fn saved_items_reuse_starters_in_circular_order_and_expand_legacy_bits() {
        assert_eq!(lich_inventory_reuse(3, 0b0110), 1);
        assert_eq!(lich_inventory_reuse(2, 0b1100), 2);
        assert_eq!(lich_inventory_reuse(1, 0), -1);
        assert_eq!(lich_inventory_pending(8, 1, &[1, 2, 1, 0]), 0b1101);
        assert_eq!(lich_inventory_pending(0, 3, &[1, 2, 1, 0]), 0b0111);
    }

    #[cfg_attr(test, test)]
    fn floor_save_accepts_bounded_positions_and_unit_rotations() {
        assert_eq!(lich_inventory_transform(&[0.0, 0.0, 1e6, 0.0], false), 1);
        assert_eq!(
            lich_inventory_transform(&[0.0, 0.0, 1e6 + 1.0, 0.0], false),
            0
        );
        assert_eq!(lich_inventory_transform(&[0.0, 0.0, 0.0, 1.0], true), 1);
        assert_eq!(lich_inventory_transform(&[0.0; 4], true), 0);
        assert_eq!(lich_inventory_transform(&[f64::NAN; 4], true), 0);
    }
}
