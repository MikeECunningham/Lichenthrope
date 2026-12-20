// ABI storage, native library calls and class dispatch for XML/Parsers/levelxmlparser.
// Game logic lives in ../src/xml/parsers/levelxmlparser.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: levelxmlparser.cpp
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
#include "levelxmlparser.h"

#include <XML/xml_helper.h>
#include <Utility/strings.h>
#include <Logging/logdata.h>
#include <Asset/Asset/filehash.h>
#include <Main/engine.h>

#include <tinyxml.h>


namespace { namespace check_LEVEL_XML_PARSER_HASH { using lc_type=LevelXMLParser; static_assert(__builtin_offsetof(lc_type, hash)==8, "Check LEVEL_XML_PARSER_HASH offset"); } }
namespace { namespace check_FILE_HASH_ASSET_HASH { using lc_type=FileHashAsset; static_assert(__builtin_offsetof(lc_type, hash)==56, "Check FILE_HASH_ASSET_HASH offset"); } }
namespace { namespace check_LEVEL_XML_PARSER_NAME { using lc_type=LevelXMLParser; static_assert(__builtin_offsetof(lc_type, name)==40, "Check LEVEL_XML_PARSER_NAME offset"); } }
namespace { namespace check_LEVEL_XML_PARSER_DESCRIPTION { using lc_type=LevelXMLParser; static_assert(__builtin_offsetof(lc_type, description)==72, "Check LEVEL_XML_PARSER_DESCRIPTION offset"); } }
namespace { namespace check_LEVEL_XML_PARSER_SHADER { using lc_type=LevelXMLParser; static_assert(__builtin_offsetof(lc_type, shader)==104, "Check LEVEL_XML_PARSER_SHADER offset"); } }
namespace { namespace check_LEVEL_XML_PARSER_SCRIPT { using lc_type=LevelXMLParser; static_assert(__builtin_offsetof(lc_type, script)==136, "Check LEVEL_XML_PARSER_SCRIPT offset"); } }
namespace { namespace check_LEVEL_XML_PARSER_PLAYER_SCRIPT { using lc_type=LevelXMLParser; static_assert(__builtin_offsetof(lc_type, player_script)==168, "Check LEVEL_XML_PARSER_PLAYER_SCRIPT offset"); } }
namespace { namespace check_LEVEL_XML_PARSER_ENEMY_SCRIPT { using lc_type=LevelXMLParser; static_assert(__builtin_offsetof(lc_type, enemy_script)==200, "Check LEVEL_XML_PARSER_ENEMY_SCRIPT offset"); } }
namespace { namespace check_LEVEL_XML_PARSER_LOADING_SCREEN { using lc_type=LevelXMLParser; static_assert(__builtin_offsetof(lc_type, loading_screen)==232, "Check LEVEL_XML_PARSER_LOADING_SCREEN offset"); } }
namespace { namespace check_LOADING_SCREEN_IMAGE { using lc_type=LevelXMLParser::LoadingScreen; static_assert(__builtin_offsetof(lc_type, image)==0, "Check LOADING_SCREEN_IMAGE offset"); } }
