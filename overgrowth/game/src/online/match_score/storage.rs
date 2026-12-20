// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Match and round owners. Queued defeats and scores survive an objective
//! reset. A full match reset releases every container, including the feed.
use super::*;
use crate::{
    OnceValue, text,
    view::{owners, tree::mutation::Ops, vector::Ops as Items},
};

const OBJECTIVES: usize = 720;
const MATCH: usize = 1384;
static STATE: OnceValue<MATCH> = OnceValue::new(Some(release));

// Integers, seat IDs and the four-byte keys of every scoreboard map are
// byte-compatible. Signed and unsigned *lookup* still use different orders.
unsafe extern "C" fn scalar(dst: Ptr, key: Ptr, value: Ptr) {
    unsafe {
        dst.cast::<u32>().write(key.cast::<u32>().read());
        dst.add(4).cast::<u32>().write(if value.is_null() {
            0
        } else {
            value.cast::<u32>().read()
        });
    }
}
unsafe extern "C" fn member(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe { dst.cast::<u32>().write(key.cast::<u32>().read()) }
}
unsafe extern "C" fn stats(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        member(dst, key, NULL);
        dst.add(4).write_bytes(0, 20);
    }
}
unsafe extern "C" fn life(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        member(dst, key, NULL);
        let data = dst.add(4);
        data.write_bytes(0, 32);
        data.add(LIFE_AVATAR).cast::<i32>().write(-1);
        data.add(LIFE_PLACED_AT).cast::<f32>().write(-100.);
    }
}
unsafe extern "C" fn seats(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        member(dst, key, NULL);
        owners::vector(dst.add(8));
    }
}
unsafe extern "C" fn drop_seats(p: Ptr) {
    unsafe { owners::free(p.add(8)) }
}

pub(crate) const SEATS: Ops = Ops::owned(64, 8, seats, drop_seats);
pub(crate) const COUNTS: Ops = Ops::trivial(40, 4, scalar);
pub(crate) const STATS: Ops = Ops::trivial(56, 4, stats);
pub(crate) const LIVES: Ops = Ops::trivial(72, 4, life);
const MEMBERS: Ops = Ops::trivial(40, 0, member);

unsafe extern "C" fn empty(dst: Ptr) {
    unsafe {
        dst.cast::<f32>().write(0.);
        text::empty(dst.add(8));
    }
}
unsafe extern "C" fn drop_line(dst: Ptr) {
    unsafe { text::destroy(dst.add(8)) }
}
unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        dst.cast::<f32>().write(src.cast::<f32>().read());
        text::copy(dst.add(8), src.add(8));
    }
}
unsafe extern "C" fn take(dst: Ptr, src: Ptr) {
    unsafe {
        dst.cast::<f32>().write(src.cast::<f32>().read());
        text::move_to(dst.add(8), src.add(8));
    }
}
pub(crate) const FEED: Items = Items::owned(40, empty, drop_line, copy, take);

const POINTS: [usize; 7] = [
    OBJECTIVES_VIP,
    OBJECTIVES_CONVERSIONS,
    OBJECTIVES_VIP_WAIT,
    OBJECTIVES_POINTS,
    OBJECTIVES_STREAKS,
    OBJECTIVES_PENALTIES,
    OBJECTIVES_CONTROL,
];
const ROLES: [usize; 5] = [
    OBJECTIVES_ALPHAS,
    OBJECTIVES_LAST_BONUS,
    OBJECTIVES_CARRIERS,
    OBJECTIVES_RESPAWN_NOW,
    OBJECTIVES_VIP_AT_GOAL,
];
const RESULTS: [usize; 5] = [
    STATE_ROUND_POINTS,
    STATE_ROUND_WINS,
    STATE_TEAM_CAPTURES,
    STATE_ROUND_DEATHS,
    STATE_PING,
];

unsafe fn init_objectives(data: Ptr) {
    unsafe {
        // The empty vectors use null begin/end/capacity. Ordered containers
        // have self-references so they must be created in their final slot.
        data.write_bytes(0, OBJECTIVES);
        for field in [OBJECTIVES_STARTED, OBJECTIVES_OVERTIME] {
            data.add(field).cast::<f32>().write(-1.);
        }
        for field in [
            OBJECTIVES_JUG,
            OBJECTIVES_JUG_PENDING,
            OBJECTIVES_FIRST_INFECTED,
            OBJECTIVES_DEFENDER,
        ] {
            data.add(field).cast::<i32>().write(-1);
        }
        for field in POINTS.into_iter().chain(ROLES) {
            owners::tree(data.add(field));
        }
        ffi::init_value_9(data.add(OBJECTIVES_MARKERS), ARRAY_VALUE);
    }
}
unsafe fn free_objectives(data: Ptr) {
    unsafe {
        ffi::drop_value(data.add(OBJECTIVES_MARKERS));
        owners::free(data.add(OBJECTIVES_BETRAYALS));
        for field in ROLES.into_iter().rev() {
            MEMBERS.free(data.add(field));
        }
        for field in POINTS.into_iter().rev() {
            COUNTS.free(data.add(field));
        }
        owners::free(data.add(OBJECTIVES_BLADES));
        owners::free(data.add(OBJECTIVES_ZONES));
    }
}
pub(super) unsafe fn reset_objectives(data: Ptr) {
    unsafe {
        free_objectives(data);
        init_objectives(data);
    }
}

unsafe fn initialize(data: Ptr) {
    unsafe {
        data.write_bytes(0, MATCH);
        init_objectives(data.add(STATE_GAME));
        data.add(STATE_ROUND).cast::<i32>().write(1);
        data.add(STATE_ROUND_WINNER).cast::<i32>().write(-1);
        for field in RESULTS
            .into_iter()
            .chain([STATE_SCORES, STATE_LIVES, STATE_DEFEATED])
        {
            owners::tree(data.add(field));
        }
        text::empty(data.add(STATE_WINNER));
        text::empty(data.add(STATE_OBJECTIVE));
        FEED.deque_init(data.add(STATE_FEED));
    }
}

unsafe extern "C" fn release(data: Ptr) {
    unsafe {
        FEED.deque_release(data.add(STATE_FEED));
        text::destroy(data.add(STATE_OBJECTIVE));
        text::destroy(data.add(STATE_WINNER));
        MEMBERS.free(data.add(STATE_DEFEATED));
        LIVES.free(data.add(STATE_LIVES));
        for field in [
            STATE_PENDING_DEATHS,
            STATE_MARKERS,
            STATE_BASES,
            STATE_NEXT_ALPHA,
        ] {
            owners::free(data.add(field));
        }
        for field in RESULTS.into_iter().rev() {
            COUNTS.free(data.add(field));
        }
        STATS.free(data.add(STATE_SCORES));
        free_objectives(data.add(STATE_GAME));
    }
}
pub(crate) unsafe fn state() -> Ptr {
    unsafe { STATE.get(|p| initialize(p)) }
}
pub(super) unsafe fn reset() {
    unsafe {
        let data = state();
        release(data);
        initialize(data);
    }
}
