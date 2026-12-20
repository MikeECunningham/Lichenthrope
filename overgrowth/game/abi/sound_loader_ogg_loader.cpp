// ABI storage, native library calls and class dispatch for Sound/Loader/ogg_loader.
// Game logic lives in ../src/sound/loader/ogg_loader.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: ogg_loader.cpp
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

#include <Internal/error.h>
#include <Internal/filesystem.h>

#include <Sound/Loader/ogg_loader.h>
#include <Compat/fileio.h>
#include <Logging/logdata.h>

#include <cstring>
#include <cerrno>

#ifdef WIN32
static int _fseek64_wrap(FILE *f, ogg_int64_t off, int whence) {
    if (f == NULL) return (-1);
    return fseek(f, (long)off, whence);
}

static size_t do_read(void *a, size_t b, size_t c, void *d) {
    return fread(a, b, c, (FILE *)d);
}

#endif



namespace { namespace check_OGG_LOADER_M_OGG_FILE { using lc_type=oggLoader; static_assert(__builtin_offsetof(lc_type, m_ogg_file)==8, "Check OGG_LOADER_M_OGG_FILE offset"); } }
namespace { namespace check_OGG_LOADER_M_VORBIS_INFO { using lc_type=oggLoader; static_assert(__builtin_offsetof(lc_type, m_vorbis_info)==960, "Check OGG_LOADER_M_VORBIS_INFO offset"); } }
namespace { namespace check_OGG_LOADER_M_VORBIS_COMMENT { using lc_type=oggLoader; static_assert(__builtin_offsetof(lc_type, m_vorbis_comment)==968, "Check OGG_LOADER_M_VORBIS_COMMENT offset"); } }
namespace { namespace check_OGG_LOADER_ENDED { using lc_type=oggLoader; static_assert(__builtin_offsetof(lc_type, ended)==1016, "Check OGG_LOADER_ENDED offset"); } }
namespace { namespace check_OGG_LOADER_M_OGG_STREAM { using lc_type=oggLoader; static_assert(__builtin_offsetof(lc_type, m_ogg_stream)==16, "Check OGG_LOADER_M_OGG_STREAM offset"); } }
namespace { namespace check_VORBIS_INFO_CHANNELS { using lc_type=vorbis_info; static_assert(__builtin_offsetof(lc_type, channels)==4, "Check VORBIS_INFO_CHANNELS offset"); } }
namespace { namespace check_VORBIS_INFO_RATE { using lc_type=vorbis_info; static_assert(__builtin_offsetof(lc_type, rate)==8, "Check VORBIS_INFO_RATE offset"); } }

static_assert(sizeof(oggLoader)==1024 && alignof(oggLoader)==8);

static_assert(offsetof(oggLoader,m_path)==976);
static_assert(sizeof(Path)==4108 && alignof(Path)==4 && std::is_trivially_copyable<Path>::value);
