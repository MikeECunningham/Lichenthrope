// Copyright 2022 Wolfire Games LLC and Overgrowth Online. Apache-2.0.
//! Lobby ownership, split-screen identity, binding tables and level admission.
use super::object_messages::client;
use super::session_messages::{
    hosting, lich_entity_type, lich_message_graph, lich_waiting, object, started,
};
use super::sound_messages::{original, resolve};
use super::*;
use crate::online::message::receivers::{
    apply_team, clean_up, lich_accept_client, lich_assigned_file, lich_bad_request,
    lich_bind_assign, lich_bind_each, lich_bind_free, lich_bind_init, lich_bind_insert,
    lich_bind_reset, lich_catalog_levels, lich_exclude_avatar, lich_has_map, lich_map_error,
    lich_menu_request, lich_names_add, lich_names_clear, lich_names_free, lich_names_init,
    lich_names_local, lich_names_view, lich_preload_name, lich_preloaded, lich_release_avatar,
    lich_reset_avatars, lich_reset_bindings, lich_reset_slot, lich_screens_add, lich_screens_view,
    lich_send_client, lich_set_level, lich_signal_loaded, lich_spawned_avatar, stop,
};

#[repr(C)]
pub(in crate::online::message) struct Player {
    id: u32,
    peer: u8,
    index: u32,
    team: i32,
    screen: i32,
    connected: bool,
    bot: bool,
    name: Text,
    actor: i32,
    ping: u16,
    controller: i32,
    camera: i32,
}
const _: () = assert!(size_of::<Player>() == 72);
#[repr(C)]
struct Row {
    id: u32,
    actor: i32,
    name: Text,
    ping: u16,
    controller: i32,
    camera: i32,
    peer: u8,
    index: u32,
    team: i32,
    screen: i32,
    bot: bool,
}
impl Default for Row {
    fn default() -> Self {
        Self {
            id: 0,
            actor: original(1),
            name: Text::default(),
            ping: 0,
            controller: -1,
            camera: -1,
            peer: 255,
            index: 0,
            team: 1,
            screen: 1,
            bot: false,
        }
    }
}
impl Wire for Row {
    unsafe fn init(&mut self) {
        unsafe { self.name.init() };
        self.name.assign(b"UNKNOWN");
    }
    fn destroy(&mut self) {
        self.name.destroy();
    }
    fn write(&self, o: &mut Writer, _: &CStr) {
        self.actor.write(o, c"object_id");
        self.name.write(o, c"playername");
        self.ping.write(o, c"ping");
        self.id.write(o, c"player_id");
        self.camera.write(o, c"camera_id");
        self.controller.write(o, c"controller_id");
        self.peer.write(o, c"peer_id");
        self.index.write(o, c"local_index");
        self.team.write(o, c"team");
        self.screen.write(o, c"screen");
        self.bot.write(o, c"is_bot");
    }
    fn read(&mut self, r: &Reader<'_>, _: &CStr) {
        self.actor.read(r, c"object_id");
        self.name.read(r, c"playername");
        self.ping.read(r, c"ping");
        self.id.read(r, c"player_id");
        self.camera.read(r, c"camera_id");
        self.controller.read(r, c"controller_id");
        self.peer.read(r, c"peer_id");
        self.index.read(r, c"local_index");
        self.team.read(r, c"team");
        self.screen.read(r, c"screen");
        self.bot.read(r, c"is_bot");
    }
}
impl Row {
    fn copy_from(&mut self, id: u32, p: &Player) {
        self.id = id;
        self.actor = original(p.actor);
        self.name.assign(p.name.bytes());
        self.ping = p.ping;
        self.controller = p.controller;
        self.camera = p.camera;
        self.peer = p.peer;
        self.index = p.index;
        self.team = p.team;
        self.screen = p.screen;
        self.bot = p.bot;
    }
    fn adapt(&mut self, remote: bool) {
        if self.bot {
            self.controller = -1;
            self.camera = -1;
            self.screen = 0;
            self.index = u32::MAX;
            self.peer = u8::MAX;
        } else if remote {
            // A camera allocated on the server isn't a local camera.
            self.camera = 0;
        }
    }
    fn apply(&mut self) {
        unsafe {
            let net = lich_message_online();
            let session = lich_message_session(net);
            if session.is_null() {
                return;
            }
            let id = resolve(self.actor);
            self.adapt(client(net));
            let p = &mut *lich_reset_slot(session, self.id).cast::<Player>();
            p.id = self.id;
            p.actor = id;
            p.name.assign(self.name.bytes());
            p.ping = self.ping;
            p.controller = self.controller;
            p.camera = self.camera;
            p.peer = self.peer;
            p.index = self.index;
            p.team = self.team;
            p.screen = self.screen;
            p.bot = self.bot;
            let graph = lich_message_graph();
            if !graph.is_null() {
                let obj = object(graph, id);
                if !obj.is_null() {
                    if lich_spawned_avatar(obj) {
                        lich_exclude_avatar(obj)
                    }
                    if self.bot && lich_entity_type(obj) == super::object_messages::ACTOR {
                        lich_release_avatar(obj)
                    }
                }
            }
            apply_team(net, id);
        }
    }
}

