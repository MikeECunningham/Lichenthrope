// ABI storage, native library calls and class dispatch for UserInput/input.
// Game logic lives in ../src/user_input/input.rs.
#include "support.h"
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
#include "input.h"

#include <Graphics/graphics.h>
#include <Graphics/Cursor.h>

#include <UserInput/keyTranslator.h>
#include <UserInput/keycommands.h>
#include <Online/friendly_progression.h>

#include <Internal/config.h>
#include <Internal/timer.h>
#include <Internal/profiler.h>

#include <GUI/gui.h>
#include <Internal/file_descriptor.h>
#include <Logging/logdata.h>

#include <SDL.h>

#include <algorithm>
#include <cmath>
#include <set>
#include <cctype>

extern Timer ui_timer;

static void CompleteGamepadBindings(const std::string& type, BindMap& bind_map);

namespace {

}  // namespace


// Both regular input and events consumed by the UI pass through here.
// Releases and OS key repeat belong to the original gesture.

// Adapted from Source/UserInput/input.cpp, Copyright 2022 Wolfire Games LLC.
// Modified by Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0

namespace {
static_assert(sizeof(KeyState) == 12 && offsetof(KeyState, count) == 0 &&
              offsetof(KeyState, depth_count) == 4 && offsetof(KeyState, depth) == 8,
              "Update input.rs for this engine's KeyState layout");
static_assert(int(Input::MenuInputSource::Mouse) == 0 && int(Input::MenuInputSource::Keyboard) == 1 &&
              int(Input::MenuInputSource::Controller) == 2, "Menu source values changed");
static_assert(ControllerInput::X == 2 && ControllerInput::LB == 13 && ControllerInput::RB == 14 &&
              ControllerInput::L_STICK_X == 15 && ControllerInput::L_STICK_Y == 16 &&
              ControllerInput::R_STICK_X == 17 && ControllerInput::R_STICK_Y == 18 &&
              ControllerInput::L_TRIGGER == 19 && ControllerInput::R_TRIGGER == 20 &&
              ControllerInput::L_STICK_XN == 22 && ControllerInput::L_STICK_XP == 23 &&
              ControllerInput::L_STICK_YN == 24 && ControllerInput::L_STICK_YP == 25 &&
              ControllerInput::R_STICK_XN == 26 && ControllerInput::R_STICK_XP == 27 &&
              ControllerInput::R_STICK_YN == 28 && ControllerInput::R_STICK_YP == 29 &&
              ControllerInput::NONE == 30, "Controller input values changed");
}  // namespace

/*
 * Poll all KeyboardListeners, asking if they want to the exclusive input this frame.
 */

void CheckBinding(const Config::Map::const_iterator& iter, const std::string& type, BindMap& bind_map);

