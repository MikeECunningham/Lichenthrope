//! Read-only snapshots of the logical seats. The table owns names and can
//! rehash on admission or departure. Only the SDK copy needs those names.
use super::{online, player_state};
use crate::{Ptr, view};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Seat {
    pub id: u32,
    pub peer: u8,
    pub local: u32,
    pub team: i32,
    pub actor: i32,
    pub bot: bool,
    pub connected: bool,
}

impl Seat {
    // Peer 255 denotes the host. Bots, placeholders and seats in the middle
    // of reassignment can have the same physical peer + controller index.
    // Only the table key is unique, even before player_id is copied back.
    fn order(&self) -> (u8, u32, u32) {
        (self.peer.wrapping_add(1), self.local, self.id)
    }

    unsafe fn read(entry: Ptr) -> Self {
        unsafe {
            let row = entry.add(online::PAIR_SECOND_2);
            Self {
                id: entry.add(online::PAIR_FIRST_2).cast::<u32>().read(),
                peer: row.add(online::PLAYER_STATE_PEER_ID).read(),
                local: row
                    .add(online::PLAYER_STATE_LOCAL_INDEX)
                    .cast::<u32>()
                    .read(),
                team: row.add(online::PLAYER_STATE_TEAM).cast::<i32>().read(),
                actor: row.add(online::PLAYER_STATE_OBJECT_ID).cast::<i32>().read(),
                bot: row.add(online::PLAYER_STATE_IS_BOT).cast::<bool>().read(),
                connected: row
                    .add(online::PLAYER_STATE_CONNECTED)
                    .cast::<bool>()
                    .read(),
            }
        }
    }
}

// Read under the simulation thread's session ownership. No calls out to
// script or user code while borrowing the table's entries.
pub(super) unsafe fn collect<T>(session: Ptr, mut project: impl FnMut(Seat, Ptr) -> T) -> Vec<T> {
    if session.is_null() {
        return Vec::new();
    }
    unsafe {
        let table = session.add(online::ONLINE_SESSION_PLAYER_STATES);
        let mut records = Vec::with_capacity(view::hash::size(table) as usize);
        view::hash::entries(table, |entry| {
            records.push(project(Seat::read(entry), entry.add(online::PAIR_SECOND_2)));
        });
        records
    }
}

fn ordered<T>(mut rows: Vec<T>, key: impl Fn(&T) -> (u8, u32, u32)) -> Vec<T> {
    rows.sort_unstable_by_key(key);
    rows
}

pub(super) unsafe fn project<T>(session: Ptr, mut f: impl FnMut(Seat, Ptr) -> T) -> Vec<T> {
    let entries = unsafe { collect(session, |seat, row| (seat.order(), f(seat, row))) };
    ordered(entries, |(key, _)| *key)
        .into_iter()
        .map(|(_, value)| value)
        .collect()
}

pub(super) unsafe fn seats(session: Ptr) -> Vec<Seat> {
    let rows = unsafe { collect(session, |seat, _| seat) };
    ordered(rows, Seat::order)
}

pub(super) unsafe fn copy_into(output: Ptr, owner: Ptr, include_watchers: bool) {
    unsafe {
        view::owners::vector(output);
        if !online::online_is_active(owner) {
            return;
        }
        let session = owner
            .add(online::ONLINE_ONLINE_SESSION)
            .cast::<Ptr>()
            .read();
        let rows = collect(session, |seat, row| (seat.order(), row));
        let rows = ordered(rows, |&(key, _)| key);
        player_state::reserve(output, rows.len() as u64);
        for ((_, _, id), source) in rows {
            if !include_watchers && super::lobby::party::watching(id) {
                continue;
            }
            player_state::push(output, source);
            let last = view::elements::<72>(output).back();
            last.add(online::PLAYER_STATE_PLAYER_ID)
                .cast::<u32>()
                .write(id);
        }
    }
}

#[cfg(test)]
pub(super) fn permutations<T>(rows: &mut [T], mut check: impl FnMut(&[T])) {
    fn visit<T>(rows: &mut [T], index: usize, check: &mut impl FnMut(&[T])) {
        if index == rows.len() {
            check(rows);
        } else {
            for position in index..rows.len() {
                rows.swap(index, position);
                visit(rows, index + 1, check);
                rows.swap(index, position);
            }
        }
    }
    visit(rows, 0, &mut check);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seat_id_breaks_peer_and_screen_ties() {
        let rows = vec![(1u8, 0, 8), (0, 0, 4), (0, 0, 2), (1, 0, 6)];
        assert_eq!(
            ordered(rows, |&r| r),
            [(0, 0, 2), (0, 0, 4), (1, 0, 6), (1, 0, 8)]
        );
    }

    #[test]
    fn every_roster_permutation_produces_the_same_logical_order() {
        let mut rows = [
            (4, 255, 0),
            (2, 0, 0),
            (6, 0, 0),
            (9, 255, 0),
            (1, 255, 1),
            (3, 254, 0),
        ]
        .map(|(id, peer, local)| Seat {
            id,
            peer,
            local,
            actor: id as i32,
            team: 1,
            bot: id == 9,
            connected: id != 6,
        });
        let mut cases = 0;
        permutations(&mut rows, |input| {
            let sorted = ordered(input.to_owned(), Seat::order);
            assert_eq!(
                sorted.iter().map(|r| r.id).collect::<Vec<_>>(),
                [4, 9, 1, 2, 6, 3]
            );
            cases += 1;
        });
        assert_eq!(cases, 720);
    }
}
