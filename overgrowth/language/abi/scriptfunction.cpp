// Lichenthrope, altered bindings for AngelScript 2.32 as_scriptfunction. See ../LICENSE.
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
// as_scriptfunction.cpp
//
// A container for a compiled script function
//

#include "as_config.h"
#include "as_scriptfunction.h"
#include "as_tokendef.h"
#include "as_scriptengine.h"
#include "as_callfunc.h"
#include "as_bytecode.h"
#include "as_texts.h"
#include "as_scriptnode.h"
#include "as_builder.h"
#include "as_scriptcode.h"

#include <cstdlib> // qsort

BEGIN_AS_NAMESPACE
static_assert(sizeof(asCScriptFunction)==344 && sizeof(asSListPatternNode)==24 &&
              sizeof(asSListPatternDataTypeNode)==48 && asLPT_TYPE==4);
END_AS_NAMESPACE

namespace { namespace check_AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, functionBehaviours)==624, "Check AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_ENGINE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, engine)==64, "Check AS_C_TYPE_INFO_ENGINE offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_FLAGS { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, flags)==48, "Check AS_C_TYPE_INFO_FLAGS offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, name)==8, "Check AS_C_TYPE_INFO_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredGlobalFuncs)==1360, "Check AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==1928, "Check AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, name)==72, "Check AS_C_SCRIPT_FUNCTION_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_RETURN_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, returnType)==96, "Check AS_C_SCRIPT_FUNCTION_RETURN_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcForDelegate)==304, "Check AS_C_SCRIPT_FUNCTION_FUNC_FOR_DELEGATE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, objForDelegate)==296, "Check AS_C_SCRIPT_FUNCTION_OBJ_FOR_DELEGATE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterTypes)==120, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, inOutFlags)==184, "Check AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, dontCleanUpOnException)==328, "Check AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, sysFuncIntf)==336, "Check AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF offset"); } }
namespace { namespace check_AS_S_SYSTEM_FUNCTION_INTERFACE_AUXILIARY { using lc_type=asSSystemFunctionInterface; static_assert(__builtin_offsetof(lc_type, auxiliary)==88, "Check AS_S_SYSTEM_FUNCTION_INTERFACE_AUXILIARY offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_OBJECT_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, objectType)==256, "Check AS_C_SCRIPT_FUNCTION_OBJECT_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_LIST_PATTERN { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, listPattern)==312, "Check AS_C_SCRIPT_FUNCTION_LIST_PATTERN offset"); } }
namespace { namespace check_AS_S_LIST_PATTERN_NODE_NEXT { using lc_type=asSListPatternNode; static_assert(__builtin_offsetof(lc_type, next)==16, "Check AS_S_LIST_PATTERN_NODE_NEXT offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_FIRST_CHILD { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, firstChild)==48, "Check AS_C_SCRIPT_NODE_FIRST_CHILD offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_NODE_TYPE { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, nodeType)==0, "Check AS_C_SCRIPT_NODE_NODE_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_POS { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenPos)==8, "Check AS_C_SCRIPT_NODE_TOKEN_POS offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_LENGTH { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenLength)==16, "Check AS_C_SCRIPT_NODE_TOKEN_LENGTH offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ENGINE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, engine)==24, "Check AS_C_SCRIPT_FUNCTION_ENGINE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, defaultNamespace)==5032, "Check AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_NEXT { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, next)==32, "Check AS_C_SCRIPT_NODE_NEXT offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNC_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcType)==272, "Check AS_C_SCRIPT_FUNCTION_FUNC_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, externalRefCount)==8, "Check AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_INTERNAL_REF_COUNT { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, internalRefCount)==12, "Check AS_C_SCRIPT_FUNCTION_INTERNAL_REF_COUNT offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SCRIPT_DATA { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, scriptData)==320, "Check AS_C_SCRIPT_FUNCTION_SCRIPT_DATA offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_MODULE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, module)==32, "Check AS_C_SCRIPT_FUNCTION_MODULE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SIGNATURE_ID { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, signatureId)==264, "Check AS_C_SCRIPT_FUNCTION_SIGNATURE_ID offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, vfTableIdx)==332, "Check AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_GC_FLAG { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, gcFlag)==16, "Check AS_C_SCRIPT_FUNCTION_GC_FLAG offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_USER_DATA { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, userData)==40, "Check AS_C_SCRIPT_FUNCTION_USER_DATA offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ID { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, id)==268, "Check AS_C_SCRIPT_FUNCTION_ID offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ACCESS_MASK { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, accessMask)==276, "Check AS_C_SCRIPT_FUNCTION_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_NAME_SPACES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, nameSpaces)==5256, "Check AS_C_SCRIPT_ENGINE_NAME_SPACES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME_SPACE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, nameSpace)==280, "Check AS_C_SCRIPT_FUNCTION_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcdefType)==288, "Check AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_GC { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, gc)==4432, "Check AS_C_SCRIPT_ENGINE_GC offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_STACK_NEEDED { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, stackNeeded)==144, "Check SCRIPT_FUNCTION_DATA_STACK_NEEDED offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_VARIABLE_SPACE { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, variableSpace)==32, "Check SCRIPT_FUNCTION_DATA_VARIABLE_SPACE offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, scriptSectionIdx)==224, "Check SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_DECLARED_AT { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, declaredAt)==228, "Check SCRIPT_FUNCTION_DATA_DECLARED_AT offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_JIT_FUNCTION { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, jitFunction)==152, "Check SCRIPT_FUNCTION_DATA_JIT_FUNCTION offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_VARIABLES { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, variables)==160, "Check SCRIPT_FUNCTION_DATA_VARIABLES offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_BYTE_CODE { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, byteCode)==0, "Check SCRIPT_FUNCTION_DATA_BYTE_CODE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, cleanFunctionFuncs)==5440, "Check AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS offset"); } }
namespace { namespace check_S_FUNCTION_CLEAN_TYPE { using lc_type=asCScriptEngine::SFunctionClean; static_assert(__builtin_offsetof(lc_type, type)==0, "Check S_FUNCTION_CLEAN_TYPE offset"); } }
namespace { namespace check_S_FUNCTION_CLEAN_CLEAN_FUNC { using lc_type=asCScriptEngine::SFunctionClean; static_assert(__builtin_offsetof(lc_type, cleanFunc)==8, "Check S_FUNCTION_CLEAN_CLEAN_FUNC offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, defaultArgs)==216, "Check AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_FUNCDEF { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, funcdef)==120, "Check AS_C_FUNCDEF_TYPE_FUNCDEF offset"); } }
namespace { namespace check_AS_C_MODULE_NAME { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, name)==8, "Check AS_C_MODULE_NAME offset"); } }
namespace { namespace check_AS_S_NAME_SPACE_NAME { using lc_type=asSNameSpace; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_NAME_SPACE_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_TRAITS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, traits)==248, "Check AS_C_SCRIPT_FUNCTION_TRAITS offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME_SPACE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, nameSpace)==32, "Check AS_C_TYPE_INFO_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_PARENT_CLASS { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, parentClass)==128, "Check AS_C_FUNCDEF_TYPE_PARENT_CLASS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterNames)==152, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES offset"); } }
namespace { namespace check_AS_S_LIST_PATTERN_NODE_TYPE { using lc_type=asSListPatternNode; static_assert(__builtin_offsetof(lc_type, type)==8, "Check AS_S_LIST_PATTERN_NODE_TYPE offset"); } }
namespace { namespace check_AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE { using lc_type=asSListPatternDataTypeNode; static_assert(__builtin_offsetof(lc_type, dataType)==24, "Check AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_LINE_NUMBERS { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, lineNumbers)==192, "Check SCRIPT_FUNCTION_DATA_LINE_NUMBERS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_SECTION_IDXS { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, sectionIdxs)==232, "Check SCRIPT_FUNCTION_DATA_SECTION_IDXS offset"); } }
namespace { namespace check_AS_S_SCRIPT_VARIABLE_NAME { using lc_type=asSScriptVariable; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_SCRIPT_VARIABLE_NAME offset"); } }
namespace { namespace check_AS_S_SCRIPT_VARIABLE_TYPE { using lc_type=asSScriptVariable; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_S_SCRIPT_VARIABLE_TYPE offset"); } }
namespace { namespace check_AS_C_THREAD_LOCAL_DATA_STRING { using lc_type=asCThreadLocalData; static_assert(__builtin_offsetof(lc_type, string)==32, "Check AS_C_THREAD_LOCAL_DATA_STRING offset"); } }
namespace { namespace check_AS_S_SCRIPT_VARIABLE_STACK_OFFSET { using lc_type=asSScriptVariable; static_assert(__builtin_offsetof(lc_type, stackOffset)==48, "Check AS_S_SCRIPT_VARIABLE_STACK_OFFSET offset"); } }
namespace { namespace check_AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS { using lc_type=asSScriptVariable; static_assert(__builtin_offsetof(lc_type, declaredAtProgramPos)==52, "Check AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, objVariablePos)==72, "Check SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, objVariableTypes)==40, "Check SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SIGNATURE_IDS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, signatureIds)==1992, "Check AS_C_SCRIPT_ENGINE_SIGNATURE_IDS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_STRING_FACTORY { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, stringFactory)==1576, "Check AS_C_SCRIPT_ENGINE_STRING_FACTORY offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_ID { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, id)==48, "Check AS_C_GLOBAL_PROPERTY_ID offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_JIT_COMPILER { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, jitCompiler)==5248, "Check AS_C_SCRIPT_ENGINE_JIT_COMPILER offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptSectionNames)==4336, "Check AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_GROUP_NAME { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, groupName)==0, "Check AS_C_CONFIG_GROUP_GROUP_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, engineRWLock)==5536, "Check AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, varAddressMap)==1864, "Check AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP offset"); } }
namespace { namespace check_AS_S_MAP_NODE_VALUE { using lc_type=asSMapNode<void *, asCGlobalProperty *>; static_assert(__builtin_offsetof(lc_type, value)==40, "Check AS_S_MAP_NODE_VALUE offset"); } }

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(language, c_script_engine_register_global_function_args, asCScriptEngine, &asCScriptEngine::RegisterGlobalFunction, LichField::word, LichField::address, LichField::address, LichField::word, LichField::address);
LICH_SLOT(language, c_script_function_get_engine, asCScriptFunction, &asCScriptFunction::GetEngine, LichField::address);
LICH_SLOT(language, i_script_engine_add_ref_script_object, asIScriptEngine, &asIScriptEngine::AddRefScriptObject, LichField::none, LichField::address, LichField::address);
LICH_SLOT(language, ijit_compiler_release_jit_function, asIJITCompiler, &asIJITCompiler::ReleaseJITFunction, LichField::none, LichField::address);
LICH_SLOT(language, c_script_function_get_byte_code, asCScriptFunction, &asCScriptFunction::GetByteCode, LichField::address, LichField::address);
LICH_SLOT(language, ijit_compiler_compile_function, asIJITCompiler, &asIJITCompiler::CompileFunction, LichField::word, LichField::address, LichField::address);
LICH_SLOT(language, c_script_engine_gc_enum_callback, asCScriptEngine, &asCScriptEngine::GCEnumCallback, LichField::none, LichField::address);
static_assert(sizeof(asCScriptFunction::ScriptFunctionData) == 264, "Operand layout");
