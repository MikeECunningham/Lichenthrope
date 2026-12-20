// ABI storage, native library calls and class dispatch for Objects/cameraobject.
// Game logic lives in ../src/objects/cameraobject.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: cameraobject.cpp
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

#include <Internal/common.h>
#include <Internal/profiler.h>
#include <Internal/timer.h>

#include <Graphics/camera.h>
#include <Graphics/graphics.h>

#include <Scripting/angelscript/ascontext.h>
#include <Scripting/angelscript/asfuncs.h>
#include <Scripting/angelscript/ascollisions.h>

#include <Sound/sound.h>
#include <UserInput/input.h>
#include <Objects/cameraobject.h>
#include <Game/level.h>
#include <Editors/map_editor.h>
#include <Physics/bulletworld.h>
#include <Online/online.h>
#include <Main/scenegraph.h>

#include <SDL_assert.h>

extern std::string script_dir_path;

// Camera cannot see itself

// Give camera fps controls


namespace { namespace check_CAMERA_OBJECT_AS_CONTEXT { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, as_context)==656, "Check CAMERA_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_AS_DATA_SCENEGRAPH { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, scenegraph)==0, "Check AS_DATA_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_GUI { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, gui)==8, "Check MAP_EDITOR_GUI offset"); } }
namespace { namespace check_AS_DATA_GUI { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, gui)==8, "Check AS_DATA_GUI offset"); } }
namespace { namespace check_CAMERA_OBJECT_AS_COLLISIONS { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, as_collisions)==664, "Check CAMERA_OBJECT_AS_COLLISIONS offset"); } }
namespace { namespace check_CAMERA_OBJECT_VELOCITY { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, velocity)==696, "Check CAMERA_OBJECT_VELOCITY offset"); } }
namespace { namespace check_CAMERA_OBJECT_CONTROLLED { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, controlled)==648, "Check CAMERA_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_CAMERA_OBJECT_FROZEN { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, frozen)==692, "Check CAMERA_OBJECT_FROZEN offset"); } }
namespace { namespace check_CAMERA_OBJECT_IGNORE_MOUSE_INPUT { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, ignore_mouse_input)==712, "Check CAMERA_OBJECT_IGNORE_MOUSE_INPUT offset"); } }
namespace { namespace check_CAMERA_OBJECT_HAS_POSITION_INITIALIZED { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, has_position_initialized)==713, "Check CAMERA_OBJECT_HAS_POSITION_INITIALIZED offset"); } }
namespace { namespace check_CAMERA_OBJECT_AS_FUNCS { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, as_funcs)==716, "Check CAMERA_OBJECT_AS_FUNCS offset"); } }
namespace { namespace check_OBJECT_UPDATE_LIST_ENTRY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, update_list_entry)==232, "Check OBJECT_UPDATE_LIST_ENTRY offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_ALWAYS_IGNORE { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, always_ignore)==0, "Check SDL_ASSERT_DATA_ALWAYS_IGNORE offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_TRIGGER_COUNT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, trigger_count)==4, "Check SDL_ASSERT_DATA_TRIGGER_COUNT offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_CONDITION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, condition)==8, "Check SDL_ASSERT_DATA_CONDITION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FILENAME { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, filename)==16, "Check SDL_ASSERT_DATA_FILENAME offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_LINENUM { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, linenum)==24, "Check SDL_ASSERT_DATA_LINENUM offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FUNCTION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, function)==32, "Check SDL_ASSERT_DATA_FUNCTION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_NEXT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, next)==40, "Check SDL_ASSERT_DATA_NEXT offset"); } }
static_assert(sizeof(ASCollisions)==64, "Check as_collisions delete");

static_assert(sizeof(CameraObject) == 728 && _camera_type == 2, "Rust CameraObject");