namespace { namespace check_JOYSTICK_STRUCT_GAMEPAD_BIND { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, gamepad_bind)==16, "Check JOYSTICK_STRUCT_GAMEPAD_BIND offset"); } }
namespace { namespace check_JOYSTICK_STRUCT_JOYSTICK { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, joystick)==40, "Check JOYSTICK_STRUCT_JOYSTICK offset"); } }
namespace { namespace check_SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE { using lc_type=SDL_GameControllerButtonBind; static_assert(__builtin_offsetof(lc_type, bindType)==0, "Check SDL_GAME_CONTROLLER_BUTTON_BIND_BIND_TYPE offset"); } }
namespace { namespace check_SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE { using lc_type=SDL_GameControllerButtonBind; static_assert(__builtin_offsetof(lc_type, value)==4, "Check SDL_GAME_CONTROLLER_BUTTON_BIND_VALUE offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const int, ReferenceCounter<Input::JoystickStruct>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_JOYSTICK_STRUCT_SDL_JOYSTICK { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, sdl_joystick)==0, "Check JOYSTICK_STRUCT_SDL_JOYSTICK offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const int, ReferenceCounter<Input::JoystickStruct>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_INPUT_LAST_CONTROLLER_EVENT_TIME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, last_controller_event_time)==4, "Check INPUT_LAST_CONTROLLER_EVENT_TIME offset"); } }
namespace { namespace check_INPUT_LAST_MOUSE_EVENT_TIME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, last_mouse_event_time)==8, "Check INPUT_LAST_MOUSE_EVENT_TIME offset"); } }
namespace { namespace check_INPUT_LAST_KEYBOARD_EVENT_TIME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, last_keyboard_event_time)==12, "Check INPUT_LAST_KEYBOARD_EVENT_TIME offset"); } }
namespace { namespace check_INPUT_IGNORE_MOUSE_FRAME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, ignore_mouse_frame)==16, "Check INPUT_IGNORE_MOUSE_FRAME offset"); } }
namespace { namespace check_INPUT_NUM_PLAYERS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, num_players_)==4408, "Check INPUT_NUM_PLAYERS offset"); } }
namespace { namespace check_INPUT_QUIT_REQUESTED { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, quit_requested_)==4584, "Check INPUT_QUIT_REQUESTED offset"); } }
namespace { namespace check_INPUT_ALLOW_CONTROLLER_INPUT { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, allow_controller_input_)==5560, "Check INPUT_ALLOW_CONTROLLER_INPUT offset"); } }
namespace { namespace check_INPUT_USE_CONTROLLER_INPUT { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, use_controller_input_)==5561, "Check INPUT_USE_CONTROLLER_INPUT offset"); } }
namespace { namespace check_INPUT_IN_FOCUS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, in_focus_)==5562, "Check INPUT_IN_FOCUS offset"); } }
namespace { namespace check_INPUT_GRAB_MOUSE { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, grab_mouse_)==5564, "Check INPUT_GRAB_MOUSE offset"); } }
namespace { namespace check_INPUT_INVERT_X_MOUSE_LOOK { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, invert_x_mouse_look_)==5565, "Check INPUT_INVERT_X_MOUSE_LOOK offset"); } }
namespace { namespace check_INPUT_INVERT_Y_MOUSE_LOOK { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, invert_y_mouse_look_)==5566, "Check INPUT_INVERT_Y_MOUSE_LOOK offset"); } }
namespace { namespace check_INPUT_USE_RAW_INPUT { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, use_raw_input)==5572, "Check INPUT_USE_RAW_INPUT offset"); } }
namespace { namespace check_INPUT_JOYSTICK_SEQUENCE_ID { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, joystick_sequence_id)==5576, "Check INPUT_JOYSTICK_SEQUENCE_ID offset"); } }
namespace { namespace check_INPUT_JOYSTICK_ASSIGNMENT_DIRTY { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, joystick_assignment_dirty_)==5580, "Check INPUT_JOYSTICK_ASSIGNMENT_DIRTY offset"); } }
namespace { namespace check_INPUT_PLAYER_INPUTS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, player_inputs_)==4560, "Check INPUT_PLAYER_INPUTS offset"); } }
namespace { namespace check_PLAYER_INPUT_ENABLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check PLAYER_INPUT_ENABLED offset"); } }
namespace { namespace check_INPUT_OPEN_JOYSTICKS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, open_joysticks_)==4592, "Check INPUT_OPEN_JOYSTICKS offset"); } }
namespace { namespace check_JOYSTICK_STRUCT_PLAYER_INPUT { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, player_input)==432, "Check JOYSTICK_STRUCT_PLAYER_INPUT offset"); } }
namespace { namespace check_JOYSTICK_LOOK_SENSITIVITY { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, look_sensitivity_)==200, "Check JOYSTICK_LOOK_SENSITIVITY offset"); } }
namespace { namespace check_JOYSTICK_DEADZONE { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, deadzone)==204, "Check JOYSTICK_DEADZONE offset"); } }
namespace { namespace check_INPUT_GRAB_REQUESTED { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, grab_requested_)==5563, "Check INPUT_GRAB_REQUESTED offset"); } }
namespace { namespace check_INPUT_CURSOR { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, cursor)==24, "Check INPUT_CURSOR offset"); } }
namespace { namespace check_SDL_EVENT_TYPE { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, type)==0, "Check SDL_EVENT_TYPE offset"); } }
namespace { namespace check_SDL_EVENT_MOTION { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, motion)==0, "Check SDL_EVENT_MOTION offset"); } }
namespace { namespace check_SDL_MOUSE_MOTION_EVENT_X { using lc_type=SDL_MouseMotionEvent; static_assert(__builtin_offsetof(lc_type, x)==20, "Check SDL_MOUSE_MOTION_EVENT_X offset"); } }
namespace { namespace check_INPUT_MOUSE { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, mouse_)==5248, "Check INPUT_MOUSE offset"); } }
namespace { namespace check_MOUSE_POS { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, pos_)==144, "Check MOUSE_POS offset"); } }
namespace { namespace check_SDL_MOUSE_MOTION_EVENT_Y { using lc_type=SDL_MouseMotionEvent; static_assert(__builtin_offsetof(lc_type, y)==24, "Check SDL_MOUSE_MOTION_EVENT_Y offset"); } }
namespace { namespace check_SDL_MOUSE_MOTION_EVENT_XREL { using lc_type=SDL_MouseMotionEvent; static_assert(__builtin_offsetof(lc_type, xrel)==28, "Check SDL_MOUSE_MOTION_EVENT_XREL offset"); } }
namespace { namespace check_SDL_MOUSE_MOTION_EVENT_YREL { using lc_type=SDL_MouseMotionEvent; static_assert(__builtin_offsetof(lc_type, yrel)==32, "Check SDL_MOUSE_MOTION_EVENT_YREL offset"); } }
namespace { namespace check_SDL_EVENT_WHEEL { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, wheel)==0, "Check SDL_EVENT_WHEEL offset"); } }
namespace { namespace check_SDL_MOUSE_WHEEL_EVENT_X { using lc_type=SDL_MouseWheelEvent; static_assert(__builtin_offsetof(lc_type, x)==16, "Check SDL_MOUSE_WHEEL_EVENT_X offset"); } }
namespace { namespace check_SDL_MOUSE_WHEEL_EVENT_Y { using lc_type=SDL_MouseWheelEvent; static_assert(__builtin_offsetof(lc_type, y)==20, "Check SDL_MOUSE_WHEEL_EVENT_Y offset"); } }
namespace { namespace check_SDL_EVENT_KEY { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, key)==0, "Check SDL_EVENT_KEY offset"); } }
namespace { namespace check_SDL_KEYBOARD_EVENT_REPEAT { using lc_type=SDL_KeyboardEvent; static_assert(__builtin_offsetof(lc_type, repeat)==13, "Check SDL_KEYBOARD_EVENT_REPEAT offset"); } }
namespace { namespace check_INPUT_MOUSE_KEYBOARD_MENU_ACTIVITY { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, mouse_keyboard_menu_activity_)==4392, "Check INPUT_MOUSE_KEYBOARD_MENU_ACTIVITY offset"); } }
namespace { namespace check_MENU_ACTIVITY_SOURCE { using lc_type=Input::MenuActivity; static_assert(__builtin_offsetof(lc_type, source)==0, "Check MENU_ACTIVITY_SOURCE offset"); } }
namespace { namespace check_INPUT_MENU_INPUT_SEQUENCE { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, menu_input_sequence_)==4384, "Check INPUT_MENU_INPUT_SEQUENCE offset"); } }
namespace { namespace check_MENU_ACTIVITY_SERIAL { using lc_type=Input::MenuActivity; static_assert(__builtin_offsetof(lc_type, serial)==8, "Check MENU_ACTIVITY_SERIAL offset"); } }
namespace { namespace check_INPUT_MENU_KEY_PRESSES { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, menu_key_presses_)==280, "Check INPUT_MENU_KEY_PRESSES offset"); } }
namespace { namespace check_SDL_KEYBOARD_EVENT_KEYSYM { using lc_type=SDL_KeyboardEvent; static_assert(__builtin_offsetof(lc_type, keysym)==16, "Check SDL_KEYBOARD_EVENT_KEYSYM offset"); } }
namespace { namespace check_SDL_KEYSYM_SCANCODE { using lc_type=SDL_Keysym; static_assert(__builtin_offsetof(lc_type, scancode)==0, "Check SDL_KEYSYM_SCANCODE offset"); } }
namespace { namespace check_INPUT_LAST_MENU_POINTER_ACTIVITY { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, last_menu_pointer_activity_)==4376, "Check INPUT_LAST_MENU_POINTER_ACTIVITY offset"); } }
namespace { namespace check_INPUT_KEYBOARD_LOCAL_PLAYER { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, keyboard_local_player_)==4412, "Check INPUT_KEYBOARD_LOCAL_PLAYER offset"); } }
namespace { namespace check_INPUT_KEYBOARD_MENU_SHARED { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, keyboard_menu_shared_)==4472, "Check INPUT_KEYBOARD_MENU_SHARED offset"); } }
namespace { namespace check_SDL_EVENT_WINDOW { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, window)==0, "Check SDL_EVENT_WINDOW offset"); } }
namespace { namespace check_SDL_WINDOW_EVENT_EVENT { using lc_type=SDL_WindowEvent; static_assert(__builtin_offsetof(lc_type, event)==12, "Check SDL_WINDOW_EVENT_EVENT offset"); } }
namespace { namespace check_SDL_EVENT_COMMON { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, common)==0, "Check SDL_EVENT_COMMON offset"); } }
namespace { namespace check_SDL_COMMON_EVENT_TIMESTAMP { using lc_type=SDL_CommonEvent; static_assert(__builtin_offsetof(lc_type, timestamp)==4, "Check SDL_COMMON_EVENT_TIMESTAMP offset"); } }
namespace { namespace check_MOUSE_DELTA { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, delta_)==152, "Check MOUSE_DELTA offset"); } }
namespace { namespace check_GRAPHICS_SDL_WINDOW { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, sdl_window_)==184, "Check GRAPHICS_SDL_WINDOW offset"); } }
namespace { namespace check_SDL_EVENT_BUTTON { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, button)==0, "Check SDL_EVENT_BUTTON offset"); } }
namespace { namespace check_SDL_MOUSE_BUTTON_EVENT_BUTTON { using lc_type=SDL_MouseButtonEvent; static_assert(__builtin_offsetof(lc_type, button)==16, "Check SDL_MOUSE_BUTTON_EVENT_BUTTON offset"); } }
namespace { namespace check_SDL_MOUSE_BUTTON_EVENT_CLICKS { using lc_type=SDL_MouseButtonEvent; static_assert(__builtin_offsetof(lc_type, clicks)==18, "Check SDL_MOUSE_BUTTON_EVENT_CLICKS offset"); } }
namespace { namespace check_SDL_KEYSYM_SYM { using lc_type=SDL_Keysym; static_assert(__builtin_offsetof(lc_type, sym)==4, "Check SDL_KEYSYM_SYM offset"); } }
namespace { namespace check_INPUT_BINDINGS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, bindings_)==4512, "Check INPUT_BINDINGS offset"); } }
namespace { namespace check_INPUT_KEYBOARD { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, keyboard_)==4640, "Check INPUT_KEYBOARD offset"); } }
namespace { namespace check_SDL_EVENT_JAXIS { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, jaxis)==0, "Check SDL_EVENT_JAXIS offset"); } }
namespace { namespace check_SDL_JOY_AXIS_EVENT_WHICH { using lc_type=SDL_JoyAxisEvent; static_assert(__builtin_offsetof(lc_type, which)==8, "Check SDL_JOY_AXIS_EVENT_WHICH offset"); } }
namespace { namespace check_SDL_JOY_AXIS_EVENT_AXIS { using lc_type=SDL_JoyAxisEvent; static_assert(__builtin_offsetof(lc_type, axis)==12, "Check SDL_JOY_AXIS_EVENT_AXIS offset"); } }
namespace { namespace check_SDL_JOY_AXIS_EVENT_VALUE { using lc_type=SDL_JoyAxisEvent; static_assert(__builtin_offsetof(lc_type, value)==16, "Check SDL_JOY_AXIS_EVENT_VALUE offset"); } }
namespace { namespace check_SDL_EVENT_JBUTTON { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, jbutton)==0, "Check SDL_EVENT_JBUTTON offset"); } }
namespace { namespace check_SDL_JOY_BUTTON_EVENT_WHICH { using lc_type=SDL_JoyButtonEvent; static_assert(__builtin_offsetof(lc_type, which)==8, "Check SDL_JOY_BUTTON_EVENT_WHICH offset"); } }
namespace { namespace check_INPUT_CONTROLLER_JOIN_PRESSES { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, controller_join_presses_)==4424, "Check INPUT_CONTROLLER_JOIN_PRESSES offset"); } }
namespace { namespace check_INPUT_LAST_CONTROLLER_BUTTON_INSTANCE { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, last_controller_button_instance_)==4476, "Check INPUT_LAST_CONTROLLER_BUTTON_INSTANCE offset"); } }
namespace { namespace check_INPUT_LAST_CONTROLLER_BUTTON_TIME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, last_controller_button_time_)==4480, "Check INPUT_LAST_CONTROLLER_BUTTON_TIME offset"); } }
namespace { namespace check_SDL_JOY_BUTTON_EVENT_BUTTON { using lc_type=SDL_JoyButtonEvent; static_assert(__builtin_offsetof(lc_type, button)==12, "Check SDL_JOY_BUTTON_EVENT_BUTTON offset"); } }
namespace { namespace check_SDL_JOY_BUTTON_EVENT_STATE { using lc_type=SDL_JoyButtonEvent; static_assert(__builtin_offsetof(lc_type, state)==13, "Check SDL_JOY_BUTTON_EVENT_STATE offset"); } }
namespace { namespace check_SDL_EVENT_JHAT { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, jhat)==0, "Check SDL_EVENT_JHAT offset"); } }
namespace { namespace check_SDL_JOY_HAT_EVENT_WHICH { using lc_type=SDL_JoyHatEvent; static_assert(__builtin_offsetof(lc_type, which)==8, "Check SDL_JOY_HAT_EVENT_WHICH offset"); } }
namespace { namespace check_SDL_JOY_HAT_EVENT_VALUE { using lc_type=SDL_JoyHatEvent; static_assert(__builtin_offsetof(lc_type, value)==13, "Check SDL_JOY_HAT_EVENT_VALUE offset"); } }
namespace { namespace check_SDL_JOY_HAT_EVENT_HAT { using lc_type=SDL_JoyHatEvent; static_assert(__builtin_offsetof(lc_type, hat)==12, "Check SDL_JOY_HAT_EVENT_HAT offset"); } }
namespace { namespace check_SDL_EVENT_JDEVICE { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, jdevice)==0, "Check SDL_EVENT_JDEVICE offset"); } }
namespace { namespace check_SDL_JOY_DEVICE_EVENT_WHICH { using lc_type=SDL_JoyDeviceEvent; static_assert(__builtin_offsetof(lc_type, which)==8, "Check SDL_JOY_DEVICE_EVENT_WHICH offset"); } }
namespace { namespace check_INPUT_PRESERVE_REMOTE_INPUTS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, preserve_remote_inputs_)==4484, "Check INPUT_PRESERVE_REMOTE_INPUTS offset"); } }
namespace { namespace check_INPUT_INJECTED_KEYS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, injected_keys_)==80, "Check INPUT_INJECTED_KEYS offset"); } }
namespace { namespace check_INPUT_INJECTED_PLAYER_KEYS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, injected_player_keys_)==136, "Check INPUT_INJECTED_PLAYER_KEYS offset"); } }
namespace { namespace check_INPUT_INJECTED_LOOK { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, injected_look_)==128, "Check INPUT_INJECTED_LOOK offset"); } }
namespace { namespace check_INPUT_INJECTED_PLAYER_LOOK { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, injected_player_look_)==184, "Check INPUT_INJECTED_PLAYER_LOOK offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const int, std::map<std::string, Input::InjectedKey>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_PLAYER_INPUT_KEY_DOWN { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, key_down)==8, "Check PLAYER_INPUT_KEY_DOWN offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const std::string, Input::InjectedKey>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, Input::InjectedKey>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_INJECTED_KEY_DEPTH { using lc_type=Input::InjectedKey; static_assert(__builtin_offsetof(lc_type, depth)==0, "Check INJECTED_KEY_DEPTH offset"); } }
namespace { namespace check_INJECTED_KEY_STEPS_LEFT { using lc_type=Input::InjectedKey; static_assert(__builtin_offsetof(lc_type, steps_left)==4, "Check INJECTED_KEY_STEPS_LEFT offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const int, std::array<float, 2>>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_PLAYER_INPUT_REMOTE_CONTROLLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, remote_controlled)==1, "Check PLAYER_INPUT_REMOTE_CONTROLLED offset"); } }
namespace { namespace check_INPUT_POLLED_MENU_SOURCES { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, polled_menu_sources_)==232, "Check INPUT_POLLED_MENU_SOURCES offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const std::string, KeyState>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const std::string, KeyState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_JOYSTICK_BUTTONS_DOWN { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, buttons_down_)==208, "Check JOYSTICK_BUTTONS_DOWN offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<const std::string, float>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<const std::string, float>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
namespace { namespace check_PAIR_FIRST_5 { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_5 offset"); } }
namespace { namespace check_PAIR_SECOND_7 { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_7 offset"); } }
namespace { namespace check_INPUT_MOUSE_SENSITIVITY { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, mouse_sensitivity_)==5568, "Check INPUT_MOUSE_SENSITIVITY offset"); } }
namespace { namespace check_PLAYER_INPUT_HELD_IN_SHOP { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, held_in_shop)==56, "Check PLAYER_INPUT_HELD_IN_SHOP offset"); } }
namespace { namespace check_INPUT_KEYBOARD_JOIN_PRESSED { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, keyboard_join_pressed_)==4416, "Check INPUT_KEYBOARD_JOIN_PRESSED offset"); } }
namespace { namespace check_PAIR_FIRST_6 { using lc_type=std::pair<const std::string, std::map<std::string, std::string>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_6 offset"); } }
namespace { namespace check_PAIR_SECOND_8 { using lc_type=std::pair<const std::string, std::map<std::string, std::string>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_8 offset"); } }
namespace { namespace check_INPUT_LOCAL_PLAYER_INPUTS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, local_player_inputs_)==4488, "Check INPUT_LOCAL_PLAYER_INPUTS offset"); } }
namespace { namespace check_PAIR_SECOND_9 { using lc_type=std::pair<std::_Rb_tree_const_iterator<int>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_9 offset"); } }
namespace { namespace check_CONFIG_MAP { using lc_type=Config; static_assert(__builtin_offsetof(lc_type, map_)==0, "Check CONFIG_MAP offset"); } }
namespace { namespace check_PAIR_FIRST_7 { using lc_type=std::pair<const std::string, ConfigVal>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_7 offset"); } }
namespace { namespace check_PAIR_SECOND_10 { using lc_type=std::pair<const std::string, ConfigVal>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_10 offset"); } }
namespace { namespace check_CONFIG_VAL_DATA { using lc_type=ConfigVal; static_assert(__builtin_offsetof(lc_type, data)==0, "Check CONFIG_VAL_DATA offset"); } }
namespace { namespace check_INPUT_DEBUG_KEYS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, debug_keys)==1, "Check INPUT_DEBUG_KEYS offset"); } }
namespace { namespace check_KEY_STATE_COUNT { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, count)==0, "Check KEY_STATE_COUNT offset"); } }
namespace { namespace check_MOUSE_WHEEL_DELTA_Y { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, wheel_delta_y_)==164, "Check MOUSE_WHEEL_DELTA_Y offset"); } }
namespace { namespace check_MOUSE_WHEEL_DELTA_X { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, wheel_delta_x_)==160, "Check MOUSE_WHEEL_DELTA_X offset"); } }
namespace { namespace check_MOUSE_MOUSE_DOWN { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, mouse_down_)==180, "Check MOUSE_MOUSE_DOWN offset"); } }
namespace { namespace check_JOYSTICK_PRESS_S_ID { using lc_type=Joystick::JoystickPress; static_assert(__builtin_offsetof(lc_type, s_id)==0, "Check JOYSTICK_PRESS_S_ID offset"); } }
static_assert(std::has_virtual_destructor<DiskFileDescriptor>::value, "Check DiskFileDescriptor destruction");
static_assert(sizeof(KeyState::kDepthThreshold) == 4, "Global layout of KeyState::kDepthThreshold");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Joystick::JoystickPress>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<SDL_GameControllerButtonBind>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<Joystick::JoystickPress>) == 24, "container ABI");
static_assert(sizeof(std::vector<SDL_GameControllerButtonBind>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Joystick::JoystickPress)==12, "Rust element width");
static_assert(sizeof(PlayerInput)==104, "Rust element width");
static_assert(sizeof(SDL_GameControllerButtonBind)==12, "Rust element width");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<std::string, std::map<std::string, std::string>>>::Node)==112 && sizeof(lc::TreeLayout<std::map<std::string, std::map<std::string, std::string>>>::Value)==80 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, std::map<std::string, std::string>>>::Value,second)==32, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<int, std::map<std::string, Input::InjectedKey>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<int, std::map<std::string, Input::InjectedKey>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<int, std::map<std::string, Input::InjectedKey>>>::Value,second)==8, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<int, std::array<float, 2>>>::Node)==48 && sizeof(lc::TreeLayout<std::map<int, std::array<float, 2>>>::Value)==12 && __builtin_offsetof(lc::TreeLayout<std::map<int, std::array<float, 2>>>::Value,second)==4, "Rust Tree node");
static_assert(sizeof(Input::MenuInputSource)==4,"Engine record layout");
static_assert(sizeof(lc::TreeLayout<std::map<int, std::map<std::string, Input::InjectedKey>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<int, std::map<std::string, Input::InjectedKey>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<int, std::map<std::string, Input::InjectedKey>>>::Value,second)==8, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, std::string>>::Node)==96 && sizeof(lc::TreeLayout<std::map<std::string, std::string>>::Value)==64 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, std::string>>::Value,second)==32, "Rust Tree node");

