// Copyright 2022 Wolfire Games LLC. Combat protocol by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Native message table entry points. The game still allocates placement
//! storage and owns the Online singleton. Each message lists its fields in
//! wire order and supports both construction paths (send and receive).
use super::*;
use crate::online::message::receivers::{
    add_sample, avatar, drop_item, get_peer, hit, launch, lich_message_clock, lich_message_flag,
    lich_message_local, lich_message_online, lich_message_ping, lich_message_pong,
    lich_message_session, now_ms, owner, receive_lobby, request, result, rtt, unstick,
};
use std::mem::MaybeUninit;

#[repr(C)]
struct Base {
    reliable: bool,
    category: i32,
}

/// Pass a borrowed field to an engine operation that only reads it.
/// The translated engine uses the same address type for reads and writes.
fn read_ptr<T>(field: &T) -> Raw {
    from_ref(field).cast_mut().cast()
}
fn write_ptr<T>(field: &mut T) -> Raw {
    from_mut(field).cast()
}

// Strings use the shared in-place representation. Their inline pointer
// can refer into the surrounding message storage.
#[repr(transparent)]
pub(in crate::online::message) struct Text(crate::EngineText);
impl Default for Text {
    fn default() -> Self {
        Self(crate::EngineText::vacant())
    }
}

