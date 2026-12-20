//! Online/online_connection_states from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: online_connection_states.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/online_connection_states.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, view, zero_bytes};

const FIELD_DATA: usize = 0;
const FIELD_SIZE: usize = 8;
const PENDING_CONNECTION_NET_CONNECTION_ID: usize = 0;
const ONLINE_ONLINE_SESSION: usize = 2736;
const ONLINE_SESSION_BINDING_ID_MAP: usize = 896;
const ONLINE_LEVEL_NAME: usize = 2624;
const ONLINE_CAMPAIGN_ID: usize = 2696;
const PEER_PEER_ID: usize = 0;
const PENDING_CONNECTION_PLAYER_ID: usize = 200;
const PENDING_CONNECTION_PLAYER_NAME: usize = 48;
const PENDING_CONNECTION_MIGRATION_TOKEN: usize = 128;
const PENDING_CONNECTION_MIGRATION_ORIGIN_PEER: usize = 160;
const PENDING_CONNECTION_LOCAL_NAMES: usize = 80;
const PENDING_CONNECTION_LOCAL_SCREENS: usize = 104;
const ONLINE_SESSION_PLAYER_STATES: usize = 448;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 8;
const BASE_STATE_ACTOR: usize = 8;
const PENDING_ADAPTER_PHASE: usize = 16;
const PENDING_CONNECTION_RECEIVED_VERSION: usize = 41;
const PENDING_CONNECTION_RECEIVED_CLIENT_PARAMS: usize = 42;
const INPUTS_NAME: usize = 0;
const INPUTS_REMOTE_VERSION: usize = 16;
const PENDING_CONNECTION_OO_VERSION: usize = 8;
const INPUTS_HOST_VERSION: usize = 32;
const INPUTS_REMOTE_MODS: usize = 48;
const PENDING_CONNECTION_ACTIVE_MODS_STRING: usize = 168;
const INPUTS_HOST_MODS: usize = 64;
const INPUTS_REMOTE_BUILD: usize = 80;
const PENDING_CONNECTION_BUILD_ID: usize = 4;
const INPUTS_HOST_BUILD: usize = 84;
const INPUTS_VERSION_REQUESTED: usize = 88;
const PENDING_CONNECTION_VERSION_REQUESTED: usize = 40;
const INPUTS_RECEIVED_VERSION: usize = 89;
const INPUTS_RECEIVED_PARAMS: usize = 90;
const INPUTS_FINISHED_LOADING: usize = 91;
const PENDING_CONNECTION_FINISHED_LOADING: usize = 204;
const INPUTS_WAITING: usize = 92;
const INPUTS_LEVEL_PRESENT: usize = 93;
const INPUTS_FORCE_START: usize = 94;
const INPUTS_MIGRATION_BUSY: usize = 95;
const INPUTS_MIGRATION_JOIN: usize = 96;
const INPUTS_LATE: usize = 97;
const INPUTS_CLIENT_OLDER: usize = 98;
const INPUTS_VALID_NAME: usize = 99;
const VERSION_QUERY: u32 = 0u32;
const SESSION_PARAMETERS: u32 = 1u32;
const LEVEL_FILE: u32 = 2u32;
const LEVEL_METADATA: u32 = 3u32;
const GET_PEER: u32 = 4u32;
const ASSIGN_ID: u32 = 5u32;
const RENAME: u32 = 6u32;
const RESTORE_PEER: u32 = 7u32;
const ADD_PARTY: u32 = 8u32;
const LOG: u32 = 9u32;
const LOCAL_CHAT: u32 = 10u32;
const PUBLIC_CHAT: u32 = 11u32;
const CLIENT_OUTDATED: u32 = 12u32;
const HOST_OUTDATED: u32 = 13u32;
const MODS_MISMATCH: u32 = 14u32;
const DISCONNECT: u32 = 15u32;
const LATE_DISABLED: u32 = 16u32;
const LOBBY_FULL: u32 = 17u32;
const ASSIGN_AVATARS: u32 = 18u32;
const COMPLETE_LOAD: u32 = 19u32;
const BROADCAST: u32 = 20u32;
const PLAYER_LIST: u32 = 21u32;
const CURRENT_STATE: u32 = 22u32;
const INFO: u32 = 4u32;
const CLIENT_OUTDATED_2: i32 = 2007i32;
const SERVER_OUTDATED: i32 = 2008i32;
const MOD_MISMATCH: i32 = 2009i32;
const DISCONNECTED: i32 = 1001i32;
const LATE_JOIN_DISABLED: i32 = 2010i32;
const LOBBY_FULL_2: i32 = 2001i32;
const CHECK_VERSION: u32 = 0u32;
const HANDSHAKE: u32 = 1u32;
const WAITING: u32 = 4u32;

