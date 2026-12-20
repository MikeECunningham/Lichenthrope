//! UserInput/keyboard from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: keyboard.cpp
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

#[rustfmt::skip]
#[path = "bindings/keyboard.rs"]
mod ffi;
use super::devices;
use crate::{Ptr, Storage, array_element, copy_bytes, view, zero_bytes};

const KEYBOARD_INPUT_MODE: usize = 0;
const KEYBOARD_KEYS: usize = 8;
const KEYBOARD_KEY_QUEUE_LENGTH: usize = 312;
const KEYBOARD_KEYCODE_INPUT_BUFFER_SEQUENCE_COUNTER: usize = 316;
const KEYBOARD_KEYCODE_INPUT_BUFFER: usize = 320;
const KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT: usize = 576;
const KEYBOARD_LAST_KEY: usize = 584;
const KEYBOARD_LAST_KEY_DELAY: usize = 600;
const KEYBOARD_POLLED: usize = 604;
const KEYBOARD_KEY_QUEUE: usize = 56;
const SDL_KEYSYM_SYM: usize = 4;
const SDL_KEYSYM_SCANCODE: usize = 0;
const PAIR_SECOND: usize = 4;
const KEY_STATUS_DOWN: usize = 0;
const SDL_KEYSYM_MOD: usize = 8;
const KEY_STATUS_PRESSED: usize = 1;
const KIMF_ANY: u32 = 268435455u32;
const SDLK_UNKNOWN: u32 = 0u32;
const SDL_SCANCODE_UNKNOWN: u32 = 0u32;
const SDL_SCANCODE_LSHIFT: u32 = 225u32;
const SDL_SCANCODE_RSHIFT: u32 = 229u32;

// Keyboard::Keyboard
pub(crate) unsafe extern "C" fn initialize_keyboard_keyboard(this: Ptr) {
    unsafe {
        *this.add(KEYBOARD_INPUT_MODE).cast::<u32>() = KIMF_ANY;
        ffi::init_map(this.add(KEYBOARD_KEYS));
        *this.add(KEYBOARD_KEY_QUEUE_LENGTH).cast::<i32>() = 0i32;
        *this
            .add(KEYBOARD_KEYCODE_INPUT_BUFFER_SEQUENCE_COUNTER)
            .cast::<u16>() = 0i32 as u16;
        *this.add(KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT).cast::<u64>() = 0i32 as u64;
        zero_bytes(this.add(KEYBOARD_LAST_KEY), 16);
        *this.add(KEYBOARD_LAST_KEY_DELAY).cast::<f32>() = 0.0f32;
        *this.add(KEYBOARD_POLLED).cast::<bool>() = true;
        ffi::memset(this.add(KEYBOARD_KEY_QUEUE), 0i32, 256u64);
        *this
            .add(KEYBOARD_LAST_KEY)
            .add(SDL_KEYSYM_SYM)
            .cast::<i32>() = SDLK_UNKNOWN as i32;
        *this
            .add(KEYBOARD_LAST_KEY)
            .add(SDL_KEYSYM_SCANCODE)
            .cast::<u32>() = SDL_SCANCODE_UNKNOWN;
    }
}

// Holding a raw pointer to a map node over an input query isn't necessary.
// Each lookup returns a copy of three booleans and cannot create a new key.
unsafe fn query(board: Ptr, request: u32, key: i32, combo: i32, raw: bool, edge: bool) -> bool {
    unsafe {
        let mode = *board.add(KEYBOARD_INPUT_MODE).cast::<u32>();
        devices::key_query(
            devices::Query {
                mode,
                request,
                key,
                combo,
                raw,
                edge,
            },
            |scan| {
                let code = scan as u32;
                let entry = view::tree::lookup::Key::Unsigned.pair(
                    board.add(KEYBOARD_KEYS),
                    std::ptr::from_ref(&code).cast_mut().cast(),
                )?;
                Some(entry.add(PAIR_SECOND).cast::<devices::Status>().read())
            },
            |code| ffi::sdl_get_scancode_from_key(code) as i32,
        )
    }
}

