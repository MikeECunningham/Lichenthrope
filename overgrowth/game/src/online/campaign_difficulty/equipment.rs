// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Ownership of authored armor, deployment equipment and purchased weapons.
//! Paths can be inline strings. Build each one at its final address and
//! leave the old object valid until its destructor runs.
use super::*;
use crate::{
    text,
    view::{fixed, owners, records, tree::mutation::Ops as Nodes, vector::Ops as Items},
};

pub(crate) const ARMOR: Items = Items::copying(440, init_armor, drop_armor, copy_armor);
pub(crate) unsafe extern "C" fn init_armor(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 440);
        records::init(dst.add(ARMOR_TEMPLATE_DESCRIPTION));
        let bones = dst.add(ARMOR_TEMPLATE_ATTACHMENT + ATTACHED_ENV_OBJECT_BONE_CONNECTS);
        for i in 0..4 {
            records::matrix(bones.add(i * 72 + BONE_CONNECT_REL_MAT));
        }
        text::empty(dst.add(ARMOR_TEMPLATE_PATH));
        dst.add(ARMOR_TEMPLATE_SCALE)
            .cast::<[f32; 3]>()
            .write([1.; 3]);
        dst.add(ARMOR_TEMPLATE_REFERENCE_SCALE)
            .cast::<f32>()
            .write(1.);
    }
}
pub(crate) unsafe extern "C" fn drop_armor(dst: Ptr) {
    unsafe {
        text::destroy(dst.add(ARMOR_TEMPLATE_PATH));
        records::release(dst.add(ARMOR_TEMPLATE_DESCRIPTION));
    }
}
unsafe extern "C" fn copy_armor(dst: Ptr, src: Ptr) {
    unsafe {
        fixed::assign::<8>(dst, src);
        records::copy(
            dst.add(ARMOR_TEMPLATE_DESCRIPTION),
            src.add(ARMOR_TEMPLATE_DESCRIPTION),
        );
        copy_attachment(
            dst.add(ARMOR_TEMPLATE_ATTACHMENT),
            src.add(ARMOR_TEMPLATE_ATTACHMENT),
        );
        text::copy(dst.add(ARMOR_TEMPLATE_PATH), src.add(ARMOR_TEMPLATE_PATH));
        fixed::assign::<40>(dst.add(ARMOR_TEMPLATE_SCALE), src.add(ARMOR_TEMPLATE_SCALE));
    }
}
pub(crate) unsafe fn copy_attachment(dst: Ptr, src: Ptr) {
    unsafe {
        fixed::assign::<312>(dst, src);
    }
}

pub(crate) const EXTRAS: Items = Items::owned(40, init_extra, drop_extra, copy_extra, take_extra)
    .assignments(assign_extra, shift_extra);
unsafe extern "C" fn init_extra(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 40);
        dst.add(REINFORCEMENT_ACTOR).cast::<i32>().write(-1);
    }
}
unsafe extern "C" fn drop_extra(dst: Ptr) {
    unsafe { owners::free(dst.add(REINFORCEMENT_EQUIPMENT)) }
}
unsafe fn metadata(dst: Ptr, src: Ptr) {
    unsafe {
        fixed::assign::<4>(dst, src);
        fixed::assign::<8>(dst.add(REINFORCEMENT_SEED), src.add(REINFORCEMENT_SEED));
    }
}
unsafe extern "C" fn copy_extra(dst: Ptr, src: Ptr) {
    unsafe {
        metadata(dst, src);
        records::WORD.init_copy(
            dst.add(REINFORCEMENT_EQUIPMENT),
            src.add(REINFORCEMENT_EQUIPMENT),
        );
    }
}
pub(crate) unsafe extern "C" fn take_extra(dst: Ptr, src: Ptr) {
    unsafe {
        metadata(dst, src);
        owners::take(
            dst.add(REINFORCEMENT_EQUIPMENT),
            src.add(REINFORCEMENT_EQUIPMENT),
        );
    }
}
unsafe extern "C" fn assign_extra(dst: Ptr, src: Ptr) {
    unsafe {
        metadata(dst, src);
        records::WORD.assign(
            dst.add(REINFORCEMENT_EQUIPMENT),
            src.add(REINFORCEMENT_EQUIPMENT),
        );
    }
}
unsafe extern "C" fn shift_extra(dst: Ptr, src: Ptr) {
    unsafe {
        replace_extra(dst, src);
    }
}
pub(crate) unsafe fn replace_extra(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        metadata(dst, src);
        records::WORD.assign_move(
            dst.add(REINFORCEMENT_EQUIPMENT),
            src.add(REINFORCEMENT_EQUIPMENT),
        );
        dst
    }
}

pub(crate) const OPPONENTS: Nodes = Nodes::trivial(104, 8, opponent);
unsafe extern "C" fn opponent(pair: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        fixed::assign::<4>(pair, key);
        let dst = pair.add(8);
        dst.write_bytes(0, 64);
        dst.add(OPPONENT_AVATAR).cast::<i32>().write(-1);
        dst.add(OPPONENT_TARGET).cast::<i32>().write(-1);
    }
}
pub(crate) unsafe fn assigned(dst: Ptr, src: Ptr) {
    unsafe {
        text::copy(dst, src);
        fixed::assign::<4>(
            dst.add(ASSIGNED_WEAPON_PURCHASE),
            src.add(ASSIGNED_WEAPON_PURCHASE),
        );
    }
}

pub(crate) const WEAPONS: Items =
    Items::owned(40, init_weapon, drop_weapon, copy_weapon, take_weapon);
unsafe extern "C" fn init_weapon(dst: Ptr) {
    unsafe {
        dst.cast::<[i32; 2]>().write([-1, -1]);
        text::empty(dst.add(WEAPON_PATH));
    }
}
unsafe extern "C" fn drop_weapon(dst: Ptr) {
    unsafe { text::destroy(dst.add(WEAPON_PATH)) }
}
unsafe extern "C" fn copy_weapon(dst: Ptr, src: Ptr) {
    unsafe {
        fixed::assign::<8>(dst, src);
        text::copy(dst.add(WEAPON_PATH), src.add(WEAPON_PATH));
    }
}
unsafe extern "C" fn take_weapon(dst: Ptr, src: Ptr) {
    unsafe {
        fixed::assign::<8>(dst, src);
        text::move_to(dst.add(WEAPON_PATH), src.add(WEAPON_PATH));
    }
}
pub(crate) unsafe fn replace_weapon(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        fixed::assign::<8>(dst, src);
        text::replace(dst.add(WEAPON_PATH), src.add(WEAPON_PATH));
        dst
    }
}
pub(crate) const PURCHASES: Nodes = Nodes::owned(112, 40, new_purchase, drop_purchase);
unsafe extern "C" fn new_purchase(pair: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        fixed::assign::<4>(pair, key);
        text::move_to(pair.add(8), key.add(8));
        init_weapon(pair.add(40));
    }
}
unsafe extern "C" fn drop_purchase(pair: Ptr) {
    unsafe {
        drop_weapon(pair.add(40));
        text::destroy(pair.add(8));
    }
}