// (anonymous namespace)::Field::Field
pub(crate) unsafe extern "C" fn initialize_field_field(this: Ptr, value: Ptr) {
    unsafe {
        *this.add(FIELD_DATA).cast::<Ptr>() = view::characters(value).first;
        *this.add(FIELD_SIZE).cast::<u64>() = view::characters(value).len();
    }
}

// (anonymous namespace)::Field::str
unsafe fn field_str(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        (if *this.add(FIELD_SIZE).cast::<u64>() != 0u64 {
            ffi::init_basic_string(
                output,
                *this.add(FIELD_DATA).cast::<Ptr>(),
                *this.add(FIELD_SIZE).cast::<u64>(),
            )
        } else {
            ffi::init_basic_string_2(output)
        });
        output
    }
}

// (anonymous namespace)::Perform
pub(crate) unsafe extern "C" fn anonymous_namespace_perform(
    p: Ptr,
    action: i32,
    mut text: crate::host_callbacks::Span,
) -> i32 {
    let text: Ptr = std::ptr::from_mut(&mut text).cast();
    unsafe {
        let game: Ptr = ffi::online_instance();
        let conn: u8 = *p.add(PENDING_CONNECTION_NET_CONNECTION_ID).cast::<u8>();
        'choice_1: {
            match action {
                key if key == (VERSION_QUERY as i32) => {
                    ffi::online_send_to(game, conn);
                }
                key if key == (SESSION_PARAMETERS as i32) => {
                    let tmp = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                    ffi::online_send_to_2(
                        game,
                        conn,
                        tmp.create(|dst| {
                            ffi::init_map(
                                dst,
                                (*game.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_BINDING_ID_MAP),
                            );
                        }),
                    );
                }
                key if key == (LEVEL_FILE as i32) => {
                    ffi::online_send_level_file(game, conn, game.add(ONLINE_LEVEL_NAME));
                }
                key if key == (LEVEL_METADATA as i32) => {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_send_to_3(
                        game,
                        conn,
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_3(dst, game.add(ONLINE_LEVEL_NAME));
                        }),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string_3(dst, game.add(ONLINE_CAMPAIGN_ID));
                        }),
                    );
                }
                key if key == (GET_PEER as i32) => {
                    {
                        let peer: Ptr = ffi::online_get_peer_from_connection(game, conn);
                        if peer.is_null() {
                            return 0i32;
                        }
                        *p.add(PENDING_CONNECTION_PLAYER_ID).cast::<u32>() =
                            *peer.add(PEER_PEER_ID).cast::<u8>() as u32;
                        break 'choice_1;
                    }
                    ffi::online_send_to_4(
                        game,
                        conn,
                        *p.add(PENDING_CONNECTION_PLAYER_ID).cast::<u32>(),
                    );
                }
                key if key == (ASSIGN_ID as i32) => {
                    ffi::online_send_to_4(
                        game,
                        conn,
                        *p.add(PENDING_CONNECTION_PLAYER_ID).cast::<u32>(),
                    );
                }
                key if key == (RENAME as i32) => {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        p.add(PENDING_CONNECTION_PLAYER_NAME),
                        tmp_4.create(|dst| {
                            field_str(dst, text);
                        }),
                    );
                }
                key if key == (RESTORE_PEER as i32) => {
                    return ffi::online_admit_migrating_peer(
                        game,
                        *p.add(PENDING_CONNECTION_PLAYER_ID).cast::<u32>() as u8,
                        p.add(PENDING_CONNECTION_MIGRATION_TOKEN),
                        *p.add(PENDING_CONNECTION_MIGRATION_ORIGIN_PEER).cast::<u8>(),
                    ) as i32;
                }
                key if key == (ADD_PARTY as i32) => {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new({
                        unsafe extern "C" fn destroy_values(base: Ptr) {
                            for i in (0..1).rev() {
                                unsafe { ffi::drop_basic_string(base.add(i * 32)) }
                            }
                        }
                        Some(destroy_values)
                    }));
                    let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                    let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                    let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                    return ffi::online_establish_peer_players(
                        game,
                        *p.add(PENDING_CONNECTION_PLAYER_ID).cast::<u32>() as u8,
                        if view::elements::<32>(p.add(PENDING_CONNECTION_LOCAL_NAMES)).is_empty() {
                            tmp_7.create(|dst| {
                                ffi::init_vector(
                                    dst,
                                    tmp_6.create(|dst| {
                                        {
                                            let items = tmp_5.create(|dst| {
                                                {
                                                    zero_bytes(dst, 32);
                                                    ffi::init_basic_string_3(
                                                        dst.add(0),
                                                        p.add(PENDING_CONNECTION_PLAYER_NAME),
                                                    );
                                                };
                                            });
                                            *dst.cast::<Ptr>() = items;
                                            *dst.add(8).cast::<usize>() = 1;
                                        };
                                    }),
                                );
                            })
                        } else {
                            tmp_8.create(|dst| {
                                ffi::init_vector_2(dst, p.add(PENDING_CONNECTION_LOCAL_NAMES));
                            })
                        },
                        p.add(PENDING_CONNECTION_LOCAL_SCREENS),
                    ) as i32;
                }
                key if key == (LOG as i32) => {
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    crate::logging::Line::new(INFO, b"__", b"online_connection_states.cpp", 72)
                        .text(tmp_10.create(|dst| {
                            field_str(dst, text);
                        }))
                        .newline();
                }
                key if key == (LOCAL_CHAT as i32) => {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_add_local_chat_message(
                        game,
                        tmp_11.create(|dst| {
                            field_str(dst, text);
                        }),
                    );
                }
                key if key == (PUBLIC_CHAT as i32) => {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_send_raw_chat_message(
                        game,
                        tmp_12.create(|dst| {
                            field_str(dst, text);
                        }),
                    );
                }
                key if key == (CLIENT_OUTDATED as i32) => {
                    ffi::online_close_connection(game, conn, CLIENT_OUTDATED_2);
                }
                key if key == (HOST_OUTDATED as i32) => {
                    ffi::online_close_connection(game, conn, SERVER_OUTDATED);
                }
                key if key == (MODS_MISMATCH as i32) => {
                    ffi::online_close_connection(game, conn, MOD_MISMATCH);
                }
                key if key == (DISCONNECT as i32) => {
                    ffi::online_close_connection(game, conn, DISCONNECTED);
                }
                key if key == (LATE_DISABLED as i32) => {
                    ffi::online_close_connection(game, conn, LATE_JOIN_DISABLED);
                }
                key if key == (LOBBY_FULL as i32) => {
                    ffi::online_close_connection(game, conn, LOBBY_FULL_2);
                }
                key if key == (ASSIGN_AVATARS as i32) => {
                    ffi::online_assign_peer_avatars(
                        game,
                        *p.add(PENDING_CONNECTION_PLAYER_ID).cast::<u32>() as u8,
                    );
                }
                key if key == (COMPLETE_LOAD as i32) => {
                    ffi::online_send(game);
                }
                key if key == (BROADCAST as i32) => {
                    ffi::online_broadcast_lobby(game);
                }
                key if key == (PLAYER_LIST as i32) => {
                    let range2: Ptr = (*game.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES);
                    let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin2 = begin2_storage.create(|dst| {
                        ffi::unordered_map_begin(dst, range2);
                    });
                    let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end2 = end2_storage.create(|dst| {
                        ffi::unordered_map_end(dst, range2);
                    });
                    while ffi::std_detail_different(begin2, end2) {
                        {
                            let item: Ptr = ffi::node_iterator_star(begin2);
                            {
                                ffi::online_send_to_5(
                                    game,
                                    conn,
                                    *item.add(PAIR_FIRST).cast::<u32>(),
                                    item.add(PAIR_SECOND),
                                );
                            }
                        }
                        ffi::node_iterator_next(begin2);
                    }
                }
                key if key == (CURRENT_STATE as i32) => {
                    ffi::online_generate_state_for_new_connection(game, conn);
                }
                _ => {}
            }
        }
        1i32
    }
}