// Keyboard::addKeyQueue
pub(crate) unsafe extern "C" fn keyboard_add_key_queue(
    this: Ptr,
    mut key_value: crate::user_input::keycommands::Keysym,
) {
    let key_value = (&raw mut key_value).cast::<u8>();
    unsafe {
        if *this.add(KEYBOARD_KEY_QUEUE_LENGTH).cast::<i32>() >= 250i32 {
            return;
        }
        let name: Ptr = ffi::sdl_get_key_name(*key_value.add(SDL_KEYSYM_SYM).cast::<i32>());
        let c: u8 = (if (!name.is_null() && (*name.cast::<i8>() != 0i8))
            && !(*name.wrapping_add(1).cast::<i8>() != 0i8)
        {
            *name.cast::<i8>() as i32
        } else {
            0i32
        }) as u8;
        let shift: bool = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            (c != 0u8)
                && (*((ffi::map_at(this.add(KEYBOARD_KEYS), tmp.put(SDL_SCANCODE_LSHIFT)))
                    .add(KEY_STATUS_DOWN))
                .cast::<bool>()
                    || *((ffi::map_at(this.add(KEYBOARD_KEYS), tmp_2.put(SDL_SCANCODE_RSHIFT)))
                        .add(KEY_STATUS_DOWN))
                    .cast::<bool>())
        };
        devices::key_text(
            &mut *(this.add(KEYBOARD_KEY_QUEUE)).cast(),
            &mut *(this.add(KEYBOARD_KEY_QUEUE_LENGTH)).cast(),
            *key_value.add(SDL_KEYSYM_SYM).cast::<i32>(),
            c,
            shift,
        );
    }
}

// Keyboard::addKeyCodeBufferItem
pub(crate) unsafe extern "C" fn keyboard_add_key_code_buffer_item(
    this: Ptr,
    mut key_value: crate::user_input::keycommands::Keysym,
) {
    let key_value = (&raw mut key_value).cast::<u8>();
    unsafe {
        devices::key_record(
            (this.add(KEYBOARD_KEYCODE_INPUT_BUFFER)).cast(),
            &mut *(this.add(KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT)).cast(),
            &mut *(this.add(KEYBOARD_KEYCODE_INPUT_BUFFER_SEQUENCE_COUNTER)).cast(),
            *key_value.add(SDL_KEYSYM_SYM).cast::<i32>() as u32,
            *key_value.add(SDL_KEYSYM_SCANCODE).cast::<u32>(),
            *key_value.add(SDL_KEYSYM_MOD).cast::<u16>(),
        );
    }
}

// Keyboard::handleKeyDown
pub(crate) unsafe extern "C" fn keyboard_handle_key_down(
    this: Ptr,
    mut key_value: crate::user_input::keycommands::Keysym,
    menu: bool,
) {
    let key_value = (&raw mut key_value).cast::<u8>();
    unsafe {
        devices::key_event(
            &mut *(ffi::map_at_2(this.add(KEYBOARD_KEYS), key_value.add(SDL_KEYSYM_SCANCODE)))
                .cast(),
            true,
            menu,
            &mut *(this.add(KEYBOARD_LAST_KEY_DELAY)).cast(),
        );
        ffi::sdl_keysym_assign(this.add(KEYBOARD_LAST_KEY), key_value);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::keyboard_add_key_queue(
                this,
                (tmp.create(|dst| {
                    copy_bytes(key_value, dst, 16);
                }))
                .cast::<crate::user_input::keycommands::Keysym>()
                .read_unaligned(),
            );
        }
    }
}

// Keyboard::handleKeyDownFirst
pub(crate) unsafe extern "C" fn keyboard_handle_key_down_first(
    this: Ptr,
    mut key_value: crate::user_input::keycommands::Keysym,
) {
    let key_value = (&raw mut key_value).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::keyboard_add_key_code_buffer_item(
                this,
                (tmp.create(|dst| {
                    copy_bytes(key_value, dst, 16);
                }))
                .cast::<crate::user_input::keycommands::Keysym>()
                .read_unaligned(),
            );
        }
    }
}

