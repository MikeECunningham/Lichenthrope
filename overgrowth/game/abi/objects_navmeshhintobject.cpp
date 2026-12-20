// ABI storage, native library calls and class dispatch for Objects/navmeshhintobject.
// Game logic lives in ../src/objects/navmeshhintobject.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: navmeshhintobject.cpp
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
#include "navmeshhintobject.h"

#include <Graphics/textures.h>
#include <Graphics/Billboard.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/shaders.h>
#include <Graphics/camera.h>
#include <Graphics/geometry.h>

#include <Editors/actors_editor.h>
#include <Editors/map_editor.h>

#include <Game/EntityDescription.h>
#include <Internal/memwrite.h>
#include <Main/scenegraph.h>
#include <Objects/envobject.h>
#include <Logging/logdata.h>

extern bool g_debug_runtime_disable_navmesh_hint_object_draw;



namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_OBJECT_BOX_COLOR { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_color)==48, "Check OBJECT_BOX_COLOR offset"); } }
namespace { namespace check_NAVMESH_HINT_OBJECT_CROSS_MARKING { using lc_type=NavmeshHintObject; static_assert(__builtin_offsetof(lc_type, cross_marking)==664, "Check NAVMESH_HINT_OBJECT_CROSS_MARKING offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_OBJECT_EDITOR_VISIBLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, editor_visible)==88, "Check OBJECT_EDITOR_VISIBLE offset"); } }
namespace { namespace check_NAVMESH_HINT_OBJECT_UNIT_BOX_VBO { using lc_type=NavmeshHintObject; static_assert(__builtin_offsetof(lc_type, unit_box_vbo)==648, "Check NAVMESH_HINT_OBJECT_UNIT_BOX_VBO offset"); } }
namespace { namespace check_OBJECT_SELECTED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, selected_)==352, "Check OBJECT_SELECTED offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(vec3) == 12, "Element size for vec3");

static_assert(sizeof(NavmeshHintObject) == 688 && _navmesh_hint_object == 38, "Rust NavmeshHintObject");
