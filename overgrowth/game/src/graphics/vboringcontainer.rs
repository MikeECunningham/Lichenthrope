//! Graphics/vboringcontainer from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: vboringcontainer.cpp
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

use crate::graphics::{drivers::gl, resources};
#[rustfmt::skip]
#[path = "bindings/vboringcontainer.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, c_text, view, zero_bytes};

const VBO_RING_CONTAINER_GL_VBO: usize = 0;
const VBO_RING_CONTAINER_ALLOCATED_SIZE: usize = 16;
const VBO_RING_CONTAINER_USED_SIZE: usize = 20;
const VBO_RING_CONTAINER_STORAGE_SIZE: usize = 24;
const VBO_RING_CONTAINER_HINT: usize = 36;
const VBO_RING_CONTAINER_STORAGE_MULTIPLIER: usize = 40;
const VBO_RING_CONTAINER_NEXT_OFFSET: usize = 12;
const VBO_RING_CONTAINER_TARGET: usize = 32;
const SDL_ASSERT_DATA_ALWAYS_IGNORE: usize = 0;
const SDL_ASSERT_DATA_TRIGGER_COUNT: usize = 4;
const SDL_ASSERT_DATA_CONDITION: usize = 8;
const SDL_ASSERT_DATA_FILENAME: usize = 16;
const SDL_ASSERT_DATA_LINENUM: usize = 24;
const SDL_ASSERT_DATA_FUNCTION: usize = 32;
const SDL_ASSERT_DATA_NEXT: usize = 40;
const VBO_RING_CONTAINER_ELEMENT: usize = 5;
const VBO_RING_CONTAINER_FORCE_RELOAD: usize = 6;
const VBO_RING_CONTAINER_FRAME_RING: usize = 44;
const VBO_RING_CONTAINER_FILL_FRAME: usize = 48;
const VBO_RING_CONTAINER_WARNED_STALE: usize = 56;
const VBO_RING_CONTAINER_STORAGE_SIZE_HINT: usize = 28;
const VBO_RING_CONTAINER_CURRENT_OFFSET: usize = 8;
const ALLOCATION_PTR: usize = 8;
const ALLOCATION_BUFFER: usize = 0;
const ALLOCATION_OFFSET: usize = 4;
const FRAME_MARK_FENCE: usize = 16;
const FRAME_MARK_FRAME: usize = 0;
const FRAME_MARK_START: usize = 8;
const UNIFORM_RING_BUFFER_SIZE: usize = 0;
const UNIFORM_RING_BUFFER_GL_ID: usize = 4;
const UNIFORM_RING_BUFFER_OFFSET: usize = 8;
const UNIFORM_RING_BUFFER_NEXT_OFFSET: usize = 12;
const UNIFORM_RING_BUFFER_FILL_FRAME: usize = 16;
const K_VBO_STATIC: u32 = 4u32;
const K_VBO_DYNAMIC: u32 = 8u32;
const K_VBO_STREAM: u32 = 16u32;
const K_VBO_ELEMENT: u32 = 1u32;
const K_VBO_FLOAT: u32 = 2u32;
const SDL_ASSERTION_RETRY: u32 = 0u32;
const SDL_ASSERTION_BREAK: u32 = 1u32;
const K_VBO_FORCE_RE_BUFFER_DATA: u32 = 32u32;
const K_VBO_FRAME: u32 = 64u32;
const FATAL: u32 = 32u32;
const WARNING: u32 = 8u32;
const ERROR: u32 = 16u32;
const INFO: u32 = 4u32;

