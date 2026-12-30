//! Game/avatar_control_manager from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: avatar_control_manager.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/avatar_control_manager.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view};

const AVATAR_CONTROL_MANAGER_CLIENT_REMOTE_SLOTS: usize = 0;
const REMOTE_SLOT_CONTROLLER_ID: usize = 0;
const REMOTE_SLOT_CAMERA_ID: usize = 4;
const SCENE_GRAPH_LEVEL: usize = 40;
const MOVEMENT_OBJECT_CONTROLLED: usize = 792;
const MOVEMENT_OBJECT_CAMERA_ID: usize = 1212;
const MOVEMENT_OBJECT_CONTROLLER_ID: usize = 1208;
const MOVEMENT_OBJECT_REMOTE: usize = 793;
const MOVEMENT_OBJECT_FOCUSED_CHARACTER: usize = 1224;
const CAMERA_OBJECT_CONTROLLED: usize = 648;
const ENGINE_AVATAR_IDS: usize = 20584;
const ENGINE_NUM_AVATARS: usize = 20568;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const MOVEMENT_OBJECT_IS_PLAYER: usize = 1488;
const PLAYER_STATE_OBJECT_ID: usize = 56;
const PLAYER_STATE_SCREEN: usize = 16;
const PLAYER_STATE_LOCAL_INDEX: usize = 8;
const PLAYER_STATE_CONTROLLER_ID: usize = 64;
const PLAYER_STATE_CAMERA_ID: usize = 68;
const PLAYER_STATE_IS_BOT: usize = 21;
const PLAYER_STATE_PEER_ID: usize = 4;
const MOVEMENT_OBJECT: u32 = 21u32;
const K_IN_GAME: u32 = 0u32;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Slot {
    controller: i32,
    camera: i32,
}

