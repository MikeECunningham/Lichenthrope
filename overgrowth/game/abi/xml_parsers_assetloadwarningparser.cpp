// ABI storage, native library calls and class dispatch for XML/Parsers/assetloadwarningparser.
// Game logic lives in ../src/xml/parsers/assetloadwarningparser.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: assetloadwarningparser.cpp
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
#include "assetloadwarningparser.h"

#include <Utility/strings.h>
#include <Utility/serialize.h>



namespace { namespace check_ASSET_WARNING_PATH { using lc_type=AssetLoadWarningParser::AssetWarning; static_assert(__builtin_offsetof(lc_type, path)==0, "Check ASSET_WARNING_PATH offset"); } }
namespace { namespace check_ASSET_WARNING_LOAD_FLAGS { using lc_type=AssetLoadWarningParser::AssetWarning; static_assert(__builtin_offsetof(lc_type, load_flags)==32, "Check ASSET_WARNING_LOAD_FLAGS offset"); } }
namespace { namespace check_ASSET_WARNING_ASSET_TYPE { using lc_type=AssetLoadWarningParser::AssetWarning; static_assert(__builtin_offsetof(lc_type, asset_type)==40, "Check ASSET_WARNING_ASSET_TYPE offset"); } }
namespace { namespace check_ASSET_WARNING_LEVEL_NAME { using lc_type=AssetLoadWarningParser::AssetWarning; static_assert(__builtin_offsetof(lc_type, level_name)==72, "Check ASSET_WARNING_LEVEL_NAME offset"); } }
namespace { namespace check_ASSET_LOAD_WARNING_PARSER_ASSET_WARNINGS { using lc_type=AssetLoadWarningParser; static_assert(__builtin_offsetof(lc_type, asset_warnings)==8, "Check ASSET_LOAD_WARNING_PARSER_ASSET_WARNINGS offset"); } }

#include "tree_node.h"
using WarningKey = AssetLoadWarningParser::AssetWarning;
static_assert(sizeof(WarningKey)==104 && offsetof(WarningKey,load_flags)==32 && offsetof(WarningKey,asset_type)==40 && offsetof(WarningKey,level_name)==72, "warning key");
static_assert(sizeof(lc::TreeLayout<std::set<WarningKey>>::Node)==136, "warning node");

static_assert(sizeof(AssetLoadWarningParser)==56,"parser storage");
