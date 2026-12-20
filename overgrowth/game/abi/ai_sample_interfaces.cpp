// ABI storage, native library calls and class dispatch for AI/sample_interfaces.
// Game logic lives in ../src/ai/sample_interfaces.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: sample_interfaces.h
//      Developer: Wolfire Games LLC
//         Author:
//    Description:
//        License: zlib
//-----------------------------------------------------------------------------

#define _USE_MATH_DEFINES
#include <math.h>
#include <stdio.h>
#include <stdarg.h>
#include "sample_interfaces.h"
#include "Recast.h"
#include <cstring>
#include <Compat/fileio.h>

#ifdef WIN32
#define snprintf _snprintf
#endif

////////////////////////////////////////////////////////////////////////////////////////////////////


// Virtual functions for custom implementations.




namespace { namespace check_BUILD_CONTEXT_M_MESSAGE_COUNT { using lc_type=BuildContext; static_assert(__builtin_offsetof(lc_type, m_messageCount)==8016, "Check BUILD_CONTEXT_M_MESSAGE_COUNT offset"); } }
namespace { namespace check_BUILD_CONTEXT_M_TEXT_POOL_SIZE { using lc_type=BuildContext; static_assert(__builtin_offsetof(lc_type, m_textPoolSize)==16020, "Check BUILD_CONTEXT_M_TEXT_POOL_SIZE offset"); } }
namespace { namespace check_BUILD_CONTEXT_M_TEXT_POOL { using lc_type=BuildContext; static_assert(__builtin_offsetof(lc_type, m_textPool)==8020, "Check BUILD_CONTEXT_M_TEXT_POOL offset"); } }
namespace { namespace check_BUILD_CONTEXT_M_MESSAGES { using lc_type=BuildContext; static_assert(__builtin_offsetof(lc_type, m_messages)==16, "Check BUILD_CONTEXT_M_MESSAGES offset"); } }
namespace { namespace check_FILE_IO_M_FP { using lc_type=FileIO; static_assert(__builtin_offsetof(lc_type, m_fp)==8, "Check FILE_IO_M_FP offset"); } }
namespace { namespace check_FILE_IO_M_MODE { using lc_type=FileIO; static_assert(__builtin_offsetof(lc_type, m_mode)==16, "Check FILE_IO_M_MODE offset"); } }

static_assert(sizeof(BuildContext)==16024 && sizeof(FileIO)==24 &&
              sizeof(rcContext)==16 && sizeof(duFileIO)==8, "Recast interfaces");
