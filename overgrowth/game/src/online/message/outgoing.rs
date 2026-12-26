// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online.
// SPDX-License-Identifier: Apache-2.0
//! Typed construction for the state-sync protocol. The game passes temporary
//! arguments in the storage ABI. Convert to the real constructor signature
//! before enqueueing. A value argument such as a three-float position does
//! not have the same ABI as a reference to that position.

use super::{
    handler::{self, Store},
    kind::PacketKind,
};
use crate::{Ptr, Storage};

use super::{
    camera_transform_message::init as camera_transform_message,
    player_input_message::init as player_input_message,
};
use crate::movement::Vec3 as Position;

fn unit_scale() -> Ptr {
    static ONE: [f32; 3] = [1.0; 3];
    ONE.as_ptr().cast_mut().cast()
}

use super::{
    attach_to_message::{init as attach_to_message, socket_init as attach_to_message_socket},
    wire::messages::{self, *},
};

pub(crate) unsafe fn create_chat_entry_message(dst: Ptr, store: &Store, a0: Ptr) {
    unsafe {
        handler::make(dst, store, PacketKind::ChatEntryMessage, |payload| {
            session_messages::full_chat_entry_message(payload, &*a0.cast())
        });
    }
}

pub(crate) unsafe fn create_edit_batch(dst: Ptr, store: &Store, a0: i32, a1: Ptr) {
    unsafe {
        handler::make(dst, store, PacketKind::EditBatch, |payload| {
            edit_messages::full_edit_batch(payload, a0, &*a1.cast())
        });
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "preserve call site and payload order"
)]
pub(crate) unsafe fn create_hit_request(
    dst: Ptr,
    store: &Store,
    a0: i32,
    a1: i32,
    a2: Ptr,
    a3: Ptr,
    a4: Ptr,
    a5: Ptr,
    a6: f32,
    a7: f32,
    a8: f32,
) {
    unsafe {
        handler::make(dst, store, PacketKind::HitRequest, |payload| {
            messages::new_hit_request(
                payload,
                a0,
                a1,
                &*a2.cast(),
                &*a3.cast(),
                a4.cast::<Position>().read(),
                a5.cast::<Position>().read(),
                a6,
                a7,
                a8,
            )
        });
    }
}

pub(crate) unsafe fn create_hit_result(
    dst: Ptr,
    store: &Store,
    a0: i32,
    a1: i32,
    a2: Ptr,
    a3: i32,
    a4: u32,
) {
    unsafe {
        handler::make(dst, store, PacketKind::HitResult, |payload| {
            messages::new_hit_result(payload, a0, a1, &*a2.cast(), a3, a4)
        });
    }
}

pub(crate) unsafe fn create_item_drop(dst: Ptr, store: &Store, a0: i32, a1: i32) {
    unsafe {
        handler::make(dst, store, PacketKind::ItemDrop, |payload| {
            messages::new_item_drop(payload, a0, a1)
        });
    }
}

pub(crate) unsafe fn create_item_hit(dst: Ptr, store: &Store) {
    unsafe {
        handler::make(dst, store, PacketKind::ItemHit, |payload| {
            messages::init_item_hit(payload)
        });
    }
}

pub(crate) unsafe fn create_item_launch(dst: Ptr, store: &Store) {
    unsafe {
        handler::make(dst, store, PacketKind::ItemLaunch, |payload| {
            messages::init_item_launch(payload)
        });
    }
}

pub(crate) unsafe fn create_lobby_control(dst: Ptr, store: &Store, a0: Ptr) {
    unsafe {
        handler::make(dst, store, PacketKind::LobbyControl, |payload| {
            messages::new_lobby_control(payload, &*a0.cast())
        });
    }
}

pub(crate) unsafe fn create_owner_override(
    dst: Ptr,
    store: &Store,
    a0: i32,
    a1: i32,
    a2: bool,
    a3: f32,
) {
    unsafe {
        handler::make(dst, store, PacketKind::OwnerOverride, |payload| {
            messages::new_owner_override(payload, a0, a1, a2, a3)
        });
    }
}

pub(crate) unsafe fn create_owner_override_2(
    dst: Ptr,
    store: &Store,
    a0: i32,
    a1: u32,
    a2: bool,
    a3: f32,
) {
    unsafe {
        handler::make(dst, store, PacketKind::OwnerOverride, |payload| {
            messages::new_owner_override(payload, a0, a1 as i32, a2, a3)
        });
    }
}

