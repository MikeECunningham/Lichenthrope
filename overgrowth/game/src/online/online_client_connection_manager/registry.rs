//! Ownership of the admission state machine for a connected peer.
//! Entries use the session's native hash layout so session destruction can
//! still release them. Only explicit admission creates a new entry. A stale
//! packet may arrive after RemoveConnection, including during migration.
use super::*;
use crate::online::online_connection_states as transitions;
use crate::{
    text,
    view::{
        hash::{Key, mutation::Ops},
        records,
    },
};

const VERSION_REQUESTED: usize = 40;
const NET_ID: usize = 0;
const ACTOR: usize = PAIR_SECOND + STATE_MACHINE_ACTOR;
const NODE_BYTES: usize = 8 + ACTOR + 208;

struct NewPeer {
    connection: u8,
    greeted: bool,
    state: Ptr,
    player: u32,
    name: Ptr,
}

unsafe extern "C" fn create(pair: Ptr, id: Ptr, seed: Ptr) {
    unsafe {
        let seed = seed.cast::<NewPeer>().read();
        pair.write(*id);
        let machine = pair.add(PAIR_SECOND);
        // Own the state immediately. A null actor means its first update
        // is still pending. It can now be deleted before the first update
        // by either the manager or the SDK's session destructor.
        machine.cast::<Ptr>().write(seed.state);
        machine.add(8).cast::<Ptr>().write(NULL);
        let actor = pair.add(ACTOR);
        actor.write_bytes(0, 208);
        actor.add(NET_ID).write(seed.connection);
        actor.add(VERSION_REQUESTED).write(u8::from(seed.greeted));
        actor
            .add(PENDING_CONNECTION_PLAYER_ID)
            .cast::<u32>()
            .write(seed.player);
        for offset in [
            PENDING_CONNECTION_OO_VERSION,
            PENDING_CONNECTION_MIGRATION_TOKEN,
            PENDING_CONNECTION_ACTIVE_MODS_STRING,
        ] {
            text::empty(actor.add(offset));
        }
        let name = actor.add(PENDING_CONNECTION_PLAYER_NAME);
        if seed.name.is_null() {
            text::empty(name)
        } else {
            text::copy(name, seed.name)
        }
    }
}

unsafe extern "C" fn release(pair: Ptr) {
    unsafe {
        let machine = pair.add(PAIR_SECOND);
        view::delete::pending_state(machine.cast::<Ptr>().read());
        let actor = pair.add(ACTOR);
        text::destroy(actor.add(PENDING_CONNECTION_ACTIVE_MODS_STRING));
        text::destroy(actor.add(PENDING_CONNECTION_MIGRATION_TOKEN));
        records::WORD.free(actor.add(PENDING_CONNECTION_LOCAL_SCREENS));
        records::TEXT.free(actor.add(PENDING_CONNECTION_LOCAL_NAMES));
        text::destroy(actor.add(PENDING_CONNECTION_PLAYER_NAME));
        text::destroy(actor.add(PENDING_CONNECTION_OO_VERSION));
    }
}

pub(crate) unsafe fn release_connections(states: Ptr) {
    unsafe { PEERS.release(states) }
}

const PEERS: Ops = Ops::owned(NODE_BYTES, PAIR_SECOND, create, release);

unsafe fn insert(states: Ptr, mut id: u8, mut seed: NewPeer) {
    let mut result = [0usize; 2];
    unsafe {
        PEERS.emplace(
            Key::Byte,
            result.as_mut_ptr().cast(),
            states,
            &raw mut id,
            (&raw mut seed).cast(),
        );
    }
}

pub(super) unsafe fn actor(states: Ptr, mut id: u8) -> Option<Ptr> {
    unsafe {
        Key::Byte
            .pair(states, &raw mut id)
            .map(|pair| pair.add(ACTOR))
    }
}

pub(super) unsafe fn add(states: Ptr, id: u8, connection: u8, greeted: bool) {
    unsafe {
        if actor(states, id).is_some() {
            return;
        }
        let mut unused = 0_u64;
        let phase = ffi::anonymous_namespace_lich_connect_initial(
            false,
            false,
            id,
            NULL,
            0,
            (&raw mut unused).cast(),
        );
        insert(
            states,
            id,
            NewPeer {
                connection,
                greeted,
                state: ffi::lich_pending(phase),
                player: 0,
                name: NULL,
            },
        );
    }
}

pub(super) unsafe fn remove(states: Ptr, mut id: u8) {
    unsafe {
        PEERS.erase(Key::Byte, states, &raw mut id);
    }
}

pub(super) unsafe fn update(states: Ptr) {
    // Admission can synchronously change the roster. Snapshot the byte IDs
    // in a fixed order, then reacquire each node just before its update.
    let mut present = [false; 256];
    unsafe {
        view::hash::entries(states, |pair| present[*pair as usize] = true);
        for (id, yes) in present.into_iter().enumerate() {
            if !yes {
                continue;
            }
            let mut id = id as u8;
            if let Some(pair) = Key::Byte.pair(states, &raw mut id) {
                let machine = pair.add(PAIR_SECOND);
                let state = machine.cast::<Ptr>().read();
                if !state.is_null() {
                    transitions::advance(machine, state, pair.add(ACTOR));
                }
            }
        }
    }
}