// Keyboard::Update
pub(crate) unsafe extern "C" fn keyboard_update(this: Ptr, dt: f32) {
    unsafe {
        let count: u32 = devices::key_repeat(
            *((ffi::map_at_2(
                this.add(KEYBOARD_KEYS),
                this.add(KEYBOARD_LAST_KEY).add(SDL_KEYSYM_SCANCODE),
            ))
            .add(KEY_STATUS_DOWN))
            .cast::<bool>(),
            &mut *(this.add(KEYBOARD_LAST_KEY_DELAY)).cast(),
            dt,
        );
        {
            let mut i: u32 = 0i32 as u32;
            while (i < count) && (*this.add(KEYBOARD_KEY_QUEUE_LENGTH).cast::<i32>() < 250i32) {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<16>::new(None));
                        ffi::keyboard_add_key_queue(
                            this,
                            (tmp.create(|dst| {
                                copy_bytes(this.add(KEYBOARD_LAST_KEY), dst, 16);
                            }))
                            .cast::<crate::user_input::keycommands::Keysym>()
                            .read_unaligned(),
                        );
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// Keyboard::handleKeyUp
pub(crate) unsafe extern "C" fn keyboard_handle_key_up(
    this: Ptr,
    mut key_value: crate::user_input::keycommands::Keysym,
) {
    let key_value = (&raw mut key_value).cast::<u8>();
    unsafe {
        devices::key_event(
            &mut *(ffi::map_at_2(this.add(KEYBOARD_KEYS), key_value.add(SDL_KEYSYM_SCANCODE)))
                .cast(),
            false,
            false,
            &mut *(this.add(KEYBOARD_LAST_KEY_DELAY)).cast(),
        );
    }
}

// Keyboard::isKeycodeDown
pub(crate) unsafe extern "C" fn keyboard_is_keycode_down(
    this: Ptr,
    key_value: i32,
    mask: u32,
) -> bool {
    unsafe { query(this, mask, key_value, 0i32, false, false) }
}

// Keyboard::isScancodeDown
pub(crate) unsafe extern "C" fn keyboard_is_scancode_down(
    this: Ptr,
    key_value: u32,
    mask: u32,
) -> bool {
    unsafe { query(this, mask, key_value as i32, 0i32, 1i32 != 0i32, false) }
}

// Keyboard::wasScancodePressed
pub(crate) unsafe extern "C" fn keyboard_was_scancode_pressed(
    this: Ptr,
    key_value: u32,
    mask: u32,
) -> bool {
    unsafe {
        query(
            this,
            mask,
            key_value as i32,
            0i32,
            1i32 != 0i32,
            1i32 != 0i32,
        )
    }
}

// Keyboard::clearKeyPresses
pub(crate) unsafe extern "C" fn keyboard_clear_key_presses(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(KEYBOARD_KEYS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_2(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let iter: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let key_value: Ptr = iter.add(PAIR_SECOND);
                        *key_value.add(KEY_STATUS_PRESSED).cast::<bool>() = false;
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
    }
}

// Keyboard::SetMode
pub(crate) unsafe extern "C" fn keyboard_set_mode(this: Ptr, kimf: u32) {
    unsafe {
        *this.add(KEYBOARD_INPUT_MODE).cast::<u32>() = kimf;
    }
}

// Keyboard::GetModes
pub(crate) unsafe extern "C" fn keyboard_get_modes(this: Ptr) -> u32 {
    unsafe { *this.add(KEYBOARD_INPUT_MODE).cast::<u32>() }
}

// Keyboard::GetKeyboardInputs
pub(crate) unsafe extern "C" fn keyboard_get_keyboard_inputs(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let presses_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let presses = presses_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_resize(
            presses,
            *this.add(KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT).cast::<u64>(),
        );
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < *this.add(KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT).cast::<u64>() {
                {
                    ffi::keyboard_press_assign(
                        view::elements::<16>(presses).get(i as u64),
                        array_element::<16>(this.add(KEYBOARD_KEYCODE_INPUT_BUFFER), i as isize),
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
        ffi::init_vector_2(output, presses);
        output
    }
}
