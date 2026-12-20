// ABI storage, native library calls and class dispatch for XML/Parsers/manifestparser.
// Game logic lives in ../src/xml/parsers/manifestparser.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: manifestparser.cpp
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

#include "manifestparser.h"

#include <XML/xml_helper.h>
#include <XML/Parsers/jobxmlparser.h>

#include <Utility/commonregex.h>
#include <Logging/logdata.h>
#include <Internal/filesystem.h>

#include <tinyxml.h>




namespace { namespace check_ITEM_PATH { using lc_type=ManifestXMLParser::Item; static_assert(__builtin_offsetof(lc_type, path)==0, "Check ITEM_PATH offset"); } }
namespace { namespace check_ITEM_TYPE { using lc_type=ManifestXMLParser::Item; static_assert(__builtin_offsetof(lc_type, type)==32, "Check ITEM_TYPE offset"); } }
namespace { namespace check_ITEM_HASH { using lc_type=ManifestXMLParser::Item; static_assert(__builtin_offsetof(lc_type, hash)==64, "Check ITEM_HASH offset"); } }
namespace { namespace check_BUILDER_RESULT_DEST { using lc_type=ManifestXMLParser::BuilderResult; static_assert(__builtin_offsetof(lc_type, dest)==0, "Check BUILDER_RESULT_DEST offset"); } }
namespace { namespace check_BUILDER_RESULT_DEST_HASH { using lc_type=ManifestXMLParser::BuilderResult; static_assert(__builtin_offsetof(lc_type, dest_hash)==32, "Check BUILDER_RESULT_DEST_HASH offset"); } }
namespace { namespace check_BUILDER_RESULT_BUILDER { using lc_type=ManifestXMLParser::BuilderResult; static_assert(__builtin_offsetof(lc_type, builder)==64, "Check BUILDER_RESULT_BUILDER offset"); } }
namespace { namespace check_BUILDER_RESULT_BUILDER_VERSION { using lc_type=ManifestXMLParser::BuilderResult; static_assert(__builtin_offsetof(lc_type, builder_version)==96, "Check BUILDER_RESULT_BUILDER_VERSION offset"); } }
namespace { namespace check_BUILDER_RESULT_TYPE { using lc_type=ManifestXMLParser::BuilderResult; static_assert(__builtin_offsetof(lc_type, type)==128, "Check BUILDER_RESULT_TYPE offset"); } }
namespace { namespace check_BUILDER_RESULT_SUCCESS { using lc_type=ManifestXMLParser::BuilderResult; static_assert(__builtin_offsetof(lc_type, success)==160, "Check BUILDER_RESULT_SUCCESS offset"); } }
namespace { namespace check_BUILDER_RESULT_FRESH_BUILT { using lc_type=ManifestXMLParser::BuilderResult; static_assert(__builtin_offsetof(lc_type, fresh_built)==161, "Check BUILDER_RESULT_FRESH_BUILT offset"); } }
namespace { namespace check_BUILDER_RESULT_ITEMS { using lc_type=ManifestXMLParser::BuilderResult; static_assert(__builtin_offsetof(lc_type, items)==168, "Check BUILDER_RESULT_ITEMS offset"); } }
namespace { namespace check_GENERATOR_RESULT_DEST { using lc_type=ManifestXMLParser::GeneratorResult; static_assert(__builtin_offsetof(lc_type, dest)==0, "Check GENERATOR_RESULT_DEST offset"); } }
namespace { namespace check_GENERATOR_RESULT_DEST_HASH { using lc_type=ManifestXMLParser::GeneratorResult; static_assert(__builtin_offsetof(lc_type, dest_hash)==32, "Check GENERATOR_RESULT_DEST_HASH offset"); } }
namespace { namespace check_GENERATOR_RESULT_GENERATOR { using lc_type=ManifestXMLParser::GeneratorResult; static_assert(__builtin_offsetof(lc_type, generator)==64, "Check GENERATOR_RESULT_GENERATOR offset"); } }
namespace { namespace check_GENERATOR_RESULT_GENERATOR_VERSION { using lc_type=ManifestXMLParser::GeneratorResult; static_assert(__builtin_offsetof(lc_type, generator_version)==96, "Check GENERATOR_RESULT_GENERATOR_VERSION offset"); } }
namespace { namespace check_GENERATOR_RESULT_TYPE { using lc_type=ManifestXMLParser::GeneratorResult; static_assert(__builtin_offsetof(lc_type, type)==128, "Check GENERATOR_RESULT_TYPE offset"); } }
namespace { namespace check_GENERATOR_RESULT_SUCCESS { using lc_type=ManifestXMLParser::GeneratorResult; static_assert(__builtin_offsetof(lc_type, success)==160, "Check GENERATOR_RESULT_SUCCESS offset"); } }
namespace { namespace check_GENERATOR_RESULT_FRESH_BUILT { using lc_type=ManifestXMLParser::GeneratorResult; static_assert(__builtin_offsetof(lc_type, fresh_built)==161, "Check GENERATOR_RESULT_FRESH_BUILT offset"); } }
namespace { namespace check_MANIFEST_BUILDER_RESULTS { using lc_type=ManifestXMLParser::Manifest; static_assert(__builtin_offsetof(lc_type, builder_results)==0, "Check MANIFEST_BUILDER_RESULTS offset"); } }
namespace { namespace check_MANIFEST_GENERATOR_RESULTS { using lc_type=ManifestXMLParser::Manifest; static_assert(__builtin_offsetof(lc_type, generator_results)==24, "Check MANIFEST_GENERATOR_RESULTS offset"); } }
namespace { namespace check_MANIFEST_XML_PARSER_MANIFEST { using lc_type=ManifestXMLParser; static_assert(__builtin_offsetof(lc_type, manifest)==8, "Check MANIFEST_XML_PARSER_MANIFEST offset"); } }
static_assert(
    sizeof(ManifestXMLParser::Item)==96 &&
    __builtin_offsetof(ManifestXMLParser::Item,path)==0 &&
    std::is_same<decltype(ManifestXMLParser::Item::path),std::string>::value &&
    __builtin_offsetof(ManifestXMLParser::Item,type)==32 &&
    std::is_same<decltype(ManifestXMLParser::Item::type),std::string>::value &&
    __builtin_offsetof(ManifestXMLParser::Item,hash)==64 &&
    std::is_same<decltype(ManifestXMLParser::Item::hash),std::string>::value, "Check ManifestXMLParser::Item destruction");
