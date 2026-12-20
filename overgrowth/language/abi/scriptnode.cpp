// Lichenthrope, altered bindings for AngelScript 2.32 as_scriptnode. See ../LICENSE.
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
// as_scriptnode.cpp
//
// A node in the script tree built by the parser for compilation
//

#include "as_scriptnode.h"
#include "as_scriptengine.h"

BEGIN_AS_NAMESPACE

END_AS_NAMESPACE

namespace { namespace check_AS_C_SCRIPT_NODE_NODE_TYPE { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, nodeType)==0, "Check AS_C_SCRIPT_NODE_NODE_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_TYPE { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenType)==4, "Check AS_C_SCRIPT_NODE_TOKEN_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_POS { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenPos)==8, "Check AS_C_SCRIPT_NODE_TOKEN_POS offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_LENGTH { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenLength)==16, "Check AS_C_SCRIPT_NODE_TOKEN_LENGTH offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_PARENT { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, parent)==24, "Check AS_C_SCRIPT_NODE_PARENT offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_NEXT { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, next)==32, "Check AS_C_SCRIPT_NODE_NEXT offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_PREV { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, prev)==40, "Check AS_C_SCRIPT_NODE_PREV offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_FIRST_CHILD { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, firstChild)==48, "Check AS_C_SCRIPT_NODE_FIRST_CHILD offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_LAST_CHILD { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, lastChild)==56, "Check AS_C_SCRIPT_NODE_LAST_CHILD offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_MEMORY_MGR { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, memoryMgr)==16, "Check AS_C_SCRIPT_ENGINE_MEMORY_MGR offset"); } }
namespace { namespace check_S_TOKEN_TYPE { using lc_type=sToken; static_assert(__builtin_offsetof(lc_type, type)==0, "Check S_TOKEN_TYPE offset"); } }
