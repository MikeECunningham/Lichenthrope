// ABI storage, native library calls and class dispatch for UserInput/keyboard.
// Game logic lives in ../src/user_input/keyboard.rs.
#include "support.h"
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
#include "keyboard.h"

#include <Internal/timer.h>
#include <Logging/logdata.h>

#include <SDL.h>

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------

static_assert(sizeof(Keyboard::KeyboardPress)==16 && offsetof(Keyboard::KeyboardPress,mod)==12);
static_assert(sizeof(KeyStatus)==3 && Keyboard::keycode_input_buffer_size==16);
static_assert(SDLK_CTRL==1000 && SDLK_SHIFT==1001 && SDLK_GUI==1002 && SDLK_ALT==1003);
static_assert(SDL_SCANCODE_KP_0==98 && SDL_SCANCODE_KP_EQUALS==103 && SDL_SCANCODE_LCTRL==224);

namespace { namespace check_INPUT_MODE_STACK_ELEMENT_ID { using lc_type=InputModeStackElement; static_assert(__builtin_offsetof(lc_type, id)==0, "Check INPUT_MODE_STACK_ELEMENT_ID offset"); } }
namespace { namespace check_INPUT_MODE_STACK_ELEMENT_MASK { using lc_type=InputModeStackElement; static_assert(__builtin_offsetof(lc_type, mask)==4, "Check INPUT_MODE_STACK_ELEMENT_MASK offset"); } }
namespace { namespace check_KEYBOARD_INPUT_MODE { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, input_mode)==0, "Check KEYBOARD_INPUT_MODE offset"); } }
namespace { namespace check_KEYBOARD_KEYS { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, keys)==8, "Check KEYBOARD_KEYS offset"); } }
namespace { namespace check_KEYBOARD_KEY_QUEUE_LENGTH { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, key_queue_length)==312, "Check KEYBOARD_KEY_QUEUE_LENGTH offset"); } }
namespace { namespace check_KEYBOARD_KEYCODE_INPUT_BUFFER_SEQUENCE_COUNTER { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, keycode_input_buffer_sequence_counter)==316, "Check KEYBOARD_KEYCODE_INPUT_BUFFER_SEQUENCE_COUNTER offset"); } }
namespace { namespace check_KEYBOARD_KEYCODE_INPUT_BUFFER { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, keycode_input_buffer)==320, "Check KEYBOARD_KEYCODE_INPUT_BUFFER offset"); } }
namespace { namespace check_KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, keycode_input_buffer_count)==576, "Check KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT offset"); } }
namespace { namespace check_KEYBOARD_LAST_KEY { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, last_key)==584, "Check KEYBOARD_LAST_KEY offset"); } }
namespace { namespace check_KEYBOARD_LAST_KEY_DELAY { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, last_key_delay)==600, "Check KEYBOARD_LAST_KEY_DELAY offset"); } }
namespace { namespace check_KEYBOARD_POLLED { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, polled)==604, "Check KEYBOARD_POLLED offset"); } }
namespace { namespace check_KEYBOARD_KEY_QUEUE { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, key_queue)==56, "Check KEYBOARD_KEY_QUEUE offset"); } }
namespace { namespace check_SDL_KEYSYM_SYM { using lc_type=SDL_Keysym; static_assert(__builtin_offsetof(lc_type, sym)==4, "Check SDL_KEYSYM_SYM offset"); } }
namespace { namespace check_SDL_KEYSYM_SCANCODE { using lc_type=SDL_Keysym; static_assert(__builtin_offsetof(lc_type, scancode)==0, "Check SDL_KEYSYM_SCANCODE offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const SDL_Scancode, KeyStatus>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND offset"); } }
namespace { namespace check_KEY_STATUS_DOWN { using lc_type=KeyStatus; static_assert(__builtin_offsetof(lc_type, down)==0, "Check KEY_STATUS_DOWN offset"); } }
namespace { namespace check_SDL_KEYSYM_MOD { using lc_type=SDL_Keysym; static_assert(__builtin_offsetof(lc_type, mod)==8, "Check SDL_KEYSYM_MOD offset"); } }
namespace { namespace check_KEY_STATUS_PRESSED { using lc_type=KeyStatus; static_assert(__builtin_offsetof(lc_type, pressed)==1, "Check KEY_STATUS_PRESSED offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Keyboard::KeyboardPress>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<SDL_Scancode, KeyStatus>) == 48, "container ABI");
static_assert(sizeof(std::vector<Keyboard::KeyboardPress>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Keyboard::KeyboardPress)==16, "Rust element width");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<SDL_Scancode, KeyStatus>>::Node)==40 && sizeof(lc::TreeLayout<std::map<SDL_Scancode, KeyStatus>>::Value)==8 && __builtin_offsetof(lc::TreeLayout<std::map<SDL_Scancode, KeyStatus>>::Value,second)==4, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<SDL_Scancode, KeyStatus>>::Node)==40 && sizeof(lc::TreeLayout<std::map<SDL_Scancode, KeyStatus>>::Value)==8 && __builtin_offsetof(lc::TreeLayout<std::map<SDL_Scancode, KeyStatus>>::Value,second)==4, "Rust Tree entry");

static_assert(std::is_trivially_default_constructible<Keyboard::KeyboardPress>::value, "Rust static storage lifetime");

static_assert(sizeof(Keyboard::KeyboardPress) == 16 && std::is_trivially_copyable<Keyboard::KeyboardPress>::value, "Rust value assignment");
static_assert(sizeof(SDL_Keysym) == 16 && std::is_trivially_copyable<SDL_Keysym>::value, "Rust value assignment");
