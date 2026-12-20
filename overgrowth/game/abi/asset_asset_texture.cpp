// ABI storage, native library calls and class dispatch for Asset/Asset/texture.
// Game logic lives in ../src/asset/asset/texture.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: texture.cpp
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
#include "texture.h"

#include <Graphics/textureref.h>
#include <Graphics/textures.h>



namespace { namespace check_TEXTURE_ASSET_ID { using lc_type=TextureAsset; static_assert(__builtin_offsetof(lc_type, id)==56, "Check TEXTURE_ASSET_ID offset"); } }

static_assert(sizeof(TextureAsset)==64 && alignof(TextureAsset)==8,"asset object storage");
