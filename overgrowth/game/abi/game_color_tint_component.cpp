// ABI storage, native library calls and class dispatch for Game/color_tint_component.
// Game logic lives in ../src/game/color_tint_component.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: color_tint_component.cpp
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

#include <Game/color_tint_component.h>
#include <Game/EntityDescription.h>

#include <Internal/memwrite.h>
#include <Editors/save_state.h>

#include <tinyxml.h>


namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_TINT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, tint_)==12, "Check COLOR_TINT_COMPONENT_TINT offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_OVERBRIGHT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, overbright_)==24, "Check COLOR_TINT_COMPONENT_OVERBRIGHT offset"); } }

static_assert(sizeof(ColorTintComponent)==32 && __builtin_offsetof(ColorTintComponent,tint_)==12 &&
              __builtin_offsetof(ColorTintComponent,overbright_)==24 && Phoenix::Component::COLOR_TINT==0,
              "color defaults");
