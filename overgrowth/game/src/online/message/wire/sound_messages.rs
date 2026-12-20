// Copyright 2022 Wolfire Games LLC and Overgrowth Online. Apache-2.0.
//! Positional, looped, material, voice and group audio. Use the same small
//! set of descriptors for every message. The mixer takes its own copy.
use super::*;
use crate::online::message::receivers::{
    handle, impact, lich_group_voice, lich_material_sound, lich_mixer, lich_play_clip, lich_proxy,
    lich_sound_object, lich_with_clip, lich_with_group, object_id, original_id, play_group, whoosh,
};
use crate::playback::{Group, Sound};

pub(super) fn safe(asset: &Text) -> bool {
    // The asset path is a borrowed in-place engine string, never modified.
    unsafe {
        crate::online::online_utility::online_utility_is_safe_asset_path(
            std::ptr::from_ref(asset).cast_mut().cast(),
        )
    }
}

pub(super) fn original(id: i32) -> i32 {
    unsafe { original_id(lich_message_online(), id) }
}
pub(super) fn resolve(id: i32) -> i32 {
    unsafe { object_id(lich_message_online(), id) }
}
const RELATIVE: u8 = 2;

#[repr(C)]
struct Cue {
    position: V,
    gain: f32,
    flags: u8,
    looping: bool,
    priority: u8,
}
impl Cue {
    fn at(pos: V) -> Self {
        Self {
            position: pos,
            gain: 1.,
            flags: 0,
            looping: false,
            priority: 4,
        }
    }
    fn relative() -> Self {
        Self {
            flags: RELATIVE,
            ..Self::at([0.; 3])
        }
    }
    fn gain(self, gain: f32) -> Self {
        Self { gain, ..self }
    }
    fn priority(self, n: i32) -> Self {
        Self {
            priority: n as u8,
            ..self
        }
    }
    fn looping(self) -> Self {
        Self {
            looping: true,
            ..self
        }
    }
    fn group(&self, path: &Text) {
        extern "C" fn play(cue: Raw, g: Raw) {
            let (cue, g) = unsafe { (&*cue.cast::<Cue>(), &mut *g.cast::<Group>()) };
            g.gain = cue.gain;
            g.priority = cue.priority;
            g.flags |= cue.flags;
            unsafe {
                let m = lich_mixer();
                play_group(
                    m,
                    read_ptr(&handle(m, c"Execute".as_ptr().cast_mut().cast())),
                    read_ptr(g),
                );
            }
        }
        unsafe {
            if safe(path) {
                lich_with_group(
                    read_ptr(path),
                    read_ptr(&self.position),
                    read_ptr(self),
                    play,
                )
            }
        }
    }
    fn clip(&self, path: &Text) {
        extern "C" fn play(cue: Raw, s: Raw) {
            let (cue, s) = unsafe { (&*cue.cast::<Cue>(), &mut *s.cast::<Sound>()) };
            s.position = cue.position;
            s.volume = cue.gain;
            s.looping = cue.looping;
            s.flags |= cue.flags;
            unsafe {
                let m = lich_mixer();
                lich_play_clip(
                    m,
                    handle(m, c"Execute".as_ptr().cast_mut().cast()),
                    read_ptr(s),
                );
            }
        }
        unsafe {
            if safe(path) {
                lich_with_clip(read_ptr(path), read_ptr(self), play)
            }
        }
    }
}

message!(AudioPlayGroupPriorityMessage,56,1,{path:Text=Text::default()=>c"path",pos:V=[0.;3]=>c"pos",priority:i32=0=>c"priority"});
pub(in crate::online::message) unsafe fn init_audio_play_group_priority_message(
    slot: Raw,
    path: &Text,
    pos: Vec3,
    priority: i32,
) {
    let m = unsafe { &mut *AudioPlayGroupPriorityMessage::new_at(slot.cast()) };
    m.path.assign(path.bytes());
    m.pos = [pos.0, pos.1, pos.2];
    m.priority = priority;
}

lifecycle!(
    AudioPlayGroupPriorityMessage,
    execute_audio_play_group_priority
);
fn execute_audio_play_group_priority(
    _reference: Raw,
    m: &AudioPlayGroupPriorityMessage,
    _peer: u8,
) {
    Cue::at(m.pos).priority(m.priority).group(&m.path);
}
message!(AudioPlaySoundGroupGainMessage,56,1,{path:Text=Text::default()=>c"path",pos:V=[0.;3]=>c"pos",gain:f32=0.=>c"gain"});
pub(in crate::online::message) unsafe fn init_audio_play_sound_group_gain_message(
    slot: Raw,
    path: &Text,
    pos: Vec3,
    gain: f32,
) {
    let m = unsafe { &mut *AudioPlaySoundGroupGainMessage::new_at(slot.cast()) };
    m.path.assign(path.bytes());
    m.pos = [pos.0, pos.1, pos.2];
    m.gain = gain;
}