#[repr(C)]
struct PartyMember {
    local: u32,
    peer: u8,
    reserved: [u8; 3],
}

pub(super) unsafe fn rebuild(states: Ptr, park: bool) {
    unsafe {
        let game = ffi::online_instance();
        let session = *game.add(ONLINE_ONLINE_SESSION).cast::<Ptr>();
        let lock = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = lock.create(|dst| {
            ffi::init_lock_guard(dst, session.add(ONLINE_SESSION_CONNECTED_PEERS_LOCK))
        });
        PEERS.clear(states);
        let storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let raw = storage.create(|dst| {
            if park {
                ffi::init_vector(dst);
            } else {
                ffi::online_get_player_states(dst, game);
            }
        });
        let players = view::elements::<72>(raw);
        let mut roster = Vec::with_capacity(players.len() as usize);
        for i in 0..players.len() {
            let p = players.get(i);
            roster.push(PartyMember {
                local: *p.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>(),
                peer: *p.add(PLAYER_STATE_PEER_ID),
                reserved: [0; 3],
            });
        }
        let peers = view::elements::<152>(session.add(ONLINE_SESSION_CONNECTED_PEERS));
        for i in 0..peers.len() {
            let peer = peers.get(i);
            let id = *peer.add(PEER_PEER_ID);
            let mut primary = players.len();
            let phase = ffi::anonymous_namespace_lich_connect_initial(
                true,
                park,
                id,
                roster.as_mut_ptr().cast(),
                roster.len() as u64,
                (&raw mut primary).cast(),
            );
            let name = if primary < players.len() {
                players.get(primary).add(PLAYER_STATE_PLAYERNAME)
            } else {
                NULL
            };
            insert(
                states,
                id,
                NewPeer {
                    connection: *peer.add(PEER_CONN_ID),
                    greeted: false,
                    state: ffi::lich_pending(phase),
                    player: u32::from(id),
                    name,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[repr(C)]
    struct CountedState {
        methods: *const unsafe extern "C" fn(Ptr),
        deleted: *const Cell<usize>,
    }
    unsafe extern "C" fn unexpected(_: Ptr) {
        unreachable!("cannot enter or exit a pending connection");
    }
    unsafe extern "C" fn delete(p: Ptr) {
        unsafe {
            let state = Box::from_raw(p.cast::<CountedState>());
            let count = &*state.deleted;
            count.set(count.get() + 1);
        }
    }
    static METHODS: [unsafe extern "C" fn(Ptr); 5] =
        [unexpected, unexpected, unexpected, unexpected, delete];

    #[test]
    fn duplicate_or_disconnected_before_first_tick_releases_pending_state_once() {
        unsafe {
            let mut storage = [0usize; 7];
            let table = storage.as_mut_ptr().cast::<u8>();
            view::owners::chain(table);
            let retired = Cell::new(0);
            let spawn = |id| {
                insert(
                    table,
                    id,
                    NewPeer {
                        connection: id,
                        greeted: id % 2 == 1,
                        state: Box::into_raw(Box::new(CountedState {
                            methods: METHODS.as_ptr(),
                            deleted: &retired,
                        }))
                        .cast(),
                        player: u32::from(id),
                        name: NULL,
                    },
                )
            };
            for id in 0..=255 {
                spawn(id);
            }
            assert_eq!(view::hash::size(table), 256);
            assert_eq!(retired.get(), 0);
            for id in 0..=255 {
                let pending = actor(table, id).unwrap();
                assert_eq!(*pending.add(VERSION_REQUESTED), id % 2);
                spawn(id);
                assert_eq!(pending, actor(table, id).unwrap());
            }
            assert_eq!(retired.get(), 256);
            for id in (0..=255).step_by(2) {
                remove(table, id);
                remove(table, id);
                assert!(actor(table, id).is_none());
            }
            assert_eq!(retired.get(), 384);
            PEERS.release(table);
            assert_eq!(retired.get(), 512);
        }
    }
    #[test]
    fn late_packets_do_not_resurrect_a_connection() {
        unsafe {
            let mut storage = [0usize; 7];
            let table = storage.as_mut_ptr().cast::<u8>();
            view::owners::chain(table);
            insert(
                table,
                17,
                NewPeer {
                    connection: 1,
                    greeted: false,
                    state: NULL,
                    player: 0,
                    name: NULL,
                },
            );
            client_connection_manager_apply_package_2(table, 17, NULL);
            assert!(client_connection_manager_is_every_client_loaded(table));
            client_connection_manager_remove_connection(table, 17);
            // Invalidated peers must be rejected before dereferencing a payload.
            client_connection_manager_apply_package(table, 17, NULL);
            client_connection_manager_apply_package_2(table, 17, NULL);
            client_connection_manager_apply_package_3(table, 17, NULL);
            client_connection_manager_set_client_gotten_persistent_queue(table, 17);
            assert!(!client_connection_manager_has_connection(table, 17));
            assert_eq!(view::hash::size(table), 0);
            PEERS.release(table);
        }
    }
}
