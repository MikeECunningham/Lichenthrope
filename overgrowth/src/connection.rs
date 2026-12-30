// SPDX-License-Identifier: Apache-2.0
//! Host-side client admission and the transition from lobby to world.
//! The native actor keeps the typed PCS packets. The state, the order of
//! outgoing messages and the exact reject/accept decisions are defined here.
use Action::*;
use std::marker::PhantomData;
#[cfg(not(lich_client))]
use std::ffi::c_void;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
enum Phase {
    Finished = -1,
    CheckVersion = 0,
    Handshake,
    Lobby,
    Sync,
    Waiting,
    Established,
    Suspended,
}
impl Phase {
    fn read(value: i32) -> Self {
        match value {
            0 => Self::CheckVersion,
            1 => Self::Handshake,
            2 => Self::Lobby,
            3 => Self::Sync,
            4 => Self::Waiting,
            5 => Self::Established,
            6 => Self::Suspended,
            _ => Self::Finished,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
enum Action {
    VersionQuery,
    SessionParameters,
    LevelFile,
    LevelMetadata,
    GetPeer,
    AssignId,
    Rename,
    RestorePeer,
    AddParty,
    Log,
    LocalChat,
    PublicChat,
    ClientOutdated,
    HostOutdated,
    ModsMismatch,
    Disconnect,
    LateDisabled,
    LobbyFull,
    AssignAvatars,
    CompleteLoad,
    Broadcast,
    PlayerList,
    CurrentState,
}
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Field<'a> {
    ptr: *const u8,
    len: usize,
    borrow: PhantomData<&'a [u8]>,
}
impl<'a> From<&'a str> for Field<'a> {
    fn from(value: &'a str) -> Self {
        Self {
            ptr: value.as_ptr(),
            len: value.len(),
            borrow: PhantomData,
        }
    }
}
impl<'a> Field<'a> {
    fn bytes(self) -> &'a [u8] {
        if self.len == 0 {
            return &[];
        }
        // SAFETY: PendingAdapter keeps the frame strings alive, including
        // the pre-sanitization copy of the player name, through this call.
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
    fn read(self) -> &'a str {
        std::str::from_utf8(self.bytes()).unwrap_or_default()
    }
}
#[repr(C)]
pub(crate) struct Inputs<'a> {
    name: Field<'a>,
    remote_version: Field<'a>,
    host_version: Field<'a>,
    remote_mods: Field<'a>,
    host_mods: Field<'a>,
    remote_build: i32,
    host_build: i32,
    version_requested: bool,
    received_version: bool,
    received_params: bool,
    finished_loading: bool,
    waiting: bool,
    level_present: bool,
    force_start: bool,
    migration_busy: bool,
    migration_join: bool,
    late: bool,
    client_older: bool,
    valid_name: bool,
}
type Effects<'a> = dyn FnMut(Action, &str) -> bool + 'a;
impl Inputs<'_> {
    fn enter(&self, p: Phase, emit: &mut Effects) {
        match p {
            Phase::CheckVersion if !self.version_requested => {
                emit(VersionQuery, "");
            }
            Phase::Handshake => {
                emit(SessionParameters, "");
            }
            Phase::Sync => {
                emit(LevelFile, "");
                emit(LevelMetadata, "");
            }
            Phase::Established => {
                if !emit(GetPeer, "") {
                    return;
                }
                emit(AssignAvatars, "");
                emit(CompleteLoad, "");
                emit(Broadcast, "");
                emit(PublicChat, &format!("{} just joined!", self.name.read()));
                emit(PlayerList, "");
                emit(CurrentState, "");
            }
            _ => {}
        }
    }
    fn version(&self, emit: &mut Effects) -> Phase {
        let ours = self.host_version.read();
        if self.remote_version.bytes() == self.host_version.bytes() {
            if self.remote_build != self.host_build {
                emit(
                    Log,
                    &format!(
                        "Matching Overgrowth Online {ours} with different build IDs: client {}, host {}",
                        self.remote_build, self.host_build
                    ),
                );
            }
            return Phase::Handshake;
        }
        let theirs = if self.remote_version.len == 0 {
            "an older version"
        } else {
            self.remote_version.read()
        };
        emit(
            LocalChat,
            &format!(
                "A player with Overgrowth Online {theirs} tried to join; you have {ours}. Everyone needs the same version and network protocol."
            ),
        );
        emit(
            Log,
            &format!("Overgrowth Online version mismatch: client {theirs}, host {ours}"),
        );
        emit(
            if self.client_older {
                ClientOutdated
            } else {
                HostOutdated
            },
            "",
        );
        Phase::Finished
    }
    fn admit(&self, emit: &mut Effects) -> Phase {
        let name = if self.valid_name {
            self.name.read()
        } else {
            emit(Rename, "InvalidName");
            "InvalidName"
        };
        if self.remote_mods.bytes() != self.host_mods.bytes() {
            emit(
                LocalChat,
                &format!(
                    "\"{name}\" tried to connect, but was rejected entry due to a mod mismatch"
                ),
            );
            emit(
                LocalChat,
                &format!(" - Expected mods: \"{}\"", self.host_mods.read()),
            );
            emit(
                LocalChat,
                &format!(" - Client's mods: \"{}\"", self.remote_mods.read()),
            );
            emit(ModsMismatch, "");
            return Phase::Suspended;
        }
        if !emit(GetPeer, "") {
            return Phase::Finished;
        }
        emit(AssignId, "");
        if self.migration_join {
            if !emit(RestorePeer, "") {
                emit(Disconnect, "");
                return Phase::Suspended;
            }
        } else if self.migration_busy {
            emit(Disconnect, "");
            return Phase::Suspended;
        } else if !emit(AddParty, "") {
            emit(
                if !self.waiting && !self.late {
                    LateDisabled
                } else {
                    LobbyFull
                },
                "",
            );
            return Phase::Suspended;
        }
        if self.waiting {
            Phase::Lobby
        } else {
            Phase::Sync
        }
    }
    fn step(&self, phase: Phase, initial: bool, emit: &mut Effects) -> Phase {
        // StateMachine's first update enters its start state. Only on
        // subsequent ticks may the pending packet advance that state.
        if initial {
            self.enter(phase, emit);
            return phase;
        }
        let next = match phase {
            Phase::CheckVersion if self.received_version => self.version(emit),
            Phase::Handshake if self.received_params => self.admit(emit),
            Phase::Lobby if !self.waiting && self.level_present => Phase::Sync,
            Phase::Sync if self.finished_loading => Phase::Waiting,
            Phase::Waiting if self.force_start => Phase::Established,
            Phase::Established => Phase::Finished,
            _ => return phase,
        };
        self.enter(next, emit);
        next
    }
}

