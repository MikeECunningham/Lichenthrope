//! Asset/Asset/fzx_file from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: fzx_file.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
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
#[path = "bindings/fzx_file.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, view, zero_bytes};

const FZX_ASSET_SUB_ERROR: usize = 80;
const ALLOCATION_STACK: usize = 0;
const FZX_ASSET_OBJECTS: usize = 56;
const FZX_OBJECT_LABEL: usize = 0;
const FZX_OBJECT_ROTATION: usize = 56;
const FZX_OBJECT_LOCATION: usize = 32;
const FZX_OBJECT_SCALE: usize = 44;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;

// FZXAsset::FZXAsset
pub(crate) unsafe extern "C" fn initialize_fzx_asset_fzx_asset(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// FZXAsset::Load
pub(crate) unsafe extern "C" fn fzx_asset_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        *this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() = 0i32;
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if ffi::find_file_path(
            view::characters(path).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        ) == 1i32.wrapping_neg()
        {
            return 2i32;
        }
        let file: Ptr = ffi::my_fopen(abs_path, c_text(c"rb"));
        if file == NULL {
            return 3i32;
        }
        // obtain file size:
        ffi::fseek(file, 0i32 as i64, 2i32);
        let bytes_in_file: i32 = ffi::ftell(file) as i32;
        ffi::rewind(file);
        // allocate memory to contain the whole file
        let buffer_mem_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_stack_mem)));
        let buffer_mem = buffer_mem_storage.create(|dst| {
            ffi::init_stack_mem(
                dst,
                ffi::stack_allocator_alloc(
                    ffi::global_alloc().add(ALLOCATION_STACK),
                    bytes_in_file as u64,
                ),
            );
        });
        let buffer: Ptr = ffi::stack_mem_ptr(buffer_mem);
        if buffer == NULL {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Failed to allocate RAM for FZX file"),
            );
        }
        // copy the file into the buffer:
        let bytes_read: u64 = ffi::fread(buffer, 1i32 as u64, bytes_in_file as u64, file);
        if bytes_read != (bytes_in_file as u64) {
            *this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() = 1i32;
            return 4i32;
        }
        // close file
        ffi::fclose(file);
        // Check file header
        let header_storage = std::pin::pin!(Storage::<8>::new(None));
        let header = header_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<u8>() = 211i32 as u8;
                *dst.add(1).cast::<u8>() = 70i8 as u8;
                *dst.add(2).cast::<u8>() = 90i8 as u8;
                *dst.add(3).cast::<u8>() = 88i8 as u8;
                *dst.add(4).cast::<u8>() = 13i8 as u8;
                *dst.add(5).cast::<u8>() = 10i8 as u8;
                *dst.add(6).cast::<u8>() = 32i32 as u8;
                *dst.add(7).cast::<u8>() = 10i8 as u8;
            };
        });
        let header_len: u32 = 8u64 as u32;
        if bytes_read < (header_len as u64) {
            *this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() = 2i32;
            return 5i32;
        }
        {
            let mut i: u32 = 0i32 as u32;
            while i < header_len {
                {
                    if (*(array_element::<1>(header, i as isize)).cast::<u8>() as i32)
                        != (*(array_element::<1>(buffer, i as isize)).cast::<u8>() as i32)
                    {
                        *this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() = 3i32;
                        return 5i32;
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        // Check version
        let mut read_pos: i32 = header_len as i32;
        let version: i32 = *(array_element::<1>(buffer, read_pos as isize)).cast::<i32>();
        read_pos = (read_pos as u64).wrapping_add(4u64) as i32;
        if version != 1i32 {
            *this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() = 4i32;
            return 9i32;
        }
        // Check file footer
        let footer_storage = std::pin::pin!(Storage::<3>::new(None));
        let footer = footer_storage.create(|dst| {
            {
                zero_bytes(dst, 3);
                *dst.add(0).cast::<u8>() = 70i8 as u8;
                *dst.add(1).cast::<u8>() = 90i8 as u8;
                *dst.add(2).cast::<u8>() = 88i8 as u8;
            };
        });
        let footer_len: i32 = 3u64 as i32;
        {
            let mut i_2: i32 = 0i32;
            while i_2 < footer_len {
                {
                    if (*(array_element::<1>(footer, i_2 as isize)).cast::<u8>() as i32)
                        != (*(array_element::<1>(
                            buffer,
                            (bytes_read.wrapping_sub(footer_len as u64)).wrapping_add(i_2 as u64)
                                as isize,
                        ))
                        .cast::<u8>() as i32)
                    {
                        *this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() = 5i32;
                        return 5i32;
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        // Check file size
        let expected_file_size: i32 = *(array_element::<1>(
            buffer,
            (bytes_read.wrapping_sub(footer_len as u64)).wrapping_sub(4u64) as isize,
        ))
        .cast::<i32>();
        if expected_file_size
            != ((bytes_read.wrapping_sub(footer_len as u64)).wrapping_sub(4u64) as i32)
        {
            *this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() = 6i32;
            return 5i32;
        }
        // Everything's good! Read the actual data
        let num_objects: i32 = *(array_element::<1>(buffer, read_pos as isize)).cast::<i32>();
        ffi::vector_resize(this.add(FZX_ASSET_OBJECTS), num_objects as u64);
        read_pos = (read_pos as u64).wrapping_add(4u64) as i32;
        {
            let mut i_3: i32 = 0i32;
            while i_3 < num_objects {
                {
                    let object: Ptr =
                        view::elements::<72>(this.add(FZX_ASSET_OBJECTS)).get(i_3 as u64);
                    // Read label string
                    let str_len: i32 =
                        *(array_element::<1>(buffer, read_pos as isize)).cast::<i32>();
                    read_pos = (read_pos as u64).wrapping_add(4u64) as i32;
                    let buf_size: i32 = 256i32;
                    let str_buf_storage = std::pin::pin!(Storage::<256>::new(None));
                    let str_buf = str_buf_storage.zeroed();
                    if str_len > buf_size.wrapping_sub(1i32) {
                        *this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() = 7i32;
                        return 5i32;
                    }
                    {
                        let mut j: i32 = 0i32;
                        while j < str_len {
                            {
                                *(array_element::<1>(str_buf, j as isize)).cast::<i8>() =
                                    *(array_element::<1>(
                                        buffer,
                                        read_pos.wrapping_add(j) as isize,
                                    ))
                                    .cast::<i8>();
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                    *(array_element::<1>(str_buf, str_len as isize)).cast::<i8>() = 0i8;
                    ffi::basic_string_assign(object.add(FZX_OBJECT_LABEL), str_buf);
                    read_pos = read_pos.wrapping_add(str_len);
                    {
                        let mut j_2: i32 = 0i32;
                        while j_2 < 4i32 {
                            {
                                *(ffi::quaternion_at(object.add(FZX_OBJECT_ROTATION), j_2))
                                    .cast::<f32>() =
                                    *(array_element::<1>(buffer, read_pos as isize)).cast::<f32>();
                                read_pos = (read_pos as u64).wrapping_add(4u64) as i32;
                            }
                            j_2 = j_2.wrapping_add(1i32);
                        }
                    }
                    let location_storage = std::pin::pin!(Storage::<12>::new(None));
                    let _location = location_storage.create(|dst| {
                        (view::Components::<3>::splat(0.0)).store(dst);
                    });
                    {
                        let mut j_3: i32 = 0i32;
                        while j_3 < 3i32 {
                            {
                                *(object
                                    .add(FZX_OBJECT_LOCATION)
                                    .wrapping_offset((j_3 as isize).wrapping_mul(4)))
                                .cast::<f32>() =
                                    *(array_element::<1>(buffer, read_pos as isize)).cast::<f32>();
                                read_pos = (read_pos as u64).wrapping_add(4u64) as i32;
                            }
                            j_3 = j_3.wrapping_add(1i32);
                        }
                    }
                    {
                        let mut j_4: i32 = 0i32;
                        while j_4 < 3i32 {
                            {
                                *(object
                                    .add(FZX_OBJECT_SCALE)
                                    .wrapping_offset((j_4 as isize).wrapping_mul(4)))
                                .cast::<f32>() =
                                    *(array_element::<1>(buffer, read_pos as isize)).cast::<f32>();
                                read_pos = (read_pos as u64).wrapping_add(4u64) as i32;
                            }
                            j_4 = j_4.wrapping_add(1i32);
                        }
                    }
                }
                i_3 = i_3.wrapping_add(1i32);
            }
        }
        0i32
    }
}

// FZXAsset::GetLoadErrorString
pub(crate) unsafe extern "C" fn fzx_asset_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                1i32 => c_text(c"Failed to read FZX file into buffer"),
                2i32 => c_text(c"FZX file too small for header"),
                3i32 => c_text(c"FZX header is incorrect"),
                4i32 => c_text(c"FZX version incorrect"),
                5i32 => c_text(c"FZX footer incorrect"),
                6i32 => c_text(c"FZX file has unexpected file size"),
                7i32 => c_text(c"String is too long in FZX file"),
                _ => c_text(c"Undefined error"),
            }
        }
    }
}

// FZXAsset::Unload
pub(crate) unsafe extern "C" fn fzx_asset_unload(_this: Ptr) {
    {}
}

// FZXAsset::NewLoader
pub(crate) unsafe extern "C" fn fzx_asset_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::fzx_file() }
}

crate::asset::lifetime::asset!(
    "8FZXAsset", "5Asset", 88;
    crate::asset::assetbase::loaded, super::fzx_asset_new_loader;
    members {
        56 => crate::view::nodes::Entries<crate::view::records::geometry::Effect>,
    }
    initialize super::initialize_fzx_asset_fzx_asset;
);
