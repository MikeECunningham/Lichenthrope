//! Local hardware polled between two network ticks. Keep a single tick's
//! worth of edges and relative movement, never a backlog of simulated time.
//! This belongs to a device, outside checkpoints and rollback. Only the
//! resulting command row is published to peers and written to the timeline.
use super::{
    MENU_FOCUS,
    inputs::{Action, Keys, State},
    orders,
};

#[derive(Default)]
pub(super) struct Buffer {
    // Only buttons continuously held since the last actual tick retain their
    // old counters. A release and a fresh down must produce a new count of 1.
    continuous: Option<Keys>,
    polled: Keys,
    pending: Keys,
    menus: u32,
}

fn hidden(menus: u32, seat: u32) -> bool {
    seat >= 32 || menus & (1 << seat) != 0
}

fn mouse(action: &Action, state: &State) -> bool {
    state.count == 0 && matches!(action.1.as_slice(), b"look_right" | b"look_down")
}

fn add_delta(to: &mut State, delta: State) {
    let sum = f32::from_bits(to.bits) + f32::from_bits(delta.bits);
    if sum.is_finite() {
        to.bits = sum.to_bits();
    }
}

impl Buffer {
    pub(super) fn restore<'a>(&'a self, sampled: &'a Keys) -> &'a Keys {
        self.continuous.as_ref().unwrap_or(sampled)
    }

    pub(super) fn read(&mut self, player: u32, name: &[u8], state: State) {
        if name != MENU_FOCUS && !name.starts_with(b"menu_") && !orders::reserved(name) {
            self.polled.insert(Action(player, name.to_vec()), state);
        }
    }

    pub(super) fn finish(&mut self, sampled: &Keys, menus: u32) {
        let held = self.continuous.get_or_insert_with(|| {
            self.menus = menu_bits(sampled);
            sampled.clone()
        });
        let blocked = self.menus | menus;
        self.menus = menus;
        held.retain(|action, _| self.polled.get(action).is_some_and(|key| key.count > 0));
        self.pending.retain(|action, _| !hidden(blocked, action.0));
        for (action, state) in std::mem::take(&mut self.polled) {
            if hidden(blocked, action.0) {
                continue;
            }
            if mouse(&action, &state) {
                add_delta(self.pending.entry(action).or_default(), state);
            } else if state.count == 1 || state.deep == 1 {
                // Coalesce repeats during a stall. Retain the deeper press
                // if the stick crossed its threshold and sprang back.
                self.pending
                    .entry(action)
                    .and_modify(|prev| {
                        if state.deep > prev.deep {
                            *prev = state;
                        }
                    })
                    .or_insert(state);
            }
        }
    }

    pub(super) fn apply(&mut self, actual: &mut Keys) {
        if self.continuous.take().is_none() {
            return;
        }
        let blocked = menu_bits(actual) | self.menus;
        self.menus = 0;
        for (action, state) in std::mem::take(&mut self.pending) {
            if hidden(blocked, action.0) {
                continue;
            }
            if mouse(&action, &state) {
                if state.bits != 0 {
                    add_delta(actual.entry(action).or_default(), state);
                }
            } else {
                actual
                    .entry(action)
                    .and_modify(|current| {
                        if state.deep > current.deep {
                            *current = state;
                        }
                    })
                    .or_insert(state);
            }
        }
    }
}

fn menu_bits(keys: &Keys) -> u32 {
    keys.keys()
        .filter(|a| a.0 < 32 && a.1 == MENU_FOCUS)
        .fold(0, |mask, a| mask | 1 << a.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn button(count: i32) -> State {
        State {
            count,
            deep: count,
            bits: 1.0f32.to_bits(),
        }
    }
    fn look(x: f32) -> State {
        State {
            bits: x.to_bits(),
            ..State::default()
        }
    }
    fn key(seat: u32, name: &[u8]) -> Action {
        Action(seat, name.to_vec())
    }

    #[test]
    fn short_press_survives_once_and_only_relative_look_is_summed() {
        let mut wait = Buffer::default();
        let previous = Keys::from([(key(1, b"w"), button(15))]);
        for i in 0..6 {
            wait.read(1, b"w", button(16));
            if i == 0 {
                wait.read(1, b"jump", button(1));
            }
            wait.read(0, b"look_down", look(-0.25));
            wait.read(1, b"look_right", button(1));
            wait.finish(&previous, 0);
            assert_eq!(wait.restore(&previous), &previous);
        }
        let mut live = Keys::from([
            (key(0, b"look_down"), look(0.5)),
            (key(1, b"w"), button(16)),
        ]);
        wait.apply(&mut live);
        assert_eq!(live[&key(1, b"jump")], button(1));
        assert_eq!(live[&key(1, b"w")], button(16));
        assert_eq!(live[&key(0, b"look_down")], look(-1.0));
        assert_eq!(live[&key(1, b"look_right")], button(1));
        live.clear();
        wait.apply(&mut live);
        assert!(live.is_empty());
    }

    #[test]
    fn release_and_repress_is_a_new_edge_during_wait() {
        let mut wait = Buffer::default();
        let previous = Keys::from([(key(0, b"attack"), button(7))]);
        wait.finish(&previous, 0);
        assert!(wait.restore(&previous).is_empty());
        wait.read(0, b"attack", button(1));
        wait.finish(&previous, 0);
        wait.finish(&previous, 0);
        let mut live = Keys::new();
        wait.apply(&mut live);
        assert_eq!(live[&key(0, b"attack")], button(1));
        assert_eq!(wait.restore(&previous), &previous);
    }

    #[test]
    fn opening_a_menu_only_cancels_that_seats_actions() {
        let mut wait = Buffer::default();
        let previous = Keys::new();
        for i in 0..3 {
            wait.read(i, b"jump", button(1));
            wait.read(i, b"menu_left", button(1));
            wait.read(i, b"\0order", button(1));
            wait.read(i, b"look_right", look(8.0));
        }
        wait.finish(&previous, 0);
        wait.finish(&previous, 1);
        wait.read(0, b"attack", button(1));
        wait.finish(&previous, 0);
        let mut live = Keys::from([(key(2, MENU_FOCUS), button(1))]);
        wait.apply(&mut live);
        assert_eq!(live.len(), 3);
        assert_eq!(live[&key(1, b"jump")], button(1));
        assert_eq!(live[&key(1, b"look_right")], look(8.0));
    }
}
