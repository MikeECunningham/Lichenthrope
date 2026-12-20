// ABI storage, native library calls and class dispatch for XML/Parsers/jobxmlparser.
// Game logic lives in ../src/xml/parsers/jobxmlparser.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: jobxmlparser.cpp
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
#include "jobxmlparser.h"

#include <Utility/commonregex.h>
#include <Logging/logdata.h>
#include <XML/xml_helper.h>

#include <tinyxml.h>



namespace { namespace check_JOB_XML_PARSER_INPUTS { using lc_type=JobXMLParser; static_assert(__builtin_offsetof(lc_type, inputs)==8, "Check JOB_XML_PARSER_INPUTS offset"); } }
namespace { namespace check_SEARCHER_TYPE_PATTERN_RE { using lc_type=JobXMLParser::Searcher; static_assert(__builtin_offsetof(lc_type, type_pattern_re)==8, "Check SEARCHER_TYPE_PATTERN_RE offset"); } }
namespace { namespace check_SEARCHER_PATH_ENDING { using lc_type=JobXMLParser::Searcher; static_assert(__builtin_offsetof(lc_type, path_ending)==40, "Check SEARCHER_PATH_ENDING offset"); } }
namespace { namespace check_SEARCHER_SEARCHER { using lc_type=JobXMLParser::Searcher; static_assert(__builtin_offsetof(lc_type, searcher)==72, "Check SEARCHER_SEARCHER offset"); } }
namespace { namespace check_SEARCHER_ROW { using lc_type=JobXMLParser::Searcher; static_assert(__builtin_offsetof(lc_type, row)==0, "Check SEARCHER_ROW offset"); } }
namespace { namespace check_JOB_XML_PARSER_SEARCHERS { using lc_type=JobXMLParser; static_assert(__builtin_offsetof(lc_type, searchers)==32, "Check JOB_XML_PARSER_SEARCHERS offset"); } }
namespace { namespace check_ITEM_PATH { using lc_type=JobXMLParser::Item; static_assert(__builtin_offsetof(lc_type, path)==40, "Check ITEM_PATH offset"); } }
namespace { namespace check_ITEM_TYPE { using lc_type=JobXMLParser::Item; static_assert(__builtin_offsetof(lc_type, type)==8, "Check ITEM_TYPE offset"); } }
namespace { namespace check_ITEM_RECURSIVE { using lc_type=JobXMLParser::Item; static_assert(__builtin_offsetof(lc_type, recursive)==72, "Check ITEM_RECURSIVE offset"); } }
namespace { namespace check_ITEM_PATH_ENDING { using lc_type=JobXMLParser::Item; static_assert(__builtin_offsetof(lc_type, path_ending)==80, "Check ITEM_PATH_ENDING offset"); } }
namespace { namespace check_ITEM_ROW { using lc_type=JobXMLParser::Item; static_assert(__builtin_offsetof(lc_type, row)==0, "Check ITEM_ROW offset"); } }
namespace { namespace check_JOB_XML_PARSER_ITEMS { using lc_type=JobXMLParser; static_assert(__builtin_offsetof(lc_type, items)==56, "Check JOB_XML_PARSER_ITEMS offset"); } }
namespace { namespace check_BUILDER_TYPE_PATTERN_RE { using lc_type=JobXMLParser::Builder; static_assert(__builtin_offsetof(lc_type, type_pattern_re)==8, "Check BUILDER_TYPE_PATTERN_RE offset"); } }
namespace { namespace check_BUILDER_PATH_ENDING { using lc_type=JobXMLParser::Builder; static_assert(__builtin_offsetof(lc_type, path_ending)==40, "Check BUILDER_PATH_ENDING offset"); } }
namespace { namespace check_BUILDER_BUILDER { using lc_type=JobXMLParser::Builder; static_assert(__builtin_offsetof(lc_type, builder)==72, "Check BUILDER_BUILDER offset"); } }
namespace { namespace check_BUILDER_ROW { using lc_type=JobXMLParser::Builder; static_assert(__builtin_offsetof(lc_type, row)==0, "Check BUILDER_ROW offset"); } }
namespace { namespace check_JOB_XML_PARSER_BUILDERS { using lc_type=JobXMLParser; static_assert(__builtin_offsetof(lc_type, builders)==80, "Check JOB_XML_PARSER_BUILDERS offset"); } }
namespace { namespace check_GENERATOR_GENERATOR { using lc_type=JobXMLParser::Generator; static_assert(__builtin_offsetof(lc_type, generator)==8, "Check GENERATOR_GENERATOR offset"); } }
namespace { namespace check_GENERATOR_ROW { using lc_type=JobXMLParser::Generator; static_assert(__builtin_offsetof(lc_type, row)==0, "Check GENERATOR_ROW offset"); } }
namespace { namespace check_JOB_XML_PARSER_GENERATORS { using lc_type=JobXMLParser; static_assert(__builtin_offsetof(lc_type, generators)==104, "Check JOB_XML_PARSER_GENERATORS offset"); } }
static_assert(
    sizeof(JobXMLParser::Searcher)==104 &&
    __builtin_offsetof(JobXMLParser::Searcher,type_pattern_re)==8 &&
    std::is_same<decltype(JobXMLParser::Searcher::type_pattern_re),std::string>::value &&
    __builtin_offsetof(JobXMLParser::Searcher,path_ending)==40 &&
    std::is_same<decltype(JobXMLParser::Searcher::path_ending),std::string>::value &&
    __builtin_offsetof(JobXMLParser::Searcher,searcher)==72 &&
    std::is_same<decltype(JobXMLParser::Searcher::searcher),std::string>::value, "Check JobXMLParser::Searcher destruction");
