// Lichenthrope, altered bindings for AngelScript 2.32 as_restore. See ../LICENSE.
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
// as_restore.cpp
//
// Functions for saving and restoring module bytecode
// asCRestore was originally written by Dennis Bollyn, dennis@gyrbo.be

#include "as_config.h"
#include "as_restore.h"
#include "as_bytecode.h"
#include "as_scriptobject.h"
#include "as_texts.h"
#include "as_debug.h"

BEGIN_AS_NAMESPACE

// Macros for doing endianess agnostic bitmask serialization
#define SAVE_TO_BIT(dst, val, bit) ((dst) |= ((val) << (bit)))
#define LOAD_FROM_BIT(dst, val, bit) ((dst) = ((val) >> (bit)) & 1)

END_AS_NAMESPACE

namespace { namespace check_AS_C_READER_MODULE { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, module)==0, "Check AS_C_READER_MODULE offset"); } }
namespace { namespace check_AS_C_READER_STREAM { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, stream)==8, "Check AS_C_READER_STREAM offset"); } }
namespace { namespace check_AS_C_READER_ENGINE { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, engine)==16, "Check AS_C_READER_ENGINE offset"); } }
namespace { namespace check_AS_C_READER_USED_TYPE_IDS { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, usedTypeIds)==32, "Check AS_C_READER_USED_TYPE_IDS offset"); } }
namespace { namespace check_AS_C_READER_USED_TYPES { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, usedTypes)==64, "Check AS_C_READER_USED_TYPES offset"); } }
namespace { namespace check_AS_C_READER_USED_FUNCTIONS { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, usedFunctions)==96, "Check AS_C_READER_USED_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_READER_USED_GLOBAL_PROPERTIES { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, usedGlobalProperties)==128, "Check AS_C_READER_USED_GLOBAL_PROPERTIES offset"); } }
namespace { namespace check_AS_C_READER_USED_STRING_CONSTANTS { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, usedStringConstants)==160, "Check AS_C_READER_USED_STRING_CONSTANTS offset"); } }
namespace { namespace check_AS_C_READER_SAVED_FUNCTIONS { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, savedFunctions)==192, "Check AS_C_READER_SAVED_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_READER_SAVED_DATA_TYPES { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, savedDataTypes)==224, "Check AS_C_READER_SAVED_DATA_TYPES offset"); } }
namespace { namespace check_AS_C_READER_SAVED_STRINGS { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, savedStrings)==256, "Check AS_C_READER_SAVED_STRINGS offset"); } }
namespace { namespace check_AS_C_READER_ADJUST_BY_POS { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, adjustByPos)==288, "Check AS_C_READER_ADJUST_BY_POS offset"); } }
namespace { namespace check_AS_C_READER_ADJUST_NEGATIVE_STACK_BY_POS { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, adjustNegativeStackByPos)==320, "Check AS_C_READER_ADJUST_NEGATIVE_STACK_BY_POS offset"); } }
namespace { namespace check_AS_C_READER_USED_OBJECT_PROPERTIES { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, usedObjectProperties)==352, "Check AS_C_READER_USED_OBJECT_PROPERTIES offset"); } }
namespace { namespace check_AS_C_READER_EXISTING_SHARED { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, existingShared)==384, "Check AS_C_READER_EXISTING_SHARED offset"); } }
namespace { namespace check_AS_C_READER_DONT_TRANSLATE { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, dontTranslate)==448, "Check AS_C_READER_DONT_TRANSLATE offset"); } }
namespace { namespace check_AS_C_READER_LIST_ADJUSTERS { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, listAdjusters)==512, "Check AS_C_READER_LIST_ADJUSTERS offset"); } }
namespace { namespace check_AS_C_READER_ERROR { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, error)==25, "Check AS_C_READER_ERROR offset"); } }
namespace { namespace check_AS_C_READER_BYTES_READ { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, bytesRead)==28, "Check AS_C_READER_BYTES_READ offset"); } }
namespace { namespace check_AS_C_MODULE_SCRIPT_FUNCTIONS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==96, "Check AS_C_MODULE_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SCRIPT_DATA { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, scriptData)==320, "Check AS_C_SCRIPT_FUNCTION_SCRIPT_DATA offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_BYTE_CODE { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, byteCode)==0, "Check SCRIPT_FUNCTION_DATA_BYTE_CODE offset"); } }
namespace { namespace check_AS_C_MODULE_SCRIPT_GLOBALS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, scriptGlobals)==344, "Check AS_C_MODULE_SCRIPT_GLOBALS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_EP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, ep)==5592, "Check AS_C_SCRIPT_ENGINE_EP offset"); } }
namespace { namespace check_AS_C_READER_NO_DEBUG_INFO { using lc_type=asCReader; static_assert(__builtin_offsetof(lc_type, noDebugInfo)==24, "Check AS_C_READER_NO_DEBUG_INFO offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_STRING_FACTORY { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, stringFactory)==1576, "Check AS_C_SCRIPT_ENGINE_STRING_FACTORY offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, deferValidationOfTemplateTypes)==2176, "Check AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES offset"); } }
namespace { namespace check_AS_C_MODULE_ENUM_TYPES { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, enumTypes)==536, "Check AS_C_MODULE_ENUM_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, sharedScriptTypes)==4240, "Check AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, name)==8, "Check AS_C_TYPE_INFO_NAME offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME_SPACE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, nameSpace)==32, "Check AS_C_TYPE_INFO_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_FLAGS { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, flags)==48, "Check AS_C_TYPE_INFO_FLAGS offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_MODULE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, module)==72, "Check AS_C_TYPE_INFO_MODULE offset"); } }
namespace { namespace check_AS_C_MODULE_EXTERNAL_TYPES { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, externalTypes)==632, "Check AS_C_MODULE_EXTERNAL_TYPES offset"); } }
namespace { namespace check_AS_C_MODULE_CLASS_TYPES { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, classTypes)==504, "Check AS_C_MODULE_CLASS_TYPES offset"); } }
namespace { namespace check_AS_C_MODULE_FUNC_DEFS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, funcDefs)==600, "Check AS_C_MODULE_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_MODULE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, module)==32, "Check AS_C_SCRIPT_FUNCTION_MODULE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcdefType)==288, "Check AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_FUNC_DEFS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, funcDefs)==4304, "Check AS_C_SCRIPT_ENGINE_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_FUNCDEF { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, funcdef)==120, "Check AS_C_FUNCDEF_TYPE_FUNCDEF offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_PARENT_CLASS { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, parentClass)==128, "Check AS_C_FUNCDEF_TYPE_PARENT_CLASS offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, childFuncDefs)==288, "Check AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, name)==72, "Check AS_C_SCRIPT_FUNCTION_NAME offset"); } }
namespace { namespace check_AS_C_MODULE_TYPE_DEFS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, typeDefs)==568, "Check AS_C_MODULE_TYPE_DEFS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==1928, "Check AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_MODULE_EXTERNAL_FUNCTIONS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, externalFunctions)==664, "Check AS_C_MODULE_EXTERNAL_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ID { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, id)==268, "Check AS_C_SCRIPT_FUNCTION_ID offset"); } }
namespace { namespace check_AS_C_MODULE_GLOBAL_FUNCTIONS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, globalFunctions)==128, "Check AS_C_MODULE_GLOBAL_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_MODULE_BIND_INFORMATIONS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, bindInformations)==280, "Check AS_C_MODULE_BIND_INFORMATIONS offset"); } }
namespace { namespace check_S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE { using lc_type=sBindInfo; static_assert(__builtin_offsetof(lc_type, importedFunctionSignature)==0, "Check S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, freeImportedFunctionIdxs)==2056, "Check AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, importedFunctions)==2024, "Check AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS offset"); } }
namespace { namespace check_S_BIND_INFO_IMPORT_FROM_MODULE { using lc_type=sBindInfo; static_assert(__builtin_offsetof(lc_type, importFromModule)==8, "Check S_BIND_INFO_IMPORT_FROM_MODULE offset"); } }
namespace { namespace check_S_BIND_INFO_BOUND_FUNCTION_ID { using lc_type=sBindInfo; static_assert(__builtin_offsetof(lc_type, boundFunctionId)==32, "Check S_BIND_INFO_BOUND_FUNCTION_ID offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_BEH { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, beh)==320, "Check AS_C_OBJECT_TYPE_BEH offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, templateCallback)==36, "Check AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, sysFuncIntf)==336, "Check AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, templateSubTypes)==448, "Check AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNC_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcType)==272, "Check AS_C_SCRIPT_FUNCTION_FUNC_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_OBJECT_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, objectType)==256, "Check AS_C_SCRIPT_FUNCTION_OBJECT_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME_SPACE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, nameSpace)==280, "Check AS_C_SCRIPT_FUNCTION_NAME_SPACE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, constructors)==96, "Check AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_RETURN_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, returnType)==96, "Check AS_C_SCRIPT_FUNCTION_RETURN_TYPE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_FACTORIES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, factories)==64, "Check AS_S_TYPE_BEHAVIOUR_FACTORIES offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_LIST_FACTORY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, listFactory)==4, "Check AS_S_TYPE_BEHAVIOUR_LIST_FACTORY offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_DESTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, destruct)==20, "Check AS_S_TYPE_BEHAVIOUR_DESTRUCT offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredGlobalFuncs)==1360, "Check AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_NAME_SPACES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, nameSpaces)==5256, "Check AS_C_SCRIPT_ENGINE_NAME_SPACES offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_METHODS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, methods)==152, "Check AS_C_OBJECT_TYPE_METHODS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterTypes)==120, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, inOutFlags)==184, "Check AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, defaultArgs)==216, "Check AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, dontCleanUpOnException)==328, "Check AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_GC { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, gc)==4432, "Check AS_C_SCRIPT_ENGINE_GC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, functionBehaviours)==624, "Check AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_VARIABLE_SPACE { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, variableSpace)==32, "Check SCRIPT_FUNCTION_DATA_VARIABLE_SPACE offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, objVariablePos)==72, "Check SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, objVariableTypes)==40, "Check SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, objVariablesOnHeap)==104, "Check SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, objVariableInfo)==112, "Check SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO offset"); } }
namespace { namespace check_AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS { using lc_type=asSObjectVariableInfo; static_assert(__builtin_offsetof(lc_type, programPos)==0, "Check AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS offset"); } }
namespace { namespace check_AS_S_OBJECT_VARIABLE_INFO_VARIABLE_OFFSET { using lc_type=asSObjectVariableInfo; static_assert(__builtin_offsetof(lc_type, variableOffset)==4, "Check AS_S_OBJECT_VARIABLE_INFO_VARIABLE_OFFSET offset"); } }
namespace { namespace check_AS_S_OBJECT_VARIABLE_INFO_OPTION { using lc_type=asSObjectVariableInfo; static_assert(__builtin_offsetof(lc_type, option)==8, "Check AS_S_OBJECT_VARIABLE_INFO_OPTION offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_LINE_NUMBERS { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, lineNumbers)==192, "Check SCRIPT_FUNCTION_DATA_LINE_NUMBERS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_SECTION_IDXS { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, sectionIdxs)==232, "Check SCRIPT_FUNCTION_DATA_SECTION_IDXS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_VARIABLES { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, variables)==160, "Check SCRIPT_FUNCTION_DATA_VARIABLES offset"); } }
namespace { namespace check_AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS { using lc_type=asSScriptVariable; static_assert(__builtin_offsetof(lc_type, declaredAtProgramPos)==52, "Check AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS offset"); } }
namespace { namespace check_AS_S_SCRIPT_VARIABLE_STACK_OFFSET { using lc_type=asSScriptVariable; static_assert(__builtin_offsetof(lc_type, stackOffset)==48, "Check AS_S_SCRIPT_VARIABLE_STACK_OFFSET offset"); } }
namespace { namespace check_AS_S_SCRIPT_VARIABLE_NAME { using lc_type=asSScriptVariable; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_SCRIPT_VARIABLE_NAME offset"); } }
namespace { namespace check_AS_S_SCRIPT_VARIABLE_TYPE { using lc_type=asSScriptVariable; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_S_SCRIPT_VARIABLE_TYPE offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, scriptSectionIdx)==224, "Check SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_DECLARED_AT { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, declaredAt)==228, "Check SCRIPT_FUNCTION_DATA_DECLARED_AT offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterNames)==152, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, vfTableIdx)==332, "Check AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_SIZE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, size)==40, "Check AS_C_TYPE_INFO_SIZE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptTypeBehaviours)==136, "Check AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_CONSTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, construct)==12, "Check AS_S_TYPE_BEHAVIOUR_CONSTRUCT offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_FACTORY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, factory)==0, "Check AS_S_TYPE_BEHAVIOUR_FACTORY offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_ADDREF { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, addref)==28, "Check AS_S_TYPE_BEHAVIOUR_ADDREF offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_RELEASE { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, release)==32, "Check AS_S_TYPE_BEHAVIOUR_RELEASE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcEnumReferences)==52, "Check AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcGetFlag)==48, "Check AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcGetRefCount)==40, "Check AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcReleaseAllReferences)==56, "Check AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcSetFlag)==44, "Check AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_COPY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, copy)==24, "Check AS_S_TYPE_BEHAVIOUR_COPY offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, getWeakRefFlag)==60, "Check AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG offset"); } }
namespace { namespace check_AS_C_ENUM_TYPE_ENUM_VALUES { using lc_type=asCEnumType; static_assert(__builtin_offsetof(lc_type, enumValues)==120, "Check AS_C_ENUM_TYPE_ENUM_VALUES offset"); } }
namespace { namespace check_AS_S_ENUM_VALUE_NAME { using lc_type=asSEnumValue; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_ENUM_VALUE_NAME offset"); } }
namespace { namespace check_AS_S_ENUM_VALUE_VALUE { using lc_type=asSEnumValue; static_assert(__builtin_offsetof(lc_type, value)==24, "Check AS_S_ENUM_VALUE_VALUE offset"); } }
namespace { namespace check_AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE { using lc_type=asCTypedefType; static_assert(__builtin_offsetof(lc_type, aliasForType)==120, "Check AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_DERIVED_FROM { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, derivedFrom)==248, "Check AS_C_OBJECT_TYPE_DERIVED_FROM offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_INTERFACES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, interfaces)==184, "Check AS_C_OBJECT_TYPE_INTERFACES offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_INTERFACE_VFT_OFFSETS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, interfaceVFTOffsets)==216, "Check AS_C_OBJECT_TYPE_INTERFACE_VFT_OFFSETS offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, virtualFunctionTable)==256, "Check AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, templateSubTypes)==1704, "Check AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredGlobalProps)==1208, "Check AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_TYPE { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_C_GLOBAL_PROPERTY_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_PROPERTIES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, properties)==120, "Check AS_C_OBJECT_TYPE_PROPERTIES offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_NAME { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_OBJECT_PROPERTY_NAME offset"); } }
namespace { namespace check_S_OBJ_PROP_OBJ_TYPE { using lc_type=asCReader::SObjProp; static_assert(__builtin_offsetof(lc_type, objType)==0, "Check S_OBJ_PROP_OBJ_TYPE offset"); } }
namespace { namespace check_S_OBJ_PROP_PROP { using lc_type=asCReader::SObjProp; static_assert(__builtin_offsetof(lc_type, prop)==8, "Check S_OBJ_PROP_PROP offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_BYTE_OFFSET { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, byteOffset)==48, "Check AS_C_OBJECT_PROPERTY_BYTE_OFFSET offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, compositeOffset)==56, "Check AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isCompositeIndirect)==60, "Check AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_STACK { using lc_type=asCReader::SListAdjuster; static_assert(__builtin_offsetof(lc_type, stack)==0, "Check S_LIST_ADJUSTER_STACK offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_READER { using lc_type=asCReader::SListAdjuster; static_assert(__builtin_offsetof(lc_type, reader)==32, "Check S_LIST_ADJUSTER_READER offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_ALLOC_MEM_BC { using lc_type=asCReader::SListAdjuster; static_assert(__builtin_offsetof(lc_type, allocMemBC)==40, "Check S_LIST_ADJUSTER_ALLOC_MEM_BC offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_MAX_OFFSET { using lc_type=asCReader::SListAdjuster; static_assert(__builtin_offsetof(lc_type, maxOffset)==48, "Check S_LIST_ADJUSTER_MAX_OFFSET offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_PATTERN_TYPE { using lc_type=asCReader::SListAdjuster; static_assert(__builtin_offsetof(lc_type, patternType)==56, "Check S_LIST_ADJUSTER_PATTERN_TYPE offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_REPEAT_COUNT { using lc_type=asCReader::SListAdjuster; static_assert(__builtin_offsetof(lc_type, repeatCount)==64, "Check S_LIST_ADJUSTER_REPEAT_COUNT offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_LAST_OFFSET { using lc_type=asCReader::SListAdjuster; static_assert(__builtin_offsetof(lc_type, lastOffset)==68, "Check S_LIST_ADJUSTER_LAST_OFFSET offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_NEXT_OFFSET { using lc_type=asCReader::SListAdjuster; static_assert(__builtin_offsetof(lc_type, nextOffset)==72, "Check S_LIST_ADJUSTER_NEXT_OFFSET offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_NEXT_TYPE_ID { using lc_type=asCReader::SListAdjuster; static_assert(__builtin_offsetof(lc_type, nextTypeId)==88, "Check S_LIST_ADJUSTER_NEXT_TYPE_ID offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_ENGINE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, engine)==64, "Check AS_C_TYPE_INFO_ENGINE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_LIST_PATTERN { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, listPattern)==312, "Check AS_C_SCRIPT_FUNCTION_LIST_PATTERN offset"); } }
namespace { namespace check_AS_S_LIST_PATTERN_NODE_NEXT { using lc_type=asSListPatternNode; static_assert(__builtin_offsetof(lc_type, next)==16, "Check AS_S_LIST_PATTERN_NODE_NEXT offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_PATTERN_NODE { using lc_type=asCReader::SListAdjuster; static_assert(__builtin_offsetof(lc_type, patternNode)==80, "Check S_LIST_ADJUSTER_PATTERN_NODE offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET { using lc_type=asCReader::SListAdjuster; static_assert(__builtin_offsetof(lc_type, lastAdjustedOffset)==76, "Check S_LIST_ADJUSTER_LAST_ADJUSTED_OFFSET offset"); } }
namespace { namespace check_AS_S_LIST_PATTERN_NODE_TYPE { using lc_type=asSListPatternNode; static_assert(__builtin_offsetof(lc_type, type)==8, "Check AS_S_LIST_PATTERN_NODE_TYPE offset"); } }
namespace { namespace check_AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE { using lc_type=asSListPatternDataTypeNode; static_assert(__builtin_offsetof(lc_type, dataType)==24, "Check AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE offset"); } }
namespace { namespace check_S_INFO_REPEAT_COUNT { using lc_type=asCReader::SListAdjuster::SInfo; static_assert(__builtin_offsetof(lc_type, repeatCount)==0, "Check S_INFO_REPEAT_COUNT offset"); } }
namespace { namespace check_S_INFO_START_NODE { using lc_type=asCReader::SListAdjuster::SInfo; static_assert(__builtin_offsetof(lc_type, startNode)==8, "Check S_INFO_START_NODE offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_STACK_NEEDED { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, stackNeeded)==144, "Check SCRIPT_FUNCTION_DATA_STACK_NEEDED offset"); } }
namespace { namespace check_AS_C_WRITER_MODULE { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, module)==0, "Check AS_C_WRITER_MODULE offset"); } }
namespace { namespace check_AS_C_WRITER_STREAM { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, stream)==8, "Check AS_C_WRITER_STREAM offset"); } }
namespace { namespace check_AS_C_WRITER_ENGINE { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, engine)==16, "Check AS_C_WRITER_ENGINE offset"); } }
namespace { namespace check_AS_C_WRITER_STRIP_DEBUG_INFO { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, stripDebugInfo)==24, "Check AS_C_WRITER_STRIP_DEBUG_INFO offset"); } }
namespace { namespace check_AS_C_WRITER_ERROR { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, error)==25, "Check AS_C_WRITER_ERROR offset"); } }
namespace { namespace check_AS_C_WRITER_BYTES_WRITTEN { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, bytesWritten)==28, "Check AS_C_WRITER_BYTES_WRITTEN offset"); } }
namespace { namespace check_AS_C_WRITER_USED_TYPE_IDS { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, usedTypeIds)==32, "Check AS_C_WRITER_USED_TYPE_IDS offset"); } }
namespace { namespace check_AS_C_WRITER_USED_TYPES { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, usedTypes)==64, "Check AS_C_WRITER_USED_TYPES offset"); } }
namespace { namespace check_AS_C_WRITER_USED_FUNCTIONS { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, usedFunctions)==96, "Check AS_C_WRITER_USED_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_WRITER_USED_GLOBAL_PROPERTIES { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, usedGlobalProperties)==128, "Check AS_C_WRITER_USED_GLOBAL_PROPERTIES offset"); } }
namespace { namespace check_AS_C_WRITER_USED_STRING_CONSTANTS { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, usedStringConstants)==160, "Check AS_C_WRITER_USED_STRING_CONSTANTS offset"); } }
namespace { namespace check_AS_C_WRITER_STRING_TO_INDEX_MAP { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, stringToIndexMap)==192, "Check AS_C_WRITER_STRING_TO_INDEX_MAP offset"); } }
namespace { namespace check_AS_C_WRITER_SAVED_FUNCTIONS { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, savedFunctions)==256, "Check AS_C_WRITER_SAVED_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_WRITER_SAVED_DATA_TYPES { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, savedDataTypes)==288, "Check AS_C_WRITER_SAVED_DATA_TYPES offset"); } }
namespace { namespace check_AS_C_WRITER_SAVED_STRINGS { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, savedStrings)==320, "Check AS_C_WRITER_SAVED_STRINGS offset"); } }
namespace { namespace check_AS_C_WRITER_STRING_TO_ID_MAP { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, stringToIdMap)==352, "Check AS_C_WRITER_STRING_TO_ID_MAP offset"); } }
namespace { namespace check_AS_C_WRITER_ADJUST_STACK_BY_POS { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, adjustStackByPos)==432, "Check AS_C_WRITER_ADJUST_STACK_BY_POS offset"); } }
namespace { namespace check_AS_C_WRITER_ADJUST_NEGATIVE_STACK_BY_POS { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, adjustNegativeStackByPos)==464, "Check AS_C_WRITER_ADJUST_NEGATIVE_STACK_BY_POS offset"); } }
namespace { namespace check_AS_C_WRITER_BYTECODE_NBR_BY_POS { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, bytecodeNbrByPos)==496, "Check AS_C_WRITER_BYTECODE_NBR_BY_POS offset"); } }
namespace { namespace check_AS_C_WRITER_USED_OBJECT_PROPERTIES { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, usedObjectProperties)==528, "Check AS_C_WRITER_USED_OBJECT_PROPERTIES offset"); } }
namespace { namespace check_AS_C_WRITER_LIST_ADJUSTERS { using lc_type=asCWriter; static_assert(__builtin_offsetof(lc_type, listAdjusters)==560, "Check AS_C_WRITER_LIST_ADJUSTERS offset"); } }
namespace { namespace check_AS_S_MAP_NODE_VALUE { using lc_type=asSMapNode<void *, int>; static_assert(__builtin_offsetof(lc_type, value)==40, "Check AS_S_MAP_NODE_VALUE offset"); } }
namespace { namespace check_AS_S_NAME_SPACE_NAME { using lc_type=asSNameSpace; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_NAME_SPACE_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptSectionNames)==4336, "Check AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES offset"); } }
namespace { namespace check_AS_S_MAP_NODE_VALUE_2 { using lc_type=asSMapNode<asCString, int>; static_assert(__builtin_offsetof(lc_type, value)==56, "Check AS_S_MAP_NODE_VALUE_2 offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_NAME { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_GLOBAL_PROPERTY_NAME offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_NAME_SPACE { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, nameSpace)==56, "Check AS_C_GLOBAL_PROPERTY_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_TYPE { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_C_OBJECT_PROPERTY_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_PRIVATE { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isPrivate)==61, "Check AS_C_OBJECT_PROPERTY_IS_PRIVATE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_PROTECTED { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isProtected)==62, "Check AS_C_OBJECT_PROPERTY_IS_PROTECTED offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_INHERITED { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isInherited)==63, "Check AS_C_OBJECT_PROPERTY_IS_INHERITED offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, varAddressMap)==1864, "Check AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_PATTERN_TYPE_2 { using lc_type=asCWriter::SListAdjuster; static_assert(__builtin_offsetof(lc_type, patternType)==32, "Check S_LIST_ADJUSTER_PATTERN_TYPE_2 offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_STACK_2 { using lc_type=asCWriter::SListAdjuster; static_assert(__builtin_offsetof(lc_type, stack)==0, "Check S_LIST_ADJUSTER_STACK_2 offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_REPEAT_COUNT_2 { using lc_type=asCWriter::SListAdjuster; static_assert(__builtin_offsetof(lc_type, repeatCount)==40, "Check S_LIST_ADJUSTER_REPEAT_COUNT_2 offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_ENTRIES { using lc_type=asCWriter::SListAdjuster; static_assert(__builtin_offsetof(lc_type, entries)==56, "Check S_LIST_ADJUSTER_ENTRIES offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_LAST_OFFSET_2 { using lc_type=asCWriter::SListAdjuster; static_assert(__builtin_offsetof(lc_type, lastOffset)==60, "Check S_LIST_ADJUSTER_LAST_OFFSET_2 offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_NEXT_OFFSET_2 { using lc_type=asCWriter::SListAdjuster; static_assert(__builtin_offsetof(lc_type, nextOffset)==64, "Check S_LIST_ADJUSTER_NEXT_OFFSET_2 offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_NEXT_TYPE_ID_2 { using lc_type=asCWriter::SListAdjuster; static_assert(__builtin_offsetof(lc_type, nextTypeId)==68, "Check S_LIST_ADJUSTER_NEXT_TYPE_ID_2 offset"); } }
namespace { namespace check_S_LIST_ADJUSTER_PATTERN_NODE_2 { using lc_type=asCWriter::SListAdjuster; static_assert(__builtin_offsetof(lc_type, patternNode)==48, "Check S_LIST_ADJUSTER_PATTERN_NODE_2 offset"); } }
namespace { namespace check_S_INFO_REPEAT_COUNT_2 { using lc_type=asCWriter::SListAdjuster::SInfo; static_assert(__builtin_offsetof(lc_type, repeatCount)==0, "Check S_INFO_REPEAT_COUNT_2 offset"); } }
namespace { namespace check_S_INFO_START_NODE_2 { using lc_type=asCWriter::SListAdjuster::SInfo; static_assert(__builtin_offsetof(lc_type, startNode)==8, "Check S_INFO_START_NODE_2 offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_REAL_ADDRESS { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, realAddress)==64, "Check AS_C_GLOBAL_PROPERTY_REAL_ADDRESS offset"); } }
namespace { namespace check_S_OBJ_PROP_OBJ_TYPE_2 { using lc_type=asCWriter::SObjProp; static_assert(__builtin_offsetof(lc_type, objType)==0, "Check S_OBJ_PROP_OBJ_TYPE_2 offset"); } }
namespace { namespace check_S_OBJ_PROP_PROP_2 { using lc_type=asCWriter::SObjProp; static_assert(__builtin_offsetof(lc_type, prop)==8, "Check S_OBJ_PROP_PROP_2 offset"); } }

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(language, c_type_info_get_size, asCTypeInfo, &asCTypeInfo::GetSize, LichField::word);
LICH_SLOT(language, i_string_factory_get_raw_string_data, asIStringFactory, &asIStringFactory::GetRawStringData, LichField::word, LichField::address, LichField::address, LichField::address);
LICH_SLOT(language, i_binary_stream_read, asIBinaryStream, &asIBinaryStream::Read, LichField::word, LichField::address, LichField::word);
LICH_SLOT(language, i_binary_stream_write, asIBinaryStream, &asIBinaryStream::Write, LichField::word, LichField::address, LichField::word);
LICH_SLOT(language, c_type_info_get_parent_type, asCTypeInfo, &asCTypeInfo::GetParentType, LichField::address);

static_assert(sizeof(asCReader::SObjProp) == 16, "Array element size");
static_assert(sizeof(asCWriter::SObjProp) == 16, "Array element size");
static_assert(sizeof(asSScriptVariable) == 56, "Compiler record layout");
static_assert(sizeof(asCReader::SObjProp) == 16, "Operand layout");
static_assert(sizeof(asCReader::SListAdjuster::SInfo) == 16, "Operand layout");
static_assert(sizeof(asCWriter::SListAdjuster::SInfo) == 16, "Operand layout");
static_assert(sizeof(asCWriter::SObjProp) == 16, "Operand layout");
