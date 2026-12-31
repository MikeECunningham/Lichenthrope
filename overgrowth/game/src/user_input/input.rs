//! UserInput/input from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: testmain.h
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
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
#[path = "bindings/input.rs"]
mod ffi;
pub(crate) const SDL_EVENTS: crate::view::element::Ops = crate::view::element::Ops::plain(56);
pub(crate) const CONTROLLER_BINDINGS: crate::view::element::Ops =
    crate::view::element::Ops::plain(12);

/// Transfer the pending presses to the polling frame. Subsequent events
/// accumulate in an independent set even if the caller is still iterating.
pub(crate) unsafe fn take_join_presses(output: Ptr, this: Ptr) {
    unsafe {
        view::tree::mutation::move_init(output, this.add(INPUT_CONTROLLER_JOIN_PRESSES));
    }
}
use super::actions::{self, Key, KeyFilter};
use crate::{NULL, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const JOYSTICK_STRUCT_GAMEPAD_BIND: usize = 16;
const JOYSTICK_STRUCT_JOYSTICK: usize = 40;
const SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE: usize = 0;
const SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE: usize = 4;
const BUTTON: usize = 0;
const AXIS: usize = 0;
const HAT: usize = 0;
const HAT_2: usize = 0;
const HAT_MASK: usize = 4;
const PAIR_SECOND: usize = 8;
const JOYSTICK_STRUCT_SDL_JOYSTICK: usize = 0;
const PAIR_FIRST: usize = 0;
const INPUT_LAST_CONTROLLER_EVENT_TIME: usize = 4;
const INPUT_LAST_MOUSE_EVENT_TIME: usize = 8;
const INPUT_LAST_KEYBOARD_EVENT_TIME: usize = 12;
const INPUT_IGNORE_MOUSE_FRAME: usize = 16;
const INPUT_NUM_PLAYERS: usize = 4408;
const INPUT_QUIT_REQUESTED: usize = 4584;
const INPUT_ALLOW_CONTROLLER_INPUT: usize = 5560;
const INPUT_USE_CONTROLLER_INPUT: usize = 5561;
const INPUT_IN_FOCUS: usize = 5562;
const INPUT_GRAB_MOUSE: usize = 5564;
const INPUT_INVERT_X_MOUSE_LOOK: usize = 5565;
const INPUT_INVERT_Y_MOUSE_LOOK: usize = 5566;
const INPUT_USE_RAW_INPUT: usize = 5572;
const INPUT_JOYSTICK_SEQUENCE_ID: usize = 5576;
const INPUT_JOYSTICK_ASSIGNMENT_DIRTY: usize = 5580;
const INPUT_PLAYER_INPUTS: usize = 4560;
const PLAYER_INPUT_ENABLED: usize = 0;
const INPUT_OPEN_JOYSTICKS: usize = 4592;
const JOYSTICK_STRUCT_PLAYER_INPUT: usize = 432;
const JOYSTICK_LOOK_SENSITIVITY: usize = 200;
const JOYSTICK_DEADZONE: usize = 204;
const INPUT_GRAB_REQUESTED: usize = 5563;
const INPUT_CURSOR: usize = 24;
const SDL_EVENT_TYPE: usize = 0;
const SDL_EVENT_MOTION: usize = 0;
const SDL_MOUSE_MOTION_EVENT_X: usize = 20;
const INPUT_MOUSE: usize = 5248;
const MOUSE_POS: usize = 144;
const SDL_MOUSE_MOTION_EVENT_Y: usize = 24;
const SDL_MOUSE_MOTION_EVENT_XREL: usize = 28;
const SDL_MOUSE_MOTION_EVENT_YREL: usize = 32;
const SDL_EVENT_WHEEL: usize = 0;
const SDL_MOUSE_WHEEL_EVENT_X: usize = 16;
const SDL_MOUSE_WHEEL_EVENT_Y: usize = 20;
const SDL_EVENT_KEY: usize = 0;
const SDL_KEYBOARD_EVENT_REPEAT: usize = 13;
const INPUT_MOUSE_KEYBOARD_MENU_ACTIVITY: usize = 4392;
const MENU_ACTIVITY_SOURCE: usize = 0;
const INPUT_MENU_INPUT_SEQUENCE: usize = 4384;
const MENU_ACTIVITY_SERIAL: usize = 8;
const INPUT_MENU_KEY_PRESSES: usize = 280;
const SDL_KEYBOARD_EVENT_KEYSYM: usize = 16;
const SDL_KEYSYM_SCANCODE: usize = 0;
const INPUT_LAST_MENU_POINTER_ACTIVITY: usize = 4376;
const INPUT_KEYBOARD_LOCAL_PLAYER: usize = 4412;
const INPUT_KEYBOARD_MENU_SHARED: usize = 4472;
const SDL_EVENT_WINDOW: usize = 0;
const SDL_WINDOW_EVENT_EVENT: usize = 12;
const SDL_EVENT_COMMON: usize = 0;
const SDL_COMMON_EVENT_TIMESTAMP: usize = 4;
const MOUSE_DELTA: usize = 152;
const GRAPHICS_SDL_WINDOW: usize = 184;
const SDL_EVENT_BUTTON: usize = 0;
const SDL_MOUSE_BUTTON_EVENT_BUTTON: usize = 16;
const SDL_MOUSE_BUTTON_EVENT_CLICKS: usize = 18;
const SDL_KEYSYM_SYM: usize = 4;
const INPUT_BINDINGS: usize = 4512;
const INPUT_KEYBOARD: usize = 4640;
const SDL_EVENT_JAXIS: usize = 0;
const SDL_JOY_AXIS_EVENT_WHICH: usize = 8;
const SDL_JOY_AXIS_EVENT_AXIS: usize = 12;
const SDL_JOY_AXIS_EVENT_VALUE: usize = 16;
const SDL_EVENT_JBUTTON: usize = 0;
const SDL_JOY_BUTTON_EVENT_WHICH: usize = 8;
const INPUT_CONTROLLER_JOIN_PRESSES: usize = 4424;
const INPUT_LAST_CONTROLLER_BUTTON_INSTANCE: usize = 4476;
const INPUT_LAST_CONTROLLER_BUTTON_TIME: usize = 4480;
const SDL_JOY_BUTTON_EVENT_BUTTON: usize = 12;
const SDL_JOY_BUTTON_EVENT_STATE: usize = 13;
const SDL_EVENT_JHAT: usize = 0;
const SDL_JOY_HAT_EVENT_WHICH: usize = 8;
const SDL_JOY_HAT_EVENT_VALUE: usize = 13;
const SDL_JOY_HAT_EVENT_HAT: usize = 12;
const SDL_EVENT_JDEVICE: usize = 0;
const SDL_JOY_DEVICE_EVENT_WHICH: usize = 8;
const INPUT_PRESERVE_REMOTE_INPUTS: usize = 4484;
const INPUT_INJECTED_KEYS: usize = 80;
const INPUT_INJECTED_PLAYER_KEYS: usize = 136;
const INPUT_INJECTED_LOOK: usize = 128;
const INPUT_INJECTED_PLAYER_LOOK: usize = 184;
const PAIR_SECOND_2: usize = 8;
const PLAYER_INPUT_KEY_DOWN: usize = 8;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_3: usize = 32;
const INJECTED_KEY_DEPTH: usize = 0;
const INJECTED_KEY_STEPS_LEFT: usize = 4;
const PAIR_SECOND_4: usize = 4;
const PLAYER_INPUT_REMOTE_CONTROLLED: usize = 1;
const INPUT_POLLED_MENU_SOURCES: usize = 232;
const PAIR_SECOND_5: usize = 32;
const PAIR_FIRST_3: usize = 0;
const JOYSTICK_BUTTONS_DOWN: usize = 208;
const PAIR_SECOND_6: usize = 32;
const PAIR_FIRST_4: usize = 0;
const PAIR_FIRST_5: usize = 0;
const PAIR_SECOND_7: usize = 32;
const INPUT_MOUSE_SENSITIVITY: usize = 5568;
const PLAYER_INPUT_HELD_IN_SHOP: usize = 56;
const INPUT_KEYBOARD_JOIN_PRESSED: usize = 4416;
const PAIR_FIRST_6: usize = 0;
const PAIR_SECOND_8: usize = 32;
const INPUT_LOCAL_PLAYER_INPUTS: usize = 4488;
const PAIR_SECOND_9: usize = 8;
const CONFIG_MAP: usize = 0;
const PAIR_FIRST_7: usize = 0;
const PAIR_SECOND_10: usize = 32;
const CONFIG_VAL_DATA: usize = 0;
const INPUT_DEBUG_KEYS: usize = 1;
const KEY_STATE_COUNT: usize = 0;
const MOUSE_WHEEL_DELTA_Y: usize = 164;
const MOUSE_WHEEL_DELTA_X: usize = 160;
const MOUSE_MOUSE_DOWN: usize = 180;
const JOYSTICK_PRESS_S_ID: usize = 0;
const SDL_CONTROLLER_BINDTYPE_NONE: u32 = 0u32;
const SDL_CONTROLLER_BINDTYPE_BUTTON: u32 = 1u32;
const SDL_CONTROLLER_BINDTYPE_AXIS: u32 = 2u32;
const SDL_CONTROLLER_BINDTYPE_HAT: u32 = 3u32;
const INFO: u32 = 4u32;
const WARNING: u32 = 8u32;
const NUM_INPUTS: u32 = 21u32;
const SDL_CONTROLLER_AXIS_MAX: i32 = 6i32;
const NONE: u32 = 30u32;
const SDL_CONTROLLER_BUTTON_MAX: i32 = 21i32;
const SDL_TRUE: u32 = 1u32;
const SDL_FALSE: u32 = 0u32;
const SDL_MOUSEMOTION: u32 = 1024u32;
const SDL_MOUSEWHEEL: u32 = 1027u32;
const SDL_MOUSEBUTTONDOWN: u32 = 1025u32;
const SDL_KEYDOWN: u32 = 768u32;
const KEYBOARD: i32 = 1i32;
const MOUSE: i32 = 0i32;
const CONTROLLER: i32 = 2i32;
const SDL_WINDOWEVENT: u32 = 512u32;
const SDL_MOUSEBUTTONUP: u32 = 1026u32;
const SDL_KEYUP: u32 = 769u32;
const SDL_JOYAXISMOTION: u32 = 1536u32;
const SDL_JOYBUTTONDOWN: u32 = 1539u32;
const SDL_JOYBUTTONUP: u32 = 1540u32;
const SDL_JOYHATMOTION: u32 = 1538u32;
const SDL_JOYDEVICEADDED: u32 = 1541u32;
const SDL_JOYDEVICEREMOVED: u32 = 1542u32;
const SDL_WINDOWEVENT_FOCUS_LOST: u32 = 13u32;
const SDL_WINDOWEVENT_FOCUS_GAINED: u32 = 12u32;
const L_STICK_X: u32 = 15u32;
const L_STICK_Y: u32 = 16u32;
const R_STICK_X: u32 = 17u32;
const R_STICK_Y: u32 = 18u32;
const L_TRIGGER: u32 = 19u32;
const R_TRIGGER: u32 = 20u32;
const L_STICK_XP: u32 = 23u32;
const L_STICK_XN: u32 = 22u32;
const L_STICK_YP: u32 = 25u32;
const L_STICK_YN: u32 = 24u32;
const R_STICK_XP: u32 = 27u32;
const R_STICK_XN: u32 = 26u32;
const R_STICK_YP: u32 = 29u32;
const R_STICK_YN: u32 = 28u32;
const KIMF_PLAYING: u32 = 2u32;
const KIMF_ANY: u32 = 268435455u32;
const SDL_SCANCODE_G: u32 = 10;
const SDL_SCANCODE_P: u32 = 19u32;
const SDLK_RETURN: u32 = 13u32;
const SDLK_KP_ENTER: u32 = 1073741912u32;
const NUM_BUTTONS: u32 = 11u32;
const HELD: u32 = 2u32;

// Input::JoystickStruct::JoystickStruct
pub(crate) unsafe extern "C" fn initialize_joystick_struct_joystick_struct(this: Ptr) {
    unsafe {
        ffi::init_vector(this.add(JOYSTICK_STRUCT_GAMEPAD_BIND));
        ffi::init_joystick(this.add(JOYSTICK_STRUCT_JOYSTICK), 1.0f32);
    }
}

// (anonymous namespace)::IsPlayerGamepadCategory
pub(crate) unsafe extern "C" fn anonymous_namespace_is_player_gamepad_category(
    category: Ptr,
) -> bool {
    unsafe {
        if (view::characters(category).len() <= (8i32 as u64))
            || (ffi::basic_string_compare(category, 0i32 as u64, 8i32 as u64, c_text(c"gamepad_"))
                != 0i32)
        {
            return false;
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_all_of(
                tmp_2.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::cursor(tmp.create(|dst| {
                            view::set_pointer(dst, view::characters(category).first);
                        }))
                        .wrapping_offset(((8i32 as i64) as isize).wrapping_mul(1)),
                    );
                }),
                tmp_3.create(|dst| {
                    view::set_pointer(dst, view::characters(category).last);
                }),
                tmp_4.create(|dst| {
                    {
                        zero_bytes(dst, 1);
                    };
                }),
            )
        }
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_is_player_gamepad_category_callback(
    _environment: Ptr,
    c: u8,
) -> i32 {
    crate::text::digit(c as i32)
}

// (anonymous namespace)::StringFromBind

// (anonymous namespace)::PrintControllers
pub(crate) unsafe extern "C" fn anonymous_namespace_print_controllers(open_joysticks: Ptr) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"input.cpp", 84)
                .bytes(b"Current controllers:")
                .newline();
        }
        {
            let range1: Ptr = open_joysticks;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let open_joystick: Ptr = ffi::rb_tree_const_iterator_star(begin1);
                    {
                        let js: Ptr = open_joystick.add(PAIR_SECOND);
                        let joystick: Ptr = *ffi::reference_counter_get_const(js)
                            .add(JOYSTICK_STRUCT_SDL_JOYSTICK)
                            .cast::<Ptr>();
                        {
                            crate::logging::Line::new(INFO, b"__", b"input.cpp", 88)
                                .bytes(b"Joystick")
                                .number((open_joystick.add(PAIR_FIRST)).cast::<i32>().read())
                                .bytes(b",")
                                .c_string(ffi::sdl_joystick_name(joystick))
                                .newline();
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next(begin1);
            }
        }
    }
}

// Input::Input
pub(crate) mod lifetime;
pub(crate) unsafe extern "C" fn initialize_input_input(this: Ptr) {
    unsafe {
        *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = 0.0f32;
        *this.add(INPUT_LAST_MOUSE_EVENT_TIME).cast::<f32>() = 0.0f32;
        *this.add(INPUT_LAST_KEYBOARD_EVENT_TIME).cast::<f32>() = 0.0f32;
        *this.add(INPUT_IGNORE_MOUSE_FRAME).cast::<bool>() = false;
        *this.add(INPUT_NUM_PLAYERS).cast::<u32>() = 0i32 as u32;
        *this.add(INPUT_QUIT_REQUESTED).cast::<bool>() = false;
        *this.add(INPUT_ALLOW_CONTROLLER_INPUT).cast::<bool>() = true;
        *this.add(INPUT_USE_CONTROLLER_INPUT).cast::<bool>() = false;
        *this.add(INPUT_IN_FOCUS).cast::<bool>() = true;
        *this.add(INPUT_GRAB_MOUSE).cast::<bool>() = false;
        *this.add(INPUT_INVERT_X_MOUSE_LOOK).cast::<bool>() = false;
        *this.add(INPUT_INVERT_Y_MOUSE_LOOK).cast::<bool>() = false;
        *this.add(INPUT_USE_RAW_INPUT).cast::<bool>() = false;
        *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>() = 0i32 as u32;
        *this.add(INPUT_JOYSTICK_ASSIGNMENT_DIRTY).cast::<bool>() = true;
        ffi::vector_resize(this.add(INPUT_PLAYER_INPUTS), 4i32 as u64);
        // Default to only having one active player input.
        *((view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).get(0i32 as u64))
            .add(PLAYER_INPUT_ENABLED))
        .cast::<bool>() = true;
        *((view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).get(1i32 as u64))
            .add(PLAYER_INPUT_ENABLED))
        .cast::<bool>() = false;
        *((view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).get(2i32 as u64))
            .add(PLAYER_INPUT_ENABLED))
        .cast::<bool>() = false;
        *((view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).get(3i32 as u64))
            .add(PLAYER_INPUT_ENABLED))
        .cast::<bool>() = false;
    }
}

// Input::SetInvertXMouseLook
pub(crate) unsafe extern "C" fn input_set_invert_x_mouse_look(this: Ptr, val: bool) {
    unsafe {
        *this.add(INPUT_INVERT_X_MOUSE_LOOK).cast::<bool>() = val;
    }
}

// Input::SetInvertYMouseLook
pub(crate) unsafe extern "C" fn input_set_invert_y_mouse_look(this: Ptr, val: bool) {
    unsafe {
        *this.add(INPUT_INVERT_Y_MOUSE_LOOK).cast::<bool>() = val;
    }
}

// Input::UpdateGamepadLookSensitivity
pub(crate) unsafe extern "C" fn input_update_gamepad_look_sensitivity(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(INPUT_OPEN_JOYSTICKS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_2(dst, range1);
            });
            while ffi::std_different_2(begin1, end1) {
                'body_1: {
                    let open_joystick: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let profile: i32 = ffi::input_local_player_index_for_input_id(
                            this,
                            *((ffi::reference_counter_get(open_joystick.add(PAIR_SECOND)))
                                .add(JOYSTICK_STRUCT_PLAYER_INPUT))
                            .cast::<i32>(),
                        );
                        if profile < 0i32 {
                            break 'body_1;
                        }
                        let buffer_storage = std::pin::pin!(Storage::<64>::new(None));
                        let buffer = buffer_storage.zeroed();
                        ffi::sprintf(buffer, c_text(c"gamepad_%i_look_sensitivity"), profile);
                        let mut sensitivity: f32 = {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::string_variant_to_number(ffi::config_at(
                                ffi::global_config(),
                                tmp.create(|dst| {
                                    ffi::init_basic_string(dst, buffer);
                                }),
                            ))
                        };
                        if sensitivity <= 0.0f32 {
                            {
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                sensitivity = ffi::string_variant_to_number(ffi::config_at(
                                    ffi::global_config(),
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"gamepad_look_sensitivity"),
                                        );
                                    }),
                                ));
                            }
                        }
                        *(((ffi::reference_counter_get(open_joystick.add(PAIR_SECOND)))
                            .add(JOYSTICK_STRUCT_JOYSTICK))
                        .add(JOYSTICK_LOOK_SENSITIVITY))
                        .cast::<f32>() = if sensitivity > 0.0f32 {
                            sensitivity
                        } else {
                            1.25f32
                        };
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
    }
}

// Input::UpdateGamepadDeadzone
pub(crate) unsafe extern "C" fn input_update_gamepad_deadzone(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(INPUT_OPEN_JOYSTICKS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_2(dst, range1);
            });
            while ffi::std_different_2(begin1, end1) {
                'body_1: {
                    let open_joystick: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let profile: i32 = ffi::input_local_player_index_for_input_id(
                            this,
                            *((ffi::reference_counter_get(open_joystick.add(PAIR_SECOND)))
                                .add(JOYSTICK_STRUCT_PLAYER_INPUT))
                            .cast::<i32>(),
                        );
                        if profile < 0i32 {
                            break 'body_1;
                        }
                        let buffer_storage = std::pin::pin!(Storage::<64>::new(None));
                        let buffer = buffer_storage.zeroed();
                        ffi::sprintf(buffer, c_text(c"gamepad_%i_deadzone"), profile);
                        let key_value_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let key_value = {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            key_value_storage.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    if view::characters(ffi::string_variant_raw(ffi::config_at(
                                        ffi::global_config(),
                                        tmp.create(|dst| {
                                            ffi::init_basic_string(dst, buffer);
                                        }),
                                    )))
                                    .is_empty()
                                    {
                                        c_text(c"gamepad_deadzone")
                                    } else {
                                        buffer
                                    },
                                );
                            })
                        };
                        *(((ffi::reference_counter_get(open_joystick.add(PAIR_SECOND)))
                            .add(JOYSTICK_STRUCT_JOYSTICK))
                        .add(JOYSTICK_DEADZONE))
                        .cast::<f32>() = if view::characters(ffi::string_variant_raw(
                            ffi::config_at(ffi::global_config(), key_value),
                        ))
                        .is_empty()
                        {
                            0.075_f32
                        } else {
                            ffi::string_variant_to_number(ffi::config_at(
                                ffi::global_config(),
                                key_value,
                            ))
                        };
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
    }
}

