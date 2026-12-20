//! Memory/allocation from Overdone. Modified and translated to Rust.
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

#[rustfmt::skip]
#[path = "bindings/allocation.rs"]
mod ffi;
use crate::{NULL, Ptr, c_text};

const ALLOCATION_MEM_BLOCK_STACK_ALLOCATOR: usize = 832;
const ALLOCATION_STACK: usize = 0;
const STACK_MEM_V: usize = 0;

// og_malloc
#[unsafe(export_name = "_Z9og_mallocmh")]
pub(crate) unsafe extern "C" fn og_malloc(size: u64, _source_id: u8) -> Ptr {
    unsafe { ffi::malloc(size) }
}

// og_free
#[unsafe(export_name = "_Z7og_freePv")]
pub(crate) unsafe extern "C" fn og_free(ptr_2: Ptr) {
    unsafe {
        ffi::free(ptr_2);
    }
}

// Allocation::Init
pub(crate) unsafe extern "C" fn allocation_init(this: Ptr) {
    unsafe {
        let mem_size: i32 = 150i32.wrapping_mul(1024i32).wrapping_mul(1024i32);
        *this.add(ALLOCATION_MEM_BLOCK_STACK_ALLOCATOR).cast::<Ptr>() =
            ffi::malloc(mem_size as u64);
        if (*this.add(ALLOCATION_MEM_BLOCK_STACK_ALLOCATOR).cast::<Ptr>()).is_null() {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not allocate initial memory block for stack allocator"),
            );
        }
        ffi::stack_allocator_init(
            this.add(ALLOCATION_STACK),
            *this.add(ALLOCATION_MEM_BLOCK_STACK_ALLOCATOR).cast::<Ptr>(),
            mem_size as u64,
        );
    }
}

// Allocation::Dispose
pub(crate) unsafe extern "C" fn allocation_dispose(this: Ptr) {
    unsafe {
        ffi::stack_allocator_dispose(this.add(ALLOCATION_STACK));
        ffi::free(*this.add(ALLOCATION_MEM_BLOCK_STACK_ALLOCATOR).cast::<Ptr>());
        *this.add(ALLOCATION_MEM_BLOCK_STACK_ALLOCATOR).cast::<Ptr>() = NULL;
    }
}

// StackMem::StackMem
pub(crate) unsafe extern "C" fn initialize_stack_mem_stack_mem(this: Ptr, ptr_2: Ptr) {
    unsafe {
        *this.add(STACK_MEM_V).cast::<Ptr>() = ptr_2;
    }
}

// StackMem::~StackMem
pub(crate) unsafe extern "C" fn destroy_stack_mem_stack_mem(this: Ptr) {
    unsafe {
        ffi::stack_allocator_free(
            ffi::global_alloc().add(ALLOCATION_STACK),
            *this.add(STACK_MEM_V).cast::<Ptr>(),
        );
    }
}

// StackMem::ptr
pub(crate) unsafe extern "C" fn stack_mem_ptr(this: Ptr) -> Ptr {
    unsafe { *this.add(STACK_MEM_V).cast::<Ptr>() }
}

// The stack is plain storage. Init is called after the runtime chooses its size.
