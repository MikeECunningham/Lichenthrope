// ABI storage, native library calls and class dispatch for Objects/envobjectattach.
// Game logic lives in ../src/objects/envobjectattach.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: envobjectattach.cpp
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
#include <Objects/envobjectattach.h>
#include <Internal/memwrite.h>


namespace { namespace check_ATTACHED_ENV_OBJECT_DIRECT_PTR { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, direct_ptr)==8, "Check ATTACHED_ENV_OBJECT_DIRECT_PTR offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, legacy_obj_id)==16, "Check ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_BONE_CONNECTS { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, bone_connects)==20, "Check ATTACHED_ENV_OBJECT_BONE_CONNECTS offset"); } }
namespace { namespace check_BONE_CONNECT_BONE_ID { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check BONE_CONNECT_BONE_ID offset"); } }
namespace { namespace check_BONE_CONNECT_NUM_CONNECTIONS { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, num_connections)==4, "Check BONE_CONNECT_NUM_CONNECTIONS offset"); } }
namespace { namespace check_BONE_CONNECT_REL_MAT { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, rel_mat)==8, "Check BONE_CONNECT_REL_MAT offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, bone_connection_dirty)==0, "Check ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY offset"); } }

// Native value semantics used by view/vector.rs.
