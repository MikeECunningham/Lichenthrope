// Lichenthrope, altered bindings for AngelScript 2.32 as_variablescope. See ../LICENSE.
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
// as_variablescope.cpp
//
// A manager class for variable declarations
//

#include "as_config.h"

#include "as_variablescope.h"

BEGIN_AS_NAMESPACE



END_AS_NAMESPACE

namespace { namespace check_AS_C_VARIABLE_SCOPE_PARENT { using lc_type=asCVariableScope; static_assert(__builtin_offsetof(lc_type, parent)==0, "Check AS_C_VARIABLE_SCOPE_PARENT offset"); } }
namespace { namespace check_AS_C_VARIABLE_SCOPE_IS_BREAK_SCOPE { using lc_type=asCVariableScope; static_assert(__builtin_offsetof(lc_type, isBreakScope)==8, "Check AS_C_VARIABLE_SCOPE_IS_BREAK_SCOPE offset"); } }
namespace { namespace check_AS_C_VARIABLE_SCOPE_IS_CONTINUE_SCOPE { using lc_type=asCVariableScope; static_assert(__builtin_offsetof(lc_type, isContinueScope)==9, "Check AS_C_VARIABLE_SCOPE_IS_CONTINUE_SCOPE offset"); } }
namespace { namespace check_AS_C_VARIABLE_SCOPE_VARIABLES { using lc_type=asCVariableScope; static_assert(__builtin_offsetof(lc_type, variables)==16, "Check AS_C_VARIABLE_SCOPE_VARIABLES offset"); } }
namespace { namespace check_S_VARIABLE_NAME { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, name)==0, "Check S_VARIABLE_NAME offset"); } }
namespace { namespace check_S_VARIABLE_TYPE { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, type)==24, "Check S_VARIABLE_TYPE offset"); } }
namespace { namespace check_S_VARIABLE_STACK_OFFSET { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, stackOffset)==48, "Check S_VARIABLE_STACK_OFFSET offset"); } }
namespace { namespace check_S_VARIABLE_IS_INITIALIZED { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, isInitialized)==52, "Check S_VARIABLE_IS_INITIALIZED offset"); } }
namespace { namespace check_S_VARIABLE_IS_PURE_CONSTANT { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, isPureConstant)==53, "Check S_VARIABLE_IS_PURE_CONSTANT offset"); } }
namespace { namespace check_S_VARIABLE_ON_HEAP { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, onHeap)==64, "Check S_VARIABLE_ON_HEAP offset"); } }
static_assert(sizeof(sVariable) == 72, "Compiler record layout");