// VBORingContainer::VBORingContainer
pub(crate) unsafe fn initialize_vbo_ring_container_vbo_ring_container(
    this: Ptr,
    storage_size: u32,
    flags: i8,
    ignore_multiplier: bool,
) {
    unsafe {
        *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>() = 0i32 as u32;
        *this.add(VBO_RING_CONTAINER_USED_SIZE).cast::<u32>() = 0i32 as u32;
        *this.add(VBO_RING_CONTAINER_STORAGE_SIZE).cast::<u32>() = 0i32 as u32;
        *this.add(VBO_RING_CONTAINER_HINT).cast::<u32>() = 0i32 as u32;
        *this
            .add(VBO_RING_CONTAINER_STORAGE_MULTIPLIER)
            .cast::<i32>() = 32u32.wrapping_add(
            ({
                let place = ffi::global_buffer_size_multipler_offset();
                let previous = *place.cast::<i32>();
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                previous
            })
            .wrapping_rem(32i32) as u32,
        ) as i32;
        ffi::vbo_ring_container_set_hint(
            this,
            storage_size,
            ((flags as i32)
                & (((K_VBO_STATIC as i32) | (K_VBO_DYNAMIC as i32)) | (K_VBO_STREAM as i32)))
                as i8,
            ignore_multiplier,
        );
        *this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>() =
            *this.add(VBO_RING_CONTAINER_STORAGE_SIZE).cast::<u32>();
        if ((flags as i32) & (K_VBO_ELEMENT as i32)) != 0i32 {
            *this.add(VBO_RING_CONTAINER_TARGET).cast::<u32>() = 34963i32 as u32;
        } else {
            if ((flags as i32) & (K_VBO_FLOAT as i32)) != 0i32 {
                *this.add(VBO_RING_CONTAINER_TARGET).cast::<u32>() = 34962i32 as u32;
            } else {
                *this.add(VBO_RING_CONTAINER_TARGET).cast::<u32>() = 4294967295u32;
                loop {
                    {
                        'cycle_2: while !false {
                            'body_2: {
                                static ONCE_SDL_ASSERT_DATA: OnceValue<48> = OnceValue::new(None);
                                let sdl_assert_data = ONCE_SDL_ASSERT_DATA.get(|dst| {
                                    {
                                        zero_bytes(dst, 48);
                                        *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() =
                                            0i32;
                                        *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() =
                                            0i32 as u32;
                                        *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                            c_text(c"false");
                                        *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                        *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                        *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                        *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                                    };
                                });
                                let sdl_assert_state: u32 = ffi::sdl_report_assertion(
                                    sdl_assert_data,
                                    c_text(c"VBORingContainer"),
                                    c_text(c"Source/Graphics/vboringcontainer.cpp"),
                                    61i32,
                                );
                                if (sdl_assert_state as i32) == (SDL_ASSERTION_RETRY as i32) {
                                    break 'body_2;
                                } else {
                                    if (sdl_assert_state as i32) == (SDL_ASSERTION_BREAK as i32) {
                                        ffi::builtin_debugtrap();
                                    }
                                }
                                break 'cycle_2;
                            }
                        }
                    }
                    if !false {
                        break;
                    }
                }
            }
        }
        *this.add(VBO_RING_CONTAINER_ELEMENT).cast::<bool>() =
            ((flags as i32) & (K_VBO_ELEMENT as i32)) != 0i32;
        *this.add(VBO_RING_CONTAINER_FORCE_RELOAD).cast::<bool>() =
            ((flags as i32) & (K_VBO_FORCE_RE_BUFFER_DATA as i32)) != 0i32;
        *this.add(VBO_RING_CONTAINER_FRAME_RING).cast::<bool>() =
            ((flags as i32) & (K_VBO_FRAME as i32)) != 0i32;
        *this.add(VBO_RING_CONTAINER_FILL_FRAME).cast::<u64>() = !0u64;
        *this.add(VBO_RING_CONTAINER_WARNED_STALE).cast::<bool>() = false;
    }
}

// VBORingContainer::SetHint
pub(crate) unsafe extern "C" fn vbo_ring_container_set_hint(
    this: Ptr,
    mut storage: u32,
    flags: i8,
    ignore_multiplier: bool,
) {
    unsafe {
        if !(((flags as i32)
            & !(((K_VBO_STATIC as i32) | (K_VBO_DYNAMIC as i32)) | (K_VBO_STREAM as i32)))
            == 0i32)
        {
            {
                crate::logging::Line::new(FATAL, b"__", b"vboringcontainer.cpp", 72)
                    .bytes(b"Failed assert \x22((flags & ~(kVBOStatic | kVBODynamic | kVBOStream)) == 0)\x22")
                    .newline();
            }
        }
        let old_hint: u32 = *this.add(VBO_RING_CONTAINER_HINT).cast::<u32>();
        if ((flags as i32) & (K_VBO_STATIC as i32)) != 0i32 {
            *this.add(VBO_RING_CONTAINER_HINT).cast::<u32>() = 35044i32 as u32;
        } else {
            if ((flags as i32) & (K_VBO_DYNAMIC as i32)) != 0i32 {
                *this.add(VBO_RING_CONTAINER_HINT).cast::<u32>() = 35048i32 as u32;
            } else {
                if ((flags as i32) & (K_VBO_STREAM as i32)) != 0i32 {
                    *this.add(VBO_RING_CONTAINER_HINT).cast::<u32>() = 35040i32 as u32;
                } else {
                    *this.add(VBO_RING_CONTAINER_HINT).cast::<u32>() = 4294967295u32;
                    loop {
                        {
                            'cycle_2: while !false {
                                'body_2: {
                                    static ONCE_SDL_ASSERT_DATA: OnceValue<48> =
                                        OnceValue::new(None);
                                    let sdl_assert_data = ONCE_SDL_ASSERT_DATA.get(|dst| {
                                        {
                                            zero_bytes(dst, 48);
                                            *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() =
                                                0i32;
                                            *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() =
                                                0i32 as u32;
                                            *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                                c_text(c"false");
                                            *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                            *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                            *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                            *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                                        };
                                    });
                                    let sdl_assert_state: u32 = ffi::sdl_report_assertion(
                                        sdl_assert_data,
                                        c_text(c"SetHint"),
                                        c_text(c"Source/Graphics/vboringcontainer.cpp"),
                                        83i32,
                                    );
                                    if (sdl_assert_state as i32) == (SDL_ASSERTION_RETRY as i32) {
                                        break 'body_2;
                                    } else {
                                        if (sdl_assert_state as i32) == (SDL_ASSERTION_BREAK as i32)
                                        {
                                            ffi::builtin_debugtrap();
                                        }
                                    }
                                    break 'cycle_2;
                                }
                            }
                        }
                        if !false {
                            break;
                        }
                    }
                }
            }
        }
        if old_hint != *this.add(VBO_RING_CONTAINER_HINT).cast::<u32>() {
            *this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>() =
                *this.add(VBO_RING_CONTAINER_STORAGE_SIZE).cast::<u32>();
        }
        if storage.wrapping_rem(64u32) != 0u32 {
            storage = storage
                .wrapping_add(64u32)
                .wrapping_sub(storage.wrapping_rem(64u32));
        }
        if *this.add(VBO_RING_CONTAINER_HINT).cast::<u32>() == (35044i32 as u32) {
            *this.add(VBO_RING_CONTAINER_STORAGE_SIZE_HINT).cast::<u32>() = storage;
        } else {
            *this.add(VBO_RING_CONTAINER_STORAGE_SIZE_HINT).cast::<u32>() = storage.wrapping_mul(
                (if ignore_multiplier {
                    1i32
                } else {
                    *this
                        .add(VBO_RING_CONTAINER_STORAGE_MULTIPLIER)
                        .cast::<i32>()
                }) as u32,
            );
        }
    }
}

