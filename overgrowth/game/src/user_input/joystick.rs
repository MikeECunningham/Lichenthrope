//! UserInput/joystick from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: joystick.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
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

use super::devices;
use crate::{Ptr, text, view};
use view::pair;
use view::tree::{lookup::Key as TreeKey, mutation::Ops};
const JOYSTICK_BUTTON_INPUT_BUFFER_COUNT: usize = 192;
const JOYSTICK_LOOK_SENSITIVITY: usize = 200;
const JOYSTICK_DEADZONE: usize = 204;
const JOYSTICK_MENU_PRESSED: usize = 304;
const JOYSTICK_LAST_MENU_PRESS: usize = 336;
const JOYSTICK_BINDING: usize = 256;
const JOYSTICK_MENU_BINDING_PRESSES: usize = 344;
const JOYSTICK_BUTTONS_DOWN: usize = 208;
const JOYSTICK_BUTTON_INPUT_BUFFER: usize = 0;
const KEY_STATE_COUNT: usize = 0;
const KEY_STATE_DEPTH_COUNT: usize = 4;
const KEY_STATE_DEPTH: usize = 8;
const PLAYER_INPUT_ENABLED: usize = 0;
const PLAYER_INPUT_REMOTE_CONTROLLED: usize = 1;
const PLAYER_INPUT_KEY_DOWN: usize = 8;
const PLAYER_INPUT_HELD_IN_SHOP: usize = 56;

#[unsafe(export_name = "_ZN8KeyState15kDepthThresholdE")]
static DEPTH_THRESHOLD: f32 = 0.5;

const INPUT_COUNT: usize = 30;
const BINDING_NAME: usize = 8;
const ACTION_VALUE: usize = 32;

// Joystick is also embedded in the platform's JoystickStruct. Its three
// trees must use the SDK layout and allocator. Only the binding map permits
// duplicate keys, e.g. both the Ready and the profile actions use R2.
const BINDINGS: Ops = Ops::owned(72, BINDING_NAME, bind, pair::dispose::<u32, pair::Text>);
const ACTIONS: Ops = Ops::owned(72, ACTION_VALUE, action, text::destroy);
unsafe extern "C" fn bind(dst: Ptr, key: Ptr, name: Ptr) {
    unsafe {
        pair::create::<u32, pair::Text>(dst, key, name);
    }
}
unsafe extern "C" fn action(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, key);
        // Either a float or a 64-bit press serial, padded to eight bytes.
        dst.add(ACTION_VALUE).cast::<u64>().write(0);
    }
}

pub(crate) unsafe extern "C" fn initialize_joystick_joystick(this: Ptr, look_sensitivity: f32) {
    unsafe {
        this.add(JOYSTICK_BUTTON_INPUT_BUFFER_COUNT)
            .cast::<usize>()
            .write(0);
        this.add(JOYSTICK_LOOK_SENSITIVITY)
            .cast::<f32>()
            .write(look_sensitivity);
        this.add(JOYSTICK_DEADZONE).cast::<f32>().write(0.1);
        view::owners::tree(this.add(JOYSTICK_BUTTONS_DOWN));
        view::owners::tree(this.add(JOYSTICK_BINDING));
        this.add(JOYSTICK_MENU_PRESSED).write_bytes(0, INPUT_COUNT);
        this.add(JOYSTICK_LAST_MENU_PRESS).cast::<u64>().write(0);
        view::owners::tree(this.add(JOYSTICK_MENU_BINDING_PRESSES));
    }
}

pub(crate) unsafe extern "C" fn destroy(this: Ptr) {
    unsafe {
        ACTIONS.free(this.add(JOYSTICK_MENU_BINDING_PRESSES));
        BINDINGS.free(this.add(JOYSTICK_BINDING));
        ACTIONS.free(this.add(JOYSTICK_BUTTONS_DOWN));
    }
}

