//! The next AI step can change even while the currently playing strike
//! cannot. Serialize decisions in a fixed schema, never VM registration
//! numbers, raw object handles or module-specific symbol indices.
use super::*;
use crate::{
    main::steps::action::Bytes,
    script_state::{lich_ck_count, lich_ck_id, lich_ck_slot, lich_ck_type},
};

pub(super) const VALUES: [&CStr; 39] = [
    c"goal",
    c"sub_goal",
    c"sub_goal_pick_time",
    c"path_find_type",
    c"path_find_give_up_time",
    c"trying_to_climb",
    c"investigate_body_time",
    c"patrol_wait_until",
    c"ally_id",
    c"escort_id",
    c"weapon_target_id",
    c"chase_target_id",
    c"old_waypoint_target_id",
    c"notice_target_aggression_id",
    c"notice_target_aggression_delay",
    c"lobby_escort_player_id",
    c"lobby_escort_combat_until",
    c"lobby_escort_aggressor",
    c"last_throw_attempt_time",
    c"block_delay",
    c"dodge_delay",
    c"get_weapon_delay",
    c"will_counter_jump_kick",
    c"will_avoid_jump_kick",
    c"wants_to_roll",
    c"pvp_choke_target",
    c"head_choke_queue",
    c"attack_predictability",
    c"block_stunned",
    c"block_stunned_by_id",
    c"active_blocking",
    c"active_block_duration",
    c"active_block_recharge",
    c"pre_jump",
    c"pre_jump_time",
    c"roll_count",
    c"roll_recovery_time",
    c"g_wearing_metal_armor",
    c"left_handed",
];
pub(super) const VECTORS: [&CStr; 6] = [
    c"nav_target",
    c"path_find_point",
    c"jump_target_vel",
    c"climb_dir",
    c"flee_dest",
    c"roll_direction",
];

pub(super) unsafe fn collect(out: &mut Bytes, ctx: Ptr, module: Ptr, vars: &Symbols) {
    unsafe {
        for &name in &vars.values {
            match field(module, name) {
                Some((AS_TYPEID_BOOL, p)) => {
                    out.byte(1);
                    out.byte(*p);
                }
                Some((ty, p)) => {
                    // AngelScript enum ids depend on module registration.
                    // Hash their value at the declared width, like an int.
                    let scalar = matches!(ty, AS_TYPEID_INT32 | AS_TYPEID_UINT32 | AS_TYPEID_FLOAT)
                        || {
                            let kind = lich_ck_type(ctx.cast(), ty as i32);
                            !kind.handle
                                && (kind.enumeration || kind.name.is_null())
                                && kind.size == 4
                        };
                    if scalar {
                        out.byte(4);
                        out.words(p, &[0]);
                    } else {
                        out.byte(0);
                    }
                }
                None => out.byte(0),
            }
        }
        let vec = lich_ck_id(ctx.cast(), c"vec3".as_ptr());
        if vec > 0 && lich_ck_type(ctx.cast(), vec).size == 12 {
            out.byte(1);
            for &name in &vars.vectors {
                if let Some((ty, p)) = field(module, name)
                    && ty == vec as u32
                {
                    out.byte(1);
                    out.words(p, &[0, 4, 8]);
                } else {
                    out.byte(0);
                }
            }
        } else {
            out.byte(0);
        }
        if let Some((ty, p)) = field(module, vars.weapon_slots)
            && ty as i32 == lich_ck_id(ctx.cast(), c"array<int>".as_ptr())
        {
            let len = lich_ck_count(p.cast());
            out.number(len);
            // Only the two hands, two belts and two sheath links are
            // meaningful to the character controller.
            for i in 0..len.min(6) {
                let cell = lich_ck_slot(p.cast(), i);
                out.number(if cell.is_null() {
                    u32::MAX
                } else {
                    cell.cast::<u32>().read_unaligned()
                });
            }
        } else {
            out.number(u32::MAX);
        }
    }
}
