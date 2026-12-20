// ABI storage, native library calls and class dispatch for Objects/group.
// Game logic lives in ../src/objects/group.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: group.cpp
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
#include <Math/vec3.h>
#include <Math/vec3math.h>

#include <Internal/snprintf.h>
#include <Internal/common.h>
#include <Internal/error.h>

#include <Objects/group.h>
#include <Editors/actors_editor.h>

#include <cfloat>
#include <cmath>
#include <algorithm>

extern bool g_debug_runtime_disable_group_pre_draw_camera;
extern bool g_debug_runtime_disable_group_pre_draw_frame;




namespace { namespace check_GROUP_CHILD_TRANSFORMS_NEED_UPDATE { using lc_type=Group; static_assert(__builtin_offsetof(lc_type, child_transforms_need_update)==672, "Check GROUP_CHILD_TRANSFORMS_NEED_UPDATE offset"); } }
namespace { namespace check_GROUP_CHILD_MOVED { using lc_type=Group; static_assert(__builtin_offsetof(lc_type, child_moved)==673, "Check GROUP_CHILD_MOVED offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_OBJECT_SELECTED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, selected_)==352, "Check OBJECT_SELECTED offset"); } }
namespace { namespace check_GROUP_CHILDREN { using lc_type=Group; static_assert(__builtin_offsetof(lc_type, children)==648, "Check GROUP_CHILDREN offset"); } }
namespace { namespace check_CHILD_DIRECT_PTR { using lc_type=Group::Child; static_assert(__builtin_offsetof(lc_type, direct_ptr)==0, "Check CHILD_DIRECT_PTR offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_CHILDREN { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, children)==0, "Check ENTITY_DESCRIPTION_CHILDREN offset"); } }
namespace { namespace check_CHILD_REL_ROTATION { using lc_type=Group::Child; static_assert(__builtin_offsetof(lc_type, rel_rotation)==20, "Check CHILD_REL_ROTATION offset"); } }
namespace { namespace check_CHILD_REL_TRANSLATION { using lc_type=Group::Child; static_assert(__builtin_offsetof(lc_type, rel_translation)==8, "Check CHILD_REL_TRANSLATION offset"); } }
namespace { namespace check_OBJECT_TRANSLATION { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, translation_)==556, "Check OBJECT_TRANSLATION offset"); } }
namespace { namespace check_OBJECT_SCALE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scale_)==544, "Check OBJECT_SCALE offset"); } }
namespace { namespace check_CHILD_REL_SCALE { using lc_type=Group::Child; static_assert(__builtin_offsetof(lc_type, rel_scale)==36, "Check CHILD_REL_SCALE offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<Object *>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(Object *) == 8, "Element size for Object *");

static_assert(sizeof(Group) == 680 && _group == 29, "Rust Group");

static_assert(sizeof(Group::Child)==48, "Rust child transforms");
