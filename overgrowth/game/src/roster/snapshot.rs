// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Translate SDK lobby storage into the same seat and slot types used by
//! admission, save/restore and authority decisions. Both vectors belong to
//! the caller. Names borrow live session text until that operation finishes.
use super::{Authority, INVALID, Seat, SlotView, Span, Text};
use crate::{
    NULL, Ptr,
    online::lobby::*,
    text,
    view::{
        hash,
        tree::{self, lookup::Key, mutation::Ops},
        vector,
    },
};

const _: () = {
    assert!(size_of::<Seat>() == 40 && size_of::<SlotView>() == 64);
    assert!(size_of::<Authority>() == 1028 && size_of::<Span::<u32>>() == 16);
};

unsafe extern "C" fn insert_peer(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        dst.write(key.read());
        dst.add(PAIR_SECOND).cast::<u32>().write(0)
    }
}
pub(crate) const LEADERS: Ops = Ops::trivial(40, 4, insert_peer);
unsafe fn read_roles(state: Ptr) -> Authority {
    unsafe {
        let mut roles = Authority::new(state.add(STATE_HOST).cast::<u32>().read());
        tree::visit(state.add(STATE_LEADERS), |p| {
            roles.leaders[p.read() as usize] = p.add(PAIR_SECOND).cast::<u32>().read();
        });
        roles
    }
}
unsafe fn write_roles(roles: &Authority, state: Ptr) {
    unsafe {
        state.add(STATE_HOST).cast::<u32>().write(roles.host);
        let tree = state.add(STATE_LEADERS);
        LEADERS.clear(tree);
        for (index, &leader) in roles.leaders.iter().enumerate() {
            if leader != INVALID {
                let mut peer = index as u8;
                LEADERS
                    .access(Key::Byte, tree, &raw mut peer)
                    .cast::<u32>()
                    .write(leader);
            }
        }
    }
}
pub(crate) unsafe fn read(dst: Ptr, state: Ptr) {
    unsafe { dst.cast::<Authority>().write(read_roles(state)) }
}
pub(crate) unsafe fn apply(src: Ptr, dst: Ptr) {
    unsafe { write_roles(&*src.cast::<Authority>(), dst) }
}
pub(crate) unsafe extern "C" fn drop_state(state: Ptr) {
    unsafe { LEADERS.free(state.add(STATE_LEADERS)) }
}
pub(crate) unsafe fn move_state(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            dst.add(STATE_HOST)
                .cast::<u32>()
                .write(src.add(STATE_HOST).cast::<u32>().read());
            LEADERS.move_assign(dst.add(STATE_LEADERS), src.add(STATE_LEADERS));
        }
    }
    dst
}
unsafe extern "C" fn copy_pair(dst: Ptr, pair: Ptr, _: Ptr) {
    unsafe {
        dst.write(pair.read());
        dst.add(PAIR_SECOND)
            .cast::<u32>()
            .write(pair.add(PAIR_SECOND).cast::<u32>().read());
    }
}
pub(crate) unsafe fn copy_state(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            dst.add(STATE_HOST)
                .cast::<u32>()
                .write(src.add(STATE_HOST).cast::<u32>().read());
            Ops::trivial(40, 4, copy_pair)
                .copy_assign(dst.add(STATE_LEADERS), src.add(STATE_LEADERS));
        }
    }
    dst
}

unsafe fn leads(state: Ptr, peer: Ptr, id: u32) -> bool {
    unsafe {
        !state.is_null()
            && Key::Byte
                .pair(state.add(STATE_LEADERS), peer)
                .is_some_and(|p| p.add(PAIR_SECOND).cast::<u32>().read() == id)
    }
}
pub(crate) unsafe fn is_leader(session: Ptr, state: Ptr, mut id: u32) -> bool {
    unsafe {
        if session.is_null() {
            return false;
        }
        hash::Key::Unsigned
            .pair(
                session.add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut id).cast(),
            )
            .is_some_and(|entry| {
                let player = entry.add(PAIR_SECOND_3);
                !player.add(PLAYER_STATE_IS_BOT).cast::<bool>().read()
                    && leads(state, player.add(PLAYER_STATE_PEER_ID), id)
            })
    }
}

