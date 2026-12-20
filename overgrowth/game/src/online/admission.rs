//! Scene, roster and level operations for the original lobby protocol.
//! The host message decoder checks the role and packet first, then calls
//! these functions on the engine thread. Borrowed fields never outlive the
//! enclosing session. From Overgrowth Online, Apache-2.0.
use super::*;
use crate::{
    Storage,
    internal::filesystem::file_exists_2,
    main::engine::{engine_instance, engine_queue_error_message, engine_scriptable_ui_callback},
    online::{lobby, lobby_migration, online_client_connection_manager, player_state},
    services::online_instance,
    text,
    view::{owners, vector::Ops},
};

const NAMES: Ops = Ops::owned(32, text::empty, text::destroy, text::copy, text::move_to);
const SCREENS: Ops = Ops::plain(4);

pub(crate) unsafe fn lich_reset_slot(session: Ptr, mut id: u32) -> Ptr {
    unsafe {
        let slot = ffi::unordered_map_at_2(
            session.add(ONLINE_SESSION_PLAYER_STATES),
            (&raw mut id).cast(),
        );
        let fresh = std::pin::pin!(Storage::<72>::new(Some(player_state::destroy)));
        let value = fresh.create(|dst| player_state::init(dst));
        player_state::replace(slot, value)
    }
}

pub(crate) unsafe fn lich_spawned_avatar(obj: Ptr) -> bool {
    unsafe { obj.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>().read() }
}

pub(crate) unsafe fn lich_exclude_avatar(obj: Ptr) {
    unsafe {
        obj.add(OBJECT_EXCLUDE_FROM_SAVE).write(1);
        obj.add(OBJECT_EXCLUDE_FROM_UNDO).write(1);
    }
}

pub(crate) unsafe fn lich_release_avatar(actor: Ptr) {
    unsafe {
        actor.add(MOVEMENT_OBJECT_IS_PLAYER).write(0);
        actor.add(MOVEMENT_OBJECT_CONTROLLED).write(0);
        actor
            .add(MOVEMENT_OBJECT_CONTROLLER_ID)
            .cast::<i32>()
            .write(-1);
        actor.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>().write(0);
    }
}

pub(crate) unsafe fn lich_bad_request(net: Ptr, peer: Ptr) {
    unsafe { online_close_connection(net, peer.add(PEER_CONN_ID).read(), 2000) }
}

pub(crate) unsafe fn lich_accept_client(session: Ptr, peer: u8, params: Ptr) {
    unsafe {
        online_client_connection_manager::client_connection_manager_apply_package_3(
            session.add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
            peer,
            params,
        )
    }
}

pub(crate) unsafe fn lich_names_init(names: Ptr, screens: Ptr) {
    unsafe {
        owners::vector(names);
        owners::vector(screens);
    }
}

pub(crate) unsafe fn lich_names_free(names: Ptr, screens: Ptr) {
    unsafe {
        NAMES.free(names);
        SCREENS.free(screens);
    }
}

pub(crate) unsafe fn lich_names_local(names: Ptr, screens: Ptr, token: Ptr, origin: Ptr) {
    unsafe {
        let net = online_instance();
        // Construct the complete name and screen vectors in their final
        // storage. Replacing a populated request retires the old values.
        lich_names_free(names, screens);
        lobby::online_local_lobby_names(names, net);
        lobby::online_local_lobby_screens(screens, net);
        let value = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let join = value.create(|p| lobby_migration::online_migration_join_token(p, net));
        text::replace(token, join);
        origin.write(lobby_migration::online_migration_origin_peer(net) as u8);
    }
}

pub(crate) unsafe fn lich_names_view(names: Ptr, first: *mut Ptr) -> usize {
    unsafe {
        first.write(names.cast::<Ptr>().read());
        NAMES.len(names)
    }
}

pub(crate) unsafe fn lich_screens_view(screens: Ptr, first: *mut Ptr) -> usize {
    unsafe {
        first.write(screens.cast::<Ptr>().read());
        SCREENS.len(screens)
    }
}

pub(crate) unsafe fn lich_names_clear(names: Ptr, screens: Ptr) {
    unsafe {
        NAMES.clear(names);
        SCREENS.clear(screens);
    }
}

pub(crate) unsafe fn lich_names_add(names: Ptr, data: Ptr, len: usize) {
    unsafe {
        NAMES.construct(names, |dst| text::from_bytes(dst, data, len as u64));
    }
}

pub(crate) unsafe fn lich_screens_add(screens: Ptr, mut screen: i32) {
    unsafe { SCREENS.push(screens, (&raw mut screen).cast()) }
}

pub(crate) unsafe fn lich_preload_name(net: Ptr) -> Ptr {
    unsafe { net.add(ONLINE_PRELOADED_LEVEL) }
}

pub(crate) unsafe fn lich_preloaded(net: Ptr) -> Ptr {
    unsafe { net.add(ONLINE_PRELOAD_LOADED) }
}

pub(crate) unsafe fn lich_set_level(net: Ptr, level: Ptr, campaign: Ptr) {
    unsafe {
        text::assign(net.add(ONLINE_LEVEL_NAME), level);
        text::assign(net.add(ONLINE_CAMPAIGN_ID), campaign);
    }
}

pub(crate) unsafe fn lich_reset_avatars(session: Ptr) {
    unsafe { owners::clear(session.add(ONLINE_SESSION_FREE_AVATARS)) }
}

pub(crate) unsafe fn lich_assigned_file(net: Ptr, name: Ptr, file: Ptr) {
    unsafe {
        let found = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let value = found.create(|p| online_received_level(p, net, name));
        text::replace(file, value);
    }
}

pub(crate) unsafe fn lich_has_map(name: Ptr) -> bool {
    unsafe { file_exists_2(name, K_ANY_PATH as i32) }
}
pub(crate) unsafe fn lich_menu_request(command: Ptr) {
    unsafe { engine_scriptable_ui_callback(engine_instance(), command) }
}
pub(crate) unsafe fn lich_map_error(message: Ptr) {
    unsafe {
        let error = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let title = error.create(|dst| text::from_c(dst, c_text(c"Error")));
        engine_queue_error_message(engine_instance(), title, message);
    }
}

pub(crate) unsafe fn lich_reset_bindings(session: Ptr, table: Ptr, compact: bool) {
    unsafe {
        binding_table::lich_bind_assign(session.add(ONLINE_SESSION_BINDING_ID_MAP), table);
        session
            .add(ONLINE_SESSION_HOST_SUPPORTS_COMPACT_CAMERA)
            .cast::<bool>()
            .write(compact);
    }
}
