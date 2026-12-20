// ABI storage, native library calls and class dispatch for Internal/zip_util.
// Game logic lives in ../src/internal/zip_util.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: zip_util.cpp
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
#include "zip_util.h"

// Keep the public game layout only. The archive and its directory are Rust values.
struct ExpandedZipEntry {
    const char* filename;
    const char* data;
    unsigned size;
};
static_assert(sizeof(ExpandedZipFile) == 32);
static_assert(sizeof(ExpandedZipEntry) == 24);
namespace { namespace check_EXPANDED_ZIP_FILE_BUF { using lc_type=ExpandedZipFile; static_assert(__builtin_offsetof(lc_type, buf)==0, "Check EXPANDED_ZIP_FILE_BUF offset"); } }
namespace { namespace check_EXPANDED_ZIP_FILE_FILENAME_BUF { using lc_type=ExpandedZipFile; static_assert(__builtin_offsetof(lc_type, filename_buf)==8, "Check EXPANDED_ZIP_FILE_FILENAME_BUF offset"); } }
namespace { namespace check_EXPANDED_ZIP_FILE_ENTRIES { using lc_type=ExpandedZipFile; static_assert(__builtin_offsetof(lc_type, entries)==16, "Check EXPANDED_ZIP_FILE_ENTRIES offset"); } }
namespace { namespace check_EXPANDED_ZIP_FILE_NUM_ENTRIES { using lc_type=ExpandedZipFile; static_assert(__builtin_offsetof(lc_type, num_entries)==24, "Check EXPANDED_ZIP_FILE_NUM_ENTRIES offset"); } }
namespace { namespace check_EXPANDED_ZIP_ENTRY_FILENAME { using lc_type=ExpandedZipEntry; static_assert(__builtin_offsetof(lc_type, filename)==0, "Check EXPANDED_ZIP_ENTRY_FILENAME offset"); } }
namespace { namespace check_EXPANDED_ZIP_ENTRY_DATA { using lc_type=ExpandedZipEntry; static_assert(__builtin_offsetof(lc_type, data)==8, "Check EXPANDED_ZIP_ENTRY_DATA offset"); } }
namespace { namespace check_EXPANDED_ZIP_ENTRY_SIZE { using lc_type=ExpandedZipEntry; static_assert(__builtin_offsetof(lc_type, size)==16, "Check EXPANDED_ZIP_ENTRY_SIZE offset"); } }
