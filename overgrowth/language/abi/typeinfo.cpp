// Lichenthrope, altered bindings for AngelScript 2.32 as_typeinfo. See ../LICENSE.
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
// as_typeinfo.cpp
//

#include "as_config.h"
#include "as_typeinfo.h"
#include "as_scriptengine.h"

BEGIN_AS_NAMESPACE
static_assert(sizeof(asCTypeInfo)==120 && sizeof(asCEnumType)==152 &&
              sizeof(asCTypedefType)==144 && sizeof(asCFuncdefType)==136);
END_AS_NAMESPACE

namespace { namespace check_AS_C_TYPE_INFO_EXTERNAL_REF_COUNT { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, externalRefCount)==112, "Check AS_C_TYPE_INFO_EXTERNAL_REF_COUNT offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_INTERNAL_REF_COUNT { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, internalRefCount)==116, "Check AS_C_TYPE_INFO_INTERNAL_REF_COUNT offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_ENGINE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, engine)==64, "Check AS_C_TYPE_INFO_ENGINE offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_MODULE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, module)==72, "Check AS_C_TYPE_INFO_MODULE offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_SIZE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, size)==40, "Check AS_C_TYPE_INFO_SIZE offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_FLAGS { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, flags)==48, "Check AS_C_TYPE_INFO_FLAGS offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_TYPE_ID { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, typeId)==44, "Check AS_C_TYPE_INFO_TYPE_ID offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_SCRIPT_SECTION_IDX { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, scriptSectionIdx)==56, "Check AS_C_TYPE_INFO_SCRIPT_SECTION_IDX offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_DECLARED_AT { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, declaredAt)==60, "Check AS_C_TYPE_INFO_DECLARED_AT offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_ACCESS_MASK { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, accessMask)==52, "Check AS_C_TYPE_INFO_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME_SPACE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, nameSpace)==32, "Check AS_C_TYPE_INFO_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_NAME_SPACES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, nameSpaces)==5256, "Check AS_C_SCRIPT_ENGINE_NAME_SPACES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, engineRWLock)==5536, "Check AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_USER_DATA { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, userData)==80, "Check AS_C_TYPE_INFO_USER_DATA offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, name)==8, "Check AS_C_TYPE_INFO_NAME offset"); } }
namespace { namespace check_AS_S_NAME_SPACE_NAME { using lc_type=asSNameSpace; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_NAME_SPACE_NAME offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_GROUP_NAME { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, groupName)==0, "Check AS_C_CONFIG_GROUP_GROUP_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, cleanTypeInfoFuncs)==5472, "Check AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS offset"); } }
namespace { namespace check_S_TYPE_INFO_CLEAN_TYPE { using lc_type=asCScriptEngine::STypeInfoClean; static_assert(__builtin_offsetof(lc_type, type)==0, "Check S_TYPE_INFO_CLEAN_TYPE offset"); } }
namespace { namespace check_S_TYPE_INFO_CLEAN_CLEAN_FUNC { using lc_type=asCScriptEngine::STypeInfoClean; static_assert(__builtin_offsetof(lc_type, cleanFunc)==8, "Check S_TYPE_INFO_CLEAN_CLEAN_FUNC offset"); } }
namespace { namespace check_AS_C_ENUM_TYPE_ENUM_VALUES { using lc_type=asCEnumType; static_assert(__builtin_offsetof(lc_type, enumValues)==120, "Check AS_C_ENUM_TYPE_ENUM_VALUES offset"); } }
namespace { namespace check_AS_S_ENUM_VALUE_VALUE { using lc_type=asSEnumValue; static_assert(__builtin_offsetof(lc_type, value)==24, "Check AS_S_ENUM_VALUE_VALUE offset"); } }
namespace { namespace check_AS_S_ENUM_VALUE_NAME { using lc_type=asSEnumValue; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_S_ENUM_VALUE_NAME offset"); } }
namespace { namespace check_AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE { using lc_type=asCTypedefType; static_assert(__builtin_offsetof(lc_type, aliasForType)==120, "Check AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, name)==72, "Check AS_C_SCRIPT_FUNCTION_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME_SPACE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, nameSpace)==280, "Check AS_C_SCRIPT_FUNCTION_NAME_SPACE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_MODULE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, module)==32, "Check AS_C_SCRIPT_FUNCTION_MODULE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_ACCESS_MASK { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, accessMask)==276, "Check AS_C_SCRIPT_FUNCTION_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_FUNCDEF { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, funcdef)==120, "Check AS_C_FUNCDEF_TYPE_FUNCDEF offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_PARENT_CLASS { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, parentClass)==128, "Check AS_C_FUNCDEF_TYPE_PARENT_CLASS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcdefType)==288, "Check AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, childFuncDefs)==288, "Check AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS offset"); } }
