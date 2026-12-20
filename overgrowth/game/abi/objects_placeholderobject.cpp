// ABI storage, native library calls and class dispatch for Objects/placeholderobject.
// Game logic lives in ../src/objects/placeholderobject.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: placeholderobject.cpp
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
#include "placeholderobject.h"

#include <Editors/actors_editor.h>
#include <Editors/map_editor.h>

#include <Graphics/textures.h>
#include <Graphics/Billboard.h>
#include <Graphics/camera.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/shaders.h>

#include <Internal/common.h>
#include <Internal/memwrite.h>
#include <Internal/profiler.h>

#include <Objects/envobject.h>
#include <Objects/prefab.h>

#include <Main/scenegraph.h>
#include <Main/engine.h>

#include <Math/vec3math.h>
#include <Game/EntityDescription.h>

extern bool shadow_cache_dirty;
extern bool g_debug_runtime_disable_placeholder_object_draw;



namespace { namespace check_PLACEHOLDER_OBJECT_UNSAVED_CHANGES { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, unsaved_changes)==680, "Check PLACEHOLDER_OBJECT_UNSAVED_CHANGES offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_SPECIAL_TYPE { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, special_type_)==704, "Check PLACEHOLDER_OBJECT_SPECIAL_TYPE offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_CONNECT_TO_TYPE_FILTER_FLAGS { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, connect_to_type_filter_flags_)==712, "Check PLACEHOLDER_OBJECT_CONNECT_TO_TYPE_FILTER_FLAGS offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_VISIBLE { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, visible_)==720, "Check PLACEHOLDER_OBJECT_VISIBLE offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_CONNECT_ID { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, connect_id_)==724, "Check PLACEHOLDER_OBJECT_CONNECT_ID offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, title_debug_string_id)==848, "Check PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_EDITOR_LABEL_SCALE_PREV { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, editor_label_scale_prev)==868, "Check PLACEHOLDER_OBJECT_EDITOR_LABEL_SCALE_PREV offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_PREVIEW_OBJECTS { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, preview_objects_)==792, "Check PLACEHOLDER_OBJECT_PREVIEW_OBJECTS offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_PREVIEW_PATH { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, preview_path_)==728, "Check PLACEHOLDER_OBJECT_PREVIEW_PATH offset"); } }
namespace { namespace check_ENV_OBJECT_PLACEHOLDER { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, placeholder_)==1088, "Check ENV_OBJECT_PLACEHOLDER offset"); } }
namespace { namespace check_ENV_OBJECT_ADDED_TO_PHYSICS_SCENE { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, added_to_physics_scene_)==1076, "Check ENV_OBJECT_ADDED_TO_PHYSICS_SCENE offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_BILLBOARD_TEXTURE_REF { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, billboard_texture_ref_)==688, "Check PLACEHOLDER_OBJECT_BILLBOARD_TEXTURE_REF offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_BILLBOARD_PATH { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, billboard_path_)==760, "Check PLACEHOLDER_OBJECT_BILLBOARD_PATH offset"); } }
namespace { namespace check_OBJECT_SP { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, sp)==360, "Check OBJECT_SP offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_LABEL_POSITION_UPDATE { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, label_position_update)==852, "Check PLACEHOLDER_OBJECT_LABEL_POSITION_UPDATE offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_EDITOR_DISPLAY_NAME { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, editor_display_name)==648, "Check PLACEHOLDER_OBJECT_EDITOR_DISPLAY_NAME offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_PREV_EDITOR_LABEL { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, prev_editor_label)==816, "Check PLACEHOLDER_OBJECT_PREV_EDITOR_LABEL offset"); } }
namespace { namespace check_OBJECT_EDITOR_LABEL { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, editor_label)==176, "Check OBJECT_EDITOR_LABEL offset"); } }
namespace { namespace check_OBJECT_EDITOR_LABEL_SCALE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, editor_label_scale)==220, "Check OBJECT_EDITOR_LABEL_SCALE offset"); } }
namespace { namespace check_OBJECT_EDITOR_LABEL_OFFSET { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, editor_label_offset)==208, "Check OBJECT_EDITOR_LABEL_OFFSET offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_EDITOR_LABEL_OFFSET_PREV { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, editor_label_offset_prev)==856, "Check PLACEHOLDER_OBJECT_EDITOR_LABEL_OFFSET_PREV offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<EntityDescription>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(Object *) == 8, "Element size for Object *");

static_assert(sizeof(PlaceholderObject) == 872 && _placeholder_object == 35, "Rust PlaceholderObject");
