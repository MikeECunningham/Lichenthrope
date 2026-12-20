// ABI storage, native library calls and class dispatch for Internal/path_set.
// Game logic lives in ../src/internal/path_set.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: path_set.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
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
#include "path_set.h"

#include <Asset/Asset/image_sampler.h>
#include <Graphics/textures.h>
#include <Main/engine.h>


#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::set<std::string>>::Node)==64 && sizeof(lc::TreeLayout<std::set<std::string>>::Value)==32, "Rust Tree node");
