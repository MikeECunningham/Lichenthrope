// Lichenthrope, altered bindings for AngelScript 2.32 as_string. See ../LICENSE.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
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

#include "as_config.h"

#include <stdarg.h>		// va_list, va_start(), etc
#include <stdlib.h>		// strtod(), strtol()
#include <string.h>		// some compilers declare memcpy() here

#include "as_string.h"
#include "as_string_util.h"

static_assert(sizeof(std::va_list)==24 && alignof(std::va_list)==8,
              "SysV argument cursor");
static_assert(sizeof(asCString) == 24 && alignof(asCString) == 8, "string alignment");
static_assert(__builtin_offsetof(asCString, local) == 8 && sizeof(asCString::local) == 12, "inline string storage");
static_assert(__builtin_offsetof(asCString, dynamic) == 8, "string alignment");
static_assert(sizeof(asCStringPointer) == 24, "string view size");
namespace { namespace check_AS_C_STRING_LENGTH { using lc_type=asCString; static_assert(__builtin_offsetof(lc_type, length)==0, "Check AS_C_STRING_LENGTH offset"); } }
namespace { namespace check_AS_C_STRING_POINTER_STRING { using lc_type=asCStringPointer; static_assert(__builtin_offsetof(lc_type, string)==0, "Check AS_C_STRING_POINTER_STRING offset"); } }
namespace { namespace check_AS_C_STRING_POINTER_LENGTH { using lc_type=asCStringPointer; static_assert(__builtin_offsetof(lc_type, length)==8, "Check AS_C_STRING_POINTER_LENGTH offset"); } }
namespace { namespace check_AS_C_STRING_POINTER_CSTRING { using lc_type=asCStringPointer; static_assert(__builtin_offsetof(lc_type, cstring)==16, "Check AS_C_STRING_POINTER_CSTRING offset"); } }