// VBORingContainer::Fill
pub(crate) unsafe extern "C" fn vbo_ring_container_fill(this: Ptr, size: u32, data: Ptr) {
    unsafe {
        if *this.add(VBO_RING_CONTAINER_FRAME_RING).cast::<bool>() && (size == (0i32 as u32)) {
            // A frame-ring allocation is only valid for the frame in which it was
            // filled.  Leaving the previous allocation valid for an empty batch
            // makes callers bind last frame's buffer (which may already have been
            // retired) even though they have nothing to draw.
            *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>() = 1i32.wrapping_neg();
            *this.add(VBO_RING_CONTAINER_CURRENT_OFFSET).cast::<u32>() = 0i32 as u32;
            *this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>() = 0i32 as u32;
            *this.add(VBO_RING_CONTAINER_USED_SIZE).cast::<u32>() = 0i32 as u32;
            *this.add(VBO_RING_CONTAINER_FILL_FRAME).cast::<u64>() = ffi::frame_ring_frame();
            *this.add(VBO_RING_CONTAINER_WARNED_STALE).cast::<bool>() = false;
            return;
        }
        if *this.add(VBO_RING_CONTAINER_FRAME_RING).cast::<bool>() {
            if data.is_null() {
                {
                    crate::logging::Line::new(FATAL, b"__", b"vboringcontainer.cpp", 115)
                        .bytes(b"Failed assert \x22data\x22")
                        .newline();
                }
            }
            *this.add(VBO_RING_CONTAINER_USED_SIZE).cast::<u32>() = size;
            *this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>() = size;
            if (*this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>()).wrapping_rem(64u32)
                != 0u32
            {
                *this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>() =
                    ((*this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>())
                        .wrapping_add(64u32))
                    .wrapping_sub(
                        (*this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>())
                            .wrapping_rem(64u32),
                    );
            }
            let a_storage = std::pin::pin!(Storage::<16>::new(None));
            let a = a_storage.put(ffi::frame_ring_allocate(
                *this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>() as u64,
                64u32 as u64,
            ));
            {
                let _p123 = crate::graphics::frame_timers::zone(c"memcpy");
                ffi::memcpy(*a.add(ALLOCATION_PTR).cast::<Ptr>(), data, size as u64);
            }
            *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>() =
                *a.add(ALLOCATION_BUFFER).cast::<u32>() as i32;
            *this.add(VBO_RING_CONTAINER_CURRENT_OFFSET).cast::<u32>() =
                *a.add(ALLOCATION_OFFSET).cast::<u32>();
            *this.add(VBO_RING_CONTAINER_FILL_FRAME).cast::<u64>() = ffi::frame_ring_frame();
            *this.add(VBO_RING_CONTAINER_WARNED_STALE).cast::<bool>() = false;
            return;
        }
        if size > (0i32 as u32) {
            let graphics: Ptr = ffi::graphics_instance();
            let old_gl_vbo: i32 = *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>();
            if *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>() == 1i32.wrapping_neg() {
                let mut val: u32 = 0u32;
                resources::gen_buffers(1i32, (&raw mut val).cast::<u8>());
                *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>() = val as i32;
            }
            *this.add(VBO_RING_CONTAINER_USED_SIZE).cast::<u32>() = size;
            // pad utilized size to ensure maxixum use of bus.
            *this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>() = size;
            if (*this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>()).wrapping_rem(64u32)
                != 0u32
            {
                *this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>() =
                    ((*this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>())
                        .wrapping_add(64u32))
                    .wrapping_sub(
                        (*this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>())
                            .wrapping_rem(64u32),
                    );
            }
            if data.is_null() {
                {
                    crate::logging::Line::new(FATAL, b"__", b"vboringcontainer.cpp", 148)
                        .bytes(b"Failed assert \x22data\x22")
                        .newline();
                }
            }
            while *this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>()
                > *this.add(VBO_RING_CONTAINER_STORAGE_SIZE).cast::<u32>()
            {
                if *this.add(VBO_RING_CONTAINER_STORAGE_SIZE).cast::<u32>()
                    == *this.add(VBO_RING_CONTAINER_STORAGE_SIZE_HINT).cast::<u32>()
                {
                    {
                        crate::logging::Line::new(WARNING, b"__", b"vboringcontainer.cpp", 152)
                            .bytes(b"Requested size is larger than internal preallocated size, resizing to a larger buffer.")
                            .newline();
                    }
                    *this.add(VBO_RING_CONTAINER_STORAGE_SIZE_HINT).cast::<u32>() =
                        (*this.add(VBO_RING_CONTAINER_STORAGE_SIZE_HINT).cast::<u32>())
                            .wrapping_mul(4i32 as u32);
                }
                *this.add(VBO_RING_CONTAINER_STORAGE_SIZE).cast::<u32>() =
                    *this.add(VBO_RING_CONTAINER_STORAGE_SIZE_HINT).cast::<u32>();
                *this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>() =
                    *this.add(VBO_RING_CONTAINER_STORAGE_SIZE).cast::<u32>();
            }
            ffi::graphics_bind_vbo(
                graphics,
                *this.add(VBO_RING_CONTAINER_TARGET).cast::<u32>() as i32,
                *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>(),
            );
            // if our next size is too big to fit in the remainder of the buffer, create a new one.
            if (*this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>())
                .wrapping_add(*this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>())
                > *this.add(VBO_RING_CONTAINER_STORAGE_SIZE).cast::<u32>()
            {
                if old_gl_vbo != 1i32.wrapping_neg() {}
                *this.add(VBO_RING_CONTAINER_STORAGE_SIZE).cast::<u32>() =
                    *this.add(VBO_RING_CONTAINER_STORAGE_SIZE_HINT).cast::<u32>();
                if ffi::use_vulkan() {
                    ffi::vkgl_named_buffer_data(
                        *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>() as u32,
                        *this.add(VBO_RING_CONTAINER_STORAGE_SIZE).cast::<u32>() as i64,
                        NULL,
                        *this.add(VBO_RING_CONTAINER_HINT).cast::<u32>(),
                    );
                } else {
                    gl(|gl| {
                        gl.BufferData(
                            *this.add(VBO_RING_CONTAINER_TARGET).cast::<u32>(),
                            (*this.add(VBO_RING_CONTAINER_STORAGE_SIZE).cast::<u32>() as i64)
                                as isize,
                            std::ptr::null(),
                            *this.add(VBO_RING_CONTAINER_HINT).cast::<u32>(),
                        )
                    });
                }
                *this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>() = 0i32 as u32;
            }
            let k_use_map_buffer_range: bool = false;
            if k_use_map_buffer_range {
                if ffi::use_vulkan() {
                    let mapped: Ptr = ffi::vkgl_map_named_buffer_range(
                        *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>() as u32,
                        *this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>() as i64,
                        *this.add(VBO_RING_CONTAINER_USED_SIZE).cast::<u32>() as i64,
                        ((2i32 | 4i32) | 32i32) as u32,
                    );
                    ffi::memcpy(
                        mapped,
                        data,
                        *this.add(VBO_RING_CONTAINER_USED_SIZE).cast::<u32>() as u64,
                    );
                    ffi::vkgl_unmap_named_buffer(
                        *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>() as u32,
                    );
                } else {
                    let mapped_2: Ptr = gl(|gl| {
                        gl.MapBufferRange(
                            *this.add(VBO_RING_CONTAINER_TARGET).cast::<u32>(),
                            (*this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>() as i64)
                                as isize,
                            (*this.add(VBO_RING_CONTAINER_USED_SIZE).cast::<u32>() as i64) as isize,
                            ((2i32 | 4i32) | 32i32) as u32,
                        )
                    })
                    .cast::<u8>();
                    ffi::memcpy(
                        mapped_2,
                        data,
                        *this.add(VBO_RING_CONTAINER_USED_SIZE).cast::<u32>() as u64,
                    );
                    gl(|gl| gl.UnmapBuffer(*this.add(VBO_RING_CONTAINER_TARGET).cast::<u32>()));
                }
            } else {
                let _p191 = crate::graphics::frame_timers::zone(c"glBufferSubData");
                if ffi::use_vulkan() {
                    ffi::vkgl_named_buffer_sub_data(
                        *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>() as u32,
                        *this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>() as i64,
                        *this.add(VBO_RING_CONTAINER_USED_SIZE).cast::<u32>() as i64,
                        data,
                    );
                } else {
                    gl(|gl| {
                        gl.BufferSubData(
                            *this.add(VBO_RING_CONTAINER_TARGET).cast::<u32>(),
                            (*this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>() as i64)
                                as isize,
                            (*this.add(VBO_RING_CONTAINER_USED_SIZE).cast::<u32>() as i64) as isize,
                            data.cast(),
                        )
                    });
                }
            }
            *this.add(VBO_RING_CONTAINER_CURRENT_OFFSET).cast::<u32>() =
                *this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>();
            *this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>() =
                (*this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>())
                    .wrapping_add(*this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>());
            ffi::graphics_bind_vbo(
                graphics,
                *this.add(VBO_RING_CONTAINER_TARGET).cast::<u32>() as i32,
                0i32,
            );
        }
    }
}

