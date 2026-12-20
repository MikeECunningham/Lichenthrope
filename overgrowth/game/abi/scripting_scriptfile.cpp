// ABI storage, native library calls and class dispatch for Scripting/scriptfile.
// Game logic lives in ../src/scripting/scriptfile.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: scriptfile.cpp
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
#include "scriptfile.h"

#include <Internal/error.h>
#include <Internal/filesystem.h>
#include <Internal/stopwatch.h>
#include <Internal/returnpathutil.h>
#include <Internal/checksum.h>
#include <Internal/config.h>
#include <Internal/profiler.h>

#include <Scripting/scriptlogging.h>
#include <Compat/fileio.h>
#include <Main/engine.h>

#include <errno.h>
#include <algorithm>

using std::max;
using std::min;

extern std::string script_dir_path;

const int _num_script_open_tries = 10;

namespace { namespace check_SCRIPT_FILE_DEPENDENCIES { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, dependencies)==4184, "Check SCRIPT_FILE_DEPENDENCIES offset"); } }
namespace { namespace check_DEPENDENCY_PATH { using lc_type=Dependency; static_assert(__builtin_offsetof(lc_type, path)==0, "Check DEPENDENCY_PATH offset"); } }
namespace { namespace check_SCRIPT_FILE_CACHE_FILES { using lc_type=ScriptFileCache; static_assert(__builtin_offsetof(lc_type, files)==0, "Check SCRIPT_FILE_CACHE_FILES offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, ScriptFile>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_SCRIPT_FILE_PARENT { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, parent)==0, "Check SCRIPT_FILE_PARENT offset"); } }
namespace { namespace check_SCRIPT_FILE_UNEXPANDED_CONTENTS { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, unexpanded_contents)==8, "Check SCRIPT_FILE_UNEXPANDED_CONTENTS offset"); } }
namespace { namespace check_SCRIPT_FILE_FILE_PATH { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, file_path)==72, "Check SCRIPT_FILE_FILE_PATH offset"); } }
namespace { namespace check_DEPENDENCY_MODIFIED { using lc_type=Dependency; static_assert(__builtin_offsetof(lc_type, modified)==4112, "Check DEPENDENCY_MODIFIED offset"); } }
namespace { namespace check_SCRIPT_FILE_LATEST_MODIFICATION { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, latest_modification)==4232, "Check SCRIPT_FILE_LATEST_MODIFICATION offset"); } }
namespace { namespace check_SCRIPT_FILE_CONTENTS { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, contents)==40, "Check SCRIPT_FILE_CONTENTS offset"); } }
namespace { namespace check_SCRIPT_FILE_HASH { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, hash)==4240, "Check SCRIPT_FILE_HASH offset"); } }
namespace { namespace check_SCRIPT_FILE_FILE_RANGE { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, file_range)==4208, "Check SCRIPT_FILE_FILE_RANGE offset"); } }
namespace { namespace check_INCLUDE_FILE_RANGE_START { using lc_type=IncludeFileRange; static_assert(__builtin_offsetof(lc_type, start)==0, "Check INCLUDE_FILE_RANGE_START offset"); } }
namespace { namespace check_INCLUDE_FILE_RANGE_OFFSET { using lc_type=IncludeFileRange; static_assert(__builtin_offsetof(lc_type, offset)==4112, "Check INCLUDE_FILE_RANGE_OFFSET offset"); } }
namespace { namespace check_INCLUDE_FILE_RANGE_FILE_PATH { using lc_type=IncludeFileRange; static_assert(__builtin_offsetof(lc_type, file_path)==4, "Check INCLUDE_FILE_RANGE_FILE_PATH offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Dependency>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.

#include "tree_node.h"

static_assert(sizeof(IncludeFileRange)==4120 && offsetof(IncludeFileRange,file_path)==4 && offsetof(IncludeFileRange,offset)==4112 && offsetof(IncludeFileRange,length)==4116 && sizeof(Path)==4108 && std::is_trivially_copyable<Path>::value,"script line mapping");

static_assert(sizeof(LineFile)==4112 && offsetof(LineFile,line_number)==0 && offsetof(LineFile,file)==4);
static_assert(sizeof(Dependency)==4120 && sizeof(ScriptFile)==4248);