// Input::OpenJoystick
pub(crate) unsafe extern "C" fn input_open_joystick(this: Ptr, index: i32) {
    unsafe {
        let null_bind_storage = std::pin::pin!(Storage::<12>::new(None));
        let null_bind = null_bind_storage.create(|dst| {
            zero_bytes(dst, 12);
        });
        *null_bind
            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE)
            .cast::<u32>() = SDL_CONTROLLER_BINDTYPE_NONE;
        *null_bind
            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)
            .add(AXIS)
            .cast::<i32>() = 0i32;
        let gamepad_binding_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let gamepad_binding = gamepad_binding_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        if ffi::sdl_is_game_controller(index) != 0u32 {
            let name: Ptr = ffi::sdl_game_controller_name_for_index(index);
            {
                crate::logging::Line::new(INFO, b"__", b"input.cpp", 172)
                    .bytes(b"Attached controller ")
                    .number((index) as i32)
                    .bytes(b":")
                    .c_string(if !name.is_null() {
                        name
                    } else {
                        c_text(c"Unknown Controller")
                    })
                    .newline();
            }
            let controller: Ptr = ffi::sdl_game_controller_open(index);
            if controller.is_null() {
                {
                    crate::logging::Line::new(WARNING, b"__", b"input.cpp", 176)
                        .bytes(b"Could not open GameController: ")
                        .c_string(ffi::sdl_get_error())
                        .newline();
                }
                return;
            }
            ffi::vector_resize_2(gamepad_binding, NUM_INPUTS as u64, null_bind);
            {
                let mut i: i32 = 0i32;
                while i < SDL_CONTROLLER_AXIS_MAX {
                    {
                        let bind_storage = std::pin::pin!(Storage::<12>::new(None));
                        let bind = bind_storage.create(|dst| {
                            ffi::sdl_game_controller_get_bind_for_axis(dst, controller, i);
                        });
                        let input: u32 = ffi::sdl_controller_axis_to_controller(i);
                        if (input as i32) != (NONE as i32) {
                            ffi::sdl_game_controller_button_bind_assign(
                                view::elements::<12>(gamepad_binding).get(input as u64),
                                bind,
                            );
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            {
                let mut i_2: i32 = 0i32;
                while i_2 < SDL_CONTROLLER_BUTTON_MAX {
                    {
                        let bind_2_storage = std::pin::pin!(Storage::<12>::new(None));
                        let bind_2 = bind_2_storage.create(|dst| {
                            ffi::sdl_game_controller_get_bind_for_button(dst, controller, i_2);
                        });
                        let input_2: u32 = ffi::sdl_controller_button_to_controller(i_2);
                        if (input_2 as i32) != (NONE as i32) {
                            ffi::sdl_game_controller_button_bind_assign(
                                view::elements::<12>(gamepad_binding).get(input_2 as u64),
                                bind_2,
                            );
                        }
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
        } else {
            return;
        }
        let name_2: Ptr = ffi::sdl_joystick_name_for_index(index);
        {
            crate::logging::Line::new(INFO, b"__", b"input.cpp", 204)
                .bytes(b"Attached joystick ")
                .number((index) as i32)
                .bytes(b":")
                .c_string(if !name_2.is_null() {
                    name_2
                } else {
                    c_text(c"Unknown Joystick")
                })
                .newline();
        }
        let joystick: Ptr = ffi::sdl_joystick_open(index);
        if joystick.is_null() {
            ffi::display_error(c_text(c"Error"), c_text(c"Could not open Joystick"));
            return;
        }
        // Add configured bindings to binding internal map
        let mut id: i32 = ffi::sdl_joystick_instance_id(joystick);
        let js: Ptr = ffi::map_at(this.add(INPUT_OPEN_JOYSTICKS), (&raw mut id).cast::<u8>());
        *ffi::reference_counter_get(js)
            .add(JOYSTICK_STRUCT_SDL_JOYSTICK)
            .cast::<Ptr>() = joystick;
        ffi::vector_assign(
            ffi::reference_counter_get(js).add(JOYSTICK_STRUCT_GAMEPAD_BIND),
            gamepad_binding,
        );
        *ffi::reference_counter_get(js)
            .add(JOYSTICK_STRUCT_PLAYER_INPUT)
            .cast::<i32>() = 1i32.wrapping_neg();
        *this.add(INPUT_JOYSTICK_ASSIGNMENT_DIRTY).cast::<bool>() = true;
        {
            *ffi::reference_counter_get(js)
                .add(JOYSTICK_STRUCT_JOYSTICK)
                .add(JOYSTICK_DEADZONE)
                .cast::<f32>() = crate::internal::config::lookup::float("gamepad_0_deadzone");
        }
    }
}

// Input::CloseJoystick
pub(crate) unsafe extern "C" fn input_close_joystick(this: Ptr, mut instance_id: i32) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(
                dst,
                this.add(INPUT_OPEN_JOYSTICKS),
                (&raw mut instance_id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                }),
            )
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                tmp_3.create(|dst| {
                    ffi::map_erase(
                        dst,
                        this.add(INPUT_OPEN_JOYSTICKS),
                        tmp_2.create(|dst| {
                            copy_bytes(iter, dst, 8);
                        }),
                    );
                });
            }
            *this.add(INPUT_JOYSTICK_ASSIGNMENT_DIRTY).cast::<bool>() = true;
        }
    }
}

// AddGameControllerDB
pub(crate) unsafe extern "C" fn add_game_controller_db() {
    unsafe {
        // Load mappings from crowd-sourced controller database
        // Update at:
        // https://github.com/gabomdq/SDL_GameControllerDB/blob/master/gamecontrollerdb.txt
        let file_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_disk_file_descriptor)));
        let file = file_storage.create(|dst| {
            ffi::init_disk_file_descriptor(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::disk_file_descriptor_open(
                file,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Data/gamecontrollerdb.txt"));
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"r"));
                }),
            ))
        } {
            return;
        }
        let size = ffi::disk_file_descriptor_get_size(file);
        if (1..=16 * 1024 * 1024).contains(&size) {
            let mut bytes = vec![0; size as usize];
            let n = ffi::disk_file_descriptor_read_bytes_partial(file, bytes.as_mut_ptr(), size);
            if let Some(database) = bytes
                .get(..n as usize)
                .and_then(|b| std::str::from_utf8(b).ok())
            {
                lichenthrope_platform::pads::configure(database);
            }
        }
        ffi::disk_file_descriptor_close(file);
    }
}

