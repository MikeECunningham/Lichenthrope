//! Internal/hardware_specs from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: hardware_specs.cpp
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

use crate::graphics::{drivers::gl, resources};
#[rustfmt::skip]
#[path = "bindings/hardware_specs.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view};

const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 32;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_2: usize = 32;
const NVIDIA: u32 = 2u32;
const ATI: u32 = 1u32;
const INTEL: u32 = 3u32;
const UNKNOWN: u32 = 0u32;
const ERROR: u32 = 16u32;
const INFO: u32 = 4u32;

// GetGLVendor
pub(crate) unsafe extern "C" fn get_gl_vendor() -> u32 {
    unsafe {
        if ffi::use_vulkan() {
            {
                match ffi::vk_backend_vendor_id() {
                    key if key == (4318i32 as u32) => {
                        return NVIDIA;
                    }
                    key if key == (4098i32 as u32) => {
                        return ATI;
                    }
                    key if key == (32902i32 as u32) => {
                        return INTEL;
                    }
                    _ => {
                        return UNKNOWN;
                    }
                }
            }
        }
        let vendor_cstring: Ptr = gl(|gl| gl.GetString(7936i32 as u32))
            .cast_mut()
            .cast::<u8>();
        if vendor_cstring != NULL {
            let vendor_string_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let vendor_string = vendor_string_storage.create(|dst| {
                ffi::init_basic_string(dst, vendor_cstring);
            });
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                tmp_4.create(|dst| {
                    ffi::std_transform(
                        dst,
                        tmp.create(|dst| {
                            view::set_pointer(dst, view::characters(vendor_string).first);
                        }),
                        tmp_2.create(|dst| {
                            view::set_pointer(dst, view::characters(vendor_string).last);
                        }),
                        tmp_3.create(|dst| {
                            view::set_pointer(dst, view::characters(vendor_string).first);
                        }),
                        libc::tolower as *const () as Ptr,
                    );
                });
            }
            if ffi::basic_string_find(vendor_string, c_text(c"nvidia")) != 18446744073709551615u64 {
                return NVIDIA;
            } else {
                if ffi::basic_string_find(vendor_string, c_text(c"ati")) != 18446744073709551615u64
                {
                    return ATI;
                } else {
                    if ffi::basic_string_find(vendor_string, c_text(c"intel"))
                        != 18446744073709551615u64
                    {
                        return INTEL;
                    }
                }
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"hardware_specs.cpp", 74)
                    .bytes(b"Calling glGetString(GL_VENDOR) returned NULL.")
                    .newline();
            }
        }
        UNKNOWN
    }
}