#[derive(Clone, Copy, Debug, Default)]
struct Player {
    actor: i32,
    screen: i32,
    local_index: u32,
    controller: i32,
    camera: i32,
    bot: bool,
    local: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Binding {
    actor: i32,
    slot: Slot,
    local: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role {
    Offline,
    Client,
    Host,
    Connecting,
}

trait Devices {
    fn local(&mut self, index: u32, camera: i32) -> Slot;
    fn virtual_slot(&mut self, actor: i32) -> Slot;
    fn exists(&self, actor: i32) -> bool;
}

fn assign(
    role: Role,
    split: bool,
    actors: &[i32],
    roster: &[Player],
    devices: &mut impl Devices,
) -> Vec<Binding> {
    let mut rows = Vec::with_capacity(actors.len().max(roster.len()));
    if role == Role::Offline {
        for (i, &actor) in actors.iter().enumerate() {
            let slot = Slot {
                controller: i as i32,
                camera: if split { i as i32 } else { 0 },
            };
            rows.push(Binding {
                actor,
                slot,
                local: true,
            });
        }
        return rows;
    }
    let mut locals = 0;
    for player in roster {
        if player.bot || player.actor == -1 {
            continue;
        }
        let slot = if player.local {
            locals += 1;
            devices.local(player.local_index, player.screen.saturating_sub(1).max(0))
        } else if role == Role::Client {
            devices.virtual_slot(player.actor)
        } else {
            Slot {
                controller: player.controller,
                camera: player.camera,
            }
        };
        if slot.controller != -1 && slot.camera != -1 && devices.exists(player.actor) {
            rows.push(Binding {
                actor: player.actor,
                slot,
                local: player.local,
            });
        }
    }
    // A client may receive the level's avatar before its player state.
    // Keep it off the first local controller even during this gap. Hosts
    // must leave unclaimed avatars alone, including any owned by bots.
    if role != Role::Host {
        for (i, &actor) in actors
            .iter()
            .filter(|&&id| !roster.iter().any(|p| p.actor == id))
            .enumerate()
        {
            let slot = if role == Role::Client {
                devices.virtual_slot(actor)
            } else {
                Slot {
                    controller: locals + i as i32,
                    camera: if split { i as i32 } else { 0 },
                }
            };
            rows.push(Binding {
                actor,
                slot,
                local: false,
            });
        }
    }
    rows
}

const _: () = {
    assert!(size_of::<Slot>() == 8);
    assert!(std::mem::offset_of!(Slot, controller) == REMOTE_SLOT_CONTROLLER_ID);
    assert!(std::mem::offset_of!(Slot, camera) == REMOTE_SLOT_CAMERA_ID);
};

struct Session {
    manager: Ptr,
    graph: Ptr,
}

unsafe extern "C" fn remote_slot(manager: Ptr, mut actor: i32) -> Slot {
    unsafe {
        let slot = ffi::map_at(
            manager.add(AVATAR_CONTROL_MANAGER_CLIENT_REMOTE_SLOTS),
            (&raw mut actor).cast(),
        )
        .cast::<Slot>();
        if (*slot).controller == -1 {
            let controller = ffi::input_allocate_remote_player_input(ffi::input_instance());
            let camera =
                ffi::active_cameras_create_virtual_camera_instance(ffi::active_cameras_instance());
            slot.write(Slot { controller, camera });
        }
        slot.read()
    }
}

impl Devices for Session {
    fn local(&mut self, index: u32, camera: i32) -> Slot {
        unsafe {
            let controller = ffi::input_get_local_player_input_id(ffi::input_instance(), index);
            // Set allocates the view lazily. Keep the current listener intact.
            let previous = ffi::active_cameras_get_id();
            ffi::active_cameras_set(camera);
            ffi::active_cameras_set(previous);
            Slot { controller, camera }
        }
    }
    fn virtual_slot(&mut self, actor: i32) -> Slot {
        unsafe { remote_slot(self.manager, actor) }
    }
    fn exists(&self, actor: i32) -> bool {
        unsafe { !self.actor(actor).is_null() }
    }
}

impl Session {
    unsafe fn actor(&self, id: i32) -> Ptr {
        unsafe {
            let avatar = crate::main::scenegraph::live_object(self.graph, id);
            if !avatar.is_null() && ffi::object_get_type(avatar) == MOVEMENT_OBJECT {
                avatar
            } else {
                NULL
            }
        }
    }
    unsafe fn change_script(&self, id: i32, pc: bool) -> Option<Ptr> {
        unsafe {
            let avatar = self.actor(id);
            if avatar.is_null() {
                return None;
            }
            let script = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let level = *self.graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>();
            let path = script.create(|dst| {
                if pc {
                    ffi::level_get_pc_script(dst, level, avatar);
                } else {
                    ffi::level_get_npc_script(dst, level, avatar);
                }
            });
            ffi::movement_object_change_control_script(avatar, path);
            // Script teardown can queue removal or replace the actor.
            (self.actor(id) == avatar).then_some(avatar)
        }
    }
    unsafe fn release(&self, id: i32) {
        unsafe {
            if let Some(avatar) = self.change_script(id, false) {
                *avatar.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() = false;
                *avatar.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>() = 0;
            }
        }
    }
    unsafe fn possess(&self, binding: Binding, split: bool, focus: &mut Focus) {
        unsafe {
            let Some(avatar) = self.change_script(binding.actor, true) else {
                return;
            };
            *avatar.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() = true;
            *avatar.add(MOVEMENT_OBJECT_CONTROLLER_ID).cast::<i32>() = binding.slot.controller;
            *avatar.add(MOVEMENT_OBJECT_REMOTE).cast::<bool>() = !binding.local;
            if binding.local {
                *avatar.add(MOVEMENT_OBJECT_FOCUSED_CHARACTER).cast::<bool>() =
                    focus.claim(split, || {
                        let name = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let key =
                            name.create(|dst| ffi::init_basic_string(dst, c_text(c"knocked_out")));
                        ffi::movement_object_as_get_int_var(avatar, key)
                            == crate::objects::movementobject::AWAKE
                    });
            }
            *avatar.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>() = binding.slot.camera;
        }
    }
    unsafe fn create_avatar(&self, editor: Ptr) -> bool {
        unsafe {
            let name = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let id = ffi::map_editor_create_object(
                editor,
                name.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        c_text(c"Data/Objects/IGF_Characters/IGF_TurnerActor.xml"),
                    );
                }),
            );
            let actor = self.actor(id);
            if actor.is_null() {
                return false;
            }
            let camera = ffi::active_cameras_get_camera(0);
            let mut pos = [0.0f32, 1.0, 0.0];
            let dst = pos.as_mut_ptr().cast();
            if !camera.is_null() {
                let object = ffi::camera_get_camera_object(camera);
                if object.is_null() {
                    ffi::camera_get_pos(camera).store(dst);
                } else {
                    pos = ffi::object_get_translation(object)
                        .cast::<[f32; 3]>()
                        .read_unaligned();
                }
            }
            ffi::object_set_translation(actor, pos.as_mut_ptr().cast());
            *actor.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>() = true;
            true
        }
    }
    unsafe fn refresh(&self, engine: Ptr) -> usize {
        unsafe {
            let ids = engine.add(ENGINE_AVATAR_IDS);
            ffi::scene_graph_get_player_character_i_ds(self.graph, ids);
            let count = view::elements::<4>(ids).len();
            *engine.add(ENGINE_NUM_AVATARS).cast::<i32>() = count as i32;
            count as usize
        }
    }
}