static_assert(sizeof(Input::MenuActivity) == 16 && std::is_trivially_copyable<Input::MenuActivity>::value, "Rust value assignment");
static_assert(sizeof(Joystick::JoystickPress) == 12 && std::is_trivially_copyable<Joystick::JoystickPress>::value, "Rust value assignment");
static_assert(sizeof(SDL_GameControllerButtonBind) == 12 && std::is_trivially_copyable<SDL_GameControllerButtonBind>::value, "Rust value assignment");

static_assert(sizeof(Input::MenuActivity) == 16, "Rust construction layout");

// Embedded joystick and its bindings, implemented in Rust.
static_assert(sizeof(Joystick::JoystickPress)==12 && Joystick::button_input_buffer_size==16);
static_assert(ControllerInput::L_TRIGGER==19 && ControllerInput::R_TRIGGER==20);
static_assert(ControllerInput::L_STICK_XN==22 && ControllerInput::R_STICK_YP==29);
namespace { namespace check_pad_JOYSTICK_BUTTON_INPUT_BUFFER_COUNT { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, button_input_buffer_count)==192, "Check JOYSTICK_BUTTON_INPUT_BUFFER_COUNT offset"); } }
namespace { namespace check_pad_JOYSTICK_LOOK_SENSITIVITY { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, look_sensitivity_)==200, "Check JOYSTICK_LOOK_SENSITIVITY offset"); } }
namespace { namespace check_pad_JOYSTICK_DEADZONE { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, deadzone)==204, "Check JOYSTICK_DEADZONE offset"); } }
namespace { namespace check_pad_JOYSTICK_MENU_PRESSED { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, menu_pressed_)==304, "Check JOYSTICK_MENU_PRESSED offset"); } }
namespace { namespace check_pad_JOYSTICK_LAST_MENU_PRESS { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, last_menu_press_)==336, "Check JOYSTICK_LAST_MENU_PRESS offset"); } }
namespace { namespace check_pad_JOYSTICK_BINDING { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, binding_)==256, "Check JOYSTICK_BINDING offset"); } }
namespace { namespace check_pad_PAIR_FIRST { using lc_type=std::pair<std::_Rb_tree_iterator<std::pair<const ControllerInput::Input, std::string>>, std::_Rb_tree_iterator<std::pair<const ControllerInput::Input, std::string>>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_pad_PAIR_SECOND { using lc_type=std::pair<std::_Rb_tree_iterator<std::pair<const ControllerInput::Input, std::string>>, std::_Rb_tree_iterator<std::pair<const ControllerInput::Input, std::string>>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_pad_PAIR_SECOND_2 { using lc_type=std::pair<const ControllerInput::Input, std::string>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_pad_JOYSTICK_MENU_BINDING_PRESSES { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, menu_binding_presses_)==344, "Check JOYSTICK_MENU_BINDING_PRESSES offset"); } }
namespace { namespace check_pad_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, unsigned long>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_pad_JOYSTICK_BUTTONS_DOWN { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, buttons_down_)==208, "Check JOYSTICK_BUTTONS_DOWN offset"); } }
namespace { namespace check_pad_PAIR_SECOND_4 { using lc_type=std::pair<const std::string, float>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_pad_JOYSTICK_BUTTON_INPUT_BUFFER { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, button_input_buffer)==0, "Check JOYSTICK_BUTTON_INPUT_BUFFER offset"); } }
namespace { namespace check_pad_KEY_STATE_COUNT { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, count)==0, "Check KEY_STATE_COUNT offset"); } }
namespace { namespace check_pad_KEY_STATE_DEPTH_COUNT { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, depth_count)==4, "Check KEY_STATE_DEPTH_COUNT offset"); } }
namespace { namespace check_pad_KEY_STATE_DEPTH { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, depth)==8, "Check KEY_STATE_DEPTH offset"); } }
namespace { namespace check_pad_PLAYER_INPUT_ENABLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check PLAYER_INPUT_ENABLED offset"); } }
namespace { namespace check_pad_PLAYER_INPUT_REMOTE_CONTROLLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, remote_controlled)==1, "Check PLAYER_INPUT_REMOTE_CONTROLLED offset"); } }
namespace { namespace check_pad_PLAYER_INPUT_KEY_DOWN { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, key_down)==8, "Check PLAYER_INPUT_KEY_DOWN offset"); } }
namespace { namespace check_pad_PLAYER_INPUT_HELD_IN_SHOP { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, held_in_shop)==56, "Check PLAYER_INPUT_HELD_IN_SHOP offset"); } }
static_assert(lc::plain_vector<std::vector<Joystick::JoystickPress>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<std::string, KeyState>) == 48, "container ABI");
static_assert(sizeof(std::vector<Joystick::JoystickPress>) == 24, "container ABI");
static_assert(sizeof(Joystick::JoystickPress) == 12 && std::is_trivially_copyable<Joystick::JoystickPress>::value, "Rust value assignment");

static_assert(sizeof(Joystick) == 392 && ControllerInput::NONE == 30);
static_assert(sizeof(std::_Rb_tree_node<Joystick::BindingMap::value_type>) == 72);
static_assert(sizeof(std::_Rb_tree_node<Joystick::ButtonMap::value_type>) == 72);

static_assert(sizeof(Input::JoystickStruct) == 440 && sizeof(PlayerInput) == 104);
static_assert(sizeof(std::_Rb_tree_node<PlayerInput::KeyDownMap::value_type>) == 80);
static_assert(sizeof(std::_Rb_tree_node<std::string>) == 64);
static_assert(std::is_trivially_destructible<KeyState>::value);

static_assert(sizeof(Input)==5584 && sizeof(Keyboard)==608 && sizeof(Mouse)==312 &&
              __builtin_offsetof(Input,key_string_description_map)==32 &&
              __builtin_offsetof(Keyboard,keys)==8 &&
              static_cast<int>(Input::MenuInputSource::Mouse)==0, "Input storage");
