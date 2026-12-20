// ABI storage, native library calls and class dispatch for Asset/Asset/filehash.
// Game logic lives in ../src/asset/asset/filehash.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: filehash.cpp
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

#include "filehash.h"





namespace { namespace check_FILE_HASH_ASSET_SUB_ERROR { using lc_type=FileHashAsset; static_assert(__builtin_offsetof(lc_type, sub_error)==72, "Check FILE_HASH_ASSET_SUB_ERROR offset"); } }
namespace { namespace check_FILE_HASH_ASSET_HASH { using lc_type=FileHashAsset; static_assert(__builtin_offsetof(lc_type, hash)==56, "Check FILE_HASH_ASSET_HASH offset"); } }

static_assert(sizeof(MurmurHash) == 16 && std::is_trivially_copyable<MurmurHash>::value, "Rust value assignment");

static_assert(sizeof(FileHashAsset)==80 && alignof(FileHashAsset)==8,"asset object storage");
