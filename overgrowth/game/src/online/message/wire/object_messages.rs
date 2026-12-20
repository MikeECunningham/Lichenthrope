// Copyright 2022 Wolfire Games LLC and Overgrowth Online. Apache-2.0.
//! Transforms and edits are checked before any object is modified. Incoming
//! references stay valid only for the lifetime of the dispatch callback.
use super::session_messages::{
    hosting, lich_enable_object, lich_entity_type, lich_message_graph, object,
};
use super::sound_messages::{original, resolve, safe};
use super::*;
use crate::online::message::receivers::{
    lich_create_entity, lich_edit_pose, lich_env_bounds, lich_env_matrix, lich_env_queue,
    lich_host_started, lich_item_matrix, lich_item_pose, lich_network_time, lich_note_preview,
    lich_paint_avatar, lich_palette_count, lich_parent, lich_queue_morph, lich_sync_physics,
    lich_world_id,
};
const ENV: i32 = 20;
pub(super) const ACTOR: i32 = 21;
const ITEM: i32 = 32;
type Mat = [f32; 16];
const UNIT: Mat = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];
#[repr(C)]
pub(in crate::online::message) struct Target {
    display: f32,
    modifier: f32,
    dirty: MaybeUninit<u8>,
    name: Text,
}
pub(super) use crate::online::online::{
    online_is_client as client, online_peer_may_change as allowed,
};

pub(super) fn find(common: i32, kind: Option<i32>, peer: Option<u8>) -> Option<Raw> {
    unsafe {
        let local = resolve(common);
        if peer.is_some_and(|p| !allowed(lich_message_online(), p, local)) {
            return None;
        }
        let graph = lich_message_graph();
        if graph.is_null() {
            return None;
        }
        let obj = object(graph, local);
        if obj.is_null() || kind.is_some_and(|k| k != lich_entity_type(obj)) {
            return None;
        }
        Some(obj)
    }
}
fn finite(v: &[f32]) -> bool {
    v.iter().all(|x| x.is_finite())
}
#[repr(transparent)]
struct Name([u8; 128]);
impl Name {
    fn store(&mut self, src: &[u8]) {
        let source = src.split(|&b| b == 0).next().unwrap_or_default();
        let n = source.len().min(self.0.len() - 1);
        self.0[..n].copy_from_slice(&source[..n]);
        self.0[n..].fill(0);
    }
}
impl Wire for Name {
    fn write(&self, o: &mut Writer, key: &CStr) {
        let len = self.0.iter().position(|b| *b == 0).unwrap_or(127);
        o.text(key, &self.0[..len]);
    }
    fn read(&mut self, r: &Reader<'_>, key: &CStr) {
        self.store(r.text(key).unwrap_or_default());
    }
}
#[repr(transparent)]
struct Flag(bool);
impl Wire for Flag {
    fn write(&self, o: &mut Writer, k: &CStr) {
        if self.0 {
            self.0.write(o, k);
        }
    }
    fn read(&mut self, r: &Reader<'_>, k: &CStr) {
        self.0.read(r, k);
    }
}
fn scene_edit(net: Raw, obj: Raw, position: &V, scale: &V, rotation: &[f32; 4]) {
    if !finite(position) || !finite(scale) || !finite(rotation) {
        return;
    }
    unsafe {
        lich_edit_pose(obj, read_ptr(position), read_ptr(scale), read_ptr(rotation));
        if lich_entity_type(obj) == ENV {
            lich_env_bounds(obj)
        }
        let mut root = obj;
        loop {
            let parent = lich_parent(root);
            if parent.is_null() {
                break;
            }
            root = parent;
        }
        lich_note_preview(net, lich_world_id(root));
    }
}

