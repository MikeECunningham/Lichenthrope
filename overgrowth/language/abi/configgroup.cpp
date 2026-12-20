// Lichenthrope, altered bindings for AngelScript 2.32 as_configgroup. See ../LICENSE.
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
// as_configgroup.cpp
//
// This class holds configuration groups for the engine
//

#include "as_config.h"
#include "as_configgroup.h"
#include "as_scriptengine.h"
#include "as_texts.h"

BEGIN_AS_NAMESPACE



END_AS_NAMESPACE

namespace { namespace check_AS_C_CONFIG_GROUP_REF_COUNT { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, refCount)==24, "Check AS_C_CONFIG_GROUP_REF_COUNT offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_TYPES { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, types)==32, "Check AS_C_CONFIG_GROUP_TYPES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, name)==8, "Check AS_C_TYPE_INFO_NAME offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_REFERENCED_CONFIG_GROUPS { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, referencedConfigGroups)==128, "Check AS_C_CONFIG_GROUP_REFERENCED_CONFIG_GROUPS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_RETURN_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, returnType)==96, "Check AS_C_SCRIPT_FUNCTION_RETURN_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, parameterTypes)==120, "Check AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_FLAGS { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, flags)==48, "Check AS_C_TYPE_INFO_FLAGS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, generatedTemplateTypes)==4272, "Check AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_GENERATED_TEMPLATE_INSTANCES { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, generatedTemplateInstances)==160, "Check AS_C_CONFIG_GROUP_GENERATED_TEMPLATE_INSTANCES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_EXTERNAL_REF_COUNT { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, externalRefCount)==112, "Check AS_C_TYPE_INFO_EXTERNAL_REF_COUNT offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_GLOBAL_PROPS { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, globalProps)==96, "Check AS_C_CONFIG_GROUP_GLOBAL_PROPS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredGlobalProps)==1208, "Check AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS offset"); } }
namespace { namespace check_AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS { using lc_type=asCConfigGroup; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==64, "Check AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredGlobalFuncs)==1360, "Check AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, allRegisteredTypes)==1616, "Check AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME_SPACE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, nameSpace)==32, "Check AS_C_TYPE_INFO_NAME_SPACE offset"); } }
namespace { namespace check_AS_S_MAP_NODE_VALUE { using lc_type=asSMapNode<asSNameSpaceNamePair, asCTypeInfo *>; static_assert(__builtin_offsetof(lc_type, value)==64, "Check AS_S_MAP_NODE_VALUE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, defaultArrayObjectType)==128, "Check AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredTypeDefs)==1144, "Check AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredEnums)==1176, "Check AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredTemplateTypes)==1544, "Check AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredFuncDefs)==1512, "Check AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, registeredObjTypes)==1112, "Check AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, templateInstanceTypes)==1736, "Check AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES offset"); } }

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(language, c_object_type_destroy_internal, asCObjectType, &asCObjectType::DestroyInternal, LichField::none);
LICH_SLOT(language, c_type_info_destroy_internal, asCTypeInfo, &asCTypeInfo::DestroyInternal, LichField::none);
