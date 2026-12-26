// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online. Apache-2.0.
//! Session messages. Validate roles and common IDs before modifying the world.
//! A field's memory order need not be the same as its order on the network.
use super::sound_messages::{original, resolve};
use super::*;
pub(super) use crate::main::scenegraph::scene_graph_get_object_from_id as object;
pub(super) use crate::online::message::receivers::{
    accept, active, broadcast, command, is_command, lich_apply_loaded, lich_apply_version,
    lich_chat_player, lich_enable_object, lich_entity_type, lich_erase_object, lich_follow_speed,
    lich_forget_player, lich_message_graph, lich_online_level, lich_receive_chat, lich_route_level,
    lich_send_build, lich_send_chat, lich_sender, lich_test_log, lich_waiting, local, queue,
    receive_scale, restore, revive, target,
};
pub(super) use crate::online::online::{
    online_is_hosting as hosting, online_session_started as started,
};

const EVERYONE: i32 = -1;
const DROPPED: i32 = -2;
fn checked(id: i32) -> Option<(Raw, Raw)> {
    let local = resolve(id);
    if original(local) != id {
        return None;
    }
    unsafe {
        let scene = lich_message_graph();
        if scene.is_null() {
            return None;
        }
        let obj = object(scene, local);
        (!obj.is_null()).then_some((scene, obj))
    }
}
fn clean(msg: &[u8]) -> Vec<u8> {
    msg.iter()
        .take(200)
        .map(|&b| if b < 32 || b == 127 { b' ' } else { b })
        .collect()
}
fn chat(net: Raw, entry: &mut Text, peer: u8) {
    entry.assign(&clean(entry.bytes()));
    unsafe {
        if !active(net) {
            return;
        }
        if !hosting(net) {
            lich_receive_chat(net, read_ptr(entry));
            return;
        }
        let session = lich_message_session(net);
        if session.is_null() {
            return;
        }
        let name = lich_chat_player(session, peer).cast::<Text>();
        if name.is_null() {
            return;
        }
        // Command processing may invalidate the session's player map.
        let msg = [(*name).bytes(), b": ", entry.bytes()].concat();
        let cmd = is_command(read_ptr(entry));
        if cmd {
            command(peer.into(), read_ptr(entry))
        }
        Text::temporary(&msg, |line| {
            if cmd {
                lich_send_chat(net, read_ptr(line))
            } else {
                broadcast(net, read_ptr(line))
            }
        });
    }
}

