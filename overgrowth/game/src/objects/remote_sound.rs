//! Deliver network sound cues using the same asset owner and mixer as a
//! local actor. References are borrowed only for the play callback.
//! Copyright 2022 Wolfire Games LLC. Apache-2.0.
use super::*;
use crate::{
    asset::{assetmanager::sync::sound_group, assetref},
    main::{
        engine::{
            engine_get_asset_manager, engine_get_scene_graph, engine_get_sound, engine_instance,
        },
        scenegraph::scene_graph_get_object_from_id,
    },
    sound::threaded_sound_wrapper::threaded_sound_play,
    text,
};

pub(crate) unsafe fn lich_mixer() -> Ptr {
    unsafe { engine_get_sound(engine_instance()) }
}

pub(crate) unsafe fn lich_with_group(
    path: Ptr,
    pos: Ptr,
    cue: Ptr,
    play: unsafe extern "C" fn(Ptr, Ptr),
) {
    unsafe {
        let reference = std::pin::pin!(Storage::<16>::new(Some(assetref::release)));
        let group = reference
            .create(|p| sound_group::open(p, engine_get_asset_manager(engine_instance()), path));
        if !assetref::valid(group) {
            return;
        }
        let info = std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
        play(
            cue,
            info.create(|p| ffi::init_sound_group_play_info(p, assetref::get(group), pos)),
        );
    }
}
pub(crate) unsafe fn lich_with_clip(path: Ptr, cue: Ptr, play: unsafe extern "C" fn(Ptr, Ptr)) {
    unsafe {
        let info = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
        let clip = info.create(|p| ffi::init_sound_play_info(p));
        text::assign(clip.add(SOUND_PLAY_INFO_PATH), path);
        play(cue, clip);
    }
}
pub(crate) unsafe fn lich_play_clip(mixer: Ptr, mut id: u64, info: Ptr) {
    unsafe { threaded_sound_play(mixer, (&raw mut id).cast(), info) }
}

pub(crate) unsafe fn lich_sound_object(id: i32, item: bool) -> Ptr {
    unsafe {
        let graph = engine_get_scene_graph(engine_instance());
        if graph.is_null() {
            return NULL;
        }
        let object = scene_graph_get_object_from_id(graph, id);
        let expected = if item { ITEM_OBJECT } else { MOVEMENT_OBJECT };
        if object.is_null() || crate::dispatch::object::get_type(object) != expected {
            NULL
        } else {
            object
        }
    }
}

pub(crate) unsafe fn lich_proxy(actor: Ptr) -> bool {
    unsafe {
        actor
            .add(MOVEMENT_OBJECT_NETWORK_PROXY)
            .cast::<bool>()
            .read()
    }
}

pub(crate) unsafe fn lich_material_sound(actor: Ptr, name: Ptr, pos: Ptr, gain: f32) {
    unsafe {
        let remote = actor.add(MOVEMENT_OBJECT_NET_PLAYING_REMOTE_EVENT);
        remote.write(1);
        movement_object_handle_movement_object_material_event(
            actor,
            name,
            crate::view::Components::load(pos),
            gain,
        );
        remote.write(0);
    }
}
pub(crate) unsafe fn lich_group_voice(actor: Ptr, name: Ptr, delay: f32) {
    unsafe {
        let path = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        movement_object_play_sound_group_voice(actor, path.create(|p| text::copy(p, name)), delay);
    }
}
