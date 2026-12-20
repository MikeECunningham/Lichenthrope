// ABI storage, native library calls and class dispatch for Graphics/decaltextures.
// Game logic lives in ../src/graphics/decaltextures.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: decaltextures.cpp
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
#include "decaltextures.h"

#include <Internal/config.h>
#include <Internal/hardware_specs.h>
#include <Internal/profiler.h>

#include <Main/engine.h>
#include <Math/ivec2math.h>
#include <Logging/logdata.h>

#include <cmath>

extern bool kUseDecalNormals;

// We define this because windows is missing log2
double Log2(double n);

static_assert(sizeof(DecalTexture)==112 && sizeof(AtlasNodeTree)==24 && sizeof(TextureAtlasRef)==40, "decal storage");

namespace { namespace check_DECAL_TEXTURES_INITIALIZED { using lc_type=DecalTextures; static_assert(__builtin_offsetof(lc_type, initialized)==32, "Check DECAL_TEXTURES_INITIALIZED offset"); } }
namespace { namespace check_DECAL_TEXTURE_COLORNODE_REF { using lc_type=DecalTexture; static_assert(__builtin_offsetof(lc_type, colornode_ref)==0, "Check DECAL_TEXTURE_COLORNODE_REF offset"); } }
namespace { namespace check_DECAL_TEXTURES_COLORNODETREE { using lc_type=DecalTextures; static_assert(__builtin_offsetof(lc_type, colornodetree)==0, "Check DECAL_TEXTURES_COLORNODETREE offset"); } }
namespace { namespace check_DECAL_TEXTURE_NORMALNODE_REF { using lc_type=DecalTexture; static_assert(__builtin_offsetof(lc_type, normalnode_ref)==16, "Check DECAL_TEXTURE_NORMALNODE_REF offset"); } }
namespace { namespace check_DECAL_TEXTURES_NORMALNODETREE { using lc_type=DecalTextures; static_assert(__builtin_offsetof(lc_type, normalnodetree)==8, "Check DECAL_TEXTURES_NORMALNODETREE offset"); } }
namespace { namespace check_DECAL_TEXTURES_COLORATLAS { using lc_type=DecalTextures; static_assert(__builtin_offsetof(lc_type, coloratlas)==16, "Check DECAL_TEXTURES_COLORATLAS offset"); } }
namespace { namespace check_DECAL_TEXTURES_NORMALATLAS { using lc_type=DecalTextures; static_assert(__builtin_offsetof(lc_type, normalatlas)==24, "Check DECAL_TEXTURES_NORMALATLAS offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_TEXTURE_ATLAS_ATLAS_TEXTURE { using lc_type=TextureAtlas; static_assert(__builtin_offsetof(lc_type, atlas_texture)==84, "Check TEXTURE_ATLAS_ATLAS_TEXTURE offset"); } }
namespace { namespace check_DECAL_TEXTURE_COLOR_TEXTURE_REF { using lc_type=DecalTexture; static_assert(__builtin_offsetof(lc_type, color_texture_ref)==32, "Check DECAL_TEXTURE_COLOR_TEXTURE_REF offset"); } }
namespace { namespace check_DECAL_TEXTURE_NORMAL_TEXTURE_REF { using lc_type=DecalTexture; static_assert(__builtin_offsetof(lc_type, normal_texture_ref)==72, "Check DECAL_TEXTURE_NORMAL_TEXTURE_REF offset"); } }
static_assert(sizeof(AtlasNodeTree)==24, "Check atlas_node_tree delete");
static_assert(sizeof(kUseDecalNormals) == 1, "Global layout of kUseDecalNormals");
static_assert(sizeof(TextureAtlas)==96 && alignof(TextureAtlas)<=alignof(long double), "Check TextureAtlas allocation");
static_assert(sizeof(DecalTextures)==40 && alignof(DecalTextures)<=alignof(long double), "Check DecalTextures allocation");
static_assert(sizeof(DecalTextures)==40, "Check decal_textures delete");
static_assert(sizeof(AtlasNodeTree::AtlasNodeRef) == 16 && alignof(AtlasNodeTree::AtlasNodeRef) <= 16 &&
              std::is_trivially_copy_constructible<AtlasNodeTree::AtlasNodeRef>::value && std::is_trivially_destructible<AtlasNodeTree::AtlasNodeRef>::value);

static_assert(sizeof(AtlasNodeTree::AtlasNodeRef) == 16 && std::is_trivially_copyable<AtlasNodeTree::AtlasNodeRef>::value, "Rust value assignment");
