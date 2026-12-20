// ABI storage, native library calls and class dispatch for Compat/Linux/linux_compat.
// Game logic lives in ../src/compat/linux/linux_compat.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: linux_compat.cpp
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
#include <Compat/platform.h>
#if !PLATFORM_LINUX
#error Do not compile this.
#endif

#include <Compat/compat.h>

#include <sys/sendfile.h>
#include <sys/types.h>
#include <sys/stat.h>
#include <unistd.h>
#include <fcntl.h>

#if defined(PLATFORM_64)

#else
int os_copyfile(const char *source, const char *dest) {
    return -1;
}
#endif

namespace { namespace check_STAT_ST_DEV { using lc_type=struct stat; static_assert(__builtin_offsetof(lc_type, st_dev)==0, "Check STAT_ST_DEV offset"); } }
namespace { namespace check_STAT_ST_ATIM { using lc_type=struct stat; static_assert(__builtin_offsetof(lc_type, st_atim)==72, "Check STAT_ST_ATIM offset"); } }
namespace { namespace check_STAT_ST_MTIM { using lc_type=struct stat; static_assert(__builtin_offsetof(lc_type, st_mtim)==88, "Check STAT_ST_MTIM offset"); } }
namespace { namespace check_STAT_ST_CTIM { using lc_type=struct stat; static_assert(__builtin_offsetof(lc_type, st_ctim)==104, "Check STAT_ST_CTIM offset"); } }
namespace { namespace check_STAT_ST_SIZE { using lc_type=struct stat; static_assert(__builtin_offsetof(lc_type, st_size)==48, "Check STAT_ST_SIZE offset"); } }
