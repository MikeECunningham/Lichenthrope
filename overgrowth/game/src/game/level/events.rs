//! Level message routing, subscription snapshots and objective lists.
//! Based on Game/level.cpp and Internal/comma_separated_list.h.
//! Copyright 2022 Wolfire Games LLC and Overgrowth Online. Apache-2.0.
use super::*;

#[derive(Debug, PartialEq)]
enum Message {
    Sky,
    Reset,
    PostReset,
    Checkpoint(i32),
    Other,
}

// Match the Linux fork's sscanf("%d %d") on bytes. A sign also separates
// successive fields and trailing data after the second integer is allowed.
fn decimal(input: &mut &[u8]) -> Option<i32> {
    while matches!(input.first(), Some(b' ' | b'\t'..=b'\r')) {
        *input = &input[1..];
    }
    let negative = input.first() == Some(&b'-');
    if matches!(input.first(), Some(b'+' | b'-')) {
        *input = &input[1..];
    }
    let mut value = 0_i64;
    let mut found = false;
    while let Some(&ch @ b'0'..=b'9') = input.first() {
        let digit = i64::from(ch - b'0');
        value = value
            .saturating_mul(10)
            .saturating_add(if negative { -digit } else { digit });
        *input = &input[1..];
        found = true;
    }
    found.then_some(value as i32)
}

fn classify(msg: &[u8]) -> Message {
    match msg {
        b"reset" => Message::Reset,
        b"post_reset" => Message::PostReset,
        _ if msg.starts_with(b"oo_sky ") => Message::Sky,
        _ if msg.starts_with(b"player_entered_checkpoint") => Message::Checkpoint(-1),
        _ => {
            if let Some(mut args) = msg.strip_prefix(b"coop_checkpoint ") {
                let by = decimal(&mut args).and_then(|_| decimal(&mut args));
                Message::Checkpoint(by.unwrap_or(-1))
            } else {
                Message::Other
            }
        }
    }
}

#[derive(Debug, PartialEq)]
enum Action {
    Sky,
    CheckReset,
    Checkpoint(i32),
    Broadcast,
    Request,
    Reset,
    Refresh,
}

/// Returning false means the network layer took ownership of a request or
/// the local gate blocked a reset. Never feed it back into the scripts.
fn route(
    message: Message,
    local: bool,
    hosting: bool,
    mut apply: impl FnMut(Action) -> bool,
) -> bool {
    if message == Message::Sky {
        apply(Action::Sky);
        return false;
    }
    if local {
        match message {
            Message::Reset if !apply(Action::CheckReset) => return false,
            Message::Checkpoint(id) if hosting => {
                apply(Action::Checkpoint(id));
            }
            _ => {}
        }
    }
    if hosting {
        apply(Action::Broadcast);
    } else if !apply(Action::Request) {
        return false;
    }
    match message {
        Message::Reset => {
            apply(Action::Reset);
        }
        Message::PostReset => {
            apply(Action::Refresh);
        }
        _ => {}
    }
    true
}

unsafe fn network(level: Ptr, msg: Ptr) -> bool {
    unsafe {
        let online = ffi::online_instance();
        let message = classify(crate::text::bytes(msg));
        let local = ffi::online_is_active(online)
            && !online
                .add(ONLINE_DELIVERING_NETWORK_LEVEL_MESSAGE)
                .cast::<bool>()
                .read();
        route(message, local, ffi::online_is_hosting(online), |action| {
            match action {
                Action::Sky => {
                    let temp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let texture = temp.create(|dst| {
                        ffi::basic_string_substr(dst, msg, 7);
                    });
                    ffi::level_set_weather_sky(level, texture);
                }
                Action::CheckReset => return ffi::online_allow_script_reset(online),
                Action::Checkpoint(id) => {
                    ffi::online_coop_checkpoint(online, id);
                }
                Action::Broadcast => {
                    ffi::online_send_level_message(online, msg);
                }
                Action::Request => return !ffi::online_send_level_request(online, msg),
                Action::Reset => {
                    ffi::online_reset_campaign_difficulty(online);
                    if ffi::friendly_progression_enabled() {
                        ffi::friendly_progression_reset_attempt();
                    }
                }
                Action::Refresh => {
                    ffi::online_refresh_progression_loadouts(online, false);
                }
            }
            true
        })
    }
}

// A receiving script may register new objects, unsubscribe another, or
// destroy its recipient. Copy the ID list before resolving any handles.
// Additions start at the next message, removals take effect immediately.
fn notify<T: Copy + Eq>(
    ids: &[i32],
    mut lookup: impl FnMut(i32) -> Option<T>,
    mut send: impl FnMut(T),
) {
    let targets: Vec<_> = ids
        .iter()
        .filter_map(|&id| lookup(id).map(|obj| (id, obj)))
        .collect();
    for (id, obj) in targets {
        if lookup(id) == Some(obj) {
            send(obj);
        }
    }
}