#[derive(Debug, PartialEq)]
enum LevelRoute<'a> {
    Request(&'a [u8]),
    Level(&'a [u8]),
    Reset(&'a [u8]),
    Speed(f32),
    Revive,
    Heal(i32, bool, f32),
    Refuse,
}
fn route(host: bool, peer: u8, msg: &[u8]) -> LevelRoute<'_> {
    use LevelRoute::*;
    if host {
        return msg.strip_prefix(b"ohr ").map_or(Refuse, Request);
    }
    if let Some(data) = msg.strip_prefix(b"ohg speed ") {
        let Some(scale) = std::str::from_utf8(data)
            .ok()
            .and_then(|s| s.trim().parse::<f32>().ok())
            .filter(|n| n.is_finite())
        else {
            return Refuse;
        };
        return Speed(scale);
    }
    if msg.starts_with(b"ohg revive ") {
        return if peer == 0 { Revive } else { Refuse };
    }
    if let Some(data) = msg.strip_prefix(b"ohg heal ") {
        if peer != 0 {
            return Refuse;
        }
        let Ok(text) = std::str::from_utf8(data) else {
            return Refuse;
        };
        let mut fields = text.split_ascii_whitespace();
        let Some(id) = fields
            .next()
            .and_then(|s| s.parse().ok())
            .filter(|&n| n >= 0)
        else {
            return Refuse;
        };
        let phase = match fields.next() {
            Some("0") => false,
            Some("1") => true,
            _ => return Refuse,
        };
        let fraction = fields
            .next()
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(1.);
        return if fraction.is_finite() {
            Heal(id, phase, fraction)
        } else {
            Refuse
        };
    }
    if msg.starts_with(b"ohl ") {
        return Level(msg);
    }
    if !msg.contains(&b' ') && msg.windows(5).any(|s| s == b"reset") {
        return Reset(msg);
    }
    Refuse
}
fn deliver(net: Raw, text: &Text, peer: u8) {
    use LevelRoute::*;
    unsafe {
        let graph = lich_message_graph();
        if graph.is_null() {
            return;
        }
        let send = |body: &[u8], translate, prefix: &[u8]| {
            lich_route_level(
                net,
                graph,
                body.as_ptr().cast_mut().cast(),
                body.len() as u64,
                translate,
                prefix.as_ptr().cast_mut().cast(),
                prefix.len() as u64,
            )
        };
        match route(hosting(net), peer, text.bytes()) {
            Request(body) => send(body, true, format!("ohr {peer} ").as_bytes()),
            Level(body) => send(body, true, b""),
            Reset(body) => send(body, false, b""),
            Speed(value) => lich_follow_speed(value),
            Revive => revive(net, read_ptr(text)),
            Heal(id, phase, fraction) => restore(net, id, phase, fraction),
            Refuse => {}
        }
    }
}
#[repr(transparent)]
struct CurrentLevel(Text);
impl Wire for CurrentLevel {
    unsafe fn init(&mut self) {
        unsafe { self.0.init() };
        unsafe {
            let level = lich_online_level(lich_message_online()).cast::<crate::EngineText>();
            self.0.assign((*level).bytes());
        }
    }
    fn destroy(&mut self) {
        self.0.destroy()
    }
    fn write(&self, o: &mut Writer, k: &CStr) {
        self.0.write(o, k)
    }
    fn read(&mut self, r: &Reader<'_>, k: &CStr) {
        self.0.read(r, k)
    }
}

#[repr(C)]
struct Empty;
impl Wire for Empty {
    fn write(&self, _: &mut Writer, _: &CStr) {}
    fn read(&mut self, _: &Reader<'_>, _: &CStr) {}
}
#[repr(C)]
struct Scaling {
    unit: i32,
    vitality: f32,
    damage: f32,
    armor: f32,
    ai: f32,
    base: f32,
    regions: i32,
    ranks: u8,
    archetype: u8, // 0 fixed, 1..4 Casual through Insane
    drills: u16,
}
impl Default for Scaling {
    fn default() -> Self {
        Self {
            unit: -1,
            vitality: 1.,
            damage: 1.,
            armor: 1.,
            ai: 0.,
            base: -1.,
            regions: -1,
            ranks: 0,
            archetype: 0,
            drills: 0,
        }
    }
}
impl Wire for Scaling {
    fn write(&self, o: &mut Writer, _: &CStr) {
        o.set(c"c", self.unit);
        o.set(c"v", self.vitality);
        o.set(c"d", self.damage);
        o.set(c"r", self.armor);
        o.set(c"a", self.ai);
        o.set(c"m", self.regions);
        o.set(c"b", self.base);
        if self.archetype != 0 {
            o.set(c"p", self.archetype);
        }
        if self.drills != 0 {
            o.set(c"i", self.drills);
        }
        if self.ranks != 0 {
            o.set(c"t", self.ranks);
        }
    }
    fn read(&mut self, r: &Reader<'_>, _: &CStr) {
        self.unit = r.get(c"c").unwrap_or(-1);
        self.vitality = r.get(c"v").unwrap_or(1.);
        self.damage = r.get(c"d").unwrap_or(1.);
        self.armor = r.get(c"r").unwrap_or(1.);
        self.ai = r.get(c"a").unwrap_or(0.);
        self.regions = r.get(c"m").unwrap_or(-1);
        self.base = r.get(c"b").unwrap_or(-1.);
        self.ranks = r.get(c"t").unwrap_or_default();
        self.drills = r.get(c"i").unwrap_or_default();
        self.archetype = r.get(c"p").unwrap_or_default();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn peer_and_host_level_channels_are_disjoint() {
        use LevelRoute::*;
        assert_eq!(route(true, 42, b"ohr hello"), Request(b"hello"));
        assert_eq!(route(false, 0, b"ohl hi"), Level(b"ohl hi"));
        assert_eq!(route(false, 0, b"ohg heal 23 1"), Heal(23, true, 1.));
        assert_eq!(
            route(false, 0, b"ohg heal 23 0 0.25"),
            Heal(23, false, 0.25)
        );
        assert_eq!(route(false, 0, b"reset"), Reset(b"reset"));
        assert_eq!(route(false, 0, b"ohg revive 1 3 4 5"), Revive);
        assert_eq!(route(false, 1, b"ohg revive 1 3 4 5"), Refuse);
        assert_eq!(route(true, 1, b"ohg revive 1 3 4 5"), Refuse);
        for text in [
            "reset",
            "ohl hi",
            "ohg heal 23 1",
            "ohg speed 2",
            "reset_level",
            "go_to_main_menu",
        ] {
            assert_eq!(route(true, 1, text.as_bytes()), Refuse)
        }
        for text in [
            "ohr hi",
            "ohg heal 23 1 0.25",
            "ohg speed nan",
            "loadlevel x",
            "go_to_main_menu",
        ] {
            assert_eq!(route(false, 1, text.as_bytes()), Refuse)
        }
    }
    #[test]
    fn sanitize_chat_bytes_before_routing() {
        assert_eq!(clean(b"one\t\ntwo\x7f"), b"one  two ");
        assert_eq!(clean(&[b'a'; 203]).len(), 200);
    }
}

message!(TestMessage,40,0,{message:Text=Text::default()=>c"message"});
pub(in crate::online::message) unsafe fn full_test_message(slot: Raw, message: &Text) {
    let m = unsafe { &mut *TestMessage::new_at(slot.cast()) };
    m.message.assign(message.bytes());
}

lifecycle!(TestMessage, execute_test);
fn execute_test(_reference: Raw, m: &mut TestMessage, _peer: u8) {
    unsafe { lich_test_log(read_ptr(&m.message)) }
}
message!(ChatEntryMessage,40,1,{entry:Text=Text::default()=>c"entry"});
pub(in crate::online::message) unsafe fn full_chat_entry_message(slot: Raw, entry: &Text) {
    let m = unsafe { &mut *ChatEntryMessage::new_at(slot.cast()) };
    m.entry.assign(entry.bytes());
}

lifecycle!(ChatEntryMessage, execute_chat_entry);
fn execute_chat_entry(_reference: Raw, m: &mut ChatEntryMessage, _peer: u8) {
    chat(unsafe { lich_message_online() }, &mut m.entry, _peer)
}
// Campaign progress is a complete snapshot. Late joiners need it before
// the script's next five-second broadcast. Other level messages are events
// (e.g. heal and reset), including requests relayed to the host. Keep their
// transient classification. Never let a received packet set persistence.
fn checkpoint_snapshot(message: &[u8]) -> bool {
    message
        .strip_prefix(b"ohl og_progress ")
        .and_then(|tail| tail.split(|c| *c == b' ').next())
        .is_some_and(|n| !n.is_empty() && n.iter().all(u8::is_ascii_digit))
}

#[test]
fn only_outgoing_progress_is_a_level_snapshot() {
    for data in [
        b"ohl og_progress 0".as_slice(),
        b"ohl og_progress 12 #5 8 1 #6 9 0",
    ] {
        assert!(checkpoint_snapshot(data));
    }
    for data in [
        b"ohr og_progress 6".as_slice(),
        b"reset",
        b"ohl og_heal",
        b"ohl og_progress ",
        b"ohl og_progress #7",
        b"ohl og_progress -1",
    ] {
        assert!(!checkpoint_snapshot(data));
    }
}

message!(SendLevelMessage,40,1,{msg:Text=Text::default()=>c"msg"});
pub(in crate::online::message) unsafe fn full_send_level_message(slot: Raw, msg: &Text) {
    let m = unsafe { &mut *SendLevelMessage::new_at(slot.cast()) };
    m.msg.assign(msg.bytes());
    if checkpoint_snapshot(m.msg.bytes()) {
        m.header.category = 2; // LEVEL_PERSISTENT, cleared on a level change
    }
}

lifecycle!(SendLevelMessage, execute_send_level);
fn execute_send_level(_reference: Raw, m: &mut SendLevelMessage, _peer: u8) {
    deliver(unsafe { lich_message_online() }, &m.msg, _peer)
}
message!(RemovePlayerState,12,1,{player:u32=0=>c"player_id"});
pub(in crate::online::message) unsafe fn full_remove_player_state(slot: Raw, player: u32) {
    let m = unsafe { &mut *RemovePlayerState::new_at(slot.cast()) };
    m.player = player;
}

lifecycle!(RemovePlayerState, execute_remove_player_state);
fn execute_remove_player_state(_reference: Raw, m: &mut RemovePlayerState, _peer: u8) {
    unsafe {
        let session = lich_message_session(lich_message_online());
        if !session.is_null() {
            lich_forget_player(session, m.player)
        }
    }
}
message!(RemoveObject,16,2,{id:i32=original(-1)=>c"id",kind:i32=0=>c"type"});
pub(in crate::online::message) unsafe fn full_remove_object(slot: Raw, id: i32, kind: i32) {
    let m = unsafe { &mut *RemoveObject::new_at(slot.cast()) };
    m.id = original(id);
    m.kind = kind;
}

lifecycle!(RemoveObject, execute_remove_object);
fn execute_remove_object(_reference: Raw, m: &mut RemoveObject, _peer: u8) {
    unsafe {
        if let Some((scene, obj)) = checked(m.id)
            && lich_entity_type(obj) == m.kind
        {
            lich_erase_object(scene, obj)
        }
    }
}
message!(SetObjectEnabledMessage,16,2,{id:i32=original(0)=>c"object_id",enabled:bool=true=>c"is_enabled"});
pub(in crate::online::message) unsafe fn full_set_object_enabled_message(
    slot: Raw,
    id: i32,
    enabled: bool,
) {
    let m = unsafe { &mut *SetObjectEnabledMessage::new_at(slot.cast()) };
    m.id = original(id);
    m.enabled = enabled;
}

lifecycle!(SetObjectEnabledMessage, execute_set_object_enabled);
fn execute_set_object_enabled(_reference: Raw, m: &mut SetObjectEnabledMessage, _peer: u8) {
    if let Some((_, obj)) = checked(m.id) {
        unsafe { lich_enable_object(obj, m.enabled) }
    }
}
message!(ScriptMessage,80,1,{to:i32=EVERYONE=>c"to",from:i32=0=>c"from",channel:Text=Text::default()=>c"ch",text:Text=Text::default()=>c"text"});
pub(in crate::online::message) unsafe fn full_script_message(
    slot: Raw,
    to: i32,
    from: i32,
    channel: &Text,
    text: &Text,
) {
    let m = unsafe { &mut *ScriptMessage::new_at(slot.cast()) };
    m.to = to;
    m.from = from;
    m.channel.assign(channel.bytes());
    m.text.assign(text.bytes());
}

lifecycle!(ScriptMessage, execute_script);
fn execute_script(_reference: Raw, m: &mut ScriptMessage, _peer: u8) {
    unsafe {
        let net = lich_message_online();
        if hosting(net) {
            m.from = lich_sender(net, _peer);
            if !accept(net, _peer, read_ptr(&m.channel), read_ptr(&m.text)) {
                m.to = DROPPED;
                return;
            }
            if m.to != EVERYONE && target(net, m.to) != local(net) {
                return;
            }
        }
        queue(net, m.from, read_ptr(&m.channel), read_ptr(&m.text))
    }
}
message!(CampaignScale,40,2,{scale:Scaling=Scaling::default()=>c""});
impl CampaignScale {
    pub(in crate::online::message) fn actor_id(&self) -> i32 {
        self.scale.unit
    }
}

pub(in crate::online::message) unsafe fn init_campaign_scale(slot: Raw) {
    unsafe {
        CampaignScale::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn full_campaign_scale(
    slot: Raw,
    unit: i32,
    vitality: f32,
    damage: f32,
    armor: f32,
    ai: f32,
    regions: i32,
    base: f32,
    ranks: u8,
    drills: u16,
    archetype: u8,
) {
    let m = unsafe { &mut *CampaignScale::new_at(slot.cast()) };
    m.scale = Scaling {
        unit,
        vitality,
        damage,
        armor,
        ai,
        regions,
        base,
        ranks,
        drills,
        archetype,
    };
}

lifecycle!(CampaignScale, execute_campaign_scale);
fn execute_campaign_scale(_reference: Raw, m: &mut CampaignScale, _peer: u8) {
    unsafe {
        let net = lich_message_online();
        let s = &m.scale;
        if !hosting(net) {
            receive_scale(
                net,
                s.unit,
                s.vitality,
                s.damage,
                s.armor,
                s.ai,
                s.regions,
                s.base,
                s.ranks,
                s.drills,
                s.archetype,
            )
        }
    }
}
message!(PCSBuildVersionRequestMessage,8,0,{empty:Empty=Empty=>c""});
pub(in crate::online::message) unsafe fn full_pcs_build_version_request_message(slot: Raw) {
    unsafe {
        PCSBuildVersionRequestMessage::new_at(slot.cast());
    }
}

lifecycle!(
    PCSBuildVersionRequestMessage,
    execute_pcs_build_version_request
);
fn execute_pcs_build_version_request(
    _reference: Raw,
    _m: &mut PCSBuildVersionRequestMessage,
    _peer: u8,
) {
    unsafe {
        let net = lich_message_online();
        let p = get_peer(net, _peer);
        if !p.is_null() {
            lich_send_build(net, p)
        }
    }
}
message!(PCSBuildVersionMessage,48,0,{build:i32=-1=>c"build_id",version:Text=Text::default()=>c"oo_version"});
pub(in crate::online::message) unsafe fn full_pcs_build_version_message(
    slot: Raw,
    build: i32,
    version: &Text,
) {
    let m = unsafe { &mut *PCSBuildVersionMessage::new_at(slot.cast()) };
    m.build = build;
    m.version.assign(version.bytes());
}

lifecycle!(PCSBuildVersionMessage, execute_pcs_build_version);
fn execute_pcs_build_version(_reference: Raw, m: &mut PCSBuildVersionMessage, _peer: u8) {
    unsafe {
        let net = lich_message_online();
        if hosting(net) {
            let session = lich_message_session(net);
            if !session.is_null() {
                lich_apply_version(session, _peer, write_ptr(m))
            }
        }
    }
}
message!(PCSLoadingCompletedMessage,40,0,{level:CurrentLevel=CurrentLevel(Text::default())=>c"level_name"});
pub(in crate::online::message) unsafe fn full_pcs_loading_completed_message(slot: Raw) {
    unsafe {
        PCSLoadingCompletedMessage::new_at(slot.cast());
    }
}

lifecycle!(PCSLoadingCompletedMessage, execute_pcs_loading_completed);
fn execute_pcs_loading_completed(_reference: Raw, m: &mut PCSLoadingCompletedMessage, _peer: u8) {
    unsafe {
        let net = lich_message_online();
        if lich_waiting(net) {
            return;
        }
        if !hosting(net) {
            started(net, true);
            return;
        }
        let session = lich_message_session(net);
        if !session.is_null()
            && (*lich_online_level(net).cast::<Text>()).bytes() == m.level.0.bytes()
        {
            lich_apply_loaded(session, _peer, write_ptr(m))
        }
    }
}