// QueryVRAM
pub(crate) unsafe extern "C" fn query_vram(total_string: Ptr) {
    unsafe {
        let temp_string_storage = std::pin::pin!(Storage::<256>::new(None));
        let temp_string = temp_string_storage.zeroed();
        if ffi::use_vulkan() {
            ffi::format_string(
                temp_string,
                256i32,
                c_text(c"VRAM query not supported.\x0a"),
            );
            ffi::basic_string_add_assign(total_string, temp_string);
        } else {
            if ffi::global_gl_nvx_gpu_memory_info() {
                let mut param: i32 = 0i32;
                gl(|gl| gl.GetIntegerv(36935i32 as u32, (&raw mut param).cast()));
                ffi::format_string_2(
                    temp_string,
                    256i32,
                    c_text(c"VRAM: %d MB\x0a"),
                    param.wrapping_div(1024i32),
                );
                ffi::basic_string_add_assign(total_string, temp_string);
            } else {
                if ffi::global_gl_ati_meminfo() {
                    let param_2_storage = std::pin::pin!(Storage::<16>::new(None));
                    let param_2 = param_2_storage.zeroed();
                    gl(|gl| gl.GetIntegerv(34811i32 as u32, param_2.cast()));
                    ffi::format_string_3(
                        temp_string,
                        256i32,
                        c_text(c"VRAM VBO: %d %d %d %d MB\x0a"),
                        (*param_2.cast::<i32>()).wrapping_div(1024i32),
                        (*param_2.wrapping_add(4).cast::<i32>()).wrapping_div(1024i32),
                        (*param_2.wrapping_add(8).cast::<i32>()).wrapping_div(1024i32),
                        (*param_2.wrapping_add(12).cast::<i32>()).wrapping_div(1024i32),
                    );
                    ffi::basic_string_add_assign(total_string, temp_string);
                    gl(|gl| gl.GetIntegerv(34812i32 as u32, param_2.cast()));
                    ffi::format_string_3(
                        temp_string,
                        256i32,
                        c_text(c"VRAM TEX: %d %d %d %d MB\x0a"),
                        (*param_2.cast::<i32>()).wrapping_div(1024i32),
                        (*param_2.wrapping_add(4).cast::<i32>()).wrapping_div(1024i32),
                        (*param_2.wrapping_add(8).cast::<i32>()).wrapping_div(1024i32),
                        (*param_2.wrapping_add(12).cast::<i32>()).wrapping_div(1024i32),
                    );
                    ffi::basic_string_add_assign(total_string, temp_string);
                    gl(|gl| gl.GetIntegerv(34813i32 as u32, param_2.cast()));
                    ffi::format_string_3(
                        temp_string,
                        256i32,
                        c_text(c"VRAM RB: %d %d %d %d MB\x0a"),
                        (*param_2.cast::<i32>()).wrapping_div(1024i32),
                        (*param_2.wrapping_add(4).cast::<i32>()).wrapping_div(1024i32),
                        (*param_2.wrapping_add(8).cast::<i32>()).wrapping_div(1024i32),
                        (*param_2.wrapping_add(12).cast::<i32>()).wrapping_div(1024i32),
                    );
                    ffi::basic_string_add_assign(total_string, temp_string);
                } else {
                    ffi::format_string(
                        temp_string,
                        256i32,
                        c_text(c"VRAM query not supported.\x0a"),
                    );
                    ffi::basic_string_add_assign(total_string, temp_string);
                }
            }
        }
    }
}

