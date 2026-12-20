// Lichenthrope, altered bindings for AngelScript 2.32 as_compiler. See ../LICENSE.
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
// as_compiler.cpp
//
// The class that does the actual compilation of the functions
//

#include <math.h> // fmodf() pow()

#include "as_config.h"

#include "as_compiler.h"
#include "as_tokendef.h"
#include "as_tokenizer.h"
#include "as_string_util.h"
#include "as_texts.h"
#include "as_parser.h"
#include "as_debug.h"
#include "as_context.h"  // as_powi()

BEGIN_AS_NAMESPACE

//
// The calling convention rules for script functions:
// - If a class method returns a reference, the caller must guarantee the object pointer stays alive until the function returns, and the reference is no longer going to be used
// - If a class method doesn't return a reference, it must guarantee by itself that the this pointer stays alive during the function call. If no outside access is made, then the function is guaranteed to stay alive and nothing needs to be done
// - The object pointer is always passed as the first argument, position 0
// - If the function returns a value type the caller must reserve the memory for this and pass the pointer as the first argument after the object pointer
//

// TODO: I must correct the interpretation of a reference to objects in the compiler.
//       A reference should mean that a pointer to the object is on the stack.
//       No expression should end up as non-references to objects, as the actual object is
//       never put on the stack.
//       Local variables are declared as non-references, but the expression should be a reference to the variable.
//       Function parameters of called functions can also be non-references, but in that case it means the
//       object will be passed by value (currently on the heap, which will be moved to the application stack).
//
//       The compiler shouldn't use the asCDataType::IsReference. The datatype should always be stored as non-references.
//       Instead the compiler should keep track of references in TypeInfo, where it should also state how the reference
//       is currently stored, i.e. in variable, in register, on stack, etc.


// internal

// Entry

// Entry

// Returns true if the initialization expression is a constant expression

// Returns negative on compile error
//         zero on no matching operator
//         one on matching operator

// This only merges the bytecode, but doesn't modify the type of the final context

// This merges both bytecode and the type of the final context

/////////////////////////////////////////////////////////////////////////////////////////////////////////////////


////////////////////////////////////////////////////////////////////////////////////////////////


END_AS_NAMESPACE

