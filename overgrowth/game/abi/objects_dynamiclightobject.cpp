// ABI storage, native library calls and class dispatch for Objects/dynamiclightobject.
// Game logic lives in ../src/objects/dynamiclightobject.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: dynamiclightobject.cpp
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
#include "dynamiclightobject.h"

#include <Graphics/pxdebugdraw.h>
#include <Graphics/graphics.h>
#include <Game/hardcoded_assets.h>
#include <Game/EntityDescription.h>

#include <Objects/dynamiclightobject.h>
#include <Main/scenegraph.h>
#include <Utility/assert.h>
#include <Internal/memwrite.h>
#include <Math/vec3math.h>
#include <Main/scenegraph.h>
#include <Editors/map_editor.h>

extern bool g_debug_runtime_disable_dynamic_light_object_draw;




namespace { namespace check_DYNAMIC_LIGHT_OBJECT_LIGHT_ID { using lc_type=DynamicLightObject; static_assert(__builtin_offsetof(lc_type, light_id_)==648, "Check DYNAMIC_LIGHT_OBJECT_LIGHT_ID offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, dynamic_light_collection)==584, "Check SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION offset"); } }
namespace { namespace check_OBJECT_SELECTED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, selected_)==352, "Check OBJECT_SELECTED offset"); } }
namespace { namespace check_OBJECT_SCALE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scale_)==544, "Check OBJECT_SCALE offset"); } }
namespace { namespace check_OBJECT_TRANSLATION { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, translation_)==556, "Check OBJECT_TRANSLATION offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_COLOR { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, color)==16, "Check DYNAMIC_LIGHT_COLOR offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_OBJECT_COLOR { using lc_type=DynamicLightObject; static_assert(__builtin_offsetof(lc_type, color)==652, "Check DYNAMIC_LIGHT_OBJECT_COLOR offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_OBJECT_OVERBRIGHT { using lc_type=DynamicLightObject; static_assert(__builtin_offsetof(lc_type, overbright)==664, "Check DYNAMIC_LIGHT_OBJECT_OVERBRIGHT offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_RADIUS { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, radius)==28, "Check DYNAMIC_LIGHT_RADIUS offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_POS { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, pos)==4, "Check DYNAMIC_LIGHT_POS offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }

static_assert(__builtin_offsetof(Object, enabled_) == 45 && sizeof(((Object*)nullptr)->enabled_) == 1, "Check OBJECT_ENABLED view");

static_assert(sizeof(DynamicLightObject) == 672 && _dynamic_light_object == 37, "Rust DynamicLightObject");