pub(crate) unsafe fn create_script_message(
    dst: Ptr,
    store: &Store,
    a0: i32,
    a1: i32,
    a2: Ptr,
    a3: Ptr,
) {
    unsafe {
        handler::make(dst, store, PacketKind::ScriptMessage, |payload| {
            session_messages::full_script_message(payload, a0, a1, &*a2.cast(), &*a3.cast())
        });
    }
}

pub(crate) unsafe fn send_angelscript_data(object: Ptr, a0: u32, a1: Ptr, a2: bool) {
    unsafe {
        handler::send(object, None, PacketKind::AngelscriptData, |payload| {
            data_messages::full_angelscript_data(payload, a0, &*a1.cast(), a2)
        });
    }
}

pub(crate) unsafe fn send_angelscript_object_data(object: Ptr, a0: u32, a1: u32, a2: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::AngelscriptObjectData, |payload| {
            data_messages::full_angelscript_object_data(payload, a0 as i32, a1, &*a2.cast())
        });
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "preserve call site and payload order"
)]
pub(crate) unsafe fn send_attach_to_message(
    object: Ptr,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: bool,
    a4: bool,
    _a5: Ptr,
    a6: Ptr,
    a7: i32,
    a8: bool,
) {
    unsafe {
        handler::send(object, None, PacketKind::AttachToMessage, |payload| {
            attach_to_message(
                payload,
                a0,
                a1,
                a2 as u32,
                a3,
                a4,
                crate::NULL,
                a6,
                a7,
                a8,
                0,
            )
        });
    }
}

pub(crate) unsafe fn send_attach_to_message_2(
    object: Ptr,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: bool,
    a4: bool,
) {
    unsafe {
        handler::send(object, None, PacketKind::AttachToMessage, |payload| {
            attach_to_message(
                payload,
                a0,
                a1,
                a2 as u32,
                a3,
                a4,
                crate::NULL,
                unit_scale(),
                0,
                false,
                0,
            )
        });
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "preserve call site and payload order"
)]
pub(crate) unsafe fn send_attach_to_message_3(
    object: Ptr,
    a0: i32,
    a1: i32,
    a2: u32,
    a3: bool,
    a4: bool,
    _a5: Ptr,
    a6: Ptr,
    a7: i32,
    a8: bool,
) {
    unsafe {
        handler::send(object, None, PacketKind::AttachToMessage, |payload| {
            attach_to_message(payload, a0, a1, a2, a3, a4, crate::NULL, a6, a7, a8, 0)
        });
    }
}

pub(crate) unsafe fn send_attach_to_message_4(
    object: Ptr,
    a0: i32,
    a1: i32,
    a2: u32,
    a3: bool,
    a4: bool,
) {
    unsafe {
        handler::send(object, None, PacketKind::AttachToMessage, |payload| {
            attach_to_message(
                payload,
                a0,
                a1,
                a2,
                a3,
                a4,
                crate::NULL,
                unit_scale(),
                0,
                false,
                0,
            )
        });
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "preserve call site and payload order"
)]
pub(crate) unsafe fn send_attach_to_message_5(
    object: Ptr,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: bool,
    a4: bool,
    a5: Ptr,
    a6: Ptr,
    a7: i32,
    a8: bool,
    a9: i32,
) {
    unsafe {
        handler::send(object, None, PacketKind::AttachToMessage, |payload| {
            attach_to_message(payload, a0, a1, a2 as u32, a3, a4, a5, a6, a7, a8, a9)
        });
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "preserve call site and payload order"
)]
pub(crate) unsafe fn send_attach_to_message_6(
    object: Ptr,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: bool,
    a4: bool,
    a5: Ptr,
    a6: Ptr,
    a7: i32,
) {
    unsafe {
        handler::send(object, None, PacketKind::AttachToMessage, |payload| {
            attach_to_message(payload, a0, a1, a2 as u32, a3, a4, a5, a6, a7, false, 0)
        });
    }
}

pub(crate) unsafe fn send_attach_to_message_socket(
    object: Ptr,
    a0: i32,
    a1: i32,
    a2: bool,
    a3: Ptr,
) {
    unsafe {
        handler::send(object, None, PacketKind::AttachToMessage, |payload| {
            attach_to_message_socket(payload, a0, a1, a2, a3)
        });
    }
}

pub(crate) unsafe fn send_audio_play_group_priority_message(
    object: Ptr,
    a0: Ptr,
    a1: Ptr,
    a2: i32,
) {
    unsafe {
        handler::send(
            object,
            None,
            PacketKind::AudioPlayGroupPriorityMessage,
            |payload| {
                sound_messages::init_audio_play_group_priority_message(
                    payload,
                    &*a0.cast(),
                    a1.cast::<Position>().read(),
                    a2,
                )
            },
        );
    }
}