namespace { namespace check_AS_C_COMPILER_BYTE_CODE { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, byteCode)==0, "Check AS_C_COMPILER_BYTE_CODE offset"); } }
namespace { namespace check_AS_C_COMPILER_BREAK_LABELS { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, breakLabels)==184, "Check AS_C_COMPILER_BREAK_LABELS offset"); } }
namespace { namespace check_AS_C_COMPILER_CONTINUE_LABELS { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, continueLabels)==216, "Check AS_C_COMPILER_CONTINUE_LABELS offset"); } }
namespace { namespace check_AS_C_COMPILER_VARIABLE_ALLOCATIONS { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, variableAllocations)==248, "Check AS_C_COMPILER_VARIABLE_ALLOCATIONS offset"); } }
namespace { namespace check_AS_C_COMPILER_VARIABLE_IS_TEMPORARY { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, variableIsTemporary)==280, "Check AS_C_COMPILER_VARIABLE_IS_TEMPORARY offset"); } }
namespace { namespace check_AS_C_COMPILER_TEMP_VARIABLE_OFFSETS { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, tempVariableOffsets)==312, "Check AS_C_COMPILER_TEMP_VARIABLE_OFFSETS offset"); } }
namespace { namespace check_AS_C_COMPILER_VARIABLE_IS_ON_HEAP { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, variableIsOnHeap)==344, "Check AS_C_COMPILER_VARIABLE_IS_ON_HEAP offset"); } }
namespace { namespace check_AS_C_COMPILER_FREE_VARIABLES { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, freeVariables)==376, "Check AS_C_COMPILER_FREE_VARIABLES offset"); } }
namespace { namespace check_AS_C_COMPILER_TEMP_VARIABLES { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, tempVariables)==408, "Check AS_C_COMPILER_TEMP_VARIABLES offset"); } }
namespace { namespace check_AS_C_COMPILER_RESERVED_VARIABLES { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, reservedVariables)==440, "Check AS_C_COMPILER_RESERVED_VARIABLES offset"); } }
namespace { namespace check_AS_C_COMPILER_USED_STRING_CONSTANTS { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, usedStringConstants)==472, "Check AS_C_COMPILER_USED_STRING_CONSTANTS offset"); } }
namespace { namespace check_AS_C_COMPILER_BUILDER { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, builder)==128, "Check AS_C_COMPILER_BUILDER offset"); } }
namespace { namespace check_AS_C_COMPILER_SCRIPT { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, script)==144, "Check AS_C_COMPILER_SCRIPT offset"); } }
namespace { namespace check_AS_C_COMPILER_VARIABLES { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, variables)==120, "Check AS_C_COMPILER_VARIABLES offset"); } }
namespace { namespace check_AS_C_COMPILER_IS_PROCESSING_DEFERRED_PARAMS { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, isProcessingDeferredParams)==505, "Check AS_C_COMPILER_IS_PROCESSING_DEFERRED_PARAMS offset"); } }
namespace { namespace check_AS_C_COMPILER_IS_COMPILING_DEFAULT_ARG { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, isCompilingDefaultArg)==504, "Check AS_C_COMPILER_IS_COMPILING_DEFAULT_ARG offset"); } }
namespace { namespace check_AS_C_COMPILER_NO_CODE_OUTPUT { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, noCodeOutput)==508, "Check AS_C_COMPILER_NO_CODE_OUTPUT offset"); } }
namespace { namespace check_AS_C_VARIABLE_SCOPE_PARENT { using lc_type=asCVariableScope; static_assert(__builtin_offsetof(lc_type, parent)==0, "Check AS_C_VARIABLE_SCOPE_PARENT offset"); } }
namespace { namespace check_AS_C_COMPILER_ENGINE { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, engine)==136, "Check AS_C_COMPILER_ENGINE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_STRING_FACTORY { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, stringFactory)==1576, "Check AS_C_SCRIPT_ENGINE_STRING_FACTORY offset"); } }
namespace { namespace check_AS_C_BUILDER_ENGINE { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, engine)==16, "Check AS_C_BUILDER_ENGINE offset"); } }
namespace { namespace check_AS_C_COMPILER_OUT_FUNC { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, outFunc)==152, "Check AS_C_COMPILER_OUT_FUNC offset"); } }
namespace { namespace check_AS_C_COMPILER_HAS_COMPILE_ERRORS { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, hasCompileErrors)==104, "Check AS_C_COMPILER_HAS_COMPILE_ERRORS offset"); } }
namespace { namespace check_AS_C_COMPILER_M_IS_CONSTRUCTOR { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, m_isConstructor)==160, "Check AS_C_COMPILER_M_IS_CONSTRUCTOR offset"); } }
namespace { namespace check_AS_C_COMPILER_M_IS_CONSTRUCTOR_CALLED { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, m_isConstructorCalled)==161, "Check AS_C_COMPILER_M_IS_CONSTRUCTOR_CALLED offset"); } }
namespace { namespace check_AS_C_COMPILER_M_CLASS_DECL { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, m_classDecl)==168, "Check AS_C_COMPILER_M_CLASS_DECL offset"); } }
namespace { namespace check_AS_C_COMPILER_M_GLOBAL_VAR { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, m_globalVar)==176, "Check AS_C_COMPILER_M_GLOBAL_VAR offset"); } }
namespace { namespace check_AS_C_COMPILER_NEXT_LABEL { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, nextLabel)==108, "Check AS_C_COMPILER_NEXT_LABEL offset"); } }
namespace { namespace check_AS_C_COMPILER_NUM_LAMBDAS { using lc_type=asCCompiler; static_assert(__builtin_offsetof(lc_type, numLambdas)==112, "Check AS_C_COMPILER_NUM_LAMBDAS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_OBJECT_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, objectType)==256, "Check AS_C_SCRIPT_FUNCTION_OBJECT_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_DERIVED_FROM { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, derivedFrom)==248, "Check AS_C_OBJECT_TYPE_DERIVED_FROM offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_BEH { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, beh)==320, "Check AS_C_OBJECT_TYPE_BEH offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_CONSTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, construct)==12, "Check AS_S_TYPE_BEHAVIOUR_CONSTRUCT offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_SCRIPT_DATA { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, scriptData)==320, "Check AS_C_SCRIPT_FUNCTION_SCRIPT_DATA offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_VARIABLE_SPACE { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, variableSpace)==32, "Check SCRIPT_FUNCTION_DATA_VARIABLE_SPACE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_RETURN_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, returnType)==96, "Check AS_C_SCRIPT_FUNCTION_RETURN_TYPE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_FACTORIES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, factories)==64, "Check AS_S_TYPE_BEHAVIOUR_FACTORIES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ID { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, id)==268, "Check AS_C_SCRIPT_FUNCTION_ID offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, constructors)==96, "Check AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterTypes)==120, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, dontCleanUpOnException)==328, "Check AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, objVariableTypes)==40, "Check SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_TYPES offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, objVariablePos)==72, "Check SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_POS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, objVariablesOnHeap)==104, "Check SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_BYTE_CODE { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, byteCode)==0, "Check SCRIPT_FUNCTION_DATA_BYTE_CODE offset"); } }
namespace { namespace check_AS_C_BYTE_CODE_LARGEST_STACK_USED { using lc_type=asCByteCode; static_assert(__builtin_offsetof(lc_type, largestStackUsed)==64, "Check AS_C_BYTE_CODE_LARGEST_STACK_USED offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_STACK_NEEDED { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, stackNeeded)==144, "Check SCRIPT_FUNCTION_DATA_STACK_NEEDED offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_LINE_NUMBERS { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, lineNumbers)==192, "Check SCRIPT_FUNCTION_DATA_LINE_NUMBERS offset"); } }
namespace { namespace check_AS_C_BYTE_CODE_LINE_NUMBERS { using lc_type=asCByteCode; static_assert(__builtin_offsetof(lc_type, lineNumbers)==0, "Check AS_C_BYTE_CODE_LINE_NUMBERS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, scriptSectionIdx)==224, "Check SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX offset"); } }
namespace { namespace check_AS_C_BYTE_CODE_SECTION_IDXS { using lc_type=asCByteCode; static_assert(__builtin_offsetof(lc_type, sectionIdxs)==32, "Check AS_C_BYTE_CODE_SECTION_IDXS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_SECTION_IDXS { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, sectionIdxs)==232, "Check SCRIPT_FUNCTION_DATA_SECTION_IDXS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, name)==72, "Check AS_C_SCRIPT_FUNCTION_NAME offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, name)==8, "Check AS_C_TYPE_INFO_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME_SPACE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, nameSpace)==280, "Check AS_C_SCRIPT_FUNCTION_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, inOutFlags)==184, "Check AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS offset"); } }
namespace { namespace check_SCRIPT_FUNCTION_DATA_VARIABLES { using lc_type=asCScriptFunction::ScriptFunctionData; static_assert(__builtin_offsetof(lc_type, variables)==160, "Check SCRIPT_FUNCTION_DATA_VARIABLES offset"); } }
namespace { namespace check_AS_C_VARIABLE_SCOPE_VARIABLES { using lc_type=asCVariableScope; static_assert(__builtin_offsetof(lc_type, variables)==16, "Check AS_C_VARIABLE_SCOPE_VARIABLES offset"); } }
namespace { namespace check_S_VARIABLE_NAME { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, name)==0, "Check S_VARIABLE_NAME offset"); } }
namespace { namespace check_S_VARIABLE_TYPE { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, type)==24, "Check S_VARIABLE_TYPE offset"); } }
namespace { namespace check_S_VARIABLE_STACK_OFFSET { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, stackOffset)==48, "Check S_VARIABLE_STACK_OFFSET offset"); } }
namespace { namespace check_S_VARIABLE_ON_HEAP { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, onHeap)==64, "Check S_VARIABLE_ON_HEAP offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_PROPERTIES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, properties)==120, "Check AS_C_OBJECT_TYPE_PROPERTIES offset"); } }
namespace { namespace check_S_CLASS_DECLARATION_PROP_INITS { using lc_type=sClassDeclaration; static_assert(__builtin_offsetof(lc_type, propInits)==64, "Check S_CLASS_DECLARATION_PROP_INITS offset"); } }
namespace { namespace check_S_PROPERTY_INITIALIZER_NAME { using lc_type=sPropertyInitializer; static_assert(__builtin_offsetof(lc_type, name)==0, "Check S_PROPERTY_INITIALIZER_NAME offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_NAME { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_OBJECT_PROPERTY_NAME offset"); } }
namespace { namespace check_S_PROPERTY_INITIALIZER_DECL_NODE { using lc_type=sPropertyInitializer; static_assert(__builtin_offsetof(lc_type, declNode)==24, "Check S_PROPERTY_INITIALIZER_DECL_NODE offset"); } }
namespace { namespace check_S_PROPERTY_INITIALIZER_INIT_NODE { using lc_type=sPropertyInitializer; static_assert(__builtin_offsetof(lc_type, initNode)==32, "Check S_PROPERTY_INITIALIZER_INIT_NODE offset"); } }
namespace { namespace check_S_PROPERTY_INITIALIZER_FILE { using lc_type=sPropertyInitializer; static_assert(__builtin_offsetof(lc_type, file)==40, "Check S_PROPERTY_INITIALIZER_FILE offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_POS { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenPos)==8, "Check AS_C_SCRIPT_NODE_TOKEN_POS offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_TYPE { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_C_OBJECT_PROPERTY_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_BYTE_OFFSET { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, byteOffset)==48, "Check AS_C_OBJECT_PROPERTY_BYTE_OFFSET offset"); } }
namespace { namespace check_AS_C_BUILDER_NUM_ERRORS { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, numErrors)==0, "Check AS_C_BUILDER_NUM_ERRORS offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_NODE_TYPE { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, nodeType)==0, "Check AS_C_SCRIPT_NODE_NODE_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_LAST_CHILD { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, lastChild)==56, "Check AS_C_SCRIPT_NODE_LAST_CHILD offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_LENGTH { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenLength)==16, "Check AS_C_SCRIPT_NODE_TOKEN_LENGTH offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_FLAGS { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, flags)==48, "Check AS_C_TYPE_INFO_FLAGS offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_COPYFACTORY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, copyfactory)==8, "Check AS_S_TYPE_BEHAVIOUR_COPYFACTORY offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_BC { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, bc)==0, "Check AS_C_EXPR_CONTEXT_BC offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, globalProperties)==1800, "Check AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_TYPE { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, type)==104, "Check AS_C_EXPR_CONTEXT_TYPE offset"); } }
namespace { namespace check_AS_C_EXPR_VALUE_STACK_OFFSET { using lc_type=asCExprValue; static_assert(__builtin_offsetof(lc_type, stackOffset)==26, "Check AS_C_EXPR_VALUE_STACK_OFFSET offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, copyconstruct)==16, "Check AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_EXPR_NODE { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, exprNode)==200, "Check AS_C_EXPR_CONTEXT_EXPR_NODE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_FACTORY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, factory)==0, "Check AS_S_TYPE_BEHAVIOUR_FACTORY offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==1928, "Check AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, defaultArgs)==216, "Check AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, functionBehaviours)==624, "Check AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_DESTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, destruct)==20, "Check AS_S_TYPE_BEHAVIOUR_DESTRUCT offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_IDX { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, idx)==44, "Check AS_C_SCRIPT_CODE_IDX offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_FIRST_CHILD { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, firstChild)==48, "Check AS_C_SCRIPT_NODE_FIRST_CHILD offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_NEXT { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, next)==32, "Check AS_C_SCRIPT_NODE_NEXT offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_IS_PURE_CONSTANT { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, isPureConstant)==93, "Check S_GLOBAL_VARIABLE_DESCRIPTION_IS_PURE_CONSTANT offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, datatype)==56, "Check S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, declaredAtNode)==8, "Check S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, property)==48, "Check S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY offset"); } }
namespace { namespace check_AS_C_BUILDER_MODULE { using lc_type=asCBuilder; static_assert(__builtin_offsetof(lc_type, module)==24, "Check AS_C_BUILDER_MODULE offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_NAME { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, name)==24, "Check S_GLOBAL_VARIABLE_DESCRIPTION_NAME offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_NS { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, ns)==80, "Check S_GLOBAL_VARIABLE_DESCRIPTION_NS offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_ID { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, id)==48, "Check AS_C_GLOBAL_PROPERTY_ID offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_INDEX { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, index)==88, "Check S_GLOBAL_VARIABLE_DESCRIPTION_INDEX offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_CONSTANT_VALUE { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, constantValue)==96, "Check S_GLOBAL_VARIABLE_DESCRIPTION_CONSTANT_VALUE offset"); } }
namespace { namespace check_S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE { using lc_type=sGlobalVariableDescription; static_assert(__builtin_offsetof(lc_type, initializationNode)==16, "Check S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_METHOD_NAME { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, methodName)==216, "Check AS_C_EXPR_CONTEXT_METHOD_NAME offset"); } }
namespace { namespace check_AS_C_EXPR_VALUE_DATA_TYPE { using lc_type=asCExprValue; static_assert(__builtin_offsetof(lc_type, dataType)==0, "Check AS_C_EXPR_VALUE_DATA_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_EP { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, ep)==5592, "Check AS_C_SCRIPT_ENGINE_EP offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_IS_CLEAN_ARG { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, isCleanArg)==156, "Check AS_C_EXPR_CONTEXT_IS_CLEAN_ARG offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_STRING_TYPE { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, stringType)==1584, "Check AS_C_SCRIPT_ENGINE_STRING_TYPE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_ADDREF { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, addref)==28, "Check AS_S_TYPE_BEHAVIOUR_ADDREF offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_RELEASE { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, release)==32, "Check AS_S_TYPE_BEHAVIOUR_RELEASE offset"); } }
namespace { namespace check_AS_S_NAMED_ARGUMENT_NAME { using lc_type=asSNamedArgument; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_NAMED_ARGUMENT_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_CODE { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, code)==24, "Check AS_C_SCRIPT_CODE_CODE offset"); } }
namespace { namespace check_AS_S_NAMED_ARGUMENT_CTX { using lc_type=asSNamedArgument; static_assert(__builtin_offsetof(lc_type, ctx)==24, "Check AS_S_NAMED_ARGUMENT_CTX offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_PREV { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, prev)==40, "Check AS_C_SCRIPT_NODE_PREV offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNC_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcType)==272, "Check AS_C_SCRIPT_FUNCTION_FUNC_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, virtualFunctionTable)==256, "Check AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, vfTableIdx)==332, "Check AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterNames)==152, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES offset"); } }
namespace { namespace check_AS_S_OVERLOAD_CANDIDATE_FUNC_ID { using lc_type=asSOverloadCandidate; static_assert(__builtin_offsetof(lc_type, funcId)==0, "Check AS_S_OVERLOAD_CANDIDATE_FUNC_ID offset"); } }
namespace { namespace check_AS_S_OVERLOAD_CANDIDATE_COST { using lc_type=asSOverloadCandidate; static_assert(__builtin_offsetof(lc_type, cost)==4, "Check AS_S_OVERLOAD_CANDIDATE_COST offset"); } }
namespace { namespace check_AS_S_NAMED_ARGUMENT_MATCH { using lc_type=asSNamedArgument; static_assert(__builtin_offsetof(lc_type, match)==32, "Check AS_S_NAMED_ARGUMENT_MATCH offset"); } }
namespace { namespace check_AS_C_SCRIPT_CODE_NAME { using lc_type=asCScriptCode; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_SCRIPT_CODE_NAME offset"); } }
namespace { namespace check_S_VARIABLE_IS_PURE_CONSTANT { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, isPureConstant)==53, "Check S_VARIABLE_IS_PURE_CONSTANT offset"); } }
namespace { namespace check_S_VARIABLE_CONSTANT_VALUE { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, constantValue)==56, "Check S_VARIABLE_CONSTANT_VALUE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_LIST_FACTORY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, listFactory)==4, "Check AS_S_TYPE_BEHAVIOUR_LIST_FACTORY offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, templateSubTypes)==448, "Check AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_LIST_PATTERN { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, listPattern)==312, "Check AS_C_SCRIPT_FUNCTION_LIST_PATTERN offset"); } }
namespace { namespace check_AS_S_LIST_PATTERN_NODE_TYPE { using lc_type=asSListPatternNode; static_assert(__builtin_offsetof(lc_type, type)==8, "Check AS_S_LIST_PATTERN_NODE_TYPE offset"); } }
namespace { namespace check_AS_S_LIST_PATTERN_NODE_NEXT { using lc_type=asSListPatternNode; static_assert(__builtin_offsetof(lc_type, next)==16, "Check AS_S_LIST_PATTERN_NODE_NEXT offset"); } }
namespace { namespace check_AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE { using lc_type=asSListPatternDataTypeNode; static_assert(__builtin_offsetof(lc_type, dataType)==24, "Check AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE offset"); } }
namespace { namespace check_AS_C_VARIABLE_SCOPE_IS_BREAK_SCOPE { using lc_type=asCVariableScope; static_assert(__builtin_offsetof(lc_type, isBreakScope)==8, "Check AS_C_VARIABLE_SCOPE_IS_BREAK_SCOPE offset"); } }
namespace { namespace check_AS_C_VARIABLE_SCOPE_IS_CONTINUE_SCOPE { using lc_type=asCVariableScope; static_assert(__builtin_offsetof(lc_type, isContinueScope)==9, "Check AS_C_VARIABLE_SCOPE_IS_CONTINUE_SCOPE offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_DEFERRED_PARAMS { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, deferredParams)==168, "Check AS_C_EXPR_CONTEXT_DEFERRED_PARAMS offset"); } }
namespace { namespace check_S_VARIABLE_IS_INITIALIZED { using lc_type=sVariable; static_assert(__builtin_offsetof(lc_type, isInitialized)==52, "Check S_VARIABLE_IS_INITIALIZED offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_COPY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, copy)==24, "Check AS_S_TYPE_BEHAVIOUR_COPY offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptTypeBehaviours)==136, "Check AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_METHODS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, methods)==152, "Check AS_C_OBJECT_TYPE_METHODS offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_ENUM_VALUE { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, enumValue)==240, "Check AS_C_EXPR_CONTEXT_ENUM_VALUE offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_FUNCDEF { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, funcdef)==120, "Check AS_C_FUNCDEF_TYPE_FUNCDEF offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_PROPERTY_GET { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, property_get)==144, "Check AS_C_EXPR_CONTEXT_PROPERTY_GET offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_PROPERTY_SET { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, property_set)==148, "Check AS_C_EXPR_CONTEXT_PROPERTY_SET offset"); } }
namespace { namespace check_AS_C_SCRIPT_NODE_TOKEN_TYPE { using lc_type=asCScriptNode; static_assert(__builtin_offsetof(lc_type, tokenType)==4, "Check AS_C_SCRIPT_NODE_TOKEN_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_PRIVATE { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isPrivate)==61, "Check AS_C_OBJECT_PROPERTY_IS_PRIVATE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_INHERITED { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isInherited)==63, "Check AS_C_OBJECT_PROPERTY_IS_INHERITED offset"); } }
namespace { namespace check_AS_C_MODULE_ACCESS_MASK { using lc_type=asCModule; static_assert(__builtin_offsetof(lc_type, accessMask)==80, "Check AS_C_MODULE_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ACCESS_MASK { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, accessMask)==276, "Check AS_C_SCRIPT_FUNCTION_ACCESS_MASK offset"); } }
namespace { namespace check_AS_S_NAME_SPACE_NAME { using lc_type=asSNameSpace; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_NAME_SPACE_NAME offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_TYPE { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_C_GLOBAL_PROPERTY_TYPE offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_NAME { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_GLOBAL_PROPERTY_NAME offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME_SPACE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, nameSpace)==32, "Check AS_C_TYPE_INFO_NAME_SPACE offset"); } }
namespace { namespace check_AS_S_DEFERRED_PARAM_ARG_NODE { using lc_type=asSDeferredParam; static_assert(__builtin_offsetof(lc_type, argNode)==0, "Check AS_S_DEFERRED_PARAM_ARG_NODE offset"); } }
namespace { namespace check_AS_S_DEFERRED_PARAM_ARG_TYPE { using lc_type=asSDeferredParam; static_assert(__builtin_offsetof(lc_type, argType)==8, "Check AS_S_DEFERRED_PARAM_ARG_TYPE offset"); } }
namespace { namespace check_AS_S_DEFERRED_PARAM_ARG_IN_OUT_FLAGS { using lc_type=asSDeferredParam; static_assert(__builtin_offsetof(lc_type, argInOutFlags)==48, "Check AS_S_DEFERRED_PARAM_ARG_IN_OUT_FLAGS offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_ORIG_EXPR { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, origExpr)==208, "Check AS_C_EXPR_CONTEXT_ORIG_EXPR offset"); } }
namespace { namespace check_AS_S_DEFERRED_PARAM_ORIG_EXPR { using lc_type=asSDeferredParam; static_assert(__builtin_offsetof(lc_type, origExpr)==56, "Check AS_S_DEFERRED_PARAM_ORIG_EXPR offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_NAME_SPACES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, nameSpaces)==5256, "Check AS_C_SCRIPT_ENGINE_NAME_SPACES offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_PROPERTY_REF { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, property_ref)==154, "Check AS_C_EXPR_CONTEXT_PROPERTY_REF offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_PROPERTY_CONST { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, property_const)==152, "Check AS_C_EXPR_CONTEXT_PROPERTY_CONST offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_PROPERTY_HANDLE { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, property_handle)==153, "Check AS_C_EXPR_CONTEXT_PROPERTY_HANDLE offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_PROPERTY_ARG { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, property_arg)==160, "Check AS_C_EXPR_CONTEXT_PROPERTY_ARG offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_PROTECTED { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isProtected)==62, "Check AS_C_OBJECT_PROPERTY_IS_PROTECTED offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, compositeOffset)==56, "Check AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isCompositeIndirect)==60, "Check AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_IS_VOID_EXPRESSION { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, isVoidExpression)==155, "Check AS_C_EXPR_CONTEXT_IS_VOID_EXPRESSION offset"); } }
namespace { namespace check_AS_C_EXPR_CONTEXT_IS_ANONYMOUS_INIT_LIST { using lc_type=asCExprContext; static_assert(__builtin_offsetof(lc_type, isAnonymousInitList)==264, "Check AS_C_EXPR_CONTEXT_IS_ANONYMOUS_INIT_LIST offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_ENGINE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, engine)==64, "Check AS_C_TYPE_INFO_ENGINE offset"); } }
static_assert(sizeof(asCExprValue) >= 25 && sizeof(asCDataType) == 24 && sizeof(asCString) == 24);
static_assert(sizeof(asCArray<int>) == 32 && offsetof(asCArray<int>, buf) == 16);
static_assert(offsetof(asCArray<int>, maxLength) == 12 && sizeof(asETypeModifiers) == 4);

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(language, i_string_factory_release_string_constant, asIStringFactory, &asIStringFactory::ReleaseStringConstant, LichField::word, LichField::address);
LICH_SLOT(language, c_type_info_get_flags, asCTypeInfo, &asCTypeInfo::GetFlags, LichField::word);
LICH_SLOT(language, i_string_factory_get_string_constant, asIStringFactory, &asIStringFactory::GetStringConstant, LichField::address, LichField::address, LichField::word);
LICH_SLOT(language, c_script_function_get_object_type, asCScriptFunction, &asCScriptFunction::GetObjectType, LichField::address);
LICH_SLOT(language, c_script_function_get_name, asCScriptFunction, &asCScriptFunction::GetName, LichField::address);
LICH_SLOT(language, c_script_function_is_private, asCScriptFunction, &asCScriptFunction::IsPrivate, LichField::flag);
LICH_SLOT(language, c_script_function_is_protected, asCScriptFunction, &asCScriptFunction::IsProtected, LichField::flag);
LICH_SLOT(language, i_type_info_derives_from, asITypeInfo, &asITypeInfo::DerivesFrom, LichField::flag, LichField::address);
LICH_SLOT(language, c_script_function_get_param_count, asCScriptFunction, &asCScriptFunction::GetParamCount, LichField::word);
LICH_SLOT(language, c_object_type_derives_from, asCObjectType, &asCObjectType::DerivesFrom, LichField::flag, LichField::address);
LICH_SLOT(language, c_type_info_derives_from, asCTypeInfo, &asCTypeInfo::DerivesFrom, LichField::flag, LichField::address);

static_assert(sizeof(sPropertyInitializer) == 48, "Array element size");
static_assert(sizeof(asSNamedArgument) == 40, "Array element size");
static_assert(sizeof(asSOverloadCandidate) == 8, "Array element size");
static_assert(sizeof(asSDeferredParam) == 64, "Array element size");
static_assert(sizeof(asCExprValue) == 40, "Operand layout");
static_assert(sizeof(asSNamedArgument) == 40, "Operand layout");
static_assert(sizeof(asSDeferredParam) == 64, "Operand layout");
