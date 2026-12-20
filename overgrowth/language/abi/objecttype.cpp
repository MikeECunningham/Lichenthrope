// Lichenthrope, altered bindings for AngelScript 2.32 as_objecttype. See ../LICENSE.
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
// as_objecttype.cpp
//
// A class for storing object type information
//

#include <stdio.h>

#include "as_config.h"
#include "as_objecttype.h"
#include "as_configgroup.h"
#include "as_scriptengine.h"

BEGIN_AS_NAMESPACE
static_assert(sizeof(asCObjectType)==488 && sizeof(asSTypeBehaviour)==128 &&
              __builtin_offsetof(asCObjectType,interfaceVFTOffsets)==216);
END_AS_NAMESPACE

namespace { namespace check_AS_C_OBJECT_TYPE_DERIVED_FROM { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, derivedFrom)==248, "Check AS_C_OBJECT_TYPE_DERIVED_FROM offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_ACCEPT_VALUE_SUB_TYPE { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, acceptValueSubType)==480, "Check AS_C_OBJECT_TYPE_ACCEPT_VALUE_SUB_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_ACCEPT_REF_SUB_TYPE { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, acceptRefSubType)==481, "Check AS_C_OBJECT_TYPE_ACCEPT_REF_SUB_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, childFuncDefs)==288, "Check AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_ENGINE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, engine)==64, "Check AS_C_TYPE_INFO_ENGINE offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_FLAGS { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, flags)==48, "Check AS_C_TYPE_INFO_FLAGS offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, templateSubTypes)==448, "Check AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES offset"); } }
namespace { namespace check_AS_C_FUNCDEF_TYPE_PARENT_CLASS { using lc_type=asCFuncdefType; static_assert(__builtin_offsetof(lc_type, parentClass)==128, "Check AS_C_FUNCDEF_TYPE_PARENT_CLASS offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_EXTERNAL_REF_COUNT { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, externalRefCount)==112, "Check AS_C_TYPE_INFO_EXTERNAL_REF_COUNT offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_MODULE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, module)==72, "Check AS_C_TYPE_INFO_MODULE offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_TYPE_ID { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, typeId)==44, "Check AS_C_TYPE_INFO_TYPE_ID offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_INTERFACES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, interfaces)==184, "Check AS_C_OBJECT_TYPE_INTERFACES offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_SIZE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, size)==40, "Check AS_C_TYPE_INFO_SIZE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_BEH { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, beh)==320, "Check AS_C_OBJECT_TYPE_BEH offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_FACTORIES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, factories)==64, "Check AS_S_TYPE_BEHAVIOUR_FACTORIES offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_METHODS { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, methods)==152, "Check AS_C_OBJECT_TYPE_METHODS offset"); } }
namespace { namespace check_AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS { using lc_type=asCScriptEngine; static_assert(__builtin_offsetof(lc_type, scriptFunctions)==1928, "Check AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_FUNC_TYPE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, funcType)==272, "Check AS_C_SCRIPT_FUNCTION_FUNC_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, virtualFunctionTable)==256, "Check AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, vfTableIdx)==332, "Check AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_NAME { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, name)==72, "Check AS_C_SCRIPT_FUNCTION_NAME offset"); } }
namespace { namespace check_AS_C_SCRIPT_FUNCTION_MODULE { using lc_type=asCScriptFunction; static_assert(__builtin_offsetof(lc_type, module)==32, "Check AS_C_SCRIPT_FUNCTION_MODULE offset"); } }
namespace { namespace check_AS_C_OBJECT_TYPE_PROPERTIES { using lc_type=asCObjectType; static_assert(__builtin_offsetof(lc_type, properties)==120, "Check AS_C_OBJECT_TYPE_PROPERTIES offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_NAME { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_C_OBJECT_PROPERTY_NAME offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_TYPE { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_C_OBJECT_PROPERTY_TYPE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_PRIVATE { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isPrivate)==61, "Check AS_C_OBJECT_PROPERTY_IS_PRIVATE offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_PROTECTED { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isProtected)==62, "Check AS_C_OBJECT_PROPERTY_IS_PROTECTED offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_BYTE_OFFSET { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, byteOffset)==48, "Check AS_C_OBJECT_PROPERTY_BYTE_OFFSET offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_ACCESS_MASK { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, accessMask)==52, "Check AS_C_OBJECT_PROPERTY_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, compositeOffset)==56, "Check AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isCompositeIndirect)==60, "Check AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT offset"); } }
namespace { namespace check_AS_C_THREAD_LOCAL_DATA_STRING { using lc_type=asCThreadLocalData; static_assert(__builtin_offsetof(lc_type, string)==32, "Check AS_C_THREAD_LOCAL_DATA_STRING offset"); } }
namespace { namespace check_AS_C_TYPE_INFO_NAME_SPACE { using lc_type=asCTypeInfo; static_assert(__builtin_offsetof(lc_type, nameSpace)==32, "Check AS_C_TYPE_INFO_NAME_SPACE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_DESTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, destruct)==20, "Check AS_S_TYPE_BEHAVIOUR_DESTRUCT offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_ADDREF { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, addref)==28, "Check AS_S_TYPE_BEHAVIOUR_ADDREF offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_RELEASE { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, release)==32, "Check AS_S_TYPE_BEHAVIOUR_RELEASE offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcGetRefCount)==40, "Check AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcSetFlag)==44, "Check AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcGetFlag)==48, "Check AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcEnumReferences)==52, "Check AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, gcReleaseAllReferences)==56, "Check AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, templateCallback)==36, "Check AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_LIST_FACTORY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, listFactory)==4, "Check AS_S_TYPE_BEHAVIOUR_LIST_FACTORY offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, getWeakRefFlag)==60, "Check AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, constructors)==96, "Check AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS offset"); } }
namespace { namespace check_AS_C_OBJECT_PROPERTY_IS_INHERITED { using lc_type=asCObjectProperty; static_assert(__builtin_offsetof(lc_type, isInherited)==63, "Check AS_C_OBJECT_PROPERTY_IS_INHERITED offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_FACTORY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, factory)==0, "Check AS_S_TYPE_BEHAVIOUR_FACTORY offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_COPYFACTORY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, copyfactory)==8, "Check AS_S_TYPE_BEHAVIOUR_COPYFACTORY offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_CONSTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, construct)==12, "Check AS_S_TYPE_BEHAVIOUR_CONSTRUCT offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, copyconstruct)==16, "Check AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT offset"); } }
namespace { namespace check_AS_S_TYPE_BEHAVIOUR_COPY { using lc_type=asSTypeBehaviour; static_assert(__builtin_offsetof(lc_type, copy)==24, "Check AS_S_TYPE_BEHAVIOUR_COPY offset"); } }

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(language, c_script_engine_get_function_by_id, asCScriptEngine, &asCScriptEngine::GetFunctionById, LichField::address, LichField::word);
static_assert(sizeof(asCObjectProperty) == 64, "Compiler record layout");
