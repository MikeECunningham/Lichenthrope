// ABI storage, native library calls and class dispatch for Asset/Asset/averagecolorasset.
// Game logic lives in ../src/asset/asset/averagecolorasset.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: averagecolorasset.cpp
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
#include "averagecolorasset.h"

#include <Internal/integer.h>
#include <Internal/cachefile.h>
#include <Internal/error.h>

#include <Compat/fileio.h>
#include <Graphics/bytecolor.h>

#include <string>
#include <cstdio>
#include <cstdlib>

using std::string;



namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_AVERAGE_COLOR_MODSOURCE { using lc_type=AverageColor; static_assert(__builtin_offsetof(lc_type, modsource_)==56, "Check AVERAGE_COLOR_MODSOURCE offset"); } }
namespace { namespace check_AVERAGE_COLOR_COLOR { using lc_type=AverageColor; static_assert(__builtin_offsetof(lc_type, color_)==60, "Check AVERAGE_COLOR_COLOR offset"); } }

static_assert(sizeof(ModID) == 4 && std::is_trivially_copyable<ModID>::value, "Rust value assignment");

static_assert(sizeof(CacheFile::ScopedFileCloser) == sizeof(void*), "Rust construction layout");

static_assert(sizeof(AverageColor)==80 && alignof(AverageColor)==8,"asset object storage");