pub(crate) unsafe fn send_audio_play_sound_group_gain_message(
    object: Ptr,
    a0: Ptr,
    a1: Ptr,
    a2: f32,
) {
    unsafe {
        handler::send(
            object,
            None,
            PacketKind::AudioPlaySoundGroupGainMessage,
            |payload| {
                sound_messages::init_audio_play_sound_group_gain_message(
                    payload,
                    &*a0.cast(),
                    a1.cast::<Position>().read(),
                    a2,
                )
            },
        );
    }
}

pub(crate) unsafe fn send_audio_play_sound_group_message(object: Ptr, a0: Ptr, a1: Ptr) {
    unsafe {
        handler::send(
            object,
            None,
            PacketKind::AudioPlaySoundGroupMessage,
            |payload| {
                sound_messages::init_audio_play_sound_group_message(
                    payload,
                    &*a0.cast(),
                    a1.cast::<Position>().read(),
                )
            },
        );
    }
}

pub(crate) unsafe fn send_audio_play_sound_group_voice_message(
    object: Ptr,
    a0: Ptr,
    a1: i32,
    a2: f32,
) {
    unsafe {
        handler::send(
            object,
            None,
            PacketKind::AudioPlaySoundGroupVoiceMessage,
            |payload| {
                sound_messages::init_audio_play_sound_group_voice_message(
                    payload,
                    &*a0.cast(),
                    a1,
                    a2,
                )
            },
        );
    }
}

pub(crate) unsafe fn send_audio_play_sound_impact_item_message(
    object: Ptr,
    a0: i32,
    a1: Ptr,
    a2: Ptr,
    a3: f32,
) {
    unsafe {
        handler::send(
            object,
            None,
            PacketKind::AudioPlaySoundImpactItemMessage,
            |payload| {
                sound_messages::init_audio_play_sound_impact_item_message(
                    payload,
                    a0,
                    a1.cast::<Position>().read(),
                    a2.cast::<Position>().read(),
                    a3,
                )
            },
        );
    }
}

pub(crate) unsafe fn send_audio_play_sound_location_message(object: Ptr, a0: Ptr, a1: Ptr) {
    unsafe {
        handler::send(
            object,
            None,
            PacketKind::AudioPlaySoundLocationMessage,
            |payload| {
                sound_messages::init_audio_play_sound_location_message(
                    payload,
                    &*a0.cast(),
                    a1.cast::<Position>().read(),
                )
            },
        );
    }
}

pub(crate) unsafe fn send_avatar_character(object: Ptr, a0: i32, a1: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::AvatarCharacter, |payload| {
            messages::new_avatar_character(payload, a0, &*a1.cast())
        });
    }
}

pub(crate) unsafe fn send_build_request(object: Ptr, a0: i32) {
    unsafe {
        handler::send(object, None, PacketKind::BuildRequest, |payload| {
            edit_messages::full_build_request(payload, a0)
        });
    }
}

pub(crate) unsafe fn send_build_state_message(
    object: Ptr,
    a0: bool,
    a1: Ptr,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: bool,
) {
    unsafe {
        handler::send(object, None, PacketKind::BuildStateMessage, |payload| {
            edit_messages::full_build_state_message(payload, a0, &*a1.cast(), a2, a3, a4, a5)
        });
    }
}

pub(crate) unsafe fn send_builder_presence(object: Ptr, a0: i32, a1: Ptr, a2: bool, a3: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::BuilderPresence, |payload| {
            edit_messages::full_builder_presence(payload, a0, &*a1.cast(), a2, &*a3.cast())
        });
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "preserve call site and payload order"
)]
pub(crate) unsafe fn send_camera_transform_message(
    object: Ptr,
    a0: Ptr,
    a1: Ptr,
    a2: Ptr,
    a3: Ptr,
    a4: f32,
    a5: f32,
    a6: u32,
    a7: bool,
) {
    unsafe {
        handler::send(
            object,
            None,
            PacketKind::CameraTransformMessage,
            |payload| {
                camera_transform_message(
                    payload,
                    a0.cast::<Position>().read(),
                    a1.cast::<Position>().read(),
                    a2.cast::<Position>().read(),
                    a3.cast::<Position>().read(),
                    a4,
                    a5,
                    a6,
                    a7,
                )
            },
        );
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "preserve call site and payload order"
)]
pub(crate) unsafe fn send_campaign_scale(
    object: Ptr,
    a0: i32,
    a1: f32,
    a2: f32,
    a3: i32,
    a4: f32,
    a5: i32,
    a6: f32,
    a7: u8,
    drills: u16,
    archetype: u8,
) {
    unsafe {
        handler::send(object, None, PacketKind::CampaignScale, |payload| {
            session_messages::full_campaign_scale(
                payload, a0, a1, a2, a3 as f32, a4, a5, a6, a7, drills, archetype,
            )
        });
    }
}

