// ABI storage, native library calls and class dispatch for Asset/Asset/skeletonasset.
// Game logic lives in ../src/asset/asset/skeletonasset.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: skeletonasset.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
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
#include "skeletonasset.h"

#include <Compat/fileio.h>
#include <Compat/filepath.h>

#include <Graphics/models.h>
#include <Graphics/skeleton.h>

#include <Internal/checksum.h>
#include <Internal/filesystem.h>
#include <Internal/error.h>

#include <Physics/bulletworld.h>
#include <Logging/logdata.h>
#include <Math/vec3math.h>
#include <Main/engine.h>

#include <tinyxml.h>

#ifdef min
#undef min
#endif

#ifdef max
#undef max
#endif

// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
#include <cstddef>
static_assert(sizeof(vec3) == 12 && sizeof(vec4) == 16 && sizeof(JointData) == 48 &&
                  offsetof(JointData, bone_id) == 4 && offsetof(JointData, stop_angle) == 12 &&
                  offsetof(JointData, axis) == 36 && _control_joints == 1 && _animate == 2 &&
                  _hinge_joint == 0 && _amotor_joint == 1 && _fixed_joint == 2,
              "Review PHXBN skeleton layout");



namespace { namespace check_SKELETON_FILE_DATA_RIGGING_STAGE { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, rigging_stage)==332, "Check SKELETON_FILE_DATA_RIGGING_STAGE offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_POINTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, points)==0, "Check SKELETON_FILE_DATA_POINTS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_BONE_ENDS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, bone_ends)==24, "Check SKELETON_FILE_DATA_BONE_ENDS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_HIER_PARENTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, hier_parents)==48, "Check SKELETON_FILE_DATA_HIER_PARENTS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_POINT_PARENTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, point_parents)==72, "Check SKELETON_FILE_DATA_POINT_PARENTS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_BONE_PARENTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, bone_parents)==96, "Check SKELETON_FILE_DATA_BONE_PARENTS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_BONE_MASS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, bone_mass)==120, "Check SKELETON_FILE_DATA_BONE_MASS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_BONE_COM { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, bone_com)==144, "Check SKELETON_FILE_DATA_BONE_COM offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_BONE_MATS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, bone_mats)==168, "Check SKELETON_FILE_DATA_BONE_MATS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_JOINTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, joints)==192, "Check SKELETON_FILE_DATA_JOINTS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_SIMPLE_IK_BONES { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, simple_ik_bones)==216, "Check SKELETON_FILE_DATA_SIMPLE_IK_BONES offset"); } }
namespace { namespace check_SIMPLE_IK_BONE_BONE_ID { using lc_type=SimpleIKBone; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check SIMPLE_IK_BONE_BONE_ID offset"); } }
namespace { namespace check_SIMPLE_IK_BONE_CHAIN_LENGTH { using lc_type=SimpleIKBone; static_assert(__builtin_offsetof(lc_type, chain_length)==4, "Check SIMPLE_IK_BONE_CHAIN_LENGTH offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, model_bone_weights)==248, "Check SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_MODEL_BONE_IDS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, model_bone_ids)==272, "Check SKELETON_FILE_DATA_MODEL_BONE_IDS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_SYMMETRY { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, symmetry)==296, "Check SKELETON_FILE_DATA_SYMMETRY offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_MODEL_PRECOLLAPSE_VERT_REORDER { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, precollapse_vert_reorder)==592, "Check MODEL_PRECOLLAPSE_VERT_REORDER offset"); } }
namespace { namespace check_MODEL_OPTIMIZE_VERT_REORDER { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, optimize_vert_reorder)==568, "Check MODEL_OPTIMIZE_VERT_REORDER offset"); } }
namespace { namespace check_MODEL_PRECOLLAPSE_NUM_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, precollapse_num_vertices)==616, "Check MODEL_PRECOLLAPSE_NUM_VERTICES offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_OLD_MODEL_CENTER { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, old_model_center)==320, "Check SKELETON_FILE_DATA_OLD_MODEL_CENTER offset"); } }
namespace { namespace check_MODEL_OLD_CENTER { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, old_center)==624, "Check MODEL_OLD_CENTER offset"); } }
namespace { namespace check_SKELETON_ASSET_SUB_ERROR { using lc_type=SkeletonAsset; static_assert(__builtin_offsetof(lc_type, sub_error)==432, "Check SKELETON_ASSET_SUB_ERROR offset"); } }
namespace { namespace check_SKELETON_ASSET_ERROR_STRING { using lc_type=SkeletonAsset; static_assert(__builtin_offsetof(lc_type, error_string)==400, "Check SKELETON_ASSET_ERROR_STRING offset"); } }
namespace { namespace check_SKELETON_ASSET_CHECKSUM { using lc_type=SkeletonAsset; static_assert(__builtin_offsetof(lc_type, checksum_)==392, "Check SKELETON_ASSET_CHECKSUM offset"); } }
namespace { namespace check_SKELETON_ASSET_DATA { using lc_type=SkeletonAsset; static_assert(__builtin_offsetof(lc_type, data)==56, "Check SKELETON_ASSET_DATA offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(mat4) == 64, "Element size for mat4");

static_assert(sizeof(SimpleIKBone) == 8 && std::is_trivially_copyable<SimpleIKBone>::value, "Rust value assignment");

static_assert(__builtin_offsetof(SkeletonAsset, checksum_) == 392 && sizeof(((SkeletonAsset*)nullptr)->checksum_) == 2, "Check SKELETON_ASSET_CHECKSUM view");

static_assert(sizeof(SkeletonAsset)==440 && alignof(SkeletonAsset)==8,"asset object storage");
