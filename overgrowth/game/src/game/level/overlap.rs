//! Contact handling adapted from Wolfire Games' Game/level.cpp, Apache-2.0.
//! Read both sets and all object roles before any callbacks can change the
//! scene. The script order is significant. Items and melee see the previous
//! contacts. Character hotspot handlers see the newly committed contacts.
use super::*;
use crate::{contacts::Overlaps, graphics::frame_timers::zone, main::scenegraph::live_object};

const MOVEMENT: i32 = 21;
const HOTSPOT: i32 = 26;
const ITEM: i32 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Object {
    id: i32,
    handle: Ptr,
    kind: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    Collide,
    Item(bool),
    Character(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Call(Event, Object, Object);

impl Call {
    fn live(self, mut lookup: impl FnMut(i32) -> Ptr) -> bool {
        self.1.handle == lookup(self.1.id) && self.2.handle == lookup(self.2.id)
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Batch {
    early: Vec<Call>,
    characters: Vec<Call>,
}

/// Classify by the two original scene roles, independent of object handles
/// and which of the two IDs belongs to a hotspot. An overlap that persists
/// only generates a repeated callback for two moving characters.
fn classify(left: i32, right: i32, enter: bool, existing: bool) -> Option<(Event, bool)> {
    use Event::*;
    match (left, right) {
        (MOVEMENT, MOVEMENT) if enter => Some((Collide, false)),
        _ if existing => None,
        (HOTSPOT, MOVEMENT) => Some((Character(enter), false)),
        (MOVEMENT, HOTSPOT) => Some((Character(enter), true)),
        (HOTSPOT, ITEM) => Some((Item(enter), false)),
        (ITEM, HOTSPOT) => Some((Item(enter), true)),
        _ => None,
    }
}

fn collect(
    previous: &Overlaps,
    current: &Overlaps,
    mut read: impl FnMut(i32) -> Option<Object>,
) -> Batch {
    let mut events = Batch::default();
    for (enter, source, other) in [(false, previous, current), (true, current, previous)] {
        let mut compare = other.pairs().peekable();
        for pair @ (left, right) in source.pairs() {
            while compare.next_if(|p| *p < pair).is_some() {}
            let existing = compare.peek() == Some(&pair);
            if existing && !enter {
                continue;
            }
            let (Some(a), Some(b)) = (read(left), read(right)) else {
                continue;
            };
            if let Some((event, reverse)) = classify(a.kind, b.kind, enter, existing) {
                let call = if reverse {
                    Call(event, b, a)
                } else {
                    Call(event, a, b)
                };
                match event {
                    Event::Character(_) => events.characters.push(call),
                    Event::Item(_) | Event::Collide => events.early.push(call),
                }
            }
        }
    }
    events
}

unsafe fn hotspot_message(spot: Ptr, object: Ptr, enter: bool, item: bool) {
    unsafe {
        let label = if enter { c"enter" } else { c"exit" };
        let temp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let name = temp.create(|dst| ffi::init_basic_string(dst, c_text(label)));
        if item {
            ffi::hotspot_handle_event_item(spot, name, object);
        } else {
            ffi::hotspot_handle_event(spot, name, object);
        }
    }
}

unsafe fn notify_character(level: Ptr, scene: Ptr, call: Call, enter: bool) {
    unsafe {
        let Call(_, spot, actor) = call;
        let live = || call.live(|id| live_object(scene, id));
        if !live() {
            return;
        }
        hotspot_message(spot.handle, actor.handle, enter, false);
        if !live() {
            return;
        }
        let storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = storage.create(|dst| ffi::init_as_arglist(dst));
        ffi::as_arglist_add_object(args, ffi::hotspot_get_script_file(spot.handle));
        ffi::as_arglist_add_address(args, actor.handle);
        let event = if enter { HOTSPOT_ENTER } else { HOTSPOT_EXIT };
        // The hook vector can move during a script call. Never cache a
        // borrowed slot, iterator, or end pointer across that boundary.
        for i in 0..hook_count(level) {
            if !live() {
                break;
            }
            let Some(hook) = script_hook(level, i) else {
                break;
            };
            ffi::as_context_call_script_function_2(hook.context, hook.function(event), args);
        }
    }
}

pub(crate) unsafe fn handle(level: Ptr, scene: Ptr, current: Overlaps) {
    unsafe {
        let map = level.add(LEVEL_OLD_COL_MAP);
        let previous = Overlaps::snapshot(map);
        let batch = {
            let _zone = zone(c"Collect level contacts");
            collect(&previous, &current, |id| {
                let handle = live_object(scene, id);
                (!handle.is_null()).then(|| Object {
                    id,
                    handle,
                    kind: ffi::object_get_type(handle) as i32,
                })
            })
        };
        for call @ Call(event, a, b) in batch.early {
            if !call.live(|id| live_object(scene, id)) {
                continue;
            }
            match event {
                Event::Collide => ffi::movement_object_collide_with(a.handle, b.handle),
                Event::Item(enter) => hotspot_message(a.handle, b.handle, enter, true),
                Event::Character(_) => unreachable!(),
            }
        }
        if current != previous {
            current.publish(map);
        }
        if !batch.characters.is_empty() {
            let _zone = zone(c"Character hotspot contacts");
            let depth = ffi::online_instance()
                .add(ONLINE_HOTSPOT_EVENT_DEPTH)
                .cast::<i32>();
            let old = depth.read();
            depth.write(old.wrapping_add(1));
            for call in batch.characters {
                let Event::Character(enter) = call.0 else {
                    unreachable!()
                };
                notify_character(level, scene, call, enter);
            }
            depth.write(old);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::without_provenance_mut;

    fn object(id: i32) -> Object {
        Object {
            id,
            handle: without_provenance_mut((100 - id) as usize),
            kind: match id {
                1 | 2 => MOVEMENT,
                3 | 4 => HOTSPOT,
                _ => ITEM,
            },
        }
    }

    #[test]
    fn shuffled_manifolds_reduce_to_one_ordered_contact_per_object_pair() {
        let before = [(1, 2), (1, 3), (3, 5), (4, 1)].into_iter().collect();
        let mut sources = [
            (5, 4),
            (4, 2),
            (3, 1),
            (2, 1),
            (1, 2),
            (2, 4),
            (5, 4),
            (5, 6),
        ];
        for n in 0..sources.len() {
            sources.rotate_left(n);
            sources[n] = (sources[n].1, sources[n].0);
            let now: Overlaps = sources.into_iter().collect();
            assert_eq!(now.neighbors(2).collect::<Vec<_>>(), [1, 4]);
            let calls = collect(&before, &now, |id| Some(object(id)));
            assert_eq!(
                calls.early,
                [
                    Call(Event::Item(false), object(3), object(5)),
                    Call(Event::Collide, object(1), object(2)),
                    Call(Event::Item(true), object(4), object(5)),
                ]
            );
            assert_eq!(
                calls.characters,
                [
                    Call(Event::Character(false), object(4), object(1)),
                    Call(Event::Character(true), object(4), object(2)),
                ]
            );
            let repeat = collect(&now, &now, |id| Some(object(id)));
            assert_eq!(repeat.early, [Call(Event::Collide, object(1), object(2))]);
            assert!(repeat.characters.is_empty());
        }
    }

    #[test]
    fn all_pair_roles_and_overlap_transitions() {
        // Enumerate both ID orders and the four possible membership changes.
        // Compute the expected calls from the original hotspot/actor roles.
        for a in [ITEM, MOVEMENT, HOTSPOT, 0] {
            for b in [ITEM, MOVEMENT, HOTSPOT, 0] {
                for from in [false, true] {
                    for to in [false, true] {
                        let state = |present: bool| present.then_some((4, 1)).into_iter().collect();
                        let left = Object {
                            kind: a,
                            ..object(1)
                        };
                        let right = Object {
                            kind: b,
                            ..object(4)
                        };
                        let calls = collect(&state(from), &state(to), |id| {
                            Some(if id == 1 { left } else { right })
                        });
                        let mut expected = Batch::default();
                        if to && a == MOVEMENT && b == MOVEMENT {
                            expected.early.push(Call(Event::Collide, left, right));
                        }
                        if from != to {
                            for (spot, other) in [(left, right), (right, left)] {
                                if spot.kind != HOTSPOT {
                                    continue;
                                }
                                if other.kind == MOVEMENT {
                                    expected.characters.push(Call(
                                        Event::Character(to),
                                        spot,
                                        other,
                                    ));
                                }
                                if other.kind == ITEM {
                                    expected.early.push(Call(Event::Item(to), spot, other));
                                }
                            }
                        }
                        assert_eq!(calls, expected, "{a},{b} {from} -> {to}");
                    }
                }
            }
        }
    }

    #[test]
    fn removed_or_replaced_participants_are_never_dispatched() {
        let previous = [(4, 1), (2, 3), (3, 5)].into_iter().collect();
        let now = Overlaps::default();
        let batch = collect(&previous, &now, |id| (id != 5).then(|| object(id)));
        assert!(batch.early.is_empty());
        assert_eq!(batch.characters.len(), 2);
        for call in batch.characters {
            assert!(call.live(|id| object(id).handle));
            for id in [call.1.id, call.2.id] {
                for replacement in [NULL, without_provenance_mut(127)] {
                    assert!(!call.live(|key| if key == id {
                        replacement
                    } else {
                        object(key).handle
                    }));
                }
            }
        }
    }
}
