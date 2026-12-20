// Copyright 2022 Wolfire Games LLC and Overgrowth Online. Apache-2.0.
//! Replicated editor and actor script parameters.
use super::object_messages::allowed;
use super::session_messages::hosting;
use super::sound_messages::{original, resolve};
use super::*;
use crate::online::message::receivers::{
    lich_param_number, lich_param_string, parameters, refresh, remove, rename,
};

fn provenance(key: &[u8]) -> bool {
    key.starts_with(b"Campaign Weapon ")
        || key.starts_with(b"Campaign Scaling ")
        || matches!(
            key,
            b"Progression Issued Weapon"
                | b"Progression Issued To Slot"
                | b"Progression Replaced Weapon"
        )
}
fn edit(id: i32, peer: u8, gear: bool, mutate: impl FnOnce(Raw) -> bool) {
    unsafe {
        let net = lich_message_online();
        if gear && hosting(net) {
            return;
        }
        let local = resolve(id);
        if !allowed(net, peer, local) {
            return;
        }
        let params = parameters(net, local);
        // Refreshing a movement object's script parameters also resets its
        // knockout shields. Gear bookkeeping must never do that.
        if !params.is_null() && mutate(params) && !gear {
            refresh(net, local as u32)
        }
    }
}
#[repr(transparent)]
#[derive(Default)]
struct Editor(i32);
impl Wire for Editor {
    fn write(&self, o: &mut Writer, key: &CStr) {
        o.set(key, self.0 as u8);
    }
    fn read(&mut self, r: &Reader<'_>, key: &CStr) {
        self.0 = i32::from(r.get::<u8>(key).filter(|&n| n <= 7).unwrap_or_default());
    }
}
const FLOAT: i32 = 1;
const INT: i32 = 2;
#[repr(C)]
struct Number {
    kind: i32,
    editor: Editor,
    bits: u32,
}
impl Default for Number {
    fn default() -> Self {
        Self {
            kind: 4,
            editor: Editor::default(),
            bits: 0,
        }
    }
}
impl Wire for Number {
    fn write(&self, o: &mut Writer, key: &CStr) {
        o.set(c"type", self.kind as u8);
        match self.kind {
            FLOAT => {
                o.set(key, f32::from_bits(self.bits));
            }
            INT => {
                o.set(key, self.bits as i32);
            }
            _ => {}
        }
        self.editor.write(o, c"editor_type");
    }
    fn read(&mut self, r: &Reader<'_>, key: &CStr) {
        self.kind = i32::from(r.get::<u8>(c"type").unwrap_or(4));
        self.bits = match self.kind {
            FLOAT => r.get::<f32>(key).unwrap_or_default().to_bits(),
            INT => r.get::<i32>(key).unwrap_or_default() as u32,
            _ => 0,
        };
        self.editor.read(r, c"editor_type");
    }
}
#[test]
fn gear_bookkeeping_does_not_refresh_actor_parameters() {
    for key in [
        "Campaign Weapon Primary",
        "Campaign Scaling AI",
        "Progression Issued To Slot",
    ] {
        assert!(provenance(key.as_bytes()));
    }
    assert!(!provenance(b"Campaign Weaponry"));
}

message!(SPRemoveMessage,48,2,{id:i32=original(0)=>c"param_id",key:Text=Text::default()=>c"key_name"});
pub(in crate::online::message) unsafe fn full_sp_remove_message(slot: Raw, id: i32, key: &Text) {
    let m = unsafe { &mut *SPRemoveMessage::new_at(slot.cast()) };
    m.id = original(id);
    m.key.assign(key.bytes());
}

