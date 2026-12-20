// ABI storage, native library calls and class dispatch for XML/Parsers/activemodsparser.
// Game logic lives in ../src/xml/parsers/activemodsparser.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: activemodsparser.cpp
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
#include "activemodsparser.h"

#include <Internal/checksum.h>
#include <Internal/filesystem.h>

#include <Utility/commonregex.h>
#include <Utility/strings.h>

#include <XML/xml_helper.h>
#include <Logging/logdata.h>

#include <tinyxml.h>



namespace { namespace check_ACTIVE_MODS_PARSER_LOAD_CHECKSUM { using lc_type=ActiveModsParser; static_assert(__builtin_offsetof(lc_type, load_checksum)==8, "Check ACTIVE_MODS_PARSER_LOAD_CHECKSUM offset"); } }
namespace { namespace check_MOD_INSTANCE_ID { using lc_type=ActiveModsParser::ModInstance; static_assert(__builtin_offsetof(lc_type, id)==0, "Check MOD_INSTANCE_ID offset"); } }
namespace { namespace check_MOD_INSTANCE_ACTIVATED { using lc_type=ActiveModsParser::ModInstance; static_assert(__builtin_offsetof(lc_type, activated)==72, "Check MOD_INSTANCE_ACTIVATED offset"); } }
namespace { namespace check_MOD_INSTANCE_MODSOURCE { using lc_type=ActiveModsParser::ModInstance; static_assert(__builtin_offsetof(lc_type, modsource)==68, "Check MOD_INSTANCE_MODSOURCE offset"); } }
namespace { namespace check_MOD_INSTANCE_VERSION { using lc_type=ActiveModsParser::ModInstance; static_assert(__builtin_offsetof(lc_type, version)==73, "Check MOD_INSTANCE_VERSION offset"); } }
namespace { namespace check_ACTIVE_MODS_PARSER_MOD_INSTANCES { using lc_type=ActiveModsParser; static_assert(__builtin_offsetof(lc_type, mod_instances)==16, "Check ACTIVE_MODS_PARSER_MOD_INSTANCES offset"); } }
namespace { namespace check_ACTIVE_MODS_PARSER_SAVE_CHECKSUM { using lc_type=ActiveModsParser; static_assert(__builtin_offsetof(lc_type, save_checksum)==10, "Check ACTIVE_MODS_PARSER_SAVE_CHECKSUM offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<ActiveModsParser::ModInstance>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ActiveModsParser::ModInstance)==108, "Rust element width");

static_assert(sizeof(ActiveModsParser)==40,"parser storage");
