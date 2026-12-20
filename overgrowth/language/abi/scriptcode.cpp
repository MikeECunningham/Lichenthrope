// Lichenthrope, altered bindings for AngelScript 2.32 as_scriptcode. See ../LICENSE.
#include <cstdarg>
#include "support.h"
/*
   AngelCode Scripting Library
   Copyright (c) 2003-2015 Andreas Jonsson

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
// as_scriptcode.cpp
//
// A container class for the script code to be compiled
//

#include "as_config.h"
#include "as_scriptcode.h"

BEGIN_AS_NAMESPACE



END_AS_NAMESPACE

namespace { namespace check_AS_C_SCRIPT_CODE_LINE_OFFSET { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, lineOffset)==48, "Check AS_C_SCRIPT_CODE_LINE_OFFSET offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_CODE { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, code)==24, "Check AS_C_SCRIPT_CODE_CODE offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_CODE_LENGTH { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, codeLength)==32, "Check AS_C_SCRIPT_CODE_CODE_LENGTH offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_SHARED_CODE { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, sharedCode)==40, "Check AS_C_SCRIPT_CODE_SHARED_CODE offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_NAME { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_SCRIPT_CODE_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_LINE_POSITIONS { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, linePositions)==56, "Check AS_C_SCRIPT_CODE_LINE_POSITIONS offset"); } }
