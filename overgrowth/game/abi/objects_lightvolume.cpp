// ABI storage, native library calls and class dispatch for Objects/lightvolume.
// Game logic lives in ../src/objects/lightvolume.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: lightvolume.cpp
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
#include "lightvolume.h"

#include <Graphics/camera.h>
#include <Graphics/shaders.h>
#include <Graphics/graphics.h>
#include <Graphics/sky.h>

#include <Game/EntityDescription.h>
#include <Main/scenegraph.h>
#include <Editors/map_editor.h>
#include <Utility/assert.h>




namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_LIGHT_VOLUME_OBJECT_DIRTY { using lc_type=LightVolumeObject; static_assert(__builtin_offsetof(lc_type, dirty)==648, "Check LIGHT_VOLUME_OBJECT_DIRTY offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }

static_assert(sizeof(LightVolumeObject) == 656 && _light_volume_object == 42, "Rust LightVolumeObject");
