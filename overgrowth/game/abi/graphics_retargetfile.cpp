// ABI storage, native library calls and class dispatch for Graphics/retargetfile.
// Game logic lives in ../src/graphics/retargetfile.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: retargetfile.cpp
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
#include <algorithm>
#include "retargetfile.h"

#include <Internal/error.h>
#include <Internal/common.h>
#include <Internal/filesystem.h>

#include <Memory/allocation.h>
#include <XML/xml_helper.h>

#include <tinyxml.h>


namespace { namespace check_ANIMATION_RETARGETER_PATH { using lc_type=AnimationRetargeter; static_assert(__builtin_offsetof(lc_type, path)==0, "Check ANIMATION_RETARGETER_PATH offset"); } }
namespace { namespace check_ANIMATION_RETARGETER_DATE_MODIFIED { using lc_type=AnimationRetargeter; static_assert(__builtin_offsetof(lc_type, date_modified)==32, "Check ANIMATION_RETARGETER_DATE_MODIFIED offset"); } }
namespace { namespace check_ANIMATION_RETARGETER_ANIM_SKELETON { using lc_type=AnimationRetargeter; static_assert(__builtin_offsetof(lc_type, anim_skeleton)==88, "Check ANIMATION_RETARGETER_ANIM_SKELETON offset"); } }
namespace { namespace check_ANIMATION_RETARGETER_ANIM_NO_RETARGET { using lc_type=AnimationRetargeter; static_assert(__builtin_offsetof(lc_type, anim_no_retarget)==40, "Check ANIMATION_RETARGETER_ANIM_NO_RETARGET offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, bool>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }

#include "tree_node.h"

static_assert(sizeof(std::_Rb_tree_node<std::map<std::string,bool>::value_type>)==72);
