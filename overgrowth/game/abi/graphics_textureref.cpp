// ABI storage, native library calls and class dispatch for Graphics/textureref.
// Game logic lives in ../src/graphics/textureref.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: textureref.cpp
//      Developer: Wolfire Games LLC
//    Description: TextureRef is used for generated textures. TextureAssetRef
//                 for data-related loaded textures.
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
#include "textureref.h"

#include <Graphics/textures.h>

using namespace PhoenixTextures;


namespace { namespace check_TEXTURE_REF_ID { using lc_type=TextureRef; static_assert(__builtin_offsetof(lc_type, id)==0, "Check TEXTURE_REF_ID offset"); } }
static_assert(sizeof(TextureRef)==4 && alignof(TextureRef)==4);
