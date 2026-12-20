// ABI storage, native library calls and class dispatch for Objects/pathpointobject.
// Game logic lives in ../src/objects/pathpointobject.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: pathpointobject.cpp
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

#include <Graphics/pxdebugdraw.h>
#include <Graphics/graphics.h>

#include <Objects/pathpointobject.h>
#include <Internal/memwrite.h>
#include <Game/EntityDescription.h>
#include <Editors/map_editor.h>
#include <Scripting/angelscript/ascontext.h>
#include <Main/scenegraph.h>

#include <algorithm>

extern bool g_debug_runtime_disable_pathpoint_object_draw;

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------



namespace { namespace check_OBJECT_PERMISSION_FLAGS { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, permission_flags)==40, "Check OBJECT_PERMISSION_FLAGS offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_PATH_POINT_OBJECT_CONNECTION_IDS { using lc_type=PathPointObject; static_assert(__builtin_offsetof(lc_type, connection_ids)==648, "Check PATH_POINT_OBJECT_CONNECTION_IDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_OBJECT_SP { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, sp)==360, "Check OBJECT_SP offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(int) == 4, "Element size for int");

static_assert(sizeof(PathPointObject) == 672 && _path_point_object == 33, "Rust PathPointObject");