// VBORingContainer::Dispose
pub(crate) unsafe extern "C" fn vbo_ring_container_dispose(this: Ptr) {
    unsafe {
        if !ffi::vbo_ring_container_valid(this) {
            return;
        }
        let shared = this
            .add(VBO_RING_CONTAINER_FRAME_RING)
            .cast::<bool>()
            .read();
        if !shared && resources::live() {
            let target = if this.add(VBO_RING_CONTAINER_ELEMENT).cast::<bool>().read() {
                super::drivers::api::ELEMENT_ARRAY_BUFFER
            } else {
                super::drivers::api::ARRAY_BUFFER
            };
            let name = this.add(VBO_RING_CONTAINER_GL_VBO);
            ffi::graphics_unbind_vbo(
                ffi::graphics_instance(),
                target as i32,
                name.cast::<i32>().read(),
            );
            resources::delete_buffers(1, name);
        }
        *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>() = 1i32.wrapping_neg();
        if !shared {
            *this.add(VBO_RING_CONTAINER_NEXT_OFFSET).cast::<u32>() =
                *this.add(VBO_RING_CONTAINER_STORAGE_SIZE).cast::<u32>();
        }
        *this.add(VBO_RING_CONTAINER_CURRENT_OFFSET).cast::<u32>() = 0i32 as u32;
        *this.add(VBO_RING_CONTAINER_ALLOCATED_SIZE).cast::<u32>() = 0i32 as u32;
        *this.add(VBO_RING_CONTAINER_USED_SIZE).cast::<u32>() = 0i32 as u32;
    }
}

