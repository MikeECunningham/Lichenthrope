// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! The campaign director, difficulty display and equipment pool have
//! independent owners. Replacing one must not reset or retain the others.
use super::*;
use crate::{
    text,
    view::{owners, shared, tree::mutation::Ops},
};

unsafe extern "C" fn new_gear(node: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        node.cast::<i32>().write(key.cast::<i32>().read());
        let data = node.add(8);
        data.write_bytes(0, 96);
        data.add(EQUIPMENT_PURCHASES).cast::<i32>().write(-1);
        data.add(EQUIPMENT_RESERVED_REGIONS).cast::<i32>().write(-1);
    }
}
unsafe extern "C" fn drop_gear(node: Ptr) {
    unsafe {
        let data = node.add(8);
        owners::free(data.add(EQUIPMENT_WEAPONS));
        owners::free(data.add(EQUIPMENT_ARMOR));
    }
}
pub(crate) const GEAR: Ops = Ops::owned(136, 8, new_gear, drop_gear);

unsafe extern "C" fn new_encounter(node: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        std::ptr::copy_nonoverlapping(key, node, 8);
        let data = node.add(8);
        data.write_bytes(0, 168);
        data.add(ENCOUNTER_HOTSPOT).cast::<i32>().write(-1);
        owners::tree(data.add(ENCOUNTER_BOSSES));
        owners::tree(data.add(ENCOUNTER_OPPOSING_SEATS));
    }
}
unsafe extern "C" fn drop_encounter(node: Ptr) {
    unsafe {
        let data = node.add(8);
        Ops::free_words(data.add(ENCOUNTER_OPPOSING_SEATS));
        equipment::EXTRAS.free(data.add(ENCOUNTER_EXTRAS));
        Ops::free_words(data.add(ENCOUNTER_BOSSES));
        owners::free(data.add(ENCOUNTER_ORIGINALS));
    }
}
pub(crate) const ENCOUNTERS: Ops = Ops::owned(208, 8, new_encounter, drop_encounter);

unsafe extern "C" fn applied(row: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        row.cast::<i32>().write(key.cast::<i32>().read());
        row.add(4).write_bytes(0, 24);
    }
}
unsafe extern "C" fn combat(row: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        row.cast::<i32>().write(key.cast::<i32>().read());
        row.add(8).cast::<f64>().write(0.);
    }
}
pub(crate) const APPLIED: Ops = Ops::trivial(64, 4, applied);
pub(crate) const COMBAT: Ops = Ops::trivial(48, 8, combat);

pub(crate) unsafe fn campaign(owner: Ptr) {
    unsafe fn initialize(state: Ptr) {
        unsafe {
            for offset in [
                CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS,
                CAMPAIGN_DIFFICULTY_STATE_APPLIED,
                CAMPAIGN_DIFFICULTY_STATE_DIRECTOR_CREDITS,
                CAMPAIGN_DIFFICULTY_STATE_GEAR,
                CAMPAIGN_DIFFICULTY_STATE_OPPONENTS,
                CAMPAIGN_DIFFICULTY_STATE_ENGAGED,
                CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_SEATS,
                CAMPAIGN_DIFFICULTY_STATE_MEMBER_COMBAT,
            ] {
                owners::tree(state.add(offset));
            }
            state
                .add(CAMPAIGN_DIFFICULTY_STATE_GEAR_CURSOR)
                .cast::<i32>()
                .write(-1);
            state
                .add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_TARGET)
                .cast::<i32>()
                .write(-1);
            for t in [
                CAMPAIGN_DIFFICULTY_STATE_LAST_COMBAT,
                CAMPAIGN_DIFFICULTY_STATE_LAST_DEPLOYMENT,
            ] {
                state.add(t).cast::<f64>().write(-100000.);
            }
            state
                .add(CAMPAIGN_DIFFICULTY_STATE_ACTIVE_ENCOUNTER)
                .cast::<[i32; 2]>()
                .write([-1, -1]);
        }
    }
    unsafe fn release(state: Ptr) {
        unsafe {
            COMBAT.free(state.add(CAMPAIGN_DIFFICULTY_STATE_MEMBER_COMBAT));
            Ops::free_words(state.add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_SEATS));
            Ops::free_words(state.add(CAMPAIGN_DIFFICULTY_STATE_ENGAGED));
            equipment::OPPONENTS.free(state.add(CAMPAIGN_DIFFICULTY_STATE_OPPONENTS));
            GEAR.free(state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR));
            Ops::free_words(state.add(CAMPAIGN_DIFFICULTY_STATE_DIRECTOR_CREDITS));
            APPLIED.free(state.add(CAMPAIGN_DIFFICULTY_STATE_APPLIED));
            ENCOUNTERS.free(state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS));
        }
    }
    unsafe { shared::record::<464>(owner, initialize, release) }
}

pub(crate) unsafe fn hud(owner: Ptr) {
    unsafe fn initialize(data: Ptr) {
        unsafe {
            text::empty(data.add(DIFFICULTY_HUD_STATE_LEVEL));
            text::empty(data.add(DIFFICULTY_HUD_STATE_PAYLOAD));
        }
    }
    unsafe fn release(data: Ptr) {
        unsafe {
            text::destroy(data.add(DIFFICULTY_HUD_STATE_PAYLOAD));
            text::destroy(data.add(DIFFICULTY_HUD_STATE_LEVEL));
        }
    }
    unsafe { shared::record::<80>(owner, initialize, release) }
}

unsafe extern "C" fn new_seat(row: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        row.cast::<u32>().write(key.cast::<u32>().read());
        let data = row.add(8);
        data.write_bytes(0, 40);
        data.add(SEAT_AVATAR).cast::<i32>().write(-1);
    }
}
unsafe extern "C" fn drop_seat(row: Ptr) {
    unsafe { equipment::WEAPONS.free(row.add(8 + SEAT_REPLACED)) }
}
pub(crate) const SEATS: Ops = Ops::owned(80, 8, new_seat, drop_seat);

pub(crate) unsafe fn pool(owner: Ptr) {
    unsafe fn initialize(data: Ptr) {
        unsafe {
            for field in [
                PROGRESSION_EQUIPMENT_STATE_SEATS,
                PROGRESSION_EQUIPMENT_STATE_PURCHASES,
                PROGRESSION_EQUIPMENT_STATE_SUPPRESSED_ARMOR,
            ] {
                owners::tree(data.add(field));
            }
        }
    }
    unsafe fn release(data: Ptr) {
        unsafe {
            Ops::free_words(data.add(PROGRESSION_EQUIPMENT_STATE_SUPPRESSED_ARMOR));
            equipment::PURCHASES.free(data.add(PROGRESSION_EQUIPMENT_STATE_PURCHASES));
            SEATS.free(data.add(PROGRESSION_EQUIPMENT_STATE_SEATS));
        }
    }
    unsafe { shared::record::<160>(owner, initialize, release) }
}
