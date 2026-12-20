// ABI storage, native library calls and class dispatch for Logging/logdata.
// Game logic lives in ../src/logging/logdata.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: logdata.cpp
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

#include <Logging/logdata.h>

#include <Utility/strings.h>

#include <sstream>
#include <iomanip>

#include <cassert>
#include <cstdio>
#include <cstdarg>

using std::setw;
using std::strcmp;
using std::strcpy;
using std::string;
using std::stringstream;
using std::strlen;
using std::strncpy;










namespace { namespace check_LOG_DATA_M_TYPE { using lc_type=LogSystem::LogData; static_assert(__builtin_offsetof(lc_type, m_type)==8200, "Check LOG_DATA_M_TYPE offset"); } }
namespace { namespace check_LOG_DATA_M_MESSAGE_POS { using lc_type=LogSystem::LogData; static_assert(__builtin_offsetof(lc_type, m_message_pos)==8192, "Check LOG_DATA_M_MESSAGE_POS offset"); } }
namespace { namespace check_LOG_DATA_M_MESSAGE { using lc_type=LogSystem::LogData; static_assert(__builtin_offsetof(lc_type, m_message)==0, "Check LOG_DATA_M_MESSAGE offset"); } }
namespace { namespace check_LOG_DATA_M_FILENAME { using lc_type=LogSystem::LogData; static_assert(__builtin_offsetof(lc_type, m_filename)==8207, "Check LOG_DATA_M_FILENAME offset"); } }
namespace { namespace check_LOG_DATA_M_PREFIX { using lc_type=LogSystem::LogData; static_assert(__builtin_offsetof(lc_type, m_prefix)==8204, "Check LOG_DATA_M_PREFIX offset"); } }
namespace { namespace check_LOG_DATA_M_LINE { using lc_type=LogSystem::LogData; static_assert(__builtin_offsetof(lc_type, m_line)==8272, "Check LOG_DATA_M_LINE offset"); } }
static_assert(sizeof(LogSystem::enabledLogTypes) == 4, "Global layout of LogSystem::enabledLogTypes");
