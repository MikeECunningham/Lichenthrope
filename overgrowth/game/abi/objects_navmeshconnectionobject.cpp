// ABI storage, native library calls and class dispatch for Objects/navmeshconnectionobject.
// Game logic lives in ../src/objects/navmeshconnectionobject.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: navmeshconnectionobject.cpp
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
#include "navmeshconnectionobject.h"

#include <Graphics/pxdebugdraw.h>
#include <Graphics/graphics.h>

#include <Internal/memwrite.h>
#include <Game/EntityDescription.h>
#include <Editors/map_editor.h>
#include <Scripting/angelscript/ascontext.h>
#include <Main/scenegraph.h>
#include <Math/vec3math.h>
#include <Logging/logdata.h>

#include <algorithm>

extern bool g_debug_runtime_disable_navmesh_connection_object_draw;

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------



namespace { namespace check_OBJECT_PERMISSION_FLAGS { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, permission_flags)==40, "Check OBJECT_PERMISSION_FLAGS offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_NAVMESH_CONNECTION_OBJECT_CONNECTIONS { using lc_type=NavmeshConnectionObject; static_assert(__builtin_offsetof(lc_type, connections)==648, "Check NAVMESH_CONNECTION_OBJECT_CONNECTIONS offset"); } }
namespace { namespace check_NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID { using lc_type=NavMeshConnectionData; static_assert(__builtin_offsetof(lc_type, other_object_id)==0, "Check NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID offset"); } }
namespace { namespace check_NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID { using lc_type=NavMeshConnectionData; static_assert(__builtin_offsetof(lc_type, offmesh_connection_id)==4, "Check NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID offset"); } }
namespace { namespace check_NAV_MESH_CONNECTION_DATA_POLY_AREA { using lc_type=NavMeshConnectionData; static_assert(__builtin_offsetof(lc_type, poly_area)==8, "Check NAV_MESH_CONNECTION_DATA_POLY_AREA offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_OBJECT_UPDATE_LIST_ENTRY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, update_list_entry)==232, "Check OBJECT_UPDATE_LIST_ENTRY offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_OBJECT_EDITOR_VISIBLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, editor_visible)==88, "Check OBJECT_EDITOR_VISIBLE offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(NavMeshConnectionData)==12, "Rust element width");

static_assert(sizeof(NavmeshConnectionObject) == 672 && _navmesh_connection_object == 40, "Rust NavmeshConnectionObject");
