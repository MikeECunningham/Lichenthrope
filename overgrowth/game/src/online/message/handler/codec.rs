//! Each wire tag selects a Rust implementation at compile time. There is
//! no symbol lookup or reinterpretation of function pointers. Keep the
//! protocol number and allocation layout of each type under static checks.
use super::{Codec, PacketKind, Ptr};
use crate::online::message::wire::messages::{self, *};

use super::{Payload, Reader, Writer};

impl Codec {
    // The store constructs one value in a stable slot. It retires that
    // value once after all references and in-flight calls have finished.
    const fn typed<T: Payload>() -> Self {
        unsafe extern "C" fn initialize<T: Payload>(slot: Ptr) -> Ptr {
            unsafe { T::initialize(slot.cast()) };
            slot
        }
        unsafe extern "C" fn retire<T: Payload>(p: Ptr) {
            unsafe { (&mut *p.cast::<T>()).retire() }
        }
        unsafe fn serialize<T: Payload>(p: Ptr) -> Writer {
            unsafe { (&*p.cast::<T>()).serialize() }
        }
        unsafe fn deserialize<T: Payload>(p: Ptr, data: Reader<'_>) {
            unsafe { (&mut *p.cast::<T>()).deserialize(data) }
        }
        unsafe extern "C" fn execute<T: Payload>(reference: Ptr, p: Ptr, peer: u8) {
            unsafe { (&mut *p.cast::<T>()).dispatch(reference, peer) }
        }
        Self {
            size: size_of::<T>(),
            align: align_of::<T>(),
            construct: initialize::<T>,
            destroy: retire::<T>,
            serialize: serialize::<T>,
            deserialize: deserialize::<T>,
            execute: execute::<T>,
        }
    }
}

macro_rules! packet {
    ($tag:literal, $module:ident :: $name:ident, $bytes:literal, $align:literal) => {{
        const _: () = {
            assert!(PacketKind::$name as usize == $tag);
            assert!(size_of::<$module::$name>() == $bytes);
            assert!(align_of::<$module::$name>() == $align);
        };
        Codec::typed::<$module::$name>()
    }};
}