// Input::Initialize
pub(crate) unsafe extern "C" fn input_initialize(this: Ptr) {
    unsafe {
        ffi::init_key_translator();
        ffi::add_game_controller_db();
        {
            let mut i: i32 = 0i32;
            while i < ffi::sdl_num_joysticks() {
                {
                    ffi::input_open_joystick(this, i);
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::anonymous_namespace_print_controllers(this.add(INPUT_OPEN_JOYSTICKS));
        ffi::input_process_bindings(this);
        ffi::input_set_up_for_x_players(this, 0i32 as u32);
    }
}

// Input::Dispose
pub(crate) unsafe extern "C" fn input_dispose(_this: Ptr) {
    lichenthrope_platform::pads::shutdown();
}

// Input::GetGrabMouse
pub(crate) unsafe extern "C" fn input_get_grab_mouse(this: Ptr) -> bool {
    unsafe { *this.add(INPUT_GRAB_MOUSE).cast::<bool>() }
}

// UIShowCursor
pub(crate) unsafe extern "C" fn ui_show_cursor(show: bool) {
    {
        if show {
            ffi::sdl_show_cursor(1i32);
        } else {
            ffi::sdl_show_cursor(0i32);
        }
    }
}

// UICursorVisible
pub(crate) unsafe extern "C" fn ui_cursor_visible() -> bool {
    ffi::sdl_show_cursor(1i32.wrapping_neg()) == 1i32
}

// Replay transport can temporarily release a captured pointer. The
// original grab request belongs to the game, even across focus changes.
thread_local! {
    static VIEWER_CURSOR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

unsafe extern "C" {
    fn lich_viewer_free_cursor() -> bool;
    fn lich_viewer_pointer(phase: u8, x: i32, y: i32) -> bool;
}

pub(crate) fn viewer_cursor() -> bool {
    VIEWER_CURSOR.get()
}

pub(crate) unsafe fn update_viewer_cursor(this: Ptr) {
    unsafe {
        let free = lich_viewer_free_cursor();
        if VIEWER_CURSOR.replace(free) != free {
            input_set_grab_mouse(this, *this.add(INPUT_GRAB_REQUESTED).cast::<bool>());
        }
    }
}

mod replay;
pub(crate) use replay::{viewer_devices, viewer_pointer_event};

// Input::SetGrabMouse
pub(crate) unsafe extern "C" fn input_set_grab_mouse(this: Ptr, mut grab: bool) {
    unsafe {
        *this.add(INPUT_GRAB_REQUESTED).cast::<bool>() = grab;
        grab = grab && !viewer_cursor() && *this.add(INPUT_IN_FOCUS).cast::<bool>();
        if (*this.add(INPUT_GRAB_MOUSE).cast::<bool>() as i32) == (grab as i32) {
            // Loading/cutscenes may hide the software cursor while the pointer is
            // already free. A pause menu still needs to restore its visibility.
            if !grab && (*this.add(INPUT_CURSOR).cast::<Ptr>() != NULL) {
                ffi::game_cursor_set_visible(*this.add(INPUT_CURSOR).cast::<Ptr>(), true);
            }
            return;
        }
        if grab {
            *this.add(INPUT_GRAB_MOUSE).cast::<bool>() = true;
            ffi::graphics_set_window_grab(ffi::graphics_instance(), true);
            if *this.add(INPUT_CURSOR).cast::<Ptr>() != NULL {
                ffi::game_cursor_set_visible(*this.add(INPUT_CURSOR).cast::<Ptr>(), false);
            }
            if *this.add(INPUT_USE_RAW_INPUT).cast::<bool>() {
                // If we further wish to do this "correctly" we can use this hint: https://wiki.libsdl.org/SDL_HINT_MOUSE_RELATIVE_MODE_WARP
                ffi::sdl_set_relative_mouse_mode(SDL_TRUE);
            } else {
                ffi::sdl_set_relative_mouse_mode(SDL_FALSE);
            }
        } else {
            *this.add(INPUT_GRAB_MOUSE).cast::<bool>() = false;
            ffi::graphics_set_window_grab(ffi::graphics_instance(), false);
            if *this.add(INPUT_CURSOR).cast::<Ptr>() != NULL {
                ffi::game_cursor_set_visible(*this.add(INPUT_CURSOR).cast::<Ptr>(), true);
            }
            ffi::sdl_set_relative_mouse_mode(SDL_FALSE);
        }
    }
}

// Input::RecordMenuPointerOrKey

// Both regular input and events consumed by the UI pass through here.
// Releases and OS key repeat belong to the original gesture.
pub(crate) unsafe extern "C" fn input_record_menu_pointer_or_key(this: Ptr, event: Ptr) {
    unsafe {
        {
            match *event.add(SDL_EVENT_TYPE).cast::<u32>() {
                key if key == (SDL_MOUSEMOTION) => {
                    if ((*event
                        .add(SDL_EVENT_MOTION)
                        .add(SDL_MOUSE_MOTION_EVENT_X)
                        .cast::<i32>()
                        == *this.add(INPUT_MOUSE).add(MOUSE_POS).cast::<i32>())
                        && (*event
                            .add(SDL_EVENT_MOTION)
                            .add(SDL_MOUSE_MOTION_EVENT_Y)
                            .cast::<i32>()
                            == *this
                                .add(INPUT_MOUSE)
                                .add(MOUSE_POS)
                                .wrapping_add(4)
                                .cast::<i32>()))
                        && (!(*this.add(INPUT_GRAB_MOUSE).cast::<bool>())
                            || (!(*event
                                .add(SDL_EVENT_MOTION)
                                .add(SDL_MOUSE_MOTION_EVENT_XREL)
                                .cast::<i32>()
                                != 0i32)
                                && !(*event
                                    .add(SDL_EVENT_MOTION)
                                    .add(SDL_MOUSE_MOTION_EVENT_YREL)
                                    .cast::<i32>()
                                    != 0i32)))
                    {
                        return;
                    }
                }
                key if key == (SDL_MOUSEWHEEL) => {
                    if !(*event
                        .add(SDL_EVENT_WHEEL)
                        .add(SDL_MOUSE_WHEEL_EVENT_X)
                        .cast::<i32>()
                        != 0i32)
                        && !(*event
                            .add(SDL_EVENT_WHEEL)
                            .add(SDL_MOUSE_WHEEL_EVENT_Y)
                            .cast::<i32>()
                            != 0i32)
                    {
                        return;
                    }
                }
                key if key == (SDL_MOUSEBUTTONDOWN) => {}
                key if key == (SDL_KEYDOWN) => {
                    if *event
                        .add(SDL_EVENT_KEY)
                        .add(SDL_KEYBOARD_EVENT_REPEAT)
                        .cast::<u8>()
                        != 0u8
                    {
                        return;
                    }
                    *this
                        .add(INPUT_MOUSE_KEYBOARD_MENU_ACTIVITY)
                        .add(MENU_ACTIVITY_SOURCE)
                        .cast::<i32>() = KEYBOARD;
                    *this
                        .add(INPUT_MOUSE_KEYBOARD_MENU_ACTIVITY)
                        .add(MENU_ACTIVITY_SERIAL)
                        .cast::<u64>() = {
                        let place = this.add(INPUT_MENU_INPUT_SEQUENCE);
                        *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(1u64);
                        *place.cast::<u64>()
                    };
                    *(this.add(INPUT_MENU_KEY_PRESSES).wrapping_add(
                        ((*event
                            .add(SDL_EVENT_KEY)
                            .add(SDL_KEYBOARD_EVENT_KEYSYM)
                            .add(SDL_KEYSYM_SCANCODE)
                            .cast::<u32>() as u64) as usize)
                            .wrapping_mul(8),
                    ))
                    .cast::<u64>() = *this.add(INPUT_MENU_INPUT_SEQUENCE).cast::<u64>();
                    return;
                }
                _ => {
                    return;
                }
            }
        }
        *this
            .add(INPUT_MOUSE_KEYBOARD_MENU_ACTIVITY)
            .add(MENU_ACTIVITY_SOURCE)
            .cast::<i32>() = MOUSE;
        *this
            .add(INPUT_MOUSE_KEYBOARD_MENU_ACTIVITY)
            .add(MENU_ACTIVITY_SERIAL)
            .cast::<u64>() = {
            let place = this.add(INPUT_MENU_INPUT_SEQUENCE);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(1u64);
            *place.cast::<u64>()
        };
        *this.add(INPUT_LAST_MENU_POINTER_ACTIVITY).cast::<u64>() =
            *this.add(INPUT_MENU_INPUT_SEQUENCE).cast::<u64>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct MenuActivity {
    source: i32,
    serial: u64,
}

// Input::MenuActivityForPlayer
pub(crate) unsafe extern "C" fn input_menu_activity_for_player(
    this: Ptr,
    input_id: i32,
) -> MenuActivity {
    unsafe {
        let keyboard_player = this.add(INPUT_KEYBOARD_LOCAL_PLAYER).cast::<i32>().read() as u32;
        let keyboard = input_id == ffi::input_get_local_player_input_id(this, keyboard_player)
            || (this.add(INPUT_KEYBOARD_MENU_SHARED).cast::<bool>().read() && input_id == 0);
        let current = if keyboard {
            this.add(INPUT_MOUSE_KEYBOARD_MENU_ACTIVITY)
                .cast::<MenuActivity>()
                .read()
        } else {
            MenuActivity {
                source: CONTROLLER,
                serial: 0,
            }
        };
        let serial = ffi::input_last_menu_controller_press(this, input_id);
        if serial > current.serial {
            MenuActivity {
                source: CONTROLLER,
                serial,
            }
        } else {
            current
        }
    }
}

// Input::LastMenuControllerPress
pub(crate) unsafe extern "C" fn input_last_menu_controller_press(this: Ptr, input_id: i32) -> u64 {
    unsafe {
        let mut serial: u64 = 0i32 as u64;
        {
            let range1: Ptr = this.add(INPUT_OPEN_JOYSTICKS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let entry: Ptr = ffi::rb_tree_const_iterator_star(begin1);
                    {
                        let device: Ptr = ffi::reference_counter_get_const(entry.add(PAIR_SECOND));
                        if *device.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>() == input_id {
                            {
                                let tmp = std::pin::pin!(Storage::<8>::new(None));
                                serial = *(ffi::std_max(
                                    (&raw mut serial).cast::<u8>(),
                                    tmp.put(ffi::joystick_last_menu_press(
                                        device.add(JOYSTICK_STRUCT_JOYSTICK),
                                    )),
                                ))
                                .cast::<u64>();
                            }
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next(begin1);
            }
        }
        serial
    }
}

// Input::GetMenuInputSource
pub(crate) unsafe extern "C" fn input_get_menu_input_source(this: Ptr, input_id: i32) -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            *((tmp.put(ffi::input_menu_activity_for_player(this, input_id)))
                .add(MENU_ACTIVITY_SOURCE))
            .cast::<i32>()
        }
    }
}

// Input::GetMenuInputSerial
pub(crate) unsafe extern "C" fn input_get_menu_input_serial(this: Ptr, input_id: i32) -> u64 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            *((tmp.put(ffi::input_menu_activity_for_player(this, input_id)))
                .add(MENU_ACTIVITY_SERIAL))
            .cast::<u64>()
        }
    }
}

// Input::HandleEvent
pub(crate) unsafe extern "C" fn input_handle_event(this: Ptr, event: Ptr) {
    unsafe {
        let _p407 = crate::graphics::frame_timers::zone(c"Input::HandleEvent");
        ffi::input_record_menu_pointer_or_key(this, event);
        ffi::input_record_keyboard_join_event(this, event);
        // Redirect input events to the controller
        'choice_1: {
            match *event.add(SDL_EVENT_TYPE).cast::<u32>() {
                key if key == (SDL_WINDOWEVENT) => {
                    match *event
                        .add(SDL_EVENT_WINDOW)
                        .add(SDL_WINDOW_EVENT_EVENT)
                        .cast::<u8>() as i32
                    {
                        key if key == (SDL_WINDOWEVENT_FOCUS_LOST as i32) => {
                            *this.add(INPUT_IN_FOCUS).cast::<bool>() = false;
                            ffi::input_set_grab_mouse(
                                this,
                                *this.add(INPUT_GRAB_REQUESTED).cast::<bool>(),
                            );
                        }
                        key if key == (SDL_WINDOWEVENT_FOCUS_GAINED as i32) => {
                            *this.add(INPUT_IN_FOCUS).cast::<bool>() = true;
                            ffi::input_set_grab_mouse(
                                this,
                                *this.add(INPUT_GRAB_REQUESTED).cast::<bool>(),
                            );
                        }
                        _ => {}
                    }
                }
                key if key == (SDL_MOUSEMOTION) => {
                    if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                        *this.add(INPUT_LAST_MOUSE_EVENT_TIME).cast::<f32>() = *event
                            .add(SDL_EVENT_COMMON)
                            .add(SDL_COMMON_EVENT_TIMESTAMP)
                            .cast::<u32>()
                            as f32;
                    }
                    if *this.add(INPUT_USE_RAW_INPUT).cast::<bool>() {
                        {
                            let place = this.add(INPUT_MOUSE).add(MOUSE_DELTA);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(
                                *event
                                    .add(SDL_EVENT_MOTION)
                                    .add(SDL_MOUSE_MOTION_EVENT_XREL)
                                    .cast::<i32>(),
                            );
                        };
                        {
                            let place = this.add(INPUT_MOUSE).add(MOUSE_DELTA).wrapping_add(4);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(
                                *event
                                    .add(SDL_EVENT_MOTION)
                                    .add(SDL_MOUSE_MOTION_EVENT_YREL)
                                    .cast::<i32>(),
                            );
                        };
                        *this.add(INPUT_MOUSE).add(MOUSE_POS).cast::<i32>() = *event
                            .add(SDL_EVENT_MOTION)
                            .add(SDL_MOUSE_MOTION_EVENT_X)
                            .cast::<i32>();
                        *this
                            .add(INPUT_MOUSE)
                            .add(MOUSE_POS)
                            .wrapping_add(4)
                            .cast::<i32>() = *event
                            .add(SDL_EVENT_MOTION)
                            .add(SDL_MOUSE_MOTION_EVENT_Y)
                            .cast::<i32>();
                    } else {
                        let mut width: i32 = 0i32;
                        let mut height: i32 = 0i32;
                        ffi::sdl_get_window_size(
                            *ffi::graphics_instance()
                                .add(GRAPHICS_SDL_WINDOW)
                                .cast::<Ptr>(),
                            (&raw mut width).cast::<u8>(),
                            (&raw mut height).cast::<u8>(),
                        );
                        if (!(*this.add(INPUT_GRAB_MOUSE).cast::<bool>())
                            || (*event
                                .add(SDL_EVENT_MOTION)
                                .add(SDL_MOUSE_MOTION_EVENT_X)
                                .cast::<i32>()
                                != width.wrapping_div(2i32)))
                            || (*event
                                .add(SDL_EVENT_MOTION)
                                .add(SDL_MOUSE_MOTION_EVENT_Y)
                                .cast::<i32>()
                                != height.wrapping_div(2i32))
                        {
                            {
                                let place = this.add(INPUT_MOUSE).add(MOUSE_DELTA);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(
                                    *event
                                        .add(SDL_EVENT_MOTION)
                                        .add(SDL_MOUSE_MOTION_EVENT_XREL)
                                        .cast::<i32>(),
                                );
                            };
                            {
                                let place = this.add(INPUT_MOUSE).add(MOUSE_DELTA).wrapping_add(4);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(
                                    *event
                                        .add(SDL_EVENT_MOTION)
                                        .add(SDL_MOUSE_MOTION_EVENT_YREL)
                                        .cast::<i32>(),
                                );
                            };
                            *this.add(INPUT_MOUSE).add(MOUSE_POS).cast::<i32>() = *event
                                .add(SDL_EVENT_MOTION)
                                .add(SDL_MOUSE_MOTION_EVENT_X)
                                .cast::<i32>();
                            *this
                                .add(INPUT_MOUSE)
                                .add(MOUSE_POS)
                                .wrapping_add(4)
                                .cast::<i32>() = *event
                                .add(SDL_EVENT_MOTION)
                                .add(SDL_MOUSE_MOTION_EVENT_Y)
                                .cast::<i32>();
                        }
                        if ((((((*this.add(INPUT_GRAB_MOUSE).cast::<bool>()
                            && *this.add(INPUT_IN_FOCUS).cast::<bool>())
                            && (ffi::sdl_get_mouse_focus()
                                == *ffi::graphics_instance()
                                    .add(GRAPHICS_SDL_WINDOW)
                                    .cast::<Ptr>()))
                            && (*event
                                .add(SDL_EVENT_MOTION)
                                .add(SDL_MOUSE_MOTION_EVENT_X)
                                .cast::<i32>()
                                >= 0i32))
                            && (*event
                                .add(SDL_EVENT_MOTION)
                                .add(SDL_MOUSE_MOTION_EVENT_X)
                                .cast::<i32>()
                                < width))
                            && (*event
                                .add(SDL_EVENT_MOTION)
                                .add(SDL_MOUSE_MOTION_EVENT_Y)
                                .cast::<i32>()
                                >= 0i32))
                            && (*event
                                .add(SDL_EVENT_MOTION)
                                .add(SDL_MOUSE_MOTION_EVENT_Y)
                                .cast::<i32>()
                                < height))
                            && ((((*event
                                .add(SDL_EVENT_MOTION)
                                .add(SDL_MOUSE_MOTION_EVENT_X)
                                .cast::<i32>()
                                < 100i32)
                                || (*event
                                    .add(SDL_EVENT_MOTION)
                                    .add(SDL_MOUSE_MOTION_EVENT_Y)
                                    .cast::<i32>()
                                    < 100i32))
                                || (*event
                                    .add(SDL_EVENT_MOTION)
                                    .add(SDL_MOUSE_MOTION_EVENT_X)
                                    .cast::<i32>()
                                    > width.wrapping_sub(100i32)))
                                || (*event
                                    .add(SDL_EVENT_MOTION)
                                    .add(SDL_MOUSE_MOTION_EVENT_Y)
                                    .cast::<i32>()
                                    > height.wrapping_sub(100i32)))
                        {
                            let _p446 = crate::graphics::frame_timers::zone(c"WarpMouse");
                            ffi::sdl_warp_mouse_in_window(
                                *ffi::graphics_instance()
                                    .add(GRAPHICS_SDL_WINDOW)
                                    .cast::<Ptr>(),
                                width.wrapping_div(2i32),
                                height.wrapping_div(2i32),
                            );
                        }
                    }
                }
                key if key == (SDL_MOUSEBUTTONDOWN) => {
                    if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                        *this.add(INPUT_LAST_MOUSE_EVENT_TIME).cast::<f32>() = *event
                            .add(SDL_EVENT_COMMON)
                            .add(SDL_COMMON_EVENT_TIMESTAMP)
                            .cast::<u32>()
                            as f32;
                    }
                    if !(*this.add(INPUT_IGNORE_MOUSE_FRAME).cast::<bool>()) {
                        ffi::input_handle_mouse_button_down(
                            this,
                            *event
                                .add(SDL_EVENT_BUTTON)
                                .add(SDL_MOUSE_BUTTON_EVENT_BUTTON)
                                .cast::<u8>() as i32,
                            *event
                                .add(SDL_EVENT_BUTTON)
                                .add(SDL_MOUSE_BUTTON_EVENT_CLICKS)
                                .cast::<u8>() as i32,
                        );
                    }
                }
                key if key == (SDL_MOUSEWHEEL) => {
                    if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                        *this.add(INPUT_LAST_MOUSE_EVENT_TIME).cast::<f32>() = *event
                            .add(SDL_EVENT_COMMON)
                            .add(SDL_COMMON_EVENT_TIMESTAMP)
                            .cast::<u32>()
                            as f32;
                    }
                    if !(*this.add(INPUT_IGNORE_MOUSE_FRAME).cast::<bool>()) {
                        ffi::mouse_mouse_wheel_event(
                            this.add(INPUT_MOUSE),
                            *event
                                .add(SDL_EVENT_WHEEL)
                                .add(SDL_MOUSE_WHEEL_EVENT_X)
                                .cast::<i32>(),
                            *event
                                .add(SDL_EVENT_WHEEL)
                                .add(SDL_MOUSE_WHEEL_EVENT_Y)
                                .cast::<i32>(),
                        );
                    }
                }
                key if key == (SDL_MOUSEBUTTONUP) => {
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_MOUSE_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        if !(*this.add(INPUT_IGNORE_MOUSE_FRAME).cast::<bool>()) {
                            ffi::input_handle_mouse_button_up(
                                this,
                                *event
                                    .add(SDL_EVENT_BUTTON)
                                    .add(SDL_MOUSE_BUTTON_EVENT_BUTTON)
                                    .cast::<u8>() as i32,
                            );
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_KEYBOARD_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut keysym: Ptr =
                            event.add(SDL_EVENT_KEY).add(SDL_KEYBOARD_EVENT_KEYSYM);
                        let mut scancode: Ptr = keysym.add(SDL_KEYSYM_SCANCODE);
                        let mut sdl_key: Ptr = keysym.add(SDL_KEYSYM_SYM);
                        if {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (*scancode.cast::<u32>() as i32)
                                == (ffi::string_to_sdl_scancode(ffi::map_at_3(
                                    ffi::map_at_2(
                                        this.add(INPUT_BINDINGS),
                                        tmp.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"key"));
                                        }),
                                    ),
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"rclick"));
                                    }),
                                )) as i32)
                        } {
                            ffi::input_handle_mouse_button_down(this, 3i32, 1i32);
                            break 'choice_1;
                        }
                        if (*event
                            .add(SDL_EVENT_KEY)
                            .add(SDL_KEYBOARD_EVENT_REPEAT)
                            .cast::<u8>() as i32)
                            == (false as i32)
                        {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::keyboard_handle_key_down_first(
                                    this.add(INPUT_KEYBOARD),
                                    (tmp_3.create(|dst| {
                                        copy_bytes(keysym, dst, 16);
                                    }))
                                    .cast::<crate::user_input::keycommands::Keysym>()
                                    .read_unaligned(),
                                );
                            }
                        }
                        {
                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::keyboard_handle_key_down(
                                this.add(INPUT_KEYBOARD),
                                (tmp_4.create(|dst| {
                                    copy_bytes(keysym, dst, 16);
                                }))
                                .cast::<crate::user_input::keycommands::Keysym>()
                                .read_unaligned(),
                                ffi::friendly_progression_shop_open() || crate::gui::progression_ui::manual::keyboard(),
                            );
                        }
                        {
                            let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::key_command_handle_key_down_event(
                                this.add(INPUT_KEYBOARD),
                                tmp_5.create(|dst| {
                                    copy_bytes(keysym, dst, 16);
                                }),
                            );
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_KEYBOARD_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut keysym_2: Ptr =
                            event.add(SDL_EVENT_KEY).add(SDL_KEYBOARD_EVENT_KEYSYM);
                        let mut scancode_2: Ptr = keysym_2.add(SDL_KEYSYM_SCANCODE);
                        let mut sdl_key_2: Ptr = keysym_2.add(SDL_KEYSYM_SYM);
                        if {
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (*scancode_2.cast::<u32>() as i32)
                                == (ffi::string_to_sdl_scancode(ffi::map_at_3(
                                    ffi::map_at_2(
                                        this.add(INPUT_BINDINGS),
                                        tmp_6.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"key"));
                                        }),
                                    ),
                                    tmp_7.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"rclick"));
                                    }),
                                )) as i32)
                        } {
                            ffi::input_handle_mouse_button_up(this, 3i32);
                            break 'choice_1;
                        }
                        {
                            let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::keyboard_handle_key_up(
                                this.add(INPUT_KEYBOARD),
                                (tmp_8.create(|dst| {
                                    copy_bytes(keysym_2, dst, 16);
                                }))
                                .cast::<crate::user_input::keycommands::Keysym>()
                                .read_unaligned(),
                            );
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut sdl_joy: Ptr = event.add(SDL_EVENT_JAXIS);
                        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                        let iter = iter_storage.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                sdl_joy.add(SDL_JOY_AXIS_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter,
                                tmp_9.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            let mut gamepad_bind: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            // TODO: Replace for-loop with constant-time lookup?
                            {
                                let mut i: u64 = 0i32 as u64;
                                'cycle_3: while i < view::elements::<12>(gamepad_bind).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind).get(i))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_AXIS as i32))
                                            && (*(((view::elements::<12>(gamepad_bind).get(i))
                                                .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(AXIS))
                                            .cast::<i32>()
                                                == (*sdl_joy
                                                    .add(SDL_JOY_AXIS_EVENT_AXIS)
                                                    .cast::<u8>()
                                                    as i32))
                                        {
                                            let mut input: u32 = i as u32;
                                            let mut opposite_input: u32 = NONE;
                                            {
                                                match input as i32 {
                                                    key if key == (L_STICK_X as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            L_STICK_XP
                                                        } else {
                                                            L_STICK_XN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            L_STICK_XP
                                                        } else {
                                                            L_STICK_XN
                                                        };
                                                    }
                                                    key if key == (L_STICK_Y as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            L_STICK_YP
                                                        } else {
                                                            L_STICK_YN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            L_STICK_YP
                                                        } else {
                                                            L_STICK_YN
                                                        };
                                                    }
                                                    key if key == (R_STICK_X as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            R_STICK_XP
                                                        } else {
                                                            R_STICK_XN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            R_STICK_XP
                                                        } else {
                                                            R_STICK_XN
                                                        };
                                                    }
                                                    key if key == (R_STICK_Y as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            R_STICK_YP
                                                        } else {
                                                            R_STICK_YN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            R_STICK_YP
                                                        } else {
                                                            R_STICK_YN
                                                        };
                                                    }
                                                    key if key == (L_TRIGGER as i32)
                                                        || key == (R_TRIGGER as i32) =>
                                                    {
                                                        *sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>() = ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            .wrapping_add(32767i32))
                                                        .wrapping_div(2i32)
                                                            as i16;
                                                    }
                                                    _ => {}
                                                }
                                            }
                                            {
                                                let place = this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                *place.cast::<u32>() = (*place.cast::<u32>())
                                                    .wrapping_add(
                                                        ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(
                                                                ffi::rb_tree_iterator_get(iter)
                                                                    .add(PAIR_SECOND),
                                                            ))
                                                            .add(JOYSTICK_STRUCT_JOYSTICK),
                                                            input,
                                                            *sdl_joy
                                                                .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                                .cast::<i16>()
                                                                as f32,
                                                            *this
                                                                .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                .cast::<u32>(),
                                                            this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                        )
                                                            as u32,
                                                    );
                                            };
                                            if (opposite_input as i32) != (NONE as i32) {
                                                {
                                                    let place =
                                                        this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                    *place.cast::<u32>() = (*place.cast::<u32>())
                                                        .wrapping_add(
                                                            ffi::joystick_handle_input_change(
                                                                (ffi::reference_counter_get(
                                                                    ffi::rb_tree_iterator_get(iter)
                                                                        .add(PAIR_SECOND),
                                                                ))
                                                                .add(JOYSTICK_STRUCT_JOYSTICK),
                                                                opposite_input,
                                                                0.0f32,
                                                                *this
                                                                    .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                    .cast::<u32>(),
                                                                this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                            )
                                                                as u32,
                                                        );
                                                };
                                            }
                                            break 'cycle_3;
                                        }
                                    }
                                    i = i.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut button: Ptr = event.add(SDL_EVENT_JBUTTON);
                        let iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let iter_2 = iter_2_storage.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                button.add(SDL_JOY_BUTTON_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter_2,
                                tmp_10.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            if *this.add(INPUT_IN_FOCUS).cast::<bool>()
                                && (*event.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_JOYBUTTONDOWN)
                            {
                                {
                                    let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_11.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            this.add(INPUT_CONTROLLER_JOIN_PRESSES),
                                            button.add(SDL_JOY_BUTTON_EVENT_WHICH),
                                        );
                                    });
                                }
                                *this
                                    .add(INPUT_LAST_CONTROLLER_BUTTON_INSTANCE)
                                    .cast::<i32>() =
                                    *button.add(SDL_JOY_BUTTON_EVENT_WHICH).cast::<i32>();
                                *this.add(INPUT_LAST_CONTROLLER_BUTTON_TIME).cast::<f32>() = *event
                                    .add(SDL_EVENT_COMMON)
                                    .add(SDL_COMMON_EVENT_TIMESTAMP)
                                    .cast::<u32>()
                                    as f32;
                            }
                            // TODO: Replace for-loop with constant-time lookup?
                            let mut gamepad_bind_2: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter_2).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            {
                                let mut i_2: u64 = 0i32 as u64;
                                'cycle_5: while i_2 < view::elements::<12>(gamepad_bind_2).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind_2).get(i_2))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_BUTTON as i32))
                                            && (*(((view::elements::<12>(gamepad_bind_2)
                                                .get(i_2))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(BUTTON))
                                            .cast::<i32>()
                                                == (*button
                                                    .add(SDL_JOY_BUTTON_EVENT_BUTTON)
                                                    .cast::<u8>()
                                                    as i32))
                                        {
                                            {
                                                let place = this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                *place.cast::<u32>() = (*place.cast::<u32>())
                                                    .wrapping_add(
                                                        ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(
                                                                ffi::rb_tree_iterator_get(iter_2)
                                                                    .add(PAIR_SECOND),
                                                            ))
                                                            .add(JOYSTICK_STRUCT_JOYSTICK),
                                                            i_2 as u32,
                                                            ((*button
                                                                .add(SDL_JOY_BUTTON_EVENT_STATE)
                                                                .cast::<u8>()
                                                                as i32)
                                                                == 1i32)
                                                                as i32
                                                                as f32,
                                                            *this
                                                                .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                .cast::<u32>(),
                                                            this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                        )
                                                            as u32,
                                                    );
                                            };
                                            break 'cycle_5;
                                        }
                                    }
                                    i_2 = i_2.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut hat: Ptr = event.add(SDL_EVENT_JHAT);
                        let iter_3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let iter_3 = iter_3_storage.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                hat.add(SDL_JOY_HAT_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter_3,
                                tmp_12.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            if *this.add(INPUT_IN_FOCUS).cast::<bool>()
                                && ((*hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32) != 0i32)
                            {
                                {
                                    let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_13.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            this.add(INPUT_CONTROLLER_JOIN_PRESSES),
                                            hat.add(SDL_JOY_HAT_EVENT_WHICH),
                                        );
                                    });
                                }
                            }
                            // TODO: Replace for-loop with constant-time lookup?
                            let mut gamepad_bind_3: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            {
                                let mut i_3: u64 = 0i32 as u64;
                                while i_3 < view::elements::<12>(gamepad_bind_3).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind_3).get(i_3))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_HAT as i32))
                                            && (*((((view::elements::<12>(gamepad_bind_3)
                                                .get(i_3))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(HAT))
                                            .add(HAT_2))
                                            .cast::<i32>()
                                                == (*hat.add(SDL_JOY_HAT_EVENT_HAT).cast::<u8>()
                                                    as i32))
                                        {
                                            {
                                                match *hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32{key if key == (8i32 | 1i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 8i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 1i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (2i32 | 1i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 2i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 1i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (8i32 | 4i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 8i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 4i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (2i32 | 4i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 2i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 4i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },_=>{
                                                if *((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == (*hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            }}
                                            }
                                        }
                                    }
                                    i_3 = i_3.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        crate::logging::Line::new(INFO, b"__", b"input.cpp", 643)
                            .bytes(b"Added device:")
                            .number(
                                (event.add(SDL_EVENT_JDEVICE).add(SDL_JOY_DEVICE_EVENT_WHICH))
                                    .cast::<i32>()
                                    .read(),
                            )
                            .newline();
                    }
                    ffi::input_open_joystick(
                        this,
                        *event
                            .add(SDL_EVENT_JDEVICE)
                            .add(SDL_JOY_DEVICE_EVENT_WHICH)
                            .cast::<i32>(),
                    );
                    ffi::anonymous_namespace_print_controllers(this.add(INPUT_OPEN_JOYSTICKS));
                    ffi::input_set_up_for_x_players_2(
                        this,
                        *this.add(INPUT_NUM_PLAYERS).cast::<u32>(),
                        *this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>(),
                    );
                    ffi::input_process_bindings(this);
                }
                key if key == (SDL_KEYDOWN) => {
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_KEYBOARD_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let keysym: Ptr = event.add(SDL_EVENT_KEY).add(SDL_KEYBOARD_EVENT_KEYSYM);
                        let scancode: Ptr = keysym.add(SDL_KEYSYM_SCANCODE);
                        let _sdl_key: Ptr = keysym.add(SDL_KEYSYM_SYM);
                        if {
                            let tmp_15 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_16 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (*scancode.cast::<u32>() as i32)
                                == (ffi::string_to_sdl_scancode(ffi::map_at_3(
                                    ffi::map_at_2(
                                        this.add(INPUT_BINDINGS),
                                        tmp_15.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"key"));
                                        }),
                                    ),
                                    tmp_16.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"rclick"));
                                    }),
                                )) as i32)
                        } {
                            ffi::input_handle_mouse_button_down(this, 3i32, 1i32);
                            break 'choice_1;
                        }
                        if (*event
                            .add(SDL_EVENT_KEY)
                            .add(SDL_KEYBOARD_EVENT_REPEAT)
                            .cast::<u8>() as i32)
                            == (false as i32)
                        {
                            {
                                let tmp_17 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::keyboard_handle_key_down_first(
                                    this.add(INPUT_KEYBOARD),
                                    (tmp_17.create(|dst| {
                                        copy_bytes(keysym, dst, 16);
                                    }))
                                    .cast::<crate::user_input::keycommands::Keysym>()
                                    .read_unaligned(),
                                );
                            }
                        }
                        {
                            let tmp_18 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::keyboard_handle_key_down(
                                this.add(INPUT_KEYBOARD),
                                (tmp_18.create(|dst| {
                                    copy_bytes(keysym, dst, 16);
                                }))
                                .cast::<crate::user_input::keycommands::Keysym>()
                                .read_unaligned(),
                                ffi::friendly_progression_shop_open() || crate::gui::progression_ui::manual::keyboard(),
                            );
                        }
                        {
                            let tmp_19 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::key_command_handle_key_down_event(
                                this.add(INPUT_KEYBOARD),
                                tmp_19.create(|dst| {
                                    copy_bytes(keysym, dst, 16);
                                }),
                            );
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_KEYBOARD_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut keysym_2: Ptr =
                            event.add(SDL_EVENT_KEY).add(SDL_KEYBOARD_EVENT_KEYSYM);
                        let mut scancode_2: Ptr = keysym_2.add(SDL_KEYSYM_SCANCODE);
                        let mut sdl_key_2: Ptr = keysym_2.add(SDL_KEYSYM_SYM);
                        if {
                            let tmp_20 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_21 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (*scancode_2.cast::<u32>() as i32)
                                == (ffi::string_to_sdl_scancode(ffi::map_at_3(
                                    ffi::map_at_2(
                                        this.add(INPUT_BINDINGS),
                                        tmp_20.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"key"));
                                        }),
                                    ),
                                    tmp_21.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"rclick"));
                                    }),
                                )) as i32)
                        } {
                            ffi::input_handle_mouse_button_up(this, 3i32);
                            break 'choice_1;
                        }
                        {
                            let tmp_22 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::keyboard_handle_key_up(
                                this.add(INPUT_KEYBOARD),
                                (tmp_22.create(|dst| {
                                    copy_bytes(keysym_2, dst, 16);
                                }))
                                .cast::<crate::user_input::keycommands::Keysym>()
                                .read_unaligned(),
                            );
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut sdl_joy: Ptr = event.add(SDL_EVENT_JAXIS);
                        let iter_storage_2 = std::pin::pin!(Storage::<8>::new(None));
                        let iter = iter_storage_2.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                sdl_joy.add(SDL_JOY_AXIS_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter,
                                tmp_23.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            let mut gamepad_bind: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            // TODO: Replace for-loop with constant-time lookup?
                            {
                                let mut i: u64 = 0i32 as u64;
                                'cycle_8: while i < view::elements::<12>(gamepad_bind).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind).get(i))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_AXIS as i32))
                                            && (*(((view::elements::<12>(gamepad_bind).get(i))
                                                .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(AXIS))
                                            .cast::<i32>()
                                                == (*sdl_joy
                                                    .add(SDL_JOY_AXIS_EVENT_AXIS)
                                                    .cast::<u8>()
                                                    as i32))
                                        {
                                            let mut input: u32 = i as u32;
                                            let mut opposite_input: u32 = NONE;
                                            {
                                                match input as i32 {
                                                    key if key == (L_STICK_X as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            L_STICK_XP
                                                        } else {
                                                            L_STICK_XN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            L_STICK_XP
                                                        } else {
                                                            L_STICK_XN
                                                        };
                                                    }
                                                    key if key == (L_STICK_Y as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            L_STICK_YP
                                                        } else {
                                                            L_STICK_YN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            L_STICK_YP
                                                        } else {
                                                            L_STICK_YN
                                                        };
                                                    }
                                                    key if key == (R_STICK_X as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            R_STICK_XP
                                                        } else {
                                                            R_STICK_XN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            R_STICK_XP
                                                        } else {
                                                            R_STICK_XN
                                                        };
                                                    }
                                                    key if key == (R_STICK_Y as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            R_STICK_YP
                                                        } else {
                                                            R_STICK_YN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            R_STICK_YP
                                                        } else {
                                                            R_STICK_YN
                                                        };
                                                    }
                                                    key if key == (L_TRIGGER as i32)
                                                        || key == (R_TRIGGER as i32) =>
                                                    {
                                                        *sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>() = ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            .wrapping_add(32767i32))
                                                        .wrapping_div(2i32)
                                                            as i16;
                                                    }
                                                    _ => {}
                                                }
                                            }
                                            {
                                                let place = this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                *place.cast::<u32>() = (*place.cast::<u32>())
                                                    .wrapping_add(
                                                        ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(
                                                                ffi::rb_tree_iterator_get(iter)
                                                                    .add(PAIR_SECOND),
                                                            ))
                                                            .add(JOYSTICK_STRUCT_JOYSTICK),
                                                            input,
                                                            *sdl_joy
                                                                .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                                .cast::<i16>()
                                                                as f32,
                                                            *this
                                                                .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                .cast::<u32>(),
                                                            this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                        )
                                                            as u32,
                                                    );
                                            };
                                            if (opposite_input as i32) != (NONE as i32) {
                                                {
                                                    let place =
                                                        this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                    *place.cast::<u32>() = (*place.cast::<u32>())
                                                        .wrapping_add(
                                                            ffi::joystick_handle_input_change(
                                                                (ffi::reference_counter_get(
                                                                    ffi::rb_tree_iterator_get(iter)
                                                                        .add(PAIR_SECOND),
                                                                ))
                                                                .add(JOYSTICK_STRUCT_JOYSTICK),
                                                                opposite_input,
                                                                0.0f32,
                                                                *this
                                                                    .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                    .cast::<u32>(),
                                                                this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                            )
                                                                as u32,
                                                        );
                                                };
                                            }
                                            break 'cycle_8;
                                        }
                                    }
                                    i = i.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut button: Ptr = event.add(SDL_EVENT_JBUTTON);
                        let iter_2_storage_2 = std::pin::pin!(Storage::<8>::new(None));
                        let iter_2 = iter_2_storage_2.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                button.add(SDL_JOY_BUTTON_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_24 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter_2,
                                tmp_24.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            if *this.add(INPUT_IN_FOCUS).cast::<bool>()
                                && (*event.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_JOYBUTTONDOWN)
                            {
                                {
                                    let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_25.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            this.add(INPUT_CONTROLLER_JOIN_PRESSES),
                                            button.add(SDL_JOY_BUTTON_EVENT_WHICH),
                                        );
                                    });
                                }
                                *this
                                    .add(INPUT_LAST_CONTROLLER_BUTTON_INSTANCE)
                                    .cast::<i32>() =
                                    *button.add(SDL_JOY_BUTTON_EVENT_WHICH).cast::<i32>();
                                *this.add(INPUT_LAST_CONTROLLER_BUTTON_TIME).cast::<f32>() = *event
                                    .add(SDL_EVENT_COMMON)
                                    .add(SDL_COMMON_EVENT_TIMESTAMP)
                                    .cast::<u32>()
                                    as f32;
                            }
                            // TODO: Replace for-loop with constant-time lookup?
                            let mut gamepad_bind_2: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter_2).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            {
                                let mut i_2: u64 = 0i32 as u64;
                                'cycle_10: while i_2 < view::elements::<12>(gamepad_bind_2).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind_2).get(i_2))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_BUTTON as i32))
                                            && (*(((view::elements::<12>(gamepad_bind_2)
                                                .get(i_2))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(BUTTON))
                                            .cast::<i32>()
                                                == (*button
                                                    .add(SDL_JOY_BUTTON_EVENT_BUTTON)
                                                    .cast::<u8>()
                                                    as i32))
                                        {
                                            {
                                                let place = this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                *place.cast::<u32>() = (*place.cast::<u32>())
                                                    .wrapping_add(
                                                        ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(
                                                                ffi::rb_tree_iterator_get(iter_2)
                                                                    .add(PAIR_SECOND),
                                                            ))
                                                            .add(JOYSTICK_STRUCT_JOYSTICK),
                                                            i_2 as u32,
                                                            ((*button
                                                                .add(SDL_JOY_BUTTON_EVENT_STATE)
                                                                .cast::<u8>()
                                                                as i32)
                                                                == 1i32)
                                                                as i32
                                                                as f32,
                                                            *this
                                                                .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                .cast::<u32>(),
                                                            this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                        )
                                                            as u32,
                                                    );
                                            };
                                            break 'cycle_10;
                                        }
                                    }
                                    i_2 = i_2.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut hat: Ptr = event.add(SDL_EVENT_JHAT);
                        let iter_3_storage_2 = std::pin::pin!(Storage::<8>::new(None));
                        let iter_3 = iter_3_storage_2.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                hat.add(SDL_JOY_HAT_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_26 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter_3,
                                tmp_26.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            if *this.add(INPUT_IN_FOCUS).cast::<bool>()
                                && ((*hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32) != 0i32)
                            {
                                {
                                    let tmp_27 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_27.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            this.add(INPUT_CONTROLLER_JOIN_PRESSES),
                                            hat.add(SDL_JOY_HAT_EVENT_WHICH),
                                        );
                                    });
                                }
                            }
                            // TODO: Replace for-loop with constant-time lookup?
                            let mut gamepad_bind_3: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            {
                                let mut i_3: u64 = 0i32 as u64;
                                while i_3 < view::elements::<12>(gamepad_bind_3).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind_3).get(i_3))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_HAT as i32))
                                            && (*((((view::elements::<12>(gamepad_bind_3)
                                                .get(i_3))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(HAT))
                                            .add(HAT_2))
                                            .cast::<i32>()
                                                == (*hat.add(SDL_JOY_HAT_EVENT_HAT).cast::<u8>()
                                                    as i32))
                                        {
                                            {
                                                match *hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32{key if key == (8i32 | 1i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 8i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 1i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (2i32 | 1i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 2i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 1i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (8i32 | 4i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 8i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 4i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (2i32 | 4i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 2i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 4i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },_=>{
                                                if *((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == (*hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            }}
                                            }
                                        }
                                    }
                                    i_3 = i_3.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        crate::logging::Line::new(INFO, b"__", b"input.cpp", 643)
                            .bytes(b"Added device:")
                            .number(
                                (event.add(SDL_EVENT_JDEVICE).add(SDL_JOY_DEVICE_EVENT_WHICH))
                                    .cast::<i32>()
                                    .read(),
                            )
                            .newline();
                    }
                    ffi::input_open_joystick(
                        this,
                        *event
                            .add(SDL_EVENT_JDEVICE)
                            .add(SDL_JOY_DEVICE_EVENT_WHICH)
                            .cast::<i32>(),
                    );
                    ffi::anonymous_namespace_print_controllers(this.add(INPUT_OPEN_JOYSTICKS));
                    ffi::input_set_up_for_x_players_2(
                        this,
                        *this.add(INPUT_NUM_PLAYERS).cast::<u32>(),
                        *this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>(),
                    );
                    ffi::input_process_bindings(this);
                }
                key if key == (SDL_KEYUP) => {
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_KEYBOARD_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let keysym_2: Ptr = event.add(SDL_EVENT_KEY).add(SDL_KEYBOARD_EVENT_KEYSYM);
                        let scancode_2: Ptr = keysym_2.add(SDL_KEYSYM_SCANCODE);
                        let _sdl_key_2: Ptr = keysym_2.add(SDL_KEYSYM_SYM);
                        if {
                            let tmp_29 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_30 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (*scancode_2.cast::<u32>() as i32)
                                == (ffi::string_to_sdl_scancode(ffi::map_at_3(
                                    ffi::map_at_2(
                                        this.add(INPUT_BINDINGS),
                                        tmp_29.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"key"));
                                        }),
                                    ),
                                    tmp_30.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"rclick"));
                                    }),
                                )) as i32)
                        } {
                            ffi::input_handle_mouse_button_up(this, 3i32);
                            break 'choice_1;
                        }
                        {
                            let tmp_31 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::keyboard_handle_key_up(
                                this.add(INPUT_KEYBOARD),
                                (tmp_31.create(|dst| {
                                    copy_bytes(keysym_2, dst, 16);
                                }))
                                .cast::<crate::user_input::keycommands::Keysym>()
                                .read_unaligned(),
                            );
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut sdl_joy: Ptr = event.add(SDL_EVENT_JAXIS);
                        let iter_storage_3 = std::pin::pin!(Storage::<8>::new(None));
                        let iter = iter_storage_3.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                sdl_joy.add(SDL_JOY_AXIS_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_32 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter,
                                tmp_32.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            let mut gamepad_bind: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            // TODO: Replace for-loop with constant-time lookup?
                            {
                                let mut i: u64 = 0i32 as u64;
                                'cycle_13: while i < view::elements::<12>(gamepad_bind).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind).get(i))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_AXIS as i32))
                                            && (*(((view::elements::<12>(gamepad_bind).get(i))
                                                .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(AXIS))
                                            .cast::<i32>()
                                                == (*sdl_joy
                                                    .add(SDL_JOY_AXIS_EVENT_AXIS)
                                                    .cast::<u8>()
                                                    as i32))
                                        {
                                            let mut input: u32 = i as u32;
                                            let mut opposite_input: u32 = NONE;
                                            {
                                                match input as i32 {
                                                    key if key == (L_STICK_X as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            L_STICK_XP
                                                        } else {
                                                            L_STICK_XN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            L_STICK_XP
                                                        } else {
                                                            L_STICK_XN
                                                        };
                                                    }
                                                    key if key == (L_STICK_Y as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            L_STICK_YP
                                                        } else {
                                                            L_STICK_YN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            L_STICK_YP
                                                        } else {
                                                            L_STICK_YN
                                                        };
                                                    }
                                                    key if key == (R_STICK_X as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            R_STICK_XP
                                                        } else {
                                                            R_STICK_XN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            R_STICK_XP
                                                        } else {
                                                            R_STICK_XN
                                                        };
                                                    }
                                                    key if key == (R_STICK_Y as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            R_STICK_YP
                                                        } else {
                                                            R_STICK_YN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            R_STICK_YP
                                                        } else {
                                                            R_STICK_YN
                                                        };
                                                    }
                                                    key if key == (L_TRIGGER as i32)
                                                        || key == (R_TRIGGER as i32) =>
                                                    {
                                                        *sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>() = ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            .wrapping_add(32767i32))
                                                        .wrapping_div(2i32)
                                                            as i16;
                                                    }
                                                    _ => {}
                                                }
                                            }
                                            {
                                                let place = this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                *place.cast::<u32>() = (*place.cast::<u32>())
                                                    .wrapping_add(
                                                        ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(
                                                                ffi::rb_tree_iterator_get(iter)
                                                                    .add(PAIR_SECOND),
                                                            ))
                                                            .add(JOYSTICK_STRUCT_JOYSTICK),
                                                            input,
                                                            *sdl_joy
                                                                .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                                .cast::<i16>()
                                                                as f32,
                                                            *this
                                                                .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                .cast::<u32>(),
                                                            this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                        )
                                                            as u32,
                                                    );
                                            };
                                            if (opposite_input as i32) != (NONE as i32) {
                                                {
                                                    let place =
                                                        this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                    *place.cast::<u32>() = (*place.cast::<u32>())
                                                        .wrapping_add(
                                                            ffi::joystick_handle_input_change(
                                                                (ffi::reference_counter_get(
                                                                    ffi::rb_tree_iterator_get(iter)
                                                                        .add(PAIR_SECOND),
                                                                ))
                                                                .add(JOYSTICK_STRUCT_JOYSTICK),
                                                                opposite_input,
                                                                0.0f32,
                                                                *this
                                                                    .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                    .cast::<u32>(),
                                                                this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                            )
                                                                as u32,
                                                        );
                                                };
                                            }
                                            break 'cycle_13;
                                        }
                                    }
                                    i = i.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut button: Ptr = event.add(SDL_EVENT_JBUTTON);
                        let iter_2_storage_3 = std::pin::pin!(Storage::<8>::new(None));
                        let iter_2 = iter_2_storage_3.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                button.add(SDL_JOY_BUTTON_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_33 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter_2,
                                tmp_33.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            if *this.add(INPUT_IN_FOCUS).cast::<bool>()
                                && (*event.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_JOYBUTTONDOWN)
                            {
                                {
                                    let tmp_34 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_34.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            this.add(INPUT_CONTROLLER_JOIN_PRESSES),
                                            button.add(SDL_JOY_BUTTON_EVENT_WHICH),
                                        );
                                    });
                                }
                                *this
                                    .add(INPUT_LAST_CONTROLLER_BUTTON_INSTANCE)
                                    .cast::<i32>() =
                                    *button.add(SDL_JOY_BUTTON_EVENT_WHICH).cast::<i32>();
                                *this.add(INPUT_LAST_CONTROLLER_BUTTON_TIME).cast::<f32>() = *event
                                    .add(SDL_EVENT_COMMON)
                                    .add(SDL_COMMON_EVENT_TIMESTAMP)
                                    .cast::<u32>()
                                    as f32;
                            }
                            // TODO: Replace for-loop with constant-time lookup?
                            let mut gamepad_bind_2: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter_2).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            {
                                let mut i_2: u64 = 0i32 as u64;
                                'cycle_15: while i_2 < view::elements::<12>(gamepad_bind_2).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind_2).get(i_2))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_BUTTON as i32))
                                            && (*(((view::elements::<12>(gamepad_bind_2)
                                                .get(i_2))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(BUTTON))
                                            .cast::<i32>()
                                                == (*button
                                                    .add(SDL_JOY_BUTTON_EVENT_BUTTON)
                                                    .cast::<u8>()
                                                    as i32))
                                        {
                                            {
                                                let place = this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                *place.cast::<u32>() = (*place.cast::<u32>())
                                                    .wrapping_add(
                                                        ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(
                                                                ffi::rb_tree_iterator_get(iter_2)
                                                                    .add(PAIR_SECOND),
                                                            ))
                                                            .add(JOYSTICK_STRUCT_JOYSTICK),
                                                            i_2 as u32,
                                                            ((*button
                                                                .add(SDL_JOY_BUTTON_EVENT_STATE)
                                                                .cast::<u8>()
                                                                as i32)
                                                                == 1i32)
                                                                as i32
                                                                as f32,
                                                            *this
                                                                .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                .cast::<u32>(),
                                                            this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                        )
                                                            as u32,
                                                    );
                                            };
                                            break 'cycle_15;
                                        }
                                    }
                                    i_2 = i_2.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut hat: Ptr = event.add(SDL_EVENT_JHAT);
                        let iter_3_storage_3 = std::pin::pin!(Storage::<8>::new(None));
                        let iter_3 = iter_3_storage_3.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                hat.add(SDL_JOY_HAT_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_35 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter_3,
                                tmp_35.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            if *this.add(INPUT_IN_FOCUS).cast::<bool>()
                                && ((*hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32) != 0i32)
                            {
                                {
                                    let tmp_36 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_36.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            this.add(INPUT_CONTROLLER_JOIN_PRESSES),
                                            hat.add(SDL_JOY_HAT_EVENT_WHICH),
                                        );
                                    });
                                }
                            }
                            // TODO: Replace for-loop with constant-time lookup?
                            let mut gamepad_bind_3: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            {
                                let mut i_3: u64 = 0i32 as u64;
                                while i_3 < view::elements::<12>(gamepad_bind_3).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind_3).get(i_3))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_HAT as i32))
                                            && (*((((view::elements::<12>(gamepad_bind_3)
                                                .get(i_3))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(HAT))
                                            .add(HAT_2))
                                            .cast::<i32>()
                                                == (*hat.add(SDL_JOY_HAT_EVENT_HAT).cast::<u8>()
                                                    as i32))
                                        {
                                            {
                                                match *hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32{key if key == (8i32 | 1i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 8i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 1i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (2i32 | 1i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 2i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 1i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (8i32 | 4i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 8i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 4i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (2i32 | 4i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 2i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 4i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },_=>{
                                                if *((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == (*hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            }}
                                            }
                                        }
                                    }
                                    i_3 = i_3.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        crate::logging::Line::new(INFO, b"__", b"input.cpp", 643)
                            .bytes(b"Added device:")
                            .number(
                                (event.add(SDL_EVENT_JDEVICE).add(SDL_JOY_DEVICE_EVENT_WHICH))
                                    .cast::<i32>()
                                    .read(),
                            )
                            .newline();
                    }
                    ffi::input_open_joystick(
                        this,
                        *event
                            .add(SDL_EVENT_JDEVICE)
                            .add(SDL_JOY_DEVICE_EVENT_WHICH)
                            .cast::<i32>(),
                    );
                    ffi::anonymous_namespace_print_controllers(this.add(INPUT_OPEN_JOYSTICKS));
                    ffi::input_set_up_for_x_players_2(
                        this,
                        *this.add(INPUT_NUM_PLAYERS).cast::<u32>(),
                        *this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>(),
                    );
                    ffi::input_process_bindings(this);
                }
                key if key == (SDL_JOYAXISMOTION) => {
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let sdl_joy: Ptr = event.add(SDL_EVENT_JAXIS);
                        let iter_storage_4 = std::pin::pin!(Storage::<8>::new(None));
                        let iter = iter_storage_4.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                sdl_joy.add(SDL_JOY_AXIS_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_38 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter,
                                tmp_38.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            let gamepad_bind: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            // TODO: Replace for-loop with constant-time lookup?
                            {
                                let mut i: u64 = 0i32 as u64;
                                'cycle_18: while i < view::elements::<12>(gamepad_bind).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind).get(i))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_AXIS as i32))
                                            && (*(((view::elements::<12>(gamepad_bind).get(i))
                                                .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(AXIS))
                                            .cast::<i32>()
                                                == (*sdl_joy
                                                    .add(SDL_JOY_AXIS_EVENT_AXIS)
                                                    .cast::<u8>()
                                                    as i32))
                                        {
                                            let mut input: u32 = i as u32;
                                            let mut opposite_input: u32 = NONE;
                                            {
                                                match input as i32 {
                                                    key if key == (L_STICK_X as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            L_STICK_XP
                                                        } else {
                                                            L_STICK_XN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            L_STICK_XP
                                                        } else {
                                                            L_STICK_XN
                                                        };
                                                    }
                                                    key if key == (L_STICK_Y as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            L_STICK_YP
                                                        } else {
                                                            L_STICK_YN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            L_STICK_YP
                                                        } else {
                                                            L_STICK_YN
                                                        };
                                                    }
                                                    key if key == (R_STICK_X as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            R_STICK_XP
                                                        } else {
                                                            R_STICK_XN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            R_STICK_XP
                                                        } else {
                                                            R_STICK_XN
                                                        };
                                                    }
                                                    key if key == (R_STICK_Y as i32) => {
                                                        input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            >= 0.0f32
                                                        {
                                                            R_STICK_YP
                                                        } else {
                                                            R_STICK_YN
                                                        };
                                                        opposite_input = if ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            as f32)
                                                            < 0.0f32
                                                        {
                                                            R_STICK_YP
                                                        } else {
                                                            R_STICK_YN
                                                        };
                                                    }
                                                    key if key == (L_TRIGGER as i32)
                                                        || key == (R_TRIGGER as i32) =>
                                                    {
                                                        *sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>() = ((*sdl_joy
                                                            .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                            .cast::<i16>()
                                                            as i32)
                                                            .wrapping_add(32767i32))
                                                        .wrapping_div(2i32)
                                                            as i16;
                                                    }
                                                    _ => {}
                                                }
                                            }
                                            {
                                                let place = this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                *place.cast::<u32>() = (*place.cast::<u32>())
                                                    .wrapping_add(
                                                        ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(
                                                                ffi::rb_tree_iterator_get(iter)
                                                                    .add(PAIR_SECOND),
                                                            ))
                                                            .add(JOYSTICK_STRUCT_JOYSTICK),
                                                            input,
                                                            *sdl_joy
                                                                .add(SDL_JOY_AXIS_EVENT_VALUE)
                                                                .cast::<i16>()
                                                                as f32,
                                                            *this
                                                                .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                .cast::<u32>(),
                                                            this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                        )
                                                            as u32,
                                                    );
                                            };
                                            if (opposite_input as i32) != (NONE as i32) {
                                                {
                                                    let place =
                                                        this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                    *place.cast::<u32>() = (*place.cast::<u32>())
                                                        .wrapping_add(
                                                            ffi::joystick_handle_input_change(
                                                                (ffi::reference_counter_get(
                                                                    ffi::rb_tree_iterator_get(iter)
                                                                        .add(PAIR_SECOND),
                                                                ))
                                                                .add(JOYSTICK_STRUCT_JOYSTICK),
                                                                opposite_input,
                                                                0.0f32,
                                                                *this
                                                                    .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                    .cast::<u32>(),
                                                                this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                            )
                                                                as u32,
                                                        );
                                                };
                                            }
                                            break 'cycle_18;
                                        }
                                    }
                                    i = i.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut button: Ptr = event.add(SDL_EVENT_JBUTTON);
                        let iter_2_storage_4 = std::pin::pin!(Storage::<8>::new(None));
                        let iter_2 = iter_2_storage_4.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                button.add(SDL_JOY_BUTTON_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_39 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter_2,
                                tmp_39.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            if *this.add(INPUT_IN_FOCUS).cast::<bool>()
                                && (*event.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_JOYBUTTONDOWN)
                            {
                                {
                                    let tmp_40 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_40.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            this.add(INPUT_CONTROLLER_JOIN_PRESSES),
                                            button.add(SDL_JOY_BUTTON_EVENT_WHICH),
                                        );
                                    });
                                }
                                *this
                                    .add(INPUT_LAST_CONTROLLER_BUTTON_INSTANCE)
                                    .cast::<i32>() =
                                    *button.add(SDL_JOY_BUTTON_EVENT_WHICH).cast::<i32>();
                                *this.add(INPUT_LAST_CONTROLLER_BUTTON_TIME).cast::<f32>() = *event
                                    .add(SDL_EVENT_COMMON)
                                    .add(SDL_COMMON_EVENT_TIMESTAMP)
                                    .cast::<u32>()
                                    as f32;
                            }
                            // TODO: Replace for-loop with constant-time lookup?
                            let mut gamepad_bind_2: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter_2).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            {
                                let mut i_2: u64 = 0i32 as u64;
                                'cycle_20: while i_2 < view::elements::<12>(gamepad_bind_2).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind_2).get(i_2))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_BUTTON as i32))
                                            && (*(((view::elements::<12>(gamepad_bind_2)
                                                .get(i_2))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(BUTTON))
                                            .cast::<i32>()
                                                == (*button
                                                    .add(SDL_JOY_BUTTON_EVENT_BUTTON)
                                                    .cast::<u8>()
                                                    as i32))
                                        {
                                            {
                                                let place = this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                *place.cast::<u32>() = (*place.cast::<u32>())
                                                    .wrapping_add(
                                                        ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(
                                                                ffi::rb_tree_iterator_get(iter_2)
                                                                    .add(PAIR_SECOND),
                                                            ))
                                                            .add(JOYSTICK_STRUCT_JOYSTICK),
                                                            i_2 as u32,
                                                            ((*button
                                                                .add(SDL_JOY_BUTTON_EVENT_STATE)
                                                                .cast::<u8>()
                                                                as i32)
                                                                == 1i32)
                                                                as i32
                                                                as f32,
                                                            *this
                                                                .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                .cast::<u32>(),
                                                            this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                        )
                                                            as u32,
                                                    );
                                            };
                                            break 'cycle_20;
                                        }
                                    }
                                    i_2 = i_2.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut hat: Ptr = event.add(SDL_EVENT_JHAT);
                        let iter_3_storage_4 = std::pin::pin!(Storage::<8>::new(None));
                        let iter_3 = iter_3_storage_4.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                hat.add(SDL_JOY_HAT_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_41 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter_3,
                                tmp_41.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            if *this.add(INPUT_IN_FOCUS).cast::<bool>()
                                && ((*hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32) != 0i32)
                            {
                                {
                                    let tmp_42 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_42.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            this.add(INPUT_CONTROLLER_JOIN_PRESSES),
                                            hat.add(SDL_JOY_HAT_EVENT_WHICH),
                                        );
                                    });
                                }
                            }
                            // TODO: Replace for-loop with constant-time lookup?
                            let mut gamepad_bind_3: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            {
                                let mut i_3: u64 = 0i32 as u64;
                                while i_3 < view::elements::<12>(gamepad_bind_3).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind_3).get(i_3))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_HAT as i32))
                                            && (*((((view::elements::<12>(gamepad_bind_3)
                                                .get(i_3))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(HAT))
                                            .add(HAT_2))
                                            .cast::<i32>()
                                                == (*hat.add(SDL_JOY_HAT_EVENT_HAT).cast::<u8>()
                                                    as i32))
                                        {
                                            {
                                                match *hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32{key if key == (8i32 | 1i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 8i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 1i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (2i32 | 1i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 2i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 1i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (8i32 | 4i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 8i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 4i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (2i32 | 4i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 2i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 4i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },_=>{
                                                if *((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == (*hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            }}
                                            }
                                        }
                                    }
                                    i_3 = i_3.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        crate::logging::Line::new(INFO, b"__", b"input.cpp", 643)
                            .bytes(b"Added device:")
                            .number(
                                (event.add(SDL_EVENT_JDEVICE).add(SDL_JOY_DEVICE_EVENT_WHICH))
                                    .cast::<i32>()
                                    .read(),
                            )
                            .newline();
                    }
                    ffi::input_open_joystick(
                        this,
                        *event
                            .add(SDL_EVENT_JDEVICE)
                            .add(SDL_JOY_DEVICE_EVENT_WHICH)
                            .cast::<i32>(),
                    );
                    ffi::anonymous_namespace_print_controllers(this.add(INPUT_OPEN_JOYSTICKS));
                    ffi::input_set_up_for_x_players_2(
                        this,
                        *this.add(INPUT_NUM_PLAYERS).cast::<u32>(),
                        *this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>(),
                    );
                    ffi::input_process_bindings(this);
                }
                key if key == (SDL_JOYBUTTONDOWN) || key == (SDL_JOYBUTTONUP) => {
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let button: Ptr = event.add(SDL_EVENT_JBUTTON);
                        let iter_2_storage_5 = std::pin::pin!(Storage::<8>::new(None));
                        let iter_2 = iter_2_storage_5.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                button.add(SDL_JOY_BUTTON_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_44 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter_2,
                                tmp_44.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            if *this.add(INPUT_IN_FOCUS).cast::<bool>()
                                && (*event.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_JOYBUTTONDOWN)
                            {
                                {
                                    let tmp_45 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_45.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            this.add(INPUT_CONTROLLER_JOIN_PRESSES),
                                            button.add(SDL_JOY_BUTTON_EVENT_WHICH),
                                        );
                                    });
                                }
                                *this
                                    .add(INPUT_LAST_CONTROLLER_BUTTON_INSTANCE)
                                    .cast::<i32>() =
                                    *button.add(SDL_JOY_BUTTON_EVENT_WHICH).cast::<i32>();
                                *this.add(INPUT_LAST_CONTROLLER_BUTTON_TIME).cast::<f32>() = *event
                                    .add(SDL_EVENT_COMMON)
                                    .add(SDL_COMMON_EVENT_TIMESTAMP)
                                    .cast::<u32>()
                                    as f32;
                            }
                            // TODO: Replace for-loop with constant-time lookup?
                            let gamepad_bind_2: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter_2).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            {
                                let mut i_2: u64 = 0i32 as u64;
                                'cycle_23: while i_2 < view::elements::<12>(gamepad_bind_2).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind_2).get(i_2))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_BUTTON as i32))
                                            && (*(((view::elements::<12>(gamepad_bind_2)
                                                .get(i_2))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(BUTTON))
                                            .cast::<i32>()
                                                == (*button
                                                    .add(SDL_JOY_BUTTON_EVENT_BUTTON)
                                                    .cast::<u8>()
                                                    as i32))
                                        {
                                            {
                                                let place = this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                *place.cast::<u32>() = (*place.cast::<u32>())
                                                    .wrapping_add(
                                                        ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(
                                                                ffi::rb_tree_iterator_get(iter_2)
                                                                    .add(PAIR_SECOND),
                                                            ))
                                                            .add(JOYSTICK_STRUCT_JOYSTICK),
                                                            i_2 as u32,
                                                            ((*button
                                                                .add(SDL_JOY_BUTTON_EVENT_STATE)
                                                                .cast::<u8>()
                                                                as i32)
                                                                == 1i32)
                                                                as i32
                                                                as f32,
                                                            *this
                                                                .add(INPUT_JOYSTICK_SEQUENCE_ID)
                                                                .cast::<u32>(),
                                                            this.add(INPUT_MENU_INPUT_SEQUENCE),
                                                        )
                                                            as u32,
                                                    );
                                            };
                                            break 'cycle_23;
                                        }
                                    }
                                    i_2 = i_2.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let mut hat: Ptr = event.add(SDL_EVENT_JHAT);
                        let iter_3_storage_5 = std::pin::pin!(Storage::<8>::new(None));
                        let iter_3 = iter_3_storage_5.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                hat.add(SDL_JOY_HAT_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_46 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter_3,
                                tmp_46.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            if *this.add(INPUT_IN_FOCUS).cast::<bool>()
                                && ((*hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32) != 0i32)
                            {
                                {
                                    let tmp_47 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_47.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            this.add(INPUT_CONTROLLER_JOIN_PRESSES),
                                            hat.add(SDL_JOY_HAT_EVENT_WHICH),
                                        );
                                    });
                                }
                            }
                            // TODO: Replace for-loop with constant-time lookup?
                            let mut gamepad_bind_3: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            {
                                let mut i_3: u64 = 0i32 as u64;
                                while i_3 < view::elements::<12>(gamepad_bind_3).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind_3).get(i_3))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_HAT as i32))
                                            && (*((((view::elements::<12>(gamepad_bind_3)
                                                .get(i_3))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(HAT))
                                            .add(HAT_2))
                                            .cast::<i32>()
                                                == (*hat.add(SDL_JOY_HAT_EVENT_HAT).cast::<u8>()
                                                    as i32))
                                        {
                                            {
                                                match *hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32{key if key == (8i32 | 1i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 8i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 1i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (2i32 | 1i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 2i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 1i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (8i32 | 4i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 8i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 4i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (2i32 | 4i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 2i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 4i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },_=>{
                                                if *((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == (*hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            }}
                                            }
                                        }
                                    }
                                    i_3 = i_3.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        crate::logging::Line::new(INFO, b"__", b"input.cpp", 643)
                            .bytes(b"Added device:")
                            .number(
                                (event.add(SDL_EVENT_JDEVICE).add(SDL_JOY_DEVICE_EVENT_WHICH))
                                    .cast::<i32>()
                                    .read(),
                            )
                            .newline();
                    }
                    ffi::input_open_joystick(
                        this,
                        *event
                            .add(SDL_EVENT_JDEVICE)
                            .add(SDL_JOY_DEVICE_EVENT_WHICH)
                            .cast::<i32>(),
                    );
                    ffi::anonymous_namespace_print_controllers(this.add(INPUT_OPEN_JOYSTICKS));
                    ffi::input_set_up_for_x_players_2(
                        this,
                        *this.add(INPUT_NUM_PLAYERS).cast::<u32>(),
                        *this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>(),
                    );
                    ffi::input_process_bindings(this);
                }
                key if key == (SDL_JOYHATMOTION) => {
                    {
                        if *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                            *this.add(INPUT_LAST_CONTROLLER_EVENT_TIME).cast::<f32>() = *event
                                .add(SDL_EVENT_COMMON)
                                .add(SDL_COMMON_EVENT_TIMESTAMP)
                                .cast::<u32>()
                                as f32;
                        }
                        let hat: Ptr = event.add(SDL_EVENT_JHAT);
                        let iter_3_storage_6 = std::pin::pin!(Storage::<8>::new(None));
                        let iter_3 = iter_3_storage_6.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(INPUT_OPEN_JOYSTICKS),
                                hat.add(SDL_JOY_HAT_EVENT_WHICH),
                            );
                        });
                        if {
                            let tmp_49 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter_3,
                                tmp_49.create(|dst| {
                                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                                }),
                            )
                        } {
                            if *this.add(INPUT_IN_FOCUS).cast::<bool>()
                                && ((*hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32) != 0i32)
                            {
                                {
                                    let tmp_50 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_50.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            this.add(INPUT_CONTROLLER_JOIN_PRESSES),
                                            hat.add(SDL_JOY_HAT_EVENT_WHICH),
                                        );
                                    });
                                }
                            }
                            // TODO: Replace for-loop with constant-time lookup?
                            let gamepad_bind_3: Ptr = (ffi::reference_counter_get(
                                ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND),
                            ))
                            .add(JOYSTICK_STRUCT_GAMEPAD_BIND);
                            {
                                let mut i_3: u64 = 0i32 as u64;
                                while i_3 < view::elements::<12>(gamepad_bind_3).len() {
                                    {
                                        if ((*((view::elements::<12>(gamepad_bind_3).get(i_3))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE))
                                        .cast::<u32>()
                                            as i32)
                                            == (SDL_CONTROLLER_BINDTYPE_HAT as i32))
                                            && (*((((view::elements::<12>(gamepad_bind_3)
                                                .get(i_3))
                                            .add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE))
                                            .add(HAT))
                                            .add(HAT_2))
                                            .cast::<i32>()
                                                == (*hat.add(SDL_JOY_HAT_EVENT_HAT).cast::<u8>()
                                                    as i32))
                                        {
                                            {
                                                match *hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32{key if key == (8i32 | 1i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 8i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 1i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (2i32 | 1i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 2i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 1i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (8i32 | 4i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 8i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 4i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },key if key == (2i32 | 4i32)=>{
                                                if (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 2i32) || (*((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == 4i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            },_=>{
                                                if *((((view::elements::<12>(gamepad_bind_3).get(i_3)).add(SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE)).add(HAT)).add(HAT_MASK)).cast::<i32>() == (*hat.add(SDL_JOY_HAT_EVENT_VALUE).cast::<u8>() as i32) {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             1.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                } else {
                                                    {
                                                        let place=this.add(INPUT_JOYSTICK_SEQUENCE_ID);
                                                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(ffi::joystick_handle_input_change(
                                                            (ffi::reference_counter_get(ffi::rb_tree_iterator_get(iter_3).add(PAIR_SECOND))).add(JOYSTICK_STRUCT_JOYSTICK),
                                                             i_3 as u32,
                                                             0.0f32,
                                                             *this.add(INPUT_JOYSTICK_SEQUENCE_ID).cast::<u32>(),
                                                             this.add(INPUT_MENU_INPUT_SEQUENCE)
                                                        ) as u32);
                                                    };
                                                }
                                            }}
                                            }
                                        }
                                    }
                                    i_3 = i_3.wrapping_add(1u64);
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        crate::logging::Line::new(INFO, b"__", b"input.cpp", 643)
                            .bytes(b"Added device:")
                            .number(
                                (event.add(SDL_EVENT_JDEVICE).add(SDL_JOY_DEVICE_EVENT_WHICH))
                                    .cast::<i32>()
                                    .read(),
                            )
                            .newline();
                    }
                    ffi::input_open_joystick(
                        this,
                        *event
                            .add(SDL_EVENT_JDEVICE)
                            .add(SDL_JOY_DEVICE_EVENT_WHICH)
                            .cast::<i32>(),
                    );
                    ffi::anonymous_namespace_print_controllers(this.add(INPUT_OPEN_JOYSTICKS));
                    ffi::input_set_up_for_x_players_2(
                        this,
                        *this.add(INPUT_NUM_PLAYERS).cast::<u32>(),
                        *this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>(),
                    );
                    ffi::input_process_bindings(this);
                }
                key if key == (SDL_JOYDEVICEADDED) => {
                    {
                        crate::logging::Line::new(INFO, b"__", b"input.cpp", 643)
                            .bytes(b"Added device:")
                            .number(
                                (event.add(SDL_EVENT_JDEVICE).add(SDL_JOY_DEVICE_EVENT_WHICH))
                                    .cast::<i32>()
                                    .read(),
                            )
                            .newline();
                    }
                    ffi::input_open_joystick(
                        this,
                        *event
                            .add(SDL_EVENT_JDEVICE)
                            .add(SDL_JOY_DEVICE_EVENT_WHICH)
                            .cast::<i32>(),
                    );
                    ffi::anonymous_namespace_print_controllers(this.add(INPUT_OPEN_JOYSTICKS));
                    ffi::input_set_up_for_x_players_2(
                        this,
                        *this.add(INPUT_NUM_PLAYERS).cast::<u32>(),
                        *this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>(),
                    );
                    ffi::input_process_bindings(this);
                }
                key if key == (SDL_JOYDEVICEREMOVED) => {
                    {
                        crate::logging::Line::new(INFO, b"__", b"input.cpp", 650)
                            .bytes(b"Removed device:")
                            .number(
                                (event.add(SDL_EVENT_JDEVICE).add(SDL_JOY_DEVICE_EVENT_WHICH))
                                    .cast::<i32>()
                                    .read(),
                            )
                            .newline();
                    }
                    ffi::input_close_joystick(
                        this,
                        *event
                            .add(SDL_EVENT_JDEVICE)
                            .add(SDL_JOY_DEVICE_EVENT_WHICH)
                            .cast::<i32>(),
                    );
                    ffi::anonymous_namespace_print_controllers(this.add(INPUT_OPEN_JOYSTICKS));
                    ffi::input_set_up_for_x_players_2(
                        this,
                        *this.add(INPUT_NUM_PLAYERS).cast::<u32>(),
                        *this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>(),
                    );
                }
                _ => {}
            }
        }
    }
}

