//! Online/online_client_connection_manager from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: online_client_connection_manager.cpp
//      Developer: Wolfire Games LLC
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
#[path = "bindings/online_client_connection_manager.rs"]
mod ffi;
#[path = "online_client_connection_manager/registry.rs"]
mod registry;
use crate::{NULL, Ptr, Storage, view};
pub(super) use registry::release_connections;

const PAIR_SECOND: usize = 8;
const STATE_MACHINE_ACTOR: usize = 16;
const PENDING_CONNECTION_FINISHED_LOADING: usize = 204;
const PENDING_CONNECTION_FINISHED_SENDING_PERSISTENT_QUEUE: usize = 205;
const ONLINE_ONLINE_SESSION: usize = 2736;
const ONLINE_SESSION_CONNECTED_PEERS_LOCK: usize = 168;
const PLAYER_STATE_LOCAL_INDEX: usize = 8;
const PLAYER_STATE_PEER_ID: usize = 4;
const ONLINE_SESSION_CONNECTED_PEERS: usize = 208;
const PEER_CONN_ID: usize = 1;
const PEER_PEER_ID: usize = 0;
const PENDING_CONNECTION_PLAYER_ID: usize = 200;
const PENDING_CONNECTION_PLAYER_NAME: usize = 48;
const PLAYER_STATE_PLAYERNAME: usize = 24;
const PENDING_CONNECTION_RECEIVED_VERSION: usize = 41;
const PCS_BUILD_VERSION_MESSAGE_BUILD_ID: usize = 8;
const PENDING_CONNECTION_BUILD_ID: usize = 4;
const PENDING_CONNECTION_OO_VERSION: usize = 8;
const PCS_BUILD_VERSION_MESSAGE_OO_VERSION: usize = 16;
const PCS_CLIENT_PARAMETERS_MESSAGE_PLAYER_NAME: usize = 8;
const PENDING_CONNECTION_ACTIVE_MODS_STRING: usize = 168;
const PCS_CLIENT_PARAMETERS_MESSAGE_ENABLED_MODS_STRING: usize = 40;
const PENDING_CONNECTION_LOCAL_NAMES: usize = 80;
const PCS_CLIENT_PARAMETERS_MESSAGE_LOCAL_NAMES: usize = 72;
const PENDING_CONNECTION_LOCAL_SCREENS: usize = 104;
const PCS_CLIENT_PARAMETERS_MESSAGE_LOCAL_SCREENS: usize = 96;
const PENDING_CONNECTION_MIGRATION_TOKEN: usize = 128;
const PCS_CLIENT_PARAMETERS_MESSAGE_MIGRATION_TOKEN: usize = 120;
const PCS_CLIENT_PARAMETERS_MESSAGE_MIGRATION_ORIGIN_PEER: usize = 152;
const PENDING_CONNECTION_MIGRATION_ORIGIN_PEER: usize = 160;
const PENDING_CONNECTION_RECEIVED_CLIENT_PARAMS: usize = 42;
const WARNING: u32 = 8u32;

// ClientConnectionManager::IsEveryClientLoaded
pub(crate) unsafe extern "C" fn client_connection_manager_is_every_client_loaded(
    this: Ptr,
) -> bool {
    let mut loaded = true;
    unsafe {
        view::hash::entries(this, |pair| {
            loaded &= *pair
                .add(PAIR_SECOND + STATE_MACHINE_ACTOR + PENDING_CONNECTION_FINISHED_LOADING)
                != 0;
        });
    }
    loaded
}

// ClientConnectionManager::HasClientGottenPersistentQueue
pub(crate) unsafe extern "C" fn client_connection_manager_has_client_gotten_persistent_queue(
    this: Ptr,
    peer_id: u8,
) -> bool {
    unsafe {
        if let Some(pending) = registry::actor(this, peer_id) {
            return *pending.add(PENDING_CONNECTION_FINISHED_SENDING_PERSISTENT_QUEUE) != 0;
        }
        {
            crate::logging::Line::new(WARNING, b"__", b"online_client_connection_manager.cpp", 47)
                .bytes(b"Attempted to query persistent queue state of a non-connected client. This will always return false!")
                .newline();
        }
        false
    }
}

// ClientConnectionManager::IsClientLoaded
pub(crate) unsafe extern "C" fn client_connection_manager_is_client_loaded(
    this: Ptr,
    peer_id: u8,
) -> bool {
    unsafe {
        if let Some(pending) = registry::actor(this, peer_id) {
            return *pending.add(PENDING_CONNECTION_FINISHED_LOADING) != 0;
        }
        {
            crate::logging::Line::new(WARNING, b"__", b"online_client_connection_manager.cpp", 55)
                .bytes(b"Attempted to query loading state of a non-connected client. This will always return false!")
                .newline();
        }
        false
    }
}

/// Read readiness once for an entire delivery batch. A transport peer can
/// legitimately exist before the player's greeting has registered.
pub(super) unsafe fn delivery_state(manager: Ptr, peer: u8) -> (bool, bool) {
    unsafe {
        registry::actor(manager, peer).map_or((false, false), |pending| {
            (
                *pending.add(PENDING_CONNECTION_FINISHED_LOADING) != 0,
                *pending.add(PENDING_CONNECTION_FINISHED_SENDING_PERSISTENT_QUEUE) != 0,
            )
        })
    }
}