lifecycle!(SPRemoveMessage, execute_sp_remove);
fn execute_sp_remove(_reference: Raw, m: &mut SPRemoveMessage, _peer: u8) {
    edit(m.id, _peer, false, |params| {
        unsafe { remove(params, read_ptr(&m.key)) }
        true
    })
}
message!(SPRenameMessage,80,2,{id:i32=original(0)=>c"param_id",key:Text=Text::default()=>c"current_key_name",new:Text=Text::default()=>c"new_key_name"});
pub(in crate::online::message) unsafe fn full_sp_rename_message(
    slot: Raw,
    id: i32,
    key: &Text,
    new: &Text,
) {
    let m = unsafe { &mut *SPRenameMessage::new_at(slot.cast()) };
    m.id = original(id);
    m.key.assign(key.bytes());
    m.new.assign(new.bytes());
}

lifecycle!(SPRenameMessage, execute_sp_rename);
fn execute_sp_rename(_reference: Raw, m: &mut SPRenameMessage, _peer: u8) {
    edit(m.id, _peer, false, |params| unsafe {
        rename(params, read_ptr(&m.key), read_ptr(&m.new))
    })
}
message!(SPStringMessage,120,2,{id:i32=original(0)=>c"param_id",key:Text=Text::default()=>c"key_name",value:Text=Text::default()=>c"value",editor:Editor=Editor::default()=>c"editor_type",details:Text=Text::default()=>c"editor_details"});
pub(in crate::online::message) unsafe fn full_sp_string_message(
    slot: Raw,
    id: i32,
    key: &Text,
    value: &Text,
    editor: i32,
    details: &Text,
) {
    let m = unsafe { &mut *SPStringMessage::new_at(slot.cast()) };
    m.id = original(id);
    m.key.assign(key.bytes());
    m.value.assign(value.bytes());
    m.editor = Editor(editor);
    m.details.assign(details.bytes());
}

lifecycle!(SPStringMessage, execute_sp_string);
fn execute_sp_string(_reference: Raw, m: &mut SPStringMessage, _peer: u8) {
    edit(m.id, _peer, false, |params| {
        unsafe {
            lich_param_string(
                params,
                read_ptr(&m.key),
                read_ptr(&m.value),
                m.editor.0,
                read_ptr(&m.details),
            )
        }
        true
    })
}
message!(SPUnionMessage,96,2,{id:i32=original(0)=>c"param_id",key:Text=Text::default()=>c"key_name",value:Number=Number::default()=>c"value",details:Text=Text::default()=>c"editor_details"});
pub(in crate::online::message) unsafe fn init_i(
    slot: Raw,
    id: i32,
    key: &Text,
    value: i32,
    kind: i32,
    editor: i32,
    details: &Text,
) {
    let m = unsafe { &mut *SPUnionMessage::new_at(slot.cast()) };
    m.id = original(id);
    m.key.assign(key.bytes());
    m.value = Number {
        kind,
        editor: Editor(editor),
        bits: value as u32,
    };
    m.details.assign(details.bytes());
}
pub(in crate::online::message) unsafe fn init_f(
    slot: Raw,
    id: i32,
    key: &Text,
    value: f32,
    kind: i32,
    editor: i32,
    details: &Text,
) {
    let m = unsafe { &mut *SPUnionMessage::new_at(slot.cast()) };
    m.id = original(id);
    m.key.assign(key.bytes());
    m.value = Number {
        kind,
        editor: Editor(editor),
        bits: value.to_bits(),
    };
    m.details.assign(details.bytes());
}

lifecycle!(SPUnionMessage, execute_sp_union);
fn execute_sp_union(_reference: Raw, m: &SPUnionMessage, _peer: u8) {
    let v = &m.value;
    if !matches!(v.kind, FLOAT | INT) || (v.kind == FLOAT && !f32::from_bits(v.bits).is_finite()) {
        return;
    }
    edit(m.id, _peer, provenance(m.key.bytes()), |params| {
        unsafe {
            lich_param_number(
                params,
                read_ptr(&m.key),
                v.bits as i32,
                f32::from_bits(v.bits),
                v.kind == FLOAT,
                v.editor.0,
                read_ptr(&m.details),
            )
        }
        true
    })
}