// Input::InjectedKeysForController
pub(crate) unsafe extern "C" fn input_injected_keys_for_controller(
    this: Ptr,
    mut controller_id: i32,
) -> Ptr {
    unsafe {
        if controller_id == 0i32 {
            this.add(INPUT_INJECTED_KEYS)
        } else {
            ffi::map_at_4(
                this.add(INPUT_INJECTED_PLAYER_KEYS),
                (&raw mut controller_id).cast::<u8>(),
            )
        }
    }
}

// Input::InjectedLookForController
pub(crate) unsafe extern "C" fn input_injected_look_for_controller(
    this: Ptr,
    mut controller_id: i32,
) -> Ptr {
    unsafe {
        if controller_id == 0i32 {
            this.add(INPUT_INJECTED_LOOK)
        } else {
            ffi::map_at_5(
                this.add(INPUT_INJECTED_PLAYER_LOOK),
                (&raw mut controller_id).cast::<u8>(),
            )
        }
    }
}

// Input::ApplyInjectedInput
pub(crate) unsafe extern "C" fn input_apply_injected_input(
    this: Ptr,
    control: Ptr,
    mut controller_id: i32,
) {
    unsafe {
        let keys_it_storage = std::pin::pin!(Storage::<8>::new(None));
        let keys_it = keys_it_storage.create(|dst| {
            ffi::map_find_2(
                dst,
                this.add(INPUT_INJECTED_PLAYER_KEYS),
                (&raw mut controller_id).cast::<u8>(),
            );
        });
        let keys: Ptr = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            if controller_id == 0i32 {
                this.add(INPUT_INJECTED_KEYS)
            } else {
                if ffi::std_different_3(
                    keys_it,
                    tmp.create(|dst| {
                        ffi::map_end_3(dst, this.add(INPUT_INJECTED_PLAYER_KEYS));
                    }),
                ) {
                    ffi::rb_tree_iterator_get_2(keys_it).add(PAIR_SECOND_2)
                } else {
                    NULL
                }
            }
        };
        if !keys.is_null() {
            {
                let it_storage = std::pin::pin!(Storage::<8>::new(None));
                let it = it_storage.create(|dst| {
                    ffi::map_begin_3(dst, keys);
                });
                while {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different_4(
                        it,
                        tmp_2.create(|dst| {
                            ffi::map_end_4(dst, keys);
                        }),
                    )
                } {
                    if actions::inject(
                        &mut *(ffi::map_at_6(
                            control.add(PLAYER_INPUT_KEY_DOWN),
                            ffi::rb_tree_iterator_get_3(it).add(PAIR_FIRST_2),
                        ))
                        .cast::<Key>(),
                        *ffi::rb_tree_iterator_get_3(it)
                            .add(PAIR_SECOND_3)
                            .add(INJECTED_KEY_DEPTH)
                            .cast::<f32>(),
                        crate::user_input::joystick::DEPTH_THRESHOLD,
                        &mut *(ffi::rb_tree_iterator_get_3(it)
                            .add(PAIR_SECOND_3)
                            .add(INJECTED_KEY_STEPS_LEFT))
                        .cast::<i32>(),
                    ) {
                        {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::rb_tree_iterator_assign(
                                it,
                                tmp_4.create(|dst| {
                                    ffi::map_erase_2(
                                        dst,
                                        keys,
                                        tmp_3.create(|dst| {
                                            copy_bytes(it, dst, 8);
                                        }),
                                    );
                                }),
                            );
                        }
                    } else {
                        ffi::rb_tree_iterator_next_2(it);
                    }
                }
            }
        }
        let look_it_storage = std::pin::pin!(Storage::<8>::new(None));
        let look_it = look_it_storage.create(|dst| {
            ffi::map_find_3(
                dst,
                this.add(INPUT_INJECTED_PLAYER_LOOK),
                (&raw mut controller_id).cast::<u8>(),
            );
        });
        let look: Ptr = {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            if controller_id == 0i32 {
                this.add(INPUT_INJECTED_LOOK)
            } else {
                if ffi::std_different_5(
                    look_it,
                    tmp_5.create(|dst| {
                        ffi::map_end_5(dst, this.add(INPUT_INJECTED_PLAYER_LOOK));
                    }),
                ) {
                    ffi::rb_tree_iterator_get_4(look_it).add(PAIR_SECOND_4)
                } else {
                    NULL
                }
            }
        };
        if !look.is_null()
            && ((*look.cast::<f32>() != 0.0f32) || (*look.wrapping_add(4).cast::<f32>() != 0.0f32))
        {
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                actions::injected_look(
                    &mut *(ffi::map_at_7(
                        control.add(PLAYER_INPUT_KEY_DOWN),
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"look_right"));
                        }),
                    ))
                    .cast::<Key>(),
                    &mut *(ffi::map_at_7(
                        control.add(PLAYER_INPUT_KEY_DOWN),
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"look_down"));
                        }),
                    ))
                    .cast::<Key>(),
                    &mut *(look).cast(),
                );
            }
        }
    }
}

