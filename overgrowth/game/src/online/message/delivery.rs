// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Delivery lanes, authority and press ordering for Overdone's GNS protocol.
//! Rules are pure and shared by the live worker and the wire comparison.
use super::kind::PacketKind;

#[repr(C)]
pub struct Key {
    pub count: i32,
    pub depth_count: i32,
    pub depth: f32,
}

pub fn key_changed(local: &Key, previous: &Key) -> bool {
    (local.depth - previous.depth).abs() > 0.05
        || (local.depth == 0.) != (previous.depth == 0.)
        || (local.count > 0) != (previous.count > 0)
        || (local.depth_count > 0) != (previous.depth_count > 0)
}

pub fn key_apply(
    counts: &mut [i32; 256],
    id: u8,
    count: u16,
    depth_count: u16,
    depth: f32,
    key: &mut Key,
) -> bool {
    let previous = &mut counts[id as usize];
    // Keep press and release on separate game frames, even after a burst.
    let n = i32::from(count);
    if *previous == 1 || n < *previous {
        return false;
    }
    *previous = n;
    *key = Key {
        count: n,
        depth_count: depth_count.into(),
        depth,
    };
    true
}

pub fn host_only(tag: u16) -> bool {
    use PacketKind::*;
    matches!(
        PacketKind::decode(tag),
        None | Some(
            TestMessage
                | SetObjectEnabledMessage
                | PCSSessionParametersMessage
                | PCSAssignPlayerID
                | PCSFileTransferMetadataMessage
                | SetPlayerState
                | RemovePlayerState
                | MorphTargetUpdate
                | ItemUpdate
                | EnvObjectUpdate
                | CutLine
                | AngelscriptData
                | HostSessionFlag
                | CampaignScale
                | TimedSlowMotion
                | CreateEntity
                | RemoveObject
                | BuildStateMessage
                | LevelFileChunk
                | ItemHit
                | ItemDrop
        )
    )
}

#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct Route {
    pub lane: i32,
    pub reliable: bool,
    pub flush: bool,
}

pub fn route(tag: u16, reliable: bool, last: bool) -> Route {
    use PacketKind::*;
    let tag = PacketKind::decode(tag);
    let lane = match tag {
        Some(
            CharacterSnapshots
            | ItemUpdate
            | EnvObjectUpdate
            | MorphTargetUpdate
            | CameraTransformMessage,
        ) => 1,
        Some(
            AudioPlaySoundGroupMessage
            | AudioPlaySoundGroupGainMessage
            | AudioPlaySoundGroupRelativeMessage
            | AudioPlaySoundGroupRelativeGainMessage
            | AudioPlaySoundGroupVoiceMessage
            | AudioPlayGroupPriorityMessage
            | AudioPlaySoundLocationMessage
            | AudioPlaySoundImpactItemMessage
            | AudioPlaySoundMessage
            | MaterialSoundEvent
            | WhooshSoundMessage,
        ) => 2,
        _ => 0,
    };
    let immediate = matches!(
        tag,
        Some(HitRequest | HitResult | OwnerOverride | ItemLaunch)
    );
    Route {
        lane,
        reliable: reliable && lane != 2,
        flush: last || immediate,
    }
}

pub fn audience(broadcast: bool, target: u8, receiver: u8, ready: bool) -> bool {
    ready && (broadcast || target == receiver)
}

/// Operations can disconnect a session. Never access the next stage if
/// the worker stopped at the preceding stage.
pub trait Worker {
    fn active(&self) -> bool;
    fn sent(&self) -> u64;
    fn update(&mut self);
    fn receive(&mut self) -> i32;
    fn send(&mut self);
    fn flush(&mut self);
    fn collect(&mut self);
}

pub fn run(session: &mut impl Worker) {
    while session.active() {
        let before = session.sent();
        session.update();
        if !session.active() {
            break;
        }
        let received = session.receive();
        if !session.active() {
            break;
        }
        session.send();
        if !session.active() {
            break;
        }
        session.flush();
        if received == 0 && session.sent() == before {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        session.collect();
    }
}
