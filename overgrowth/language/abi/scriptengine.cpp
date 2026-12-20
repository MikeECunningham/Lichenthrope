// Lichenthrope, altered bindings for AngelScript 2.32 as_scriptengine. See ../LICENSE.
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
// as_scriptengine.cpp
//
// The implementation of the script engine interface
//

#include <stdlib.h>

#include "as_config.h"
#include "as_scriptengine.h"
#include "as_builder.h"
#include "as_context.h"
#include "as_string_util.h"
#include "as_tokenizer.h"
#include "as_texts.h"
#include "as_module.h"
#include "as_callfunc.h"
#include "as_generic.h"
#include "as_scriptobject.h"
#include "as_compiler.h"
#include "as_bytecode.h"
#include "as_debug.h"

BEGIN_AS_NAMESPACE
static_assert(sizeof(asCScriptEngine)==5656 && sizeof(asCGarbageCollector)==360 &&
              __builtin_offsetof(asCScriptEngine,sharedScriptTypes)==4240);
END_AS_NAMESPACE

namespace { namespace check_AS_C_SCRIPT_ENGINE_EP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, ep)==5592, "Check AS_C_SCRIPT_ENGINE_EP offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_INITIAL_CONTEXT_STACK_SIZE { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, initialContextStackSize)==120, "Check AS_C_SCRIPT_ENGINE_INITIAL_CONTEXT_STACK_SIZE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SHUTTING_DOWN { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, shuttingDown)==5652, "Check AS_C_SCRIPT_ENGINE_SHUTTING_DOWN offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_IN_DESTRUCTOR { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, inDestructor)==5653, "Check AS_C_SCRIPT_ENGINE_IN_DESTRUCTOR offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_GC { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, gc)==4432, "Check AS_C_SCRIPT_ENGINE_GC offset"); } }
namespace { namespace check_AS_C_GARBAGE_COLLECTOR_ENGINE { using lc_type=asCGarbageCollector; static_assert(__builtin_offsetof(lc_type, engine)==0, "Check AS_C_GARBAGE_COLLECTOR_ENGINE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_TOK { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, tok)==2184, "Check AS_C_SCRIPT_ENGINE_TOK offset"); } }
namespace { namespace check_AS_C_TOKENIZER_ENGINE { using lc_type=asCTokenizer; static_assert(__builtin_offsetof(lc_type, engine)==0, "Check AS_C_TOKENIZER_ENGINE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REF_COUNT { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, refCount)==2088, "Check AS_C_SCRIPT_ENGINE_REF_COUNT offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_STRING_FACTORY { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, stringFactory)==1576, "Check AS_C_SCRIPT_ENGINE_STRING_FACTORY offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CONFIG_FAILED { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, configFailed)==1608, "Check AS_C_SCRIPT_ENGINE_CONFIG_FAILED offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_IS_PREPARED { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, isPrepared)==8, "Check AS_C_SCRIPT_ENGINE_IS_PREPARED offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_IS_BUILDING { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, isBuilding)==2136, "Check AS_C_SCRIPT_ENGINE_IS_BUILDING offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, deferValidationOfTemplateTypes)==2176, "Check AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_LAST_MODULE { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, lastModule)==2128, "Check AS_C_SCRIPT_ENGINE_LAST_MODULE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_TYPE_ID_SEQ_NBR { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, typeIdSeqNbr)==4368, "Check AS_C_SCRIPT_ENGINE_TYPE_ID_SEQ_NBR offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_DEFAULT_GROUP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, defaultGroup)==4792, "Check AS_C_SCRIPT_ENGINE_DEFAULT_GROUP offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CURRENT_GROUP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, currentGroup)==5016, "Check AS_C_SCRIPT_ENGINE_CURRENT_GROUP offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, defaultAccessMask)==5024, "Check AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_MSG_CALLBACK { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, msgCallback)==5040, "Check AS_C_SCRIPT_ENGINE_MSG_CALLBACK offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_JIT_COMPILER { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, jitCompiler)==5248, "Check AS_C_SCRIPT_ENGINE_JIT_COMPILER offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, defaultNamespace)==5032, "Check AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REQUEST_CTX_FUNC { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, requestCtxFunc)==5288, "Check AS_C_SCRIPT_ENGINE_REQUEST_CTX_FUNC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_RETURN_CTX_FUNC { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, returnCtxFunc)==5296, "Check AS_C_SCRIPT_ENGINE_RETURN_CTX_FUNC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CTX_CALLBACK_PARAM { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, ctxCallbackParam)==5304, "Check AS_C_SCRIPT_ENGINE_CTX_CALLBACK_PARAM offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptTypeBehaviours)==136, "Check AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME_SPACE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, nameSpace)==32, "Check AS_C_TYPE_INFO_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, functionBehaviours)==624, "Check AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==1928, "Check AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, defaultArrayObjectType)==128, "Check AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, engineRWLock)==5536, "Check AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_DISCARDED_MODULES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, discardedModules)==2144, "Check AS_C_SCRIPT_ENGINE_DISCARDED_MODULES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, globalProperties)==1800, "Check AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_REF_COUNT { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, refCount)==108, "Check AS_C_GLOBAL_PROPERTY_REF_COUNT offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, templateInstanceTypes)==1736, "Check AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_LIST_PATTERN_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, listPatternTypes)==1768, "Check AS_C_SCRIPT_ENGINE_LIST_PATTERN_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, mapTypeIdToTypeInfo)==4376, "Check AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CONFIG_GROUPS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, configGroups)==4984, "Check AS_C_SCRIPT_ENGINE_CONFIG_GROUPS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredGlobalProps)==1208, "Check AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, templateSubTypes)==1704, "Check AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredTypeDefs)==1144, "Check AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredEnums)==1176, "Check AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredObjTypes)==1112, "Check AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredGlobalFuncs)==1360, "Check AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ENGINE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, engine)==24, "Check AS_C_SCRIPT_FUNCTION_ENGINE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_FUNC_DEFS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, funcDefs)==4304, "Check AS_C_SCRIPT_ENGINE_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptSectionNames)==4336, "Check AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_USER_DATA { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, userData)==5312, "Check AS_C_SCRIPT_ENGINE_USER_DATA offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CLEAN_ENGINE_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, cleanEngineFuncs)==5344, "Check AS_C_SCRIPT_ENGINE_CLEAN_ENGINE_FUNCS offset"); } }
namespace { namespace check_S_ENGINE_CLEAN_TYPE { using lc_type=asCScriptEngine::SEngineClean; static_assert(__builtin_offsetof(lc_type, type)==0, "Check S_ENGINE_CLEAN_TYPE offset"); } }
namespace { namespace check_S_ENGINE_CLEAN_CLEAN_FUNC { using lc_type=asCScriptEngine::SEngineClean; static_assert(__builtin_offsetof(lc_type, cleanFunc)==8, "Check S_ENGINE_CLEAN_CLEAN_FUNC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_NAME_SPACES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, nameSpaces)==5256, "Check AS_C_SCRIPT_ENGINE_NAME_SPACES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_MODULE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, module)==72, "Check AS_C_TYPE_INFO_MODULE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_MODULES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptModules)==2096, "Check AS_C_SCRIPT_ENGINE_SCRIPT_MODULES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_FLAGS { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, flags)==48, "Check AS_C_TYPE_INFO_FLAGS offset"); } }
namespace { namespace check_AS_C_MODULE_ENUM_TYPES { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, enumTypes)==536, "Check AS_C_MODULE_ENUM_TYPES offset"); } }
namespace { namespace check_AS_C_MODULE_TYPE_DEFS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, typeDefs)==568, "Check AS_C_MODULE_TYPE_DEFS offset"); } }
namespace { namespace check_AS_C_MODULE_FUNC_DEFS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, funcDefs)==600, "Check AS_C_MODULE_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_MODULE_CLASS_TYPES { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, classTypes)==504, "Check AS_C_MODULE_CLASS_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_MODULE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, module)==32, "Check AS_C_SCRIPT_FUNCTION_MODULE offset"); } }
namespace { namespace check_AS_C_MODULE_SCRIPT_FUNCTIONS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==96, "Check AS_C_MODULE_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_S_NAME_SPACE_NAME { using lc_type=asSNameSpace; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_NAME_SPACE_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, msgCallbackObj)==5176, "Check AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, msgCallbackFunc)==5048, "Check AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_PRE_MESSAGE { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, preMessage)==5184, "Check AS_C_SCRIPT_ENGINE_PRE_MESSAGE offset"); } }
namespace { namespace check_PRE_MESSAGE_T_IS_SET { using lc_type=asCScriptEngine::preMessage_t; static_assert(__builtin_offsetof(lc_type, isSet)==0, "Check PRE_MESSAGE_T_IS_SET offset"); } }
namespace { namespace check_PRE_MESSAGE_T_SCRIPTNAME { using lc_type=asCScriptEngine::preMessage_t; static_assert(__builtin_offsetof(lc_type, scriptname)==32, "Check PRE_MESSAGE_T_SCRIPTNAME offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_SECTION { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, section)==0, "Check AS_S_MESSAGE_INFO_SECTION offset"); } }
namespace { namespace check_PRE_MESSAGE_T_R { using lc_type=asCScriptEngine::preMessage_t; static_assert(__builtin_offsetof(lc_type, r)==56, "Check PRE_MESSAGE_T_R offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_ROW { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, row)==8, "Check AS_S_MESSAGE_INFO_ROW offset"); } }
namespace { namespace check_PRE_MESSAGE_T_C { using lc_type=asCScriptEngine::preMessage_t; static_assert(__builtin_offsetof(lc_type, c)==60, "Check PRE_MESSAGE_T_C offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_COL { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, col)==12, "Check AS_S_MESSAGE_INFO_COL offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_TYPE { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, type)==16, "Check AS_S_MESSAGE_INFO_TYPE offset"); } }
namespace { namespace check_PRE_MESSAGE_T_MESSAGE { using lc_type=asCScriptEngine::preMessage_t; static_assert(__builtin_offsetof(lc_type, message)==8, "Check PRE_MESSAGE_T_MESSAGE offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_MESSAGE { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, message)==24, "Check AS_S_MESSAGE_INFO_MESSAGE offset"); } }
namespace { namespace check_AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV { using lc_type=asSSystemFunctionInterface; static_assert(__builtin_offsetof(lc_type, callConv)==12, "Check AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_SIZE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, size)==40, "Check AS_C_TYPE_INFO_SIZE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_BEH { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, beh)==320, "Check AS_C_OBJECT_TYPE_BEH offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_FACTORIES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, factories)==64, "Check AS_S_TYPE_BEHAVIOUR_FACTORIES offset"); } }
namespace { namespace check_AS_C_BUILDER_SILENT { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, silent)==8, "Check AS_C_BUILDER_SILENT offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_OBJECT_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, objectType)==256, "Check AS_C_SCRIPT_FUNCTION_OBJECT_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_METHODS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, methods)==152, "Check AS_C_OBJECT_TYPE_METHODS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, generatedTemplateTypes)==4272, "Check AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, name)==8, "Check AS_C_TYPE_INFO_NAME offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_NAME { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_OBJECT_PROPERTY_NAME offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_TYPE { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_C_OBJECT_PROPERTY_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_BYTE_OFFSET { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, byteOffset)==48, "Check AS_C_OBJECT_PROPERTY_BYTE_OFFSET offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_PRIVATE { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isPrivate)==61, "Check AS_C_OBJECT_PROPERTY_IS_PRIVATE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_PROTECTED { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isProtected)==62, "Check AS_C_OBJECT_PROPERTY_IS_PROTECTED offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, compositeOffset)==56, "Check AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isCompositeIndirect)==60, "Check AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_ACCESS_MASK { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, accessMask)==52, "Check AS_C_OBJECT_PROPERTY_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_PROPERTIES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, properties)==120, "Check AS_C_OBJECT_TYPE_PROPERTIES offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_TYPES { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, types)==32, "Check AS_C_CONFIG_GROUP_TYPES offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_FACTORY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, factory)==0, "Check AS_S_TYPE_BEHAVIOUR_FACTORY offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_ADDREF { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, addref)==28, "Check AS_S_TYPE_BEHAVIOUR_ADDREF offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_RELEASE { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, release)==32, "Check AS_S_TYPE_BEHAVIOUR_RELEASE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_COPY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, copy)==24, "Check AS_S_TYPE_BEHAVIOUR_COPY offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, allRegisteredTypes)==1616, "Check AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNC_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcType)==272, "Check AS_C_SCRIPT_FUNCTION_FUNC_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, name)==72, "Check AS_C_SCRIPT_FUNCTION_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ID { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, id)==268, "Check AS_C_SCRIPT_FUNCTION_ID offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, vfTableIdx)==332, "Check AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_ACCESS_MASK { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, accessMask)==52, "Check AS_C_TYPE_INFO_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredTemplateTypes)==1544, "Check AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, templateSubTypes)==448, "Check AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES offset"); } }
namespace { namespace check_AS_S_SYSTEM_FUNCTION_INTERFACE_COMPOSITE_OFFSET { using lc_type=asSSystemFunctionInterface; static_assert(__builtin_offsetof(lc_type, compositeOffset)==76, "Check AS_S_SYSTEM_FUNCTION_INTERFACE_COMPOSITE_OFFSET offset"); } }
namespace { namespace check_AS_S_SYSTEM_FUNCTION_INTERFACE_IS_COMPOSITE_INDIRECT { using lc_type=asSSystemFunctionInterface; static_assert(__builtin_offsetof(lc_type, isCompositeIndirect)==80, "Check AS_S_SYSTEM_FUNCTION_INTERFACE_IS_COMPOSITE_INDIRECT offset"); } }
namespace { namespace check_AS_S_SYSTEM_FUNCTION_INTERFACE_PARAM_AUTO_HANDLES { using lc_type=asSSystemFunctionInterface; static_assert(__builtin_offsetof(lc_type, paramAutoHandles)==40, "Check AS_S_SYSTEM_FUNCTION_INTERFACE_PARAM_AUTO_HANDLES offset"); } }
namespace { namespace check_AS_S_SYSTEM_FUNCTION_INTERFACE_RETURN_AUTO_HANDLE { using lc_type=asSSystemFunctionInterface; static_assert(__builtin_offsetof(lc_type, returnAutoHandle)==72, "Check AS_S_SYSTEM_FUNCTION_INTERFACE_RETURN_AUTO_HANDLE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_RETURN_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, returnType)==96, "Check AS_C_SCRIPT_FUNCTION_RETURN_TYPE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_CONSTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, construct)==12, "Check AS_S_TYPE_BEHAVIOUR_CONSTRUCT offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, constructors)==96, "Check AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterTypes)==120, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, inOutFlags)==184, "Check AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, copyconstruct)==16, "Check AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_DESTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, destruct)==20, "Check AS_S_TYPE_BEHAVIOUR_DESTRUCT offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_LIST_FACTORY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, listFactory)==4, "Check AS_S_TYPE_BEHAVIOUR_LIST_FACTORY offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_COPYFACTORY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, copyfactory)==8, "Check AS_S_TYPE_BEHAVIOUR_COPYFACTORY offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, templateCallback)==36, "Check AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcGetRefCount)==40, "Check AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcSetFlag)==44, "Check AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcGetFlag)==48, "Check AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcEnumReferences)==52, "Check AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcReleaseAllReferences)==56, "Check AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, getWeakRefFlag)==60, "Check AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_ACCEPT_VALUE_SUB_TYPE { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, acceptValueSubType)==480, "Check AS_C_OBJECT_TYPE_ACCEPT_VALUE_SUB_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_ACCEPT_REF_SUB_TYPE { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, acceptRefSubType)==481, "Check AS_C_OBJECT_TYPE_ACCEPT_REF_SUB_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, sysFuncIntf)==336, "Check AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ACCESS_MASK { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, accessMask)==276, "Check AS_C_SCRIPT_FUNCTION_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterNames)==152, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, defaultArgs)==216, "Check AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_NAME { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_GLOBAL_PROPERTY_NAME offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_NAME_SPACE { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, nameSpace)==56, "Check AS_C_GLOBAL_PROPERTY_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_TYPE { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_C_GLOBAL_PROPERTY_TYPE offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_ACCESS_MASK { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, accessMask)==104, "Check AS_C_GLOBAL_PROPERTY_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, varAddressMap)==1864, "Check AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_GLOBAL_PROPS { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, globalProps)==96, "Check AS_C_CONFIG_GROUP_GLOBAL_PROPS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_FREE_GLOBAL_PROPERTY_IDS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, freeGlobalPropertyIds)==1832, "Check AS_C_SCRIPT_ENGINE_FREE_GLOBAL_PROPERTY_IDS offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_ID { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, id)==48, "Check AS_C_GLOBAL_PROPERTY_ID offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_GROUP_NAME { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, groupName)==0, "Check AS_C_CONFIG_GROUP_GROUP_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME_SPACE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, nameSpace)==280, "Check AS_C_SCRIPT_FUNCTION_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==64, "Check AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_S_MAP_NODE_VALUE { using lc_type=asSMapNode<asSNameSpaceNamePair, asCTypeInfo *>; static_assert(__builtin_offsetof(lc_type, value)==64, "Check AS_S_MAP_NODE_VALUE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_STRING_TYPE { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, stringType)==1584, "Check AS_C_SCRIPT_ENGINE_STRING_TYPE offset"); } }
namespace { namespace check_AS_C_MODULE_NAME { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, name)==8, "Check AS_C_MODULE_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_MEMORY_MGR { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, memoryMgr)==16, "Check AS_C_SCRIPT_ENGINE_MEMORY_MGR offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_EXTERNAL_REF_COUNT { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, externalRefCount)==112, "Check AS_C_TYPE_INFO_EXTERNAL_REF_COUNT offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_GENERATED_TEMPLATE_INSTANCES { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, generatedTemplateInstances)==160, "Check AS_C_CONFIG_GROUP_GENERATED_TEMPLATE_INSTANCES offset"); } }
namespace { namespace check_AS_C_MODULE_TEMPLATE_INSTANCES { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, templateInstances)==312, "Check AS_C_MODULE_TEMPLATE_INSTANCES offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, childFuncDefs)==288, "Check AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_PARENT_CLASS { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, parentClass)==128, "Check AS_C_FUNCDEF_TYPE_PARENT_CLASS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SCRIPT_DATA { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, scriptData)==320, "Check AS_C_SCRIPT_FUNCTION_SCRIPT_DATA offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, objVariablesOnHeap)==104, "Check SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_BYTE_CODE { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, byteCode)==0, "Check SCRIPT_FUNCTION_DATA_BYTE_CODE offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_STACK_NEEDED { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, stackNeeded)==144, "Check SCRIPT_FUNCTION_DATA_STACK_NEEDED offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, dontCleanUpOnException)==328, "Check AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_LIST_PATTERN { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, listPattern)==312, "Check AS_C_SCRIPT_FUNCTION_LIST_PATTERN offset"); } }
namespace { namespace check_AS_S_LIST_PATTERN_NODE_TYPE { using lc_type=asSListPatternNode; static_assert(__builtin_offsetof(lc_type, type)==8, "Check AS_S_LIST_PATTERN_NODE_TYPE offset"); } }
namespace { namespace check_AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE { using lc_type=asSListPatternDataTypeNode; static_assert(__builtin_offsetof(lc_type, dataType)==24, "Check AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE offset"); } }
namespace { namespace check_AS_S_LIST_PATTERN_NODE_NEXT { using lc_type=asSListPatternNode; static_assert(__builtin_offsetof(lc_type, next)==16, "Check AS_S_LIST_PATTERN_NODE_NEXT offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_FUNCDEF { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, funcdef)==120, "Check AS_C_FUNCDEF_TYPE_FUNCDEF offset"); } }
namespace { namespace check_AS_S_SYSTEM_FUNCTION_INTERFACE_FUNC { using lc_type=asSSystemFunctionInterface; static_assert(__builtin_offsetof(lc_type, func)==0, "Check AS_S_SYSTEM_FUNCTION_INTERFACE_FUNC offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_TYPE_ID { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, typeId)==44, "Check AS_C_TYPE_INFO_TYPE_ID offset"); } }
namespace { namespace check_AS_C_THREAD_LOCAL_DATA_STRING { using lc_type=asCThreadLocalData; static_assert(__builtin_offsetof(lc_type, string)==32, "Check AS_C_THREAD_LOCAL_DATA_STRING offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_REF_COUNT { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, refCount)==24, "Check AS_C_CONFIG_GROUP_REF_COUNT offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, freeScriptFunctionIds)==1960, "Check AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, importedFunctions)==2024, "Check AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, freeImportedFunctionIdxs)==2056, "Check AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SIGNATURE_ID { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, signatureId)==264, "Check AS_C_SCRIPT_FUNCTION_SIGNATURE_ID offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SIGNATURE_IDS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, signatureIds)==1992, "Check AS_C_SCRIPT_ENGINE_SIGNATURE_IDS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredFuncDefs)==1512, "Check AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcdefType)==288, "Check AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE offset"); } }
namespace { namespace check_AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE { using lc_type=asCTypedefType; static_assert(__builtin_offsetof(lc_type, aliasForType)==120, "Check AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE offset"); } }
namespace { namespace check_AS_C_ENUM_TYPE_ENUM_VALUES { using lc_type=asCEnumType; static_assert(__builtin_offsetof(lc_type, enumValues)==120, "Check AS_C_ENUM_TYPE_ENUM_VALUES offset"); } }
namespace { namespace check_AS_S_ENUM_VALUE_NAME { using lc_type=asSEnumValue; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_ENUM_VALUE_NAME offset"); } }
namespace { namespace check_AS_S_ENUM_VALUE_VALUE { using lc_type=asSEnumValue; static_assert(__builtin_offsetof(lc_type, value)==24, "Check AS_S_ENUM_VALUE_VALUE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, cleanModuleFuncs)==5376, "Check AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS offset"); } }
namespace { namespace check_S_MODULE_CLEAN_TYPE { using lc_type=asCScriptEngine::SModuleClean; static_assert(__builtin_offsetof(lc_type, type)==0, "Check S_MODULE_CLEAN_TYPE offset"); } }
namespace { namespace check_S_MODULE_CLEAN_CLEAN_FUNC { using lc_type=asCScriptEngine::SModuleClean; static_assert(__builtin_offsetof(lc_type, cleanFunc)==8, "Check S_MODULE_CLEAN_CLEAN_FUNC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CLEAN_CONTEXT_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, cleanContextFuncs)==5408, "Check AS_C_SCRIPT_ENGINE_CLEAN_CONTEXT_FUNCS offset"); } }
namespace { namespace check_S_CONTEXT_CLEAN_TYPE { using lc_type=asCScriptEngine::SContextClean; static_assert(__builtin_offsetof(lc_type, type)==0, "Check S_CONTEXT_CLEAN_TYPE offset"); } }
namespace { namespace check_S_CONTEXT_CLEAN_CLEAN_FUNC { using lc_type=asCScriptEngine::SContextClean; static_assert(__builtin_offsetof(lc_type, cleanFunc)==8, "Check S_CONTEXT_CLEAN_CLEAN_FUNC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, cleanFunctionFuncs)==5440, "Check AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS offset"); } }
namespace { namespace check_S_FUNCTION_CLEAN_TYPE { using lc_type=asCScriptEngine::SFunctionClean; static_assert(__builtin_offsetof(lc_type, type)==0, "Check S_FUNCTION_CLEAN_TYPE offset"); } }
namespace { namespace check_S_FUNCTION_CLEAN_CLEAN_FUNC { using lc_type=asCScriptEngine::SFunctionClean; static_assert(__builtin_offsetof(lc_type, cleanFunc)==8, "Check S_FUNCTION_CLEAN_CLEAN_FUNC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, cleanTypeInfoFuncs)==5472, "Check AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS offset"); } }
namespace { namespace check_S_TYPE_INFO_CLEAN_TYPE { using lc_type=asCScriptEngine::STypeInfoClean; static_assert(__builtin_offsetof(lc_type, type)==0, "Check S_TYPE_INFO_CLEAN_TYPE offset"); } }
namespace { namespace check_S_TYPE_INFO_CLEAN_CLEAN_FUNC { using lc_type=asCScriptEngine::STypeInfoClean; static_assert(__builtin_offsetof(lc_type, cleanFunc)==8, "Check S_TYPE_INFO_CLEAN_CLEAN_FUNC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CLEAN_SCRIPT_OBJECT_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, cleanScriptObjectFuncs)==5504, "Check AS_C_SCRIPT_ENGINE_CLEAN_SCRIPT_OBJECT_FUNCS offset"); } }
namespace { namespace check_S_SCRIPT_OBJ_CLEAN_TYPE { using lc_type=asCScriptEngine::SScriptObjClean; static_assert(__builtin_offsetof(lc_type, type)==0, "Check S_SCRIPT_OBJ_CLEAN_TYPE offset"); } }
namespace { namespace check_S_SCRIPT_OBJ_CLEAN_CLEAN_FUNC { using lc_type=asCScriptEngine::SScriptObjClean; static_assert(__builtin_offsetof(lc_type, cleanFunc)==8, "Check S_SCRIPT_OBJ_CLEAN_CLEAN_FUNC offset"); } }

// The SDK allows a host plugin to throw from a constructor or factory.
// Keep the language-specific catch here. Rust chooses the constructor,
// sets up the call frame and releases any unconstructed storage.
static_assert(sizeof(asCGeneric) == 56 && alignof(asCGeneric) == 8);
static_assert(offsetof(asCObjectType, beh.copyconstruct) == 336);
static_assert(asNO_FUNCTION == -6 && asMSGTYPE_ERROR == 0);

static_assert(sizeof(asCAtomic)==4 && alignof(asCAtomic)==4 && offsetof(asCAtomic,value)==0);

// Linux compiler scanner and token table. The spellings and enum values
// themselves are checked by native/script_vm.py against as_tokendef.h.
static_assert(sizeof(asCTokenizer)==2056 && __builtin_offsetof(asCTokenizer, keywordTable)==8, "scanner");
static_assert(sizeof(sTokenWord)==24 && __builtin_offsetof(sTokenWord, wordLength)==8 &&
              __builtin_offsetof(sTokenWord, tokenType)==16, "keyword");
static_assert(__builtin_offsetof(asCScriptEngine, ep.allowUnicodeIdentifiers)==5643, "Unicode identifiers");
static_assert(asTC_UNKNOWN==0 && asTC_KEYWORD==1 && asTC_VALUE==2 && asTC_IDENTIFIER==3 &&
              asTC_COMMENT==4 && asTC_WHITESPACE==5, "token class");
#if defined(AS_USE_DOUBLE_AS_FLOAT) || defined(AS_DOUBLEBYTE_CHARSET)
#error Incompatible scanner configuration
#endif

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(language, c_script_engine_release_script_object, asCScriptEngine, &asCScriptEngine::ReleaseScriptObject, LichField::none, LichField::address, LichField::address);
LICH_SLOT(language, i_script_function_get_object_type, asIScriptFunction, &asIScriptFunction::GetObjectType, LichField::address);
LICH_SLOT(language, i_type_info_get_flags, asITypeInfo, &asITypeInfo::GetFlags, LichField::word);
LICH_SLOT(language, c_script_engine_add_ref, asCScriptEngine, &asCScriptEngine::AddRef, LichField::word);
LICH_SLOT(language, c_script_engine_shut_down_and_release, asCScriptEngine, &asCScriptEngine::ShutDownAndRelease, LichField::word);
LICH_SLOT(language, c_script_engine_create_context, asCScriptEngine, &asIScriptEngine::CreateContext, LichField::address);
LICH_SLOT(language, c_script_engine_set_context_callbacks, asCScriptEngine, &asCScriptEngine::SetContextCallbacks, LichField::word, LichField::address, LichField::address, LichField::address);
LICH_SLOT(language, c_module_discard, asCModule, &asCModule::Discard, LichField::none);
LICH_SLOT(language, c_script_engine_release, asCScriptEngine, &asCScriptEngine::Release, LichField::word);
LICH_SLOT(language, c_script_engine_get_type_id_by_decl, asCScriptEngine, &asCScriptEngine::GetTypeIdByDecl, LichField::word, LichField::address);
LICH_SLOT(language, s_list_pattern_node_duplicate, asSListPatternNode, &asSListPatternNode::Duplicate, LichField::address);
LICH_SLOT(language, c_script_engine_add_ref_script_object, asCScriptEngine, &asCScriptEngine::AddRefScriptObject, LichField::none, LichField::address, LichField::address);
LICH_SLOT(language, i_script_context_set_object, asIScriptContext, &asIScriptContext::SetObject, LichField::word, LichField::address);
LICH_SLOT(language, i_type_info_get_type_id, asITypeInfo, &asITypeInfo::GetTypeId, LichField::word);
LICH_SLOT(language, i_script_context_set_arg_var_type, asIScriptContext, &asIScriptContext::SetArgVarType, LichField::word, LichField::word, LichField::address, LichField::word);
LICH_SLOT(language, c_script_object_add_ref, asCScriptObject, &asCScriptObject::AddRef, LichField::word);
LICH_SLOT(language, i_type_info_implements, asITypeInfo, &asITypeInfo::Implements, LichField::flag, LichField::address);
LICH_SLOT(language, c_script_object_get_object_type, asCScriptObject, &asCScriptObject::GetObjectType, LichField::address);
LICH_SLOT(language, i_script_context_get_engine, asIScriptContext, &asIScriptContext::GetEngine, LichField::address);
LICH_SLOT(language, i_script_context_push_state, asIScriptContext, &asIScriptContext::PushState, LichField::word);
LICH_SLOT(language, i_script_context_pop_state, asIScriptContext, &asIScriptContext::PopState, LichField::word);
LICH_SLOT(language, i_script_context_set_exception, asIScriptContext, &asIScriptContext::SetException, LichField::word, LichField::address);
LICH_SLOT(language, i_script_context_abort, asIScriptContext, &asIScriptContext::Abort, LichField::word);
LICH_SLOT(language, c_script_engine_assign_script_object, asCScriptEngine, &asCScriptEngine::AssignScriptObject, LichField::word, LichField::address, LichField::address, LichField::address);
LICH_SLOT(language, c_script_object_copy_from, asCScriptObject, &asCScriptObject::CopyFrom, LichField::word, LichField::address);

static_assert(sizeof(asCScriptEngine::SFunctionClean) == 16, "Array element size");
static_assert(sizeof(asCScriptEngine::STypeInfoClean) == 16, "Array element size");
static_assert(sizeof(asCScriptEngine::SEngineClean) == 16, "Array element size");
static_assert(sizeof(asCScriptEngine::SContextClean) == 16, "Array element size");
static_assert(sizeof(asCScriptEngine::SScriptObjClean) == 16, "Array element size");
static_assert(sizeof(asSNameSpace) == 24, "Compiler record layout");
static_assert(sizeof(asCScriptEngine::SEngineClean) == 16, "Operand layout");
static_assert(sizeof(asCScriptEngine::SModuleClean) == 16, "Operand layout");
static_assert(sizeof(asCScriptEngine::SContextClean) == 16, "Operand layout");
static_assert(sizeof(asCScriptEngine::SFunctionClean) == 16, "Operand layout");
static_assert(sizeof(asCScriptEngine::STypeInfoClean) == 16, "Operand layout");
static_assert(sizeof(asCScriptEngine::SScriptObjClean) == 16, "Operand layout");
LICH_SLOT(language, c_script_engine_create_script_object_copy, asCScriptEngine, &asCScriptEngine::CreateScriptObjectCopy, LichField::address, LichField::address, LichField::address);
LICH_SLOT(language, c_script_object_release, asCScriptObject, &asCScriptObject::Release, LichField::word);
LICH_SLOT(language, i_script_function_add_ref, asIScriptFunction, &asIScriptFunction::AddRef, LichField::word);
LICH_SLOT(language, i_script_function_release, asIScriptFunction, &asIScriptFunction::Release, LichField::word);