pub(crate) unsafe fn send_campaign_scale_2(
    object: Ptr,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
) {
    unsafe {
        handler::send(object, None, PacketKind::CampaignScale, |payload| {
            session_messages::full_campaign_scale(
                payload, a0, a1 as f32, a2 as f32, a3 as f32, a4 as f32, a5, -1.0, 0, 0, 0,
            )
        });
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "preserve call site and payload order"
)]
pub(crate) unsafe fn send_campaign_scale_3(
    object: Ptr,
    a0: i32,
    a1: f32,
    a2: f32,
    a3: f32,
    a4: f32,
    a5: i32,
    a6: f32,
    a7: u8,
    drills: u16,
    archetype: u8,
) {
    unsafe {
        handler::send(object, None, PacketKind::CampaignScale, |payload| {
            session_messages::full_campaign_scale(
                payload, a0, a1, a2, a3, a4, a5, a6, a7, drills, archetype,
            )
        });
    }
}

pub(crate) unsafe fn send_chat_entry_message(object: Ptr, a0: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::ChatEntryMessage, |payload| {
            session_messages::full_chat_entry_message(payload, &*a0.cast())
        });
    }
}

pub(crate) unsafe fn send_create_entity(object: Ptr, a0: Ptr, a1: Ptr, a2: i32) {
    unsafe {
        handler::send(object, None, PacketKind::CreateEntity, |payload| {
            object_messages::full_create_entity(payload, &*a0.cast(), &*a1.cast(), a2, false, false)
        });
    }
}

pub(crate) unsafe fn send_create_entity_2(object: Ptr, a0: Ptr, a1: Ptr, a2: i32, a3: bool) {
    unsafe {
        handler::send(object, None, PacketKind::CreateEntity, |payload| {
            object_messages::full_create_entity(payload, &*a0.cast(), &*a1.cast(), a2, a3, false)
        });
    }
}

pub(crate) unsafe fn send_create_entity_3(object: Ptr, a0: Ptr, a1: Ptr, a2: i32) {
    unsafe {
        let text_a0 = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
        handler::send(object, None, PacketKind::CreateEntity, |payload| {
            object_messages::full_create_entity(
                payload,
                &*text_a0.create(|dst| crate::text::from_c(dst, a0)).cast(),
                &*a1.cast(),
                a2,
                false,
                false,
            )
        });
    }
}

pub(crate) unsafe fn send_create_entity_4(
    object: Ptr,
    a0: Ptr,
    a1: Ptr,
    a2: i32,
    a3: bool,
    a4: bool,
) {
    unsafe {
        handler::send(object, None, PacketKind::CreateEntity, |payload| {
            object_messages::full_create_entity(payload, &*a0.cast(), &*a1.cast(), a2, a3, a4)
        });
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "preserve call site and payload order"
)]
pub(crate) unsafe fn send_cut_line(
    object: Ptr,
    a0: i32,
    a1: Ptr,
    a2: Ptr,
    a3: Ptr,
    a4: Ptr,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: Ptr,
) {
    unsafe {
        handler::send(object, None, PacketKind::CutLine, |payload| {
            data_messages::full_cut_line(
                payload,
                a0,
                &*a1.cast(),
                &*a2.cast(),
                &*a3.cast(),
                &*a4.cast(),
                a5,
                a6,
                a7,
                &*a8.cast(),
            )
        });
    }
}

pub(crate) unsafe fn send_edit_batch(object: Ptr, a0: i32, a1: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::EditBatch, |payload| {
            edit_messages::full_edit_batch(payload, a0, &*a1.cast())
        });
    }
}

pub(crate) unsafe fn send_editor_transform_change(object: Ptr, a0: i32, a1: Ptr, a2: Ptr, a3: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::EditorTransformChange, |payload| {
            object_messages::full_editor_transform_change(
                payload,
                a0,
                &*a1.cast(),
                &*a2.cast(),
                &*a3.cast(),
            )
        });
    }
}

