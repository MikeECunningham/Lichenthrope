//! Team choices survive between death and respawn. Only capture the fields
//! that participate in game logic. Transport, screen numbers, device bindings
//! and the menu's revision counter must stay local through a rewind.
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Choice {
    current: i32,
    reserved: bool,
    next: i32,
    body: i32,
    down: bool,
    member: Option<i32>,
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Changes(BTreeMap<u32, Choice>);

// The game thread owns these nodes throughout one visit. The callback may
// change scalar fields only and must leave the containers' topology alone.
unsafe fn visit(mut f: impl FnMut(u32, Ptr, Option<Ptr>)) {
    unsafe {
        let net = crate::online::online::checkpoint_session();
        let session = net.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
        if session.is_null() || !ffi::online_is_local_only_session(net) {
            return;
        }
        let slots = net.add(ONLINE_LOBBY_SLOTS);
        let states = session.add(ONLINE_SESSION_PLAYER_STATES);
        let first = std::pin::pin!(Storage::<8>::new(None));
        let last = std::pin::pin!(Storage::<8>::new(None));
        let sentinel = std::pin::pin!(Storage::<8>::new(None));
        let it = first.create(|dst| ffi::map_begin_3(dst, slots));
        let end = last.create(|dst| ffi::map_end_3(dst, slots));
        let absent = sentinel.create(|dst| ffi::unordered_map_end_2(dst, states));
        while ffi::std_different_5(it, end) {
            let pair = ffi::rb_tree_iterator_star(it);
            let id = pair.add(PAIR_FIRST_2);
            let slot = pair.add(PAIR_SECOND_2);
            let item = std::pin::pin!(Storage::<8>::new(None));
            let member = item.create(|dst| ffi::unordered_map_find_2(dst, states, id));
            let player = ffi::std_detail_different_2(member, absent)
                .then(|| ffi::node_iterator_get(member).add(PAIR_SECOND_3));
            f(id.cast::<u32>().read(), slot, player);
            ffi::rb_tree_iterator_next(it);
        }
    }
}

impl Changes {
    pub(crate) unsafe fn snapshot() -> Self {
        let mut choices = BTreeMap::new();
        unsafe {
            visit(|id, slot, player| {
                choices.insert(
                    id,
                    Choice {
                        current: slot.add(LOBBY_SLOT_TEAM).cast::<i32>().read(),
                        reserved: slot.add(LOBBY_SLOT_TEAM_RESERVED).cast::<bool>().read(),
                        next: slot.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>().read(),
                        body: slot.add(LOBBY_SLOT_SWITCHING_BODY).cast::<i32>().read(),
                        down: slot.add(LOBBY_SLOT_OBSERVED_DOWN).cast::<bool>().read(),
                        member: player.map(|p| p.add(PLAYER_STATE_TEAM).cast::<i32>().read()),
                    },
                );
            });
        }
        Self(choices)
    }

    pub(crate) fn compatible(
        &self,
        have: &Self,
        desired: &arrival::Seats,
        current: &arrival::Seats,
    ) -> bool {
        desired.compatible(current)
            && have
                .0
                .keys()
                .all(|id| self.0.contains_key(id) || current.contains(*id))
            && self.0.iter().all(|(id, choice)| {
                have.0.get(id).map_or_else(
                    || desired.contains(*id) && choice.member.is_some(),
                    |current| current.member.is_some() == choice.member.is_some(),
                ) && (1..=4096).contains(&choice.current)
                    && (0..=4096).contains(&choice.next)
                    && choice.member.is_none_or(|n| (0..=4096).contains(&n))
            })
    }

    pub(crate) unsafe fn restore(&self) -> Result<(), &'static str> {
        unsafe {
            let mut seen = 0;
            visit(|id, slot, player| {
                let Some(choice) = self.0.get(&id) else {
                    return;
                };
                seen += 1;
                slot.add(LOBBY_SLOT_TEAM)
                    .cast::<i32>()
                    .write(choice.current);
                slot.add(LOBBY_SLOT_TEAM_RESERVED)
                    .cast::<bool>()
                    .write(choice.reserved);
                slot.add(LOBBY_SLOT_NEXT_TEAM)
                    .cast::<i32>()
                    .write(choice.next);
                slot.add(LOBBY_SLOT_SWITCHING_BODY)
                    .cast::<i32>()
                    .write(choice.body);
                slot.add(LOBBY_SLOT_OBSERVED_DOWN)
                    .cast::<bool>()
                    .write(choice.down);
                if let (Some(p), Some(team)) = (player, choice.member) {
                    p.add(PLAYER_STATE_TEAM).cast::<i32>().write(team);
                }
            });
            if seen != self.0.len() {
                return Err("incomplete checkpoint roster");
            }
            Ok(())
        }
    }
}