// VBORingContainer::id
pub(crate) unsafe extern "C" fn vbo_ring_container_id(this: Ptr) -> u32 {
    unsafe {
        if (*this.add(VBO_RING_CONTAINER_FRAME_RING).cast::<bool>()
            && (*this.add(VBO_RING_CONTAINER_FILL_FRAME).cast::<u64>() != ffi::frame_ring_frame()))
            && !(*this.add(VBO_RING_CONTAINER_WARNED_STALE).cast::<bool>())
        {
            {
                crate::logging::Line::new(ERROR, b"__", b"vboringcontainer.cpp", 257)
                    .bytes(b"A frame-ring vertex buffer drawn in a later frame than its fill (it needs kVBOFrame removed)")
                    .newline();
            }
            *this.add(VBO_RING_CONTAINER_WARNED_STALE).cast::<bool>() = true;
        }
        *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>() as u32
    }
}

// VBORingContainer::valid
pub(crate) unsafe extern "C" fn vbo_ring_container_valid(this: Ptr) -> bool {
    unsafe { *this.add(VBO_RING_CONTAINER_GL_VBO).cast::<i32>() != 1i32.wrapping_neg() }
}

// VBORingContainer::size
pub(crate) unsafe extern "C" fn vbo_ring_container_size(this: Ptr) -> u32 {
    unsafe {
        if ffi::vbo_ring_container_valid(this) {
            *this.add(VBO_RING_CONTAINER_USED_SIZE).cast::<u32>()
        } else {
            0i32 as u32
        }
    }
}

// VBORingContainer::offset
pub(crate) unsafe extern "C" fn vbo_ring_container_offset(this: Ptr) -> u64 {
    unsafe {
        if ffi::vbo_ring_container_valid(this) {
            *this.add(VBO_RING_CONTAINER_CURRENT_OFFSET).cast::<u32>() as u64
        } else {
            0i32 as u64
        }
    }
}

