// Lichenthrope, altered bindings for AngelScript 2.32 as_bytecode. See ../LICENSE.
#include <cstdarg>
#include "support.h"
/*
   AngelCode Scripting Library
   Copyright (c) 2003-2017 Andreas Jonsson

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
// as_bytecode.cpp
//
// A class for constructing the final byte code
//

#include <stdio.h> // fopen(), fprintf(), fclose()

#include "as_config.h"

#include "as_bytecode.h"
#include "as_debug.h" // mkdir()
#include "as_array.h"
#include "as_string.h"
#include "as_scriptengine.h"
#include "as_debug.h"

BEGIN_AS_NAMESPACE



//=============================================================================

//===================================================================


END_AS_NAMESPACE

namespace { namespace check_AS_C_BYTE_CODE_FIRST { using lc_type=asCByteCode; static_assert(__builtin_offsetof(lc_type, first)==72, "Check AS_C_BYTE_CODE_FIRST offset"); } }
namespace { namespace check_AS_C_BYTE_CODE_LAST { using lc_type=asCByteCode; static_assert(__builtin_offsetof(lc_type, last)==80, "Check AS_C_BYTE_CODE_LAST offset"); } }
namespace { namespace check_AS_C_BYTE_CODE_LARGEST_STACK_USED { using lc_type=asCByteCode; static_assert(__builtin_offsetof(lc_type, largestStackUsed)==64, "Check AS_C_BYTE_CODE_LARGEST_STACK_USED offset"); } }
namespace { namespace check_AS_C_BYTE_CODE_TEMPORARY_VARIABLES { using lc_type=asCByteCode; static_assert(__builtin_offsetof(lc_type, temporaryVariables)==88, "Check AS_C_BYTE_CODE_TEMPORARY_VARIABLES offset"); } }
namespace { namespace check_AS_C_BYTE_CODE_ENGINE { using lc_type=asCByteCode; static_assert(__builtin_offsetof(lc_type, engine)==96, "Check AS_C_BYTE_CODE_ENGINE offset"); } }
namespace { namespace check_AS_C_BYTE_INSTRUCTION_NEXT { using lc_type=asCByteInstruction; static_assert(__builtin_offsetof(lc_type, next)==0, "Check AS_C_BYTE_INSTRUCTION_NEXT offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_MEMORY_MGR { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, memoryMgr)==16, "Check AS_C_SCRIPT_ENGINE_MEMORY_MGR offset"); } }
namespace { namespace check_AS_C_BYTE_CODE_LINE_NUMBERS { using lc_type=asCByteCode; static_assert(__builtin_offsetof(lc_type, lineNumbers)==0, "Check AS_C_BYTE_CODE_LINE_NUMBERS offset"); } }
namespace { namespace check_AS_C_BYTE_INSTRUCTION_OP { using lc_type=asCByteInstruction; static_assert(__builtin_offsetof(lc_type, op)==16, "Check AS_C_BYTE_INSTRUCTION_OP offset"); } }
namespace { namespace check_AS_C_BYTE_INSTRUCTION_W_ARG { using lc_type=asCByteInstruction; static_assert(__builtin_offsetof(lc_type, wArg)==32, "Check AS_C_BYTE_INSTRUCTION_W_ARG offset"); } }
namespace { namespace check_AS_C_BYTE_INSTRUCTION_MARKED { using lc_type=asCByteInstruction; static_assert(__builtin_offsetof(lc_type, marked)==48, "Check AS_C_BYTE_INSTRUCTION_MARKED offset"); } }
namespace { namespace check_AS_C_BYTE_INSTRUCTION_STACK_SIZE { using lc_type=asCByteInstruction; static_assert(__builtin_offsetof(lc_type, stackSize)==52, "Check AS_C_BYTE_INSTRUCTION_STACK_SIZE offset"); } }
namespace { namespace check_AS_C_BYTE_INSTRUCTION_PREV { using lc_type=asCByteInstruction; static_assert(__builtin_offsetof(lc_type, prev)==8, "Check AS_C_BYTE_INSTRUCTION_PREV offset"); } }
namespace { namespace check_AS_C_BYTE_INSTRUCTION_SIZE { using lc_type=asCByteInstruction; static_assert(__builtin_offsetof(lc_type, size)==40, "Check AS_C_BYTE_INSTRUCTION_SIZE offset"); } }
namespace { namespace check_AS_C_BYTE_INSTRUCTION_ARG { using lc_type=asCByteInstruction; static_assert(__builtin_offsetof(lc_type, arg)==24, "Check AS_C_BYTE_INSTRUCTION_ARG offset"); } }
namespace { namespace check_AS_C_BYTE_INSTRUCTION_STACK_INC { using lc_type=asCByteInstruction; static_assert(__builtin_offsetof(lc_type, stackInc)==44, "Check AS_C_BYTE_INSTRUCTION_STACK_INC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_EP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, ep)==5592, "Check AS_C_SCRIPT_ENGINE_EP offset"); } }
namespace { namespace check_AS_C_BYTE_CODE_SECTION_IDXS { using lc_type=asCByteCode; static_assert(__builtin_offsetof(lc_type, sectionIdxs)==32, "Check AS_C_BYTE_CODE_SECTION_IDXS offset"); } }
namespace { namespace check_AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS { using lc_type=asSObjectVariableInfo; static_assert(__builtin_offsetof(lc_type, programPos)==0, "Check AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS offset"); } }
namespace { namespace check_AS_S_OBJECT_VARIABLE_INFO_VARIABLE_OFFSET { using lc_type=asSObjectVariableInfo; static_assert(__builtin_offsetof(lc_type, variableOffset)==4, "Check AS_S_OBJECT_VARIABLE_INFO_VARIABLE_OFFSET offset"); } }
namespace { namespace check_AS_S_OBJECT_VARIABLE_INFO_OPTION { using lc_type=asSObjectVariableInfo; static_assert(__builtin_offsetof(lc_type, option)==8, "Check AS_S_OBJECT_VARIABLE_INFO_OPTION offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SCRIPT_DATA { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, scriptData)==320, "Check AS_C_SCRIPT_FUNCTION_SCRIPT_DATA offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, objVariableInfo)==112, "Check SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_VARIABLES { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, variables)==160, "Check SCRIPT_FUNCTION_DATA_VARIABLES offset"); } }
namespace { namespace check_AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS { using lc_type=asSScriptVariable; static_assert(__builtin_offsetof(lc_type, declaredAtProgramPos)==52, "Check AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS offset"); } }

static_assert(sizeof(asSObjectVariableInfo) == 12, "Array element size");
static_assert(sizeof(asSObjectVariableInfo) == 12, "Operand layout");