#[repr(transparent)]
pub(in crate::online::message) struct Bindings([MaybeUninit<u64>; 6]);
impl Default for Bindings {
    fn default() -> Self {
        Self([MaybeUninit::uninit(); 6])
    }
}
impl Wire for Bindings {
    unsafe fn init(&mut self) {
        unsafe { lich_bind_init(write_ptr(self)) }
    }
    fn destroy(&mut self) {
        unsafe { lich_bind_free(write_ptr(self)) }
    }
    fn write(&self, o: &mut Writer, key: &CStr) {
        extern "C" fn emit(list: Raw, name: Raw, value: u8) {
            // The visitor is synchronous and receives our exclusive writer.
            let list = unsafe { &mut *list.cast::<Writer>() };
            list.push_text(unsafe { CStr::from_ptr(name.cast()) }.to_bytes());
            list.push(value);
        }
        let mut list = Writer::list();
        unsafe {
            lich_bind_each(read_ptr(self), from_mut(&mut list).cast(), emit);
        }
        o.group(key, &list);
    }
    fn read(&mut self, r: &Reader<'_>, key: &CStr) {
        unsafe { lich_bind_reset(write_ptr(self)) }
        let Some(list) = r.list(key) else { return };
        if !list.count.is_multiple_of(2) || list.count > 8192 {
            return;
        }
        let mut fields = list.values();
        for _ in 0..list.count / 2 {
            let (Some(Value::Text(name)), Some(value)) =
                (fields.next(), fields.next().and_then(u8::decode))
            else {
                unsafe { lich_bind_reset(write_ptr(self)) }
                return;
            };
            // Value::read validates the terminating byte after this span.
            unsafe {
                lich_bind_insert(write_ptr(self), name.as_ptr().cast_mut().cast(), value);
            }
        }
    }
}

