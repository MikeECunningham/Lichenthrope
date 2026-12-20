// ABI storage, native library calls and class dispatch for Graphics/palette.
// Game logic lives in ../src/graphics/palette.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: palette.cpp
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
#include "palette.h"

#include <Internal/memwrite.h>

#include <tinyxml.h>


namespace { namespace check_LABELED_COLOR_LABEL { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, label)==0, "Check LABELED_COLOR_LABEL offset"); } }
namespace { namespace check_LABELED_COLOR_COLOR { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, color)==32, "Check LABELED_COLOR_COLOR offset"); } }
namespace { namespace check_LABELED_COLOR_CHANNEL { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, channel)==44, "Check LABELED_COLOR_CHANNEL offset"); } }
static_assert(
    sizeof(LabeledColor)==48 &&
    __builtin_offsetof(LabeledColor,label)==0 &&
    std::is_same<decltype(LabeledColor::label),std::string>::value, "Check LabeledColor destruction");
static_assert(sizeof(LabeledColor)==48 && __builtin_offsetof(LabeledColor,label)==0 && sizeof(decltype(LabeledColor::label))==32, "Check labeled_color defaults");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(LabeledColor)==48, "Rust element width");
