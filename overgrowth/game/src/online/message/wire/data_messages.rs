// Copyright 2022 Wolfire Games LLC and Overgrowth Online. Apache-2.0.
//! Variable-length script messages and cosmetic contact records.
use super::object_messages::{ACTOR, find};
use super::sound_messages::original;
use super::*;
use crate::online::message::receivers::{lich_actor_data, lich_cut_queue, lich_data_queue};
pub(in crate::online::message) use crate::view::buffers::WireArray as Array;

const MAX_DATA: usize = 1 << 20;
fn sane_size(n: i32, width: usize) -> Option<usize> {
    usize::try_from(n)
        .ok()
        .filter(|n| *n <= MAX_DATA && n.is_multiple_of(width))
}
impl<const KIND: i32> Wire for Array<KIND> {
    fn destroy(&mut self) {
        // Placement messages are recycled, so release the allocation here
        // as well as on ordinary Rust drop.
        *self = Self::default();
    }
    fn write(&self, o: &mut Writer, key: &CStr) {
        let b = self.data();
        if KIND == 2 {
            let mut list = Writer::list();
            for &word in b.as_chunks::<4>().0 {
                list.push(i32::from_ne_bytes(word));
            }
            o.group(key, &list);
        } else {
            o.blob(key, b);
        }
    }
    fn read(&mut self, r: &Reader<'_>, key: &CStr) {
        self.put(&[]);
        if KIND == 2 {
            let Some(list) = r.list(key) else { return };
            if list.count > 65536 {
                return;
            }
            let mut bytes = Vec::with_capacity(list.count * 4);
            for value in list.values() {
                let Some(n) = i32::decode(value) else {
                    return;
                };
                bytes.extend(n.to_ne_bytes());
            }
            self.put(&bytes);
        } else if let Some(bytes) = r.blob(key) {
            if sane_size(bytes.len() as i32, if KIND == 0 { 1 } else { 4 }).is_some() {
                self.put(bytes);
            }
        }
    }
}
#[test]
fn incomplete_words_and_invalid_counts_never_reach_storage() {
    assert_eq!(sane_size(0, 4), Some(0));
    assert_eq!(sane_size(25, 4), None);
    assert_eq!(sane_size(25, 1), Some(25));
    assert_eq!(sane_size(-1, 1), None);
    assert_eq!(sane_size(i32::MAX, 1), None);
}

message!(AngelscriptData,48,1,{state:u32=0=>c"s",data:Array<0>=Array::default()=>c"b",persistent:bool=false=>c"sync"});
pub(in crate::online::message) unsafe fn init_angelscript_data(slot: Raw) {
    unsafe {
        AngelscriptData::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn full_angelscript_data(
    slot: Raw,
    state: u32,
    data: &Array<0>,
    persistent: bool,
) {
    let m = unsafe { &mut *AngelscriptData::new_at(slot.cast()) };
    m.state = state;
    m.data.put(data.data());
    m.persistent = persistent;
}

lifecycle!(AngelscriptData, execute_angelscript_data);
fn execute_angelscript_data(_reference: Raw, m: &mut AngelscriptData, _peer: u8) {
    unsafe {
        let session = lich_message_session(lich_message_online());
        if !session.is_null() {
            lich_data_queue(session, m.state, read_ptr(&m.data), m.persistent)
        }
    }
}
message!(AngelscriptObjectData,40,1,{id:i32=-1=>c"id",state:u32=0=>c"s",data:Array<1>=Array::default()=>c"b"});
pub(in crate::online::message) unsafe fn init_angelscript_object_data(slot: Raw) {
    unsafe {
        AngelscriptObjectData::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn full_angelscript_object_data(
    slot: Raw,
    id: i32,
    state: u32,
    data: &Array<1>,
) {
    let m = unsafe { &mut *AngelscriptObjectData::new_at(slot.cast()) };
    m.id = original(id);
    m.state = state;
    m.data.put(data.data());
}

lifecycle!(AngelscriptObjectData, execute_angelscript_object_data);
fn execute_angelscript_object_data(_reference: Raw, m: &mut AngelscriptObjectData, _peer: u8) {
    if let Some(actor) = find(m.id, Some(ACTOR), Some(_peer)) {
        unsafe { lich_actor_data(actor, m.state, read_ptr(&m.data)) }
    }
}
message!(CutLine,120,1,{id:i32=-1=>c"id",
    a:V=[0.;3]=>c"p0",b:V=[0.;3]=>c"p1",c:V=[0.;3]=>c"p2",
    pos:V=[0.;3]=>c"pos",normal:V=[0.;3]=>c"n",dir:V=[0.;3]=>c"d",
    kind:i32=0=>c"t",depth:i32=0=>c"de",count:i32=0=>c"nh",hits:Array<2>=Array::default()=>c"hl"});
pub(in crate::online::message) unsafe fn init_cut_line(slot: Raw) {
    unsafe {
        CutLine::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn full_cut_line(
    slot: Raw,
    id: i32,
    points: &[V; 3],
    pos: &V,
    normal: &V,
    dir: &V,
    kind: i32,
    depth: i32,
    count: i32,
    hits: &Array<2>,
) {
    let m = unsafe { &mut *CutLine::new_at(slot.cast()) };
    m.id = original(id);
    [m.a, m.b, m.c] = *points;
    m.pos = *pos;
    m.normal = *normal;
    m.dir = *dir;
    m.kind = kind;
    m.depth = depth;
    m.count = count;
    m.hits.put(hits.data());
}

lifecycle!(CutLine, execute_cut_line);
fn execute_cut_line(_reference: Raw, m: &mut CutLine, _peer: u8) {
    if [m.a, m.b, m.c, m.pos, m.normal, m.dir]
        .iter()
        .flatten()
        .all(|v| v.is_finite())
        && let Some(actor) = find(m.id, Some(ACTOR), None)
    {
        unsafe { lich_cut_queue(actor, _reference) }
    }
}
