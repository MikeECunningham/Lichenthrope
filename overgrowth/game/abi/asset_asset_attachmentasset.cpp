// ABI storage, native library calls and class dispatch for Asset/Asset/attachmentasset.
// Game logic lives in ../src/asset/asset/attachmentasset.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: attachementasset.cpp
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
#include "attachmentasset.h"

#include <XML/xml_helper.h>
#include <Logging/logdata.h>

#include <tinyxml.h>

#include <string>

using std::string;



namespace { namespace check_ATTACHMENT_ANIM { using lc_type=Attachment; static_assert(__builtin_offsetof(lc_type, anim)==56, "Check ATTACHMENT_ANIM offset"); } }
namespace { namespace check_ATTACHMENT_IK_CHAIN_LABEL { using lc_type=Attachment; static_assert(__builtin_offsetof(lc_type, ik_chain_label)==88, "Check ATTACHMENT_IK_CHAIN_LABEL offset"); } }
namespace { namespace check_ATTACHMENT_IK_CHAIN_BONE { using lc_type=Attachment; static_assert(__builtin_offsetof(lc_type, ik_chain_bone)==120, "Check ATTACHMENT_IK_CHAIN_BONE offset"); } }
namespace { namespace check_ATTACHMENT_MIRROR_ALLOWED { using lc_type=Attachment; static_assert(__builtin_offsetof(lc_type, mirror_allowed)==124, "Check ATTACHMENT_MIRROR_ALLOWED offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }

static_assert(sizeof(Attachment)==128 && alignof(Attachment)==8,"asset object storage");
