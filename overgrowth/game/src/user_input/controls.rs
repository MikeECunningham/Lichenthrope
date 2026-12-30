//! A synchronous view of the live per-seat action map. Only the owning game
//! thread can construct one, and only for as long as the roster stays fixed.
use super::actions::Key as Binding;
use crate::{
    EngineText, Ptr, Storage,
    view::{
        nodes::{KeyDepth, Pair, Text},
        tree::{self, lookup::Key},
    },
};

/// The two hold counters have different thresholds. Preserve the exact
/// analog bits (including signed zero) across rollback and serialization.
#[derive(Debug, Copy, Clone, Default, serde::Deserialize, serde::Serialize, Eq, PartialEq)]
pub struct KeyState {
    pub count: i32,
    pub deep: i32,
    pub bits: u32,
}
const _: () = assert!(size_of::<Binding>() == 12 && align_of::<Binding>() == 4);

impl From<Binding> for KeyState {
    fn from(key: Binding) -> Self {
        Self {
            count: key.count,
            deep: key.depth_count,
            bits: key.depth.to_bits(),
        }
    }
}

impl From<KeyState> for Binding {
    fn from(key: KeyState) -> Self {
        Self {
            count: key.count,
            depth_count: key.deep,
            depth: f32::from_bits(key.bits),
        }
    }
}

pub struct Controls {
    keys: Ptr,
}

impl Controls {
    /// The caller keeps this PlayerInput and its tree live, without another
    /// writer or a roster resize, for the entire operation. No references
    /// into the tree can escape through the callback.
    #[inline]
    pub(crate) unsafe fn access<R>(controller: Ptr, f: impl FnOnce(&mut Self) -> R) -> R {
        // SAFETY: The exclusive PlayerInput borrow includes the inline key table just past
        // its eight-byte header.
        let keys = unsafe { controller.add(8) };
        f(&mut Controls { keys })
    }

    #[inline]
    fn find(&self, name: &[u8]) -> Option<*mut Binding> {
        // SAFETY: ordered unique string keys, followed by a KeyDepth.
        unsafe {
            Key::unique_text_pair(self.keys, name)
                .map(|pair| pair.add(size_of::<EngineText>()).cast())
        }
    }

    #[inline]
    fn entry(&mut self, name: &[u8]) -> *mut Binding {
        self.find(name).unwrap_or_else(|| self.insert(name))
    }

    #[cold]
    fn insert(&mut self, name: &[u8]) -> *mut Binding {
        // SAFETY: TAKE_KEY transfers the initialized string into a new
        // node. Its moved-from temporary is destroyed in place.
        unsafe {
            let temp = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
            let key = temp.create(|dst| {
                EngineText::create(dst.cast(), name);
            });
            Pair::<Text, KeyDepth>::TAKE_KEY
                .access(Key::Text, self.keys, key)
                .cast()
        }
    }

    fn binding(&mut self, name: &[u8]) -> &Binding {
        // SAFETY: the exclusive borrow rules out map mutation while read.
        unsafe { &*self.entry(name) }
    }

    pub(crate) fn axis(&mut self, negative: &[u8], positive: &[u8]) -> f32 {
        let first = self.binding(negative).depth;
        self.binding(positive).depth - first
    }

    /// Explicit bindings use the pressure threshold. In their absence
    /// movement aliases use their axis hold count, even below threshold.
    pub(crate) fn button(&mut self, name: &[u8], edge: bool) -> Option<bool> {
        let count = if let Some(ptr) = self.find(name) {
            // SAFETY: live node, read before any other tree access.
            unsafe { (*ptr).depth_count }
        } else {
            let fallback: &[u8] = match name {
                b"move_left" => b"left",
                b"move_right" => b"right",
                b"move_up" => b"up",
                b"move_down" => b"down",
                b"skip_dialogue" if !edge => name,
                _ => return None,
            };
            self.binding(fallback).count
        };
        Some(if edge { count == 1 } else { count != 0 })
    }

    /// Visit in byte order. Idle bindings stay in the engine map but are
    /// absent from the sparse command stream.
    pub fn held(&self, mut visit: impl FnMut(&[u8], KeyState)) {
        // SAFETY: this borrow prevents insertion and removal during iteration.
        unsafe {
            tree::visit(self.keys, |pair| {
                let state =
                    KeyState::from(pair.add(size_of::<EngineText>()).cast::<Binding>().read());
                if state != KeyState::default() {
                    visit(crate::text::bytes(pair), state);
                }
            });
        }
    }

    /// Keep the set of known bindings, since a missing binding can have
    /// different fallback behavior from a released one.
    pub fn release_all(&mut self) {
        // SAFETY: only the fixed-size value changes, never the tree links.
        unsafe {
            tree::visit(self.keys, |pair| {
                pair.add(size_of::<EngineText>())
                    .cast::<Binding>()
                    .write(Binding::default());
            });
        }
    }

    pub fn set(&mut self, name: &[u8], state: KeyState) {
        // SAFETY: entry returns an exclusive initialized value.
        unsafe { self.entry(name).write(state.into()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::user_input::joystick::{destroy_player_input, initialize_player_input_player_input};

    #[test]
    fn replay_updates_in_place_and_releases_without_unbinding() {
        let mut bytes = [0u64; 13];
        let input = bytes.as_mut_ptr().cast();
        // SAFETY: aligned storage for a 104-byte PlayerInput, held in place.
        unsafe {
            initialize_player_input_player_input(input);
            Controls::access(input, |pad| {
                let short = b"attack";
                let long = b"mod.action\0with a long name";
                let analog = KeyState {
                    bits: 0.25f32.to_bits(),
                    ..KeyState::default()
                };
                let pressed = KeyState {
                    count: 34,
                    deep: 8,
                    bits: 1f32.to_bits(),
                };
                pad.set(b"left", KeyState { count: 1, ..analog });
                assert_eq!(pad.axis(b"left", b"right"), -0.25);
                assert_eq!(pad.button(b"left", false), Some(false));
                assert_eq!(pad.button(b"move_left", true), Some(true));
                pad.set(b"move_left", pressed);
                assert_eq!(pad.button(b"move_left", true), Some(false));
                assert_eq!(pad.button(b"move_left", false), Some(true));
                assert_eq!(pad.button(b"mouse0", false), None);
                assert_eq!(pad.button(b"skip_dialogue", true), None);
                assert_eq!(pad.button(b"skip_dialogue", false), Some(false));
                assert_eq!(pad.button(b"skip_dialogue", true), Some(false));
                pad.release_all();
                assert_eq!(pad.button(b"move_left", false), Some(false));
                pad.set(long, analog);
                let node = pad.find(long);
                pad.set(short, pressed);
                let mut row = Vec::new();
                pad.held(|name, value| row.push((name.to_vec(), value)));
                assert_eq!(row, [(short.to_vec(), pressed), (long.to_vec(), analog)]);
                pad.release_all();
                pad.held(|_, _| panic!("stale held key"));
                assert!(pad.find(short).is_some());
                pad.set(long, pressed);
                assert_eq!(node, pad.find(long));
                pad.held(|name, state| assert_eq!((name, state), (long.as_slice(), pressed)));
            });
            destroy_player_input(input);
        }
    }
}