pub(super) unsafe fn dispatch(level: Ptr, source: Ptr) {
    unsafe {
        // A recursive call may invalidate the original string in a level
        // parameter or a subscriber. Own the text through the last delivery.
        let temp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let msg = temp.create(|dst| {
            crate::text::copy(dst, source);
        });
        if !network(level, msg) {
            return;
        }
        ffi::test_bridge_note_level_message(ffi::test_bridge_instance(), msg);
        let owner = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = owner.create(|dst| ffi::init_as_arglist(dst));
        ffi::as_arglist_add_object(args, msg);
        for i in 0..hook_count(level) {
            let Some(hook) = script_hook(level, i) else {
                break;
            };
            ffi::as_context_call_script_function_2(
                hook.context,
                hook.function(RECEIVE_MESSAGE),
                args,
            );
        }
        let receivers = level.add(LEVEL_LEVEL_EVENT_RECEIVERS);
        let ids = view::elements::<4>(receivers).read_slice::<i32>().to_vec();
        if ids.is_empty() {
            return;
        }
        let scene = level.add(LEVEL_SCENEGRAPH).cast::<Ptr>().read();
        notify(
            &ids,
            |id| {
                if !view::elements::<4>(receivers)
                    .read_slice::<i32>()
                    .contains(&id)
                {
                    return None;
                }
                let obj = crate::main::scenegraph::live_object(scene, id);
                (!obj.is_null()).then_some(obj)
            },
            |obj| {
                let event = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let text = event.create(|dst| {
                    ffi::std_add_3(dst, c_text(c"level_event "), msg);
                });
                ffi::object_receive_script_message(obj, text);
            },
        );
    }
}

pub(super) fn field_count(list: &[u8]) -> i32 {
    crate::internal::comma_separated_list::tokens(list).count() as i32
}

pub(super) fn field(list: &[u8], index: i32) -> Option<(u64, u64)> {
    let token =
        crate::internal::comma_separated_list::tokens(list).nth(usize::try_from(index).ok()?)?;
    Some((
        (token.as_ptr().addr() - list.as_ptr().addr()) as u64,
        token.len() as u64,
    ))
}

pub(super) fn remove_receivers(receivers: &mut [i32], id: i32) -> usize {
    let mut len = receivers.len();
    let mut i = 0;
    while i < len {
        if receivers[i] == id {
            len -= 1;
            receivers[i] = receivers[len];
        } else {
            i += 1;
        }
    }
    len
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checkpoint_parser_matches_the_two_decimal_fields() {
        for (text, id) in [
            ("player_entered_checkpoint 8", -1),
            ("coop_checkpoint 3", -1),
            ("coop_checkpoint 3 +42 trailing words", 42),
            ("coop_checkpoint 0-7", -7),
            ("coop_checkpoint 9\t12\0 1", 12),
            ("coop_checkpoint nope 1", -1),
        ] {
            assert_eq!(classify(text.as_bytes()), Message::Checkpoint(id));
        }
        assert_eq!(classify(b"oo_sky own"), Message::Sky);
        assert_eq!(classify(b"reset "), Message::Other);
    }

    #[test]
    fn host_routes_checkpoint_before_broadcast_and_remote_reset_skips_local_gate() {
        use Action::*;
        let mut events = Vec::new();
        let mut push = |action| {
            let continue_message = !matches!(action, Request | CheckReset);
            events.push(action);
            continue_message
        };
        assert!(!route(Message::Sky, true, true, &mut push));
        assert!(!route(Message::Reset, true, true, &mut push));
        assert!(route(Message::Checkpoint(7), true, true, &mut push));
        assert!(route(Message::Reset, false, true, &mut push));
        assert!(route(Message::PostReset, false, true, &mut push));
        assert!(!route(Message::Other, false, false, &mut push));
        assert_eq!(
            events,
            [
                Sky,
                CheckReset,
                Checkpoint(7),
                Broadcast,
                Broadcast,
                Reset,
                Broadcast,
                Refresh,
                Request
            ]
        );
    }

    #[test]
    fn callbacks_may_remove_replace_or_add_receivers() {
        use std::{cell::RefCell, collections::BTreeMap};
        let active = RefCell::new(BTreeMap::from([(8, 1), (6, 2), (3, 3), (5, 4)]));
        let mut sent = Vec::new();
        notify(
            &[8, 6, 3, 5],
            |id| active.borrow().get(&id).copied(),
            |obj| {
                sent.push(obj);
                if obj == 1 {
                    active.borrow_mut().remove(&6);
                    active.borrow_mut().insert(3, 11);
                    active.borrow_mut().insert(1, 9);
                }
            },
        );
        assert_eq!(sent, [1, 4]);
    }

    #[test]
    fn unsubscribing_swaps_in_the_tail_and_removes_duplicates() {
        let mut list = [3, 7, 1, 3, 9, 3];
        let count = remove_receivers(&mut list, 3);
        assert_eq!(&list[..count], &[9, 7, 1]);
    }

    #[test]
    fn objective_fields_trim_ascii_spaces_only_and_retain_empty_entries() {
        let data = "  Jump, ,\tRun,  Suivre le hérisson  ".as_bytes();
        assert_eq!(field_count(data), 4);
        for (i, name) in ["Jump", "", "\tRun", "Suivre le hérisson"]
            .iter()
            .enumerate()
        {
            let (offset, len) = field(data, i as i32).unwrap();
            assert_eq!(
                &data[offset as usize..(offset + len) as usize],
                name.as_bytes()
            );
        }
        assert!(field(data, -1).is_none());
        assert!(field(data, 4).is_none());
        assert!(field(&[], 0).is_none());
    }
}