pub(crate) unsafe fn send_env_object_update(object: Ptr, a0: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::EnvObjectUpdate, |payload| {
            object_messages::full_env_object_update(payload, a0)
        });
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "preserve call site and payload order"
)]
pub(crate) unsafe fn send_hit_request(
    object: Ptr,
    a0: i32,
    a1: i32,
    a2: Ptr,
    a3: Ptr,
    a4: Ptr,
    a5: Ptr,
    a6: f32,
    a7: f32,
    a8: f32,
) {
    unsafe {
        let text_a2 = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
        let text_a3 = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
        handler::send(object, None, PacketKind::HitRequest, |payload| {
            messages::new_hit_request(
                payload,
                a0,
                a1,
                &*text_a2.create(|dst| crate::text::from_c(dst, a2)).cast(),
                &*text_a3.create(|dst| crate::text::from_c(dst, a3)).cast(),
                a4.cast::<Position>().read(),
                a5.cast::<Position>().read(),
                a6,
                a7,
                a8,
            )
        });
    }
}

pub(crate) unsafe fn send_item_unstick(object: Ptr, a0: i32, a1: i32) {
    unsafe {
        handler::send(object, None, PacketKind::ItemUnstick, |payload| {
            messages::new_item_unstick(payload, a0, a1)
        });
    }
}

pub(crate) unsafe fn send_item_update(object: Ptr, a0: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::ItemUpdate, |payload| {
            object_messages::full_item_update(payload, a0)
        });
    }
}

pub(crate) unsafe fn send_level_file_chunk(object: Ptr, a0: Ptr, a1: i32, a2: i32, a3: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::LevelFileChunk, |payload| {
            edit_messages::full_level_file_chunk(payload, &*a0.cast(), a1, a2, &*a3.cast())
        });
    }
}

pub(crate) unsafe fn send_lobby_control(object: Ptr, a0: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::LobbyControl, |payload| {
            messages::new_lobby_control(payload, &*a0.cast())
        });
    }
}

pub(crate) unsafe fn send_material_sound_event(object: Ptr, a0: i32, a1: Ptr, a2: Ptr, a3: f32) {
    unsafe {
        handler::send(object, None, PacketKind::MaterialSoundEvent, |payload| {
            sound_messages::init_material_sound_event(payload, a0, &*a1.cast(), &*a2.cast(), a3)
        });
    }
}

pub(crate) unsafe fn send_owner_override(object: Ptr, a0: i32, a1: i32, a2: bool, a3: f32) {
    unsafe {
        handler::send(object, None, PacketKind::OwnerOverride, |payload| {
            messages::new_owner_override(payload, a0, a1, a2, a3)
        });
    }
}

pub(crate) unsafe fn send_pcs_file_transfer_metadata_message(
    object: Ptr,
    a0: Ptr,
    a1: Ptr,
    a2: bool,
) {
    unsafe {
        handler::send(
            object,
            None,
            PacketKind::PCSFileTransferMetadataMessage,
            |payload| {
                membership_messages::full_pcs_file_transfer_metadata_message(
                    payload,
                    &*a0.cast(),
                    &*a1.cast(),
                    a2,
                )
            },
        );
    }
}

pub(crate) unsafe fn send_pcs_loading_completed_message(object: Ptr) {
    unsafe {
        handler::send(
            object,
            None,
            PacketKind::PCSLoadingCompletedMessage,
            |payload| session_messages::full_pcs_loading_completed_message(payload),
        );
    }
}

pub(crate) unsafe fn send_ping(object: Ptr, a0: u32, a1: f64) {
    unsafe {
        handler::send(object, None, PacketKind::Ping, |payload| {
            messages::new_ping(payload, a0, a1)
        });
    }
}

pub(crate) unsafe fn send_player_input_message(
    object: Ptr,
    a0: f32,
    a1: i32,
    a2: i32,
    a3: u8,
    a4: u32,
) {
    unsafe {
        handler::send(object, None, PacketKind::PlayerInputMessage, |payload| {
            player_input_message(payload, a0, a1 as u16, a2 as u16, a3, a4)
        });
    }
}

pub(crate) unsafe fn send_remove_object(object: Ptr, a0: i32, a1: u32) {
    unsafe {
        handler::send(object, None, PacketKind::RemoveObject, |payload| {
            session_messages::full_remove_object(payload, a0, a1 as i32)
        });
    }
}

pub(crate) unsafe fn send_remove_player_state(object: Ptr, a0: u32) {
    unsafe {
        handler::send(object, None, PacketKind::RemovePlayerState, |payload| {
            session_messages::full_remove_player_state(payload, a0)
        });
    }
}

pub(crate) unsafe fn send_script_message(object: Ptr, a0: i32, a1: i32, a2: Ptr, a3: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::ScriptMessage, |payload| {
            session_messages::full_script_message(payload, a0, a1, &*a2.cast(), &*a3.cast())
        });
    }
}

