// ABI storage, native library calls and class dispatch for Internal/assetpreload.
// Game logic lives in ../src/internal/assetpreload.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: assetpreload.cpp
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
#include "assetpreload.h"

#include <Internal/assetmanifest.h>
#include <Internal/filesystem.h>
#include <Internal/path.h>

#include <Images/stbimage_wrapper.h>
#include <XML/Parsers/levelassetspreloadparser.h>

#include <cstring>


namespace { namespace check_ASSET_PRELOAD_AMP { using lc_type=AssetPreload; static_assert(__builtin_offsetof(lc_type, amp)==48, "Check ASSET_PRELOAD_AMP offset"); } }
namespace { namespace check_LEVEL_ASSET_PRELOAD_PARSER_ASSETS { using lc_type=LevelAssetPreloadParser; static_assert(__builtin_offsetof(lc_type, assets)==8, "Check LEVEL_ASSET_PRELOAD_PARSER_ASSETS offset"); } }

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(resources, level_asset_preload_parser_load, LevelAssetPreloadParser, &LevelAssetPreloadParser::Load, LichField::word, LichField::address);

static_assert(sizeof(AssetPreload)==80,"static storage layout");
