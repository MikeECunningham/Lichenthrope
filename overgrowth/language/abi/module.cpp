// Lichenthrope, altered bindings for AngelScript 2.32 as_module. See ../LICENSE.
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
// as_module.cpp
//
// A class that holds a script module
//

#include "as_config.h"
#include "as_module.h"
#include "as_builder.h"
#include "as_context.h"
#include "as_texts.h"
#include "as_debug.h"
#include "as_restore.h"

BEGIN_AS_NAMESPACE
static_assert(sizeof(asCModule)==696 &&
              __builtin_offsetof(asCModule,externalTypes)==632 &&
              __builtin_offsetof(asCModule,externalFunctions)==664);
END_AS_NAMESPACE

namespace { namespace check_AS_C_MODULE_NAME { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, name)==8, "Check AS_C_MODULE_NAME offset"); } }
namespace { namespace check_AS_C_MODULE_ENGINE { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, engine)==32, "Check AS_C_MODULE_ENGINE offset"); } }
namespace { namespace check_AS_C_MODULE_USER_DATA { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, userData)==48, "Check AS_C_MODULE_USER_DATA offset"); } }
namespace { namespace check_AS_C_MODULE_BUILDER { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, builder)==40, "Check AS_C_MODULE_BUILDER offset"); } }
namespace { namespace check_AS_C_MODULE_IS_GLOBAL_VAR_INITIALIZED { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, isGlobalVarInitialized)==496, "Check AS_C_MODULE_IS_GLOBAL_VAR_INITIALIZED offset"); } }
namespace { namespace check_AS_C_MODULE_ACCESS_MASK { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, accessMask)==80, "Check AS_C_MODULE_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_NAME_SPACES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, nameSpaces)==5256, "Check AS_C_SCRIPT_ENGINE_NAME_SPACES offset"); } }
namespace { namespace check_AS_C_MODULE_DEFAULT_NAMESPACE { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, defaultNamespace)==88, "Check AS_C_MODULE_DEFAULT_NAMESPACE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, cleanModuleFuncs)==5376, "Check AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS offset"); } }
namespace { namespace check_S_MODULE_CLEAN_TYPE { using lc_type=asCScriptEngine::SModuleClean; static_assert(__builtin_offsetof(lc_type, type)==0, "Check S_MODULE_CLEAN_TYPE offset"); } }
namespace { namespace check_S_MODULE_CLEAN_CLEAN_FUNC { using lc_type=asCScriptEngine::SModuleClean; static_assert(__builtin_offsetof(lc_type, cleanFunc)==8, "Check S_MODULE_CLEAN_CLEAN_FUNC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, engineRWLock)==5536, "Check AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_DISCARDED_MODULES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, discardedModules)==2144, "Check AS_C_SCRIPT_ENGINE_DISCARDED_MODULES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_LAST_MODULE { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, lastModule)==2128, "Check AS_C_SCRIPT_ENGINE_LAST_MODULE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_MODULES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptModules)==2096, "Check AS_C_SCRIPT_ENGINE_SCRIPT_MODULES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SHUTTING_DOWN { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, shuttingDown)==5652, "Check AS_C_SCRIPT_ENGINE_SHUTTING_DOWN offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_EP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, ep)==5592, "Check AS_C_SCRIPT_ENGINE_EP offset"); } }
namespace { namespace check_AS_S_NAME_SPACE_NAME { using lc_type=asSNameSpace; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_NAME_SPACE_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_TOK { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, tok)==2184, "Check AS_C_SCRIPT_ENGINE_TOK offset"); } }
namespace { namespace check_AS_C_MODULE_SCRIPT_FUNCTIONS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==96, "Check AS_C_MODULE_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CONFIG_FAILED { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, configFailed)==1608, "Check AS_C_SCRIPT_ENGINE_CONFIG_FAILED offset"); } }
namespace { namespace check_AS_C_MODULE_GLOBAL_FUNCTIONS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, globalFunctions)==128, "Check AS_C_MODULE_GLOBAL_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_MODULE_SCRIPT_GLOBALS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, scriptGlobals)==344, "Check AS_C_MODULE_SCRIPT_GLOBALS offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_TYPE { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_C_GLOBAL_PROPERTY_TYPE offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_NAME { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_GLOBAL_PROPERTY_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SCRIPT_DATA { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, scriptData)==320, "Check AS_C_SCRIPT_FUNCTION_SCRIPT_DATA offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, scriptSectionIdx)==224, "Check SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptSectionNames)==4336, "Check AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_FLAGS { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, flags)==48, "Check AS_C_TYPE_INFO_FLAGS offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_BEH { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, beh)==320, "Check AS_C_OBJECT_TYPE_BEH offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_RELEASE { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, release)==32, "Check AS_S_TYPE_BEHAVIOUR_RELEASE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_DESTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, destruct)==20, "Check AS_S_TYPE_BEHAVIOUR_DESTRUCT offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, externalRefCount)==8, "Check AS_C_SCRIPT_FUNCTION_EXTERNAL_REF_COUNT offset"); } }
namespace { namespace check_AS_C_MODULE_CLASS_TYPES { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, classTypes)==504, "Check AS_C_MODULE_CLASS_TYPES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_EXTERNAL_REF_COUNT { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, externalRefCount)==112, "Check AS_C_TYPE_INFO_EXTERNAL_REF_COUNT offset"); } }
namespace { namespace check_AS_C_MODULE_FUNC_DEFS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, funcDefs)==600, "Check AS_C_MODULE_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_FUNCDEF { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, funcdef)==120, "Check AS_C_FUNCDEF_TYPE_FUNCDEF offset"); } }
namespace { namespace check_AS_C_MODULE_TEMPLATE_INSTANCES { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, templateInstances)==312, "Check AS_C_MODULE_TEMPLATE_INSTANCES offset"); } }
namespace { namespace check_AS_C_MODULE_BIND_INFORMATIONS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, bindInformations)==280, "Check AS_C_MODULE_BIND_INFORMATIONS offset"); } }
namespace { namespace check_S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE { using lc_type=sBindInfo; static_assert(__builtin_offsetof(lc_type, importedFunctionSignature)==0, "Check S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_MODULE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, module)==72, "Check AS_C_TYPE_INFO_MODULE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, sharedScriptTypes)==4240, "Check AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES offset"); } }
namespace { namespace check_AS_C_MODULE_ENUM_TYPES { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, enumTypes)==536, "Check AS_C_MODULE_ENUM_TYPES offset"); } }
namespace { namespace check_AS_C_MODULE_TYPE_DEFS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, typeDefs)==568, "Check AS_C_MODULE_TYPE_DEFS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_MODULE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, module)==32, "Check AS_C_SCRIPT_FUNCTION_MODULE offset"); } }
namespace { namespace check_AS_C_BUILDER_SILENT { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, silent)==8, "Check AS_C_BUILDER_SILENT offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, name)==72, "Check AS_C_SCRIPT_FUNCTION_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_RETURN_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, returnType)==96, "Check AS_C_SCRIPT_FUNCTION_RETURN_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterTypes)==120, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME_SPACE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, nameSpace)==280, "Check AS_C_SCRIPT_FUNCTION_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_OBJECT_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, objectType)==256, "Check AS_C_SCRIPT_FUNCTION_OBJECT_TYPE offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_REF_COUNT { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, refCount)==108, "Check AS_C_GLOBAL_PROPERTY_REF_COUNT offset"); } }
namespace { namespace check_AS_C_THREAD_LOCAL_DATA_STRING { using lc_type=asCThreadLocalData; static_assert(__builtin_offsetof(lc_type, string)==32, "Check AS_C_THREAD_LOCAL_DATA_STRING offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_NAME_SPACE { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, nameSpace)==56, "Check AS_C_GLOBAL_PROPERTY_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, name)==8, "Check AS_C_TYPE_INFO_NAME offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME_SPACE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, nameSpace)==32, "Check AS_C_TYPE_INFO_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, freeImportedFunctionIdxs)==2056, "Check AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, importedFunctions)==2024, "Check AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ID { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, id)==268, "Check AS_C_SCRIPT_FUNCTION_ID offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNC_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcType)==272, "Check AS_C_SCRIPT_FUNCTION_FUNC_TYPE offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_DECLARED_AT { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, declaredAt)==228, "Check SCRIPT_FUNCTION_DATA_DECLARED_AT offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterNames)==152, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, inOutFlags)==184, "Check AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, defaultArgs)==216, "Check AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_TRAITS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, traits)==248, "Check AS_C_SCRIPT_FUNCTION_TRAITS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_BYTE_CODE { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, byteCode)==0, "Check SCRIPT_FUNCTION_DATA_BYTE_CODE offset"); } }
namespace { namespace check_S_BIND_INFO_BOUND_FUNCTION_ID { using lc_type=sBindInfo; static_assert(__builtin_offsetof(lc_type, boundFunctionId)==32, "Check S_BIND_INFO_BOUND_FUNCTION_ID offset"); } }
namespace { namespace check_S_BIND_INFO_IMPORT_FROM_MODULE { using lc_type=sBindInfo; static_assert(__builtin_offsetof(lc_type, importFromModule)==8, "Check S_BIND_INFO_IMPORT_FROM_MODULE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==1928, "Check AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, varAddressMap)==1864, "Check AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_FUNC_DEFS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, funcDefs)==4304, "Check AS_C_SCRIPT_ENGINE_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, childFuncDefs)==288, "Check AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_PARENT_CLASS { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, parentClass)==128, "Check AS_C_FUNCDEF_TYPE_PARENT_CLASS offset"); } }

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(language, c_funcdef_type_destroy_internal, asCFuncdefType, &asCFuncdefType::DestroyInternal, LichField::none);
LICH_SLOT(language, c_script_engine_garbage_collect_args, asCScriptEngine, &asCScriptEngine::GarbageCollect, LichField::word, LichField::word, LichField::word);
LICH_SLOT(language, c_script_engine_get_jit_compiler, asCScriptEngine, &asCScriptEngine::GetJITCompiler, LichField::address);
LICH_SLOT(language, c_module_reset_global_vars, asCModule, &asCModule::ResetGlobalVars, LichField::word, LichField::address);
LICH_SLOT(language, c_script_engine_request_context, asCScriptEngine, &asCScriptEngine::RequestContext, LichField::address);
LICH_SLOT(language, i_script_context_prepare, asIScriptContext, &asIScriptContext::Prepare, LichField::word, LichField::address);
LICH_SLOT(language, i_script_context_execute, asIScriptContext, &asIScriptContext::Execute, LichField::word);
LICH_SLOT(language, c_script_engine_return_context, asCScriptEngine, &asCScriptEngine::ReturnContext, LichField::none, LichField::address);
LICH_SLOT(language, c_script_function_release, asCScriptFunction, &asCScriptFunction::Release, LichField::word);
LICH_SLOT(language, c_typedef_type_destroy_internal, asCTypedefType, &asCTypedefType::DestroyInternal, LichField::none);
LICH_SLOT(language, i_script_context_release, asIScriptContext, &asIScriptContext::Release, LichField::word);
LICH_SLOT(language, c_script_function_add_ref, asCScriptFunction, &asCScriptFunction::AddRef, LichField::word);
LICH_SLOT(language, i_script_context_get_exception_function, asIScriptContext, &asIScriptContext::GetExceptionFunction, LichField::address);
LICH_SLOT(language, i_script_context_get_exception_string, asIScriptContext, &asIScriptContext::GetExceptionString, LichField::address);
LICH_SLOT(language, i_script_function_get_script_section_name, asIScriptFunction, &asIScriptFunction::GetScriptSectionName, LichField::address);
LICH_SLOT(language, i_script_context_get_exception_line_number_args, asIScriptContext, &asIScriptContext::GetExceptionLineNumber, LichField::word, LichField::address, LichField::address);
LICH_SLOT(language, c_script_function_get_func_type, asCScriptFunction, &asCScriptFunction::GetFuncType, LichField::word);
LICH_SLOT(language, c_module_unbind_all_imported_functions, asCModule, &asCModule::UnbindAllImportedFunctions, LichField::word);
LICH_SLOT(language, c_module_unbind_imported_function, asCModule, &asCModule::UnbindImportedFunction, LichField::word, LichField::word);
LICH_SLOT(language, i_script_function_get_id, asIScriptFunction, &asIScriptFunction::GetId, LichField::word);
LICH_SLOT(language, c_script_function_get_id, asCScriptFunction, &asCScriptFunction::GetId, LichField::word);
LICH_SLOT(language, c_module_get_imported_function_count, asCModule, &asCModule::GetImportedFunctionCount, LichField::word);
LICH_SLOT(language, c_module_get_imported_function_source_module, asCModule, &asCModule::GetImportedFunctionSourceModule, LichField::address, LichField::word);
LICH_SLOT(language, c_module_get_function_by_decl, asCModule, &asCModule::GetFunctionByDecl, LichField::address, LichField::address);
LICH_SLOT(language, c_module_bind_imported_function, asCModule, &asCModule::BindImportedFunction, LichField::word, LichField::word, LichField::address);

static_assert(sizeof(asCScriptEngine::SModuleClean) == 16, "Array element size");
static_assert(sizeof(sBindInfo) == 40, "Compiler record layout");