// VBORingContainer::~VBORingContainer
#[unsafe(export_name = "_ZN16VBORingContainerD1Ev")]
pub(crate) unsafe extern "C" fn destroy_vbo_ring_container_vbo_ring_container(this: Ptr) {
    unsafe {
        ffi::vbo_ring_container_dispose(this);
    }
}

// (anonymous namespace)::CreateRing
pub(crate) unsafe extern "C" fn anonymous_namespace_create_ring(size: u64) {
    unsafe {
        if *ffi::global_ring_buffer().cast::<u32>() != (0i32 as u32) {
            ffi::vector_push_back(ffi::global_ring_retired(), ffi::global_ring_buffer());
            {
                let range2: Ptr = ffi::global_ring_marks();
                let begin2_storage = std::pin::pin!(Storage::<32>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::deque_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<32>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::deque_end(dst, range2);
                });
                while ffi::std_different(begin2, end2) {
                    {
                        let m: Ptr = ffi::deque_iterator_star(begin2);
                        {
                            resources::delete_sync(*m.add(FRAME_MARK_FENCE).cast::<Ptr>());
                        }
                    }
                    ffi::deque_iterator_next(begin2);
                }
            }
            ffi::deque_clear(ffi::global_ring_marks());
            {
                crate::logging::Line::new(INFO, b"__", b"vboringcontainer.cpp", 310)
                    .bytes(b"Frame ring grown to ")
                    .number(
                        ((size.wrapping_div(1024i32 as u64)).wrapping_mul(1024i32 as u64)) as u64,
                    )
                    .bytes(b" MiB")
                    .newline();
            }
        }
        let flags: u32 = ((2i32 | 64i32) | 128i32) as u32;
        resources::create_buffers(1i32, ffi::global_ring_buffer());
        resources::named_buffer_storage(
            *ffi::global_ring_buffer().cast::<u32>(),
            size as i64,
            NULL,
            flags,
        );
        *ffi::global_ring_ptr().cast::<Ptr>() = resources::map_named_buffer_range(
            *ffi::global_ring_buffer().cast::<u32>(),
            0i32 as i64,
            size as i64,
            flags,
        );
        if *ffi::global_ring_ptr().cast::<Ptr>() == NULL {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not map the frame ring buffer"),
            );
        }
        *ffi::global_ring_size().cast::<u64>() = size;
        *ffi::global_ring_head().cast::<u64>() = 0i32 as u64;
        *ffi::global_ring_frame_start().cast::<u64>() = 0i32 as u64;
    }
}

// (anonymous namespace)::ReleaseOldest

// The oldest earlier frame's region becomes free (waiting for the GPU to finish
// that frame if it hasn't). False: no earlier frame holds any
pub(crate) unsafe extern "C" fn anonymous_namespace_release_oldest() -> bool {
    unsafe {
        if ffi::deque_empty(ffi::global_ring_marks()) {
            return false;
        }
        let m: Ptr = ffi::deque_front(ffi::global_ring_marks());
        if resources::client_wait_sync(
            *m.add(FRAME_MARK_FENCE).cast::<Ptr>(),
            0i32 as u32,
            0i32 as u64,
        ) == (37147i32 as u32)
        {
            while resources::client_wait_sync(
                *m.add(FRAME_MARK_FENCE).cast::<Ptr>(),
                1i32 as u32,
                100000000u64,
            ) == (37147i32 as u32)
            {}
        }
        resources::delete_sync(*m.add(FRAME_MARK_FENCE).cast::<Ptr>());
        ffi::deque_pop_front(ffi::global_ring_marks());
        true
    }
}

// (anonymous namespace)::SplitFrame

// This frame's writes so far as a frame of their own (the ring is at its largest
// and one frame fills it: the next write waits for these)
pub(crate) unsafe extern "C" fn anonymous_namespace_split_frame() {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(None));
            ffi::deque_push_back(
                ffi::global_ring_marks(),
                tmp.create(|dst| {
                    {
                        zero_bytes(dst, 24);
                        *dst.add(FRAME_MARK_FRAME).cast::<u64>() =
                            *ffi::global_ring_frame().cast::<u64>();
                        *dst.add(FRAME_MARK_START).cast::<u64>() =
                            *ffi::global_ring_frame_start().cast::<u64>();
                        *dst.add(FRAME_MARK_FENCE).cast::<Ptr>() =
                            resources::fence_sync(37143i32 as u32, 0i32 as u32);
                    };
                }),
            );
        }
        *ffi::global_ring_frame_start().cast::<u64>() = *ffi::global_ring_head().cast::<u64>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Allocation {
    pub(crate) buffer: u32,
    pub(crate) offset: u32,
    memory: Ptr,
}

