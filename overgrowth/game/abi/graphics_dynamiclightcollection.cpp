// ABI storage, native library calls and class dispatch for Graphics/dynamiclightcollection.
// Game logic lives in ../src/graphics/dynamiclightcollection.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: dynamiclightcollection.cpp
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
#include "dynamiclightcollection.hpp"

#include <Graphics/camera.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/graphics.h>
#include <Graphics/shaders.h>
#include <Graphics/sky.h>
#include <Graphics/textures.h>

#include <Physics/bulletworld.h>
#include <Internal/profiler.h>
#include <Game/hardcoded_assets.h>
#include <Math/vec3math.h>
#include <Wrappers/glm.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>

#include <cfloat>




namespace { namespace check_DYNAMIC_LIGHT_COLLECTION_NEXT_ID { using lc_type=DynamicLightCollection; static_assert(__builtin_offsetof(lc_type, next_id)==24, "Check DYNAMIC_LIGHT_COLLECTION_NEXT_ID offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS { using lc_type=DynamicLightCollection; static_assert(__builtin_offsetof(lc_type, dynamic_lights)==0, "Check DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_POS { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, pos)==4, "Check DYNAMIC_LIGHT_POS offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_ID { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, id)==0, "Check DYNAMIC_LIGHT_ID offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_COLOR { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, color)==16, "Check DYNAMIC_LIGHT_COLOR offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_RADIUS { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, radius)==28, "Check DYNAMIC_LIGHT_RADIUS offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(DynamicLight)==32, "Rust element width");

static_assert(sizeof(DynamicLightCollection)==32,"Rust DynamicLightCollection");

static_assert(sizeof(DynamicLight)==32,"Dynamic light stride");
