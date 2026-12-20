// ABI storage, native library calls and class dispatch for UserInput/mouse.
// Game logic lives in ../src/user_input/mouse.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: mouse.cpp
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
#include "mouse.h"
#include "window_pointer.h"

#include <Graphics/graphics.h>
#include <Testing/test_bridge.h>
#include <Threading/sdl_wrapper.h>
#include <Logging/logdata.h>

#include <SDL.h>

#include <memory>
#include <iostream>


static_assert(sizeof(Mouse::MousePress)==8 && Mouse::button_input_buffer_size==16 && Mouse::NUM_BUTTONS==11);


namespace { namespace check_GRAPHICS_SDL_WINDOW { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, sdl_window_)==184, "Check GRAPHICS_SDL_WINDOW offset"); } }
namespace { namespace check_WINDOW_POINTER_X { using lc_type=WindowPointer; static_assert(__builtin_offsetof(lc_type, x)==0, "Check WINDOW_POINTER_X offset"); } }
namespace { namespace check_WINDOW_POINTER_Y { using lc_type=WindowPointer; static_assert(__builtin_offsetof(lc_type, y)==4, "Check WINDOW_POINTER_Y offset"); } }
namespace { namespace check_WINDOW_POINTER_BUTTONS { using lc_type=WindowPointer; static_assert(__builtin_offsetof(lc_type, buttons)==8, "Check WINDOW_POINTER_BUTTONS offset"); } }
namespace { namespace check_WINDOW_POINTER_AVAILABLE { using lc_type=WindowPointer; static_assert(__builtin_offsetof(lc_type, available)==12, "Check WINDOW_POINTER_AVAILABLE offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_MOUSE_BUTTON_INPUT_BUFFER_SEQUENCE_COUNTER { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, button_input_buffer_sequence_counter)==0, "Check MOUSE_BUTTON_INPUT_BUFFER_SEQUENCE_COUNTER offset"); } }
namespace { namespace check_MOUSE_BUTTON_INPUT_BUFFER { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, button_input_buffer)==4, "Check MOUSE_BUTTON_INPUT_BUFFER offset"); } }
namespace { namespace check_MOUSE_BUTTON_INPUT_BUFFER_COUNT { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, button_input_buffer_count)==136, "Check MOUSE_BUTTON_INPUT_BUFFER_COUNT offset"); } }
namespace { namespace check_MOUSE_POS { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, pos_)==144, "Check MOUSE_POS offset"); } }
namespace { namespace check_MOUSE_DELTA { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, delta_)==152, "Check MOUSE_DELTA offset"); } }
namespace { namespace check_MOUSE_WHEEL_DELTA_X { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, wheel_delta_x_)==160, "Check MOUSE_WHEEL_DELTA_X offset"); } }
namespace { namespace check_MOUSE_WHEEL_DELTA_Y { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, wheel_delta_y_)==164, "Check MOUSE_WHEEL_DELTA_Y offset"); } }
namespace { namespace check_MOUSE_DOUBLE_CLICK_TIMER { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, double_click_timer_)==224, "Check MOUSE_DOUBLE_CLICK_TIMER offset"); } }
namespace { namespace check_MOUSE_MOUSE_CLICK_COUNT { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, mouse_click_count_)==268, "Check MOUSE_MOUSE_CLICK_COUNT offset"); } }
namespace { namespace check_MOUSE_MOUSE_DOUBLE_CLICK { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, mouse_double_click_)==168, "Check MOUSE_MOUSE_DOUBLE_CLICK offset"); } }
namespace { namespace check_MOUSE_MOUSE_DOWN { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, mouse_down_)==180, "Check MOUSE_MOUSE_DOWN offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Mouse::MousePress>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<Mouse::MousePress>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Mouse::MousePress)==8, "Rust element width");

static_assert(std::is_trivially_default_constructible<Mouse::MousePress>::value, "Rust static storage lifetime");

static_assert(sizeof(Mouse::MousePress) == 8 && std::is_trivially_copyable<Mouse::MousePress>::value, "Rust value assignment");

static_assert(sizeof(WindowPointer) == 16, "Rust construction layout");
