// ABI storage, native library calls and class dispatch for Asset/Asset/levelinfo.
// Game logic lives in ../src/asset/asset/levelinfo.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: levelinfo.cpp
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
#include "levelinfo.h"

#include <Asset/Asset/filehash.h>

#include <Main/engine.h>
#include <Logging/logdata.h>



namespace { namespace check_LEVEL_INFO_ASSET_PATH { using lc_type=LevelInfoAsset; static_assert(__builtin_offsetof(lc_type, path)==320, "Check LEVEL_INFO_ASSET_PATH offset"); } }
namespace { namespace check_LEVEL_INFO_ASSET_LEVELPARSER { using lc_type=LevelInfoAsset; static_assert(__builtin_offsetof(lc_type, levelparser)==56, "Check LEVEL_INFO_ASSET_LEVELPARSER offset"); } }
namespace { namespace check_LEVEL_XML_PARSER_HASH { using lc_type=LevelXMLParser; static_assert(__builtin_offsetof(lc_type, hash)==8, "Check LEVEL_XML_PARSER_HASH offset"); } }
namespace { namespace check_FILE_HASH_ASSET_HASH { using lc_type=FileHashAsset; static_assert(__builtin_offsetof(lc_type, hash)==56, "Check FILE_HASH_ASSET_HASH offset"); } }
namespace { namespace check_LEVEL_XML_PARSER_NAME { using lc_type=LevelXMLParser; static_assert(__builtin_offsetof(lc_type, name)==40, "Check LEVEL_XML_PARSER_NAME offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_LEVEL_XML_PARSER_LOADING_SCREEN { using lc_type=LevelXMLParser; static_assert(__builtin_offsetof(lc_type, loading_screen)==232, "Check LEVEL_XML_PARSER_LOADING_SCREEN offset"); } }
namespace { namespace check_LOADING_SCREEN_IMAGE { using lc_type=LevelXMLParser::LoadingScreen; static_assert(__builtin_offsetof(lc_type, image)==0, "Check LOADING_SCREEN_IMAGE offset"); } }

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(resources, level_xml_parser_clear, LevelXMLParser, &LevelXMLParser::Clear, LichField::none);
LICH_SLOT(resources, level_xml_parser_load, LevelXMLParser, &LevelXMLParser::Load, LichField::word, LichField::address);
LICH_SLOT(resources, level_xml_parser_save, LevelXMLParser, &LevelXMLParser::Save, LichField::flag, LichField::address);

static_assert(sizeof(LevelInfoAsset)==352 && alignof(LevelInfoAsset)==8,"asset object storage");