// LazyInit
pub(crate) unsafe extern "C" fn lazy_init() {
    unsafe {
        if ((*ffi::global_initialized().cast::<bool>() as i32) == (false as i32))
            && ffi::use_vulkan()
        {
            let mut value: i32 = 0i32;
            resources::get_integerv(3379i32 as u32, (&raw mut value).cast::<u8>());
            *ffi::global_max_texture_size().cast::<i32>() = value;
            resources::get_integerv(34930i32 as u32, (&raw mut value).cast::<u8>());
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *(ffi::map_at(
                    ffi::global_integer_limits(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"GL_MAX_TEXTURE_IMAGE_UNITS"));
                    }),
                ))
                .cast::<i32>() = value;
            }
            *ffi::global_support_s3tc().cast::<bool>() = true;
            *ffi::global_initialized().cast::<bool>() = true;
        }
        if (*ffi::global_initialized().cast::<bool>() as i32) == (false as i32) {
            // Preserve the probe order and read each GL error before the next query.
            // GL_MAX_VIEWPORT_DIMS returns a pair. All the other values are scalar.
            for (name, token, pair) in [
                (c"GL_MAX_SAMPLES", 0x8D57, false),
                (c"GL_MAX_COLOR_TEXTURE_SAMPLES", 0x910E, false),
                (c"GL_MAX_COMBINED_UNIFORM_BLOCKS", 0x8A2E, false),
                (c"GL_MAX_DEPTH_TEXTURE_SAMPLES", 0x910F, false),
                (c"GL_MAX_FRAGMENT_INPUT_COMPONENTS", 0x9125, false),
                (c"GL_MAX_FRAGMENT_UNIFORM_BLOCKS", 0x8A2D, false),
                (c"GL_MAX_FRAGMENT_UNIFORM_COMPONENTS", 0x8B49, false),
                (c"GL_MAX_FRAGMENT_UNIFORM_VECTORS", 0x8DFD, false),
                (c"GL_MAX_GEOMETRY_UNIFORM_BLOCKS", 0x8A2C, false),
                (c"GL_MAX_INTEGER_SAMPLES", 0x9110, false),
                (c"GL_MAX_RENDERBUFFER_SIZE", 0x84E8, false),
                (c"GL_MAX_TEXTURE_IMAGE_UNITS", 0x8872, false),
                (c"GL_MAX_TEXTURE_SIZE", 0x0D33, false),
                (c"GL_MAX_TEXTURE_BUFFER_SIZE", 0x8C2B, false),
                (c"GL_MAX_UNIFORM_BLOCK_SIZE", 0x8A30, false),
                (c"GL_MAX_UNIFORM_BUFFER_BINDINGS", 0x8A2F, false),
                (c"GL_MAX_VARYING_COMPONENTS", 0x8B4B, false),
                (c"GL_MAX_VARYING_VECTORS", 0x8DFC, false),
                (c"GL_MAX_VERTEX_ATTRIBS", 0x8869, false),
                (c"GL_MAX_VERTEX_OUTPUT_COMPONENTS", 0x9122, false),
                (c"GL_MAX_VERTEX_UNIFORM_BLOCKS", 0x8A2B, false),
                (c"GL_MAX_VERTEX_UNIFORM_COMPONENTS", 0x8B4A, false),
                (c"GL_MAX_VERTEX_UNIFORM_VECTORS", 0x8DFB, false),
                (c"GL_MAX_VERTEX_TEXTURE_IMAGE_UNITS", 0x8B4C, false),
                (c"GL_MAX_VIEWPORT_DIMS", 0x0D3A, true),
            ] {
                let mut values = [0i32; 2];
                gl(|gl| gl.GetIntegerv(token, values.as_mut_ptr()));
                let error = gl(|gl| gl.GetError());
                let storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let key = storage.create(|dst| ffi::init_basic_string(dst, c_text(name)));
                if pair && error == 0 {
                    ffi::map_at_2(ffi::global_ivec2_limits(), key)
                        .cast::<[i32; 2]>()
                        .write(values);
                } else {
                    ffi::map_at(ffi::global_integer_limits(), key)
                        .cast::<i32>()
                        .write(if error == 0 { values[0] } else { -1 });
                    if token == 0x0D33 && error == 0 {
                        ffi::global_max_texture_size()
                            .cast::<i32>()
                            .write(values[0]);
                    }
                }
            }
            let mut num_extensions: i32 = 0i32;
            gl(|gl| gl.GetIntegerv(33309i32 as u32, (&raw mut num_extensions).cast()));
            if num_extensions != 0i32 {
                {
                    let mut i_2: i32 = 0i32;
                    while i_2 < num_extensions {
                        {
                            let extension_string: Ptr =
                                gl(|gl| gl.GetStringi(7939i32 as u32, i_2 as u32))
                                    .cast_mut()
                                    .cast::<u8>();
                            if !extension_string.is_null() {
                                {
                                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::vector_push_back(
                                        ffi::global_extensions(),
                                        tmp_6.create(|dst| {
                                            ffi::init_basic_string(dst, extension_string);
                                        }),
                                    );
                                }
                                if ffi::strmtch(
                                    c_text(c"GL_EXT_texture_compression_s3tc"),
                                    extension_string,
                                ) {
                                    *ffi::global_support_s3tc().cast::<bool>() = true;
                                }
                            }
                        }
                        i_2 = i_2.wrapping_add(1i32);
                    }
                }
            }
            *ffi::global_initialized().cast::<bool>() = true;
        }
    }
}

