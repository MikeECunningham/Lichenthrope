// Lichenthrope, altered bindings for AngelScript 2.32 as_thread. See ../LICENSE.
#include <cstdarg>
#include "support.h"
/*
   AngelCode Scripting Library
   Copyright (c) 2003-2014 Andreas Jonsson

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
// as_thread.cpp
//
// Functions for multi threading support
//

#include "as_config.h"
#include "as_thread.h"
#include "as_atomic.h"

BEGIN_AS_NAMESPACE


// Rust constructs both POSIX locks on either side of the manager state.
static_assert(__builtin_offsetof(asCThreadManager, appRWLock)==8 &&
              __builtin_offsetof(asCThreadManager, refCount)==64 &&
              __builtin_offsetof(asCThreadManager, tlsKey)==68 &&
              __builtin_offsetof(asCThreadManager, criticalSection)==72, "thread manager layout");
static_assert(sizeof(asCThreadManager)==112, "manager storage");
static_assert(sizeof(asCThreadLocalData)==56, "thread storage");
static_assert(sizeof(pthread_key_t)==4 && sizeof(asDWORD)==4, "TLS key width");
static_assert(__builtin_offsetof(asCThreadLocalData, string)==32, "thread string");
static_assert(sizeof(asCThreadCriticalSection)==sizeof(pthread_mutex_t), "mutex storage");
static_assert(sizeof(asCThreadReadWriteLock)==sizeof(pthread_rwlock_t), "rwlock storage");
static_assert(asOUT_OF_MEMORY==-27 && asCONTEXT_ACTIVE==-2 && asINVALID_ARG==-5, "status codes");

END_AS_NAMESPACE

namespace { namespace check_AS_C_THREAD_MANAGER_APP_RW_LOCK { using lc_type=asCThreadManager; static_assert(__builtin_offsetof(lc_type, appRWLock)==8, "Check AS_C_THREAD_MANAGER_APP_RW_LOCK offset"); } }
namespace { namespace check_AS_C_THREAD_MANAGER_TLS_KEY { using lc_type=asCThreadManager; static_assert(__builtin_offsetof(lc_type, tlsKey)==68, "Check AS_C_THREAD_MANAGER_TLS_KEY offset"); } }
namespace { namespace check_AS_C_THREAD_MANAGER_REF_COUNT { using lc_type=asCThreadManager; static_assert(__builtin_offsetof(lc_type, refCount)==64, "Check AS_C_THREAD_MANAGER_REF_COUNT offset"); } }
namespace { namespace check_AS_C_THREAD_MANAGER_CRITICAL_SECTION { using lc_type=asCThreadManager; static_assert(__builtin_offsetof(lc_type, criticalSection)==72, "Check AS_C_THREAD_MANAGER_CRITICAL_SECTION offset"); } }
namespace { namespace check_AS_C_THREAD_LOCAL_DATA_ACTIVE_CONTEXTS { using lc_type=asCThreadLocalData; static_assert(__builtin_offsetof(lc_type, activeContexts)==0, "Check AS_C_THREAD_LOCAL_DATA_ACTIVE_CONTEXTS offset"); } }
namespace { namespace check_AS_C_THREAD_CRITICAL_SECTION_CS { using lc_type=asCThreadCriticalSection; static_assert(__builtin_offsetof(lc_type, cs)==0, "Check AS_C_THREAD_CRITICAL_SECTION_CS offset"); } }
namespace { namespace check_AS_C_THREAD_READ_WRITE_LOCK_LOCK { using lc_type=asCThreadReadWriteLock; static_assert(__builtin_offsetof(lc_type, lock)==0, "Check AS_C_THREAD_READ_WRITE_LOCK_LOCK offset"); } }
