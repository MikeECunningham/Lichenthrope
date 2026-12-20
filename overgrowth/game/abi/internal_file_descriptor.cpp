// ABI storage, native library calls and class dispatch for Internal/file_descriptor.
// Game logic lives in ../src/internal/file_descriptor.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: file_descriptor.cpp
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
#include "file_descriptor.h"

#include <Compat/fileio.h>
#include <Logging/logdata.h>

#include <cstring>





namespace { namespace check_DISK_FILE_DESCRIPTOR_FILE { using lc_type=DiskFileDescriptor; static_assert(__builtin_offsetof(lc_type, file_)==8, "Check DISK_FILE_DESCRIPTOR_FILE offset"); } }
namespace { namespace check_MEM_READ_FILE_DESCRIPTOR_PTR { using lc_type=MemReadFileDescriptor; static_assert(__builtin_offsetof(lc_type, ptr_)==8, "Check MEM_READ_FILE_DESCRIPTOR_PTR offset"); } }
namespace { namespace check_MEM_READ_FILE_DESCRIPTOR_INDEX { using lc_type=MemReadFileDescriptor; static_assert(__builtin_offsetof(lc_type, index_)==16, "Check MEM_READ_FILE_DESCRIPTOR_INDEX offset"); } }
namespace { namespace check_MEM_WRITE_FILE_DESCRIPTOR_VEC { using lc_type=MemWriteFileDescriptor; static_assert(__builtin_offsetof(lc_type, vec_)==8, "Check MEM_WRITE_FILE_DESCRIPTOR_VEC offset"); } }

static_assert(sizeof(DiskFileDescriptor)==16 && sizeof(MemWriteFileDescriptor)==16 &&
              sizeof(MemReadFileDescriptor)==24, "file descriptor storage");