// PrintGPU
pub(crate) unsafe extern "C" fn print_gpu(total_string: Ptr, short_output: bool) {
    unsafe {
        ffi::lazy_init();
        let temp_string_storage = std::pin::pin!(Storage::<256>::new(None));
        let temp_string = temp_string_storage.zeroed();
        let vendor: u32 = ffi::get_gl_vendor();
        {
            match vendor as i32 {
                key if key == (UNKNOWN as i32) => {
                    ffi::format_string_4(
                        temp_string,
                        256i32,
                        c_text(c"GPU Vendor: %s\x0a"),
                        if ffi::use_vulkan() {
                            c_text(c"unknown")
                        } else {
                            gl(|gl| gl.GetString(7936i32 as u32))
                                .cast_mut()
                                .cast::<u8>()
                        },
                    );
                    ffi::basic_string_add_assign(total_string, temp_string);
                }
                key if key == (ATI as i32) => {
                    ffi::format_string(temp_string, 256i32, c_text(c"GPU Vendor: ATI\x0a"));
                    ffi::basic_string_add_assign(total_string, temp_string);
                }
                key if key == (NVIDIA as i32) => {
                    ffi::format_string(temp_string, 256i32, c_text(c"GPU Vendor: NVIDIA\x0a"));
                    ffi::basic_string_add_assign(total_string, temp_string);
                }
                key if key == (INTEL as i32) => {
                    ffi::format_string(temp_string, 256i32, c_text(c"GPU Vendor: INTEL\x0a"));
                    ffi::basic_string_add_assign(total_string, temp_string);
                }
                _ => {}
            }
        }
        if ffi::use_vulkan() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign_2(
                    total_string,
                    tmp_3.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c"Renderer: Vulkan, "),
                                    tmp.create(|dst| {
                                        ffi::vk_backend_device_description(dst);
                                    }),
                                );
                            }),
                            c_text(c"\x0a"),
                        );
                    }),
                );
            }
            ffi::query_vram(total_string);
            return;
        }
        ffi::format_string_5(
            temp_string,
            256i32,
            c_text(c"GL Renderer: %s\x0a"),
            gl(|gl| gl.GetString(7937i32 as u32))
                .cast_mut()
                .cast::<u8>(),
        );
        ffi::basic_string_add_assign(total_string, temp_string);
        ffi::format_string_5(
            temp_string,
            256i32,
            c_text(c"GL Version: %s\x0a"),
            gl(|gl| gl.GetString(7938i32 as u32))
                .cast_mut()
                .cast::<u8>(),
        );
        ffi::basic_string_add_assign(total_string, temp_string);
        let driver_version: u32 = ffi::get_driver_version(vendor);
        if driver_version != (0i32 as u32) {
            ffi::format_string_6(
                temp_string,
                256i32,
                c_text(c"GL Driver Version: %u\x0a"),
                driver_version,
            );
        } else {
            ffi::format_string(
                temp_string,
                256i32,
                c_text(c"GL Driver Version: unknown\x0a"),
            );
        }
        ffi::basic_string_add_assign(total_string, temp_string);
        ffi::query_vram(total_string);
        ffi::format_string_5(
            temp_string,
            256i32,
            c_text(c"GLSL Version: %s\x0a"),
            gl(|gl| gl.GetString(35724i32 as u32))
                .cast_mut()
                .cast::<u8>(),
        );
        ffi::basic_string_add_assign(total_string, temp_string);
        if (short_output as i32) == (false as i32) {
            if ffi::global_gl_nv_gpu_program4() {
                ffi::format_string(
                    temp_string,
                    256i32,
                    c_text(c"Shader Model: 4.0 or better\x0a"),
                );
                ffi::basic_string_add_assign(total_string, temp_string);
            } else {
                if ffi::global_gl_nv_vertex_program3() {
                    ffi::format_string(
                        temp_string,
                        256i32,
                        c_text(c"Shader Model: 3.0 or better\x0a"),
                    );
                    ffi::basic_string_add_assign(total_string, temp_string);
                } else {
                    if ffi::global_gl_arb_fragment_program() {
                        ffi::format_string(
                            temp_string,
                            256i32,
                            c_text(c"Shader Model: 2.0 or better\x0a"),
                        );
                        ffi::basic_string_add_assign(total_string, temp_string);
                    } else {
                        ffi::format_string(
                            temp_string,
                            256i32,
                            c_text(c"Shader Model: below 2.0\x0a"),
                        );
                        ffi::basic_string_add_assign(total_string, temp_string);
                    }
                }
            }
            ffi::basic_string_add_assign(total_string, c_text(c"\x0a[OpenGL Limits]\x0a"));
            let integer_limit_it_storage = std::pin::pin!(Storage::<8>::new(None));
            let integer_limit_it = integer_limit_it_storage.create(|dst| {
                ffi::map_begin(dst, ffi::global_integer_limits());
            });
            while {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    integer_limit_it,
                    tmp_5.create(|dst| {
                        ffi::map_end(dst, ffi::global_integer_limits());
                    }),
                )
            } {
                {
                    ffi::format_string_7(
                        temp_string,
                        256i32,
                        c_text(c"%s = %d\x0a"),
                        view::characters(
                            ffi::rb_tree_iterator_get(integer_limit_it).add(PAIR_FIRST),
                        )
                        .first,
                        *ffi::rb_tree_iterator_get(integer_limit_it)
                            .add(PAIR_SECOND)
                            .cast::<i32>(),
                    );
                    ffi::basic_string_add_assign(total_string, temp_string);
                }
                {
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_4.create(|dst| {
                        ffi::rb_tree_iterator_next(dst, integer_limit_it, 0i32);
                    });
                }
            }
            let ivec2_limit_it_storage = std::pin::pin!(Storage::<8>::new(None));
            let ivec2_limit_it = ivec2_limit_it_storage.create(|dst| {
                ffi::map_begin_2(dst, ffi::global_ivec2_limits());
            });
            while {
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    ivec2_limit_it,
                    tmp_7.create(|dst| {
                        ffi::map_end_2(dst, ffi::global_ivec2_limits());
                    }),
                )
            } {
                {
                    ffi::format_string_8(
                        temp_string,
                        256i32,
                        c_text(c"%s[2] = {%d, %d}\x0a"),
                        view::characters(
                            ffi::rb_tree_iterator_get_2(ivec2_limit_it).add(PAIR_FIRST_2),
                        )
                        .first,
                        *(ffi::ivec2_at(
                            ffi::rb_tree_iterator_get_2(ivec2_limit_it).add(PAIR_SECOND_2),
                            0i32,
                        ))
                        .cast::<i32>(),
                        *(ffi::ivec2_at(
                            ffi::rb_tree_iterator_get_2(ivec2_limit_it).add(PAIR_SECOND_2),
                            1i32,
                        ))
                        .cast::<i32>(),
                    );
                    ffi::basic_string_add_assign(total_string, temp_string);
                }
                {
                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_6.create(|dst| {
                        ffi::rb_tree_iterator_next_2(dst, ivec2_limit_it, 0i32);
                    });
                }
            }
            ffi::basic_string_add_assign(
                total_string,
                c_text(c"\x0a[Available OpenGL extensions]\x0a"),
            );
            {
                let range2: Ptr = ffi::global_extensions();
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let extension: Ptr = view::cursor(begin2);
                        {
                            ffi::format_string_4(
                                temp_string,
                                256i32,
                                c_text(c"%s\x0a"),
                                view::characters(extension).first,
                            );
                            ffi::basic_string_add_assign(total_string, temp_string);
                        }
                    }
                    view::advance_cursor(begin2, 32);
                }
            }
        }
    }
}

