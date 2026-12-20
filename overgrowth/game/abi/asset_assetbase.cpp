// ABI storage, native library calls and class dispatch for Asset/assetbase.
// Game logic lives in ../src/asset/assetbase.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: assetbase.cpp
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
#include "assetbase.h"

#include <Asset/assetmanager.h>
#include <Logging/logdata.h>

#if defined(__GNUG__) && !defined(NDEBUG)
#include <cxxabi.h>
#endif

static_assert(sizeof(Asset)==56 && __builtin_offsetof(Asset,path_)==16,"abstract asset storage");

namespace { namespace check_ASSET_ASSET_ID { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, asset_id)==8, "Check ASSET_ASSET_ID offset"); } }
namespace { namespace check_ASSET_OWNER { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, owner)==48, "Check ASSET_OWNER offset"); } }
