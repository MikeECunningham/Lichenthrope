//! The Bevy tick borrows each local device synchronously. Paused and
//! stalled polls use a private row without changing the simulation row.
#![forbid(unsafe_code)]
use super::{Action, Keys, MENU_FOCUS, Poll, orders, stall, with};
use lichenthrope_game::{EngineCall, EngineOp::*};

type Dispatch<'a> = dyn FnMut(EngineCall<'_>) -> i32 + 'a;

fn capture(dispatch: &mut Dispatch<'_>, local: bool) -> u32 {
    with(|s| {
        dispatch(EngineCall::Controllers(&mut |player, pad| {
            pad.held(|name, state| {
                // Never transmit a private menu edge as a held gameplay
                // button. Its confirmed world effect is recorded separately.
                if matches!(name, b"quit" | b"menu_pause_shortcut") {
                    if let Some(link) = &mut s.link
                        && player < link.local_count
                    {
                        link.private.insert(Action(player, name.to_vec()), state);
                    }
                } else if local {
                    if let Some(link) = &mut s.link
                        && player < link.local_count
                    {
                        link.stall.read(player, name, state);
                    }
                } else if name != MENU_FOCUS {
                    s.current.insert(Action(player, name.to_vec()), state);
                }
            });
        }));
    });
    dispatch(EngineCall::Step(MenuMask, 0)) as u32
}

pub(crate) fn sample(mut dispatch: impl FnMut(EngineCall<'_>) -> i32) {
    super::capture_menus(capture(&mut dispatch, false));
}

fn seat(keys: &Keys, player: u32) -> impl Iterator<Item = (&[u8], super::State)> {
    // Compound keys sort by seat first. Seek directly to this player's
    // actions rather than rescanning all seats for each split-screen device.
    keys.range(Action(player, Vec::new())..)
        .take_while(move |(action, _)| action.0 == player)
        .filter(|(action, _)| !orders::reserved(&action.1) && action.1 != MENU_FOCUS)
        .map(|(action, state)| (action.1.as_slice(), *state))
}

fn restore(dispatch: &mut Dispatch<'_>, local: bool) {
    with(|s| {
        let (keys, private) = if local {
            let link = s.link.as_ref().expect("network controller restore");
            (link.stall.restore(&link.sampled), Some(&link.private))
        } else {
            (&s.current, None)
        };
        dispatch(EngineCall::Controllers(&mut |player, pad| {
            pad.release_all();
            for (name, state) in seat(keys, player) {
                pad.set(name, state);
            }
            if let Some(keys) = private {
                for (name, state) in seat(keys, player) {
                    pad.set(name, state);
                }
            }
        }));
    });
}

pub(crate) fn inject(mut dispatch: impl FnMut(EngineCall<'_>) -> i32) {
    restore(&mut dispatch, false);
}

/// A network stall or a linked pause still has a live personal menu.
/// Preserve held private buttons so Start/Escape toggles only once.
pub(crate) fn poll_local(mut dispatch: impl FnMut(EngineCall<'_>) -> i32, poll: Poll) {
    restore(&mut dispatch, true);
    with(|s| s.link.as_mut().expect("command peer").private.clear());
    if poll == Poll::Advance {
        return;
    }
    dispatch(EngineCall::Step(UiInput, 0));
    dispatch(EngineCall::Step(Toggle, 0));
    let menus = capture(&mut dispatch, true);
    with(|s| {
        let link = s.link.as_mut().expect("command peer");
        if poll == Poll::Wait {
            link.stall.finish(&link.sampled, menus);
        } else {
            // A deliberate world pause cancels uncommitted actions.
            link.stall = stall::Buffer::default();
        }
    });
    restore(&mut dispatch, false);
}

#[test]
fn restoring_seats_skips_world_actions_and_other_devices() {
    use super::State;
    let state = State {
        count: 1,
        deep: 0,
        bits: 0.25f32.to_bits(),
    };
    let mut keys = Keys::new();
    for player in [0, 3, 5, 63] {
        for name in [MENU_FOCUS, b"\0order", b"attack", b"look\0up"] {
            keys.insert(Action(player, name.to_vec()), state);
        }
    }
    assert_eq!(seat(&keys, 2).count(), 0);
    for player in [0, 3, 5, 63] {
        assert_eq!(
            seat(&keys, player).collect::<Vec<_>>(),
            [(b"attack".as_slice(), state), (b"look\0up", state)]
        );
    }
}
