// ABI storage, native library calls and class dispatch for Asset/Asset/animationeffect.
// Game logic lives in ../src/asset/asset/animationeffect.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: animationeffect.cpp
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

#include "animationeffect.h"

#include <Internal/timer.h>
#include <Internal/common.h>
#include <Internal/filesystem.h>

#include <Graphics/textures.h>
#include <Graphics/animationeffectsystem.h>

#include <XML/xml_helper.h>
#include <Logging/logdata.h>
#include <Main/engine.h>

#include <tinyxml.h>

#include <cstdio>
#include <string>

using std::string;






namespace { namespace check_ANIMATION_EFFECT_SUB_ERROR { using lc_type=AnimationEffect; static_assert(__builtin_offsetof(lc_type, sub_error)==116, "Check ANIMATION_EFFECT_SUB_ERROR offset"); } }
namespace { namespace check_ANIMATION_EFFECT_VIDEO_PATH { using lc_type=AnimationEffect; static_assert(__builtin_offsetof(lc_type, video_path)==56, "Check ANIMATION_EFFECT_VIDEO_PATH offset"); } }
namespace { namespace check_ANIMATION_EFFECT_FRAME_RATE { using lc_type=AnimationEffect; static_assert(__builtin_offsetof(lc_type, frame_rate)==112, "Check ANIMATION_EFFECT_FRAME_RATE offset"); } }
namespace { namespace check_ANIMATION_EFFECT_FRAMES { using lc_type=AnimationEffect; static_assert(__builtin_offsetof(lc_type, frames)==88, "Check ANIMATION_EFFECT_FRAMES offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_ANIMATION_EFFECT_READER_USE_THEORA { using lc_type=AnimationEffectReader; static_assert(__builtin_offsetof(lc_type, use_theora)==24, "Check ANIMATION_EFFECT_READER_USE_THEORA offset"); } }
namespace { namespace check_ANIMATION_EFFECT_READER_TIME { using lc_type=AnimationEffectReader; static_assert(__builtin_offsetof(lc_type, time)==0, "Check ANIMATION_EFFECT_READER_TIME offset"); } }
namespace { namespace check_ANIMATION_EFFECT_READER_AE_REF { using lc_type=AnimationEffectReader; static_assert(__builtin_offsetof(lc_type, ae_ref)==8, "Check ANIMATION_EFFECT_READER_AE_REF offset"); } }
namespace { namespace check_ANIMATION_EFFECT_READER_CLIP_TEX { using lc_type=AnimationEffectReader; static_assert(__builtin_offsetof(lc_type, clip_tex)==28, "Check ANIMATION_EFFECT_READER_CLIP_TEX offset"); } }

// Native value semantics used by view/vector.rs.

static_assert(sizeof(AnimationEffect)==120 && alignof(AnimationEffect)==8,"asset object storage");
