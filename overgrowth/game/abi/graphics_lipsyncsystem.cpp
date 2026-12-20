// ABI storage, native library calls and class dispatch for Graphics/lipsyncsystem.
// Game logic lives in ../src/graphics/lipsyncsystem.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: lipsyncsystem.cpp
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
#include "lipsyncsystem.h"

#include <Internal/filesystem.h>
#include <Compat/fileio.h>
#include <Internal/error.h>

#include <iostream>


namespace { namespace check_LIP_SYNC_SYSTEM_PHN2VIS { using lc_type=LipSyncSystem; static_assert(__builtin_offsetof(lc_type, phn2vis)==0, "Check LIP_SYNC_SYSTEM_PHN2VIS offset"); } }
namespace { namespace check_LIP_SYNC_SYSTEM_VIS2PHN { using lc_type=LipSyncSystem; static_assert(__builtin_offsetof(lc_type, vis2phn)==24, "Check LIP_SYNC_SYSTEM_VIS2PHN offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(std::map<int, std::string>)==48, "Rust element width");
static_assert(sizeof(std::map<std::string, int>)==48, "Rust element width");

static_assert(sizeof(LipSyncSystem)==48,"Rust lip sync mappings");
