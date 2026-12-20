// ABI storage, native library calls and class dispatch for Utility/block_allocator.
// Game logic lives in ../src/utility/block_allocator.rs.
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


/*
uint8_t * BlockAllactor::Allocate(uint32_t size) {
        std::lock_guard<std::mutex> guard(bitmapLock);
        uint32_t sizeOfAllocation = size;
        uint16_t nrOfBlocksNeeded = sizeOfAllocation / blockSize + (1 * ((sizeOfAllocation % blockSize) > 0));

        int32_t pos = FindFirstFreeBlock(nrOfBlocksNeeded);
        if (pos != -1) {
                DebugAllocationData debugData;
                debugData.allocationSize = nrOfBlocksNeeded * blockSize;

                allocations[pos] = debugData;// nrOfBlocksNeeded * blockSize;// +(blockSize % sizeOfAllocation);
                std::cout << (uint32_t)&pool[pos * blockSize] << std::endl;
                return &pool[pos * blockSize];
        }
        else {
                // This will lead to undefined behavior, but thats OK. We want to crash when this happens.
                std::cout << "Failed to get any memory" << std::endl;
                return nullptr;
        }
}
*/

namespace { namespace check_BLOCK_ALLOCTOR_THREAD_SAFE_SIZE { using lc_type=BlockAlloctorThreadSafe; static_assert(__builtin_offsetof(lc_type, size)==0, "Check BLOCK_ALLOCTOR_THREAD_SAFE_SIZE offset"); } }
namespace { namespace check_BLOCK_ALLOCTOR_THREAD_SAFE_BLOCK_SIZE { using lc_type=BlockAlloctorThreadSafe; static_assert(__builtin_offsetof(lc_type, blockSize)==4, "Check BLOCK_ALLOCTOR_THREAD_SAFE_BLOCK_SIZE offset"); } }
namespace { namespace check_BLOCK_ALLOCTOR_THREAD_SAFE_POOL { using lc_type=BlockAlloctorThreadSafe; static_assert(__builtin_offsetof(lc_type, pool)==72, "Check BLOCK_ALLOCTOR_THREAD_SAFE_POOL offset"); } }
namespace { namespace check_BLOCK_ALLOCTOR_THREAD_SAFE_NR_OF_BLOCKS { using lc_type=BlockAlloctorThreadSafe; static_assert(__builtin_offsetof(lc_type, nrOfBlocks)==8, "Check BLOCK_ALLOCTOR_THREAD_SAFE_NR_OF_BLOCKS offset"); } }
namespace { namespace check_BLOCK_ALLOCTOR_THREAD_SAFE_ALLOCATIONS { using lc_type=BlockAlloctorThreadSafe; static_assert(__builtin_offsetof(lc_type, allocations)==16, "Check BLOCK_ALLOCTOR_THREAD_SAFE_ALLOCATIONS offset"); } }
namespace { namespace check_BLOCK_ALLOCTOR_THREAD_SAFE_BITMAP { using lc_type=BlockAlloctorThreadSafe; static_assert(__builtin_offsetof(lc_type, bitmap)==24, "Check BLOCK_ALLOCTOR_THREAD_SAFE_BITMAP offset"); } }
namespace { namespace check_BLOCK_ALLOCTOR_THREAD_SAFE_NR_OF_ALLOCATIONS { using lc_type=BlockAlloctorThreadSafe; static_assert(__builtin_offsetof(lc_type, nr_of_allocations)==12, "Check BLOCK_ALLOCTOR_THREAD_SAFE_NR_OF_ALLOCATIONS offset"); } }
namespace { namespace check_BLOCK_ALLOCTOR_THREAD_SAFE_BITMAP_LOCK { using lc_type=BlockAlloctorThreadSafe; static_assert(__builtin_offsetof(lc_type, bitmapLock)==32, "Check BLOCK_ALLOCTOR_THREAD_SAFE_BITMAP_LOCK offset"); } }
namespace { namespace check_DEBUG_ALLOCATION_DATA_TAKEN { using lc_type=BlockAlloctorThreadSafe::DebugAllocationData; static_assert(__builtin_offsetof(lc_type, taken)==21, "Check DEBUG_ALLOCATION_DATA_TAKEN offset"); } }
namespace { namespace check_DEBUG_ALLOCATION_DATA_FILENAME { using lc_type=BlockAlloctorThreadSafe::DebugAllocationData; static_assert(__builtin_offsetof(lc_type, filename)==8, "Check DEBUG_ALLOCATION_DATA_FILENAME offset"); } }
namespace { namespace check_DEBUG_ALLOCATION_DATA_LINE { using lc_type=BlockAlloctorThreadSafe::DebugAllocationData; static_assert(__builtin_offsetof(lc_type, line)==0, "Check DEBUG_ALLOCATION_DATA_LINE offset"); } }
namespace { namespace check_DEBUG_ALLOCATION_DATA_ALLOCATION_SIZE { using lc_type=BlockAlloctorThreadSafe::DebugAllocationData; static_assert(__builtin_offsetof(lc_type, allocationSize)==16, "Check DEBUG_ALLOCATION_DATA_ALLOCATION_SIZE offset"); } }
namespace { namespace check_DEBUG_ALLOCATION_DATA_WATCHED { using lc_type=BlockAlloctorThreadSafe::DebugAllocationData; static_assert(__builtin_offsetof(lc_type, watched)==20, "Check DEBUG_ALLOCATION_DATA_WATCHED offset"); } }

static_assert(sizeof(bool) == 1 && std::is_trivially_destructible<bool>::value, "Rust allocation layout");
static_assert(sizeof(unsigned char) == 1 && std::is_trivially_destructible<unsigned char>::value, "Rust allocation layout");
static_assert(sizeof(BlockAlloctorThreadSafe::DebugAllocationData) == 24 && std::is_trivially_destructible<BlockAlloctorThreadSafe::DebugAllocationData>::value && std::is_trivially_default_constructible<BlockAlloctorThreadSafe::DebugAllocationData>::value, "Rust allocation layout");
static_assert(sizeof(BlockAlloctorThreadSafe::DebugAllocationData) == 24 && std::is_trivially_destructible<BlockAlloctorThreadSafe::DebugAllocationData>::value, "Rust allocation layout");