lifecycle!(
    AudioPlaySoundGroupGainMessage,
    execute_audio_play_sound_group_gain
);
fn execute_audio_play_sound_group_gain(
    _reference: Raw,
    m: &AudioPlaySoundGroupGainMessage,
    _peer: u8,
) {
    Cue::at(m.pos).gain(m.gain).group(&m.path);
}
message!(AudioPlaySoundGroupMessage,56,1,{path:Text=Text::default()=>c"path",pos:V=[0.;3]=>c"pos"});
pub(in crate::online::message) unsafe fn init_audio_play_sound_group_message(
    slot: Raw,
    path: &Text,
    pos: Vec3,
) {
    let m = unsafe { &mut *AudioPlaySoundGroupMessage::new_at(slot.cast()) };
    m.path.assign(path.bytes());
    m.pos = [pos.0, pos.1, pos.2];
}

lifecycle!(AudioPlaySoundGroupMessage, execute_audio_play_sound_group);
fn execute_audio_play_sound_group(_reference: Raw, m: &AudioPlaySoundGroupMessage, _peer: u8) {
    Cue::at(m.pos).group(&m.path);
}
message!(AudioPlaySoundGroupRelativeGainMessage,48,1,{path:Text=Text::default()=>c"path",gain:f32=0.=>c"gain"});
pub(in crate::online::message) unsafe fn init_audio_play_sound_group_relative_gain_message(
    slot: Raw,
    path: &Text,
    gain: f32,
) {
    let m = unsafe { &mut *AudioPlaySoundGroupRelativeGainMessage::new_at(slot.cast()) };
    m.path.assign(path.bytes());
    m.gain = gain;
}

lifecycle!(
    AudioPlaySoundGroupRelativeGainMessage,
    execute_audio_play_sound_group_relative_gain
);
fn execute_audio_play_sound_group_relative_gain(
    _reference: Raw,
    m: &AudioPlaySoundGroupRelativeGainMessage,
    _peer: u8,
) {
    Cue::relative().gain(m.gain).group(&m.path);
}
message!(AudioPlaySoundGroupRelativeMessage,40,1,{path:Text=Text::default()=>c"path"});
pub(in crate::online::message) unsafe fn init_audio_play_sound_group_relative_message(
    slot: Raw,
    path: &Text,
) {
    let m = unsafe { &mut *AudioPlaySoundGroupRelativeMessage::new_at(slot.cast()) };
    m.path.assign(path.bytes());
}

lifecycle!(
    AudioPlaySoundGroupRelativeMessage,
    execute_audio_play_sound_group_relative
);
fn execute_audio_play_sound_group_relative(
    _reference: Raw,
    m: &AudioPlaySoundGroupRelativeMessage,
    _peer: u8,
) {
    Cue::relative().group(&m.path);
}
message!(AudioPlaySoundGroupVoiceMessage,48,1,{path:Text=Text::default()=>c"path",id:i32=original(0)=>c"id",delay:f32=0.=>c"delay"});
pub(in crate::online::message) unsafe fn init_audio_play_sound_group_voice_message(
    slot: Raw,
    path: &Text,
    id: i32,
    delay: f32,
) {
    let m = unsafe { &mut *AudioPlaySoundGroupVoiceMessage::new_at(slot.cast()) };
    m.path.assign(path.bytes());
    m.id = original(id);
    m.delay = delay;
}

lifecycle!(
    AudioPlaySoundGroupVoiceMessage,
    execute_audio_play_sound_group_voice
);
fn execute_audio_play_sound_group_voice(
    _reference: Raw,
    m: &AudioPlaySoundGroupVoiceMessage,
    _peer: u8,
) {
    unsafe {
        if safe(&m.path) {
            // The engine intentionally uses the common-ID lookup in both directions here.
            let actor = lich_sound_object(original(m.id), false);
            if !actor.is_null() {
                lich_group_voice(actor, read_ptr(&m.path), m.delay)
            }
        }
    }
}
message!(AudioPlaySoundImpactItemMessage,40,1,{id:i32=original(0)=>c"id",pos:V=[0.;3]=>c"pos",normal:V=[0.;3]=>c"normal",impulse:f32=0.=>c"impulse"});
pub(in crate::online::message) unsafe fn init_audio_play_sound_impact_item_message(
    slot: Raw,
    id: i32,
    pos: Vec3,
    normal: Vec3,
    impulse: f32,
) {
    let m = unsafe { &mut *AudioPlaySoundImpactItemMessage::new_at(slot.cast()) };
    m.id = original(id);
    m.pos = [pos.0, pos.1, pos.2];
    m.normal = [normal.0, normal.1, normal.2];
    m.impulse = impulse;
}

