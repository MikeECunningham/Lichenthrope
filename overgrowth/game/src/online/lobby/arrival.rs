//! A confirmed arrival is an input, not a network side effect. Resolve it
//! through the normal local-controller and hot-spawn path on every machine.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Arrival {
    pub id: u32,
    pub index: u32,
    pub team: i32,
    pub policy: i32,
    pub ledge_assist: bool,
    pub name: String,
}

impl Arrival {
    pub fn valid(&self) -> bool {
        self.id < u32::MAX - 1
            && (1..32).contains(&self.index)
            && (1..=4096).contains(&self.team)
            && (0..=2).contains(&self.policy)
            && crate::roster::valid_name(&self.name)
    }

    /// # Safety
    /// Call on the engine thread at a confirmed simulation boundary. All
    /// controllers in this request must belong to the same new party.
    pub unsafe fn apply(rows: &[Self]) -> Result<(), String> {
        if rows.is_empty() {
            return Ok(());
        }
        unsafe {
            let net = crate::services::online_instance();
            if !crate::timeline::active()
                || !ffi::online_is_hosting(net)
                || !ffi::online_is_local_only_session(net)
                || ffi::online_lobby_waiting(net)
            {
                return Err("Player arrival outside a simulated match.".into());
            }
            let session = net.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
            let mut ids = crate::online::roster::seats(session)
                .into_iter()
                .map(|p| p.id)
                .collect::<std::collections::BTreeSet<_>>();
            let count = online_local_lobby_player_count(net);
            for (n, row) in rows.iter().enumerate() {
                if !row.valid() || row.index != count + n as u32 || !ids.insert(row.id) {
                    return Err("Invalid or already occupied arrival slot.".into());
                }
            }
            for row in rows {
                crate::timeline::views::join_assist(row.index, row.ledge_assist);
                crate::online::host_values::with_string(row.name.as_bytes(), |name| {
                    add_controller(net, name, Some(row), true);
                });
            }
        }
        Ok(())
    }

    /// # Safety
    /// Called on the engine thread after seat-authorized commands have been
    /// resolved for this tick, without a borrowed script context.
    pub unsafe fn admit() -> bool {
        let mut changed = false;
        while let Some((id, policy)) = crate::timeline::events::take_admission() {
            changed |= unsafe { party::admit(crate::services::online_instance(), id, policy) };
        }
        changed
    }

    pub(crate) unsafe fn install(&self, net: Ptr, name: Ptr) {
        unsafe {
            let mut id = self.id;
            let session = net.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
            let player = ffi::unordered_map_at_2(
                session.add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut id).cast(),
            );
            *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() = self.id;
            *player.add(PLAYER_STATE_PEER_ID) = ffi::online_local_peer_id(net);
            *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() = self.index;
            *player.add(PLAYER_STATE_TEAM).cast::<i32>() = self.team;
            *player.add(PLAYER_STATE_SCREEN).cast::<i32>() = self.index as i32 + 1;
            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() = -1;
            *player.add(PLAYER_STATE_CAMERA_ID).cast::<i32>() = self.index as i32;
            *player.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>() =
                ffi::input_get_local_player_input_id(ffi::input_instance(), self.index);
            ffi::basic_string_assign_2(player.add(PLAYER_STATE_PLAYERNAME), name);
            // The next lobby broadcast reads guest names from the profile table.
            // Bind the confirmed name before that sync can roll a local one.
            ffi::local_profiles_set_guest_name(id, name);
            let next = &mut *net.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>();
            *next = (*next).max(self.id + 1);
            party::arrival(self);
            online_sync_lobby_slot_definitions(net);
            // The waiting room uses private receipt IDs. The simulation
            // always addresses slots the same way as the initial invite.
            let slot = online_get_lobby_slot(net, id);
            if !slot.is_null() {
                crate::online::host_values::with_string(format!("link-{id}").as_bytes(), |alias| {
                    ffi::basic_string_assign_2(slot.add(LOBBY_SLOT_UID), alias);
                });
            }
        }
    }
}

// The player table and the spare-avatar lists are not scene objects.
// Preserve only their logical bindings, never a device, connection or
// camera pointer. Rewinding may remove a suffix of confirmed arrivals.
// A later seek can recreate the suffix without running spawn scripts twice.
#[derive(Clone, Default, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Seats {
    joined: Vec<Arrival>,
    assist: Option<u32>,
    actors: Vec<i32>,
    free: Vec<i32>,
    taken: Vec<i32>,
    views: u32,
    next: u32,
}

