// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online.
// SPDX-License-Identifier: Apache-2.0
//! The protocol tag order is shared by message creation, routing and
//! validation. The SDK type table is checked against this list at build time.
macro_rules! message_table {
    ($($name:ident,)*) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        #[repr(u16)]
        pub enum PacketKind { $($name,)* }

        impl PacketKind {
            pub const COUNT: usize = [$(PacketKind::$name,)*].len();

            pub fn decode(tag:u16)->Option<Self>{
                const TABLE:&[PacketKind]=&[$(PacketKind::$name,)*];
                TABLE.get(tag as usize).copied()
            }
        }
    };
}
message_table! {
    TestMessage,
    AudioPlayGroupPriorityMessage,
    AudioPlaySoundLoopMessage,
    AudioPlaySoundGroupGainMessage,
    AudioPlaySoundLocationMessage,
    AudioPlaySoundMessage,
    AudioPlaySoundLoopAtLocationMessage,
    AudioPlaySoundGroupRelativeMessage,
    AudioPlaySoundGroupMessage,
    AudioPlaySoundGroupVoiceMessage,
    AudioPlaySoundImpactItemMessage,
    AudioPlaySoundGroupRelativeGainMessage,
    WhooshSoundMessage,
    ChatEntryMessage,
    SetObjectEnabledMessage,
    PlayerInputMessage,
    AttachToMessage,
    CameraTransformMessage,
    CharacterSnapshots,
    PCSBuildVersionRequestMessage,
    PCSBuildVersionMessage,
    PCSLoadingCompletedMessage,
    PCSSessionParametersMessage,
    PCSClientParametersMessage,
    PCSAssignPlayerID,
    PCSFileTransferMetadataMessage,
    SetPlayerState,
    RemovePlayerState,
    SPStringMessage,
    SPUnionMessage,
    SPRemoveMessage,
    SPRenameMessage,
    MorphTargetUpdate,
    ItemUpdate,
    EnvObjectUpdate,
    CutLine,
    AngelscriptData,
    AngelscriptObjectData,
    MaterialSoundEvent,
    HostSessionFlag,
    TimedSlowMotion,
    CreateEntity,
    RemoveObject,
    SetAvatarPalette,
    SendLevelMessage,
    EditorTransformChange,
    Ping,
    Pong,
    HitRequest,
    HitResult,
    OwnerOverride,
    ItemLaunch,
    ItemHit,
    ItemDrop,
    AvatarCharacter,
    ItemUnstick,
    ScriptMessage,
    EditBatch,
    BuildStateMessage,
    BuilderPresence,
    BuildRequest,
    LevelFileChunk,
    LobbyControl,
    CampaignScale,
}
