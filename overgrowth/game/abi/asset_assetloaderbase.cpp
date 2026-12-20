// ABI storage, native library calls and class dispatch for Asset/assetloaderbase.
// Game logic lives in ../src/asset/assetloaderbase.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: assetloaderbase.cpp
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
#include "assetloaderbase.h"

#include <Asset/assetbase.h>
static_assert(sizeof(std::string) == 32 && alignof(std::string) == 8, "loader string layout");
static_assert(__builtin_offsetof(Asset,path_) == 16, "loader path");
static_assert(sizeof(AssetLoaderStepType) == 4 && ASSET_LOADER_SYNC_JOB == 2, "step ABI");
static_assert(sizeof(AssetLoaderBase)==8 && alignof(AssetLoaderBase)==8,"loader base");