pub(crate) unsafe fn send_send_level_message(object: Ptr, a0: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::SendLevelMessage, |payload| {
            session_messages::full_send_level_message(payload, &*a0.cast())
        });
    }
}

pub(crate) unsafe fn send_set_avatar_palette(object: Ptr, a0: i32, a1: Ptr, a2: i8) {
    unsafe {
        handler::send(object, None, PacketKind::SetAvatarPalette, |payload| {
            object_messages::full_set_avatar_palette(payload, a0, &*a1.cast(), a2 as u8)
        });
    }
}

pub(crate) unsafe fn send_set_object_enabled_message(object: Ptr, a0: i32, a1: bool) {
    unsafe {
        handler::send(
            object,
            None,
            PacketKind::SetObjectEnabledMessage,
            |payload| session_messages::full_set_object_enabled_message(payload, a0, a1),
        );
    }
}

pub(crate) unsafe fn send_set_player_state(object: Ptr, a0: u32, a1: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::SetPlayerState, |payload| {
            membership_messages::full_set_player_state(payload, a0, &*a1.cast())
        });
    }
}

pub(crate) unsafe fn send_sp_remove_message(object: Ptr, a0: u32, a1: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::SPRemoveMessage, |payload| {
            param_messages::full_sp_remove_message(payload, a0 as i32, &*a1.cast())
        });
    }
}

pub(crate) unsafe fn send_sp_rename_message(object: Ptr, a0: u32, a1: Ptr, a2: Ptr) {
    unsafe {
        handler::send(object, None, PacketKind::SPRenameMessage, |payload| {
            param_messages::full_sp_rename_message(payload, a0 as i32, &*a1.cast(), &*a2.cast())
        });
    }
}

pub(crate) unsafe fn send_sp_string_message(
    object: Ptr,
    a0: u32,
    a1: Ptr,
    a2: Ptr,
    a3: u32,
    a4: Ptr,
) {
    unsafe {
        handler::send(object, None, PacketKind::SPStringMessage, |payload| {
            param_messages::full_sp_string_message(
                payload,
                a0 as i32,
                &*a1.cast(),
                &*a2.cast(),
                a3 as i32,
                &*a4.cast(),
            )
        });
    }
}

pub(crate) unsafe fn send_sp_string_message_2(
    object: Ptr,
    a0: i32,
    a1: Ptr,
    a2: Ptr,
    a3: u32,
    a4: Ptr,
) {
    unsafe {
        let text_a4 = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
        handler::send(object, None, PacketKind::SPStringMessage, |payload| {
            param_messages::full_sp_string_message(
                payload,
                a0,
                &*a1.cast(),
                &*a2.cast(),
                a3 as i32,
                &*text_a4.create(|dst| crate::text::from_c(dst, a4)).cast(),
            )
        });
    }
}

pub(crate) unsafe fn send_sp_union_message_f32(
    object: Ptr,
    a0: u32,
    a1: Ptr,
    a2: f32,
    a3: u32,
    a4: u32,
    a5: Ptr,
) {
    unsafe {
        handler::send(object, None, PacketKind::SPUnionMessage, |payload| {
            param_messages::init_f(
                payload,
                a0 as i32,
                &*a1.cast(),
                a2,
                a3 as i32,
                a4 as i32,
                &*a5.cast(),
            )
        });
    }
}

pub(crate) unsafe fn send_sp_union_message_i32(
    object: Ptr,
    a0: u32,
    a1: Ptr,
    a2: i32,
    a3: u32,
    a4: u32,
    a5: Ptr,
) {
    unsafe {
        handler::send(object, None, PacketKind::SPUnionMessage, |payload| {
            param_messages::init_i(
                payload,
                a0 as i32,
                &*a1.cast(),
                a2,
                a3 as i32,
                a4 as i32,
                &*a5.cast(),
            )
        });
    }
}

pub(crate) unsafe fn send_test_message(object: Ptr, a0: Ptr) {
    unsafe {
        let text_a0 = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
        handler::send(object, None, PacketKind::TestMessage, |payload| {
            session_messages::full_test_message(
                payload,
                &*text_a0.create(|dst| crate::text::from_c(dst, a0)).cast(),
            )
        });
    }
}

pub(crate) unsafe fn send_to_angelscript_data(object: Ptr, a0: u8, a1: i32, a2: Ptr, a3: bool) {
    unsafe {
        handler::send(object, Some(a0), PacketKind::AngelscriptData, |payload| {
            data_messages::full_angelscript_data(payload, a1 as u32, &*a2.cast(), a3)
        });
    }
}

