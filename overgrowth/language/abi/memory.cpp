// Lichenthrope, altered bindings for AngelScript 2.32 as_memory. See ../LICENSE.
#include <cstdarg>
#include "support.h"
/*
   AngelCode Scripting Library
   Copyright (c) 2003-2016 Andreas Jonsson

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
// as_memory.cpp
//
// Overload the default memory management functions so that we
// can let the application decide how to do it.
//

#include <stdlib.h>

#include <malloc.h>

#include "as_config.h"
#include "as_memory.h"
#include "as_scriptnode.h"
#include "as_bytecode.h"

BEGIN_AS_NAMESPACE

// Lifetime and pool ownership are implemented in as_memory.rs.
static_assert(sizeof(asCMemoryMgr) == 104, "mutex and two pointer pools");
static_assert(sizeof(asCScriptNode) == 64, "node block size");
static_assert(sizeof(asCByteInstruction) == 56, "instruction block size");
static_assert(sizeof(size_t) == 8, "allocator width");

END_AS_NAMESPACE

namespace { namespace check_AS_C_MEMORY_MGR_CS { using lc_type=asCMemoryMgr; static_assert(__builtin_offsetof(lc_type, cs)==0, "Check AS_C_MEMORY_MGR_CS offset"); } }
namespace { namespace check_AS_C_MEMORY_MGR_SCRIPT_NODE_POOL { using lc_type=asCMemoryMgr; static_assert(__builtin_offsetof(lc_type, scriptNodePool)==40, "Check AS_C_MEMORY_MGR_SCRIPT_NODE_POOL offset"); } }
namespace { namespace check_AS_C_MEMORY_MGR_BYTE_INSTRUCTION_POOL { using lc_type=asCMemoryMgr; static_assert(__builtin_offsetof(lc_type, byteInstructionPool)==72, "Check AS_C_MEMORY_MGR_BYTE_INSTRUCTION_POOL offset"); } }