// (anonymous namespace)::PendingAdapter::Step
pub(crate) unsafe extern "C" fn pending_adapter_step(this: Ptr, initial: bool) {
    unsafe {
        let game: Ptr = ffi::online_instance();
        let p: Ptr = *this.add(BASE_STATE_ACTOR).cast::<Ptr>();
        let compare: bool = ((*this.add(PENDING_ADAPTER_PHASE).cast::<i32>()
            == (CHECK_VERSION as i32))
            && !initial)
            && *p.add(PENDING_CONNECTION_RECEIVED_VERSION).cast::<bool>();
        let admitting: bool =
            ((*this.add(PENDING_ADAPTER_PHASE).cast::<i32>() == (HANDSHAKE as i32)) && !initial)
                && *p
                    .add(PENDING_CONNECTION_RECEIVED_CLIENT_PARAMS)
                    .cast::<bool>();
        let mods_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let mods = mods_storage.create(|dst| {
            (if admitting {
                {
                    ffi::online_utility_get_active_mods_string(dst);
                }
            } else {
                ffi::init_basic_string_2(dst)
            });
        });
        let version: Ptr = ffi::get_network_version();
        // The actor's name can be updated by the adapter while the step is
        // running. Borrow an independent copy for the whole transition.
        let name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let name = name_storage.create(|dst| {
            ffi::init_basic_string_3(dst, p.add(PENDING_CONNECTION_PLAYER_NAME));
        });
        let input_storage = std::pin::pin!(Storage::<104>::new(None));
        let input = input_storage.create(|dst| {
            {
                zero_bytes(dst, 104);
                ffi::init_field(dst.add(INPUTS_NAME), name);
                ffi::init_field(
                    dst.add(INPUTS_REMOTE_VERSION),
                    p.add(PENDING_CONNECTION_OO_VERSION),
                );
                ffi::init_field(dst.add(INPUTS_HOST_VERSION), version);
                ffi::init_field(
                    dst.add(INPUTS_REMOTE_MODS),
                    p.add(PENDING_CONNECTION_ACTIVE_MODS_STRING),
                );
                ffi::init_field(dst.add(INPUTS_HOST_MODS), mods);
                *dst.add(INPUTS_REMOTE_BUILD).cast::<i32>() =
                    *p.add(PENDING_CONNECTION_BUILD_ID).cast::<i32>();
                *dst.add(INPUTS_HOST_BUILD).cast::<i32>() = ffi::get_build_id();
                *dst.add(INPUTS_VERSION_REQUESTED).cast::<bool>() =
                    *p.add(PENDING_CONNECTION_VERSION_REQUESTED).cast::<bool>();
                *dst.add(INPUTS_RECEIVED_VERSION).cast::<bool>() =
                    *p.add(PENDING_CONNECTION_RECEIVED_VERSION).cast::<bool>();
                *dst.add(INPUTS_RECEIVED_PARAMS).cast::<bool>() = *p
                    .add(PENDING_CONNECTION_RECEIVED_CLIENT_PARAMS)
                    .cast::<bool>();
                *dst.add(INPUTS_FINISHED_LOADING).cast::<bool>() =
                    *p.add(PENDING_CONNECTION_FINISHED_LOADING).cast::<bool>();
                *dst.add(INPUTS_WAITING).cast::<bool>() = ffi::online_lobby_waiting(game);
                *dst.add(INPUTS_LEVEL_PRESENT).cast::<bool>() =
                    !(view::characters(game.add(ONLINE_LEVEL_NAME)).is_empty());
                *dst.add(INPUTS_FORCE_START).cast::<bool>() =
                    (*this.add(PENDING_ADAPTER_PHASE).cast::<i32>() == (WAITING as i32))
                        && ffi::online_force_map_start_on_load(game);
                *dst.add(INPUTS_MIGRATION_BUSY).cast::<bool>() =
                    admitting && ffi::online_lobby_migration_busy(game);
                *dst.add(INPUTS_MIGRATION_JOIN).cast::<bool>() =
                    !(view::characters(p.add(PENDING_CONNECTION_MIGRATION_TOKEN)).is_empty());
                *dst.add(INPUTS_LATE).cast::<bool>() = ffi::online_lobby_allow_latecomers(game);
                *dst.add(INPUTS_CLIENT_OLDER).cast::<bool>() = compare
                    && (ffi::online_utility_compare_versions(
                        p.add(PENDING_CONNECTION_OO_VERSION),
                        version,
                    ) < 0i32);
                *dst.add(INPUTS_VALID_NAME).cast::<bool>() =
                    admitting && ffi::online_utility_is_valid_player_name(name);
            };
        });
        *this.add(PENDING_ADAPTER_PHASE).cast::<i32>() = ffi::anonymous_namespace_lich_connect_step(
            *this.add(PENDING_ADAPTER_PHASE).cast::<i32>(),
            initial,
            input,
            *this.add(BASE_STATE_ACTOR).cast::<Ptr>(),
            self::anonymous_namespace_perform as *const () as Ptr,
        );
    }
}

