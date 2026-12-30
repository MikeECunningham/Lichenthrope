//! Script registrations and lifetime callbacks implemented by the Rust host.
//! Keep the storage ABI explicit for opaque owners. A returned engine
//! string uses a caller-supplied destination in the first argument, and
//! returns that same pointer. These symbols are only taken by address.
use crate::Ptr;

pub(crate) use crate::engine_math::{between as rotation_between, ranged as ranged_random_float};
pub(crate) use crate::awareness::lich_attack_memory;
pub(crate) use crate::awareness::lich_escort_engage;
pub(crate) use crate::awareness::lich_escort_poll;
pub(crate) use crate::awareness::lich_focus;
pub(crate) use crate::awareness::lich_guard_sight;
pub(crate) use crate::awareness::lich_guard_threshold;
pub(crate) use crate::awareness::lich_interest;
pub(crate) use crate::awareness::lich_recent_damage;
pub(crate) use crate::defense::lich_active_block;
pub(crate) use crate::defense::lich_active_dodge;
pub(crate) use crate::defense::lich_can_block;
pub(crate) use crate::defense::lich_flinch;
pub(crate) use crate::defense::lich_impact_orientation;
pub(crate) use crate::defense::lich_tilt;
pub(crate) use crate::ledge::lich_grip_clock;
pub(crate) use crate::ledge::lich_grip_weight;
pub(crate) use crate::ledge::lich_ledge_finish;
pub(crate) use crate::ledge::lich_ledge_inertia;
pub(crate) use crate::player::lich_player_attack;
pub(crate) use crate::player::lich_player_draw;
pub(crate) use crate::player::lich_player_drop;
pub(crate) use crate::player::lich_player_hold;
pub(crate) use crate::player::lich_player_item;
pub(crate) use crate::player::lich_player_item_action;
pub(crate) use crate::player::lich_player_ledge;
pub(crate) use crate::player::lich_player_pickup;
pub(crate) use crate::player::lich_player_velocity;
unsafe extern "C" {
    // chronicle/library.rs
    pub(crate) fn lich_film_browse(set: bool, value: bool) -> bool;
    pub(crate) fn lich_film_count(refresh: bool) -> i32;
    pub(crate) fn lich_film_label(out: Ptr, index: i32, field: i32) -> Ptr;
    pub(crate) fn lich_film_open(out: Ptr, index: i32, play: bool) -> Ptr;
}

#[repr(C)]
pub(crate) struct Reply {
    context: Ptr,
    write: *const (),
}