#[derive(Default)]
struct Focus {
    claimed: bool,
}
impl Focus {
    fn claim(&mut self, split: bool, awake: impl FnOnce() -> bool) -> bool {
        if self.claimed || (split && !awake()) {
            return false;
        }
        self.claimed = true;
        true
    }
}

unsafe fn roster(online: Ptr) -> Vec<Player> {
    unsafe {
        let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let list = tmp.create(|dst| {
            ffi::online_get_player_states(dst, online);
        });
        let players = view::elements::<72>(list);
        let peer = ffi::online_local_peer_id(online);
        (0..players.len())
            .map(|i| {
                let p = players.get(i);
                Player {
                    actor: *p.add(PLAYER_STATE_OBJECT_ID).cast(),
                    screen: *p.add(PLAYER_STATE_SCREEN).cast(),
                    local_index: *p.add(PLAYER_STATE_LOCAL_INDEX).cast(),
                    controller: *p.add(PLAYER_STATE_CONTROLLER_ID).cast(),
                    camera: *p.add(PLAYER_STATE_CAMERA_ID).cast(),
                    bot: *p.add(PLAYER_STATE_IS_BOT).cast(),
                    local: *p.add(PLAYER_STATE_PEER_ID) == peer,
                }
            })
            .collect()
    }
}

unsafe fn editor_camera(enabled: bool) {
    unsafe {
        let camera = ffi::active_cameras_get_camera(0);
        if camera.is_null() {
            return;
        }
        let obj = ffi::camera_get_camera_object(camera);
        if obj.is_null() {
            return;
        }
        let field = obj.add(CAMERA_OBJECT_CONTROLLED).cast::<bool>();
        if *field == enabled {
            return;
        }
        *field = enabled;
        if enabled {
            let mut pos = [0.0f32; 3];
            let dst = pos.as_mut_ptr().cast();
            ffi::camera_get_pos(camera).store(dst);
            ffi::object_set_translation(obj, dst);
        }
    }
}

pub(crate) unsafe extern "C" fn avatar_control_manager_update(manager: Ptr) {
    unsafe {
        let engine = ffi::engine_instance();
        let graph = ffi::engine_get_scene_graph(engine);
        if graph.is_null() {
            return;
        }
        let mut session = Session { manager, graph };
        let mut count = session.refresh(engine);
        let editor = *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>();
        let editing = !editor.is_null() && *editor.add(MAP_EDITOR_STATE).cast::<u32>() != K_IN_GAME;
        let online = ffi::online_instance();
        let active = ffi::online_is_active(online);
        let client = ffi::online_is_client(online);
        if !editing {
            if count == 0 && !client && !editor.is_null() && session.create_avatar(editor) {
                count = session.refresh(engine);
            }
            let input = ffi::input_instance();
            if active {
                ffi::input_set_up_for_x_players(
                    input,
                    ffi::online_local_lobby_player_count(online),
                    true,
                );
            } else {
                ffi::input_set_up_for_x_players_2(input, count as u32);
            }
        }
        // Take owned snapshots before entering script code. Changing control
        // can rebuild both the scene's player list and the connected roster.
        let roster = if active { roster(online) } else { Vec::new() };
        let actors = view::elements::<4>(engine.add(ENGINE_AVATAR_IDS))
            .read_slice::<i32>()
            .to_vec();
        if editing {
            for id in editor_candidates(actors, &roster) {
                if !active || ffi::online_is_local_avatar(online, id) {
                    session.release(id);
                }
            }
        } else {
            let role = if !active {
                Role::Offline
            } else if client {
                Role::Client
            } else if ffi::online_is_hosting(online) {
                Role::Host
            } else {
                Role::Connecting
            };
            let split = ffi::engine_get_split_screen(engine);
            let mut focus = Focus::default();
            for binding in assign(role, split, &actors, &roster, &mut session) {
                session.possess(binding, split, &mut focus);
            }
        }
        editor_camera(editing);
    }
}

