// ABI storage, native library calls and class dispatch for Internal/filesystem.
// Game logic lives in ../src/internal/filesystem.rs.
#include "support.h"
#include "hash_node.h"
//-----------------------------------------------------------------------------
//           Name: filesystem.cpp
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

#include <Internal/modloading.h>
#include <Internal/profiler.h>
#include <Internal/checksum.h>
#include <Internal/datemodified.h>
#include <Internal/filesystem.h>
#include <Internal/common.h>
#include <Internal/error.h>

#include <Utility/assert.h>
#include <Utility/strings.h>

#include <Compat/fileio.h>
#include <Compat/compat.h>

#include <Memory/allocation.h>
#include <Logging/logdata.h>

#include <string>
#include <vector>
#include <sstream>
#include <cstring>
#include <iterator>
#include <set>
#include <algorithm>
#include <unordered_map>
#include <mutex>
#include <cerrno>

using std::endl;
using std::ifstream;
using std::ios;
using std::make_pair;
using std::pair;
using std::set;
using std::size_t;
using std::sort;
using std::streampos;
using std::string;
using std::stringstream;
using std::vector;

extern Paths vanilla_data_paths;
extern Paths mod_paths;
extern char write_path[kPathSize];
static_assert(sizeof(Paths)==525316 && alignof(Paths)==4);

extern const char* overgrowth_dds_cache_intro;
extern const int overgrowth_dds_cache_version;


// The case for looking for both the normal image and the converted became so common I felt the need for this simplification.

// Currently ignoring the modsource, should set it to the correct source if it's not null TODO

namespace {
}  // namespace

bool has_suffix(const string& str, const string& suffix);

/*
 * Smart-ish cache clearer, removes files of known types from the local write dir. Intended to function as a sort of sanitation fallback.
 */

namespace { namespace check_PATHS_MOD_PATH_IDS { using lc_type=Paths; static_assert(__builtin_offsetof(lc_type, mod_path_ids)==524288, "Check PATHS_MOD_PATH_IDS offset"); } }
namespace { namespace check_PATHS_NUM_PATHS { using lc_type=Paths; static_assert(__builtin_offsetof(lc_type, num_paths)==525312, "Check PATHS_NUM_PATHS offset"); } }
namespace { namespace check_PATHS_PATHS { using lc_type=Paths; static_assert(__builtin_offsetof(lc_type, paths)==0, "Check PATHS_PATHS offset"); } }
namespace { namespace check_PATH_ORIGINAL { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, original)==4, "Check PATH_ORIGINAL offset"); } }
namespace { namespace check_PATH_RESOLVED { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, resolved)==2052, "Check PATH_RESOLVED offset"); } }
namespace { namespace check_PATH_SOURCE { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, source)==4100, "Check PATH_SOURCE offset"); } }
namespace { namespace check_PATH_VALID { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, valid)==4104, "Check PATH_VALID offset"); } }
namespace { namespace check_PATH_MOD_SOURCE { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, mod_source)==0, "Check PATH_MOD_SOURCE offset"); } }
namespace { namespace check_MOD_INSTANCE_ID { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, id)==296, "Check MOD_INSTANCE_ID offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<std::string, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, bool>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<ModID>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<ModID>) == 24, "container ABI");
static_assert(sizeof(std::vector<unsigned char>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(std::pair<std::string, std::string>)==64, "Rust element width");
static_assert(sizeof(unsigned char) == 1, "Element size for unsigned char");

#include "hash_node.h"
static_assert(sizeof(std::string) == 32, "Element size for std::string");

static_assert(sizeof(Path) == 4108 && alignof(Path) == 4, "asset path layout");
static_assert(offsetof(Path, mod_source) == 0 && offsetof(Path, original) == 4, "module and name");
static_assert(offsetof(Path, resolved) == 2052 && offsetof(Path, source) == 4100, "resolved path");
static_assert(offsetof(Path, valid) == 4104 && std::is_trivially_copyable<Path>::value, "path copy");
static_assert(kAnyPath == 31, "default file search");

static_assert(sizeof(ModID) == 4 && std::is_trivially_copyable<ModID>::value, "Rust value assignment");