lifecycle!(
    AudioPlaySoundImpactItemMessage,
    execute_audio_play_sound_impact_item
);
fn execute_audio_play_sound_impact_item(
    _reference: Raw,
    m: &AudioPlaySoundImpactItemMessage,
    _peer: u8,
) {
    unsafe {
        let item = lich_sound_object(resolve(m.id), true);
        if !item.is_null() {
            impact(item, read_ptr(&m.pos), read_ptr(&m.normal), m.impulse)
        }
    }
}
message!(AudioPlaySoundLocationMessage,56,1,{path:Text=Text::default()=>c"path",pos:V=[0.;3]=>c"pos"});
pub(in crate::online::message) unsafe fn init_audio_play_sound_location_message(
    slot: Raw,
    path: &Text,
    pos: Vec3,
) {
    let m = unsafe { &mut *AudioPlaySoundLocationMessage::new_at(slot.cast()) };
    m.path.assign(path.bytes());
    m.pos = [pos.0, pos.1, pos.2];
}

lifecycle!(
    AudioPlaySoundLocationMessage,
    execute_audio_play_sound_location
);
fn execute_audio_play_sound_location(
    _reference: Raw,
    m: &AudioPlaySoundLocationMessage,
    _peer: u8,
) {
    Cue::at(m.pos).clip(&m.path);
}
message!(AudioPlaySoundLoopAtLocationMessage,56,1,{path:Text=Text::default()=>c"path",pos:V=[0.;3]=>c"pos",gain:f32=0.=>c"gain"});
pub(in crate::online::message) unsafe fn init_audio_play_sound_loop_at_location_message(
    slot: Raw,
    path: &Text,
    gain: f32,
    pos: Vec3,
) {
    let m = unsafe { &mut *AudioPlaySoundLoopAtLocationMessage::new_at(slot.cast()) };
    m.path.assign(path.bytes());
    m.gain = gain;
    m.pos = [pos.0, pos.1, pos.2];
}

lifecycle!(
    AudioPlaySoundLoopAtLocationMessage,
    execute_audio_play_sound_loop_at_location
);
fn execute_audio_play_sound_loop_at_location(
    _reference: Raw,
    m: &AudioPlaySoundLoopAtLocationMessage,
    _peer: u8,
) {
    Cue::at(m.pos).gain(m.gain).looping().clip(&m.path);
}
message!(AudioPlaySoundLoopMessage,48,1,{path:Text=Text::default()=>c"path",gain:f32=0.=>c"gain"});
pub(in crate::online::message) unsafe fn init_audio_play_sound_loop_message(
    slot: Raw,
    path: &Text,
    gain: f32,
) {
    let m = unsafe { &mut *AudioPlaySoundLoopMessage::new_at(slot.cast()) };
    m.path.assign(path.bytes());
    m.gain = gain;
}

lifecycle!(AudioPlaySoundLoopMessage, execute_audio_play_sound_loop);
fn execute_audio_play_sound_loop(_reference: Raw, m: &AudioPlaySoundLoopMessage, _peer: u8) {
    Cue::relative().gain(m.gain).looping().clip(&m.path);
}
message!(AudioPlaySoundMessage,40,1,{path:Text=Text::default()=>c"path"});
pub(in crate::online::message) unsafe fn init_audio_play_sound_message(slot: Raw, path: &Text) {
    let m = unsafe { &mut *AudioPlaySoundMessage::new_at(slot.cast()) };
    m.path.assign(path.bytes());
}

lifecycle!(AudioPlaySoundMessage, execute_audio_play_sound);
fn execute_audio_play_sound(_reference: Raw, m: &AudioPlaySoundMessage, _peer: u8) {
    Cue::relative().clip(&m.path);
}
message!(WhooshSoundMessage,16,1,{amount:f32=0.=>c"amount",pitch:f32=0.=>c"pitch"});
pub(in crate::online::message) unsafe fn init_whoosh_sound_message(
    slot: Raw,
    amount: f32,
    pitch: f32,
) {
    let m = unsafe { &mut *WhooshSoundMessage::new_at(slot.cast()) };
    m.amount = amount;
    m.pitch = pitch;
}

lifecycle!(WhooshSoundMessage, execute_whoosh_sound);
fn execute_whoosh_sound(_reference: Raw, m: &WhooshSoundMessage, _peer: u8) {
    unsafe { whoosh(lich_mixer(), m.amount, m.pitch) }
}
message!(MaterialSoundEvent,64,1,{id:i32=original(-1)=>c"id",event:Text=Text::default()=>c"event",pos:V=[0.;3]=>c"pos",gain:f32=0.=>c"gain"});
pub(in crate::online::message) unsafe fn init_material_sound_event(
    slot: Raw,
    id: i32,
    event: &Text,
    pos: &V,
    gain: f32,
) {
    let m = unsafe { &mut *MaterialSoundEvent::new_at(slot.cast()) };
    m.id = original(id);
    m.event.assign(event.bytes());
    m.pos = *pos;
    m.gain = gain;
}

lifecycle!(MaterialSoundEvent, execute_material_sound_event);
fn execute_material_sound_event(_reference: Raw, m: &MaterialSoundEvent, _peer: u8) {
    unsafe {
        let actor = lich_sound_object(resolve(m.id), false);
        if !actor.is_null() && lich_proxy(actor) {
            lich_material_sound(actor, read_ptr(&m.event), read_ptr(&m.pos), m.gain)
        }
    }
}