// The registry stores a pointer to BaseState<PendingConnection>. Destruction
// through that base is also used on disconnect before the first update.
mod state {
    use crate::{Ptr, view::allocations::delete_scalar};
    pub(super) unsafe extern "C" fn empty(_: Ptr) {}
    crate::class::root_class!("9BaseStateI17PendingConnectionE"; empty,lichenthrope_storage::abstract_method,empty,empty,delete_scalar::<16>);
    const _: () = assert!(!VIRTUALS.is_null());
}

mod adapter {
    use super::{pending_adapter_on_enter, pending_adapter_on_update, state::empty};
    use crate::view::allocations::delete_scalar;
    crate::class::derived_class!("N12_GLOBAL__N_114PendingAdapterE","9BaseStateI17PendingConnectionE";
        pending_adapter_on_enter,pending_adapter_on_update,empty,empty,delete_scalar::<24>);
}

// (anonymous namespace)::PendingAdapter::PendingAdapter
pub(crate) unsafe extern "C" fn initialize_pending_adapter_pending_adapter(this: Ptr, first: i32) {
    unsafe {
        this.cast::<*const ()>().write(adapter::VIRTUALS);
        *this.add(BASE_STATE_ACTOR).cast::<Ptr>() = NULL;
        *this.add(PENDING_ADAPTER_PHASE).cast::<i32>() = first;
    }
}