/// Upload one initialized, tightly packed slice to the current frame. The
/// caller owns the render thread and has an open frame. T has no padding
/// and matches the vertex/index layout bound for this draw.
pub(crate) unsafe fn upload<T: Copy>(data: &[T], alignment: u64) -> Allocation {
    let bytes = std::mem::size_of_val(data);
    let out = unsafe { frame_ring_allocate(bytes as u64, alignment) };
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr().cast::<u8>(), out.memory, bytes) }
    out
}

// FrameRing::Allocate
pub(crate) unsafe extern "C" fn frame_ring_allocate(size: u64, alignment: u64) -> Allocation {
    unsafe {
        if *ffi::global_ring_buffer().cast::<u32>() == (0i32 as u32) {
            ffi::anonymous_namespace_create_ring(33554432u64);
        }
        loop {
            'body_1: {
                let empty: bool = ffi::deque_empty(ffi::global_ring_marks())
                    && (*ffi::global_ring_head().cast::<u64>()
                        == *ffi::global_ring_frame_start().cast::<u64>());
                let tail: u64 = if ffi::deque_empty(ffi::global_ring_marks()) {
                    *ffi::global_ring_frame_start().cast::<u64>()
                } else {
                    *((ffi::deque_front(ffi::global_ring_marks())).add(FRAME_MARK_START))
                        .cast::<u64>()
                };
                let mut at: u64 = ((((*ffi::global_ring_head().cast::<u64>())
                    .wrapping_add(alignment))
                .wrapping_sub(1i32 as u64))
                .wrapping_div(alignment))
                .wrapping_mul(alignment);
                let mut fits: bool = false;
                if empty {
                    if at.wrapping_add(size) > *ffi::global_ring_size().cast::<u64>() {
                        at = 0i32 as u64;
                    }
                    fits = at.wrapping_add(size) <= *ffi::global_ring_size().cast::<u64>();
                } else {
                    if *ffi::global_ring_head().cast::<u64>() >= tail {
                        fits = at.wrapping_add(size) <= *ffi::global_ring_size().cast::<u64>();
                        if !fits && (size < tail) {
                            at = 0i32 as u64;
                            fits = true;
                        }
                    } else {
                        fits = at.wrapping_add(size) < tail;
                    }
                }
                if fits {
                    if empty {
                        *ffi::global_ring_frame_start().cast::<u64>() = at;
                    }
                    *ffi::global_ring_head().cast::<u64>() = at.wrapping_add(size);
                    return Allocation {
                        buffer: ffi::global_ring_buffer().cast::<u32>().read(),
                        offset: at as u32,
                        memory: ffi::global_ring_ptr()
                            .cast::<Ptr>()
                            .read()
                            .wrapping_add(at as usize),
                    };
                }
                if ffi::anonymous_namespace_release_oldest() {
                    break 'body_1;
                }
                // This frame alone fills the ring: a larger one, or (at the largest) wait
                // for this frame's earlier writes
                if (*ffi::global_ring_size().cast::<u64>() < 268435456u64)
                    || (size > (*ffi::global_ring_size().cast::<u64>()).wrapping_div(2i32 as u64))
                {
                    let mut new_size: u64 =
                        (*ffi::global_ring_size().cast::<u64>()).wrapping_mul(2i32 as u64);
                    while new_size < size.wrapping_mul(4i32 as u64) {
                        new_size = new_size.wrapping_mul(2i32 as u64);
                    }
                    ffi::anonymous_namespace_create_ring(new_size);
                } else {
                    ffi::anonymous_namespace_split_frame();
                }
            }
        }
    }
}