impl Seats {
    pub(crate) unsafe fn snapshot() -> Self {
        unsafe {
            let net = crate::online::online::checkpoint_session();
            let session = net.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
            if session.is_null() || !ffi::online_is_local_only_session(net) {
                return Self::default();
            }
            let vector = |field| {
                let v = view::elements::<4>(session.add(field));
                (0..v.len())
                    .map(|i| v.get(i).cast::<i32>().read())
                    .collect()
            };
            let joined = party::joined();
            let actors = joined
                .iter()
                .map(|row| {
                    let states = session.add(ONLINE_SESSION_PLAYER_STATES);
                    let mut id = row.id;
                    if ffi::unordered_map_count(states, (&raw mut id).cast()) == 0 {
                        return -1;
                    }
                    ffi::unordered_map_at_2(states, (&raw mut id).cast())
                        .add(PLAYER_STATE_OBJECT_ID)
                        .cast::<i32>()
                        .read()
                })
                .collect();
            Self {
                joined,
                assist: crate::timeline::views::ledge_mask(),
                actors,
                views: crate::graphics::camera::active::count() as u32,
                free: vector(ONLINE_SESSION_FREE_AVATARS),
                taken: vector(ONLINE_SESSION_TAKEN_AVATARS),
                next: net.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>().read(),
            }
        }
    }

    pub(crate) fn contains(&self, id: u32) -> bool {
        self.joined.iter().any(|r| r.id == id)
    }

    pub(crate) fn compatible(&self, have: &Self) -> bool {
        self.actors.len() == self.joined.len()
            && self.joined.len() < 32
            && self.joined.iter().enumerate().all(|(n, r)| {
                r.valid()
                    && r.index == self.joined[0].index + n as u32
                    && !self.joined[..n].iter().any(|earlier| earlier.id == r.id)
                    && have
                        .joined
                        .get(n)
                        .is_none_or(|a| a.id == r.id && a.index == r.index)
            })
    }

    pub(crate) unsafe fn restore(&self) -> Result<(), &'static str> {
        unsafe {
            let old = party::joined();
            if old.is_empty() && self.joined.is_empty() {
                return Ok(());
            }
            let net = crate::online::online::checkpoint_session();
            let session = net.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
            if session.is_null() || !ffi::online_is_local_only_session(net) {
                return Err("cannot restore command seats in a network lobby");
            }
            let base = old.first().or(self.joined.first()).unwrap().index;
            if online_local_lobby_player_count(net) != base + old.len() as u32 {
                return Err("checkpoint has different starting seats");
            }
            let states = session.add(ONLINE_SESSION_PLAYER_STATES);
            for row in old.iter().skip(self.joined.len()).rev() {
                let mut id = row.id;
                online_remove_local_lobby_profile(net, row.index);
                ffi::unordered_map_erase(states, (&raw mut id).cast());
                ffi::unordered_map_erase_2(
                    session.add(ONLINE_SESSION_PLAYER_INPUTS),
                    (&raw mut id).cast(),
                );
                ffi::map_erase_3(net.add(ONLINE_LOBBY_SLOTS), (&raw mut id).cast());
            }
            for row in self.joined.iter().skip(old.len()) {
                let mut id = row.id;
                if ffi::unordered_map_count(states, (&raw mut id).cast()) != 0 {
                    return Err("checkpoint seat already occupied");
                }
                crate::online::host_values::with_string(row.name.as_bytes(), |name| {
                    add_controller(net, name, Some(row), false);
                });
            }
            for (row, actor) in self.joined.iter().zip(&self.actors) {
                let mut id = row.id;
                ffi::unordered_map_at_2(states, (&raw mut id).cast())
                    .add(PLAYER_STATE_OBJECT_ID)
                    .cast::<i32>()
                    .write(*actor);
                if *actor >= 0 {
                    let graph = ffi::engine_get_scene_graph(ffi::engine_instance());
                    let avatar = crate::main::scenegraph::live_object(graph, *actor);
                    if avatar.is_null() || ffi::object_get_type(avatar) != MOVEMENT_OBJECT {
                        return Err("checkpoint player has no avatar");
                    }
                    avatar
                        .add(MOVEMENT_OBJECT_IS_PLAYER)
                        .cast::<bool>()
                        .write(true);
                }
            }
            for (field, ids) in [
                (ONLINE_SESSION_FREE_AVATARS, &self.free),
                (ONLINE_SESSION_TAKEN_AVATARS, &self.taken),
            ] {
                let list = session.add(field);
                ffi::vector_clear_6(list);
                for mut id in ids.iter().copied() {
                    ffi::vector_push_back_6(list, (&raw mut id).cast());
                }
            }
            net.add(ONLINE_NEXT_LOCAL_PLAYER_ID)
                .cast::<u32>()
                .write(self.next);
            party::restore_joined(&self.joined);
            crate::timeline::views::set_ledge_assist(self.assist);
            if old.len() != self.joined.len() {
                crate::main::engine::restore_avatar_controls();
                crate::graphics::camera::active::restore_local_count(self.views)?;
            }
            Ok(())
        }
    }
}
