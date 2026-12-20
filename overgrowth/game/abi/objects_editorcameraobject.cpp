// ABI storage, native library calls and class dispatch for Objects/editorcameraobject.
// Game logic lives in ../src/objects/editorcameraobject.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: editorcameraobject.h
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
//    Description: Camera object for the editors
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

#include <Objects/editorcameraobject.h>
#include <Logging/logdata.h>
#include <Internal/common.h>


namespace { namespace check_CAMERA_OBJECT_FROZEN { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, frozen)==692, "Check CAMERA_OBJECT_FROZEN offset"); } }
namespace { namespace check_CAMERA_OBJECT_IGNORE_MOUSE_INPUT { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, ignore_mouse_input)==712, "Check CAMERA_OBJECT_IGNORE_MOUSE_INPUT offset"); } }

static_assert(sizeof(EditorCameraObject) == 728 && _camera_type == 2, "Rust EditorCameraObject");