// ClientConnectionManager::HasConnection
pub(crate) unsafe extern "C" fn client_connection_manager_has_connection(
    this: Ptr,
    peer_id: u8,
) -> bool {
    unsafe { registry::actor(this, peer_id).is_some() }
}

// ClientConnectionManager::Update
pub(crate) unsafe extern "C" fn client_connection_manager_update(this: Ptr) {
    unsafe { registry::update(this) }
}

// ClientConnectionManager::RemoveConnection
pub(crate) unsafe extern "C" fn client_connection_manager_remove_connection(this: Ptr, id: u8) {
    unsafe { registry::remove(this, id) }
}

// ClientConnectionManager::AddConnection
pub(crate) unsafe extern "C" fn client_connection_manager_add_connection(
    this: Ptr,
    id: u8,
    conn: u8,
    greeted: bool,
) {
    unsafe { registry::add(this, id, conn, greeted) }
}

// ClientConnectionManager::ResetConnections
pub(crate) unsafe extern "C" fn client_connection_manager_reset_connections(this: Ptr) {
    unsafe { registry::rebuild(this, false) }
}

// ClientConnectionManager::ParkConnectionsInLobby
pub(crate) unsafe extern "C" fn client_connection_manager_park_connections_in_lobby(this: Ptr) {
    unsafe { registry::rebuild(this, true) }
}

// ClientConnectionManager::ApplyPackage
pub(crate) unsafe extern "C" fn client_connection_manager_apply_package(
    this: Ptr,
    peer_id: u8,
    build_version: Ptr,
) {
    unsafe {
        let Some(pending) = registry::actor(this, peer_id) else {
            return;
        };
        *pending.add(PENDING_CONNECTION_BUILD_ID).cast::<i32>() = *build_version
            .add(PCS_BUILD_VERSION_MESSAGE_BUILD_ID)
            .cast::<i32>();
        crate::text::assign(
            pending.add(PENDING_CONNECTION_OO_VERSION),
            build_version.add(PCS_BUILD_VERSION_MESSAGE_OO_VERSION),
        );
        *pending.add(PENDING_CONNECTION_RECEIVED_VERSION) = 1;
    }
}

// ClientConnectionManager::ApplyPackage
pub(crate) unsafe extern "C" fn client_connection_manager_apply_package_2(
    this: Ptr,
    peer_id: u8,
    _loading_completed: Ptr,
) {
    unsafe {
        let Some(pending) = registry::actor(this, peer_id) else {
            return;
        };
        *pending.add(PENDING_CONNECTION_FINISHED_LOADING) = 1;
    }
}

// ClientConnectionManager::ApplyPackage
pub(crate) unsafe extern "C" fn client_connection_manager_apply_package_3(
    this: Ptr,
    peer_id: u8,
    client_parameters: Ptr,
) {
    unsafe {
        let Some(pending) = registry::actor(this, peer_id) else {
            return;
        };
        for (field, source) in [
            (
                PENDING_CONNECTION_PLAYER_NAME,
                PCS_CLIENT_PARAMETERS_MESSAGE_PLAYER_NAME,
            ),
            (
                PENDING_CONNECTION_ACTIVE_MODS_STRING,
                PCS_CLIENT_PARAMETERS_MESSAGE_ENABLED_MODS_STRING,
            ),
            (
                PENDING_CONNECTION_MIGRATION_TOKEN,
                PCS_CLIENT_PARAMETERS_MESSAGE_MIGRATION_TOKEN,
            ),
        ] {
            crate::text::assign(pending.add(field), client_parameters.add(source));
        }
        view::records::TEXT.assign(
            pending.add(PENDING_CONNECTION_LOCAL_NAMES),
            client_parameters.add(PCS_CLIENT_PARAMETERS_MESSAGE_LOCAL_NAMES),
        );
        view::records::WORD.assign(
            pending.add(PENDING_CONNECTION_LOCAL_SCREENS),
            client_parameters.add(PCS_CLIENT_PARAMETERS_MESSAGE_LOCAL_SCREENS),
        );
        *pending.add(PENDING_CONNECTION_MIGRATION_ORIGIN_PEER) =
            *client_parameters.add(PCS_CLIENT_PARAMETERS_MESSAGE_MIGRATION_ORIGIN_PEER);
        *pending.add(PENDING_CONNECTION_RECEIVED_CLIENT_PARAMS) = 1;
    }
}

// ClientConnectionManager::SetClientGottenPersistentQueue
pub(crate) unsafe extern "C" fn client_connection_manager_set_client_gotten_persistent_queue(
    this: Ptr,
    peer_id: u8,
) {
    unsafe {
        let Some(pending) = registry::actor(this, peer_id) else {
            return;
        };
        *pending.add(PENDING_CONNECTION_FINISHED_SENDING_PERSISTENT_QUEUE) = 1;
    }
}