static_assert(
    sizeof(ManifestXMLParser::GeneratorResult)==168 &&
    __builtin_offsetof(ManifestXMLParser::GeneratorResult,dest)==0 &&
    std::is_same<decltype(ManifestXMLParser::GeneratorResult::dest),std::string>::value &&
    __builtin_offsetof(ManifestXMLParser::GeneratorResult,dest_hash)==32 &&
    std::is_same<decltype(ManifestXMLParser::GeneratorResult::dest_hash),std::string>::value &&
    __builtin_offsetof(ManifestXMLParser::GeneratorResult,generator)==64 &&
    std::is_same<decltype(ManifestXMLParser::GeneratorResult::generator),std::string>::value &&
    __builtin_offsetof(ManifestXMLParser::GeneratorResult,generator_version)==96 &&
    std::is_same<decltype(ManifestXMLParser::GeneratorResult::generator_version),std::string>::value &&
    __builtin_offsetof(ManifestXMLParser::GeneratorResult,type)==128 &&
    std::is_same<decltype(ManifestXMLParser::GeneratorResult::type),std::string>::value, "Check ManifestXMLParser::GeneratorResult destruction");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::vector<ManifestXMLParser::BuilderResult>) == 24, "container ABI");
static_assert(sizeof(std::vector<ManifestXMLParser::GeneratorResult>) == 24, "container ABI");
static_assert(sizeof(std::vector<ManifestXMLParser::Item>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(resources, manifest_xml_parser_clear, ManifestXMLParser, &ManifestXMLParser::Clear, LichField::none);

static_assert(sizeof(ManifestXMLParser::Manifest)==48 && sizeof(ManifestXMLParser::BuilderResult)==192 && sizeof(ManifestXMLParser::GeneratorResult)==168 && sizeof(ManifestXMLParser::Item)==96, "Manifest record sizes");

static_assert(sizeof(ManifestXMLParser)==56,"parser storage");
