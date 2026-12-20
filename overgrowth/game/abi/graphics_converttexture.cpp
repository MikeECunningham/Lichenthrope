// ABI storage, native library calls and class dispatch for Graphics/converttexture.
// Game logic lives in ../src/graphics/converttexture.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: converttexture.cpp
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
#include "converttexture.h"

#include <Internal/common.h>
#include <Internal/checksum.h>
#include <Internal/filesystem.h>
#include <Internal/datemodified.h>
#include <Internal/error.h>

#include <Compat/fileio.h>
#include <Compat/compat.h>

#include <Images/stbimage_wrapper.h>
#include <Logging/logdata.h>

#include <cstring>
#include <sstream>
#include <string>

using std::endl;
using std::ostringstream;
using std::string;

extern const int overgrowth_dds_cache_version;
extern const char* overgrowth_dds_cache_intro;


static_assert(sizeof(overgrowth_dds_cache_intro) == 8, "Global layout of overgrowth_dds_cache_intro");
static_assert(sizeof(overgrowth_dds_cache_version) == 4, "Global layout of overgrowth_dds_cache_version");