type Storage = [MaybeUninit<u64>; 3];
#[repr(C)]
struct Locals {
    names: Storage,
    screens: Storage,
    token: Text,
    origin: u8,
}
fn json_array(reader: &Reader<'_>, key: &CStr) -> Vec<serde_json::Value> {
    let mut data = reader.text(key).unwrap_or_default();
    // One local seat may have both a name and a screen. This bound also
    // prevents an invalid lobby packet expanding into an unbounded roster.
    if data.len() > 65536 {
        data = &[]
    }
    serde_json::from_slice(data).unwrap_or_default()
}
fn json_write(o: &mut Writer, key: &CStr, encoded: serde_json::Result<Vec<u8>>) {
    if let Ok(mut encoded) = encoded {
        encoded.push(b'\n'); // JsonCpp FastWriter wire convention.
        o.text(key, &encoded);
    }
}
impl Wire for Locals {
    unsafe fn init(&mut self) {
        unsafe { self.token.init() };
        unsafe {
            lich_names_init(write_ptr(&mut self.names), write_ptr(&mut self.screens));
            lich_names_local(
                write_ptr(&mut self.names),
                write_ptr(&mut self.screens),
                write_ptr(&mut self.token),
                write_ptr(&mut self.origin),
            );
        }
    }
    fn destroy(&mut self) {
        self.token.destroy();
        unsafe { lich_names_free(write_ptr(&mut self.names), write_ptr(&mut self.screens)) }
    }
    fn write(&self, o: &mut Writer, _: &CStr) {
        unsafe {
            let mut np = std::ptr::null_mut();
            let mut sp = std::ptr::null_mut();
            let n = lich_names_view(read_ptr(&self.names), &mut np);
            let m = lich_screens_view(read_ptr(&self.screens), &mut sp);
            let names = if n == 0 {
                &[]
            } else {
                std::slice::from_raw_parts(np.cast::<Text>(), n)
            };
            let screens = if m == 0 {
                &[]
            } else {
                std::slice::from_raw_parts(sp.cast::<i32>(), m)
            };
            let names = names
                .iter()
                .map(|name| String::from_utf8_lossy(name.bytes()))
                .collect::<Vec<_>>();
            json_write(o, c"local_names", serde_json::to_vec(&names));
            json_write(o, c"local_screens", serde_json::to_vec(screens));
        }
        self.token.write(o, c"migration_token");
        self.origin.write(o, c"migration_origin_peer");
    }
    fn read(&mut self, r: &Reader<'_>, _: &CStr) {
        self.token.assign(b"");
        self.token.read(r, c"migration_token");
        self.origin.read(r, c"migration_origin_peer");
        unsafe { lich_names_clear(write_ptr(&mut self.names), write_ptr(&mut self.screens)) }
        for name in json_array(r, c"local_names")
            .iter()
            .take(256)
            .filter_map(|v| v.as_str())
        {
            unsafe {
                lich_names_add(
                    write_ptr(&mut self.names),
                    name.as_ptr().cast_mut().cast(),
                    name.len(),
                )
            }
        }
        for screen in json_array(r, c"local_screens")
            .iter()
            .take(256)
            .filter_map(|v| v.as_i64())
            .filter_map(|n| i32::try_from(n).ok())
        {
            unsafe { lich_screens_add(write_ptr(&mut self.screens), screen) }
        }
    }
}
struct Lookup<'a> {
    name: &'a [u8],
    relative: &'a [u8],
    id: Option<Vec<u8>>,
}
fn level_id(campaign: &Text, name: &[u8]) -> Option<Vec<u8>> {
    extern "C" fn entry(ctx: Raw, path: Raw, id: Raw) {
        let (path, id) = unsafe { (&*path.cast::<Text>(), &*id.cast::<Text>()) };
        let job = unsafe { &mut *ctx.cast::<Lookup>() };
        if job.id.is_none() && (job.name == path.bytes() || job.relative == path.bytes()) {
            job.id = Some(id.bytes().to_vec())
        }
    }
    let mut lookup = Lookup {
        name,
        relative: name.strip_prefix(b"Data/Levels/").unwrap_or(name),
        id: None,
    };
    unsafe { lich_catalog_levels(read_ptr(campaign), from_mut(&mut lookup).cast(), entry) }
    lookup.id.filter(|id| !id.is_empty())
}
fn menu(prefix: &[u8], value: &[u8]) {
    Text::temporary(&[prefix, value].concat(), |command| unsafe {
        lich_menu_request(read_ptr(command))
    })
}
fn admit(map: &Text, campaign: &Text, preload: bool) {
    unsafe {
        let net = lich_message_online();
        if lich_waiting(net) {
            return;
        }
        let session = lich_message_session(net);
        if session.is_null() {
            return;
        }
        let prior = &mut *lich_preload_name(net).cast::<Text>();
        if !preload && prior.bytes() == map.bytes() {
            // An announcement and a later start for one map must load once.
            prior.assign(b"");
            if *lich_preloaded(net).cast::<bool>() {
                lich_signal_loaded(net)
            }
            return;
        }
        prior.assign(if preload { map.bytes() } else { b"" });
        *lich_preloaded(net).cast::<bool>() = false;
        started(net, false);
        clean_up(net);
        lich_set_level(net, read_ptr(map), read_ptr(campaign));
        Text::with_storage(|file| {
            lich_assigned_file(net, read_ptr(map), write_ptr(file));
            let name = map.bytes();
            let load = if file.bytes().is_empty() {
                name
            } else {
                file.bytes()
            };
            if !campaign.bytes().is_empty() {
                lich_reset_avatars(session);
                menu(b"set_campaign ", campaign.bytes());
                if let Some(id) = (load == name).then(|| level_id(campaign, name)).flatten() {
                    menu(b"load_campaign_level ", &id)
                } else {
                    menu(b"", load)
                }
            } else if Text::temporary(load, |p| lich_has_map(read_ptr(p)))
                || Text::temporary(&[&b"Data/Levels/"[..], load].concat(), |p| {
                    lich_has_map(read_ptr(p))
                })
            {
                lich_reset_avatars(session);
                menu(b"", load)
            } else {
                stop(net, false);
                Text::temporary(
                    &[&b"Could not load level: "[..], name].concat(),
                    |message| lich_map_error(read_ptr(message)),
                );
            }
        });
    }
}
impl Default for Locals {
    fn default() -> Self {
        Self {
            names: [MaybeUninit::uninit(); 3],
            screens: [MaybeUninit::uninit(); 3],
            token: Text::default(),
            origin: 0,
        }
    }
}

