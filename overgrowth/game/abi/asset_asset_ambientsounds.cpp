// ABI storage, native library calls and class dispatch for Asset/Asset/ambientsounds.
// Game logic lives in ../src/asset/asset/ambientsounds.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: ambientsounds.cpp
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

#include "ambientsounds.h"

#include <Asset/Asset/soundgroup.h>

#include <XML/xml_helper.h>
#include <Math/enginemath.h>
#include <Logging/logdata.h>
#include <Main/engine.h>

#include <tinyxml.h>
#include <string>

using std::string;



namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_AMBIENT_SOUND_SUB_ERROR { using lc_type=AmbientSound; static_assert(__builtin_offsetof(lc_type, sub_error)==100, "Check AMBIENT_SOUND_SUB_ERROR offset"); } }
namespace { namespace check_AMBIENT_SOUND_SOUND_PATH { using lc_type=AmbientSound; static_assert(__builtin_offsetof(lc_type, sound_path)==56, "Check AMBIENT_SOUND_SOUND_PATH offset"); } }
namespace { namespace check_AMBIENT_SOUND_TYPE { using lc_type=AmbientSound; static_assert(__builtin_offsetof(lc_type, type)==88, "Check AMBIENT_SOUND_TYPE offset"); } }
namespace { namespace check_AMBIENT_SOUND_DELAY_MIN { using lc_type=AmbientSound; static_assert(__builtin_offsetof(lc_type, delay_min)==92, "Check AMBIENT_SOUND_DELAY_MIN offset"); } }
namespace { namespace check_AMBIENT_SOUND_DELAY_MAX { using lc_type=AmbientSound; static_assert(__builtin_offsetof(lc_type, delay_max)==96, "Check AMBIENT_SOUND_DELAY_MAX offset"); } }

static_assert(sizeof(AmbientSound)==104 && alignof(AmbientSound)==8,"asset object storage");