// PrintSpecs
pub(crate) unsafe extern "C" fn print_specs() {
    unsafe {
        let mut test_file: Ptr = NULL;
        let write_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let write_path = write_path_storage.zeroed();
        ffi::get_hw_report_path(write_path, 2048i32 as u64);
        test_file = ffi::my_fopen(write_path, c_text(c"r"));
        if test_file != NULL {
            // Get the first line (should contain version number)
            let read_string_storage = std::pin::pin!(Storage::<255>::new(None));
            let read_string = read_string_storage.zeroed();
            ffi::fgets(read_string, 255i32, test_file);
            // If first character is not 'R' then it probably doesn't contain
            // a version number. Otherwise, it should have "Report version: x", so read
            // so read x as an integer.
            let mut version: u32 = 0i32 as u32;
            if (*read_string.cast::<i8>() as i32) == (82i8 as i32) {
                version = ffi::atoi(read_string.wrapping_add(16)) as u32;
            }
            ffi::fclose(test_file);
            if version == 5u32 {
                return;
            }
        }
        {
            crate::logging::Line::new(INFO, b"__", b"hardware_specs.cpp", 332)
                .bytes(b"Printing specs:")
                .newline();
        }
        {
            crate::logging::Line::new(INFO, b"__", b"hardware_specs.cpp", 333)
                .bytes(b"---------------")
                .newline();
        }
        let total_string_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let total_string = total_string_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let temp_string_storage = std::pin::pin!(Storage::<256>::new(None));
        let temp_string = temp_string_storage.zeroed();
        ffi::format_string_6(temp_string, 256i32, c_text(c"Report Version: %u\x0a"), 5u32);
        ffi::basic_string_add_assign(total_string, temp_string);
        ffi::basic_string_add_assign(total_string, c_text(c"\x0a"));
        ffi::format_string_4(
            temp_string,
            256i32,
            c_text(c"Build: %s\x0a"),
            ffi::get_build_id_string(),
        );
        ffi::basic_string_add_assign(total_string, temp_string);
        ffi::format_string_4(
            temp_string,
            256i32,
            c_text(c"Version: %s\x0a"),
            ffi::get_build_version(),
        );
        ffi::basic_string_add_assign(total_string, temp_string);
        ffi::format_string_4(
            temp_string,
            256i32,
            c_text(c"Timestamp: %s\x0a"),
            ffi::get_build_timestamp(),
        );
        ffi::basic_string_add_assign(total_string, temp_string);
        ffi::basic_string_add_assign(total_string, c_text(c"\x0a"));
        ffi::format_string_4(
            temp_string,
            256i32,
            c_text(c"OS: %s\x0a"),
            ffi::get_platform(),
        );
        ffi::basic_string_add_assign(total_string, temp_string);
        ffi::format_string_4(
            temp_string,
            256i32,
            c_text(c"Arch: %s\x0a"),
            ffi::get_arch(),
        );
        ffi::basic_string_add_assign(total_string, temp_string);
        ffi::basic_string_add_assign(total_string, c_text(c"\x0a"));
        ffi::print_gpu(total_string, false);
        ffi::basic_string_add_assign(total_string, c_text(c"\x0a"));
        let file: Ptr = ffi::my_fopen(write_path, c_text(c"w"));
        ffi::fputs(view::characters(total_string).first, file);
        ffi::fclose(file);
    }
}

// GetHardwareLimitationsInt
pub(crate) unsafe extern "C" fn get_hardware_limitations_int(output: Ptr) -> Ptr {
    unsafe {
        ffi::lazy_init();
        ffi::init_map(output, ffi::global_integer_limits());
        output
    }
}

// HasHardwareS3TCSupport
pub(crate) unsafe extern "C" fn has_hardware_s3_tc_support() -> bool {
    unsafe {
        ffi::lazy_init();
        *ffi::global_support_s3tc().cast::<bool>()
    }
}

// GetGLMaxTextureSize
pub(crate) unsafe extern "C" fn get_gl_max_texture_size() -> i32 {
    unsafe {
        ffi::lazy_init();
        *ffi::global_max_texture_size().cast::<i32>()
    }
}
