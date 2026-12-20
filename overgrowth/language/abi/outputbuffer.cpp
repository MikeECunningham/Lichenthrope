// Lichenthrope, altered bindings for AngelScript 2.32 as_outputbuffer. See ../LICENSE.
#include <cstdarg>
#include "support.h"
/*
   AngelCode Scripting Library
   Copyright (c) 2003-2012 Andreas Jonsson

   This software is provided 'as-is', without any express or implied
   warranty. In no event will the authors be held liable for any
   damages arising from the use of this software.

   Permission is granted to anyone to use this software for any
   purpose, including commercial applications, and to alter it and
   redistribute it freely, subject to the following restrictions:

   1. The origin of this software must not be misrepresented; you
      must not claim that you wrote the original software. If you use
      this software in a product, an acknowledgment in the product
      documentation would be appreciated but is not required.

   2. Altered source versions must be plainly marked as such, and
      must not be misrepresented as being the original software.

   3. This notice may not be removed or altered from any source
      distribution.

   The original version of this library can be located at:
   http://www.angelcode.com/angelscript/

   Andreas Jonsson
   andreas@angelcode.com
*/

//
// as_outputbuffer.cpp
//
// This class appends strings to one large buffer that can later
// be sent to the real output stream
//

#include "as_config.h"

#include "as_outputbuffer.h"
#include "as_scriptengine.h"

BEGIN_AS_NAMESPACE


END_AS_NAMESPACE

namespace { namespace check_AS_C_OUTPUT_BUFFER_MESSAGES { using lc_type=asCOutputBuffer; static_assert(__builtin_offsetof(lc_type, messages)==0, "Check AS_C_OUTPUT_BUFFER_MESSAGES offset"); } }
namespace { namespace check_MESSAGE_T_SECTION { using lc_type=asCOutputBuffer::message_t; static_assert(__builtin_offsetof(lc_type, section)==0, "Check MESSAGE_T_SECTION offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_SECTION { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, section)==0, "Check AS_S_MESSAGE_INFO_SECTION offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_ROW { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, row)==8, "Check AS_S_MESSAGE_INFO_ROW offset"); } }
namespace { namespace check_MESSAGE_T_ROW { using lc_type=asCOutputBuffer::message_t; static_assert(__builtin_offsetof(lc_type, row)==24, "Check MESSAGE_T_ROW offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_COL { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, col)==12, "Check AS_S_MESSAGE_INFO_COL offset"); } }
namespace { namespace check_MESSAGE_T_COL { using lc_type=asCOutputBuffer::message_t; static_assert(__builtin_offsetof(lc_type, col)==28, "Check MESSAGE_T_COL offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_TYPE { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, type)==16, "Check AS_S_MESSAGE_INFO_TYPE offset"); } }
namespace { namespace check_MESSAGE_T_TYPE { using lc_type=asCOutputBuffer::message_t; static_assert(__builtin_offsetof(lc_type, type)==32, "Check MESSAGE_T_TYPE offset"); } }
namespace { namespace check_MESSAGE_T_MSG { using lc_type=asCOutputBuffer::message_t; static_assert(__builtin_offsetof(lc_type, msg)==40, "Check MESSAGE_T_MSG offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_MESSAGE { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, message)==24, "Check AS_S_MESSAGE_INFO_MESSAGE offset"); } }
namespace { namespace check_AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV { using lc_type=asSSystemFunctionInterface; static_assert(__builtin_offsetof(lc_type, callConv)==12, "Check AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV offset"); } }
static_assert(sizeof(asCOutputBuffer::message_t) == 64, "Compiler record layout");
