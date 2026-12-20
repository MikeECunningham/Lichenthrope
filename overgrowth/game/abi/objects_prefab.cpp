// ABI storage, native library calls and class dispatch for Objects/prefab.
// Game logic lives in ../src/objects/prefab.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: prefab.cpp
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
#include "prefab.h"

#include <Internal/memwrite.h>



namespace { namespace check_PREFAB_PREFAB_LOCKED { using lc_type=Prefab; static_assert(__builtin_offsetof(lc_type, prefab_locked)==674, "Check PREFAB_PREFAB_LOCKED offset"); } }
namespace { namespace check_GROUP_CHILDREN { using lc_type=Group; static_assert(__builtin_offsetof(lc_type, children)==648, "Check GROUP_CHILDREN offset"); } }
namespace { namespace check_PREFAB_PREFAB_PATH { using lc_type=Prefab; static_assert(__builtin_offsetof(lc_type, prefab_path)==676, "Check PREFAB_PREFAB_PATH offset"); } }
namespace { namespace check_PREFAB_ORIGINAL_SCALE { using lc_type=Prefab; static_assert(__builtin_offsetof(lc_type, original_scale_)==4784, "Check PREFAB_ORIGINAL_SCALE offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_OBJECT_BOX_COLOR { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_color)==48, "Check OBJECT_BOX_COLOR offset"); } }
namespace { namespace check_OBJECT_SCALE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scale_)==544, "Check OBJECT_SCALE offset"); } }
namespace { namespace check_OBJECT_SANITY_STATE_TYPE { using lc_type=ObjectSanityState; static_assert(__builtin_offsetof(lc_type, type)==0, "Check OBJECT_SANITY_STATE_TYPE offset"); } }

static_assert(sizeof(Prefab) == 4800 && _prefab == 43, "Rust Prefab");
