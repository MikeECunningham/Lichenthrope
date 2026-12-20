// Lichenthrope, altered bindings for AngelScript 2.32 as_globalproperty. See ../LICENSE.
#include <cstdarg>
#include "support.h"
/*
   AngelCode Scripting Library
   Copyright (c) 2003-2015 Andreas Jonsson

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

#include "as_config.h"
#include "as_property.h"
#include "as_scriptengine.h"

BEGIN_AS_NAMESPACE



// The global property structure is responsible for allocating the storage
// method for script declared variables. Each allocation is independent of
// other global properties, so that variables can be added and removed at
// any time.

END_AS_NAMESPACE

namespace { namespace check_AS_C_GLOBAL_PROPERTY_STORAGE { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, storage)==88, "Check AS_C_GLOBAL_PROPERTY_STORAGE offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_MEMORY { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, memory)==80, "Check AS_C_GLOBAL_PROPERTY_MEMORY offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_MEMORY_ALLOCATED { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, memoryAllocated)==72, "Check AS_C_GLOBAL_PROPERTY_MEMORY_ALLOCATED offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_REAL_ADDRESS { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, realAddress)==64, "Check AS_C_GLOBAL_PROPERTY_REAL_ADDRESS offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_INIT_FUNC { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, initFunc)==96, "Check AS_C_GLOBAL_PROPERTY_INIT_FUNC offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_ACCESS_MASK { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, accessMask)==104, "Check AS_C_GLOBAL_PROPERTY_ACCESS_MASK offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_REF_COUNT { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, refCount)==108, "Check AS_C_GLOBAL_PROPERTY_REF_COUNT offset"); } }
namespace { namespace check_AS_C_GLOBAL_PROPERTY_TYPE { using lc_type=asCGlobalProperty; static_assert(__builtin_offsetof(lc_type, type)==24, "Check AS_C_GLOBAL_PROPERTY_TYPE offset"); } }