message!(SetPlayerState,80,1,{state:Row=Row::default()=>c""});
pub(in crate::online::message) unsafe fn full_set_player_state(
    slot: Raw,
    id: u32,
    source: &Player,
) {
    let m = unsafe { &mut *SetPlayerState::new_at(slot.cast()) };
    m.state.copy_from(id, source);
}

lifecycle!(SetPlayerState, execute_set_player_state);
fn execute_set_player_state(_reference: Raw, m: &mut SetPlayerState, _peer: u8) {
    m.state.apply()
}
message!(PCSClientParametersMessage,160,0,{name:Text=Text::default()=>c"player_name",mods:Text=Text::default()=>c"enabled_mods_string",locals:Locals=Locals::default()=>c""});
pub(in crate::online::message) unsafe fn full_pcs_client_parameters_message(
    slot: Raw,
    player: &Text,
    mods: &Text,
) {
    let m = unsafe { &mut *PCSClientParametersMessage::new_at(slot.cast()) };
    m.name.assign(player.bytes());
    m.mods.assign(mods.bytes());
}

lifecycle!(PCSClientParametersMessage, execute_pcs_client_parameters);
fn execute_pcs_client_parameters(_reference: Raw, m: &mut PCSClientParametersMessage, _peer: u8) {
    unsafe {
        let net = lich_message_online();
        if hosting(net) {
            let s = lich_message_session(net);
            if !s.is_null() {
                lich_accept_client(s, _peer, write_ptr(m))
            }
        }
    }
}
message!(PCSSessionParametersMessage,64,0,{bindings:Bindings=Bindings::default()=>c"bindings",compact:bool=true=>c"compact_camera"});
pub(in crate::online::message) unsafe fn full_pcs_session_parameters_message(
    slot: Raw,
    bindings: &Bindings,
) {
    let m = unsafe { &mut *PCSSessionParametersMessage::new_at(slot.cast()) };
    unsafe { lich_bind_assign(write_ptr(&mut m.bindings), read_ptr(bindings)) }
}

lifecycle!(PCSSessionParametersMessage, execute_pcs_session_parameters);
fn execute_pcs_session_parameters(_reference: Raw, m: &mut PCSSessionParametersMessage, _peer: u8) {
    unsafe {
        let net = lich_message_online();
        if hosting(net) {
            let p = get_peer(net, _peer);
            if !p.is_null() {
                lich_bad_request(net, p)
            }
            return;
        }
        started(net, false);
        let s = lich_message_session(net);
        if s.is_null() {
            return;
        }
        lich_reset_bindings(s, read_ptr(&m.bindings), m.compact);
        lich_send_client(net)
    }
}
message!(PCSFileTransferMetadataMessage,80,0,{map:Text=Text::default()=>c"map_name",campaign:Text=Text::default()=>c"campaign_id",preload:bool=false=>c"preload"});
pub(in crate::online::message) unsafe fn full_pcs_file_transfer_metadata_message(
    slot: Raw,
    map: &Text,
    campaign: &Text,
    preload: bool,
) {
    let m = unsafe { &mut *PCSFileTransferMetadataMessage::new_at(slot.cast()) };
    m.map.assign(map.bytes());
    m.campaign.assign(campaign.bytes());
    m.preload = preload;
}

lifecycle!(
    PCSFileTransferMetadataMessage,
    execute_pcs_file_transfer_metadata
);
fn execute_pcs_file_transfer_metadata(
    _reference: Raw,
    m: &mut PCSFileTransferMetadataMessage,
    _peer: u8,
) {
    admit(&m.map, &m.campaign, m.preload)
}