message!(EnvObjectUpdate,80,1,{id:i32=-1=>c"id",time:f32=0.=>c"ts",matrix:Mat=UNIT=>c"t"});
pub(in crate::online::message) unsafe fn init_env_object_update(slot: Raw) {
    unsafe {
        EnvObjectUpdate::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn full_env_object_update(slot: Raw, obj: Raw) {
    let m = unsafe { &mut *EnvObjectUpdate::new_at(slot.cast()) };
    unsafe {
        m.id = original(lich_world_id(obj));
        m.time = lich_network_time();
        lich_env_matrix(obj, write_ptr(&mut m.matrix));
    }
}

lifecycle!(EnvObjectUpdate, execute_env_object_update);
fn execute_env_object_update(_reference: Raw, m: &mut EnvObjectUpdate, _peer: u8) {
    if finite(&m.matrix)
        && unsafe { lich_host_started(lich_message_online()) }
        && let Some(obj) = find(m.id, Some(ENV), None)
    {
        unsafe { lich_env_queue(obj, _reference) }
    }
}
message!(ItemUpdate,80,1,false,{id:i32=-1=>c"id",time:f32=0.=>c"ts",matrix:Mat=UNIT=>c"t"});
pub(in crate::online::message) unsafe fn init_item_update(slot: Raw) {
    unsafe {
        ItemUpdate::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn full_item_update(slot: Raw, obj: Raw) {
    let m = unsafe { &mut *ItemUpdate::new_at(slot.cast()) };
    unsafe {
        m.id = original(lich_world_id(obj));
        m.time = lich_network_time();
        lich_item_matrix(obj, write_ptr(&mut m.matrix));
    }
}

lifecycle!(ItemUpdate, execute_item_update);
fn execute_item_update(_reference: Raw, m: &mut ItemUpdate, _peer: u8) {
    if (0.0..4_294_967.0).contains(&m.time)
        && finite(&m.matrix)
        && unsafe { client(lich_message_online()) }
        && let Some(obj) = find(m.id, Some(ITEM), None)
    {
        unsafe { lich_item_pose(obj, m.time, read_ptr(&m.matrix)) }
    }
}
message!(MorphTargetUpdate,148,1,false,{id:i32=-1=>c"o_id",display:f32=0.=>c"dw",modifier:f32=0.=>c"mw",name:Name=Name([0;128])=>c"n"});
pub(in crate::online::message) unsafe fn init_morph_target_update(slot: Raw) {
    unsafe {
        MorphTargetUpdate::new_at(slot.cast());
    }
}
pub(in crate::online::message) unsafe fn full_morph_target_update(
    slot: Raw,
    id: i32,
    data: &Target,
) {
    let m = unsafe { &mut *MorphTargetUpdate::new_at(slot.cast()) };
    m.id = original(id);
    m.display = data.display;
    m.modifier = data.modifier;
    m.name.store(data.name.bytes());
}

lifecycle!(MorphTargetUpdate, execute_morph_target_update);
fn execute_morph_target_update(_reference: Raw, m: &mut MorphTargetUpdate, _peer: u8) {
    if unsafe { lich_host_started(lich_message_online()) }
        && m.display.is_finite()
        && m.modifier.is_finite()
        && let Some(actor) = find(m.id, Some(ACTOR), None)
    {
        m.name.0[127] = 0;
        unsafe {
            lich_queue_morph(
                actor,
                m.name.0.as_ptr().cast_mut().cast(),
                m.display,
                m.modifier,
            )
        }
    }
}
message!(EditorTransformChange,52,1,{id:i32=original(0)=>c"id",pos:V=[0.;3]=>c"t",scale:V=[0.;3]=>c"s",rot:[f32;4]=[0.,0.,0.,1.]=>c"r"});
pub(in crate::online::message) unsafe fn full_editor_transform_change(
    slot: Raw,
    id: i32,
    pos: &V,
    scale: &V,
    rot: &[f32; 4],
) {
    let m = unsafe { &mut *EditorTransformChange::new_at(slot.cast()) };
    m.id = original(id);
    m.pos = *pos;
    m.scale = *scale;
    m.rot = *rot;
}

lifecycle!(EditorTransformChange, execute_editor_transform_change);
fn execute_editor_transform_change(_reference: Raw, m: &mut EditorTransformChange, _peer: u8) {
    if let Some(obj) = find(m.id, None, Some(_peer)) {
        scene_edit(
            unsafe { lich_message_online() },
            obj,
            &m.pos,
            &m.scale,
            &m.rot,
        )
    }
}
message!(SetAvatarPalette,28,2,{id:i32=original(0)=>c"id",color:V=[0.;3]=>c"color",channel:u8=0=>c"channel"});
pub(in crate::online::message) unsafe fn full_set_avatar_palette(
    slot: Raw,
    id: i32,
    color: &V,
    channel: u8,
) {
    let m = unsafe { &mut *SetAvatarPalette::new_at(slot.cast()) };
    m.id = original(id);
    m.color = *color;
    m.channel = channel;
}

lifecycle!(SetAvatarPalette, execute_set_avatar_palette);
fn execute_set_avatar_palette(_reference: Raw, m: &mut SetAvatarPalette, _peer: u8) {
    let channel = usize::from(m.channel);
    if finite(&m.color)
        && let Some(actor) = find(m.id, Some(ACTOR), Some(_peer))
        && channel < unsafe { lich_palette_count(actor) }
    {
        unsafe { lich_paint_avatar(actor, channel, read_ptr(&m.color)) }
    }
}
message!(CreateEntity,64,2,{path:Text=Text::default()=>c"path",pos:V=[0.;3]=>c"pos",id:i32=-1=>c"id",stripped:Flag=Flag(false)=>c"stripped_npc",staged:Flag=Flag(false)=>c"staged"});
pub(in crate::online::message) unsafe fn full_create_entity(
    slot: Raw,
    path: &Text,
    pos: &V,
    id: i32,
    stripped: bool,
    staged: bool,
) {
    let m = unsafe { &mut *CreateEntity::new_at(slot.cast()) };
    m.path.assign(path.bytes());
    m.pos = *pos;
    m.id = id;
    m.stripped.0 = stripped;
    m.staged.0 = staged;
}

lifecycle!(CreateEntity, execute_create_entity);
fn execute_create_entity(_reference: Raw, m: &mut CreateEntity, _peer: u8) {
    unsafe {
        let net = lich_message_online();
        if (m.stripped.0 || m.staged.0) && hosting(net) {
            return;
        }
        if !safe(&m.path) || !finite(&m.pos) {
            return;
        }
        let graph = lich_message_graph();
        if graph.is_null()
            || !lich_create_entity(
                graph,
                read_ptr(&m.path),
                read_ptr(&m.pos),
                m.id,
                m.stripped.0,
            )
            || !m.staged.0
        {
            return;
        }
        if let Some(obj) = find(m.id, None, None) {
            lich_enable_object(obj, false);
            if lich_entity_type(obj) == ITEM {
                lich_sync_physics(obj)
            }
        }
    }
}