unsafe fn slot<'a>(entry: Ptr) -> SlotView<'a> {
    unsafe {
        let s = entry.add(PAIR_SECOND_2);
        SlotView {
            id: entry.add(PAIR_FIRST_2).cast::<u32>().read(),
            order: s.add(LOBBY_SLOT_ORDER).cast::<u32>().read(),
            team: s.add(LOBBY_SLOT_TEAM).cast::<i32>().read(),
            next_team: s.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>().read(),
            difficulty: s.add(LOBBY_SLOT_BOT_DIFFICULTY).cast::<i32>().read(),
            style: s.add(LOBBY_SLOT_BOT_AI).cast::<i32>().read(),
            reserved: s.add(LOBBY_SLOT_TEAM_RESERVED).cast::<bool>().read(),
            bot: s.add(LOBBY_SLOT_IS_BOT).cast::<bool>().read(),
            uid: text::bytes(s.add(LOBBY_SLOT_UID)).into(),
            name: text::bytes(s.add(LOBBY_SLOT_NAME)).into(),
        }
    }
}
unsafe fn seat<'a>(entry: Ptr, authority: Ptr) -> Seat<'a> {
    unsafe {
        let p = entry.add(PAIR_SECOND_3);
        let id = entry.add(PAIR_FIRST_3).cast::<u32>().read();
        Seat {
            id,
            local: p.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>().read(),
            team: p.add(PLAYER_STATE_TEAM).cast::<i32>().read(),
            object: p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>().read(),
            screen: p.add(PLAYER_STATE_SCREEN).cast::<i32>().read(),
            peer: p.add(PLAYER_STATE_PEER_ID).read(),
            bot: p.add(PLAYER_STATE_IS_BOT).cast::<bool>().read(),
            connected: p.add(PLAYER_STATE_CONNECTED).cast::<bool>().read(),
            leader: leads(authority, p.add(PLAYER_STATE_PEER_ID), id),
            name: text::bytes(p.add(PLAYER_STATE_PLAYERNAME)).into(),
        }
    }
}
pub(crate) unsafe fn capture(dst: Ptr, session: Ptr, definitions: Ptr, roles: Ptr) {
    unsafe {
        let mut slots = Vec::new();
        if !definitions.is_null() {
            slots.reserve(tree::size(definitions) as usize);
            tree::visit(definitions, |item| slots.push(slot(item)));
        }
        // Deliberately use session iteration order. The authority and
        // admission rules decide their own tie-breaks on the Rust side.
        let mut players = Vec::new();
        if !session.is_null() {
            let table = session.add(ONLINE_SESSION_PLAYER_STATES);
            players.reserve(hash::size(table) as usize);
            hash::entries(table, |entry| players.push(seat(entry, roles)));
        }
        vector::collect_copy::<64, _>(dst.add(ROSTER_SNAPSHOT_SLOTS), &slots);
        vector::collect_copy::<40, _>(dst.add(ROSTER_SNAPSHOT_PLAYERS), &players);
    }
}
pub(crate) unsafe fn slots_and_players(dst: Ptr, session: Ptr, definitions: Ptr) {
    unsafe { capture(dst, session, definitions, NULL) }
}
pub(crate) unsafe fn players(dst: Ptr, session: Ptr) {
    unsafe { capture(dst, session, NULL, NULL) }
}

// Borrow exactly [begin,end). Empty SDK vectors can have two null pointers.
// These are contiguous views with no destructor and never outlive their owner.
unsafe fn span<T>(dst: Ptr, vector: Ptr) {
    unsafe {
        let ptr = vector.cast::<*const T>().read();
        let end = vector.cast::<*const T>().add(1).read();
        let len = if ptr == end {
            0
        } else {
            end.offset_from_unsigned(ptr)
        };
        dst.cast::<Span<T>>().write(Span {
            ptr,
            len,
            borrow: std::marker::PhantomData,
        });
    }
}
pub(crate) unsafe fn slots(dst: Ptr, v: Ptr) {
    unsafe { span::<SlotView>(dst, v) }
}
pub(crate) unsafe fn seats(dst: Ptr, v: Ptr) {
    unsafe { span::<Seat>(dst, v) }
}
pub(crate) unsafe fn names(dst: Ptr, v: Ptr) {
    unsafe { span::<Text>(dst, v) }
}
pub(crate) unsafe fn screens(dst: Ptr, v: Ptr) {
    unsafe { span::<i32>(dst, v) }
}
pub(crate) unsafe fn admit_peer(owner: Ptr, peer: u8, names: Ptr) -> bool {
    let mut no_screens = [NULL; 3];
    unsafe { online_establish_peer_players(owner, peer, names, no_screens.as_mut_ptr().cast()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::owners;
    #[test]
    fn all_peer_numbers_survive_save_copy_promotion_and_move() {
        // A 56-byte state has a tree header containing pointers to itself.
        // Initialize its storage after it reaches its final address.
        let mut buffers = [[0u64; 7]; 3];
        unsafe {
            let [a, b, c] = buffers.each_mut().map(|mem| mem.as_mut_ptr().cast::<u8>());
            for p in [a, b, c] {
                owners::tree(p.add(STATE_LEADERS));
            }
            let mut old = Authority::new(258);
            for (peer, id) in old.leaders.iter_mut().enumerate() {
                *id = peer as u32 + 3;
            }
            write_roles(&old, a);
            write_roles(&old, c);
            for step in [2, 4, 8, 3, 1, 256] {
                let mut promoted = Authority::new(400);
                for index in (0..256).step_by(step) {
                    promoted.leaders[index] = 400 + index as u32;
                }
                write_roles(&promoted, b);
                copy_state(a, b);
                move_state(c, b);
                for tree in [a, c] {
                    let state = read_roles(tree);
                    assert_eq!(state.host, 400);
                    assert_eq!(state.leaders, promoted.leaders);
                    assert!(leads(tree, &mut 0, 400));
                    assert_eq!(leads(tree, &mut 255, 655), 255 % step == 0);
                }
                assert_eq!(read_roles(b).leaders, [INVALID; 256]);
            }
            for state in [a, b, c] {
                drop_state(state);
            }
        }
    }
    #[test]
    fn no_roster_requires_neither_session_nor_slots() {
        let mut memory = [0u64; 6];
        let mut spans = [0u64; 4];
        unsafe {
            let owner = memory.as_mut_ptr().cast::<u8>();
            let dst = spans.as_mut_ptr().cast::<u8>();
            capture(owner, NULL, NULL, NULL);
            slots(dst, owner);
            seats(dst.add(16), owner.add(24));
            let view = dst.cast::<super::super::Roster>().read();
            assert!(view.slots.slice().is_empty() && view.players.slice().is_empty());
            owners::free(owner);
            owners::free(owner.add(24));
        }
    }
}