trait Wire {
    /// # Safety
    /// Construct once in stable storage. The field cannot move or be
    /// released until destroy() has run at that same address.
    unsafe fn init(&mut self) {}
    fn destroy(&mut self) {}
    fn write(&self, object: &mut Writer, key: &CStr);
    fn read(&mut self, input: &Reader<'_>, key: &CStr);
}
impl<T: Field> Wire for T {
    fn write(&self, o: &mut Writer, k: &CStr) {
        o.set(k, *self);
    }
    fn read(&mut self, r: &Reader<'_>, k: &CStr) {
        *self = r.get(k).unwrap_or_default();
    }
}
impl Wire for Text {
    unsafe fn init(&mut self) {
        // The enclosing packet has reached its final address.
        unsafe {
            crate::EngineText::create(&raw mut self.0, &[]);
        }
    }
    fn destroy(&mut self) {
        self.0.retire()
    }
    fn write(&self, o: &mut Writer, k: &CStr) {
        o.text(k, self.bytes());
    }
    fn read(&mut self, r: &Reader<'_>, k: &CStr) {
        if let Some(data) = r.text(k) {
            self.assign(data);
        }
    }
}
impl<const N: usize> Wire for [f32; N] {
    fn write(&self, o: &mut Writer, k: &CStr) {
        o.floats(k, self);
    }
    fn read(&mut self, r: &Reader<'_>, k: &CStr) {
        // The native vector helper stops at the first missing component.
        let Some(list) = r.list(k) else {
            return;
        };
        let mut items = list.values();
        for dst in self {
            let value = items.next().and_then(f32::decode);
            *dst = value.unwrap_or_default();
            if value.is_none() {
                break;
            }
        }
    }
}
// Legacy clients omit the struck bone or the other actor in a hold.
// A missing ID is -1, never object zero.
#[repr(transparent)]
struct OptionalId<const OMIT: bool>(i32);
impl<const OMIT: bool> Wire for OptionalId<OMIT> {
    fn write(&self, o: &mut Writer, k: &CStr) {
        if !OMIT || self.0 != -1 {
            o.set(k, self.0);
        }
    }
    fn read(&mut self, r: &Reader<'_>, k: &CStr) {
        self.0 = r.get(k).unwrap_or(-1);
    }
}

macro_rules! message {
    ($name:ident,$size:literal,$category:literal, $fields:tt) => {
        message!($name, $size, $category, true, $fields);
    };
    ($name:ident,$size:literal,$category:literal, $reliable:literal, {$($field:ident : $ty:ty = $default:expr => $key:literal),+ $(,)?}) => {
        #[repr(C)]
        pub(in crate::online::message) struct $name { header:Base, $($field:$ty),+ }
        const _:() = assert!(size_of::<$name>()==$size);
        impl $name {
            unsafe fn new_at(mem:*mut Self) -> *mut Self {
                unsafe {
                    mem.write(Self{header:Base{reliable:$reliable,category:$category}, $($field:$default),+});
                    $((*mem).$field.init();)+
                }
                mem
            }
            fn destroy(&mut self){ $(self.$field.destroy();)+ }
            fn encode(&self) -> Writer {
                let mut o=Writer::object();
                $(self.$field.write(&mut o,$key);)+
                o
            }
            fn decode(&mut self, r:Reader<'_>) {
                $(self.$field.read(&r,$key);)+
            }
        }
    }
}
type V = [f32; 3];
message!(HitRequest,120,1,{
    attacker:i32=-1=>c"a", target:i32=-1=>c"t", kind:Text=Text::default()=>c"y",
    path:Text=Text::default()=>c"p", dir:V=[0.;3]=>c"d", pos:V=[0.;3]=>c"o",
    damage:f32=1.=>c"dm", knockback:f32=1.=>c"km", range:f32=0.=>c"r", source_ms:u32=0=>c"s"
});
message!(HitResult,56,1,{
    attacker:i32=-1=>c"a", target:i32=-1=>c"t", kind:Text=Text::default()=>c"y",
    result:i32=0=>c"r", request_ms:u32=0=>c"s"
});
message!(ItemLaunch,80,1,{
    item:i32=-1=>c"i", thrower:i32=-1=>c"t", pos:V=[0.;3]=>c"p", x:V=[0.;3]=>c"x",
    y:V=[0.;3]=>c"y", linear:V=[0.;3]=>c"v", angular:V=[0.;3]=>c"w", straight:bool=false=>c"s"
});
message!(ItemHit,184,1,{
    character:i32=-1=>c"c", item:i32=-1=>c"i", point:V=[0.;3]=>c"p",
    material:Text=Text::default()=>c"m", kind:i32=0=>c"t", velocity:V=[0.;3]=>c"v",
    start:V=[0.;3]=>c"ss", end:V=[0.;3]=>c"se", pos:V=[0.;3]=>c"sp",
    x:V=[0.;3]=>c"sx", y:V=[0.;3]=>c"sy", bone:OptionalId<false>=OptionalId(-1)=>c"b",
    rel_pos:V=[0.;3]=>c"rp", rel_x:V=[0.;3]=>c"rx", rel_y:V=[0.;3]=>c"ry"
});
message!(AvatarCharacter,48,2,{ character:i32=-1=>c"c", path:Text=Text::default()=>c"p" });
impl AvatarCharacter {
    pub(in crate::online::message) fn actor_id(&self) -> i32 {
        self.character
    }
}

message!(ItemDrop,16,1,{ character:i32=-1=>c"c", item:i32=-1=>c"i" });
message!(ItemUnstick,16,1,{ character:i32=-1=>c"c", item:i32=-1=>c"i" });
message!(OwnerOverride,28,1,{
    character:i32=-1=>c"c", player:i32=0=>c"o", active:bool=false=>c"a",
    seconds:f32=0.=>c"s", actor:OptionalId<true>=OptionalId(-1)=>c"ch"
});
message!(TimedSlowMotion,20,1,{
    scale:f32=0.=>c"tts", duration:f32=0.=>c"hl", delay:f32=0.=>c"d"
});

// Every field type lives in Rust. Attach the dispatch implementation to
// the body type rather than manufacturing five ABI symbol names per packet.
macro_rules! lifecycle {
    ($ty:ident, $execute:ident) => {
        impl crate::online::message::handler::Payload for $ty {
            unsafe fn initialize(slot: *mut Self) {
                unsafe {
                    Self::new_at(slot);
                }
            }
            fn retire(&mut self) {
                self.destroy();
            }
            fn serialize(&self) -> Writer {
                self.encode()
            }
            fn deserialize(&mut self, data: Reader<'_>) {
                self.decode(data);
            }
            fn dispatch(&mut self, reference: Raw, peer: u8) {
                $execute(reference, self, peer)
            }
        }
    };
}
pub(in crate::online::message) unsafe fn init_hit_request(slot: Raw) {
    unsafe {
        HitRequest::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn new_hit_request(
    slot: Raw,
    attacker: i32,
    target: i32,
    kind: &Text,
    path: &Text,
    dir: Vec3,
    pos: Vec3,
    damage: f32,
    knockback: f32,
    range: f32,
) {
    let msg = unsafe { &mut *HitRequest::new_at(slot.cast()) };
    msg.attacker = attacker;
    msg.target = target;
    msg.kind.assign(kind.bytes());
    msg.path.assign(path.bytes());
    msg.dir = [dir.0, dir.1, dir.2];
    msg.pos = [pos.0, pos.1, pos.2];
    msg.damage = damage;
    msg.knockback = knockback;
    msg.range = range;
}
lifecycle!(HitRequest, execute_hit_request);
fn execute_hit_request(reference: Raw, msg: *mut HitRequest, peer: u8) {
    unsafe { request(lich_message_online(), reference, msg.cast(), peer) };
}

pub(in crate::online::message) unsafe fn init_hit_result(slot: Raw) {
    unsafe {
        HitResult::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn new_hit_result(
    slot: Raw,
    attacker: i32,
    target: i32,
    kind: &Text,
    result: i32,
    request_ms: u32,
) {
    let msg = unsafe { &mut *HitResult::new_at(slot.cast()) };
    msg.attacker = attacker;
    msg.target = target;
    msg.kind.assign(kind.bytes());
    msg.result = result;
    msg.request_ms = request_ms;
}
lifecycle!(HitResult, execute_hit_result);
fn execute_hit_result(reference: Raw, msg: *mut HitResult, peer: u8) {
    unsafe { result(lich_message_online(), reference, msg.cast(), peer) };
}

pub(in crate::online::message) unsafe fn init_item_launch(slot: Raw) {
    unsafe {
        ItemLaunch::new_at(slot.cast());
    }
}
lifecycle!(ItemLaunch, execute_item_launch);
fn execute_item_launch(_reference: Raw, msg: *mut ItemLaunch, peer: u8) {
    unsafe { launch(lich_message_online(), msg.cast(), peer) };
}

pub(in crate::online::message) unsafe fn init_item_hit(slot: Raw) {
    unsafe {
        ItemHit::new_at(slot.cast());
    }
}
lifecycle!(ItemHit, execute_item_hit);
fn execute_item_hit(_reference: Raw, msg: *mut ItemHit, _peer: u8) {
    unsafe { hit(lich_message_online(), msg.cast()) };
}

pub(in crate::online::message) unsafe fn init_avatar_character(slot: Raw) {
    unsafe {
        AvatarCharacter::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn new_avatar_character(
    slot: Raw,
    character: i32,
    path: &Text,
) {
    let msg = unsafe { &mut *AvatarCharacter::new_at(slot.cast()) };
    msg.character = character;
    msg.path.assign(path.bytes());
}
lifecycle!(AvatarCharacter, execute_avatar_character);
fn execute_avatar_character(_reference: Raw, msg: &AvatarCharacter, peer: u8) {
    unsafe {
        avatar(
            lich_message_online(),
            msg.character,
            read_ptr(&msg.path),
            peer,
        )
    };
}

pub(in crate::online::message) unsafe fn init_item_drop(slot: Raw) {
    unsafe {
        ItemDrop::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn new_item_drop(slot: Raw, character: i32, item: i32) {
    let msg = unsafe { &mut *ItemDrop::new_at(slot.cast()) };
    msg.character = character;
    msg.item = item;
}
lifecycle!(ItemDrop, execute_item_drop);
fn execute_item_drop(_reference: Raw, msg: &ItemDrop, _peer: u8) {
    unsafe { drop_item(lich_message_online(), msg.character, msg.item) };
}

pub(in crate::online::message) unsafe fn init_item_unstick(slot: Raw) {
    unsafe {
        ItemUnstick::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn new_item_unstick(slot: Raw, character: i32, item: i32) {
    let msg = unsafe { &mut *ItemUnstick::new_at(slot.cast()) };
    msg.character = character;
    msg.item = item;
}
lifecycle!(ItemUnstick, execute_item_unstick);
fn execute_item_unstick(reference: Raw, msg: &ItemUnstick, peer: u8) {
    unsafe {
        unstick(
            lich_message_online(),
            reference,
            msg.character,
            msg.item,
            peer,
        )
    };
}

pub(in crate::online::message) unsafe fn init_owner_override(slot: Raw) {
    unsafe {
        OwnerOverride::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn new_owner_override(
    slot: Raw,
    character: i32,
    player: i32,
    active: bool,
    seconds: f32,
) {
    let msg = unsafe { &mut *OwnerOverride::new_at(slot.cast()) };
    msg.character = character;
    msg.player = player;
    msg.active = active;
    msg.seconds = seconds;
}
lifecycle!(OwnerOverride, execute_owner_override);
fn execute_owner_override(_reference: Raw, msg: &OwnerOverride, peer: u8) {
    unsafe {
        owner(
            lich_message_online(),
            msg.character,
            msg.player as u32,
            msg.active,
            msg.seconds,
            peer,
            msg.actor.0,
        )
    };
}

pub(in crate::online::message) unsafe fn new_timed_slow_motion(
    slot: Raw,
    scale: f32,
    duration: f32,
    delay: f32,
) {
    let msg = unsafe { &mut *TimedSlowMotion::new_at(slot.cast()) };
    msg.scale = scale;
    msg.duration = duration;
    msg.delay = delay;
}
lifecycle!(TimedSlowMotion, execute_timed_slow_motion);
fn execute_timed_slow_motion(_reference: Raw, _msg: *mut TimedSlowMotion, _peer: u8) {
    // Timed cinematics are local to a sole human. Ignore legacy requests.
}

// Session messages are transient. The receiver holds connected_peers_lock
// while executing Ping/Pong. Never retain a peer or clock across calls.

message!(Ping, 24, 0, { id: u32 = u32::MAX => c"id", sent: f64 = 0. => c"t0" });
message!(Pong, 32, 0, {
    id: u32 = u32::MAX => c"id", sent: f64 = 0. => c"t0", reply: f64 = 0. => c"t1"
});
message!(LobbyControl, 40, 0, { payload: Text = Text::default() => c"lobby" });
message!(HostSessionFlag, 16, 0, { flag: u32 = 0 => c"f", value: bool = false => c"v" });
message!(AssignPlayer, 12, 0, { player: u32 = 0 => c"player_id" });

fn execute_ping(_reference: Raw, msg: &Ping, from: u8) {
    unsafe {
        let online = lich_message_online();
        let peer = get_peer(online, from);
        if !peer.is_null() {
            lich_message_pong(online, peer, msg.id, msg.sent, now_ms());
        }
    }
}

fn execute_pong(_reference: Raw, msg: &Pong, from: u8) {
    unsafe {
        let online = lich_message_online();
        let arrival = now_ms();
        let peer = get_peer(online, from);
        if !peer.is_null() && msg.sent > 0. {
            let clock = lich_message_clock(peer);
            add_sample(clock, msg.sent, msg.reply, arrival);
            *lich_message_ping(peer) = (rtt(clock) / 1000.) as f32;
        }
    }
}
fn execute_control(_reference: Raw, msg: &LobbyControl, from: u8) {
    unsafe {
        if msg.payload.bytes().len() <= (1 << 20) {
            receive_lobby(lich_message_online(), from, read_ptr(&msg.payload));
        }
    }
}
fn execute_flag(_reference: Raw, msg: &HostSessionFlag, _from: u8) {
    unsafe {
        let online = lich_message_online();
        if !online.is_null() {
            let session = lich_message_session(online);
            if !session.is_null() {
                lich_message_flag(session, msg.flag, msg.value);
            }
        }
    }
}
fn execute_assignment(_reference: Raw, msg: &AssignPlayer, _from: u8) {
    unsafe {
        let session = lich_message_session(lich_message_online());
        if !session.is_null() {
            *lich_message_local(session) = msg.player;
        }
    }
}
pub(in crate::online::message) unsafe fn new_ping(slot: Raw, id: u32, sent: f64) {
    let msg = unsafe { &mut *Ping::new_at(slot.cast()) };
    msg.id = id;
    msg.sent = sent;
}
lifecycle!(Ping, execute_ping);
pub(in crate::online::message) unsafe fn new_pong(slot: Raw, id: u32, sent: f64, reply: f64) {
    let msg = unsafe { &mut *Pong::new_at(slot.cast()) };
    msg.id = id;
    msg.sent = sent;
    msg.reply = reply;
}
lifecycle!(Pong, execute_pong);
pub(in crate::online::message) unsafe fn new_host_session_flag(slot: Raw, flag: u32, value: bool) {
    let msg = unsafe { &mut *HostSessionFlag::new_at(slot.cast()) };
    msg.flag = flag;
    msg.value = value;
}
lifecycle!(HostSessionFlag, execute_flag);
pub(in crate::online::message) unsafe fn new_lobby_control(slot: Raw, payload: &Text) {
    let msg = unsafe { &mut *LobbyControl::new_at(slot.cast()) };
    msg.payload.assign(payload.bytes());
}
lifecycle!(LobbyControl, execute_control);
pub(in crate::online::message) unsafe fn new_assign_player(slot: Raw, player: u32) {
    let msg = unsafe { &mut *AssignPlayer::new_at(slot.cast()) };
    msg.player = player;
}
lifecycle!(AssignPlayer, execute_assignment);

#[path = "sound_messages.rs"]
pub(in crate::online::message) mod sound_messages;

impl Text {
    fn bytes(&self) -> &[u8] {
        self.0.bytes()
    }
    fn assign(&mut self, bytes: &[u8]) {
        self.0.set(bytes)
    }
    fn temporary<T>(bytes: &[u8], run: impl FnOnce(&Text) -> T) -> T {
        Self::with_storage(|text| {
            text.assign(bytes);
            run(text)
        })
    }
    fn with_storage<T>(run: impl FnOnce(&mut Text) -> T) -> T {
        struct Scoped<'a>(&'a mut Text);
        impl Drop for Scoped<'_> {
            fn drop(&mut self) {
                self.0.destroy();
            }
        }
        let mut text = Text::default();
        // SAFETY: the guard exclusively borrows the slot and destroys its
        // contents at the original address, even on early return or panic.
        unsafe { text.init() };
        let guard = Scoped(&mut text);
        run(guard.0)
    }
}

#[path = "session_messages.rs"]
pub(in crate::online::message) mod session_messages;

#[path = "object_messages.rs"]
pub(in crate::online::message) mod object_messages;

#[path = "param_messages.rs"]
pub(in crate::online::message) mod param_messages;

#[path = "data_messages.rs"]
pub(in crate::online::message) mod data_messages;

#[path = "membership_messages.rs"]
pub(in crate::online::message) mod membership_messages;

#[path = "edit_messages.rs"]
pub(in crate::online::message) mod edit_messages;

pub(in crate::online::message) type PCSAssignPlayerID = AssignPlayer;

#[test]
fn inline_and_heap_packet_text_recycle_in_place() {
    let empty = Text::default();
    assert!(empty.bytes().is_empty());
    Text::with_storage(|text| {
        for n in [0, 1, 15, 16, 4096, 15, 0] {
            let value = vec![0x7f; n];
            text.assign(&value);
            assert_eq!(text.bytes(), value);
        }
        text.destroy();
        assert_eq!(text.bytes(), b"");
        // The same slot is still borrowed for the whole closure.
        unsafe { text.init() };
        text.assign(b"x\0y");
        assert_eq!(text.bytes(), b"x\0y");
    });
}
