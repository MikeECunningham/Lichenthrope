// ABI storage, native library calls and class dispatch for Graphics/textureatlas.
// Game logic lives in ../src/graphics/textureatlas.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: textureatlas.cpp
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
#include "textureatlas.h"

#include <Graphics/graphics.h>
#include <Graphics/shaders.h>

#include <Math/ivec2math.h>
#include <Logging/logdata.h>
#include <Internal/profiler.h>
#include <Utility/stacktrace.h>
#include <Main/engine.h>

#include <algorithm>


namespace { namespace check_TEXTURE_ATLAS_DIM { using lc_type=TextureAtlas; static_assert(__builtin_offsetof(lc_type, dim)==88, "Check TEXTURE_ATLAS_DIM offset"); } }
namespace { namespace check_ATLAS_NODE_DIM { using lc_type=AtlasNodeTree::AtlasNode; static_assert(__builtin_offsetof(lc_type, dim)==56, "Check ATLAS_NODE_DIM offset"); } }
namespace { namespace check_TEXTURE_ATLAS_ATLAS_TEXTURE { using lc_type=TextureAtlas; static_assert(__builtin_offsetof(lc_type, atlas_texture)==84, "Check TEXTURE_ATLAS_ATLAS_TEXTURE offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_TEXTURE_ATLAS_REF_SOURCE { using lc_type=TextureAtlasRef; static_assert(__builtin_offsetof(lc_type, source)==32, "Check TEXTURE_ATLAS_REF_SOURCE offset"); } }
namespace { namespace check_TEXTURE_ATLAS_REF_POS { using lc_type=TextureAtlasRef; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check TEXTURE_ATLAS_REF_POS offset"); } }
namespace { namespace check_ATLAS_NODE_REF_NODE { using lc_type=AtlasNodeTree::AtlasNodeRef; static_assert(__builtin_offsetof(lc_type, node)==8, "Check ATLAS_NODE_REF_NODE offset"); } }
namespace { namespace check_ATLAS_NODE_POS { using lc_type=AtlasNodeTree::AtlasNode; static_assert(__builtin_offsetof(lc_type, pos)==48, "Check ATLAS_NODE_POS offset"); } }
namespace { namespace check_TEXTURE_ATLAS_DIRTY_NODES { using lc_type=TextureAtlas; static_assert(__builtin_offsetof(lc_type, dirtyNodes)==0, "Check TEXTURE_ATLAS_DIRTY_NODES offset"); } }
namespace { namespace check_TEXTURE_ATLAS_REF_DIM { using lc_type=TextureAtlasRef; static_assert(__builtin_offsetof(lc_type, dim)==8, "Check TEXTURE_ATLAS_REF_DIM offset"); } }
namespace { namespace check_TEXTURE_ATLAS_REF_UV_START { using lc_type=TextureAtlasRef; static_assert(__builtin_offsetof(lc_type, uv_start)==16, "Check TEXTURE_ATLAS_REF_UV_START offset"); } }
namespace { namespace check_TEXTURE_ATLAS_REF_UV_SIZE { using lc_type=TextureAtlasRef; static_assert(__builtin_offsetof(lc_type, uv_size)==24, "Check TEXTURE_ATLAS_REF_UV_SIZE offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<std::string, AtlasNodeTree::AtlasNode *>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::string, AtlasNodeTree::AtlasNode *>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }

static_assert(sizeof(std::pair<std::string, AtlasNodeTree::AtlasNode *>)==40, "Rust element width");

static_assert(sizeof(ivec2) == 8, "Rust vector assignment");

static_assert(__builtin_offsetof(AtlasNodeTree, data) == 8 && sizeof(((AtlasNodeTree*)nullptr)->data) == 8, "Check ATLAS_NODE_TREE_ROOT view");

static_assert(sizeof(TextureAtlasRef) == 40, "Rust construction layout");

static_assert(sizeof(vec2)==8 && sizeof(ivec2)==8, "Rust fixed array layout");

static_assert(sizeof(TextureAtlas)==96,"atlas storage");
