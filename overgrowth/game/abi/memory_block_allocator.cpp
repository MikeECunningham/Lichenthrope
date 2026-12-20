// ABI storage, native library calls and class dispatch for Memory/block_allocator.
// Game logic lives in ../src/memory/block_allocator.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: block_allocator.cpp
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
#include "block_allocator.h"

#include <Memory/allocation.h>
#include <Internal/integer.h>
#include <Logging/logdata.h>
#include <Threading/thread_sanity.h>

#include <cstring>
#include <cstdlib>
#include <cmath>
#include <climits>

using std::endl;
using std::vector;




#include <Memory/stack_allocator.h>
static_assert(sizeof(Bitarray)==16 && sizeof(BlockAllocation)==24 && sizeof(StackAllocator)==832);
static_assert(offsetof(BlockAllocation,block_count)==8 && offsetof(BlockAllocation,ptr)==16);
#ifdef DEBUG_DISABLE_STACK_ALLOCATOR
#error "The Rust stack allocator uses the release allocation policy"
#endif
extern "C" bool lich_block_room(const Bitarray*,size_t,size_t);
extern "C" void* lich_block_take(Bitarray*,BlockAllocation*,void*,size_t,size_t);
extern "C" bool lich_block_release(Bitarray*,BlockAllocation*,void*);


namespace { namespace check_BLOCK_ALLOCATOR_NO_LOG { using lc_type=BlockAllocator; static_assert(__builtin_offsetof(lc_type, no_log)==0, "Check BLOCK_ALLOCATOR_NO_LOG offset"); } }
namespace { namespace check_BLOCK_ALLOCATOR_BASE_MEM { using lc_type=BlockAllocator; static_assert(__builtin_offsetof(lc_type, base_mem)==8, "Check BLOCK_ALLOCATOR_BASE_MEM offset"); } }
namespace { namespace check_BLOCK_ALLOCATOR_BLOCK_COUNT { using lc_type=BlockAllocator; static_assert(__builtin_offsetof(lc_type, block_count)==16, "Check BLOCK_ALLOCATOR_BLOCK_COUNT offset"); } }
namespace { namespace check_BLOCK_ALLOCATOR_BLOCKSIZE { using lc_type=BlockAllocator; static_assert(__builtin_offsetof(lc_type, blocksize)==24, "Check BLOCK_ALLOCATOR_BLOCKSIZE offset"); } }
namespace { namespace check_BLOCK_ALLOCATOR_BACKUP { using lc_type=BlockAllocator; static_assert(__builtin_offsetof(lc_type, backup)==32, "Check BLOCK_ALLOCATOR_BACKUP offset"); } }
namespace { namespace check_BLOCK_ALLOCATOR_ALLOCATIONS { using lc_type=BlockAllocator; static_assert(__builtin_offsetof(lc_type, allocations)==56, "Check BLOCK_ALLOCATOR_ALLOCATIONS offset"); } }
namespace { namespace check_BLOCK_ALLOCATOR_ALLOCATIONS_PLACEMENTS { using lc_type=BlockAllocator; static_assert(__builtin_offsetof(lc_type, allocations_placements)==64, "Check BLOCK_ALLOCATOR_ALLOCATIONS_PLACEMENTS offset"); } }

// Storage managed by view/owners.rs.
static_assert(sizeof(std::vector<void *>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(void *) == 8, "Element size for void *");

static_assert(sizeof(BlockAllocation) == 24 && std::is_trivially_destructible<BlockAllocation>::value, "Rust allocation layout");

static_assert(std::is_trivially_destructible<BlockAllocation>::value, "No block array cookie");
