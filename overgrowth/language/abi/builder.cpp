// Lichenthrope, altered bindings for AngelScript 2.32 as_builder. See ../LICENSE.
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
// as_builder.cpp
//
// This is the class that manages the compilation of the scripts
//

#include "as_config.h"
#include "as_builder.h"
#include "as_parser.h"
#include "as_compiler.h"
#include "as_tokendef.h"
#include "as_string_util.h"
#include "as_outputbuffer.h"
#include "as_texts.h"
#include "as_scriptobject.h"
#include "as_debug.h"

BEGIN_AS_NAMESPACE
template<>
void asCSymbolTable<sGlobalVariableDescription>::GetKey(const sGlobalVariableDescription *entry, asSNameSpaceNamePair &key) const;

// asCSymbolTable template specializations for sGlobalVariableDescription entries




// This function will verify if the newly created function will conflict another overload due to having
// identical function arguments that are not default args, e.g: foo(int) and foo(int, int=0)

// Called from module and engine

// numTempl is the number of template instances that existed in the engine before the build begun

static_assert(sizeof(asSFunctionTraits)==4 && __builtin_offsetof(asSFunctionTraits, traits)==0);

// scope is only informed when looking for a base class' method

// TODO: child funcdef: Should try to eliminate this function. GetNameSpaceFromNode is more complete

// This function will return true if there are any types in the engine or module
// with the given name. The namespace is ignored in this verification.

END_AS_NAMESPACE

namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_NS { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, ns)==80, "Check S_GLOBAL_VARIABLE_DESCRIPTION_NS offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_NAME { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, name)==24, "Check S_GLOBAL_VARIABLE_DESCRIPTION_NAME offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, datatype)==56, "Check S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE offset"); } }
namespace { namespace check_AS_C_BUILDER_ENGINE { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, engine)==16, "Check AS_C_BUILDER_ENGINE offset"); } }
namespace { namespace check_AS_C_BUILDER_MODULE { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, module)==24, "Check AS_C_BUILDER_MODULE offset"); } }
namespace { namespace check_AS_C_BUILDER_SILENT { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, silent)==8, "Check AS_C_BUILDER_SILENT offset"); } }
namespace { namespace check_AS_C_BUILDER_FUNCTIONS { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, functions)==64, "Check AS_C_BUILDER_FUNCTIONS offset"); } }
namespace { namespace check_S_FUNCTION_DESCRIPTION_NODE { using lc_type=sFunctionDescription; static_assert(__builtin_offsetof(lc_type, node)==8, "Check S_FUNCTION_DESCRIPTION_NODE offset"); } }
namespace { namespace check_AS_C_BUILDER_GLOB_VARIABLES { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, globVariables)==96, "Check AS_C_BUILDER_GLOB_VARIABLES offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, declaredAtNode)==8, "Check S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, initializationNode)==16, "Check S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE offset"); } }
namespace { namespace check_AS_C_BUILDER_SCRIPTS { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, scripts)==32, "Check AS_C_BUILDER_SCRIPTS offset"); } }
namespace { namespace check_AS_C_BUILDER_CLASS_DECLARATIONS { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, classDeclarations)==248, "Check AS_C_BUILDER_CLASS_DECLARATIONS offset"); } }
namespace { namespace check_S_CLASS_DECLARATION_NODE { using lc_type=sClassDeclaration; static_assert(__builtin_offsetof(lc_type, node)==8, "Check S_CLASS_DECLARATION_NODE offset"); } }
namespace { namespace check_AS_C_BUILDER_INTERFACE_DECLARATIONS { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, interfaceDeclarations)==280, "Check AS_C_BUILDER_INTERFACE_DECLARATIONS offset"); } }
namespace { namespace check_AS_C_BUILDER_NAMED_TYPE_DECLARATIONS { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, namedTypeDeclarations)==312, "Check AS_C_BUILDER_NAMED_TYPE_DECLARATIONS offset"); } }
namespace { namespace check_AS_C_BUILDER_FUNC_DEFS { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, funcDefs)==344, "Check AS_C_BUILDER_FUNC_DEFS offset"); } }
namespace { namespace check_S_FUNC_DEF_NODE { using lc_type=sFuncDef; static_assert(__builtin_offsetof(lc_type, node)==8, "Check S_FUNC_DEF_NODE offset"); } }
namespace { namespace check_AS_C_BUILDER_MIXIN_CLASSES { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, mixinClasses)==376, "Check AS_C_BUILDER_MIXIN_CLASSES offset"); } }
namespace { namespace check_S_MIXIN_CLASS_NODE { using lc_type=sMixinClass; static_assert(__builtin_offsetof(lc_type, node)==8, "Check S_MIXIN_CLASS_NODE offset"); } }
namespace { namespace check_AS_C_BUILDER_NUM_ERRORS { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, numErrors)==0, "Check AS_C_BUILDER_NUM_ERRORS offset"); } }
namespace { namespace check_AS_C_BUILDER_NUM_WARNINGS { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, numWarnings)==4, "Check AS_C_BUILDER_NUM_WARNINGS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_PRE_MESSAGE { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, preMessage)==5184, "Check AS_C_SCRIPT_ENGINE_PRE_MESSAGE offset"); } }
namespace { namespace check_PRE_MESSAGE_T_IS_SET { using lc_type=asCScriptEngine::preMessage_t; static_assert(__builtin_offsetof(lc_type, isSet)==0, "Check PRE_MESSAGE_T_IS_SET offset"); } }
namespace { namespace check_AS_C_BUILDER_HAS_CACHED_KNOWN_TYPES { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, hasCachedKnownTypes)==408, "Check AS_C_BUILDER_HAS_CACHED_KNOWN_TYPES offset"); } }
namespace { namespace check_AS_C_BUILDER_KNOWN_TYPES { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, knownTypes)==416, "Check AS_C_BUILDER_KNOWN_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_LINE_OFFSET { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, lineOffset)==48, "Check AS_C_SCRIPT_CODE_LINE_OFFSET offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_IDX { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, idx)==44, "Check AS_C_SCRIPT_CODE_IDX offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_MSG_CALLBACK { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, msgCallback)==5040, "Check AS_C_SCRIPT_ENGINE_MSG_CALLBACK offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, msgCallbackFunc)==5048, "Check AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, msgCallbackObj)==5176, "Check AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, templateInstanceTypes)==1736, "Check AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==1928, "Check AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_BEH { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, beh)==320, "Check AS_C_OBJECT_TYPE_BEH offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, templateCallback)==36, "Check AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, sysFuncIntf)==336, "Check AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, templateSubTypes)==448, "Check AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_NAME_SPACES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, nameSpaces)==5256, "Check AS_C_SCRIPT_ENGINE_NAME_SPACES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, name)==8, "Check AS_C_TYPE_INFO_NAME offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_SCRIPT_SECTION_IDX { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, scriptSectionIdx)==56, "Check AS_C_TYPE_INFO_SCRIPT_SECTION_IDX offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptSectionNames)==4336, "Check AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_DECLARED_AT { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, declaredAt)==60, "Check AS_C_TYPE_INFO_DECLARED_AT offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_FLAGS { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, flags)==48, "Check AS_C_TYPE_INFO_FLAGS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, deferValidationOfTemplateTypes)==2176, "Check AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_EP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, ep)==5592, "Check AS_C_SCRIPT_ENGINE_EP offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_FIRST_CHILD { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, firstChild)==48, "Check AS_C_SCRIPT_NODE_FIRST_CHILD offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_LAST_CHILD { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, lastChild)==56, "Check AS_C_SCRIPT_NODE_LAST_CHILD offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_NODE_TYPE { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, nodeType)==0, "Check AS_C_SCRIPT_NODE_NODE_TYPE offset"); } }
namespace { namespace check_AS_C_MODULE_DEFAULT_NAMESPACE { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, defaultNamespace)==88, "Check AS_C_MODULE_DEFAULT_NAMESPACE offset"); } }
namespace { namespace check_S_FUNCTION_DESCRIPTION_FUNC_ID { using lc_type=sFunctionDescription; static_assert(__builtin_offsetof(lc_type, funcId)==80, "Check S_FUNCTION_DESCRIPTION_FUNC_ID offset"); } }
namespace { namespace check_S_FUNCTION_DESCRIPTION_SCRIPT { using lc_type=sFunctionDescription; static_assert(__builtin_offsetof(lc_type, script)==0, "Check S_FUNCTION_DESCRIPTION_SCRIPT offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterNames)==152, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES offset"); } }
namespace { namespace check_AS_C_MODULE_GLOBAL_FUNCTIONS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, globalFunctions)==128, "Check AS_C_MODULE_GLOBAL_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_MODULE_SCRIPT_FUNCTIONS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==96, "Check AS_C_MODULE_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, defaultArgs)==216, "Check AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_OBJECT_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, objectType)==256, "Check AS_C_SCRIPT_FUNCTION_OBJECT_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, name)==72, "Check AS_C_SCRIPT_FUNCTION_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterTypes)==120, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, inOutFlags)==184, "Check AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_RETURN_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, returnType)==96, "Check AS_C_SCRIPT_FUNCTION_RETURN_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ID { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, id)==268, "Check AS_C_SCRIPT_FUNCTION_ID offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SCRIPT_DATA { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, scriptData)==320, "Check AS_C_SCRIPT_FUNCTION_SCRIPT_DATA offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, scriptSectionIdx)==224, "Check SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_POS { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenPos)==8, "Check AS_C_SCRIPT_NODE_TOKEN_POS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_DECLARED_AT { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, declaredAt)==228, "Check SCRIPT_FUNCTION_DATA_DECLARED_AT offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME_SPACE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, nameSpace)==280, "Check AS_C_SCRIPT_FUNCTION_NAME_SPACE offset"); } }
namespace { namespace check_S_FUNCTION_DESCRIPTION_NAME { using lc_type=sFunctionDescription; static_assert(__builtin_offsetof(lc_type, name)==16, "Check S_FUNCTION_DESCRIPTION_NAME offset"); } }
namespace { namespace check_S_FUNCTION_DESCRIPTION_PARAM_NAMES { using lc_type=sFunctionDescription; static_assert(__builtin_offsetof(lc_type, paramNames)==48, "Check S_FUNCTION_DESCRIPTION_PARAM_NAMES offset"); } }
namespace { namespace check_S_FUNCTION_DESCRIPTION_IS_EXISTING_SHARED { using lc_type=sFunctionDescription; static_assert(__builtin_offsetof(lc_type, isExistingShared)==84, "Check S_FUNCTION_DESCRIPTION_IS_EXISTING_SHARED offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_NEXT { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, next)==32, "Check AS_C_SCRIPT_NODE_NEXT offset"); } }
namespace { namespace check_S_CLASS_DECLARATION_SCRIPT { using lc_type=sClassDeclaration; static_assert(__builtin_offsetof(lc_type, script)==0, "Check S_CLASS_DECLARATION_SCRIPT offset"); } }
namespace { namespace check_S_CLASS_DECLARATION_TYPE_INFO { using lc_type=sClassDeclaration; static_assert(__builtin_offsetof(lc_type, typeInfo)==48, "Check S_CLASS_DECLARATION_TYPE_INFO offset"); } }
namespace { namespace check_S_CLASS_DECLARATION_IS_EXISTING_SHARED { using lc_type=sClassDeclaration; static_assert(__builtin_offsetof(lc_type, isExistingShared)==56, "Check S_CLASS_DECLARATION_IS_EXISTING_SHARED offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_CONSTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, construct)==12, "Check AS_S_TYPE_BEHAVIOUR_CONSTRUCT offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptTypeBehaviours)==136, "Check AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, constructors)==96, "Check AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_FACTORY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, factory)==0, "Check AS_S_TYPE_BEHAVIOUR_FACTORY offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_FACTORIES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, factories)==64, "Check AS_S_TYPE_BEHAVIOUR_FACTORIES offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_COPY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, copy)==24, "Check AS_S_TYPE_BEHAVIOUR_COPY offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_CODE { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, code)==24, "Check AS_C_SCRIPT_CODE_CODE offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_LENGTH { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenLength)==16, "Check AS_C_SCRIPT_NODE_TOKEN_LENGTH offset"); } }
namespace { namespace check_AS_S_NAME_SPACE_NAME { using lc_type=asSNameSpace; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_NAME_SPACE_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_NAME { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_SCRIPT_CODE_NAME offset"); } }
namespace { namespace check_S_FUNCTION_DESCRIPTION_OBJ_TYPE { using lc_type=sFunctionDescription; static_assert(__builtin_offsetof(lc_type, objType)==40, "Check S_FUNCTION_DESCRIPTION_OBJ_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_TYPE { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenType)==4, "Check AS_C_SCRIPT_NODE_TOKEN_TYPE offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME_SPACE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, nameSpace)==32, "Check AS_C_TYPE_INFO_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_PROPERTIES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, properties)==120, "Check AS_C_OBJECT_TYPE_PROPERTIES offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_NAME { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_OBJECT_PROPERTY_NAME offset"); } }
namespace { namespace check_AS_C_MODULE_ACCESS_MASK { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, accessMask)==80, "Check AS_C_MODULE_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_ACCESS_MASK { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, accessMask)==52, "Check AS_C_OBJECT_PROPERTY_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredGlobalProps)==1208, "Check AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_IS_ENUM_VALUE { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, isEnumValue)==94, "Check S_GLOBAL_VARIABLE_DESCRIPTION_IS_ENUM_VALUE offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, property)==48, "Check S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY offset"); } }
namespace { namespace check_AS_C_MODULE_SCRIPT_GLOBALS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, scriptGlobals)==344, "Check AS_C_MODULE_SCRIPT_GLOBALS offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_IS_COMPILED { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, isCompiled)==92, "Check S_GLOBAL_VARIABLE_DESCRIPTION_IS_COMPILED offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_IS_PURE_CONSTANT { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, isPureConstant)==93, "Check S_GLOBAL_VARIABLE_DESCRIPTION_IS_PURE_CONSTANT offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_CONSTANT_VALUE { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, constantValue)==96, "Check S_GLOBAL_VARIABLE_DESCRIPTION_CONSTANT_VALUE offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_ACCESS_MASK { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, accessMask)==104, "Check AS_C_GLOBAL_PROPERTY_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNC_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcType)==272, "Check AS_C_SCRIPT_FUNCTION_FUNC_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, childFuncDefs)==288, "Check AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_METHODS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, methods)==152, "Check AS_C_OBJECT_TYPE_METHODS offset"); } }
namespace { namespace check_S_CLASS_DECLARATION_NAME { using lc_type=sClassDeclaration; static_assert(__builtin_offsetof(lc_type, name)==16, "Check S_CLASS_DECLARATION_NAME offset"); } }
namespace { namespace check_S_FUNC_DEF_NAME { using lc_type=sFuncDef; static_assert(__builtin_offsetof(lc_type, name)==16, "Check S_FUNC_DEF_NAME offset"); } }
namespace { namespace check_AS_C_MODULE_FUNC_DEFS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, funcDefs)==600, "Check AS_C_MODULE_FUNC_DEFS offset"); } }
namespace { namespace check_S_FUNC_DEF_IDX { using lc_type=sFuncDef; static_assert(__builtin_offsetof(lc_type, idx)==40, "Check S_FUNC_DEF_IDX offset"); } }
namespace { namespace check_S_MIXIN_CLASS_NAME { using lc_type=sMixinClass; static_assert(__builtin_offsetof(lc_type, name)==16, "Check S_MIXIN_CLASS_NAME offset"); } }
namespace { namespace check_S_MIXIN_CLASS_NS { using lc_type=sMixinClass; static_assert(__builtin_offsetof(lc_type, ns)==40, "Check S_MIXIN_CLASS_NS offset"); } }
namespace { namespace check_S_FUNC_DEF_SCRIPT { using lc_type=sFuncDef; static_assert(__builtin_offsetof(lc_type, script)==0, "Check S_FUNC_DEF_SCRIPT offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_FUNCDEF { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, funcdef)==120, "Check AS_C_FUNCDEF_TYPE_FUNCDEF offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_PARENT_CLASS { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, parentClass)==128, "Check AS_C_FUNCDEF_TYPE_PARENT_CLASS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_FUNC_DEFS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, funcDefs)==4304, "Check AS_C_SCRIPT_ENGINE_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_MODULE_EXTERNAL_TYPES { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, externalTypes)==632, "Check AS_C_MODULE_EXTERNAL_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcdefType)==288, "Check AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, script)==0, "Check S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_INDEX { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, index)==88, "Check S_GLOBAL_VARIABLE_DESCRIPTION_INDEX offset"); } }
namespace { namespace check_S_MIXIN_CLASS_SCRIPT { using lc_type=sMixinClass; static_assert(__builtin_offsetof(lc_type, script)==0, "Check S_MIXIN_CLASS_SCRIPT offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, sharedScriptTypes)==4240, "Check AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES offset"); } }
namespace { namespace check_AS_C_MODULE_CLASS_TYPES { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, classTypes)==504, "Check AS_C_MODULE_CLASS_TYPES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_SIZE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, size)==40, "Check AS_C_TYPE_INFO_SIZE offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_MODULE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, module)==72, "Check AS_C_TYPE_INFO_MODULE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_ADDREF { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, addref)==28, "Check AS_S_TYPE_BEHAVIOUR_ADDREF offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_RELEASE { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, release)==32, "Check AS_S_TYPE_BEHAVIOUR_RELEASE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcEnumReferences)==52, "Check AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcGetFlag)==48, "Check AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcGetRefCount)==40, "Check AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcReleaseAllReferences)==56, "Check AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcSetFlag)==44, "Check AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, getWeakRefFlag)==60, "Check AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_BYTE_CODE { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, byteCode)==0, "Check SCRIPT_FUNCTION_DATA_BYTE_CODE offset"); } }
namespace { namespace check_AS_S_ENUM_VALUE_NAME { using lc_type=asSEnumValue; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_ENUM_VALUE_NAME offset"); } }
namespace { namespace check_AS_S_ENUM_VALUE_VALUE { using lc_type=asSEnumValue; static_assert(__builtin_offsetof(lc_type, value)==24, "Check AS_S_ENUM_VALUE_VALUE offset"); } }
namespace { namespace check_AS_C_ENUM_TYPE_ENUM_VALUES { using lc_type=asCEnumType; static_assert(__builtin_offsetof(lc_type, enumValues)==120, "Check AS_C_ENUM_TYPE_ENUM_VALUES offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_PREV { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, prev)==40, "Check AS_C_SCRIPT_NODE_PREV offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_INTERFACES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, interfaces)==184, "Check AS_C_OBJECT_TYPE_INTERFACES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, vfTableIdx)==332, "Check AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_DERIVED_FROM { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, derivedFrom)==248, "Check AS_C_OBJECT_TYPE_DERIVED_FROM offset"); } }
namespace { namespace check_S_CLASS_DECLARATION_VALID_STATE { using lc_type=sClassDeclaration; static_assert(__builtin_offsetof(lc_type, validState)==40, "Check S_CLASS_DECLARATION_VALID_STATE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_TYPE { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_C_OBJECT_PROPERTY_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_PRIVATE { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isPrivate)==61, "Check AS_C_OBJECT_PROPERTY_IS_PRIVATE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_PROTECTED { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isProtected)==62, "Check AS_C_OBJECT_PROPERTY_IS_PROTECTED offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, virtualFunctionTable)==256, "Check AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_INTERFACE_VFT_OFFSETS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, interfaceVFTOffsets)==216, "Check AS_C_OBJECT_TYPE_INTERFACE_VFT_OFFSETS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SIGNATURE_ID { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, signatureId)==264, "Check AS_C_SCRIPT_FUNCTION_SIGNATURE_ID offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_TRAITS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, traits)==248, "Check AS_C_SCRIPT_FUNCTION_TRAITS offset"); } }
namespace { namespace check_S_CLASS_DECLARATION_PROP_INITS { using lc_type=sClassDeclaration; static_assert(__builtin_offsetof(lc_type, propInits)==64, "Check S_CLASS_DECLARATION_PROP_INITS offset"); } }
namespace { namespace check_AS_C_MODULE_ENUM_TYPES { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, enumTypes)==536, "Check AS_C_MODULE_ENUM_TYPES offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_NAME { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_GLOBAL_PROPERTY_NAME offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_NAME_SPACE { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, nameSpace)==56, "Check AS_C_GLOBAL_PROPERTY_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_TYPE { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_C_GLOBAL_PROPERTY_TYPE offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_ID { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, id)==48, "Check AS_C_GLOBAL_PROPERTY_ID offset"); } }
namespace { namespace check_AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE { using lc_type=asCTypedefType; static_assert(__builtin_offsetof(lc_type, aliasForType)==120, "Check AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE offset"); } }
namespace { namespace check_AS_C_MODULE_TYPE_DEFS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, typeDefs)==568, "Check AS_C_MODULE_TYPE_DEFS offset"); } }
namespace { namespace check_AS_C_MODULE_EXTERNAL_FUNCTIONS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, externalFunctions)==664, "Check AS_C_MODULE_EXTERNAL_FUNCTIONS offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_DESTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, destruct)==20, "Check AS_S_TYPE_BEHAVIOUR_DESTRUCT offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, importedFunctions)==2024, "Check AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS offset"); } }
namespace { namespace check_S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE { using lc_type=sBindInfo; static_assert(__builtin_offsetof(lc_type, importedFunctionSignature)==0, "Check S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE offset"); } }
namespace { namespace check_AS_C_MODULE_BIND_INFORMATIONS { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, bindInformations)==280, "Check AS_C_MODULE_BIND_INFORMATIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredGlobalFuncs)==1360, "Check AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ACCESS_MASK { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, accessMask)==276, "Check AS_C_SCRIPT_FUNCTION_ACCESS_MASK offset"); } }
namespace { namespace check_PRE_MESSAGE_T_C { using lc_type=asCScriptEngine::preMessage_t; static_assert(__builtin_offsetof(lc_type, c)==60, "Check PRE_MESSAGE_T_C offset"); } }
namespace { namespace check_PRE_MESSAGE_T_R { using lc_type=asCScriptEngine::preMessage_t; static_assert(__builtin_offsetof(lc_type, r)==56, "Check PRE_MESSAGE_T_R offset"); } }
namespace { namespace check_PRE_MESSAGE_T_MESSAGE { using lc_type=asCScriptEngine::preMessage_t; static_assert(__builtin_offsetof(lc_type, message)==8, "Check PRE_MESSAGE_T_MESSAGE offset"); } }
namespace { namespace check_PRE_MESSAGE_T_SCRIPTNAME { using lc_type=asCScriptEngine::preMessage_t; static_assert(__builtin_offsetof(lc_type, scriptname)==32, "Check PRE_MESSAGE_T_SCRIPTNAME offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_ACCESS_MASK { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, accessMask)==52, "Check AS_C_TYPE_INFO_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, allRegisteredTypes)==1616, "Check AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES offset"); } }
namespace { namespace check_AS_S_MAP_NODE_KEY { using lc_type=asSMapNode<asSNameSpaceNamePair, asCTypeInfo *>; static_assert(__builtin_offsetof(lc_type, key)==32, "Check AS_S_MAP_NODE_KEY offset"); } }
namespace { namespace check_AS_S_NAME_SPACE_NAME_PAIR_NAME { using lc_type=asSNameSpaceNamePair; static_assert(__builtin_offsetof(lc_type, name)==8, "Check AS_S_NAME_SPACE_NAME_PAIR_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredFuncDefs)==1512, "Check AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredEnums)==1176, "Check AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS offset"); } }

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(language, c_type_info_release_internal, asCTypeInfo, &asCTypeInfo::ReleaseInternal, LichField::word);
LICH_SLOT(language, c_script_function_is_shared, asCScriptFunction, &asCScriptFunction::IsShared, LichField::flag);
LICH_SLOT(language, c_type_info_add_ref_internal, asCTypeInfo, &asCTypeInfo::AddRefInternal, LichField::word);
LICH_SLOT(language, c_script_function_is_read_only, asCScriptFunction, &asCScriptFunction::IsReadOnly, LichField::flag);
LICH_SLOT(language, c_type_info_get_name, asCTypeInfo, &asCTypeInfo::GetName, LichField::address);
LICH_SLOT(language, c_script_engine_write_message, asCScriptEngine, &asCScriptEngine::WriteMessage, LichField::word, LichField::address, LichField::word, LichField::word, LichField::word, LichField::address);
LICH_SLOT(language, c_script_function_get_declaration_args, asCScriptFunction, &asCScriptFunction::GetDeclaration, LichField::address, LichField::flag, LichField::flag, LichField::flag);
LICH_SLOT(language, c_type_info_implements, asCTypeInfo, &asCTypeInfo::Implements, LichField::flag, LichField::address);
LICH_SLOT(language, i_script_function_get_declaration_args, asIScriptFunction, &asIScriptFunction::GetDeclaration, LichField::address, LichField::flag, LichField::flag, LichField::flag);
LICH_SLOT(language, c_script_engine_parse_token, asCScriptEngine, &asCScriptEngine::ParseToken, LichField::word, LichField::address, LichField::wide, LichField::address);
LICH_SLOT(language, c_script_engine_set_message_callback, asCScriptEngine, &asCScriptEngine::SetMessageCallback, LichField::word, LichField::address, LichField::address, LichField::word);
LICH_SLOT(language, c_module_get_global_var_count, asCModule, &asCModule::GetGlobalVarCount, LichField::word);
LICH_SLOT(language, c_module_remove_global_var, asCModule, &asCModule::RemoveGlobalVar, LichField::word, LichField::word);
LICH_SLOT(language, c_object_type_implements, asCObjectType, &asCObjectType::Implements, LichField::flag, LichField::address);
LICH_SLOT(language, c_script_function_is_final, asCScriptFunction, &asCScriptFunction::IsFinal, LichField::flag);
LICH_SLOT(language, c_object_type_get_method_count, asCObjectType, &asCObjectType::GetMethodCount, LichField::word);
LICH_SLOT(language, c_object_type_get_method_by_index, asCObjectType, &asCObjectType::GetMethodByIndex, LichField::address, LichField::word, LichField::flag);
LICH_SLOT(language, c_script_function_is_override, asCScriptFunction, &asCScriptFunction::IsOverride, LichField::flag);
LICH_SLOT(language, c_type_info_get_sub_type_count, asCTypeInfo, &asCTypeInfo::GetSubTypeCount, LichField::word);
LICH_SLOT(language, c_type_info_get_sub_type, asCTypeInfo, &asCTypeInfo::GetSubType, LichField::address, LichField::word);

