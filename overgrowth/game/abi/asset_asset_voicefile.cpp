// ABI storage, native library calls and class dispatch for Asset/Asset/voicefile.
// Game logic lives in ../src/asset/asset/voicefile.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: voicefile.cpp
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
#include "voicefile.h"

#include <Asset/Asset/soundgroup.h>

#include <XML/xml_helper.h>
#include <Logging/logdata.h>
#include <Main/engine.h>

#include <tinyxml.h>



namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_VOICE_FILE_VOICE_PATHS { using lc_type=VoiceFile; static_assert(__builtin_offsetof(lc_type, voice_paths)==56, "Check VOICE_FILE_VOICE_PATHS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_VOICE_FILE_NULL_STRING { using lc_type=VoiceFile; static_assert(__builtin_offsetof(lc_type, null_string)==104, "Check VOICE_FILE_NULL_STRING offset"); } }

static_assert(sizeof(VoiceFile)==136 && alignof(VoiceFile)==8,"asset object storage");
