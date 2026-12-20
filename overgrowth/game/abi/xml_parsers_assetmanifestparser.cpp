// ABI storage, native library calls and class dispatch for XML/Parsers/assetmanifestparser.
// Game logic lives in ../src/xml/parsers/assetmanifestparser.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: assetmanifestparser.cpp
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
#include "assetmanifestparser.h"

#include <Utility/strings.h>
#include <Utility/serialize.h>

#include <Logging/logdata.h>
#include <XML/xml_helper.h>

#include <tinyxml.h>


namespace { namespace check_ASSET_ID { using lc_type=AssetManifestParser::Asset; static_assert(__builtin_offsetof(lc_type, id)==0, "Check ASSET_ID offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=AssetManifestParser::Asset; static_assert(__builtin_offsetof(lc_type, path)==40, "Check ASSET_PATH offset"); } }
namespace { namespace check_ASSET_ASSET_TYPE { using lc_type=AssetManifestParser::Asset; static_assert(__builtin_offsetof(lc_type, asset_type)==32, "Check ASSET_ASSET_TYPE offset"); } }
namespace { namespace check_ASSET_PRELOAD { using lc_type=AssetManifestParser::Asset; static_assert(__builtin_offsetof(lc_type, preload)==72, "Check ASSET_PRELOAD offset"); } }
namespace { namespace check_ASSET_LOAD_FLAGS { using lc_type=AssetManifestParser::Asset; static_assert(__builtin_offsetof(lc_type, load_flags)==76, "Check ASSET_LOAD_FLAGS offset"); } }
namespace { namespace check_ASSET_MANIFEST_PARSER_ASSETS { using lc_type=AssetManifestParser; static_assert(__builtin_offsetof(lc_type, assets)==8, "Check ASSET_MANIFEST_PARSER_ASSETS offset"); } }
static_assert(
    sizeof(AssetManifestParser::Asset)==80 &&
    __builtin_offsetof(AssetManifestParser::Asset,path)==40 &&
    std::is_same<decltype(AssetManifestParser::Asset::path),std::string>::value, "Check AssetManifestParser::Asset destruction");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(AssetManifestParser::Asset)==80, "Rust element width");