pub(crate) unsafe extern "C" fn joystick_handle_input_change(
    this: Ptr,
    mut input: u32,
    value: f32,
    sequence_id: u32,
    menu_sequence: Ptr,
) -> bool {
    unsafe {
        if input as usize >= INPUT_COUNT {
            return false;
        }
        let mut depth = 0.;
        let pressed = devices::pad_change(
            input as i32,
            value,
            this.add(JOYSTICK_DEADZONE).cast::<f32>().read(),
            &mut *this
                .add(JOYSTICK_MENU_PRESSED + input as usize)
                .cast::<bool>(),
            &mut *menu_sequence.cast::<u64>(),
            &mut *this.add(JOYSTICK_LAST_MENU_PRESS).cast::<u64>(),
            &mut depth,
        );
        if depth > 0. {
            joystick_add_input_buffer_item(this, input, depth, sequence_id);
        }
        TreeKey::Unsigned.visit_equal(
            this.add(JOYSTICK_BINDING),
            (&raw mut input).cast(),
            |entry| {
                let name = entry.add(BINDING_NAME);
                joystick_set_button_down(this, name, depth);
                if pressed && text::bytes(name).starts_with(b"menu_") {
                    let serial = this.add(JOYSTICK_LAST_MENU_PRESS).cast::<u64>().read();
                    ACTIONS
                        .access(TreeKey::Text, this.add(JOYSTICK_MENU_BINDING_PRESSES), name)
                        .cast::<u64>()
                        .write(serial);
                }
            },
        );
        depth > 0.
    }
}

pub(crate) unsafe extern "C" fn joystick_menu_binding_predates(
    this: Ptr,
    name: Ptr,
    serial: u64,
) -> bool {
    unsafe {
        serial != 0
            && TreeKey::Text
                .pair(this.add(JOYSTICK_MENU_BINDING_PRESSES), name)
                .is_none_or(|p| p.add(ACTION_VALUE).cast::<u64>().read() < serial)
    }
}

pub(crate) unsafe extern "C" fn joystick_process_binding(this: Ptr, mut input: u32, command: Ptr) {
    unsafe {
        BINDINGS.append_equal(
            TreeKey::Unsigned,
            this.add(JOYSTICK_BINDING),
            (&raw mut input).cast(),
            command,
        );
    }
}

pub(crate) unsafe extern "C" fn joystick_get_button_down(this: Ptr, name: Ptr) -> f32 {
    unsafe {
        TreeKey::Text
            .pair(this.add(JOYSTICK_BUTTONS_DOWN), name)
            .map_or(0., |p| p.add(ACTION_VALUE).cast::<f32>().read())
    }
}

pub(crate) unsafe extern "C" fn joystick_set_button_down(this: Ptr, name: Ptr, depth: f32) {
    unsafe {
        ACTIONS
            .access(TreeKey::Text, this.add(JOYSTICK_BUTTONS_DOWN), name)
            .cast::<f32>()
            .write(depth);
    }
}

pub(crate) unsafe extern "C" fn joystick_clear_binding(this: Ptr) {
    unsafe {
        BINDINGS.clear(this.add(JOYSTICK_BINDING));
    }
}

// Joystick::AddInputBufferItem
pub(crate) unsafe extern "C" fn joystick_add_input_buffer_item(
    this: Ptr,
    input: u32,
    depth: f32,
    serial: u32,
) {
    unsafe {
        devices::pad_record(
            (this.add(JOYSTICK_BUTTON_INPUT_BUFFER)).cast(),
            &mut *(this.add(JOYSTICK_BUTTON_INPUT_BUFFER_COUNT)).cast(),
            serial,
            input as i32,
            depth,
        );
    }
}

pub(crate) unsafe extern "C" fn joystick_get_joystick_inputs(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let count = this
            .add(JOYSTICK_BUTTON_INPUT_BUFFER_COUNT)
            .cast::<usize>()
            .read();
        debug_assert!(count <= 16);
        let buffer = this.add(JOYSTICK_BUTTON_INPUT_BUFFER).cast::<[u8; 12]>();
        view::vector::collect_copy::<12, _>(
            output,
            std::slice::from_raw_parts(buffer, count.min(16)),
        );
        output
    }
}

// KeyState::KeyState
pub(crate) unsafe extern "C" fn initialize_key_state_key_state(this: Ptr) {
    unsafe {
        *this.add(KEY_STATE_COUNT).cast::<i32>() = 0i32;
        *this.add(KEY_STATE_DEPTH_COUNT).cast::<i32>() = 0i32;
        *this.add(KEY_STATE_DEPTH).cast::<f32>() = 0i32 as f32;
    }
}