static_assert(sizeof(asCOutputBuffer) == 32, "Output message storage");

namespace lich_map_layout {
using Node0 = asSMapNode<void *, asCGlobalProperty *>;
static_assert(sizeof(Node0) == 48 && sizeof(asCMap<void *, asCGlobalProperty *>) == 64, "Map allocation");
static_assert(offsetof(Node0, isRed) == 24 && offsetof(Node0, key) == 32 && offsetof(Node0, value) == 40, "Map cell");
using Node1 = asSMapNode<asSNameSpaceNamePair, asCTypeInfo *>;
static_assert(sizeof(Node1) == 72 && sizeof(asCMap<asSNameSpaceNamePair, asCTypeInfo *>) == 88, "Map allocation");
static_assert(offsetof(Node1, isRed) == 24 && offsetof(Node1, key) == 32 && offsetof(Node1, value) == 64, "Map cell");
using Node2 = asSMapNode<asCString, bool>;
static_assert(sizeof(Node2) == 64 && sizeof(asCMap<asCString, bool>) == 80, "Map allocation");
static_assert(offsetof(Node2, isRed) == 24 && offsetof(Node2, key) == 32 && offsetof(Node2, value) == 56, "Map cell");
using Node3 = asSMapNode<void *, bool>;
static_assert(sizeof(Node3) == 48 && sizeof(asCMap<void *, bool>) == 64, "Map allocation");
static_assert(offsetof(Node3, isRed) == 24 && offsetof(Node3, key) == 32 && offsetof(Node3, value) == 40, "Map cell");
using Node4 = asSMapNode<void *, int>;
static_assert(sizeof(Node4) == 48 && sizeof(asCMap<void *, int>) == 64, "Map allocation");
static_assert(offsetof(Node4, isRed) == 24 && offsetof(Node4, key) == 32 && offsetof(Node4, value) == 40, "Map cell");
using Node5 = asSMapNode<asCString, int>;
static_assert(sizeof(Node5) == 64 && sizeof(asCMap<asCString, int>) == 80, "Map allocation");
static_assert(offsetof(Node5, isRed) == 24 && offsetof(Node5, key) == 32 && offsetof(Node5, value) == 56, "Map cell");
using Node6 = asSMapNode<int, asCTypeInfo *>;
static_assert(sizeof(Node6) == 40 && sizeof(asCMap<int, asCTypeInfo *>) == 56, "Map allocation");
static_assert(offsetof(Node6, isRed) == 24 && offsetof(Node6, key) == 28 && offsetof(Node6, value) == 32, "Map cell");
using Node7 = asSMapNode<asSNameSpaceNamePair, asCArray<asUINT>>;
static_assert(sizeof(Node7) == 96 && sizeof(asCMap<asSNameSpaceNamePair, asCArray<asUINT>>) == 112, "Map allocation");
static_assert(offsetof(Node7, isRed) == 24 && offsetof(Node7, key) == 32 && offsetof(Node7, value) == 64, "Map cell");
}