// Input::ProcessController
pub(crate) unsafe extern "C" fn input_process_controller(
    this: Ptr,
    mut controller_id: i32,
    timestep: f32,
) {
    unsafe {
        let control: Ptr = ffi::input_get_controller(this, controller_id);
        if (control.is_null() || *control.add(PLAYER_INPUT_REMOTE_CONTROLLED).cast::<bool>())
            || !(*control.add(PLAYER_INPUT_ENABLED).cast::<bool>())
        {
            return;
        }
        let keyboard: bool = controller_id
            == ffi::input_get_local_player_input_id(
                this,
                *this.add(INPUT_KEYBOARD_LOCAL_PLAYER).cast::<i32>() as u32,
            );
        let last_mkb: u64 = if keyboard
            || ((controller_id == 0i32) && *this.add(INPUT_KEYBOARD_MENU_SHARED).cast::<bool>())
        {
            *this
                .add(INPUT_MOUSE_KEYBOARD_MENU_ACTIVITY)
                .add(MENU_ACTIVITY_SERIAL)
                .cast::<u64>()
        } else {
            0i32 as u64
        };
        let last_pad: u64 = ffi::input_last_menu_controller_press(this, controller_id);
        let source: i32 = ffi::input_get_menu_input_source(this, controller_id);
        let changed: bool = *(ffi::map_at_8(
            this.add(INPUT_POLLED_MENU_SOURCES),
            (&raw mut controller_id).cast::<u8>(),
        ))
        .cast::<i32>()
            != source;
        *(ffi::map_at_8(
            this.add(INPUT_POLLED_MENU_SOURCES),
            (&raw mut controller_id).cast::<u8>(),
        ))
        .cast::<i32>() = source;
        let kd: Ptr = control.add(PLAYER_INPUT_KEY_DOWN);
        {
            let range1: Ptr = kd;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_4(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_6(dst, range1);
            });
            while ffi::std_different_6(begin1, end1) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star_2(begin1);
                    {
                        {
                            actions::begin(
                                &mut *(entry.add(PAIR_SECOND_5)).cast::<Key>(),
                                crate::text::bytes(entry.add(PAIR_FIRST_3)),
                                changed,
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next_3(begin1);
            }
        }
        let mut max_depth: f32 = 0.0f32;
        if !(*this.add(INPUT_USE_CONTROLLER_INPUT).cast::<bool>()) {
            {
                let range2: Ptr = this.add(INPUT_OPEN_JOYSTICKS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end_2(dst, range2);
                });
                while ffi::std_different_2(begin2, end2) {
                    'body_2: {
                        let entry_2: Ptr = ffi::rb_tree_iterator_star(begin2);
                        {
                            let pad: Ptr =
                                ffi::reference_counter_get_const(entry_2.add(PAIR_SECOND));
                            if *pad.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>() != controller_id
                            {
                                break 'body_2;
                            }
                            {
                                let range3: Ptr =
                                    pad.add(JOYSTICK_STRUCT_JOYSTICK).add(JOYSTICK_BUTTONS_DOWN);
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    ffi::map_begin_5(dst, range3);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    ffi::map_end_7(dst, range3);
                                });
                                while ffi::std_different_7(begin3, end3) {
                                    {
                                        let button: Ptr =
                                            ffi::rb_tree_const_iterator_star_2(begin3);
                                        {
                                            max_depth = crate::math::scalar::maximum::<f32>(
                                                max_depth,
                                                (button.add(PAIR_SECOND_6)).cast::<f32>().read(),
                                            );
                                        }
                                    }
                                    ffi::rb_tree_const_iterator_next_2(begin3);
                                }
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2);
                }
            }
        }
        let devices = actions::devices(actions::Poll {
            source,
            keyboard,
            share: *this.add(INPUT_KEYBOARD_MENU_SHARED).cast::<bool>(),
            controller: controller_id,
            players: *this.add(INPUT_NUM_PLAYERS).cast::<u32>(),
            allow: *this.add(INPUT_ALLOW_CONTROLLER_INPUT).cast::<bool>(),
            previous: *this.add(INPUT_USE_CONTROLLER_INPUT).cast::<bool>(),
            max_depth,
        });
        *this.add(INPUT_USE_CONTROLLER_INPUT).cast::<bool>() = devices.use_controller;
        if devices.poll_pad {
            let profile_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let profile = {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                profile_storage.create(|dst| {
                    ffi::std_add(
                        dst,
                        c_text(c"gamepad_"),
                        tmp_4.create(|dst| {
                            ffi::std_to_string(
                                dst,
                                crate::math::scalar::maximum::<i32>(
                                    0i32,
                                    ffi::input_local_player_index_for_input_id(this, controller_id),
                                ),
                            );
                        }),
                    );
                })
            };
            let invert_x: bool = {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::string_variant_to_number_2(ffi::config_at(
                    ffi::global_config(),
                    tmp_5.create(|dst| {
                        ffi::std_add_2(dst, profile, c_text(c"_invert_x_look"));
                    }),
                ))
            };
            let invert_y: bool = {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::string_variant_to_number_2(ffi::config_at(
                    ffi::global_config(),
                    tmp_6.create(|dst| {
                        ffi::std_add_2(dst, profile, c_text(c"_invert_y_look"));
                    }),
                ))
            };
            {
                let range2_2: Ptr = this.add(INPUT_OPEN_JOYSTICKS);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::map_begin_2(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::map_end_2(dst, range2_2);
                });
                while ffi::std_different_2(begin2_2, end2_2) {
                    'body_4: {
                        let entry_3: Ptr = ffi::rb_tree_iterator_star(begin2_2);
                        {
                            let pad_2: Ptr =
                                ffi::reference_counter_get_const(entry_3.add(PAIR_SECOND));
                            if *pad_2.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>()
                                != controller_id
                            {
                                break 'body_4;
                            }
                            let joystick: Ptr = pad_2.add(JOYSTICK_STRUCT_JOYSTICK);
                            {
                                let range3_2: Ptr = joystick.add(JOYSTICK_BUTTONS_DOWN);
                                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_2 = begin3_2_storage.create(|dst| {
                                    ffi::map_begin_5(dst, range3_2);
                                });
                                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_2 = end3_2_storage.create(|dst| {
                                    ffi::map_end_7(dst, range3_2);
                                });
                                while ffi::std_different_7(begin3_2, end3_2) {
                                    'body_5: {
                                        let button_2: Ptr =
                                            ffi::rb_tree_const_iterator_star_2(begin3_2);
                                        {
                                            if !(*button_2.add(PAIR_SECOND_6).cast::<f32>()
                                                != 0.0f32)
                                            {
                                                break 'body_5;
                                            }
                                            let mapped = actions::pad(
                                                &devices,
                                                crate::text::bytes(button_2.add(PAIR_FIRST_4)),
                                                *button_2.add(PAIR_SECOND_6).cast::<f32>(),
                                                ffi::joystick_menu_binding_predates(
                                                    joystick,
                                                    button_2.add(PAIR_FIRST_4),
                                                    last_mkb,
                                                ),
                                                *joystick
                                                    .add(JOYSTICK_LOOK_SENSITIVITY)
                                                    .cast::<f32>(),
                                                invert_x,
                                                invert_y,
                                            );
                                            if !(mapped.accepted) {
                                                break 'body_5;
                                            }
                                            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let key_value = if let Some(name) = mapped.redirect {
                                                ffi::map_at_7(
                                                    kd,
                                                    tmp_8.create(|dst| {
                                                        ffi::init_basic_string(dst, c_text(name))
                                                    }),
                                                )
                                            } else {
                                                ffi::map_at_6(kd, button_2.add(PAIR_FIRST_4))
                                            };
                                            actions::analog(
                                                &mut *(key_value).cast::<Key>(),
                                                mapped.depth,
                                                crate::user_input::joystick::DEPTH_THRESHOLD,
                                            );
                                        }
                                    }
                                    ffi::rb_tree_const_iterator_next_2(begin3_2);
                                }
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2_2);
                }
            }
        }
        if keyboard || (controller_id == 0i32) {
            {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let range2_3: Ptr = ffi::map_at_2(
                    this.add(INPUT_BINDINGS),
                    tmp_9.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"key"));
                    }),
                );
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    ffi::map_begin_6(dst, range2_3);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    ffi::map_end_8(dst, range2_3);
                });
                while ffi::std_different_8(begin2_3, end2_3) {
                    'body_6: {
                        let entry_4: Ptr = ffi::rb_tree_iterator_star_3(begin2_3);
                        {
                            let filter = actions::filter(
                                &devices,
                                crate::text::bytes(entry_4.add(PAIR_FIRST_5)),
                                crate::text::bytes(entry_4.add(PAIR_SECOND_7)),
                            );
                            if filter == KeyFilter::Ignore {
                                break 'body_6;
                            }
                            if (filter == KeyFilter::KeyboardMenu)
                                && (*(this.add(INPUT_MENU_KEY_PRESSES).wrapping_add(
                                    ((ffi::string_to_sdl_scancode(entry_4.add(PAIR_SECOND_7))
                                        as u64) as usize)
                                        .wrapping_mul(8),
                                ))
                                .cast::<u64>()
                                    < crate::math::scalar::maximum::<u64>(
                                        last_pad,
                                        (this.add(INPUT_LAST_MENU_POINTER_ACTIVITY))
                                            .cast::<u64>()
                                            .read(),
                                    ))
                            {
                                break 'body_6;
                            }
                            let binding = entry_4.add(PAIR_SECOND_7);
                            let mode = if filter == KeyFilter::Playing {
                                KIMF_PLAYING
                            } else {
                                KIMF_ANY
                            };
                            let held =
                                ffi::input_is_key_down(this, view::characters(binding).first, mode);
                            // A short tap may produce both SDL events before this poll.
                            // Accept the latched edge for the personal menu, retaining
                            // device ownership, rebindings and the current focus mask.
                            let menu_tap = !held
                                && crate::text::bytes(entry_4.add(PAIR_FIRST_5)) == b"quit"
                                && !crate::text::bytes(binding).starts_with(b"mouse")
                                && crate::user_input::keyboard::keyboard_was_scancode_pressed(
                                    this.add(INPUT_KEYBOARD),
                                    ffi::string_to_sdl_scancode(binding),
                                    mode,
                                );
                            if held || menu_tap {
                                actions::key_down(
                                    &mut *(ffi::map_at_6(kd, entry_4.add(PAIR_FIRST_5)))
                                        .cast::<Key>(),
                                );
                                *this.add(INPUT_USE_CONTROLLER_INPUT).cast::<bool>() = false;
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next_4(begin2_3);
                }
            }
            if keyboard
                && (ffi::keyboard_is_scancode_down(
                    this.add(INPUT_KEYBOARD),
                    SDL_SCANCODE_P,
                    KIMF_PLAYING,
                ) || crate::user_input::keyboard::keyboard_was_scancode_pressed(
                    this.add(INPUT_KEYBOARD),
                    SDL_SCANCODE_P,
                    KIMF_PLAYING,
                ))
            {
                {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    actions::key_down(
                        &mut *(ffi::map_at_7(
                            kd,
                            tmp_12.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"menu_pause_shortcut"));
                            }),
                        ))
                        .cast::<Key>(),
                    );
                }
            }
            if keyboard && crate::utility::desktop::get_mod_state() & 0x0fc0 == 0
                && (ffi::keyboard_is_scancode_down(this.add(INPUT_KEYBOARD), SDL_SCANCODE_G, KIMF_ANY)
                    || crate::user_input::keyboard::keyboard_was_scancode_pressed(
                        this.add(INPUT_KEYBOARD), SDL_SCANCODE_G, KIMF_ANY))
            {
                let key = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let action = key.create(|dst| ffi::init_basic_string(dst, c_text(c"menu_shop_toggle")));
                actions::key_down(&mut *ffi::map_at_7(kd, action).cast::<Key>());
            }
            if controller_id == 0i32 {
                ffi::keyboard_update(this.add(INPUT_KEYBOARD), timestep);
            }
            if keyboard && *this.add(INPUT_IN_FOCUS).cast::<bool>() {
                {
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    actions::mouse(
                        &mut *(ffi::map_at_7(
                            kd,
                            tmp_13.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"look_right"));
                            }),
                        ))
                        .cast::<Key>(),
                        &mut *(ffi::map_at_7(
                            kd,
                            tmp_14.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"look_down"));
                            }),
                        ))
                        .cast::<Key>(),
                        &mut *(this.add(INPUT_MOUSE).add(MOUSE_DELTA)).cast(),
                        *this.add(INPUT_MOUSE_SENSITIVITY).cast::<f32>(),
                        *this.add(INPUT_INVERT_X_MOUSE_LOOK).cast::<bool>(),
                        *this.add(INPUT_INVERT_Y_MOUSE_LOOK).cast::<bool>(),
                    );
                }
            }
        }
        ffi::input_apply_injected_input(this, control, controller_id);
        let shopping = ffi::friendly_progression_shop_open() || crate::gui::progression_ui::manual::shopping(controller_id);
        let held: Ptr = control.add(PLAYER_INPUT_HELD_IN_SHOP);
        {
            let range1_2: Ptr = kd;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin_4(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_6(dst, range1_2);
            });
            while ffi::std_different_6(begin1_2, end1_2) {
                {
                    let entry_5: Ptr = ffi::rb_tree_iterator_star_2(begin1_2);
                    {
                        let before: bool =
                            ffi::set_count(held, entry_5.add(PAIR_FIRST_3)) != (0i32 as u64);
                        let after: bool = {
                            actions::finish(
                                &mut *(entry_5.add(PAIR_SECOND_5)).cast::<Key>(),
                                crate::text::bytes(entry_5.add(PAIR_FIRST_3)),
                                shopping,
                                before,
                            )
                        };
                        if (after as i32) != (before as i32) {
                            if after {
                                {
                                    let tmp_16 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_16.create(|dst| {
                                        ffi::set_insert_2(dst, held, entry_5.add(PAIR_FIRST_3));
                                    });
                                }
                            } else {
                                ffi::set_erase(held, entry_5.add(PAIR_FIRST_3));
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_3(begin1_2);
            }
        }
    }
}

// Input::ProcessBindings
pub(crate) unsafe extern "C" fn input_process_bindings(this: Ptr) {
    unsafe {
        // Read the current profile once per device. Neither the profile tree
        // nor the device tree is mutated by inserting into the pad's bindings.
        view::tree::visit(this.add(INPUT_OPEN_JOYSTICKS), |entry| {
            let js = ffi::reference_counter_get(entry.add(PAIR_SECOND));
            let pad = js.add(JOYSTICK_STRUCT_JOYSTICK);
            ffi::joystick_clear_binding(pad);
            let input_id = js.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>().read();
            let binds = view::elements::<12>(js.add(JOYSTICK_STRUCT_GAMEPAD_BIND));
            if input_id < 0 || binds.is_empty() {
                return;
            }
            for &(input, action) in actions::FIXED_BINDINGS {
                bind_menu(pad, input, action);
            }
            let index = input_local_player_index_for_input_id(this, input_id);
            let name = format!("gamepad_{index}");
            let storage = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
            let profile = storage.create(|dst| {
                crate::text::from_bytes(dst, name.as_ptr().cast_mut(), name.len() as u64);
            });
            let bindings = ffi::map_at_9(this.add(INPUT_BINDINGS), profile);
            // Every entry advances, including axes absent on this controller.
            view::tree::visit(bindings, |binding| {
                let command = binding.add(PAIR_FIRST_5);
                let input = ffi::sdl_string_to_controller(
                    view::characters(binding.add(PAIR_SECOND_7)).first,
                );
                let mapped = actions::binding(input as i32, crate::text::bytes(command));
                if mapped.physical < 0 || mapped.physical as u64 >= binds.len() {
                    return;
                }
                let kind = binds
                    .get(mapped.physical as u64)
                    .add(SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE)
                    .cast::<u32>()
                    .read();
                if kind == SDL_CONTROLLER_BINDTYPE_NONE {
                    return;
                }
                super::joystick::joystick_process_binding(pad, input, command);
                if let Some(action) = mapped.menu_action {
                    bind_menu(pad, input as i32, action);
                }
            });
        });
    }
}

unsafe fn bind_menu(pad: Ptr, input: i32, name: &'static std::ffi::CStr) {
    unsafe {
        let text = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        super::joystick::joystick_process_binding(
            pad,
            input as u32,
            text.create(|dst| ffi::init_basic_string(dst, c_text(name))),
        );
    }
}

// Input::RecordKeyboardJoinEvent
pub(crate) unsafe extern "C" fn input_record_keyboard_join_event(this: Ptr, event: Ptr) {
    unsafe {
        if (((*event.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_KEYDOWN)
            && !(*event
                .add(SDL_EVENT_KEY)
                .add(SDL_KEYBOARD_EVENT_REPEAT)
                .cast::<u8>()
                != 0u8))
            && *this.add(INPUT_IN_FOCUS).cast::<bool>())
            && ((*event
                .add(SDL_EVENT_KEY)
                .add(SDL_KEYBOARD_EVENT_KEYSYM)
                .add(SDL_KEYSYM_SYM)
                .cast::<i32>()
                == (SDLK_RETURN as i32))
                || (*event
                    .add(SDL_EVENT_KEY)
                    .add(SDL_KEYBOARD_EVENT_KEYSYM)
                    .add(SDL_KEYSYM_SYM)
                    .cast::<i32>()
                    == (SDLK_KP_ENTER as i32)))
        {
            *this.add(INPUT_KEYBOARD_JOIN_PRESSED).cast::<bool>() = true;
        }
    }
}

// Input::KeyboardJoinPressed
pub(crate) unsafe extern "C" fn input_keyboard_join_pressed(this: Ptr) -> bool {
    unsafe {
        let pressed: bool = *this.add(INPUT_KEYBOARD_JOIN_PRESSED).cast::<bool>();
        *this.add(INPUT_KEYBOARD_JOIN_PRESSED).cast::<bool>() = false;
        pressed
    }
}

// Input::getKeyboard
pub(crate) unsafe extern "C" fn input_get_keyboard(this: Ptr) -> Ptr {
    unsafe { this.add(INPUT_KEYBOARD) }
}

// Input::getMouse
pub(crate) unsafe extern "C" fn input_get_mouse(this: Ptr) -> Ptr {
    unsafe { this.add(INPUT_MOUSE) }
}

// Input::UseRawInput
pub(crate) unsafe extern "C" fn input_use_raw_input(this: Ptr, val: bool) {
    unsafe {
        if (*this.add(INPUT_USE_RAW_INPUT).cast::<bool>() as i32) == (val as i32) {
            return;
        }
        *this.add(INPUT_USE_RAW_INPUT).cast::<bool>() = val;
        if *this.add(INPUT_GRAB_MOUSE).cast::<bool>() {
            ffi::sdl_set_relative_mouse_mode(if val { SDL_TRUE } else { SDL_FALSE });
        }
    }
}

// Input::StartTextInput
pub(crate) unsafe extern "C" fn input_start_text_input(_this: Ptr) {
    {
        ffi::sdl_start_text_input();
    }
}

// Input::StopTextInput
pub(crate) unsafe extern "C" fn input_stop_text_input(_this: Ptr) {
    {
        ffi::sdl_stop_text_input();
    }
}

// Input::GetStringDescriptionForBinding
pub(crate) unsafe extern "C" fn input_get_string_description_for_binding(
    output: Ptr,
    this: Ptr,
    type_value: Ptr,
    name: Ptr,
) -> Ptr {
    unsafe {
        let keyboard_map: Ptr = ffi::map_at_9(this.add(INPUT_BINDINGS), type_value);
        let keyit_storage = std::pin::pin!(Storage::<8>::new(None));
        let keyit = keyit_storage.create(|dst| {
            ffi::map_find_4(dst, keyboard_map, name);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_8(
                keyit,
                tmp.create(|dst| {
                    ffi::map_end_8(dst, keyboard_map);
                }),
            )
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::string_from_input(
                    output,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            view::characters(ffi::rb_tree_iterator_get_5(keyit).add(PAIR_SECOND_7))
                                .first,
                        );
                    }),
                );
                output
            }
        } else {
            ffi::init_basic_string_2(output, name);
            output
        }
    }
}

