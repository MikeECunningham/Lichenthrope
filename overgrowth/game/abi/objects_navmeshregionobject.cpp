// ABI storage, native library calls and class dispatch for Objects/navmeshregionobject.
// Game logic lives in ../src/objects/navmeshregionobject.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: navmeshregionobject.cpp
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
#include "navmeshregionobject.h"

#include <Graphics/textures.h>
#include <Graphics/Billboard.h>
#include <Graphics/camera.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/shaders.h>
#include <Graphics/geometry.h>

#include <Editors/actors_editor.h>
#include <Editors/map_editor.h>

#include <Game/EntityDescription.h>
#include <Internal/memwrite.h>
#include <Main/scenegraph.h>
#include <Objects/envobject.h>



namespace { namespace check_OBJECT_PERMISSION_FLAGS { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, permission_flags)==40, "Check OBJECT_PERMISSION_FLAGS offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_OBJECT_BOX_COLOR { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_color)==48, "Check OBJECT_BOX_COLOR offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }

static_assert(sizeof(NavmeshRegionObject) == 648 && _navmesh_region_object == 39, "Rust NavmeshRegionObject");