pub(crate) fn lich_connect_step(
    phase: i32,
    initial: bool,
    inputs: &Inputs,
    mut emit: impl FnMut(i32, &str) -> i32,
) -> i32 {
    inputs.step(Phase::read(phase), initial, &mut |action, value| {
        emit(action as i32, value) != 0
    }) as i32
}

#[cfg(not(lich_client))]
#[unsafe(export_name = "lich_connect_step")]
extern "C" fn fixture_step(
    phase: i32, initial: bool, inputs: &Inputs, ctx: *mut c_void,
    emit: extern "C" fn(*mut c_void, i32, Field) -> i32,
) -> i32 {
    lich_connect_step(phase, initial, inputs, |action, value| emit(ctx, action, value.into()))
}

#[repr(C)]
pub(crate) struct PartyMember {
    pub(crate) local: u32,
    pub(crate) peer: u8,
}
#[cfg(not(lich_client))]
#[unsafe(export_name = "lich_connect_initial")]
unsafe extern "C" fn fixture_initial(reset:bool, park:bool, peer:u8, rows:*const PartyMember, len:usize,primary:&mut usize) -> i32 {
    let rows = if len == 0 { &[] } else { unsafe { std::slice::from_raw_parts(rows,len) } };
    lich_connect_initial(reset, park, peer, rows, primary)
}