// Input::GetAvailableBindingCategories
pub(crate) unsafe extern "C" fn input_get_available_binding_categories(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        let categs_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let categs = categs_storage.create(|dst| {
            ffi::init_vector_3(dst);
        });
        let bindit_storage = std::pin::pin!(Storage::<8>::new(None));
        let bindit = bindit_storage.create(|dst| {
            ffi::map_begin_7(dst, this.add(INPUT_BINDINGS));
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_9(
                bindit,
                tmp.create(|dst| {
                    ffi::map_end_9(dst, this.add(INPUT_BINDINGS));
                }),
            )
        } {
            ffi::vector_push_back(
                categs,
                ffi::rb_tree_iterator_get_6(bindit).add(PAIR_FIRST_6),
            );
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                tmp_2.create(|dst| {
                    ffi::rb_tree_iterator_next_5(dst, bindit, 0i32);
                });
            }
        }
        ffi::init_vector_4(output, categs);
        output
    }
}

// Input::GetAvailableBindings
pub(crate) unsafe extern "C" fn input_get_available_bindings(
    output: Ptr,
    this: Ptr,
    binding_category: Ptr,
) -> Ptr {
    unsafe {
        let binds_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let binds = binds_storage.create(|dst| {
            ffi::init_vector_3(dst);
        });
        let bindings_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let bindings = bindings_storage.create(|dst| {
            ffi::init_map(
                dst,
                ffi::map_at_9(this.add(INPUT_BINDINGS), binding_category),
            );
        });
        let bindit_storage = std::pin::pin!(Storage::<8>::new(None));
        let bindit = bindit_storage.create(|dst| {
            ffi::map_begin_6(dst, bindings);
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_8(
                bindit,
                tmp.create(|dst| {
                    ffi::map_end_8(dst, bindings);
                }),
            )
        } {
            ffi::vector_push_back(binds, ffi::rb_tree_iterator_get_5(bindit).add(PAIR_FIRST_5));
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                tmp_2.create(|dst| {
                    ffi::rb_tree_iterator_next_6(dst, bindit, 0i32);
                });
            }
        }
        ffi::init_vector_4(output, binds);
        output
    }
}

// Input::GetAllAvailableBindings
pub(crate) unsafe extern "C" fn input_get_all_available_bindings(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let binds_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let binds = binds_storage.create(|dst| {
            ffi::init_set(dst);
        });
        {
            let range1: Ptr = this.add(INPUT_BINDINGS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_7(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_9(dst, range1);
            });
            while ffi::std_different_9(begin1, end1) {
                {
                    let binding_cat: Ptr = ffi::rb_tree_iterator_star_4(begin1);
                    {
                        {
                            let range2: Ptr = binding_cat.add(PAIR_SECOND_8);
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                ffi::map_begin_8(dst, range2);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                ffi::map_end_10(dst, range2);
                            });
                            while ffi::std_different_10(begin2, end2) {
                                {
                                    let binding: Ptr = ffi::rb_tree_const_iterator_star_3(begin2);
                                    {
                                        {
                                            let tmp = std::pin::pin!(Storage::<16>::new(None));
                                            tmp.create(|dst| {
                                                ffi::set_insert_2(
                                                    dst,
                                                    binds,
                                                    binding.add(PAIR_FIRST_5),
                                                );
                                            });
                                        }
                                    }
                                }
                                ffi::rb_tree_const_iterator_next_3(begin2);
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_7(begin1);
            }
        }
        ffi::init_set_2(output, binds);
        output
    }
}

// Input::GetBindingValue
pub(crate) unsafe extern "C" fn input_get_binding_value(
    output: Ptr,
    this: Ptr,
    binding_category: Ptr,
    binding: Ptr,
) -> Ptr {
    unsafe {
        // Player-specific categories inherit individual missing bindings, including
        // multi-digit player indices used by large local sessions.
        if ffi::anonymous_namespace_is_player_gamepad_category(binding_category) {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::map_find_5(dst, this.add(INPUT_BINDINGS), binding_category);
            });
            if {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_9(
                    iter,
                    tmp.create(|dst| {
                        ffi::map_end_9(dst, this.add(INPUT_BINDINGS));
                    }),
                )
            } {
                let found_storage = std::pin::pin!(Storage::<8>::new(None));
                let found = {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    found_storage.create(|dst| {
                        ffi::init_rb_tree_const_iterator(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::map_find_4(
                                    dst,
                                    ffi::rb_tree_iterator_get_6(iter).add(PAIR_SECOND_8),
                                    binding,
                                );
                            }),
                        );
                    })
                };
                if {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different_10(
                        found,
                        tmp_4.create(|dst| {
                            ffi::init_rb_tree_const_iterator(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::map_end_8(
                                        dst,
                                        ffi::rb_tree_iterator_get_6(iter).add(PAIR_SECOND_8),
                                    );
                                }),
                            );
                        }),
                    )
                } {
                    ffi::init_basic_string_2(
                        output,
                        ffi::rb_tree_const_iterator_get(found).add(PAIR_SECOND_7),
                    );
                    return output;
                }
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::init_basic_string_2(
                    output,
                    ffi::map_at_10(
                        ffi::map_at_2(
                            this.add(INPUT_BINDINGS),
                            tmp_5.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"gamepad"));
                            }),
                        ),
                        binding,
                    ),
                );
                output
            }
        } else {
            ffi::init_basic_string_2(
                output,
                ffi::map_at_10(
                    ffi::map_at_9(this.add(INPUT_BINDINGS), binding_category),
                    binding,
                ),
            );
            output
        }
    }
}

// Input::SetBindingValue
pub(crate) unsafe extern "C" fn input_set_binding_value(
    _this: Ptr,
    binding_category: Ptr,
    binding: Ptr,
    value: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::string_variant_assign(
                ffi::config_get_ref(
                    ffi::global_config(),
                    tmp_3.create(|dst| {
                        ffi::std_add_4(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::std_add_3(
                                    dst,
                                    tmp.create(|dst| {
                                        ffi::std_add_2(dst, binding_category, c_text(c"["));
                                    }),
                                    binding,
                                );
                            }),
                            c_text(c"]"),
                        );
                    }),
                ),
                tmp_4.create(|dst| {
                    ffi::init_basic_string_2(dst, value);
                }),
            );
        }
        ffi::config_reload_static_settings(ffi::global_config());
    }
}

// Input::SetKeyboardBindingValue
pub(crate) unsafe extern "C" fn input_set_keyboard_binding_value(
    this: Ptr,
    binding_category: Ptr,
    binding: Ptr,
    value: u32,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::input_set_binding_value(
                this,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, binding_category);
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, binding);
                }),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, ffi::sdl_scancode_to_string(value));
                }),
            );
        }
    }
}

// Input::SetMouseBindingValue
pub(crate) unsafe extern "C" fn input_set_mouse_binding_value(
    this: Ptr,
    binding_category: Ptr,
    binding: Ptr,
    button: u32,
) {
    unsafe {
        let buffer_storage = std::pin::pin!(Storage::<32>::new(None));
        let buffer = buffer_storage.zeroed();
        ffi::sprintf_2(buffer, c_text(c"mouse%d"), button);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::input_set_binding_value(
                this,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, binding_category);
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, binding);
                }),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, buffer);
                }),
            );
        }
    }
}

// Input::SetMouseBindingValue
pub(crate) unsafe extern "C" fn input_set_mouse_binding_value_2(
    this: Ptr,
    binding_category: Ptr,
    binding: Ptr,
    text: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::input_set_binding_value(
                this,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, binding_category);
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, binding);
                }),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, view::characters(text).first);
                }),
            );
        }
    }
}

// Input::SetControllerBindingValue
pub(crate) unsafe extern "C" fn input_set_controller_binding_value(
    this: Ptr,
    binding_category: Ptr,
    binding: Ptr,
    input: u32,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::input_set_binding_value(
                this,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, binding_category);
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, binding);
                }),
                tmp_3.create(|dst| {
                    ffi::string_from_controller_input(dst, input);
                }),
            );
        }
    }
}

// Input::HandleMouseButtonDown
pub(crate) unsafe extern "C" fn input_handle_mouse_button_down(
    this: Ptr,
    sdl_button_index: i32,
    _clicks: i32,
) {
    unsafe {
        ffi::mouse_mouse_down_event(this.add(INPUT_MOUSE), sdl_button_index);
    }
}

// Input::HandleMouseButtonUp
pub(crate) unsafe extern "C" fn input_handle_mouse_button_up(this: Ptr, sdl_button_index: i32) {
    unsafe {
        ffi::mouse_mouse_up_event(this.add(INPUT_MOUSE), sdl_button_index);
    }
}

// Input::GetController
pub(crate) unsafe extern "C" fn input_get_controller(this: Ptr, id: i32) -> Ptr {
    unsafe {
        if (id >= 0i32)
            && ((id as u64) < view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).len())
        {
            view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).get(id as u64)
        } else {
            NULL
        }
    }
}

