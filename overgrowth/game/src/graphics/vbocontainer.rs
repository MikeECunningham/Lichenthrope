//! Graphics/vbocontainer from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: vbocontainer.cpp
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

use crate::graphics::resources;
#[rustfmt::skip]
#[path = "bindings/vbocontainer.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, c_text, zero_bytes};

const VBO_CONTAINER_STORAGE: usize = 8;
const VBO_CONTAINER_IMMUTABLE: usize = 16;
const VBO_CONTAINER_IS_VALID: usize = 17;
const SDL_ASSERT_DATA_ALWAYS_IGNORE: usize = 0;
const SDL_ASSERT_DATA_TRIGGER_COUNT: usize = 4;
const SDL_ASSERT_DATA_CONDITION: usize = 8;
const SDL_ASSERT_DATA_FILENAME: usize = 16;
const SDL_ASSERT_DATA_LINENUM: usize = 24;
const SDL_ASSERT_DATA_FUNCTION: usize = 32;
const SDL_ASSERT_DATA_NEXT: usize = 40;
const VBO_CONTAINER_ELEMENT: usize = 4;
const VBO_CONTAINER_GL_VBO: usize = 0;

pub(crate) unsafe fn vbo_id(object: Ptr) -> u32 {
    unsafe { *object.add(VBO_CONTAINER_GL_VBO).cast::<u32>() }
}
const VBO_CONTAINER_SIZE: usize = 12;
const FATAL: u32 = 32u32;
const K_VBO_ELEMENT: u32 = 1u32;
const K_VBO_FLOAT: u32 = 2u32;
const SDL_ASSERTION_RETRY: u32 = 0u32;
const SDL_ASSERTION_BREAK: u32 = 1u32;
const K_VBO_STATIC: u32 = 4u32;
const K_VBO_DYNAMIC: u32 = 8u32;
const K_VBO_STREAM: u32 = 16u32;
const WARNING: u32 = 8u32;

// VBOContainer::VBOContainer
pub(crate) unsafe extern "C" fn initialize_vbo_container_vbo_container(this: Ptr) {
    unsafe {
        *this.add(VBO_CONTAINER_STORAGE).cast::<u32>() = 0i32 as u32;
        *this.add(VBO_CONTAINER_IMMUTABLE).cast::<bool>() = false;
        *this.add(VBO_CONTAINER_IS_VALID).cast::<bool>() = false;
    }
}

