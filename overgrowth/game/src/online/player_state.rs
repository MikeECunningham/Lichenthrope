//! PlayerState storage shared with lobby, session maps and network events.
//! Only the name owns memory. Never bit-copy a GNU inline string.
//! Derived from Online/online_datastructures.h. Apache-2.0.
use crate::{Ptr, text, view::vector::Ops};

const NAME: usize = 24;
const ACTOR: usize = 56;
const SIZE: usize = 72;

pub(crate) unsafe extern "C" fn init(player: Ptr) {
    unsafe {
        player.write_bytes(0, SIZE);
        player.add(4).write(255); // Host peer, independent of the logical seat
        player.add(12).cast::<i32>().write(1); // Team
        player.add(16).cast::<i32>().write(1); // Screen (one-based)
        player.add(20).write(1); // Connected
        text::from_bytes(player.add(NAME), c"UNKNOWN".as_ptr().cast_mut().cast(), 7);
        player.add(ACTOR).cast::<i32>().write(1);
        player.add(64).cast::<i32>().write(-1); // Controller
        player.add(68).cast::<i32>().write(-1); // Camera
    }
}

unsafe fn fields(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from(src, NAME);
        dst.add(ACTOR).copy_from(src.add(ACTOR), SIZE - ACTOR);
    }
}

pub(crate) unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        fields(dst, src);
        text::copy(dst.add(NAME), src.add(NAME));
    }
}

pub(crate) unsafe extern "C" fn take(dst: Ptr, src: Ptr) {
    unsafe {
        fields(dst, src);
        text::move_to(dst.add(NAME), src.add(NAME));
    }
}

pub(crate) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        fields(dst, src);
        text::assign(dst.add(NAME), src.add(NAME));
    }
    dst
}

pub(crate) unsafe extern "C" fn replace(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        fields(dst, src);
        text::replace(dst.add(NAME), src.add(NAME));
    }
    dst
}

pub(crate) unsafe extern "C" fn destroy(player: Ptr) {
    unsafe { text::destroy(player.add(NAME)) }
}

const PLAYERS: Ops = Ops::owned(SIZE, init, destroy, copy, take);
pub(super) unsafe fn reserve(rows: Ptr, count: u64) {
    unsafe { PLAYERS.reserve(rows, count) }
}
pub(crate) unsafe extern "C" fn free(rows: Ptr) {
    unsafe { PLAYERS.free(rows) }
}
pub(crate) unsafe extern "C" fn push(rows: Ptr, player: Ptr) {
    unsafe { PLAYERS.push(rows, player) }
}
pub(crate) unsafe extern "C" fn emplace(rows: Ptr) {
    unsafe { PLAYERS.emplace(rows) }
}