pub(crate) fn lich_connect_initial(
    reset: bool, park: bool, peer: u8, members: &[PartyMember], primary: &mut usize,
) -> i32 {
    let len = members.len();
    *primary = len;
    if park {
        return Phase::Lobby as i32;
    }
    if !reset || len == 0 {
        return Phase::CheckVersion as i32;
    }
    for (i, p) in members.iter().enumerate() {
        if p.peer == peer && (*primary == len || p.local == 0) {
            *primary = i;
        }
    }
    // Existing split-screen parties keep their roster through map changes.
    if *primary < len {
        Phase::Sync as i32
    } else {
        Phase::CheckVersion as i32
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_connect_order(peers: *mut u8, len: usize) {
    if len > 1 {
        // SAFETY: manager owns an array with one byte per possible peer.
        unsafe { std::slice::from_raw_parts_mut(peers, len) }.sort_unstable();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> Inputs<'static> {
        Inputs {
            name: "Rabbit".into(),
            remote_version: "a".into(),
            host_version: "a".into(),
            remote_mods: "Mods".into(),
            host_mods: "Mods".into(),
            remote_build: 14,
            host_build: 14,
            version_requested: false,
            received_version: true,
            received_params: true,
            finished_loading: true,
            waiting: true,
            level_present: true,
            force_start: true,
            migration_busy: false,
            migration_join: false,
            late: true,
            client_older: false,
            valid_name: true,
        }
    }
    fn trace(
        i: &Inputs,
        phase: Phase,
        initial: bool,
        reject: Option<Action>,
    ) -> (Phase, Vec<Action>) {
        let mut events = vec![];
        let next = i.step(phase, initial, &mut |a, _| {
            events.push(a);
            reject != Some(a)
        });
        (next, events)
    }
    #[test]
    fn handshake_and_world_boot_keep_native_tick_boundaries() {
        let mut i = input();
        use Phase::*;
        assert_eq!(
            trace(&i, CheckVersion, true, None),
            (CheckVersion, vec![VersionQuery])
        );
        assert_eq!(
            trace(&i, CheckVersion, false, None),
            (Handshake, vec![SessionParameters])
        );
        assert_eq!(
            trace(&i, Handshake, false, None),
            (Lobby, vec![GetPeer, AssignId, AddParty])
        );
        assert_eq!(trace(&i, Lobby, false, None), (Lobby, vec![]));
        i.waiting = false;
        assert_eq!(
            trace(&i, Lobby, false, None),
            (Sync, vec![LevelFile, LevelMetadata])
        );
        assert_eq!(trace(&i, Sync, false, None), (Waiting, vec![]));
        assert_eq!(
            trace(&i, Waiting, false, None),
            (
                Established,
                vec![
                    GetPeer,
                    AssignAvatars,
                    CompleteLoad,
                    Broadcast,
                    PublicChat,
                    PlayerList,
                    CurrentState
                ]
            )
        );
        assert_eq!(trace(&i, Established, false, None), (Finished, vec![]));
    }
    #[test]
    fn release_and_wire_protocol_override_build_id() {
        let mut i = input();
        i.remote_build = 11;
        i.version_requested = true;
        assert_eq!(trace(&i, Phase::CheckVersion, true, None).1, []);
        assert_eq!(
            trace(&i, Phase::CheckVersion, false, None).1,
            [Log, SessionParameters]
        );
        i.remote_version = "b".into();
        assert_eq!(
            trace(&i, Phase::CheckVersion, false, None).1,
            [LocalChat, Log, HostOutdated]
        );
        i.client_older = true;
        assert_eq!(
            trace(&i, Phase::CheckVersion, false, None).1,
            [LocalChat, Log, ClientOutdated]
        );
    }
    #[test]
    fn mismatch_precedes_assignment_and_missing_peer_stops_cleanly() {
        let mut i = input();
        i.valid_name = false;
        i.remote_mods = "different".into();
        assert_eq!(
            trace(&i, Phase::Handshake, false, None),
            (
                Phase::Suspended,
                vec![Rename, LocalChat, LocalChat, LocalChat, ModsMismatch]
            )
        );
        i.remote_mods = i.host_mods;
        assert_eq!(
            trace(&i, Phase::Handshake, false, Some(GetPeer)),
            (Phase::Finished, vec![Rename, GetPeer])
        );
    }
    #[test]
    fn migration_reservations_preempt_ordinary_join_and_never_fall_back() {
        let mut i = input();
        i.migration_busy = true;
        assert_eq!(
            trace(&i, Phase::Handshake, false, None).1,
            [GetPeer, AssignId, Disconnect]
        );
        i.migration_join = true;
        assert_eq!(
            trace(&i, Phase::Handshake, false, Some(RestorePeer)).1,
            [GetPeer, AssignId, RestorePeer, Disconnect]
        );
        assert_eq!(
            trace(&i, Phase::Handshake, false, None).1,
            [GetPeer, AssignId, RestorePeer]
        );
    }
    #[test]
    fn resets_choose_primary_controller_and_only_admit_new_peers() {
        let rows = [
            PartyMember { peer: 4, local: 1 },
            PartyMember { peer: 4, local: 0 },
        ];
        let mut index = 100;
        assert_eq!(
            lich_connect_initial(true, false, 4, &rows, &mut index),
            Phase::Sync as i32
        );
        assert_eq!(index, 1);
        assert_eq!(
            lich_connect_initial(true, false, 3, &rows, &mut index),
            Phase::CheckVersion as i32
        );
        assert_eq!(index, 2);
        assert_eq!(
            lich_connect_initial(true, true, 4, &rows, &mut index),
            Phase::Lobby as i32
        );
        let mut peers = [4, 10, 1];
        lich_connect_order(peers.as_mut_ptr(), peers.len());
        assert_eq!(peers, [1, 4, 10]);
    }
}
