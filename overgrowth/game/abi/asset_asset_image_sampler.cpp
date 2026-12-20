// ABI storage, native library calls and class dispatch for Asset/Asset/image_sampler.
// Game logic lives in ../src/asset/asset/image_sampler.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: image_sampler.cpp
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
#include "image_sampler.h"

#include <Asset/assetloaderrors.h>

#include <Internal/cachefile.h>
#include <Internal/common.h>
#include <Internal/filesystem.h>
#include <Internal/error.h>

#include <Compat/fileio.h>

#include <cerrno>
#include <sstream>
#include <cstring>
#include <algorithm>

using std::max;
using std::min;

namespace {

}


extern "C" void lich_detail_sample(const void*, size_t, int, int, float, float, bool, vec4&);


namespace { namespace check_IMAGE_SAMPLER_PIXELS { using lc_type=ImageSampler; static_assert(__builtin_offsetof(lc_type, pixels_)==64, "Check IMAGE_SAMPLER_PIXELS offset"); } }
namespace { namespace check_IMAGE_SAMPLER_WIDTH { using lc_type=ImageSampler; static_assert(__builtin_offsetof(lc_type, width_)==88, "Check IMAGE_SAMPLER_WIDTH offset"); } }
namespace { namespace check_IMAGE_SAMPLER_HEIGHT { using lc_type=ImageSampler; static_assert(__builtin_offsetof(lc_type, height_)==92, "Check IMAGE_SAMPLER_HEIGHT offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_IMAGE_SAMPLER_CHECKSUM { using lc_type=ImageSampler; static_assert(__builtin_offsetof(lc_type, checksum_)==96, "Check IMAGE_SAMPLER_CHECKSUM offset"); } }
namespace { namespace check_IMAGE_SAMPLER_MODSOURCE { using lc_type=ImageSampler; static_assert(__builtin_offsetof(lc_type, modsource_)==60, "Check IMAGE_SAMPLER_MODSOURCE offset"); } }
namespace { namespace check_IMAGE_SAMPLER_SUB_ERROR { using lc_type=ImageSampler; static_assert(__builtin_offsetof(lc_type, sub_error)==56, "Check IMAGE_SAMPLER_SUB_ERROR offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ImageSampler::byte4)==4, "Rust element width");

static_assert(sizeof(ModID) == 4 && std::is_trivially_copyable<ModID>::value, "Rust value assignment");

static_assert(sizeof(CacheFile::ScopedFileCloser) == sizeof(void*), "Rust construction layout");

static_assert(sizeof(ImageSampler)==104 && alignof(ImageSampler)==8,"asset object storage");
