// Copyright Overgrowth Online contributors. Apache-2.0.
//! Live build-mode updates. Keep arbitrary map bytes separate from text.
//! Editor actions are queued until after the transport releases its locks.
use super::data_messages::Array;
use super::session_messages::{hosting, lich_sender};
use super::*;
use crate::online::message::receivers::{
    build_request, builder, chunk, enqueue, lich_edit_queue, presence, state,
};

#[repr(transparent)]
#[derive(Default)]
struct Binary(Text);
impl Wire for Binary {
    unsafe fn init(&mut self) {
        unsafe { self.0.init() }
    }
    fn destroy(&mut self) {
        self.0.destroy()
    }
    fn write(&self, o: &mut Writer, k: &CStr) {
        o.blob(k, self.0.bytes());
    }
    fn read(&mut self, r: &Reader<'_>, k: &CStr) {
        self.0.assign(r.blob(k).unwrap_or_default());
    }
}
#[repr(transparent)]
#[derive(Default)]
struct Ids<const N: i32>(Array<2>);
impl<const N: i32> Wire for Ids<N> {
    unsafe fn init(&mut self) {
        unsafe { self.0.init() }
    }
    fn destroy(&mut self) {
        self.0.destroy()
    }
    fn write(&self, o: &mut Writer, key: &CStr) {
        self.0.write(o, key)
    }
    fn read(&mut self, r: &Reader<'_>, key: &CStr) {
        let mut bytes = vec![];
        if let Some(list) = r.list(key) {
            for id in list.values().take(N as usize).filter_map(i32::decode) {
                bytes.extend(id.to_ne_bytes());
            }
        }
        self.0.put(&bytes);
    }
}

message!(EditBatch,48,1,{origin:i32=-1=>c"o",data:Binary=Binary::default()=>c"b"});
pub(in crate::online::message) unsafe fn full_edit_batch(slot: Raw, origin: i32, blob: &Text) {
    let m = unsafe { &mut *EditBatch::new_at(slot.cast()) };
    m.origin = origin;
    m.data.0.assign(blob.bytes());
}
lifecycle!(EditBatch, execute_edit_batch);
fn execute_edit_batch(_reference: Raw, m: &mut EditBatch, _peer: u8) {
    unsafe {
        let net = lich_message_online();
        let origin = if hosting(net) {
            lich_sender(net, _peer)
        } else {
            m.origin
        };
        enqueue(
            lich_edit_queue(net),
            origin,
            _peer.into(),
            read_ptr(&m.data.0),
        )
    }
}

message!(BuildStateMessage,56,1,{building:bool=false=>c"on",players:Ids<64>=Ids::default()=>c"who",saved:OptionalId<false>=OptionalId(-1)=>c"sv",auto:OptionalId<false>=OptionalId(-1)=>c"as",pending:i32=0=>c"un",frozen:bool=false=>c"fz"});
pub(in crate::online::message) unsafe fn full_build_state_message(
    slot: Raw,
    building: bool,
    players: &Array<2>,
    saved: i32,
    auto: i32,
    pending: i32,
    frozen: bool,
) {
    let m = unsafe { &mut *BuildStateMessage::new_at(slot.cast()) };
    m.building = building;
    m.players.0.put(players.data());
    m.saved.0 = saved;
    m.auto.0 = auto;
    m.pending = pending;
    m.frozen = frozen;
}
lifecycle!(BuildStateMessage, execute_build_state_message);
fn execute_build_state_message(_reference: Raw, m: &mut BuildStateMessage, _peer: u8) {
    unsafe {
        let net = lich_message_online();
        state(
            net,
            m.building,
            read_ptr(&m.players.0),
            m.saved.0,
            m.auto.0,
            m.pending,
            m.frozen,
        )
    }
}

message!(BuilderPresence,56,1,{player:i32=-1=>c"p",camera:V=[0.;3]=>c"c",editing:bool=false=>c"e",selection:Ids<4096>=Ids::default()=>c"s"});
pub(in crate::online::message) unsafe fn full_builder_presence(
    slot: Raw,
    player: i32,
    camera: &V,
    editing: bool,
    selection: &Array<2>,
) {
    let m = unsafe { &mut *BuilderPresence::new_at(slot.cast()) };
    m.player = player;
    m.camera = *camera;
    m.editing = editing;
    m.selection.0.put(selection.data());
}
lifecycle!(BuilderPresence, execute_builder_presence);
fn execute_builder_presence(_reference: Raw, m: &mut BuilderPresence, _peer: u8) {
    unsafe {
        let net = lich_message_online();
        if hosting(net) {
            m.player = lich_sender(net, _peer);
            if !builder(net, m.player) {
                return;
            }
        }
        if m.camera.iter().all(|x| x.is_finite()) {
            presence(
                net,
                m.player,
                read_ptr(&m.camera),
                m.editing,
                read_ptr(&m.selection.0),
            )
        }
    }
}

message!(LevelFileChunk,80,0,{name:Text=Text::default()=>c"n",part:i32=0=>c"i",parts:i32=0=>c"c",bytes:Binary=Binary::default()=>c"b"});
pub(in crate::online::message) unsafe fn full_level_file_chunk(
    slot: Raw,
    name: &Text,
    part: i32,
    parts: i32,
    bytes: &Text,
) {
    let m = unsafe { &mut *LevelFileChunk::new_at(slot.cast()) };
    m.name.assign(name.bytes());
    m.part = part;
    m.parts = parts;
    m.bytes.0.assign(bytes.bytes());
}
lifecycle!(LevelFileChunk, execute_level_file_chunk);
fn execute_level_file_chunk(_reference: Raw, m: &mut LevelFileChunk, _peer: u8) {
    unsafe {
        let net = lich_message_online();
        if !hosting(net) {
            chunk(
                net,
                read_ptr(&m.name),
                m.part,
                m.parts,
                read_ptr(&m.bytes.0),
            )
        }
    }
}

message!(BuildRequest,12,1,{what:i32=0=>c"w"});
pub(in crate::online::message) unsafe fn full_build_request(slot: Raw, what: i32) {
    let m = unsafe { &mut *BuildRequest::new_at(slot.cast()) };
    m.what = what;
}
lifecycle!(BuildRequest, execute_build_request);
fn execute_build_request(_reference: Raw, m: &mut BuildRequest, _peer: u8) {
    unsafe {
        let net = lich_message_online();
        if hosting(net) {
            build_request(net, lich_sender(net, _peer), m.what)
        }
    }
}
