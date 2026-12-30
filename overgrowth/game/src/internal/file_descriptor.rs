//! Internal/file_descriptor from Overdone. Modified and translated to Rust.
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

#[rustfmt::skip]
#[path = "bindings/file_descriptor.rs"]
mod ffi;
use crate::{NULL, Ptr, c_text, view};

const DISK_FILE_DESCRIPTOR_FILE: usize = 8;
const MEM_READ_FILE_DESCRIPTOR_PTR: usize = 8;
const MEM_READ_FILE_DESCRIPTOR_INDEX: usize = 16;
const MEM_WRITE_FILE_DESCRIPTOR_VEC: usize = 8;
const ERROR: u32 = 16u32;

// DiskFileDescriptor::ReadBytes
pub(crate) unsafe extern "C" fn disk_file_descriptor_read_bytes(
    this: Ptr,
    dst_value: Ptr,
    num_bytes: i32,
) -> bool {
    unsafe {
        let elements_read: i32 = ffi::fread(
            dst_value,
            num_bytes as u64,
            1i32 as u64,
            *this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>(),
        ) as i32;
        if ffi::ferror(*this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>()) != 0i32 {
            ffi::perror(c_text(c"File error:"));
        }
        if ffi::feof(*this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>()) != 0i32 {
            {
                crate::logging::Line::new(ERROR, b"__", b"file_descriptor.cpp", 36)
                    .bytes(b"End of file")
                    .newline();
            }
        }
        elements_read == 1i32
    }
}

// DiskFileDescriptor::WriteBytes
pub(crate) unsafe extern "C" fn disk_file_descriptor_write_bytes(
    this: Ptr,
    src_value: Ptr,
    num_bytes: i32,
) -> bool {
    unsafe {
        ffi::fwrite(
            src_value,
            num_bytes as u64,
            1i32 as u64,
            *this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>(),
        ) == (1i32 as u64)
    }
}

// DiskFileDescriptor::Open
pub(crate) unsafe extern "C" fn disk_file_descriptor_open(
    this: Ptr,
    abs_path: Ptr,
    mode: Ptr,
) -> bool {
    unsafe {
        *this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>() = ffi::my_fopen(
            view::characters(abs_path).first,
            view::characters(mode).first,
        );
        *this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>() != NULL
    }
}

// DiskFileDescriptor::Close
pub(crate) unsafe extern "C" fn disk_file_descriptor_close(this: Ptr) -> bool {
    unsafe {
        let ret: i32 = ffi::fclose(*this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>());
        *this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>() = NULL;
        ret == 0i32
    }
}

// DiskFileDescriptor::GetSize
pub(crate) unsafe extern "C" fn disk_file_descriptor_get_size(this: Ptr) -> i32 {
    unsafe {
        let index: i32 = ffi::ftell(*this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>()) as i32;
        ffi::fseek(
            *this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>(),
            0i32 as i64,
            2i32,
        );
        let file_size: i32 = ffi::ftell(*this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>()) as i32;
        ffi::fseek(
            *this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>(),
            index as i64,
            0i32,
        );
        file_size
    }
}

// DiskFileDescriptor::~DiskFileDescriptor
pub(crate) unsafe extern "C" fn destroy_disk_file_descriptor_disk_file_descriptor(this: Ptr) {
    unsafe {
        if !(*this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>()).is_null() {
            ffi::fclose(*this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>());
        }
    }
}

// DiskFileDescriptor::ReadBytesPartial
pub(crate) unsafe extern "C" fn disk_file_descriptor_read_bytes_partial(
    this: Ptr,
    dst_value: Ptr,
    num_bytes: i32,
) -> i32 {
    unsafe {
        ffi::fread(
            dst_value,
            1i32 as u64,
            num_bytes as u64,
            *this.add(DISK_FILE_DESCRIPTOR_FILE).cast::<Ptr>(),
        ) as i32
    }
}