// VBOContainer::Fill
pub(crate) unsafe extern "C" fn vbo_container_fill(this: Ptr, flags: i8, size: u32, data: Ptr) {
    unsafe {
        if size > (0i32 as u32) {
            if data.is_null() {
                {
                    crate::logging::Line::new(FATAL, b"__", b"vbocontainer.cpp", 41)
                        .bytes(b"Failed assert \x22data\x22")
                        .newline();
                }
            }
            let _graphics: Ptr = ffi::graphics_instance();
            let mut target: u32 = 0u32;
            if ((flags as i32) & (K_VBO_ELEMENT as i32)) != 0i32 {
                target = 34963i32 as u32;
            } else {
                if ((flags as i32) & (K_VBO_FLOAT as i32)) != 0i32 {
                    target = 34962i32 as u32;
                } else {
                    target = 4294967295u32;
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
                                        c_text(c"Fill"),
                                        c_text(c"Source/Graphics/vbocontainer.cpp"),
                                        52i32,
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
            let mut hint: u32 = 0u32;
            if ((flags as i32) & (K_VBO_STATIC as i32)) != 0i32 {
                hint = 35044i32 as u32;
            } else {
                if ((flags as i32) & (K_VBO_DYNAMIC as i32)) != 0i32 {
                    hint = 35048i32 as u32;
                } else {
                    if ((flags as i32) & (K_VBO_STREAM as i32)) != 0i32 {
                        hint = 35040i32 as u32;
                    } else {
                        hint = 4294967295u32;
                        loop {
                            {
                                'cycle_4: while !false {
                                    'body_4: {
                                        static ONCE_SDL_ASSERT_DATA_2: OnceValue<48> =
                                            OnceValue::new(None);
                                        let sdl_assert_data_2 = ONCE_SDL_ASSERT_DATA_2.get(|dst| {
                                            {
                                                zero_bytes(dst, 48);
                                                *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE)
                                                    .cast::<i32>() = 0i32;
                                                *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT)
                                                    .cast::<u32>() = 0i32 as u32;
                                                *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                                    c_text(c"false");
                                                *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() =
                                                    NULL;
                                                *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() =
                                                    0i32;
                                                *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() =
                                                    NULL;
                                                *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                                            };
                                        });
                                        let sdl_assert_state_2: u32 = ffi::sdl_report_assertion(
                                            sdl_assert_data_2,
                                            c_text(c"Fill"),
                                            c_text(c"Source/Graphics/vbocontainer.cpp"),
                                            64i32,
                                        );
                                        if (sdl_assert_state_2 as i32)
                                            == (SDL_ASSERTION_RETRY as i32)
                                        {
                                            break 'body_4;
                                        } else {
                                            if (sdl_assert_state_2 as i32)
                                                == (SDL_ASSERTION_BREAK as i32)
                                            {
                                                ffi::builtin_debugtrap();
                                            }
                                        }
                                        break 'cycle_4;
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
            // Overgrowth Online (GL 4.6 stage 2.3): through the buffer's name (DSA), no
            // binding; static contents in immutable storage
            if ((((flags as i32) & (K_VBO_STATIC as i32)) != 0i32)
                || !(*this.add(VBO_CONTAINER_IS_VALID).cast::<bool>()))
                || *this.add(VBO_CONTAINER_IMMUTABLE).cast::<bool>()
            {
                *this.add(VBO_CONTAINER_ELEMENT).cast::<bool>() =
                    ((flags as i32) & (K_VBO_ELEMENT as i32)) != 0i32;
                if *this.add(VBO_CONTAINER_IS_VALID).cast::<bool>() {
                    ffi::vbo_container_dispose(this);
                }
                resources::create_buffers(1i32, this.add(VBO_CONTAINER_GL_VBO));
                *this.add(VBO_CONTAINER_IMMUTABLE).cast::<bool>() =
                    ((flags as i32) & (K_VBO_STATIC as i32)) != 0i32;
                if *this.add(VBO_CONTAINER_IMMUTABLE).cast::<bool>() {
                    resources::named_buffer_storage(
                        *this.add(VBO_CONTAINER_GL_VBO).cast::<u32>(),
                        size as i64,
                        data,
                        0i32 as u32,
                    );
                } else {
                    resources::named_buffer_data(
                        *this.add(VBO_CONTAINER_GL_VBO).cast::<u32>(),
                        size as i64,
                        data,
                        hint,
                    );
                }
                *this.add(VBO_CONTAINER_IS_VALID).cast::<bool>() = true;
                *this.add(VBO_CONTAINER_STORAGE).cast::<u32>() = size;
            } else {
                let k_always_orphan: bool = false;
                let mut orphaned: bool = false;
                if size > *this.add(VBO_CONTAINER_STORAGE).cast::<u32>() {
                    {
                        crate::logging::Line::new(WARNING, b"__", b"vbocontainer.cpp", 120)
                            .bytes(b"Reallocating buffer because of resize")
                            .newline();
                    }
                    let _p121 = crate::graphics::frame_timers::zone(c"glBufferData");
                    *this.add(VBO_CONTAINER_STORAGE).cast::<u32>() = size;
                    resources::named_buffer_data(
                        *this.add(VBO_CONTAINER_GL_VBO).cast::<u32>(),
                        *this.add(VBO_CONTAINER_STORAGE).cast::<u32>() as i64,
                        NULL,
                        hint,
                    );
                    orphaned = true;
                }
                if ((orphaned as i32) == (false as i32)) && k_always_orphan {
                    let _p129 = crate::graphics::frame_timers::zone(c"glBufferData orphan");
                    resources::named_buffer_data(
                        *this.add(VBO_CONTAINER_GL_VBO).cast::<u32>(),
                        *this.add(VBO_CONTAINER_STORAGE).cast::<u32>() as i64,
                        NULL,
                        hint,
                    );
                }
                let k_use_map_range: bool = true;
                if k_use_map_range {
                    let _p135 = crate::graphics::frame_timers::zone(c"glMapBufferRange");
                    let mapped: Ptr = resources::map_named_buffer_range(
                        *this.add(VBO_CONTAINER_GL_VBO).cast::<u32>(),
                        0i32 as i64,
                        size as i64,
                        ((2i32 | 8i32) | 4i32) as u32,
                    );
                    ffi::memcpy(mapped, data, size as u64);
                    resources::unmap_named_buffer(*this.add(VBO_CONTAINER_GL_VBO).cast::<u32>());
                } else {
                    let _p146 = crate::graphics::frame_timers::zone(c"glBufferSubData");
                    resources::named_buffer_sub_data(
                        *this.add(VBO_CONTAINER_GL_VBO).cast::<u32>(),
                        0i32 as i64,
                        size as i64,
                        data,
                    );
                }
            }
        }
        *this.add(VBO_CONTAINER_SIZE).cast::<u32>() = size;
    }
}

// VBOContainer::Dispose
pub(crate) unsafe extern "C" fn vbo_container_dispose(this: Ptr) {
    unsafe {
        if !(*this.add(VBO_CONTAINER_IS_VALID).cast::<bool>()) {
            return;
        }
        if resources::live() {
            let target = if this.add(VBO_CONTAINER_ELEMENT).cast::<bool>().read() {
                super::drivers::api::ELEMENT_ARRAY_BUFFER
            } else {
                super::drivers::api::ARRAY_BUFFER
            };
            let name = this.add(VBO_CONTAINER_GL_VBO);
            ffi::graphics_unbind_vbo(
                ffi::graphics_instance(),
                target as i32,
                name.cast::<i32>().read(),
            );
            resources::delete_buffers(1, name);
        }
        *this.add(VBO_CONTAINER_IS_VALID).cast::<bool>() = false;
        *this.add(VBO_CONTAINER_SIZE).cast::<u32>() = 0i32 as u32;
    }
}

// VBOContainer::valid
pub(crate) unsafe extern "C" fn vbo_container_valid(this: Ptr) -> bool {
    unsafe { *this.add(VBO_CONTAINER_IS_VALID).cast::<bool>() }
}

// VBOContainer::size
pub(crate) unsafe extern "C" fn vbo_container_size(this: Ptr) -> u32 {
    unsafe {
        if ffi::vbo_container_valid(this) {
            *this.add(VBO_CONTAINER_SIZE).cast::<u32>()
        } else {
            0i32 as u32
        }
    }
}

// VBOContainer::offset
pub(crate) unsafe extern "C" fn vbo_container_offset(_this: Ptr) -> u64 {
    0i32 as u64
}

// VBOContainer::~VBOContainer
pub(crate) unsafe extern "C" fn destroy_vbo_container_vbo_container(this: Ptr) {
    unsafe {
        ffi::vbo_container_dispose(this);
    }
}
