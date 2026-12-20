// ABI storage, native library calls and class dispatch for Memory/allocation.
// Game logic lives in ../src/memory/allocation.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: allocation.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------
#include "allocation.h"

#include <Internal/error.h>

#include <cstdlib>

static_assert(sizeof(Allocation)==840 && std::is_trivially_default_constructible<StackAllocator>::value,
              "Allocation members must be initialized by Init");

namespace { namespace check_ALLOCATION_MEM_BLOCK_STACK_ALLOCATOR { using lc_type=Allocation; static_assert(__builtin_offsetof(lc_type, mem_block_stack_allocator)==832, "Check ALLOCATION_MEM_BLOCK_STACK_ALLOCATOR offset"); } }
namespace { namespace check_ALLOCATION_STACK { using lc_type=Allocation; static_assert(__builtin_offsetof(lc_type, stack)==0, "Check ALLOCATION_STACK offset"); } }
namespace { namespace check_STACK_MEM_V { using lc_type=StackMem; static_assert(__builtin_offsetof(lc_type, v)==0, "Check STACK_MEM_V offset"); } }
