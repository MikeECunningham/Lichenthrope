// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Delay, sample choice, head attachment and positional updates follow the
//! movement tick. The hardware mixer never decides which voice plays next.
use super::*;
use crate::{calls::with_text, text};

const CLIPS: view::vector::Ops = view::vector::Ops::linked(40, text::destroy);
pub(in super::super) unsafe fn push(actor: Ptr, path: Ptr, delay: f32, pitch: f32) {
    unsafe {
        CLIPS.list_emplace(actor.add(MOVEMENT_OBJECT_VOICE_QUEUE), |clip| {
            text::copy(clip.add(VOICE_QUEUE_PATH), path);
            clip.add(VOICE_QUEUE_DELAY).cast::<f32>().write(delay);
            clip.add(VOICE_QUEUE_PITCH).cast::<f32>().write(pitch);
        });
    }
}
pub(in super::super) unsafe fn clear(actor: Ptr) {
    unsafe {
        CLIPS.list_clear(actor.add(MOVEMENT_OBJECT_VOICE_QUEUE));
    }
}

unsafe fn lips(actor: Ptr, sample: Ptr) {
    unsafe {
        // A short filename causes unsigned subtraction to wrap in the
        // original substring call, selecting the whole path.
        let bytes = text::bytes(sample);
        let stem = bytes.len().checked_sub(4).unwrap_or(bytes.len());
        let mut file = bytes[..stem].to_vec();
        file.extend_from_slice(b".txt");
        with_text(&file, |file| {
            if !ffi::file_exists_cached(file, (K_DATA_PATHS | K_MOD_PATHS) as i32) {
                return;
            }
            let sync = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
            let clip = sync.create(|p| {
                ffi::asset_manager_load_sync_4(
                    p,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    file,
                )
            });
            ffi::lip_sync_file_reader_attach_to(rig(actor).add(RIGGED_OBJECT_LIPSYNC_READER), clip);
        });
    }
}

unsafe fn play(actor: Ptr, sound: Ptr, clip: Ptr) {
    unsafe {
        let handle = actor.add(MOVEMENT_OBJECT_VOICE_SOUND);
        ffi::threaded_sound_set_volume(sound, handle, 0.);
        let group = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let group = group.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                clip.add(VOICE_QUEUE_PATH),
            )
        });
        let path = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let sample =
            path.create(|dst| ffi::sound_group_get_sound_path(dst, ffi::asset_ref_get_3(group)));
        lips(actor, sample);
        let mut head = with_text(b"head", |name| {
            ffi::rigged_object_get_avg_ik_chain_pos(rig(actor), name)
        });
        let info = std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
        let info = info.create(|dst| {
            ffi::init_sound_group_play_info(dst, ffi::asset_ref_star(group), (&raw mut head).cast())
        });
        text::assign(info.add(SOUND_GROUP_PLAY_INFO_SPECIFIC_PATH), sample);
        info.add(SOUND_GROUP_PLAY_INFO_CREATED_BY_ID)
            .cast::<i32>()
            .write(ffi::object_get_id(actor));
        info.add(SOUND_GROUP_PLAY_INFO_PITCH_SHIFT)
            .cast::<f32>()
            .write(clip.add(VOICE_QUEUE_PITCH).cast::<f32>().read());
        let priority = if controlled(actor) {
            SOUND_PRIORITY_VERY_HIGH
        } else {
            SOUND_PRIORITY_HIGH
        };
        info.add(SOUND_GROUP_PLAY_INFO_PRIORITY)
            .write(priority as u8);
        handle
            .cast::<u64>()
            .write(ffi::threaded_sound_create_handle(
                sound,
                c_text(c"UpdateBeforePose"),
            ));
        ffi::threaded_sound_play_group(sound, handle, info);
        ffi::vector_push_back_6(actor.add(MOVEMENT_OBJECT_ATTACHED_SOUNDS), handle);
    }
}
pub(super) unsafe fn update(actor: Ptr, sound: Ptr, dt: f32) {
    unsafe {
        CLIPS.retain(actor.add(MOVEMENT_OBJECT_VOICE_QUEUE), |clip| {
            let delay = clip.add(VOICE_QUEUE_DELAY).cast::<f32>();
            *delay -= dt;
            if *delay <= 0. {
                play(actor, sound, clip);
                false
            } else {
                true
            }
        });
        // The mixer can retire handles asynchronously. Query from the end
        // and publish occlusion and translation in forward order.
        let attached = actor.add(MOVEMENT_OBJECT_ATTACHED_SOUNDS);
        for mut item in view::elements::<8>(attached).iter().rev() {
            if !ffi::threaded_sound_is_handle_valid(sound, item) {
                let mut next = NULL;
                ffi::vector_erase((&raw mut next).cast(), attached, (&raw mut item).cast());
            }
        }
        let velocity = actor.add(MOVEMENT_OBJECT_VELOCITY);
        if !rig(actor).add(RIGGED_OBJECT_ANIMATED).cast::<bool>().read() {
            ffi::rigged_object_get_avg_velocity(rig(actor)).store(velocity);
        }
        let mut delta = velocity.cast::<Vec3>().read() * dt;
        for handle in view::elements::<8>(attached).iter() {
            ffi::threaded_sound_set_occlusion_position(
                sound,
                handle,
                actor.add(MOVEMENT_OBJECT_POSITION),
            );
            ffi::threaded_sound_translate_position(sound, handle, (&raw mut delta).cast());
        }
    }
}