// MemReadFileDescriptor::ReadBytes
pub(crate) unsafe extern "C" fn mem_read_file_descriptor_read_bytes(
    this: Ptr,
    dst_value: Ptr,
    num_bytes: i32,
) -> bool {
    unsafe {
        if (*this.add(MEM_READ_FILE_DESCRIPTOR_PTR).cast::<Ptr>()).is_null() {
            return false;
        }
        if num_bytes == 0i32 {
            return true;
        }
        ffi::memcpy(
            dst_value,
            (*this.add(MEM_READ_FILE_DESCRIPTOR_PTR).cast::<Ptr>())
                .wrapping_offset(*this.add(MEM_READ_FILE_DESCRIPTOR_INDEX).cast::<i32>() as isize),
            num_bytes as u64,
        );
        {
            let place = this.add(MEM_READ_FILE_DESCRIPTOR_INDEX);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(num_bytes);
        };
        true
    }
}

// MemWriteFileDescriptor::WriteBytes
pub(crate) unsafe extern "C" fn mem_write_file_descriptor_write_bytes(
    this: Ptr,
    src_value: Ptr,
    num_bytes: i32,
) -> bool {
    unsafe {
        if num_bytes == 0i32 {
            return true;
        }
        ffi::vector_resize(
            *this.add(MEM_WRITE_FILE_DESCRIPTOR_VEC).cast::<Ptr>(),
            (view::elements::<1>(*this.add(MEM_WRITE_FILE_DESCRIPTOR_VEC).cast::<Ptr>()).len())
                .wrapping_add(num_bytes as u64),
        );
        let dst_value: Ptr =
            view::elements::<1>(*this.add(MEM_WRITE_FILE_DESCRIPTOR_VEC).cast::<Ptr>()).get(
                (view::elements::<1>(*this.add(MEM_WRITE_FILE_DESCRIPTOR_VEC).cast::<Ptr>()).len())
                    .wrapping_sub(num_bytes as u64),
            );
        ffi::memcpy(dst_value, src_value, num_bytes as u64);
        true
    }
}

// Read and write precede both destructor entries in the SDK table.
mod descriptor {
    crate::class::root_class!("14FileDescriptor"; lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,end,delete);
    unsafe extern "C" fn end(_: crate::Ptr) {}
    unsafe extern "C" fn delete(p: crate::Ptr) {
        unsafe { crate::view::allocations::delete_scalar::<8>(p) }
    }
}
mod disk {
    use super::*;
    crate::class::derived_class!("18DiskFileDescriptor", crate::internal::file_descriptor::descriptor::INFO;
        disk_file_descriptor_read_bytes,disk_file_descriptor_write_bytes,destroy_disk_file_descriptor_disk_file_descriptor,delete);
    pub(crate) unsafe extern "C" fn init(p: Ptr) {
        unsafe {
            p.cast::<*const ()>().write(VIRTUALS);
            p.add(DISK_FILE_DESCRIPTOR_FILE)
                .cast::<Ptr>()
                .write(crate::NULL);
        }
    }
    unsafe extern "C" fn delete(p: Ptr) {
        unsafe {
            destroy_disk_file_descriptor_disk_file_descriptor(p);
            crate::view::allocations::delete_scalar::<16>(p);
        }
    }
}
pub(crate) use disk::init as init_disk;

// Memory descriptors borrow the caller's byte storage. A read-only
// descriptor cannot write and an output descriptor cannot read.
unsafe extern "C" fn unsupported(_: Ptr, _: Ptr, _: i32) -> bool {
    false
}
unsafe extern "C" fn end(_: Ptr) {}
mod reader {
    use super::*;
    crate::class::derived_class!("21MemReadFileDescriptor", crate::internal::file_descriptor::descriptor::INFO;
        mem_read_file_descriptor_read_bytes,unsupported,end,crate::view::allocations::delete_scalar::<24>);
}
mod writer {
    use super::*;
    crate::class::derived_class!("22MemWriteFileDescriptor", crate::internal::file_descriptor::descriptor::INFO;
        unsupported,mem_write_file_descriptor_write_bytes,end,crate::view::allocations::delete_scalar::<16>);
}