// Input::ProcessControllers
pub(crate) unsafe extern "C" fn input_process_controllers(this: Ptr, timestep: f32) {
    unsafe {
        let _p973 = crate::graphics::frame_timers::zone(c"ProcessControllers");
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).len() {
                {
                    ffi::input_process_controller(this, i as i32, timestep);
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// Input::UpdateKeyboardFocus
pub(crate) unsafe extern "C" fn input_update_keyboard_focus(this: Ptr) {
    unsafe {
        let mut mask: u32 = 0u32;
        if mask == 0u32 {
            mask = KIMF_ANY;
        }
        ffi::keyboard_set_mode(this.add(INPUT_KEYBOARD), mask);
    }
}

// Input::AssignLocalJoysticks
pub(crate) unsafe extern "C" fn input_assign_local_joysticks(this: Ptr, reset: bool) {
    unsafe {
        let local_slots: u32 =
            view::elements::<4>(this.add(INPUT_LOCAL_PLAYER_INPUTS)).len() as u32;
        let assigned_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
        let assigned = assigned_storage.create(|dst| {
            ffi::init_set_3(dst);
        });
        // Offline single player accepts any pad. Online device claims belong to
        // the lobby: hotplug must not temporarily give an unknown pad P1's input.
        {
            let range1: Ptr = this.add(INPUT_OPEN_JOYSTICKS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_2(dst, range1);
            });
            while ffi::std_different_2(begin1, end1) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let js: Ptr = ffi::reference_counter_get(entry.add(PAIR_SECOND));
                        let previous_value: i32 =
                            *js.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>();
                        if (local_slots == (1i32 as u32))
                            && !(*this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>())
                        {
                            *js.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>() = 0i32;
                        } else {
                            if {
                                let tmp = std::pin::pin!(Storage::<16>::new(None));
                                ((!(*this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>())
                                    && reset)
                                    || (ffi::input_local_player_index_for_input_id(
                                        this,
                                        *js.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>(),
                                    ) < 0i32))
                                    || !(*((tmp.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            assigned,
                                            js.add(JOYSTICK_STRUCT_PLAYER_INPUT),
                                        );
                                    }))
                                    .add(PAIR_SECOND_9))
                                    .cast::<bool>())
                            } {
                                *js.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>() =
                                    1i32.wrapping_neg();
                            }
                        }
                        if previous_value != *js.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>() {
                            ffi::map_clear(
                                js.add(JOYSTICK_STRUCT_JOYSTICK).add(JOYSTICK_BUTTONS_DOWN),
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        if (local_slots > (1i32 as u32))
            && !(*this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>())
        {
            let mut next: u32 = (if reset
                && (ffi::map_size(this.add(INPUT_OPEN_JOYSTICKS)) >= (local_slots as u64))
            {
                0i32
            } else {
                1i32
            }) as u32;
            {
                let range2: Ptr = this.add(INPUT_OPEN_JOYSTICKS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end_2(dst, range2);
                });
                while ffi::std_different_2(begin2, end2) {
                    'body_2: {
                        let entry_2: Ptr = ffi::rb_tree_iterator_star(begin2);
                        {
                            let js_2: Ptr = ffi::reference_counter_get(entry_2.add(PAIR_SECOND));
                            if *js_2.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>() >= 0i32 {
                                break 'body_2;
                            }
                            while {
                                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                                (next < local_slots)
                                    && (ffi::set_count_2(
                                        assigned,
                                        tmp_2.put(ffi::input_get_local_player_input_id(this, next)),
                                    ) != 0u64)
                            } {
                                next = next.wrapping_add(1u32);
                            }
                            if next < local_slots {
                                *js_2.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>() =
                                    ffi::input_get_local_player_input_id(this, {
                                        let previous = next;
                                        next = next.wrapping_add(1u32);
                                        previous
                                    });
                            } else {
                                if {
                                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                                    !(ffi::set_count_2(assigned, tmp_3.put(0i32)) != 0u64)
                                } {
                                    *js_2.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>() = 0i32;
                                }
                            }
                            if *js_2.add(JOYSTICK_STRUCT_PLAYER_INPUT).cast::<i32>() >= 0i32 {
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_4.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            assigned,
                                            js_2.add(JOYSTICK_STRUCT_PLAYER_INPUT),
                                        );
                                    });
                                }
                            }
                            ffi::map_clear(
                                js_2.add(JOYSTICK_STRUCT_JOYSTICK)
                                    .add(JOYSTICK_BUTTONS_DOWN),
                            );
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2);
                }
            }
        }
        ffi::input_update_gamepad_look_sensitivity(this);
        ffi::input_update_gamepad_deadzone(this);
        ffi::input_process_bindings(this);
        *this.add(INPUT_JOYSTICK_ASSIGNMENT_DIRTY).cast::<bool>() = false;
    }
}

// Input::GetLocalPlayerInputID
pub(crate) unsafe extern "C" fn input_get_local_player_input_id(
    this: Ptr,
    local_index: u32,
) -> i32 {
    unsafe {
        if (local_index as u64) < view::elements::<4>(this.add(INPUT_LOCAL_PLAYER_INPUTS)).len() {
            *(view::elements::<4>(this.add(INPUT_LOCAL_PLAYER_INPUTS)).get(local_index as u64))
                .cast::<i32>()
        } else {
            1i32.wrapping_neg()
        }
    }
}

// Input::LocalPlayerIndexForInputID
pub(crate) unsafe extern "C" fn input_local_player_index_for_input_id(
    this: Ptr,
    input_id: i32,
) -> i32 {
    // Seat order differs from device ID after a player leaves. Only
    // the first matching local seat can own input from this controller.
    unsafe {
        let seats = view::elements::<4>(this.add(INPUT_LOCAL_PLAYER_INPUTS));
        (0..seats.len())
            .find(|&i| seats.get(i).cast::<i32>().read() == input_id)
            .map_or(-1, |i| i as i32)
    }
}

pub(crate) unsafe fn dispose_joystick(this: Ptr) {
    unsafe {
        super::joystick::destroy(this.add(JOYSTICK_STRUCT_JOYSTICK));
        view::owners::free(this.add(JOYSTICK_STRUCT_GAMEPAD_BIND));
    }
}

// Input::BindLocalJoystick
pub(crate) unsafe extern "C" fn input_bind_local_joystick(
    this: Ptr,
    mut instance_id: i32,
    local_index: i32,
) {
    unsafe {
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::map_find(
                dst,
                this.add(INPUT_OPEN_JOYSTICKS),
                (&raw mut instance_id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                found,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(INPUT_OPEN_JOYSTICKS));
                }),
            )
        } {
            return;
        }
        let input_id: i32 = if local_index < 0i32 {
            1i32.wrapping_neg()
        } else {
            ffi::input_get_local_player_input_id(this, local_index as u32)
        };
        if *((ffi::reference_counter_get(ffi::rb_tree_iterator_get(found).add(PAIR_SECOND)))
            .add(JOYSTICK_STRUCT_PLAYER_INPUT))
        .cast::<i32>()
            == input_id
        {
            return;
        }
        *((ffi::reference_counter_get(ffi::rb_tree_iterator_get(found).add(PAIR_SECOND)))
            .add(JOYSTICK_STRUCT_PLAYER_INPUT))
        .cast::<i32>() = input_id;
        ffi::map_clear(
            ((ffi::reference_counter_get(ffi::rb_tree_iterator_get(found).add(PAIR_SECOND)))
                .add(JOYSTICK_STRUCT_JOYSTICK))
            .add(JOYSTICK_BUTTONS_DOWN),
        );
        ffi::input_process_bindings(this);
        ffi::input_update_gamepad_look_sensitivity(this);
        ffi::input_update_gamepad_deadzone(this);
    }
}

// Input::BindLocalKeyboard
pub(crate) unsafe extern "C" fn input_bind_local_keyboard(this: Ptr, local_index: i32) {
    unsafe {
        *this.add(INPUT_KEYBOARD_LOCAL_PLAYER).cast::<i32>() = if (local_index >= 0i32)
            && ((local_index as u64)
                < view::elements::<4>(this.add(INPUT_LOCAL_PLAYER_INPUTS)).len())
        {
            local_index
        } else {
            1i32.wrapping_neg()
        };
        *this.add(INPUT_MOUSE).add(MOUSE_DELTA).cast::<i32>() = {
            let place = this.add(INPUT_MOUSE).add(MOUSE_DELTA).wrapping_add(4);
            *place.cast::<i32>() = 0i32;
            *place.cast::<i32>()
        };
    }
}

// Input::RemoveLocalPlayerInput
pub(crate) unsafe extern "C" fn input_remove_local_player_input(this: Ptr, local_index: u32) {
    unsafe {
        let count: u32 = view::elements::<4>(this.add(INPUT_LOCAL_PLAYER_INPUTS)).len() as u32;
        if (count <= (1i32 as u32)) || (local_index >= count) {
            return;
        }
        let saved_config_storage = std::pin::pin!(Storage::<168>::new(Some(ffi::drop_config)));
        let saved_config = saved_config_storage.create(|dst| {
            ffi::init_config(dst, ffi::global_config());
        });
        let prefix_storage = std::pin::pin!(Storage::<1>::new(None));
        let prefix = prefix_storage.create(|dst| {
            {
                zero_bytes(dst, 1);
            };
        });
        let is_profile_storage = std::pin::pin!(Storage::<1>::new(None));
        let is_profile = is_profile_storage.create(|dst| {
            {
                zero_bytes(dst, 1);
            };
        });
        {
            let mut index: u32 = local_index;
            while index < count {
                {
                    let target_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let target = target_storage.create(|dst| {
                        input_remove_local_player_input_prefix(dst, prefix, index);
                    });
                    let source_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let source = source_storage.create(|dst| {
                        input_remove_local_player_input_prefix(
                            dst,
                            prefix,
                            index.wrapping_add(1i32 as u32),
                        );
                    });
                    {
                        let it_storage = std::pin::pin!(Storage::<8>::new(None));
                        let it = it_storage.create(|dst| {
                            ffi::map_begin_9(dst, ffi::global_config().add(CONFIG_MAP));
                        });
                        while {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_11(
                                it,
                                tmp.create(|dst| {
                                    ffi::map_end_11(dst, ffi::global_config().add(CONFIG_MAP));
                                }),
                            )
                        } {
                            if input_remove_local_player_input_is_profile(
                                is_profile,
                                ffi::rb_tree_iterator_get_7(it).add(PAIR_FIRST_7),
                                target,
                            ) {
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::rb_tree_iterator_assign_2(
                                        it,
                                        tmp_3.create(|dst| {
                                            ffi::map_erase_3(
                                                dst,
                                                ffi::global_config().add(CONFIG_MAP),
                                                tmp_2.create(|dst| {
                                                    copy_bytes(it, dst, 8);
                                                }),
                                            );
                                        }),
                                    );
                                }
                            } else {
                                ffi::rb_tree_iterator_next_8(it);
                            }
                        }
                    }
                    ffi::map_erase_4(this.add(INPUT_BINDINGS), target);
                    if index.wrapping_add(1i32 as u32) < count {
                        {
                            let range3: Ptr = saved_config.add(CONFIG_MAP);
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                ffi::map_begin_10(dst, range3);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                ffi::map_end_12(dst, range3);
                            });
                            while ffi::std_different_12(begin3, end3) {
                                {
                                    let entry: Ptr = ffi::rb_tree_const_iterator_star_4(begin3);
                                    {
                                        if input_remove_local_player_input_is_profile(
                                            is_profile,
                                            entry.add(PAIR_FIRST_7),
                                            source,
                                        ) {
                                            {
                                                let tmp_4 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_5 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::config_val_assign(
                                                    ffi::map_at_11(
                                                        ffi::global_config().add(CONFIG_MAP),
                                                        tmp_5.create(|dst| {
                                                            ffi::std_add_5(
                                                                dst,
                                                                target,
                                                                tmp_4.create(|dst| {
                                                                    ffi::basic_string_substr(
                                                                        dst,
                                                                        entry.add(PAIR_FIRST_7),
                                                                        view::characters(source)
                                                                            .len(),
                                                                    );
                                                                }),
                                                            );
                                                        }),
                                                    ),
                                                    entry.add(PAIR_SECOND_10),
                                                );
                                            }
                                        }
                                    }
                                }
                                ffi::rb_tree_const_iterator_next_4(begin3);
                            }
                        }
                    }
                }
                index = index.wrapping_add(1u32);
            }
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            tmp_9.create(|dst| {
                ffi::vector_erase(
                    dst,
                    this.add(INPUT_LOCAL_PLAYER_INPUTS),
                    tmp_8.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_7.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::cursor(tmp_6.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(
                                                this.add(INPUT_LOCAL_PLAYER_INPUTS),
                                            )
                                            .first,
                                        );
                                    }))
                                    .wrapping_offset(
                                        ((local_index as i64) as isize).wrapping_mul(4),
                                    ),
                                );
                            }),
                        );
                    }),
                );
            });
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
            let range1: Ptr = tmp_11.create(|dst| {
                {
                    let items = tmp_10.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(0).cast::<Ptr>() = c_text(c"controller_menu_owner");
                            *dst.add(8).cast::<Ptr>() = c_text(c"menu_player_config");
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 2;
                };
            });
            let mut begin1: Ptr = ffi::initializer_list_begin(range1);
            let end1: Ptr = ffi::initializer_list_end(range1);
            while begin1 != end1 {
                'body_4: {
                    let key_value: Ptr = *begin1.cast::<Ptr>();
                    {
                        let owner_storage = std::pin::pin!(Storage::<8>::new(None));
                        let owner = {
                            let tmp_12 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            owner_storage.create(|dst| {
                                ffi::map_find_6(
                                    dst,
                                    ffi::global_config().add(CONFIG_MAP),
                                    tmp_12.create(|dst| {
                                        ffi::init_basic_string(dst, key_value);
                                    }),
                                );
                            })
                        };
                        if {
                            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_equal_2(
                                owner,
                                tmp_13.create(|dst| {
                                    ffi::map_end_11(dst, ffi::global_config().add(CONFIG_MAP));
                                }),
                            )
                        } {
                            break 'body_4;
                        }
                        let previous_value: i32 = ffi::string_variant_to_number_3(
                            ffi::rb_tree_iterator_get_7(owner)
                                .add(PAIR_SECOND_10)
                                .add(CONFIG_VAL_DATA),
                        );
                        if previous_value > (local_index as i32) {
                            ffi::string_variant_assign_2(
                                ffi::rb_tree_iterator_get_7(owner)
                                    .add(PAIR_SECOND_10)
                                    .add(CONFIG_VAL_DATA),
                                previous_value.wrapping_sub(1i32),
                            );
                        } else {
                            if previous_value == (local_index as i32) {
                                ffi::string_variant_assign_2(
                                    ffi::rb_tree_iterator_get_7(owner)
                                        .add(PAIR_SECOND_10)
                                        .add(CONFIG_VAL_DATA),
                                    0i32,
                                );
                            }
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
        if *this.add(INPUT_KEYBOARD_LOCAL_PLAYER).cast::<i32>() == (local_index as i32) {
            *this.add(INPUT_KEYBOARD_LOCAL_PLAYER).cast::<i32>() = 1i32.wrapping_neg();
        } else {
            if *this.add(INPUT_KEYBOARD_LOCAL_PLAYER).cast::<i32>() > (local_index as i32) {
                {
                    let place = this.add(INPUT_KEYBOARD_LOCAL_PLAYER);
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                };
            }
        }
        ffi::input_set_up_for_x_players_2(this, count.wrapping_sub(1i32 as u32), true);
        ffi::input_set_from_config(this, ffi::global_config());
    }
}
pub(crate) unsafe extern "C" fn input_remove_local_player_input_prefix(
    output: Ptr,
    _environment: Ptr,
    index: u32,
) -> Ptr {
    unsafe {
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_add(
                    output,
                    c_text(c"gamepad_"),
                    tmp.create(|dst| {
                        ffi::std_to_string_2(dst, index);
                    }),
                );
                output
            }
        }
    }
}
pub(crate) unsafe extern "C" fn input_remove_local_player_input_is_profile(
    _environment: Ptr,
    key_value: Ptr,
    start: Ptr,
) -> bool {
    unsafe {
        {
            ((ffi::basic_string_compare_2(
                key_value,
                0i32 as u64,
                view::characters(start).len(),
                start,
            ) == 0i32)
                && (view::characters(key_value).len() > view::characters(start).len()))
                && (((*(view::characters(key_value).get(view::characters(start).len())).cast::<i8>()
                    as i32)
                    == (95i8 as i32))
                    || ((*(view::characters(key_value).get(view::characters(start).len()))
                        .cast::<i8>() as i32)
                        == (91i8 as i32)))
        }
    }
}

// Input::SetUpForXPlayers
pub(crate) unsafe extern "C" fn input_set_up_for_x_players(
    this: Ptr,
    num_players: u32,
    preserve_remote: bool,
) {
    unsafe {
        let changed: bool = (*this.add(INPUT_NUM_PLAYERS).cast::<u32>() != num_players)
            || ((*this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>() as i32)
                != (preserve_remote as i32));
        if !changed && !(*this.add(INPUT_JOYSTICK_ASSIGNMENT_DIRTY).cast::<bool>()) {
            return;
        }
        let first_split: bool = (*this.add(INPUT_NUM_PLAYERS).cast::<u32>() <= (1i32 as u32))
            && (num_players > (1i32 as u32));
        *this.add(INPUT_NUM_PLAYERS).cast::<u32>() = num_players;
        *this.add(INPUT_PRESERVE_REMOTE_INPUTS).cast::<bool>() = preserve_remote;
        if !preserve_remote {
            *this.add(INPUT_KEYBOARD_LOCAL_PLAYER).cast::<i32>() = 0i32;
        }
        // Slot zero also drives menus when no level is loaded. Retain the original
        // four reserved slots so the standalone online controller IDs stay stable.
        let local_slots: u32 = { crate::math::scalar::maximum::<u32>(1u32, num_players) };
        if view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).len() < (local_slots as u64) {
            ffi::vector_resize(this.add(INPUT_PLAYER_INPUTS), local_slots as u64);
        }
        let local_ids_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let local_ids = local_ids_storage.create(|dst| {
            ffi::init_vector_5(dst);
        });
        ffi::vector_reserve(local_ids, local_slots as u64);
        {
            let mut i: u32 = 0i32 as u32;
            while i < local_slots {
                {
                    let mut id: i32 = if !preserve_remote
                        || ((i as u64)
                            >= view::elements::<4>(this.add(INPUT_LOCAL_PLAYER_INPUTS)).len())
                    {
                        i as i32
                    } else {
                        *(view::elements::<4>(this.add(INPUT_LOCAL_PLAYER_INPUTS)).get(i as u64))
                            .cast::<i32>()
                    };
                    if {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        preserve_remote
                            && (((id < 0i32)
                                || *((view::elements::<104>(this.add(INPUT_PLAYER_INPUTS))
                                    .get(id as u64))
                                .add(PLAYER_INPUT_REMOTE_CONTROLLED))
                                .cast::<bool>())
                                || (view::cursor(tmp_4.create(|dst| {
                                    ffi::std_find_2(
                                        dst,
                                        tmp_2.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(local_ids).first,
                                            );
                                        }),
                                        tmp_3.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(local_ids).last,
                                            );
                                        }),
                                        (&raw mut id).cast::<u8>(),
                                    );
                                })) != view::cursor(tmp_5.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(local_ids).last);
                                }))))
                    } {
                        id = view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).len() as i32;
                        ffi::vector_emplace_back(this.add(INPUT_PLAYER_INPUTS));
                    }
                    ffi::vector_push_back_2(local_ids, (&raw mut id).cast::<u8>());
                }
                i = i.wrapping_add(1u32);
            }
        }
        ffi::vector_swap(this.add(INPUT_LOCAL_PLAYER_INPUTS), local_ids);
        {
            let mut i_2: u64 = 0i32 as u64;
            while i_2 < view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).len() {
                {
                    let control: Ptr =
                        view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).get(i_2);
                    if ffi::input_local_player_index_for_input_id(this, i_2 as i32) >= 0i32 {
                        // Offline can follow an online session, whose remote slots are no
                        // longer in use. Online only requests one local slot.
                        if *control.add(PLAYER_INPUT_REMOTE_CONTROLLED).cast::<bool>()
                            || !(*control.add(PLAYER_INPUT_ENABLED).cast::<bool>())
                        {
                            ffi::map_clear_2(control.add(PLAYER_INPUT_KEY_DOWN));
                        }
                        *control.add(PLAYER_INPUT_REMOTE_CONTROLLED).cast::<bool>() = false;
                        *control.add(PLAYER_INPUT_ENABLED).cast::<bool>() = true;
                    } else {
                        if !(*control.add(PLAYER_INPUT_REMOTE_CONTROLLED).cast::<bool>()) {
                            *control.add(PLAYER_INPUT_ENABLED).cast::<bool>() = false;
                            ffi::map_clear_2(control.add(PLAYER_INPUT_KEY_DOWN));
                            {
                                let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::map_erase_5(
                                    this.add(INPUT_INJECTED_PLAYER_KEYS),
                                    tmp_6.put(i_2 as i32),
                                );
                            }
                            {
                                let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::map_erase_6(
                                    this.add(INPUT_INJECTED_PLAYER_LOOK),
                                    tmp_7.put(i_2 as i32),
                                );
                            }
                        }
                    }
                }
                i_2 = i_2.wrapping_add(1u64);
            }
        }
        {
            let mut i_3: u32 = 0i32 as u32;
            while i_3 < crate::math::scalar::maximum::<u32>(4u32, local_slots) {
                {
                    {
                        let tmp_9 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_10 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::complete_gamepad_bindings(
                            tmp_10.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c"gamepad_"),
                                    tmp_9.create(|dst| {
                                        ffi::std_to_string_2(dst, i_3);
                                    }),
                                );
                            }),
                            this.add(INPUT_BINDINGS),
                        );
                    }
                }
                i_3 = i_3.wrapping_add(1u32);
            }
        }
        ffi::input_assign_local_joysticks(this, first_split);
    }
}

// Input::RequestQuit
pub(crate) unsafe extern "C" fn input_request_quit(this: Ptr) {
    unsafe {
        *this.add(INPUT_QUIT_REQUESTED).cast::<bool>() = true;
    }
}

// Input::WasQuitRequested
pub(crate) unsafe extern "C" fn input_was_quit_requested(this: Ptr) -> bool {
    unsafe { *this.add(INPUT_QUIT_REQUESTED).cast::<bool>() }
}

// CheckBinding
pub(crate) unsafe extern "C" fn check_binding(iter: Ptr, type_value: Ptr, bind_map: Ptr) {
    unsafe {
        let find_str_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let find_str = find_str_storage.create(|dst| {
            ffi::std_add_2(dst, type_value, c_text(c"["));
        });
        let mut start: u64 = ffi::basic_string_find(
            ffi::rb_tree_const_iterator_get_2(iter).add(PAIR_FIRST_7),
            find_str,
            0i32 as u64,
        );
        if start != 18446744073709551615u64 {
            let end: u64 = ffi::basic_string_find_2(
                ffi::rb_tree_const_iterator_get_2(iter).add(PAIR_FIRST_7),
                c_text(c"]"),
                0i32 as u64,
            );
            start = start.wrapping_add(view::characters(find_str).len());
            let label_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let label = label_storage.create(|dst| {
                ffi::basic_string_substr_2(
                    dst,
                    ffi::rb_tree_const_iterator_get_2(iter).add(PAIR_FIRST_7),
                    start,
                    end.wrapping_sub(start),
                );
            });
            let binding_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let binding = binding_storage.create(|dst| {
                ffi::string_variant_str(
                    dst,
                    ffi::rb_tree_const_iterator_get_2(iter)
                        .add(PAIR_SECOND_10)
                        .add(CONFIG_VAL_DATA),
                );
            });
            ffi::basic_string_assign_2(
                ffi::map_at_10(ffi::map_at_9(bind_map, type_value), label),
                binding,
            );
        }
    }
}