pub(crate) unsafe fn send_to_attach_to_message(
    object: Ptr,
    a0: u8,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: bool,
    a5: bool,
) {
    unsafe {
        handler::send(object, Some(a0), PacketKind::AttachToMessage, |payload| {
            attach_to_message(
                payload,
                a1,
                a2,
                a3 as u32,
                a4,
                a5,
                crate::NULL,
                unit_scale(),
                0,
                false,
                0,
            )
        });
    }
}

pub(crate) unsafe fn send_to_attach_to_message_2(
    object: Ptr,
    a0: u8,
    a1: i32,
    a2: i32,
    a3: u32,
    a4: bool,
    a5: bool,
) {
    unsafe {
        handler::send(object, Some(a0), PacketKind::AttachToMessage, |payload| {
            attach_to_message(
                payload,
                a1,
                a2,
                a3,
                a4,
                a5,
                crate::NULL,
                unit_scale(),
                0,
                false,
                0,
            )
        });
    }
}

pub(crate) unsafe fn send_to_attach_to_message_socket(
    object: Ptr,
    a0: u8,
    a1: i32,
    a2: i32,
    a3: bool,
    a4: Ptr,
) {
    unsafe {
        handler::send(object, Some(a0), PacketKind::AttachToMessage, |payload| {
            attach_to_message_socket(payload, a1, a2, a3, a4)
        });
    }
}

pub(crate) unsafe fn send_to_character_snapshots(object: Ptr, peer: u8, bytes: &[u8]) {
    unsafe {
        handler::send(
            object,
            Some(peer),
            PacketKind::CharacterSnapshots,
            |payload| super::character_snapshots::from_slice(payload, bytes),
        );
    }
}

pub(crate) unsafe fn send_to_env_object_update(object: Ptr, a0: u8, a1: Ptr) {
    unsafe {
        handler::send(object, Some(a0), PacketKind::EnvObjectUpdate, |payload| {
            object_messages::full_env_object_update(payload, a1)
        });
    }
}

pub(crate) unsafe fn send_to_host_session_flag(object: Ptr, a0: u8, a1: i32, a2: bool) {
    unsafe {
        handler::send(object, Some(a0), PacketKind::HostSessionFlag, |payload| {
            messages::new_host_session_flag(payload, a1 as u32, a2)
        });
    }
}

pub(crate) unsafe fn send_to_level_file_chunk(
    object: Ptr,
    a0: u8,
    a1: Ptr,
    a2: i32,
    a3: i32,
    a4: Ptr,
) {
    unsafe {
        handler::send(object, Some(a0), PacketKind::LevelFileChunk, |payload| {
            edit_messages::full_level_file_chunk(payload, &*a1.cast(), a2, a3, &*a4.cast())
        });
    }
}

pub(crate) unsafe fn send_to_lobby_control(object: Ptr, a0: u8, a1: Ptr) {
    unsafe {
        handler::send(object, Some(a0), PacketKind::LobbyControl, |payload| {
            messages::new_lobby_control(payload, &*a1.cast())
        });
    }
}

pub(crate) unsafe fn send_to_morph_target_update(object: Ptr, a0: u8, a1: i32, a2: Ptr) {
    unsafe {
        handler::send(object, Some(a0), PacketKind::MorphTargetUpdate, |payload| {
            object_messages::full_morph_target_update(payload, a1, &*a2.cast())
        });
    }
}

pub(crate) unsafe fn send_to_pcs_assign_player_id(object: Ptr, a0: u8, a1: u32) {
    unsafe {
        handler::send(object, Some(a0), PacketKind::PCSAssignPlayerID, |payload| {
            messages::new_assign_player(payload, a1)
        });
    }
}

pub(crate) unsafe fn send_to_pcs_build_version_request_message(object: Ptr, a0: u8) {
    unsafe {
        handler::send(
            object,
            Some(a0),
            PacketKind::PCSBuildVersionRequestMessage,
            |payload| session_messages::full_pcs_build_version_request_message(payload),
        );
    }
}

pub(crate) unsafe fn send_to_pcs_file_transfer_metadata_message(
    object: Ptr,
    a0: u8,
    a1: Ptr,
    a2: Ptr,
) {
    unsafe {
        handler::send(
            object,
            Some(a0),
            PacketKind::PCSFileTransferMetadataMessage,
            |payload| {
                membership_messages::full_pcs_file_transfer_metadata_message(
                    payload,
                    &*a1.cast(),
                    &*a2.cast(),
                    false,
                )
            },
        );
    }
}