// (anonymous namespace)::PendingAdapter::OnEnter
pub(crate) unsafe extern "C" fn pending_adapter_on_enter(this: Ptr) {
    unsafe {
        ffi::pending_adapter_step(this, true);
    }
}

// (anonymous namespace)::PendingAdapter::OnUpdate
pub(crate) unsafe extern "C" fn pending_adapter_on_update(this: Ptr) -> Ptr {
    unsafe {
        ffi::pending_adapter_step(this, false);
        if *this.add(PENDING_ADAPTER_PHASE).cast::<i32>() < 0i32 {
            NULL
        } else {
            this
        }
    }
}

// LichPending
pub(crate) unsafe extern "C" fn lich_pending(initial: i32) -> Ptr {
    unsafe {
        let p = view::allocations::new_scalar::<24>();
        initialize_pending_adapter_pending_adapter(p, initial);
        p
    }
}

/// Keep the original separation between creation, first entry and
/// subsequent updates. The machine owns its adapter in all three cases.
pub(super) unsafe fn advance(machine: Ptr, state: Ptr, actor: Ptr) {
    unsafe {
        let owner = state.add(BASE_STATE_ACTOR).cast::<Ptr>();
        if owner.read().is_null() {
            owner.write(actor);
            pending_adapter_on_enter(state);
        } else if pending_adapter_on_update(state).is_null() {
            machine.cast::<Ptr>().write(NULL);
            view::delete::pending_state(state);
        }
    }
}