static_assert(sizeof(asCSymbolTable<asCScriptFunction>) == 152, "Symbol table layout");
static_assert(sizeof(asCSymbolTableIterator<asCScriptFunction>) == 16, "Symbol cursor");
static_assert(sizeof(asSEnumValue) == 32, "Compiler record layout");
static_assert(sizeof(asSTypeBehaviour) == 128, "Compiler record layout");
static_assert(sizeof(sFunctionDescription) == 88, "Compiler record layout");
static_assert(sizeof(sGlobalVariableDescription) == 104, "Compiler record layout");
static_assert(sizeof(sClassDeclaration) == 96, "Compiler record layout");
static_assert(sizeof(sFuncDef) == 48, "Compiler record layout");
static_assert(sizeof(sMixinClass) == 48, "Compiler record layout");
static_assert(sizeof(sPropertyInitializer) == 48, "Compiler record layout");

static_assert(ICC_GENERIC_FUNC == 0, "Default calling convention");
static_assert(sizeof(asSSystemFunctionInterface) == 128 && sizeof(asSSystemFunctionInterface::SClean) == 16, "System signature");
static_assert(offsetof(asSSystemFunctionInterface, paramAutoHandles) == 40 && offsetof(asSSystemFunctionInterface, cleanArgs) == 96, "System signature arrays");
static_assert(sizeof(asSFuncPtr) == 40 && offsetof(asSFuncPtr, flag) == 32, "Host function pointer storage");
