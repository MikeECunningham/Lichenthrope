// ABI storage, native library calls and class dispatch for Compat/UNIX/unix_compat.
// Game logic lives in ../src/compat/unix/unix_compat.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: unix_compat.cpp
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
#if !PLATFORM_UNIX
#error Do not compile this.
#endif
#include "unix_compat.h"

#include <Compat/compat.h>
#include <Compat/fileio.h>

#include <Internal/common.h>
#include <Internal/filesystem.h>

#include <Memory/allocation.h>
#include <Logging/logdata.h>

#include <sys/types.h>
#include <sys/stat.h>
#include <fcntl.h>
#include <dirent.h>
#include <unistd.h>

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>

#if 1
#define dprintf printf
#else
static inline void dprintf(const char *fmt, ...) {}
#endif

void chdirToBasePath(const char *argv0);

// TODO: figure out long-term solution for case-sensitivity

// end of unix_compat.cpp ...

namespace { namespace check_DIRENT_D_NAME { using lc_type=dirent; static_assert(__builtin_offsetof(lc_type, d_name)==19, "Check DIRENT_D_NAME offset"); } }
namespace { namespace check_STAT_ST_MODE { using lc_type=struct stat; static_assert(__builtin_offsetof(lc_type, st_mode)==24, "Check STAT_ST_MODE offset"); } }
namespace { namespace check_STAT_ST_INO { using lc_type=struct stat; static_assert(__builtin_offsetof(lc_type, st_ino)==8, "Check STAT_ST_INO offset"); } }
namespace { namespace check_STAT_ST_DEV { using lc_type=struct stat; static_assert(__builtin_offsetof(lc_type, st_dev)==0, "Check STAT_ST_DEV offset"); } }

static_assert(sizeof(char) == 1 && std::is_trivially_destructible<char>::value, "Rust allocation layout");