pub(crate) unsafe fn send_to_pcs_session_parameters_message(object: Ptr, a0: u8, a1: Ptr) {
    unsafe {
        handler::send(
            object,
            Some(a0),
            PacketKind::PCSSessionParametersMessage,
            |payload| {
                membership_messages::full_pcs_session_parameters_message(payload, &*a1.cast())
            },
        );
    }
}

pub(crate) unsafe fn send_to_pong(object: Ptr, a0: u8, a1: u32, a2: f64, a3: f64) {
    unsafe {
        handler::send(object, Some(a0), PacketKind::Pong, |payload| {
            messages::new_pong(payload, a1, a2, a3)
        });
    }
}

pub(crate) unsafe fn send_to_set_player_state(object: Ptr, a0: u8, a1: u32, a2: Ptr) {
    unsafe {
        handler::send(object, Some(a0), PacketKind::SetPlayerState, |payload| {
            membership_messages::full_set_player_state(payload, a1, &*a2.cast())
        });
    }
}

pub(crate) unsafe fn send_to_whoosh_sound_message(object: Ptr, a0: u8, a1: f32, a2: f32) {
    unsafe {
        handler::send(
            object,
            Some(a0),
            PacketKind::WhooshSoundMessage,
            |payload| sound_messages::init_whoosh_sound_message(payload, a1, a2),
        );
    }
}

pub(crate) fn tag_audio_play_group_priority_message(_: &Store) -> u16 {
    PacketKind::AudioPlayGroupPriorityMessage as u16
}

pub(crate) fn tag_audio_play_sound_group_gain_message(_: &Store) -> u16 {
    PacketKind::AudioPlaySoundGroupGainMessage as u16
}

pub(crate) fn tag_audio_play_sound_group_message(_: &Store) -> u16 {
    PacketKind::AudioPlaySoundGroupMessage as u16
}

pub(crate) fn tag_audio_play_sound_group_voice_message(_: &Store) -> u16 {
    PacketKind::AudioPlaySoundGroupVoiceMessage as u16
}

pub(crate) fn tag_audio_play_sound_location_message(_: &Store) -> u16 {
    PacketKind::AudioPlaySoundLocationMessage as u16
}

pub(crate) fn tag_builder_presence(_: &Store) -> u16 {
    PacketKind::BuilderPresence as u16
}

pub(crate) fn tag_editor_transform_change(_: &Store) -> u16 {
    PacketKind::EditorTransformChange as u16
}

pub(crate) fn tag_material_sound_event(_: &Store) -> u16 {
    PacketKind::MaterialSoundEvent as u16
}

pub(crate) fn tag_script_message(_: &Store) -> u16 {
    PacketKind::ScriptMessage as u16
}

pub(crate) fn tag_set_avatar_palette(_: &Store) -> u16 {
    PacketKind::SetAvatarPalette as u16
}

// Membership callbacks use the same sender as gameplay.
pub(crate) unsafe fn lich_send_client(online: Ptr) {
    use crate::online::online_utility::{
        online_utility_get_active_mods_string, online_utility_get_player_name,
    };
    unsafe {
        let name = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
        let mods = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
        let mods = mods.create(|out| online_utility_get_active_mods_string(out));
        let name = name.create(|out| online_utility_get_player_name(out));
        handler::send(online, None, PacketKind::PCSClientParametersMessage, |p| {
            membership_messages::full_pcs_client_parameters_message(p, &*name.cast(), &*mods.cast())
        });
    }
}

pub(crate) unsafe fn lich_send_build(online: Ptr, peer: Ptr) {
    use crate::version::version::{get_build_id, get_network_version};
    unsafe {
        let target = peer.add(1).read();
        handler::send(
            online,
            Some(target),
            PacketKind::PCSBuildVersionMessage,
            |p| {
                session_messages::full_pcs_build_version_message(
                    p,
                    get_build_id(),
                    &*get_network_version().cast(),
                )
            },
        );
    }
}

pub(crate) unsafe fn lich_signal_loaded(online: Ptr) {
    unsafe {
        handler::send(online, None, PacketKind::PCSLoadingCompletedMessage, |p| {
            session_messages::full_pcs_loading_completed_message(p)
        });
    }
}

pub(crate) unsafe fn lich_send_chat(online: Ptr, line: Ptr) {
    unsafe {
        handler::send(online, None, PacketKind::ChatEntryMessage, |p| {
            session_messages::full_chat_entry_message(p, &*line.cast())
        });
    }
}