// KeyState::operator!=

// PlayerInput::PlayerInput
pub(crate) unsafe extern "C" fn initialize_player_input_player_input(this: Ptr) {
    unsafe {
        *this.add(PLAYER_INPUT_ENABLED).cast::<bool>() = true;
        *this.add(PLAYER_INPUT_REMOTE_CONTROLLED).cast::<bool>() = false;
        view::owners::tree(this.add(PLAYER_INPUT_KEY_DOWN));
        view::owners::tree(this.add(PLAYER_INPUT_HELD_IN_SHOP));
    }
}

pub(crate) unsafe extern "C" fn destroy_player_input(this: Ptr) {
    // Both node types start with the owned name. KeyState contains
    // counters and a scalar depth, with no additional drop work.
    const HELD: Ops = Ops::owned(64, 0, action, text::destroy);
    const KEYS: Ops = Ops::owned(80, 32, action, text::destroy);
    unsafe {
        HELD.free(this.add(PLAYER_INPUT_HELD_IN_SHOP));
        KEYS.free(this.add(PLAYER_INPUT_KEY_DOWN));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Storage;

    fn name<T>(s: &[u8], call: impl FnOnce(Ptr) -> T) -> T {
        unsafe {
            let text = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let ptr =
                text.create(|dst| text::from_bytes(dst, s.as_ptr().cast_mut(), s.len() as u64));
            call(ptr)
        }
    }

    #[test]
    fn repeated_rebind_keeps_all_actions_in_order_and_one_press_per_tilt() {
        let device = std::pin::pin!(Storage::<392>::new(Some(destroy)));
        let mut sequence = 41_u64;
        let trigger = 20;
        let commands: &[&[u8]] = &[
            b"menu_shop_ready",
            b"attack",
            b"menu_profile_category_next",
            b"attack",
        ];
        unsafe {
            let pad = device.create(|dst| initialize_joystick_joystick(dst, 1.0));
            let bindings = pad.add(JOYSTICK_BINDING);
            for _ in 0..10 {
                joystick_clear_binding(pad);
                assert!(view::tree::empty(bindings));
                for (&index, &command) in [22, 20, 7, 20, 20, 3, 20].iter().zip(
                    [
                        b"next".as_slice(),
                        commands[0],
                        b"jump",
                        commands[1],
                        commands[2],
                        b"crouch",
                        commands[3],
                    ]
                    .iter(),
                ) {
                    name(command, |s| joystick_process_binding(pad, index, s));
                }
                let mut key = trigger;
                let mut actions = Vec::new();
                TreeKey::Unsigned.visit_equal(bindings, (&raw mut key).cast(), |entry| {
                    actions.push(text::bytes(entry.add(BINDING_NAME)).to_vec());
                });
                assert_eq!(actions, commands);
                assert_eq!(view::tree::size(bindings), 7);
            }
            let mut send = |axis, value, id| {
                joystick_handle_input_change(pad, axis, value, id, (&raw mut sequence).cast())
            };
            assert!(send(trigger, 32767., 1));
            assert!(send(trigger, 32767., 2));
            assert!(!send(30, 1., 3));
            for &command in commands {
                name(command, |s| {
                    assert_eq!(joystick_get_button_down(pad, s), 1.);
                    assert_eq!(
                        joystick_menu_binding_predates(pad, s, 42),
                        !command.starts_with(b"menu_")
                    );
                    assert!(joystick_menu_binding_predates(pad, s, 43));
                });
            }
            assert!(!send(trigger, 0., 4));
            assert!(send(trigger, 32767., 5));
            assert_eq!(sequence, 43);
            let output = std::pin::pin!(Storage::<24>::new(Some(view::owners::free)));
            let result = output.create(|dst| {
                joystick_get_joystick_inputs(dst, pad);
            });
            let history = view::elements::<12>(result).read_slice::<[u32; 3]>();
            assert_eq!(
                history,
                &[
                    [1, 20, 1f32.to_bits()],
                    [2, 20, 1f32.to_bits()],
                    [5, 20, 1f32.to_bits()]
                ]
            );
        }
    }
}
