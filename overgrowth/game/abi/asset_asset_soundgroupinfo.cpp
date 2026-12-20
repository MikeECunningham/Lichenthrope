// ABI storage, native library calls and class dispatch for Asset/Asset/soundgroupinfo.
// Game logic lives in ../src/asset/asset/soundgroupinfo.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: soundgroupinfo.cpp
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
#include "soundgroupinfo.h"

#include <Internal/scoped_buffer.h>
#include <Internal/integer.h>

#include <XML/xml_helper.h>
#include <Logging/logdata.h>
#include <Utility/strings.h>
#include <Memory/allocation.h>

#include <tinyxml.h>

#include <sstream>



namespace { namespace check_SOUND_GROUP_INFO_NUM_VARIANTS { using lc_type=SoundGroupInfo; static_assert(__builtin_offsetof(lc_type, num_variants)==56, "Check SOUND_GROUP_INFO_NUM_VARIANTS offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_SOUND_GROUP_INFO_DELAY { using lc_type=SoundGroupInfo; static_assert(__builtin_offsetof(lc_type, delay)==60, "Check SOUND_GROUP_INFO_DELAY offset"); } }
namespace { namespace check_SOUND_GROUP_INFO_VOLUME { using lc_type=SoundGroupInfo; static_assert(__builtin_offsetof(lc_type, volume)==64, "Check SOUND_GROUP_INFO_VOLUME offset"); } }
namespace { namespace check_SOUND_GROUP_INFO_MAX_DISTANCE { using lc_type=SoundGroupInfo; static_assert(__builtin_offsetof(lc_type, max_distance)==68, "Check SOUND_GROUP_INFO_MAX_DISTANCE offset"); } }
namespace { namespace check_ALLOCATION_STACK { using lc_type=Allocation; static_assert(__builtin_offsetof(lc_type, stack)==0, "Check ALLOCATION_STACK offset"); } }

static_assert(sizeof(SoundGroupInfo)==72 && alignof(SoundGroupInfo)==8,"asset object storage");
