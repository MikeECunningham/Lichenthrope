//! Delivery of the legacy session messages. Only called on the engine
//! thread, after source, message class and permission checks. Keep byte
//! lengths explicit throughout so embedded NUL does not change a command.
//! From Overgrowth Online, Apache-2.0.
use super::*;
use crate::{
    editors::map_editor::map_editor_remove_object,
    game::level::level_message,
    main::engine::{engine_follow_game_speed, engine_get_scene_graph, engine_instance},
    online::{lobby, online_client_connection_manager as connection},
    text,
};

pub(crate) unsafe fn lich_sender(online: Ptr, peer: u8) -> i32 {
    unsafe { lobby::api_peer(online, peer) }
}

pub(crate) unsafe fn lich_edit_queue(online: Ptr) -> Ptr {
    unsafe { online.add(ONLINE_EDIT_SYNC) }
}

pub(crate) unsafe fn lich_waiting(online: Ptr) -> bool {
    unsafe { view::fields::online_lobby_waiting(online) }
}

pub(crate) unsafe fn lich_online_level(online: Ptr) -> Ptr {
    unsafe { online.add(ONLINE_LEVEL_NAME) }
}

pub(crate) unsafe fn lich_apply_version(session: Ptr, peer: u8, msg: Ptr) {
    unsafe {
        connection::client_connection_manager_apply_package(
            session.add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
            peer,
            msg,
        )
    }
}

pub(crate) unsafe fn lich_apply_loaded(session: Ptr, peer: u8, msg: Ptr) {
    unsafe {
        connection::client_connection_manager_apply_package_2(
            session.add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
            peer,
            msg,
        )
    }
}

pub(crate) unsafe fn lich_forget_player(session: Ptr, mut id: u32) {
    unsafe {
        ffi::unordered_map_erase_7(
            session.add(ONLINE_SESSION_PLAYER_STATES),
            (&raw mut id).cast(),
        );
    }
}

pub(crate) unsafe fn lich_chat_player(session: Ptr, peer: u8) -> Ptr {
    unsafe {
        let mut id = u32::from(peer);
        let mut node = NULL;
        let it = (&raw mut node).cast();
        view::hash::find_unsigned(
            it,
            session.add(ONLINE_SESSION_PLAYER_STATES),
            (&raw mut id).cast(),
        );
        if node.is_null() {
            NULL
        } else {
            view::iter::chain_value(it)
                .add(PAIR_SECOND_2)
                .add(PLAYER_STATE_PLAYERNAME)
        }
    }
}

pub(crate) unsafe fn lich_receive_chat(online: Ptr, text: Ptr) {
    unsafe {
        let entry = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        online_add_local_chat_message(online, entry.create(|dst| text::copy(dst, text)));
    }
}

pub(crate) unsafe fn lich_test_log(entry: Ptr) {
    unsafe {
        crate::logging::Line::new(WARNING, b"__", b"session.rs", line!() as i32)
            .bytes(b"TestMessage Received and being Executed: ")
            .text(entry)
            .newline();
    }
}

pub(crate) unsafe fn lich_message_graph() -> Ptr {
    unsafe { engine_get_scene_graph(engine_instance()) }
}

pub(crate) unsafe fn lich_entity_type(object: Ptr) -> i32 {
    unsafe { crate::dispatch::object::get_type(object) as i32 }
}

pub(crate) unsafe fn lich_erase_object(scene: Ptr, object: Ptr) {
    unsafe {
        map_editor_remove_object(
            scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>().read(),
            object,
            scene,
            true,
        );
    }
}

pub(crate) unsafe fn lich_enable_object(object: Ptr, enabled: bool) {
    unsafe { crate::dispatch::object::set_enabled(object, enabled) }
}

pub(crate) unsafe fn lich_follow_speed(scale: f32) {
    unsafe { engine_follow_game_speed(engine_instance(), scale) }
}

pub(crate) unsafe fn lich_route_level(
    online: Ptr,
    graph: Ptr,
    data: Ptr,
    count: u64,
    translate: bool,
    prefix: Ptr,
    n: u64,
) {
    unsafe {
        // A script may synchronously deliver another level message.
        let flag = online
            .add(ONLINE_DELIVERING_NETWORK_LEVEL_MESSAGE)
            .cast::<bool>();
        let old = flag.replace(true);
        let body = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let translated = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let command = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let message = body.create(|p| text::from_bytes(p, data, count));
        let payload = if translate {
            translated.create(|p| online_translate_i_ds(p, online, message, false))
        } else {
            message
        };
        let bytes = view::characters(payload);
        let line = command.create(|p| text::from_bytes(p, prefix, n));
        text::append_n(line, bytes.first, bytes.len());
        level_message(graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read(), line);
        flag.write(old);
    }
}

pub(crate) unsafe fn session(online: Ptr) -> Ptr {
    if online.is_null() {
        return std::ptr::null_mut();
    }
    unsafe { online.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read() }
}
pub(crate) unsafe fn local(session: Ptr) -> *mut u32 {
    unsafe { session.add(ONLINE_SESSION_LOCAL_PLAYER_ID).cast() }
}
pub(crate) unsafe fn flag(session: Ptr, mut key: u32, value: bool) {
    unsafe {
        let flags = session.add(ONLINE_SESSION_HOST_SESSION_FLAGS);
        crate::online::peer::flag(flags, std::ptr::from_mut(&mut key).cast())
            .cast::<bool>()
            .write(value);
    }
}