use crate::timeline::events::{enabled as lich_team_changes, lich_team_submit};

// All peers run a private local session with the same in-game identities.
// A remote seat can authorize only itself. The local device leader emits
// the input on that seat's stream. A guest cannot claim the host stream.
fn permit(seat: u32, actor: u32, target: u32, public: bool) -> bool {
    actor != u32::MAX && target != u32::MAX && (seat == 0 || (public && actor == target))
}

unsafe fn permitted(net: Ptr, seat: u32, target: u32) -> Option<u32> {
    unsafe {
        if !ffi::online_is_local_only_session(net)
            || ffi::online_lobby_waiting(net)
            || ffi::online_is_free_for_all(net)
            || seat >= 32
        {
            return None;
        }
        let host = online_lobby_player_id_for_local_index(net, 0);
        if !online_is_lobby_host(net, host) || !online_can_set_lobby_team(net, target, host) {
            return None;
        }
        let actor = online_lobby_player_id_for_local_index(net, seat);
        let public = seat != 0
            && ffi::online_uses_lobby_teams(net)
            && if ffi::online_is_competitive(net) {
                let key = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
                ffi::pv_p_rules_rule(key.create(|p| crate::text::from_c(p, c_text(c"team_change"))))
                    == 2
            } else {
                !net.add(ONLINE_LOBBY_HOST_CONTROLS_TEAMS)
                    .cast::<bool>()
                    .read()
            };
        permit(seat, actor, target, public).then_some(host)
    }
}

pub(crate) unsafe fn apply(seat: u32, target: u32, team: u16) -> bool {
    unsafe {
        if !(1..=4096).contains(&team) {
            return false;
        }
        let net = crate::online::online::checkpoint_session();
        // The original setter validates the team against the current roster
        // and runs the original death / next-life transition.
        permitted(net, seat, target)
            .is_some_and(|host| online_set_lobby_team(net, target, i32::from(team), host, true))
    }
}

/// None delegates to an ordinary pregame or state-replicated lobby.
pub(crate) unsafe fn menu(net: Ptr, local: u32, id: u32, choose: Option<i32>) -> Option<bool> {
    use crate::timeline::{Access, access, views};
    unsafe {
        if !lich_team_changes() {
            return views::linked().then_some(false);
        }
        if access() == Access::Playback || local != 0 {
            return Some(false);
        }
        let choices = views::local_count().unwrap_or(1);
        let allowed = (0..choices)
            .find(|i| views::seat(*i).is_some_and(|seat| permitted(net, seat, id).is_some()));
        let Some(index) = allowed else {
            return Some(false);
        };
        Some(choose.is_none_or(|team| {
            (1..=anonymous_namespace_team_choice_limit(net.add(ONLINE_LOBBY_SLOTS))).contains(&team)
                && lich_team_submit(index, id, team)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_host_can_move_another_seat() {
        assert!(permit(0, 255, 260, false));
        assert!(!permit(1, 260, 255, true));
        assert!(!permit(1, 260, 260, false));
        assert!(permit(1, 260, 260, true));
        assert!(!permit(1, u32::MAX, u32::MAX, true));
    }
}