fn editor_candidates(mut actors: Vec<i32>, roster: &[Player]) -> Vec<i32> {
    for p in roster {
        if !p.bot && p.actor != -1 && !actors.contains(&p.actor) {
            actors.push(p.actor);
        }
    }
    actors
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "LocalViewports",
        offline_camera_and_controller_order_follows_the_level,
        remote_camera_ids_are_local_to_each_machine,
        focus_only_tests_awake_in_split_views,
        editor_includes_late_players_once,
    );
    use super::*;
    struct TestDevices;
    impl Devices for TestDevices {
        fn local(&mut self, index: u32, camera: i32) -> Slot {
            Slot {
                controller: 40 + index as i32,
                camera,
            }
        }
        fn virtual_slot(&mut self, actor: i32) -> Slot {
            Slot {
                controller: 100 + actor,
                camera: 200 + actor,
            }
        }
        fn exists(&self, actor: i32) -> bool {
            actor != 99
        }
    }
    #[cfg_attr(test, test)]
    fn offline_camera_and_controller_order_follows_the_level() {
        let multi = assign(Role::Offline, true, &[7, 2], &[], &mut TestDevices);
        assert_eq!(
            multi[1],
            Binding {
                actor: 2,
                slot: Slot {
                    controller: 1,
                    camera: 1
                },
                local: true
            }
        );
        let shared = assign(Role::Offline, false, &[7, 2], &[], &mut TestDevices);
        assert_eq!(shared[1].slot.camera, 0);
    }
    #[cfg_attr(test, test)]
    fn remote_camera_ids_are_local_to_each_machine() {
        let roster = [
            Player {
                actor: 1,
                controller: 4,
                camera: 9,
                ..Default::default()
            },
            Player {
                actor: 2,
                local: true,
                local_index: 1,
                screen: 2,
                ..Default::default()
            },
            Player {
                actor: 3,
                bot: true,
                ..Default::default()
            },
            Player {
                actor: 99,
                ..Default::default()
            },
        ];
        let client = assign(Role::Client, true, &[1, 2, 3, 4], &roster, &mut TestDevices);
        assert_eq!(client.len(), 3);
        assert_eq!(
            client[0].slot,
            Slot {
                controller: 101,
                camera: 201
            }
        );
        assert_eq!(
            client[1].slot,
            Slot {
                controller: 41,
                camera: 1
            }
        );
        assert!(!client[2].local);
        assert_eq!(client[2].actor, 4);
        let host = assign(Role::Host, true, &[1, 2, 3, 4], &roster, &mut TestDevices);
        assert_eq!(host.len(), 2);
        assert_eq!(
            host[0].slot,
            Slot {
                controller: 4,
                camera: 9
            }
        );
    }

    #[cfg_attr(test, test)]
    fn focus_only_tests_awake_in_split_views() {
        let mut focus = Focus::default();
        assert!(!focus.claim(true, || false));
        assert!(focus.claim(true, || true));
        assert!(!focus.claim(true, || panic!()));
        assert!(Focus::default().claim(false, || panic!()));
    }
    #[cfg_attr(test, test)]
    fn editor_includes_late_players_once() {
        let mut roster = [7, 9, 3, 6, -1, 9].map(|actor| Player {
            actor,
            ..Default::default()
        });
        roster[2].bot = true;
        assert_eq!(editor_candidates(vec![6, 7], &roster), [6, 7, 9]);
    }
}