static_assert(
    sizeof(JobXMLParser::Searcher)==104 &&
    __builtin_offsetof(JobXMLParser::Searcher,type_pattern_re)==8 &&
    sizeof(decltype(JobXMLParser::Searcher::type_pattern_re))==32 &&
    __builtin_offsetof(JobXMLParser::Searcher,path_ending)==40 &&
    sizeof(decltype(JobXMLParser::Searcher::path_ending))==32 &&
    __builtin_offsetof(JobXMLParser::Searcher,searcher)==72 &&
    sizeof(decltype(JobXMLParser::Searcher::searcher))==32, "Check searcher defaults");
static_assert(
    sizeof(JobXMLParser::Item)==112 &&
    __builtin_offsetof(JobXMLParser::Item,type)==8 &&
    std::is_same<decltype(JobXMLParser::Item::type),std::string>::value &&
    __builtin_offsetof(JobXMLParser::Item,path)==40 &&
    std::is_same<decltype(JobXMLParser::Item::path),std::string>::value &&
    __builtin_offsetof(JobXMLParser::Item,path_ending)==80 &&
    std::is_same<decltype(JobXMLParser::Item::path_ending),std::string>::value, "Check JobXMLParser::Item destruction");
static_assert(
    sizeof(JobXMLParser::Item)==112 &&
    __builtin_offsetof(JobXMLParser::Item,type)==8 &&
    sizeof(decltype(JobXMLParser::Item::type))==32 &&
    __builtin_offsetof(JobXMLParser::Item,path)==40 &&
    sizeof(decltype(JobXMLParser::Item::path))==32 &&
    __builtin_offsetof(JobXMLParser::Item,path_ending)==80 &&
    sizeof(decltype(JobXMLParser::Item::path_ending))==32, "Check job_item defaults");
static_assert(
    sizeof(JobXMLParser::Builder)==104 &&
    __builtin_offsetof(JobXMLParser::Builder,type_pattern_re)==8 &&
    std::is_same<decltype(JobXMLParser::Builder::type_pattern_re),std::string>::value &&
    __builtin_offsetof(JobXMLParser::Builder,path_ending)==40 &&
    std::is_same<decltype(JobXMLParser::Builder::path_ending),std::string>::value &&
    __builtin_offsetof(JobXMLParser::Builder,builder)==72 &&
    std::is_same<decltype(JobXMLParser::Builder::builder),std::string>::value, "Check JobXMLParser::Builder destruction");
static_assert(
    sizeof(JobXMLParser::Builder)==104 &&
    __builtin_offsetof(JobXMLParser::Builder,type_pattern_re)==8 &&
    sizeof(decltype(JobXMLParser::Builder::type_pattern_re))==32 &&
    __builtin_offsetof(JobXMLParser::Builder,path_ending)==40 &&
    sizeof(decltype(JobXMLParser::Builder::path_ending))==32 &&
    __builtin_offsetof(JobXMLParser::Builder,builder)==72 &&
    sizeof(decltype(JobXMLParser::Builder::builder))==32, "Check builder defaults");
static_assert(
    sizeof(JobXMLParser::Generator)==40 &&
    __builtin_offsetof(JobXMLParser::Generator,generator)==8 &&
    std::is_same<decltype(JobXMLParser::Generator::generator),std::string>::value, "Check JobXMLParser::Generator destruction");
static_assert(
    sizeof(JobXMLParser::Generator)==40 &&
    __builtin_offsetof(JobXMLParser::Generator,generator)==8 &&
    sizeof(decltype(JobXMLParser::Generator::generator))==32, "Check generator defaults");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(JobXMLParser::Builder)==104, "Rust element width");
static_assert(sizeof(JobXMLParser::Generator)==40, "Rust element width");
static_assert(sizeof(JobXMLParser::Item)==112, "Rust element width");
static_assert(sizeof(JobXMLParser::Searcher)==104, "Rust element width");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(tools, ti_xml_node_to_comment, TiXmlNode, static_cast<TiXmlComment* (TiXmlNode::*)()>(&TiXmlNode::ToComment), LichField::address);
LICH_SLOT(resources, parser_clear, XMLParserBase, &XMLParserBase::Clear, LichField::none);

static_assert(sizeof(JobXMLParser)==128,"parser storage");
