// ABI storage, native library calls and class dispatch for Objects/decalobject.
// Game logic lives in ../src/objects/decalobject.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: decalobject.cpp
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
#include "decalobject.h"

#include <Objects/envobject.h>
#include <Objects/group.h>

#include <Graphics/graphics.h>
#include <Graphics/shaders.h>
#include <Graphics/camera.h>
#include <Graphics/pxdebugdraw.h>

#include <Internal/stopwatch.h>
#include <Internal/memwrite.h>
#include <Internal/profiler.h>
#include <Internal/common.h>

#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <Main/scenegraph.h>
#include <Main/engine.h>

#include <Editors/map_editor.h>
#include <UserInput/input.h>
#include <Logging/logdata.h>
#include <Internal/timer.h>

#include <tinyxml.h>

extern Timer game_timer;



extern bool g_debug_runtime_disable_decal_object_draw;
extern bool g_debug_runtime_disable_decal_object_pre_draw_frame;



namespace { namespace check_OBJECT_COLLIDABLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, collidable)==224, "Check OBJECT_COLLIDABLE offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_DECAL_OBJECT_SPAWN_TIME { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, spawn_time_)==680, "Check DECAL_OBJECT_SPAWN_TIME offset"); } }
namespace { namespace check_DECAL_OBJECT_TEXTURE { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, texture)==688, "Check DECAL_OBJECT_TEXTURE offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, ReferenceCounter<DecalTexture>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_DECAL_OBJECT_COLOR_TINT_COMPONENT { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, color_tint_component_)==648, "Check DECAL_OBJECT_COLOR_TINT_COMPONENT offset"); } }
namespace { namespace check_DECAL_OBJECT_DECAL_FILE_REF { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, decal_file_ref)==704, "Check DECAL_OBJECT_DECAL_FILE_REF offset"); } }
namespace { namespace check_DECAL_FILE_SPECIAL_TYPE { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, special_type)==152, "Check DECAL_FILE_SPECIAL_TYPE offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_DECAL_FILE_COLOR_MAP { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, color_map)==56, "Check DECAL_FILE_COLOR_MAP offset"); } }
namespace { namespace check_DECAL_FILE_NORMAL_MAP { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, normal_map)==88, "Check DECAL_FILE_NORMAL_MAP offset"); } }
static_assert(sizeof(DecalObject::textureCache) == 48, "Global layout of DecalObject::textureCache");

#include "tree_node.h"

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(world, color_tint_component_add_to_description, ColorTintComponent, &ColorTintComponent::AddToDescription, LichField::none, LichField::address);
LICH_SLOT(world, color_tint_component_receive_object_message_va_list, ColorTintComponent, &ColorTintComponent::ReceiveObjectMessageVAList, LichField::none, LichField::word, LichField::address);
LICH_SLOT(world, color_tint_component_set_from_description, ColorTintComponent, &ColorTintComponent::SetFromDescription, LichField::none, LichField::address);

static_assert(sizeof(DecalObject) == 720 && _decal_object == 24, "Rust DecalObject");