// The input, attachment, camera and pose codecs already work directly on
// variable payload buffers. Keep their typed function items in this table.
pub(super) static TABLE: [Codec; PacketKind::COUNT] = [
    packet!(0, session_messages::TestMessage, 40, 8),
    packet!(1, sound_messages::AudioPlayGroupPriorityMessage, 56, 8),
    packet!(2, sound_messages::AudioPlaySoundLoopMessage, 48, 8),
    packet!(3, sound_messages::AudioPlaySoundGroupGainMessage, 56, 8),
    packet!(4, sound_messages::AudioPlaySoundLocationMessage, 56, 8),
    packet!(5, sound_messages::AudioPlaySoundMessage, 40, 8),
    packet!(
        6,
        sound_messages::AudioPlaySoundLoopAtLocationMessage,
        56,
        8
    ),
    packet!(7, sound_messages::AudioPlaySoundGroupRelativeMessage, 40, 8),
    packet!(8, sound_messages::AudioPlaySoundGroupMessage, 56, 8),
    packet!(9, sound_messages::AudioPlaySoundGroupVoiceMessage, 48, 8),
    packet!(10, sound_messages::AudioPlaySoundImpactItemMessage, 40, 4),
    packet!(
        11,
        sound_messages::AudioPlaySoundGroupRelativeGainMessage,
        48,
        8
    ),
    packet!(12, sound_messages::WhooshSoundMessage, 16, 4),
    packet!(13, session_messages::ChatEntryMessage, 40, 8),
    packet!(14, session_messages::SetObjectEnabledMessage, 16, 4),
    {
        use crate::online::message::player_input_message as data;
        const _: () = assert!(PacketKind::PlayerInputMessage as usize == 15);
        Codec {
            size: 24,
            align: 4,
            construct: data::player_input_message_construct,
            destroy: data::player_input_message_destroy,
            serialize: data::player_input_message_serialize,
            deserialize: data::player_input_message_deserialize,
            execute: data::player_input_message_execute,
        }
    },
    {
        use crate::online::message::attach_to_message as data;
        const _: () = assert!(PacketKind::AttachToMessage as usize == 16);
        Codec {
            size: 368,
            align: 8,
            construct: data::attach_to_message_construct,
            destroy: data::attach_to_message_destroy,
            serialize: data::attach_to_message_serialize,
            deserialize: data::attach_to_message_deserialize,
            execute: data::attach_to_message_execute,
        }
    },
    {
        use crate::online::message::camera_transform_message as data;
        const _: () = assert!(PacketKind::CameraTransformMessage as usize == 17);
        Codec {
            size: 72,
            align: 4,
            construct: data::camera_transform_message_construct,
            destroy: data::camera_transform_message_destroy,
            serialize: data::camera_transform_message_serialize,
            deserialize: data::camera_transform_message_deserialize,
            execute: data::camera_transform_message_execute,
        }
    },
    {
        use crate::online::message::character_snapshots as data;
        const _: () = assert!(PacketKind::CharacterSnapshots as usize == 18);
        Codec {
            size: 32,
            align: 8,
            construct: data::character_snapshots_construct,
            destroy: data::character_snapshots_destroy,
            serialize: data::character_snapshots_serialize,
            deserialize: data::character_snapshots_deserialize,
            execute: data::character_snapshots_execute,
        }
    },
    packet!(19, session_messages::PCSBuildVersionRequestMessage, 8, 4),
    packet!(20, session_messages::PCSBuildVersionMessage, 48, 8),
    packet!(21, session_messages::PCSLoadingCompletedMessage, 40, 8),
    packet!(22, membership_messages::PCSSessionParametersMessage, 64, 8),
    packet!(23, membership_messages::PCSClientParametersMessage, 160, 8),
    packet!(24, messages::PCSAssignPlayerID, 12, 4),
    packet!(
        25,
        membership_messages::PCSFileTransferMetadataMessage,
        80,
        8
    ),
    packet!(26, membership_messages::SetPlayerState, 80, 8),
    packet!(27, session_messages::RemovePlayerState, 12, 4),
    packet!(28, param_messages::SPStringMessage, 120, 8),
    packet!(29, param_messages::SPUnionMessage, 96, 8),
    packet!(30, param_messages::SPRemoveMessage, 48, 8),
    packet!(31, param_messages::SPRenameMessage, 80, 8),
    packet!(32, object_messages::MorphTargetUpdate, 148, 4),
    packet!(33, object_messages::ItemUpdate, 80, 4),
    packet!(34, object_messages::EnvObjectUpdate, 80, 4),
    packet!(35, data_messages::CutLine, 120, 8),
    packet!(36, data_messages::AngelscriptData, 48, 8),
    packet!(37, data_messages::AngelscriptObjectData, 40, 8),
    packet!(38, sound_messages::MaterialSoundEvent, 64, 8),
    packet!(39, messages::HostSessionFlag, 16, 4),
    packet!(40, messages::TimedSlowMotion, 20, 4),
    packet!(41, object_messages::CreateEntity, 64, 8),
    packet!(42, session_messages::RemoveObject, 16, 4),
    packet!(43, object_messages::SetAvatarPalette, 28, 4),
    packet!(44, session_messages::SendLevelMessage, 40, 8),
    packet!(45, object_messages::EditorTransformChange, 52, 4),
    packet!(46, messages::Ping, 24, 8),
    packet!(47, messages::Pong, 32, 8),
    packet!(48, messages::HitRequest, 120, 8),
    packet!(49, messages::HitResult, 56, 8),
    packet!(50, messages::OwnerOverride, 28, 4),
    packet!(51, messages::ItemLaunch, 80, 4),
    packet!(52, messages::ItemHit, 184, 8),
    packet!(53, messages::ItemDrop, 16, 4),
    packet!(54, messages::AvatarCharacter, 48, 8),
    packet!(55, messages::ItemUnstick, 16, 4),
    packet!(56, session_messages::ScriptMessage, 80, 8),
    packet!(57, edit_messages::EditBatch, 48, 8),
    packet!(58, edit_messages::BuildStateMessage, 56, 8),
    packet!(59, edit_messages::BuilderPresence, 56, 8),
    packet!(60, edit_messages::BuildRequest, 12, 4),
    packet!(61, edit_messages::LevelFileChunk, 80, 8),
    packet!(62, messages::LobbyControl, 40, 8),
    packet!(63, session_messages::CampaignScale, 40, 4),
];