// FrameRing::EndFrame
pub(crate) unsafe extern "C" fn frame_ring_end_frame() {
    unsafe {
        if (*ffi::global_ring_buffer().cast::<u32>() != (0i32 as u32))
            && (*ffi::global_ring_head().cast::<u64>()
                != *ffi::global_ring_frame_start().cast::<u64>())
        {
            ffi::anonymous_namespace_split_frame();
        }
        {
            let range1: Ptr = ffi::global_ring_retired();
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mut id: u32 = *view::cursor(begin1).cast::<u32>();
                    {
                        // it, as GL may hand the name out again)
                        ffi::graphics_unbind_vbo(ffi::graphics_instance(), 34962i32, id as i32);
                        ffi::graphics_unbind_vbo(ffi::graphics_instance(), 34963i32, id as i32);
                        resources::delete_buffers(1i32, (&raw mut id).cast::<u8>());
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        ffi::vector_clear(ffi::global_ring_retired());
        {
            let place = ffi::global_ring_frame();
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(1u64);
        };
    }
}

// FrameRing::Frame
pub(crate) unsafe extern "C" fn frame_ring_frame() -> u64 {
    unsafe { *ffi::global_ring_frame().cast::<u64>() }
}

// FrameRing::BufferTexture
pub(crate) unsafe extern "C" fn frame_ring_buffer_texture() -> u32 {
    unsafe {
        static ONCE_TEXTURE: OnceValue<4> = OnceValue::new(None);
        let texture = ONCE_TEXTURE.get(|dst| {
            *dst.cast::<u32>() = 0i32 as u32;
        });
        static ONCE_TEXTURE_BUFFER: OnceValue<4> = OnceValue::new(None);
        let texture_buffer = ONCE_TEXTURE_BUFFER.get(|dst| {
            *dst.cast::<u32>() = 0i32 as u32;
        });
        if (*texture.cast::<u32>() != (0i32 as u32))
            && (*texture_buffer.cast::<u32>() == *ffi::global_ring_buffer().cast::<u32>())
        {
            return *texture.cast::<u32>();
        }
        if *texture.cast::<u32>() != (0i32 as u32) {
            resources::delete_textures(1i32, texture);
        }
        resources::create_textures(35882i32 as u32, 1i32, texture);
        resources::texture_buffer(
            *texture.cast::<u32>(),
            34836i32 as u32,
            *ffi::global_ring_buffer().cast::<u32>(),
        );
        *texture_buffer.cast::<u32>() = *ffi::global_ring_buffer().cast::<u32>();
        *texture.cast::<u32>()
    }
}

// UniformRingBuffer::Create
pub(crate) unsafe extern "C" fn uniform_ring_buffer_create(this: Ptr, desired_size: i32) {
    unsafe {
        if *ffi::global_max_ubo_size().cast::<i32>() == 1i32.wrapping_neg() {
            resources::get_integerv(35376i32 as u32, ffi::global_max_ubo_size());
            resources::get_integerv(35380i32 as u32, ffi::global_ubo_alignment());
        }
        *this.add(UNIFORM_RING_BUFFER_SIZE).cast::<i32>() = desired_size;
        *this.add(UNIFORM_RING_BUFFER_GL_ID).cast::<i32>() = 0i32;
        *this.add(UNIFORM_RING_BUFFER_OFFSET).cast::<i32>() = 0i32;
        *this.add(UNIFORM_RING_BUFFER_NEXT_OFFSET).cast::<i32>() = 0i32;
    }
}

// UniformRingBuffer::Fill
pub(crate) unsafe extern "C" fn uniform_ring_buffer_fill(this: Ptr, data_size: i32, data: Ptr) {
    unsafe {
        if (data_size > *this.add(UNIFORM_RING_BUFFER_SIZE).cast::<i32>())
            || (data_size > *ffi::global_max_ubo_size().cast::<i32>())
        {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Data is too big for uniform ring buffer"),
            );
        }
        // is the size rounded up to the alignment, as before
        let aligned_size: i32 = ((data_size
            .wrapping_add((*ffi::global_ubo_alignment().cast::<i32>()).wrapping_sub(1i32)))
        .wrapping_div(*ffi::global_ubo_alignment().cast::<i32>()))
        .wrapping_mul(*ffi::global_ubo_alignment().cast::<i32>());
        let a_storage = std::pin::pin!(Storage::<16>::new(None));
        let a = a_storage.put(ffi::frame_ring_allocate(
            aligned_size as u64,
            *ffi::global_ubo_alignment().cast::<i32>() as u64,
        ));
        {
            let _p457 = crate::graphics::frame_timers::zone(c"memcpy");
            ffi::memcpy(*a.add(ALLOCATION_PTR).cast::<Ptr>(), data, data_size as u64);
        }
        *this.add(UNIFORM_RING_BUFFER_GL_ID).cast::<i32>() =
            *a.add(ALLOCATION_BUFFER).cast::<u32>() as i32;
        *this.add(UNIFORM_RING_BUFFER_OFFSET).cast::<i32>() =
            *a.add(ALLOCATION_OFFSET).cast::<u32>() as i32;
        *this.add(UNIFORM_RING_BUFFER_NEXT_OFFSET).cast::<i32>() =
            (*this.add(UNIFORM_RING_BUFFER_OFFSET).cast::<i32>()).wrapping_add(aligned_size);
        *this.add(UNIFORM_RING_BUFFER_FILL_FRAME).cast::<u64>() = ffi::frame_ring_frame();
    }
}

pub(crate) unsafe fn filled_this_frame(ring: Ptr) -> bool {
    unsafe {
        ring.add(UNIFORM_RING_BUFFER_FILL_FRAME)
            .cast::<u64>()
            .read()
            == frame_ring_frame()
    }
}

pub(crate) unsafe fn new_ring(ring: Ptr, size: u32, flags: i8) {
    unsafe { initialize_vbo_ring_container_vbo_ring_container(ring, size, flags, false) }
}
