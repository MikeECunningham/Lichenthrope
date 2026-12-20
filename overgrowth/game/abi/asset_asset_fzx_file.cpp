// ABI storage, native library calls and class dispatch for Asset/Asset/fzx_file.
// Game logic lives in ../src/asset/asset/fzx_file.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: fzx_file.cpp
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
#include "fzx_file.h"

#include <Memory/allocation.h>

#include <Asset/assetloaderrors.h>

#include <Internal/error.h>
#include <Internal/filesystem.h>
#include <Internal/error.h>

#include <Compat/filepath.h>
#include <Compat/fileio.h>

#include <Math/quaternions.h>
#include <Math/vec3.h>

#include <cstdio>
#include <cstdlib>

const int FZX_VERSION = 1;




namespace { namespace check_FZX_ASSET_SUB_ERROR { using lc_type=FZXAsset; static_assert(__builtin_offsetof(lc_type, sub_error)==80, "Check FZX_ASSET_SUB_ERROR offset"); } }
namespace { namespace check_ALLOCATION_STACK { using lc_type=Allocation; static_assert(__builtin_offsetof(lc_type, stack)==0, "Check ALLOCATION_STACK offset"); } }
namespace { namespace check_FZX_ASSET_OBJECTS { using lc_type=FZXAsset; static_assert(__builtin_offsetof(lc_type, objects)==56, "Check FZX_ASSET_OBJECTS offset"); } }
namespace { namespace check_FZX_OBJECT_LABEL { using lc_type=FZXObject; static_assert(__builtin_offsetof(lc_type, label)==0, "Check FZX_OBJECT_LABEL offset"); } }
namespace { namespace check_FZX_OBJECT_ROTATION { using lc_type=FZXObject; static_assert(__builtin_offsetof(lc_type, rotation)==56, "Check FZX_OBJECT_ROTATION offset"); } }
namespace { namespace check_FZX_OBJECT_LOCATION { using lc_type=FZXObject; static_assert(__builtin_offsetof(lc_type, location)==32, "Check FZX_OBJECT_LOCATION offset"); } }
namespace { namespace check_FZX_OBJECT_SCALE { using lc_type=FZXObject; static_assert(__builtin_offsetof(lc_type, scale)==44, "Check FZX_OBJECT_SCALE offset"); } }
static_assert(sizeof(alloc) == 840, "Global layout of alloc");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(FZXObject)==72, "Rust element width");

static_assert(sizeof(FZXAsset)==88 && alignof(FZXAsset)==8,"asset object storage");
