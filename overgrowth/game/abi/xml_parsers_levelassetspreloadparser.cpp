// ABI storage, native library calls and class dispatch for XML/Parsers/levelassetspreloadparser.
// Game logic lives in ../src/xml/parsers/levelassetspreloadparser.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: levelassetpreloadparser.cpp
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
#include "levelassetspreloadparser.h"

#include <Utility/strings.h>
#include <Utility/serialize.h>

#include <XML/xml_helper.h>
#include <Logging/logdata.h>

#include <tinyxml.h>


namespace { namespace check_ASSET_PATH { using lc_type=LevelAssetPreloadParser::Asset; static_assert(__builtin_offsetof(lc_type, path)==0, "Check ASSET_PATH offset"); } }
namespace { namespace check_ASSET_LEVEL_NAME { using lc_type=LevelAssetPreloadParser::Asset; static_assert(__builtin_offsetof(lc_type, level_name)==32, "Check ASSET_LEVEL_NAME offset"); } }
namespace { namespace check_ASSET_ASSET_TYPE { using lc_type=LevelAssetPreloadParser::Asset; static_assert(__builtin_offsetof(lc_type, asset_type)==68, "Check ASSET_ASSET_TYPE offset"); } }
namespace { namespace check_ASSET_ALL_LEVELS { using lc_type=LevelAssetPreloadParser::Asset; static_assert(__builtin_offsetof(lc_type, all_levels)==64, "Check ASSET_ALL_LEVELS offset"); } }
namespace { namespace check_ASSET_LOAD_FLAGS { using lc_type=LevelAssetPreloadParser::Asset; static_assert(__builtin_offsetof(lc_type, load_flags)==72, "Check ASSET_LOAD_FLAGS offset"); } }
namespace { namespace check_LEVEL_ASSET_PRELOAD_PARSER_ASSETS { using lc_type=LevelAssetPreloadParser; static_assert(__builtin_offsetof(lc_type, assets)==8, "Check LEVEL_ASSET_PRELOAD_PARSER_ASSETS offset"); } }
static_assert(
    sizeof(LevelAssetPreloadParser::Asset)==80 &&
    __builtin_offsetof(LevelAssetPreloadParser::Asset,path)==0 &&
    std::is_same<decltype(LevelAssetPreloadParser::Asset::path),std::string>::value &&
    __builtin_offsetof(LevelAssetPreloadParser::Asset,level_name)==32 &&
    std::is_same<decltype(LevelAssetPreloadParser::Asset::level_name),std::string>::value, "Check LevelAssetPreloadParser::Asset destruction");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(LevelAssetPreloadParser::Asset)==80, "Rust element width");