// CompleteGamepadBindings
pub(crate) unsafe extern "C" fn complete_gamepad_bindings(type_value: Ptr, bind_map: Ptr) {
    unsafe {
        let gamepad: Ptr = ffi::map_at_9(bind_map, type_value);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let range1: Ptr = ffi::map_at_2(
                bind_map,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"gamepad"));
                }),
            );
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_6(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_8(dst, range1);
            });
            while ffi::std_different_8(begin1, end1) {
                {
                    let iter: Ptr = ffi::rb_tree_iterator_star_3(begin1);
                    {
                        let gamepad_iter_storage = std::pin::pin!(Storage::<8>::new(None));
                        let gamepad_iter = gamepad_iter_storage.create(|dst| {
                            ffi::map_find_4(dst, gamepad, iter.add(PAIR_FIRST_5));
                        });
                        if {
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_equal_3(
                                gamepad_iter,
                                tmp_2.create(|dst| {
                                    ffi::map_end_8(dst, gamepad);
                                }),
                            )
                        } {
                            ffi::basic_string_assign_2(
                                ffi::map_at_10(gamepad, iter.add(PAIR_FIRST_5)),
                                iter.add(PAIR_SECOND_7),
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next_4(begin1);
            }
        }
        let buffer_storage = std::pin::pin!(Storage::<128>::new(None));
        let buffer = buffer_storage.zeroed();
        ffi::format_string(
            buffer,
            128i32,
            c_text(c"%s_deadzone"),
            view::characters(type_value).first,
        );
        if {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::config_has_key(ffi::global_config(), buffer))
                || view::characters(ffi::string_variant_raw(ffi::config_at(
                    ffi::global_config(),
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, buffer);
                    }),
                )))
                .is_empty()
        } {
            if {
                !(view::characters(ffi::string_variant_raw(
                    crate::internal::config::lookup::global_value("gamepad_deadzone"),
                ))
                .is_empty())
            } {
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::string_variant_assign_3(
                        ffi::config_get_ref(
                            ffi::global_config(),
                            tmp_5.create(|dst| {
                                ffi::init_basic_string(dst, buffer);
                            }),
                        ),
                        crate::internal::config::lookup::global_value("gamepad_deadzone"),
                    );
                }
            }
        }
        ffi::format_string(
            buffer,
            128i32,
            c_text(c"%s_look_sensitivity"),
            view::characters(type_value).first,
        );
        if {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (!(ffi::config_has_key(ffi::global_config(), buffer))
                || view::characters(ffi::string_variant_raw(ffi::config_at(
                    ffi::global_config(),
                    tmp_7.create(|dst| {
                        ffi::init_basic_string(dst, buffer);
                    }),
                )))
                .is_empty())
                || (ffi::string_variant_to_number(ffi::config_at(
                    ffi::global_config(),
                    tmp_8.create(|dst| {
                        ffi::init_basic_string(dst, buffer);
                    }),
                )) <= 0.0f32)
        } {
            let inherited: f32 =
                { crate::internal::config::lookup::float("gamepad_look_sensitivity") };
            if inherited > 0.0f32 {
                {
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::string_variant_assign_4(
                        ffi::config_get_ref(
                            ffi::global_config(),
                            tmp_10.create(|dst| {
                                ffi::init_basic_string(dst, buffer);
                            }),
                        ),
                        inherited,
                    );
                }
            }
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_12 = std::pin::pin!(Storage::<16>::new(None));
            let range1_2: Ptr = tmp_12.create(|dst| {
                {
                    let items = tmp_11.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(0).cast::<Ptr>() = c_text(c"x");
                            *dst.add(8).cast::<Ptr>() = c_text(c"y");
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 2;
                };
            });
            let mut begin1_2: Ptr = ffi::initializer_list_begin(range1_2);
            let end1_2: Ptr = ffi::initializer_list_end(range1_2);
            while begin1_2 != end1_2 {
                {
                    let axis: Ptr = *begin1_2.cast::<Ptr>();
                    {
                        let key_value_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let key_value = {
                            let tmp_13 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_14 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            key_value_storage.create(|dst| {
                                ffi::std_add_4(
                                    dst,
                                    tmp_14.create(|dst| {
                                        ffi::std_add_4(
                                            dst,
                                            tmp_13.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    type_value,
                                                    c_text(c"_invert_"),
                                                );
                                            }),
                                            axis,
                                        );
                                    }),
                                    c_text(c"_look"),
                                );
                            })
                        };
                        if !(ffi::config_has_key_2(ffi::global_config(), key_value)) {
                            {
                                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::string_variant_assign_5(
                                    ffi::config_get_ref(
                                        ffi::global_config(),
                                        tmp_15.create(|dst| {
                                            ffi::init_basic_string_2(dst, key_value);
                                        }),
                                    ),
                                    false,
                                );
                            }
                        }
                    }
                }
                begin1_2 = begin1_2.wrapping_offset((1i32 as isize) * 8);
            }
        }
    }
}

// Input::SetFromConfig
pub(crate) unsafe extern "C" fn input_set_from_config(this: Ptr, config: Ptr) {
    unsafe {
        ffi::map_clear_3(this.add(INPUT_BINDINGS));
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::map_begin_10(dst, config.add(CONFIG_MAP));
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_12(
                    iter,
                    tmp.create(|dst| {
                        ffi::map_end_12(dst, config.add(CONFIG_MAP));
                    }),
                )
            } {
                {
                    {
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::check_binding(
                            iter,
                            tmp_2.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"key"));
                            }),
                            this.add(INPUT_BINDINGS),
                        );
                    }
                    {
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::check_binding(
                            iter,
                            tmp_3.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"gamepad"));
                            }),
                            this.add(INPUT_BINDINGS),
                        );
                    }
                    let bracket: u64 = ffi::basic_string_find_3(
                        ffi::rb_tree_const_iterator_get_2(iter).add(PAIR_FIRST_7),
                        91i8,
                    );
                    if bracket != 18446744073709551615u64 {
                        let category_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let category = category_storage.create(|dst| {
                            ffi::basic_string_substr_2(
                                dst,
                                ffi::rb_tree_const_iterator_get_2(iter).add(PAIR_FIRST_7),
                                0i32 as u64,
                                bracket,
                            );
                        });
                        if ffi::anonymous_namespace_is_player_gamepad_category(category) {
                            ffi::check_binding(iter, category, this.add(INPUT_BINDINGS));
                        }
                    }
                    {
                        let tmp_4 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::check_binding(
                            iter,
                            tmp_4.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"controller"));
                            }),
                            this.add(INPUT_BINDINGS),
                        );
                    }
                    {
                        let tmp_5 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::check_binding(
                            iter,
                            tmp_5.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"bind"));
                            }),
                            this.add(INPUT_BINDINGS),
                        );
                    }
                    {
                        let tmp_6 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::check_binding(
                            iter,
                            tmp_6.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"bind_win"));
                            }),
                            this.add(INPUT_BINDINGS),
                        );
                    }
                    {
                        let tmp_7 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::check_binding(
                            iter,
                            tmp_7.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"bind_unix"));
                            }),
                            this.add(INPUT_BINDINGS),
                        );
                    }
                }
                ffi::rb_tree_const_iterator_next_4(iter);
            }
        }
        {
            let mut i: u32 = 0i32 as u32;
            while {
                i < crate::math::scalar::maximum::<u32>(
                    4u32,
                    (this.add(INPUT_NUM_PLAYERS)).cast::<u32>().read(),
                )
            } {
                {
                    {
                        let tmp_9 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_10 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::complete_gamepad_bindings(
                            tmp_10.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c"gamepad_"),
                                    tmp_9.create(|dst| {
                                        ffi::std_to_string_2(dst, i);
                                    }),
                                );
                            }),
                            this.add(INPUT_BINDINGS),
                        );
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        {
            let range1: Ptr = this.add(INPUT_BINDINGS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_7(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_9(dst, range1);
            });
            while ffi::std_different_9(begin1, end1) {
                {
                    let category_2: Ptr = ffi::rb_tree_iterator_star_4(begin1);
                    {
                        if ffi::anonymous_namespace_is_player_gamepad_category(
                            category_2.add(PAIR_FIRST_6),
                        ) {
                            ffi::complete_gamepad_bindings(
                                category_2.add(PAIR_FIRST_6),
                                this.add(INPUT_BINDINGS),
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next_7(begin1);
            }
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::input_use_raw_input(
                this,
                ffi::string_variant_to_number_2(ffi::config_at(
                    config,
                    tmp_11.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"use_raw_input"));
                    }),
                )),
            );
        }
        // Process hotkey bindings
        let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let binds: Ptr = ffi::map_at_2(
            this.add(INPUT_BINDINGS),
            tmp_12.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"bind"));
            }),
        );
        {
            let iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_2 = {
                let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                iter_2_storage.create(|dst| {
                    ffi::init_rb_tree_const_iterator(
                        dst,
                        tmp_13.create(|dst| {
                            ffi::map_begin_6(dst, binds);
                        }),
                    );
                })
            };
            while {
                let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_10(
                    iter_2,
                    tmp_15.create(|dst| {
                        ffi::init_rb_tree_const_iterator(
                            dst,
                            tmp_14.create(|dst| {
                                ffi::map_end_8(dst, binds);
                            }),
                        );
                    }),
                )
            } {
                {
                    {
                        let tmp_16 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_17 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::key_command_bind_string(
                            view::characters(tmp_17.create(|dst| {
                                ffi::std_add_3(
                                    dst,
                                    tmp_16.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            ffi::rb_tree_const_iterator_get(iter_2)
                                                .add(PAIR_SECOND_7),
                                            c_text(c": "),
                                        );
                                    }),
                                    ffi::rb_tree_const_iterator_get(iter_2).add(PAIR_FIRST_5),
                                );
                            }))
                            .first,
                        );
                    }
                }
                ffi::rb_tree_const_iterator_next_3(iter_2);
            }
        }
        let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let platform_binds: Ptr = ffi::map_at_2(
            this.add(INPUT_BINDINGS),
            tmp_18.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"bind_unix"));
            }),
        );
        {
            let iter_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_3 = {
                let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                iter_3_storage.create(|dst| {
                    ffi::init_rb_tree_const_iterator(
                        dst,
                        tmp_19.create(|dst| {
                            ffi::map_begin_6(dst, platform_binds);
                        }),
                    );
                })
            };
            while {
                let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_10(
                    iter_3,
                    tmp_21.create(|dst| {
                        ffi::init_rb_tree_const_iterator(
                            dst,
                            tmp_20.create(|dst| {
                                ffi::map_end_8(dst, platform_binds);
                            }),
                        );
                    }),
                )
            } {
                {
                    {
                        let tmp_22 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_23 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::key_command_bind_string(
                            view::characters(tmp_23.create(|dst| {
                                ffi::std_add_3(
                                    dst,
                                    tmp_22.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            ffi::rb_tree_const_iterator_get(iter_3)
                                                .add(PAIR_SECOND_7),
                                            c_text(c": "),
                                        );
                                    }),
                                    ffi::rb_tree_const_iterator_get(iter_3).add(PAIR_FIRST_5),
                                );
                            }))
                            .first,
                        );
                    }
                }
                ffi::rb_tree_const_iterator_next_3(iter_3);
            }
        }
        ffi::key_command_finalize_bindings();
        {
            let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(INPUT_MOUSE_SENSITIVITY).cast::<f32>() =
                ffi::string_variant_to_number(ffi::config_at(
                    config,
                    tmp_24.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"mouse_sensitivity"));
                    }),
                ));
        }
        ffi::input_update_gamepad_look_sensitivity(this);
        ffi::input_update_gamepad_deadzone(this);
        {
            let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::input_set_invert_x_mouse_look(
                this,
                ffi::string_variant_to_number_2(ffi::config_at(
                    config,
                    tmp_25.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"invert_x_mouse_look"));
                    }),
                )),
            );
        }
        {
            let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::input_set_invert_y_mouse_look(
                this,
                ffi::string_variant_to_number_2(ffi::config_at(
                    config,
                    tmp_26.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"invert_y_mouse_look"));
                    }),
                )),
            );
        }
        {
            let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(INPUT_DEBUG_KEYS).cast::<bool>() =
                ffi::string_variant_to_number_2(ffi::config_at(
                    config,
                    tmp_27.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"debug_keys"));
                    }),
                ));
        }
        if !(ffi::map_empty(this.add(INPUT_OPEN_JOYSTICKS))) {
            ffi::input_process_bindings(this);
        }
    }
}

// Input::ClearQuitRequested
pub(crate) unsafe extern "C" fn input_clear_quit_requested(this: Ptr) {
    unsafe {
        *this.add(INPUT_QUIT_REQUESTED).cast::<bool>() = false;
    }
}

// Input::PlayerOpenedMenu
pub(crate) unsafe extern "C" fn input_player_opened_menu(this: Ptr) -> i32 {
    unsafe {
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).len() {
                {
                    if {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        (*((view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).get(i))
                            .add(PLAYER_INPUT_ENABLED))
                        .cast::<bool>()
                            && !(*((view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).get(i))
                                .add(PLAYER_INPUT_REMOTE_CONTROLLED))
                            .cast::<bool>()))
                            && (*((ffi::map_at_7(
                                (view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).get(i))
                                    .add(PLAYER_INPUT_KEY_DOWN),
                                tmp.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"quit"));
                                }),
                            ))
                            .add(KEY_STATE_COUNT))
                            .cast::<i32>()
                                == 1i32)
                    } {
                        return i as i32;
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        1i32.wrapping_neg()
    }
}

// Input::AllowControllerInput
pub(crate) unsafe extern "C" fn input_allow_controller_input(this: Ptr, allow: bool) {
    unsafe {
        *this.add(INPUT_ALLOW_CONTROLLER_INPUT).cast::<bool>() = allow;
    }
}

// Input::AllocateRemotePlayerInput
pub(crate) unsafe extern "C" fn input_allocate_remote_player_input(this: Ptr) -> i32 {
    unsafe {
        let index: i32 = view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).len() as i32;
        {
            let tmp = std::pin::pin!(Storage::<104>::new(Some(ffi::drop_player_input)));
            ffi::vector_push_back_3(
                this.add(INPUT_PLAYER_INPUTS),
                tmp.create(|dst| {
                    ffi::init_player_input(dst);
                }),
            );
        }
        *((view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).get(index as u64))
            .add(PLAYER_INPUT_REMOTE_CONTROLLED))
        .cast::<bool>() = true;
        *((view::elements::<104>(this.add(INPUT_PLAYER_INPUTS)).get(index as u64))
            .add(PLAYER_INPUT_ENABLED))
        .cast::<bool>() = true;
        index
    }
}

// Input::HasKeyboardBinding
pub(crate) unsafe extern "C" fn input_has_keyboard_binding(
    this: Ptr,
    code: u32,
    debug_bindings_active: bool,
) -> bool {
    unsafe {
        let keys_storage = std::pin::pin!(Storage::<8>::new(None));
        let keys = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            keys_storage.create(|dst| {
                ffi::map_find_7(
                    dst,
                    this.add(INPUT_BINDINGS),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"key"));
                    }),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_4(
                keys,
                tmp_2.create(|dst| {
                    ffi::map_end_13(dst, this.add(INPUT_BINDINGS));
                }),
            )
        } {
            return false;
        }
        {
            let range1: Ptr = ffi::rb_tree_const_iterator_get_3(keys).add(PAIR_SECOND_8);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_8(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_10(dst, range1);
            });
            while ffi::std_different_10(begin1, end1) {
                'body_1: {
                    let binding: Ptr = ffi::rb_tree_const_iterator_star_3(begin1);
                    {
                        if !debug_bindings_active
                            && (ffi::basic_string_compare(
                                binding.add(PAIR_FIRST_5),
                                0i32 as u64,
                                6i32 as u64,
                                c_text(c"debug_"),
                            ) == 0i32)
                        {
                            break 'body_1;
                        }
                        if (ffi::string_to_sdl_scancode(binding.add(PAIR_SECOND_7)) as i32)
                            == (code as i32)
                        {
                            return true;
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next_3(begin1);
            }
        }
        false
    }
}

// Input::IsKeyDown
pub(crate) unsafe extern "C" fn input_is_key_down(this: Ptr, name: Ptr, filter: u32) -> bool {
    unsafe {
        if (ffi::strlen(name) <= (5i32 as u64))
            || (ffi::memcmp(name, c_text(c"mouse"), 5i32 as u64) != 0i32)
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::keyboard_is_scancode_down(
                    this.add(INPUT_KEYBOARD),
                    ffi::string_to_sdl_scancode(tmp.create(|dst| {
                        ffi::init_basic_string(dst, name);
                    })),
                    filter,
                )
            }
        } else {
            if ffi::strcmp(name, c_text(c"mousescrollup")) == 0i32 {
                *this.add(INPUT_MOUSE).add(MOUSE_WHEEL_DELTA_Y).cast::<i32>() > 0i32
            } else {
                if ffi::strcmp(name, c_text(c"mousescrolldown")) == 0i32 {
                    *this.add(INPUT_MOUSE).add(MOUSE_WHEEL_DELTA_Y).cast::<i32>() < 0i32
                } else {
                    if ffi::strcmp(name, c_text(c"mousescrollleft")) == 0i32 {
                        *this.add(INPUT_MOUSE).add(MOUSE_WHEEL_DELTA_X).cast::<i32>() < 0i32
                    } else {
                        if ffi::strcmp(name, c_text(c"mousescrollright")) == 0i32 {
                            *this.add(INPUT_MOUSE).add(MOUSE_WHEEL_DELTA_X).cast::<i32>() > 0i32
                        } else {
                            let button: i32 = ffi::atoi(name.wrapping_offset(5i32 as isize));
                            if (button >= 0i32) && (button < (NUM_BUTTONS as i32)) {
                                *(array_element::<4>(
                                    this.add(INPUT_MOUSE).add(MOUSE_MOUSE_DOWN),
                                    button as isize,
                                ))
                                .cast::<i32>()
                                    == (HELD as i32)
                            } else {
                                {
                                    crate::logging::Line::new(WARNING, b"__", b"input.cpp", 1300)
                                        .bytes(b"Unknown mouse button \x22")
                                        .c_string(name)
                                        .bytes(b"\x22")
                                        .newline();
                                }
                                false
                            }
                        }
                    }
                }
            }
        }
    }
}

// Input::IsControllerConnected
pub(crate) unsafe extern "C" fn input_is_controller_connected(this: Ptr) -> bool {
    unsafe { !(ffi::map_empty(this.add(INPUT_OPEN_JOYSTICKS))) }
}

// Input::GetOpenJoysticks
pub(crate) unsafe extern "C" fn input_get_open_joysticks(this: Ptr) -> Ptr {
    unsafe { this.add(INPUT_OPEN_JOYSTICKS) }
}

// Input::GetKeyboardInputs
pub(crate) unsafe extern "C" fn input_get_keyboard_inputs(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::keyboard_get_keyboard_inputs(output, this.add(INPUT_KEYBOARD));
        output
    }
}

// Input::GetMouseInputs
pub(crate) unsafe extern "C" fn input_get_mouse_inputs(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::mouse_get_mouse_inputs(output, this.add(INPUT_MOUSE));
        output
    }
}

// Input::GetJoystickInputs
pub(crate) unsafe extern "C" fn input_get_joystick_inputs(
    output: Ptr,
    this: Ptr,
    player_index: i32,
) -> Ptr {
    unsafe {
        let ret_inputs_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let ret_inputs = ret_inputs_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        let input_id: i32 = if player_index < 0i32 {
            1i32.wrapping_neg()
        } else {
            ffi::input_get_local_player_input_id(this, player_index as u32)
        };
        {
            let range1: Ptr = this.add(INPUT_OPEN_JOYSTICKS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_2(dst, range1);
            });
            while ffi::std_different_2(begin1, end1) {
                {
                    let open_joystick: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        if (input_id >= 0i32)
                            && (*((ffi::reference_counter_get(open_joystick.add(PAIR_SECOND)))
                                .add(JOYSTICK_STRUCT_PLAYER_INPUT))
                            .cast::<i32>()
                                == input_id)
                        {
                            let inputs_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                            let inputs = inputs_storage.create(|dst| {
                                ffi::joystick_get_joystick_inputs(
                                    dst,
                                    (ffi::reference_counter_get(open_joystick.add(PAIR_SECOND)))
                                        .add(JOYSTICK_STRUCT_JOYSTICK),
                                );
                            });
                            ffi::vector_reserve_2(
                                ret_inputs,
                                (view::elements::<12>(ret_inputs).len())
                                    .wrapping_add(view::elements::<12>(inputs).len()),
                            );
                            {
                                let range3: Ptr = inputs;
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<12>(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<12>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let input: Ptr = view::cursor(begin3);
                                        {
                                            ffi::vector_push_back_4(ret_inputs, input);
                                        }
                                    }
                                    view::advance_cursor(begin3, 12);
                                }
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        // Some insertion sort variant
        {
            let mut i: i32 = 1i32;
            while i < (view::elements::<12>(ret_inputs).len() as i32) {
                {
                    let curr_storage = std::pin::pin!(Storage::<12>::new(None));
                    let curr = curr_storage.create(|dst| {
                        copy_bytes(view::elements::<12>(ret_inputs).get(i as u64), dst, 12);
                    });
                    let mut j: i32 = i.wrapping_sub(1i32);
                    while (j >= 0i32)
                        && (*((view::elements::<12>(ret_inputs).get(j as u64))
                            .add(JOYSTICK_PRESS_S_ID))
                        .cast::<u32>()
                            > *curr.add(JOYSTICK_PRESS_S_ID).cast::<u32>())
                    {
                        {
                            ffi::joystick_press_assign(
                                view::elements::<12>(ret_inputs).get(j.wrapping_add(1i32) as u64),
                                view::elements::<12>(ret_inputs).get(j as u64),
                            );
                        }
                        j = j.wrapping_sub(1i32);
                    }
                    ffi::joystick_press_assign(
                        view::elements::<12>(ret_inputs).get(j.wrapping_add(1i32) as u64),
                        curr,
                    );
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::init_vector_7(output, ret_inputs);
        output
    }
}
