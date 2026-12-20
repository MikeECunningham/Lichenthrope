//! Graphics/shaders from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: shaders.cpp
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
#[path = "bindings/shaders.rs"]
mod ffi;
pub(crate) mod data;
mod samplers;

const STAGES: [(&std::ffi::CStr, u32); K_MAX_SHADER_TYPES as usize] = [
    (c"vert.gl", 0x8B31),
    (c"frag.gl", 0x8B30),
    (c"geom.gl", 0x8DD9),
    (c"tesc.gl", 0x8E88),
    (c"tese.gl", 0x8E87),
];

fn stage_bytes(root: &[u8], name: &std::ffi::CStr) -> Option<Vec<u8>> {
    use lichenthrope_storage::OsStrExt;
    let folder = std::path::Path::new(std::ffi::OsStr::from_bytes(root));
    std::fs::read(folder.join(std::ffi::OsStr::from_bytes(name.to_bytes()))).ok()
}
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, view, zero_bytes};

const SHADERS_PROGRAMS: usize = 24;
const PROGRAM_GL_PROGRAM: usize = 0;
const SHADERS_SHADERS: usize = 0;
const PROGRAM_SHADER_IDS: usize = 40;
const SHADER_GL_SHADER: usize = 0;
const PREPROCESSOR_DIRECTIVE_TYPE: usize = 0;
const PREPROCESSOR_DIRECTIVE_DATA: usize = 8;
const SHADER_INCLUDE_FILES: usize = 192;
const SHADER_INCLUDE_MODIFIED: usize = 168;
const SHADER_USE_TANGENT: usize = 121;
const SHADER_TRANSPARENT: usize = 120;
const SHADER_BIND_OUT_COLOR: usize = 122;
const SHADER_BIND_OUT_VEL: usize = 123;
const SHADER_DEPTH_ONLY: usize = 124;
const SHADER_PARTICLE: usize = 125;
const SHADER_TEXT: usize = 72;
const SHADER_BLEND_SRC: usize = 128;
const SHADER_BLEND_DST: usize = 132;
const SHADER_OG_VERSION_MAJOR: usize = 136;
const SHADER_OG_VERSION_MINOR: usize = 140;
const SHADER_NAME: usize = 8;
const SHADER_DEFINITIONS: usize = 144;
const SHADERS_SHADER_DIR_PATH: usize = 56;
const SHADER_MODIFIED: usize = 112;
const SHADER_TYPE: usize = 104;
const SHADER_FULL_NAME: usize = 40;
const SHADER_DUMP_NAME: usize = 216;
const SHADERS_COMPILE_FAILURES: usize = 4200;
const PROGRAM_UNIFORM_ADDRESS_CACHE: usize = 248;
const PROGRAM_SHADOW_DATA: usize = 120;
const PROGRAM_SHADOW_MEMBER_IDS: usize = 168;
const PAIR_SECOND: usize = 32;
const PROGRAM_UNIFORM_OFFSET_CACHE: usize = 280;
const PAIR_SECOND_2: usize = 4;
const PROGRAM_ATTRIB_ADDRESS_CACHE: usize = 312;
const PROGRAM_NAME: usize = 8;
const PROGRAM_OPTIONAL_SHADERS: usize = 112;
const PROGRAM_OWN_SHADERS: usize = 224;
const PROGRAM_UNIFORM_VALUE_CACHE: usize = 344;
const PROGRAM_TEX_UNIFORM: usize = 64;
const PROGRAM_SAMPLER_UNITS: usize = 88;
const PROGRAM_COMMON_SHADER_UNIFORMS: usize = 376;
const SHADERS_BOUND_PROGRAM: usize = 48;
const SHADERS_CREATE_PROGRAM_WARNING: usize = 4196;
const SHADERS_LEVEL_PATH: usize = 88;
const PROGRAM_SHADOW_MEMBERS: usize = 144;
const SHADOW_MEMBER_IS_BOOL: usize = 20;
const SHADOW_MEMBER_TYPE: usize = 16;
const SHADOW_MEMBER_REFUSED_LOGGED: usize = 21;
const SHADOW_MEMBER_SIZE: usize = 12;
const SHADOW_MEMBER_OFFSET: usize = 0;
const SHADOW_MEMBER_ARRAY_STRIDE: usize = 4;
const SHADOW_MEMBER_MATRIX_STRIDE: usize = 8;
const PROGRAM_SHADOW_DIRTY: usize = 200;
const PROGRAM_SHADOW_SENT_FRAME: usize = 208;
const ALLOCATION_PTR: usize = 8;
const ALLOCATION_BUFFER: usize = 0;
const PROGRAM_SHADOW_SENT_BUFFER: usize = 216;
const ALLOCATION_OFFSET: usize = 4;
const PROGRAM_SHADOW_SENT_OFFSET: usize = 220;
const PAIR_SECOND_3: usize = 32;
const MAT4_ENTRIES: usize = 0;
const VEC3_ENTRIES: usize = 0;
const UNKNOWN: u32 = 1u32;
const INCLUDE: u32 = 0u32;
const PRAGMA: u32 = 2u32;
const VERSION: u32 = 3u32;
const OG_VERSION_MAJOR: u32 = 4u32;
const OG_VERSION_MINOR: u32 = 5u32;
const BM_NORMAL: u32 = 0u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const BM_ADD: u32 = 1u32;
const BM_MULTIPLY: u32 = 2u32;
const VERTEX: u32 = 0u32;
const FRAGMENT: u32 = 1u32;
const GEOM: u32 = 2u32;
const TESS_CTRL: u32 = 3u32;
const TESS_EVAL: u32 = 4u32;
const K_MAX_SHADER_TYPES: u32 = 5u32;
const ERROR: u32 = 16u32;
const OK_CANCEL_RETRY: u32 = 0u32;
const RETRY: u32 = 0u32;
const K_GEOMETRY: u32 = 1u32;
const K_TESSELATION: u32 = 2u32;
const INFO: u32 = 4u32;
const K_VERT: u32 = 0u32;
const K_FRAG: u32 = 4u32;
const K_GEOM: u32 = 3u32;
const K_TESC: u32 = 1u32;
const K_TESE: u32 = 2u32;
const MAX_COMMON_UNIFORMS: u32 = 2u32;
const NORMAL_MATRIX: u32 = 0u32;
const MODEL_MATRIX: u32 = 1u32;
const WARNING: u32 = 8u32;
const K_FORCE: u32 = 1u32;
const FATAL: u32 = 32u32;

// Shaders::Dispose
pub(crate) unsafe extern "C" fn shaders_dispose(this: Ptr) {
    unsafe {
        if ffi::use_vulkan() {
            {
                let range2: Ptr = this.add(SHADERS_PROGRAMS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<400>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<400>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let program: Ptr = view::cursor(begin2);
                        {
                            ffi::vk_programs_destroy(
                                *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                            );
                        }
                    }
                    view::advance_cursor(begin2, 400);
                }
            }
            ffi::vector_clear(this.add(SHADERS_SHADERS));
            ffi::vector_clear_2(this.add(SHADERS_PROGRAMS));
            return;
        }
        {
            let range1: Ptr = this.add(SHADERS_PROGRAMS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<400>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<400>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let program_2: Ptr = view::cursor(begin1);
                    {
                        if *program_2.add(PROGRAM_GL_PROGRAM).cast::<u32>() != 4294967294u32 {
                            {
                                let range3: Ptr = program_2.add(PROGRAM_SHADER_IDS);
                                let mut begin3: Ptr = range3;
                                let end3: Ptr = range3.wrapping_offset((5i64 as isize) * 4);
                                while begin3 != end3 {
                                    {
                                        let shader_id: i32 = *begin3.cast::<i32>();
                                        {
                                            if shader_id >= 0i32 {
                                                gl(|gl| {
                                                    gl.DetachShader(
                                                        *program_2
                                                            .add(PROGRAM_GL_PROGRAM)
                                                            .cast::<u32>(),
                                                        *((view::elements::<248>(
                                                            this.add(SHADERS_SHADERS),
                                                        )
                                                        .get(shader_id as u64))
                                                        .add(SHADER_GL_SHADER))
                                                        .cast::<u32>(),
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    begin3 = begin3.wrapping_offset((1i32 as isize) * 4);
                                }
                            }
                            gl(|gl| {
                                gl.DeleteProgram(*program_2.add(PROGRAM_GL_PROGRAM).cast::<u32>())
                            });
                        }
                    }
                }
                view::advance_cursor(begin1, 400);
            }
        }
        {
            let range1_2: Ptr = this.add(SHADERS_SHADERS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<248>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<248>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let shader: Ptr = view::cursor(begin1_2);
                    {
                        if *shader.add(SHADER_GL_SHADER).cast::<u32>() != 4294967294u32 {
                            gl(|gl| gl.DeleteShader(*shader.add(SHADER_GL_SHADER).cast::<u32>()));
                        }
                    }
                }
                view::advance_cursor(begin1_2, 248);
            }
        }
        ffi::vector_clear(this.add(SHADERS_SHADERS));
        ffi::vector_clear_2(this.add(SHADERS_PROGRAMS));
    }
}

// (anonymous namespace)::IsCharInString
pub(crate) unsafe extern "C" fn anonymous_namespace_is_char_in_string(
    chr: i8,
    str_value: Ptr,
) -> bool {
    unsafe {
        {
            let mut i: i32 = 0i32;
            while (*(array_element::<1>(str_value, i as isize)).cast::<i8>() as i32) != (0i8 as i32)
            {
                {
                    if (chr as i32)
                        == (*(array_element::<1>(str_value, i as isize)).cast::<i8>() as i32)
                    {
                        return true;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        false
    }
}

// (anonymous namespace)::CopySubString
pub(crate) unsafe extern "C" fn anonymous_namespace_copy_sub_string(
    src_value: Ptr,
    dst_value: Ptr,
    delim: Ptr,
    max_chars: i32,
) {
    unsafe {
        let mut i: i32 = 0i32;
        while (i < max_chars)
            && !(ffi::anonymous_namespace_is_char_in_string(
                *(array_element::<1>(src_value, i as isize)).cast::<i8>(),
                delim,
            ))
        {
            *(array_element::<1>(dst_value, i as isize)).cast::<i8>() =
                *(array_element::<1>(src_value, i as isize)).cast::<i8>();
            i = i.wrapping_add(1i32);
        }
        *(array_element::<1>(dst_value, i as isize)).cast::<i8>() = 0i8;
    }
}

// (anonymous namespace)::FindCharInString
pub(crate) unsafe extern "C" fn anonymous_namespace_find_char_in_string(
    chr: i8,
    str_value: Ptr,
    max_chars: i32,
) -> i32 {
    unsafe {
        {
            let mut i: i32 = 0i32;
            while i < max_chars {
                {
                    if (*(array_element::<1>(str_value, i as isize)).cast::<i8>() as i32)
                        == (chr as i32)
                    {
                        return i;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        1i32.wrapping_neg()
    }
}

// (anonymous namespace)::ParsePreprocessorDirective

// Looks at a line of text and fills *pd with information about the preprocessor directive in that line
pub(crate) unsafe extern "C" fn anonymous_namespace_parse_preprocessor_directive(
    text: Ptr,
    line_break: i32,
    pd: Ptr,
) {
    unsafe {
        *pd.add(PREPROCESSOR_DIRECTIVE_TYPE).cast::<u32>() = UNKNOWN;
        // Copy # directive into buf e.g. get 'include' from '#include "blah"'
        let buf_size: i32 = 256i32;
        let buf_storage = std::pin::pin!(Storage::<256>::new(None));
        let buf = buf_storage.zeroed();
        {
            ffi::anonymous_namespace_copy_sub_string(
                text.wrapping_add(1),
                buf,
                c_text(c" \x09"),
                crate::math::scalar::minimum::<i32>(
                    buf_size.wrapping_sub(1i32),
                    line_break.wrapping_sub(1i32),
                ),
            );
        }
        // If #include directive, read info between "" signs
        if ffi::strcmp(buf, c_text(c"include")) == 0i32 {
            let open_quote_sign: i32 =
                ffi::anonymous_namespace_find_char_in_string(34i8, text, line_break);
            if open_quote_sign == 1i32.wrapping_neg() {
                return;
            }
            let close_quote_sign: i32 = ((ffi::anonymous_namespace_find_char_in_string(
                34i8,
                array_element::<1>(text, open_quote_sign.wrapping_add(1i32) as isize),
                line_break.wrapping_sub(open_quote_sign.wrapping_add(1i32)),
            ))
            .wrapping_add(open_quote_sign))
            .wrapping_add(1i32);
            if close_quote_sign == 1i32.wrapping_neg() {
                return;
            }
            {
                ffi::anonymous_namespace_copy_sub_string(
                    array_element::<1>(text, open_quote_sign.wrapping_add(1i32) as isize),
                    buf,
                    c_text(c""),
                    crate::math::scalar::minimum::<i32>(
                        buf_size.wrapping_sub(1i32),
                        close_quote_sign
                            .wrapping_sub(open_quote_sign)
                            .wrapping_sub(1i32),
                    ),
                );
            }
            ffi::basic_string_assign(pd.add(PREPROCESSOR_DIRECTIVE_DATA), buf);
            *pd.add(PREPROCESSOR_DIRECTIVE_TYPE).cast::<u32>() = INCLUDE;
        }
        // If #pragma directive, read proceeding non-whitespace
        if ffi::strcmp(buf, c_text(c"pragma")) == 0i32 {
            let mut first_char: i32 = ffi::strlen(c_text(c"#pragma")) as i32;
            while ffi::anonymous_namespace_is_char_in_string(
                *(array_element::<1>(text, first_char as isize)).cast::<i8>(),
                c_text(c" \x09"),
            ) && (first_char < line_break)
            {
                first_char = first_char.wrapping_add(1i32);
            }
            let mut second_char: i32 = first_char;
            while !(ffi::anonymous_namespace_is_char_in_string(
                *(array_element::<1>(text, second_char as isize)).cast::<i8>(),
                c_text(c" \x09"),
            )) && (second_char < line_break)
            {
                second_char = second_char.wrapping_add(1i32);
            }
            {
                ffi::anonymous_namespace_copy_sub_string(
                    array_element::<1>(text, first_char as isize),
                    buf,
                    c_text(c""),
                    crate::math::scalar::minimum::<i32>(
                        buf_size.wrapping_sub(1i32),
                        second_char.wrapping_sub(first_char),
                    ),
                );
            }
            ffi::basic_string_assign(pd.add(PREPROCESSOR_DIRECTIVE_DATA), buf);
            *pd.add(PREPROCESSOR_DIRECTIVE_TYPE).cast::<u32>() = PRAGMA;
        }
        if ffi::strcmp(buf, c_text(c"version")) == 0i32 {
            let mut first_char_2: i32 = ffi::strlen(c_text(c"#version")) as i32;
            while ffi::anonymous_namespace_is_char_in_string(
                *(array_element::<1>(text, first_char_2 as isize)).cast::<i8>(),
                c_text(c" \x09"),
            ) && (first_char_2 < line_break)
            {
                first_char_2 = first_char_2.wrapping_add(1i32);
            }
            let mut second_char_2: i32 = first_char_2;
            while !(ffi::anonymous_namespace_is_char_in_string(
                *(array_element::<1>(text, second_char_2 as isize)).cast::<i8>(),
                c_text(c" \x09"),
            )) && (second_char_2 < line_break)
            {
                second_char_2 = second_char_2.wrapping_add(1i32);
            }
            {
                ffi::anonymous_namespace_copy_sub_string(
                    array_element::<1>(text, first_char_2 as isize),
                    buf,
                    c_text(c""),
                    crate::math::scalar::minimum::<i32>(
                        buf_size.wrapping_sub(1i32),
                        second_char_2.wrapping_sub(first_char_2),
                    ),
                );
            }
            ffi::basic_string_assign(pd.add(PREPROCESSOR_DIRECTIVE_DATA), buf);
            *pd.add(PREPROCESSOR_DIRECTIVE_TYPE).cast::<u32>() = VERSION;
        }
        if ffi::strcmp(buf, c_text(c"og_version_major")) == 0i32 {
            let mut first_char_3: i32 = ffi::strlen(c_text(c"#og_version_major")) as i32;
            while ffi::anonymous_namespace_is_char_in_string(
                *(array_element::<1>(text, first_char_3 as isize)).cast::<i8>(),
                c_text(c" \x09"),
            ) && (first_char_3 < line_break)
            {
                first_char_3 = first_char_3.wrapping_add(1i32);
            }
            let mut second_char_3: i32 = first_char_3;
            while !(ffi::anonymous_namespace_is_char_in_string(
                *(array_element::<1>(text, second_char_3 as isize)).cast::<i8>(),
                c_text(c" \x09"),
            )) && (second_char_3 < line_break)
            {
                second_char_3 = second_char_3.wrapping_add(1i32);
            }
            {
                ffi::anonymous_namespace_copy_sub_string(
                    array_element::<1>(text, first_char_3 as isize),
                    buf,
                    c_text(c""),
                    crate::math::scalar::minimum::<i32>(
                        buf_size.wrapping_sub(1i32),
                        second_char_3.wrapping_sub(first_char_3),
                    ),
                );
            }
            ffi::basic_string_assign(pd.add(PREPROCESSOR_DIRECTIVE_DATA), buf);
            *pd.add(PREPROCESSOR_DIRECTIVE_TYPE).cast::<u32>() = OG_VERSION_MAJOR;
        }
        if ffi::strcmp(buf, c_text(c"og_version_minor")) == 0i32 {
            let mut first_char_4: i32 = ffi::strlen(c_text(c"#og_version_minor")) as i32;
            while ffi::anonymous_namespace_is_char_in_string(
                *(array_element::<1>(text, first_char_4 as isize)).cast::<i8>(),
                c_text(c" \x09"),
            ) && (first_char_4 < line_break)
            {
                first_char_4 = first_char_4.wrapping_add(1i32);
            }
            let mut second_char_4: i32 = first_char_4;
            while !(ffi::anonymous_namespace_is_char_in_string(
                *(array_element::<1>(text, second_char_4 as isize)).cast::<i8>(),
                c_text(c" \x09"),
            )) && (second_char_4 < line_break)
            {
                second_char_4 = second_char_4.wrapping_add(1i32);
            }
            {
                ffi::anonymous_namespace_copy_sub_string(
                    array_element::<1>(text, first_char_4 as isize),
                    buf,
                    c_text(c""),
                    crate::math::scalar::minimum::<i32>(
                        buf_size.wrapping_sub(1i32),
                        second_char_4.wrapping_sub(first_char_4),
                    ),
                );
            }
            ffi::basic_string_assign(pd.add(PREPROCESSOR_DIRECTIVE_DATA), buf);
            *pd.add(PREPROCESSOR_DIRECTIVE_TYPE).cast::<u32>() = OG_VERSION_MINOR;
        }
    }
}

// (anonymous namespace)::HandleInclude
pub(crate) unsafe extern "C" fn anonymous_namespace_handle_include(
    text: Ptr,
    line_start: i32,
    abs_path: Ptr,
    cursor: Ptr,
) {
    unsafe {
        ffi::basic_string_insert(text, line_start as u64, c_text(c"//"));
        {
            let place = cursor;
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(2i32);
        };
        ffi::basic_string_insert(text, *cursor.cast::<i32>() as u64, c_text(c"\x0a"));
        {
            let place = cursor;
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        let include_text_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let include_text = include_text_storage.create(|dst| {
            ffi::init_basic_string(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::text_file_read(
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, abs_path);
                }),
                include_text,
            );
        }
        ffi::basic_string_insert_2(text, *cursor.cast::<i32>() as u64, include_text);
        {
            let place = cursor;
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
        };
    }
}

// (anonymous namespace)::AddShaderDefinition
pub(crate) unsafe extern "C" fn anonymous_namespace_add_shader_definition(text: Ptr, def: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_insert_2(
                text,
                0i32 as u64,
                tmp_2.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        tmp.create(|dst| {
                            ffi::std_add(dst, c_text(c"#define "), def);
                        }),
                        c_text(c"\x0a"),
                    );
                }),
            );
        }
    }
}

// (anonymous namespace)::Preprocess
pub(crate) unsafe extern "C" fn anonymous_namespace_preprocess(
    shader: Ptr,
    type_value: u32,
    definitions: Ptr,
    shader_dir_path: Ptr,
) {
    unsafe {
        ffi::vector_clear_3(shader.add(SHADER_INCLUDE_FILES));
        ffi::vector_clear_4(shader.add(SHADER_INCLUDE_MODIFIED));
        *shader.add(SHADER_USE_TANGENT).cast::<bool>() = false;
        *shader.add(SHADER_TRANSPARENT).cast::<bool>() = false;
        *shader.add(SHADER_BIND_OUT_COLOR).cast::<bool>() = false;
        *shader.add(SHADER_BIND_OUT_VEL).cast::<bool>() = false;
        *shader.add(SHADER_DEPTH_ONLY).cast::<bool>() = false;
        *shader.add(SHADER_PARTICLE).cast::<bool>() = false;
        let mut blend_mode: u32 = BM_NORMAL;
        let text: Ptr = shader.add(SHADER_TEXT);
        let mut no_velocity_buf_defined: bool = false;
        let mut rt_reflections: bool = false;
        let mut includes_rt: bool = false;
        {
            let range1: Ptr = definitions;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let definition: Ptr = view::cursor(begin1);
                    {
                        if ffi::std_equal(definition, c_text(c"RT_REFLECTIONS")) {
                            rt_reflections = true;
                        }
                        if ffi::std_equal(definition, c_text(c"TANGENT")) {
                            *shader.add(SHADER_USE_TANGENT).cast::<bool>() = true;
                        }
                        if ffi::std_equal(definition, c_text(c"ALPHA")) {
                            *shader.add(SHADER_TRANSPARENT).cast::<bool>() = true;
                        }
                        if ffi::std_equal(definition, c_text(c"DEPTH_ONLY")) {
                            *shader.add(SHADER_DEPTH_ONLY).cast::<bool>() = true;
                        }
                        if ffi::std_equal(definition, c_text(c"PARTICLE")) {
                            *shader.add(SHADER_PARTICLE).cast::<bool>() = true;
                        }
                        if ffi::std_equal(definition, c_text(c"NO_VELOCITY_BUF")) {
                            no_velocity_buf_defined = true;
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        let mut version: i32 = 1i32.wrapping_neg();
        let mut og_version_major: i32 = 1i32.wrapping_neg();
        let mut og_version_minor: i32 = 1i32.wrapping_neg();
        let mut line_start: i32 = 0i32;
        {
            let mut cursor: i32 = 0i32;
            while (*(view::characters(text).get(cursor as u64)).cast::<i8>() as i32) != (0i8 as i32)
            {
                {
                    // Check each line one at a time
                    if ffi::anonymous_namespace_is_char_in_string(
                        *(view::characters(text).get(cursor as u64)).cast::<i8>(),
                        c_text(c"\x0a\x0d"),
                    ) {
                        // Search line for # sign
                        let mut pound_sign: i32 = 1i32.wrapping_neg();
                        {
                            let mut j: i32 = line_start;
                            'cycle_3: while j < cursor {
                                {
                                    if (*(view::characters(text).get(j as u64)).cast::<i8>() as i32)
                                        == (35i8 as i32)
                                    {
                                        pound_sign = j;
                                        break 'cycle_3;
                                    }
                                }
                                j = j.wrapping_add(1i32);
                            }
                        }
                        if pound_sign != 1i32.wrapping_neg() {
                            let pd_storage = std::pin::pin!(Storage::<40>::new(Some(
                                ffi::drop_preprocessor_directive
                            )));
                            let pd = pd_storage.create(|dst| {
                                ffi::init_preprocessor_directive(dst);
                            });
                            ffi::anonymous_namespace_parse_preprocessor_directive(
                                view::characters(text).get(pound_sign as u64),
                                cursor.wrapping_sub(pound_sign),
                                pd,
                            );
                            let mut recognized_pragma: bool = false;
                            {
                                match *pd.add(PREPROCESSOR_DIRECTIVE_TYPE).cast::<u32>() as i32 {
                                    key if key == (UNKNOWN as i32) => {}
                                    key if key == (INCLUDE as i32) => {
                                        let rel_path_storage =
                                            std::pin::pin!(Storage::<2048>::new(None));
                                        let rel_path = rel_path_storage.zeroed();
                                        let abs_path_storage =
                                            std::pin::pin!(Storage::<2048>::new(None));
                                        let abs_path = abs_path_storage.zeroed();
                                        ffi::format_string(
                                            rel_path,
                                            2048i32,
                                            c_text(c"%s%s"),
                                            view::characters(shader_dir_path).first,
                                            view::characters(pd.add(PREPROCESSOR_DIRECTIVE_DATA))
                                                .first,
                                        );
                                        if ffi::find_file_path(
                                            rel_path,
                                            abs_path,
                                            2048i32,
                                            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                                        ) == 1i32.wrapping_neg()
                                        {
                                            ffi::fatal_error(
                                                c_text(c"Error"),
                                                c_text(c"Could not find shader include file: %s"),
                                                rel_path,
                                            );
                                        }
                                        includes_rt = includes_rt
                                            || ffi::std_equal(
                                                pd.add(PREPROCESSOR_DIRECTIVE_DATA),
                                                c_text(c"rt_reflect.glsl"),
                                            );
                                        ffi::anonymous_namespace_handle_include(
                                            text,
                                            line_start,
                                            abs_path,
                                            (&raw mut cursor).cast::<u8>(),
                                        );
                                        {
                                            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::vector_push_back(
                                                shader.add(SHADER_INCLUDE_FILES),
                                                tmp_3.create(|dst| {
                                                    ffi::init_basic_string_2(dst, abs_path);
                                                }),
                                            );
                                        }
                                        {
                                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                            ffi::vector_push_back_2(
                                                shader.add(SHADER_INCLUDE_MODIFIED),
                                                tmp_4.put(ffi::get_date_modified_int64(
                                                    view::characters(
                                                        view::elements::<32>(
                                                            shader.add(SHADER_INCLUDE_FILES),
                                                        )
                                                        .back(),
                                                    )
                                                    .first,
                                                )),
                                            );
                                        }
                                    }
                                    key if key == (PRAGMA as i32) => {
                                        if ffi::std_equal(
                                            pd.add(PREPROCESSOR_DIRECTIVE_DATA),
                                            c_text(c"transparent"),
                                        ) {
                                            *shader.add(SHADER_TRANSPARENT).cast::<bool>() = true;
                                            recognized_pragma = true;
                                        } else {
                                            if ffi::std_equal(
                                                pd.add(PREPROCESSOR_DIRECTIVE_DATA),
                                                c_text(c"use_tangent"),
                                            ) {
                                                *shader.add(SHADER_USE_TANGENT).cast::<bool>() =
                                                    true;
                                                recognized_pragma = true;
                                            } else {
                                                if ffi::std_equal(
                                                    pd.add(PREPROCESSOR_DIRECTIVE_DATA),
                                                    c_text(c"blendmode_add"),
                                                ) {
                                                    blend_mode = BM_ADD;
                                                    recognized_pragma = true;
                                                } else {
                                                    if ffi::std_equal(
                                                        pd.add(PREPROCESSOR_DIRECTIVE_DATA),
                                                        c_text(c"blendmode_multiply"),
                                                    ) {
                                                        blend_mode = BM_MULTIPLY;
                                                        recognized_pragma = true;
                                                    } else {
                                                        if ffi::std_equal(
                                                            pd.add(PREPROCESSOR_DIRECTIVE_DATA),
                                                            c_text(c"bind_out_color"),
                                                        ) {
                                                            *shader
                                                                .add(SHADER_BIND_OUT_COLOR)
                                                                .cast::<bool>() = true;
                                                            recognized_pragma = true;
                                                        } else {
                                                            if ffi::std_equal(
                                                                pd.add(PREPROCESSOR_DIRECTIVE_DATA),
                                                                c_text(c"bind_out_vel"),
                                                            ) {
                                                                recognized_pragma = true;
                                                                if no_velocity_buf_defined {
                                                                    *shader
                                                                        .add(SHADER_BIND_OUT_VEL)
                                                                        .cast::<bool>() = false;
                                                                } else {
                                                                    *shader
                                                                        .add(SHADER_BIND_OUT_VEL)
                                                                        .cast::<bool>() = true;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if recognized_pragma {
                                            ffi::basic_string_insert(
                                                text,
                                                line_start as u64,
                                                c_text(c"//"),
                                            );
                                        }
                                    }
                                    key if key == (VERSION as i32)
                                        || key == (OG_VERSION_MAJOR as i32)
                                        || key == (OG_VERSION_MINOR as i32) =>
                                    {
                                        ffi::basic_string_insert(
                                            text,
                                            line_start as u64,
                                            c_text(c"//"),
                                        );
                                        cursor = cursor.wrapping_add(2i32);
                                        ffi::basic_string_insert(
                                            text,
                                            cursor as u64,
                                            c_text(c"\x0a"),
                                        );
                                        cursor = cursor.wrapping_add(1i32);
                                        {
                                            match *pd.add(PREPROCESSOR_DIRECTIVE_TYPE).cast::<u32>()
                                                as i32
                                            {
                                                key if key == (VERSION as i32) => {
                                                    version = ffi::atoi(
                                                        view::characters(
                                                            pd.add(PREPROCESSOR_DIRECTIVE_DATA),
                                                        )
                                                        .first,
                                                    );
                                                }
                                                key if key == (OG_VERSION_MAJOR as i32) => {
                                                    og_version_major = ffi::atoi(
                                                        view::characters(
                                                            pd.add(PREPROCESSOR_DIRECTIVE_DATA),
                                                        )
                                                        .first,
                                                    );
                                                }
                                                key if key == (OG_VERSION_MINOR as i32) => {
                                                    og_version_minor = ffi::atoi(
                                                        view::characters(
                                                            pd.add(PREPROCESSOR_DIRECTIVE_DATA),
                                                        )
                                                        .first,
                                                    );
                                                }
                                                _ => {}
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        line_start = cursor.wrapping_add(1i32);
                    }
                }
                cursor = cursor.wrapping_add(1i32);
            }
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::anonymous_namespace_add_shader_definition(
                text,
                tmp_6.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"GAMMA_CORRECT"));
                }),
            );
        }
        if (type_value as i32) == (VERTEX as i32) {
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_add_shader_definition(
                    text,
                    tmp_7.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"VERTEX_SHADER"));
                    }),
                );
            }
        } else {
            if (type_value as i32) == (FRAGMENT as i32) {
                {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::anonymous_namespace_add_shader_definition(
                        text,
                        tmp_8.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"FRAGMENT_SHADER"));
                        }),
                    );
                }
            } else {
                if (type_value as i32) == (GEOM as i32) {
                    {
                        let tmp_9 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::anonymous_namespace_add_shader_definition(
                            text,
                            tmp_9.create(|dst| {
                                ffi::init_basic_string_2(dst, c_text(c"GEOMETRY_SHADER"));
                            }),
                        );
                    }
                } else {
                    if (type_value as i32) == (TESS_CTRL as i32) {
                        {
                            let tmp_10 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::anonymous_namespace_add_shader_definition(
                                text,
                                tmp_10.create(|dst| {
                                    ffi::init_basic_string_2(
                                        dst,
                                        c_text(c"TESSELATION_CONTROL_SHADER"),
                                    );
                                }),
                            );
                        }
                    } else {
                        if (type_value as i32) == (TESS_EVAL as i32) {
                            {
                                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::anonymous_namespace_add_shader_definition(
                                    text,
                                    tmp_11.create(|dst| {
                                        ffi::init_basic_string_2(
                                            dst,
                                            c_text(c"TESSELATION_EVALUATOR_SHADER"),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                }
            }
        }
        {
            let range1_2: Ptr = definitions;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let definition_2: Ptr = view::cursor(begin1_2);
                    {
                        ffi::anonymous_namespace_add_shader_definition(text, definition_2);
                    }
                }
                view::advance_cursor(begin1_2, 32);
            }
        }
        // (Vulkan has both: the text as GL makes it, stage 5.5)
        if ffi::use_vulkan() || (ffi::global_gl_arb_sample_shading()) {
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_add_shader_definition(
                    text,
                    tmp_12.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"ARB_sample_shading_available"));
                    }),
                );
            }
        }
        if (ffi::use_vulkan() || (ffi::global_gl_arb_shader_texture_lod()))
            && ((type_value as i32) == (FRAGMENT as i32))
        {
            ffi::basic_string_insert(
                text,
                0i32 as u64,
                c_text(c"#extension GL_ARB_shader_texture_lod : enable\x0a"),
            );
        }
        // Overgrowth Online (RT): a fragment shader tracing reflections (rt_reflect.glsl, Vulkan):
        // GLSL 4.6 and the ray query extensions
        if ((rt_reflections && includes_rt) && ffi::use_vulkan())
            && ((type_value as i32) == (FRAGMENT as i32))
        {
            ffi::basic_string_insert(
                text,
                 0i32 as u64,
                 c_text(
                    c"#extension GL_EXT_ray_query : require\x0a#extension GL_EXT_ray_tracing_position_fetch : require\x0a#extension GL_EXT_nonuniform_qualifier : require\x0a#extension GL_EXT_buffer_reference : require\x0a#extension GL_EXT_buffer_reference_uvec2 : require\x0a"
                )
            );
            version = if version < 460i32 { 460i32 } else { version };
        }
        // This must be the last directive added to make sure that #version is at the beginning of the file
        if version == 1i32.wrapping_neg() {
            version = 130i32;
        }
        {
            static mut k_buf_size: i32 = 256i32;
            let buf_storage = std::pin::pin!(Storage::<256>::new(None));
            let buf = buf_storage.zeroed();
            ffi::format_string_2(buf, k_buf_size, c_text(c"#version %d\x0a"), version);
            ffi::basic_string_insert(text, 0i32 as u64, buf);
        }
        if (blend_mode as i32) == (BM_ADD as i32) {
            *shader.add(SHADER_BLEND_SRC).cast::<i32>() = 770i32;
            *shader.add(SHADER_BLEND_DST).cast::<i32>() = 1i32;
        } else {
            if (blend_mode as i32) == (BM_MULTIPLY as i32) {
                *shader.add(SHADER_BLEND_SRC).cast::<i32>() = 774i32;
                *shader.add(SHADER_BLEND_DST).cast::<i32>() = 771i32;
            } else {
                *shader.add(SHADER_BLEND_SRC).cast::<i32>() = 770i32;
                *shader.add(SHADER_BLEND_DST).cast::<i32>() = 771i32;
            }
        }
        *shader.add(SHADER_OG_VERSION_MAJOR).cast::<i32>() = og_version_major;
        *shader.add(SHADER_OG_VERSION_MINOR).cast::<i32>() = og_version_minor;
    }
}

// Shaders::ReloadShader
pub(crate) unsafe extern "C" fn shaders_reload_shader(this: Ptr, which: i32, type_value: u32) {
    unsafe {
        if which >= 0i32 {
            let shader: Ptr = view::elements::<248>(this.add(SHADERS_SHADERS)).get(which as u64);
            if *shader.add(SHADER_GL_SHADER).cast::<u32>() != 4294967294u32 {
                if !ffi::use_vulkan() {
                    gl(|gl| gl.DeleteShader(*shader.add(SHADER_GL_SHADER).cast::<u32>()));
                }
                *shader.add(SHADER_GL_SHADER).cast::<u32>() = 4294967294u32;
            }
            ffi::text_file_read(shader.add(SHADER_NAME), shader.add(SHADER_TEXT));
            ffi::anonymous_namespace_preprocess(
                shader,
                type_value,
                shader.add(SHADER_DEFINITIONS),
                this.add(SHADERS_SHADER_DIR_PATH),
            );
            *shader.add(SHADER_MODIFIED).cast::<i64>() =
                ffi::get_date_modified_int64(view::characters(shader.add(SHADER_NAME)).first);
        }
    }
}

// Shaders::Reload
pub(crate) unsafe extern "C" fn shaders_reload(this: Ptr, force: bool) {
    unsafe {
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<248>(this.add(SHADERS_SHADERS)).len() {
                {
                    let shader: Ptr =
                        view::elements::<248>(this.add(SHADERS_SHADERS)).get(i as u64);
                    let mut modified: bool = *shader.add(SHADER_MODIFIED).cast::<i64>()
                        != ffi::get_date_modified_int64(
                            view::characters(shader.add(SHADER_NAME)).first,
                        );
                    if !modified {
                        {
                            let mut j: u32 = 0i32 as u32;
                            'cycle_2: while (j as u64)
                                < view::elements::<32>(shader.add(SHADER_INCLUDE_FILES)).len()
                            {
                                {
                                    modified =
                                        *(view::elements::<8>(shader.add(SHADER_INCLUDE_MODIFIED))
                                            .get(j as u64))
                                        .cast::<i64>()
                                            != ffi::get_date_modified_int64(
                                                view::characters(
                                                    view::elements::<32>(
                                                        shader.add(SHADER_INCLUDE_FILES),
                                                    )
                                                    .get(j as u64),
                                                )
                                                .first,
                                            );
                                    if modified {
                                        break 'cycle_2;
                                    }
                                }
                                j = j.wrapping_add(1u32);
                            }
                        }
                    }
                    if modified || force {
                        ffi::shaders_reload_shader(
                            this,
                            i as i32,
                            *shader.add(SHADER_TYPE).cast::<u32>(),
                        );
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        let num_programs: u32 = view::elements::<400>(this.add(SHADERS_PROGRAMS)).len() as u32;
        {
            let mut i_2: u32 = 0i32 as u32;
            while i_2 < num_programs {
                {
                    let program: Ptr =
                        view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(i_2 as u64);
                    if *program.add(PROGRAM_GL_PROGRAM).cast::<u32>() != 4294967294u32 {
                        let mut unloaded: bool = false;
                        {
                            let range3: Ptr = program.add(PROGRAM_SHADER_IDS);
                            let mut begin3: Ptr = range3;
                            let end3: Ptr = range3.wrapping_offset((5i64 as isize) * 4);
                            'cycle_4: while begin3 != end3 {
                                {
                                    let shader_id: i32 = *begin3.cast::<i32>();
                                    {
                                        if (shader_id >= 0i32)
                                            && (*((view::elements::<248>(
                                                this.add(SHADERS_SHADERS),
                                            )
                                            .get(shader_id as u64))
                                            .add(SHADER_GL_SHADER))
                                            .cast::<u32>()
                                                == 4294967294u32)
                                        {
                                            unloaded = true;
                                            break 'cycle_4;
                                        }
                                    }
                                }
                                begin3 = begin3.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                        if unloaded {
                            if ffi::use_vulkan() {
                                ffi::vk_programs_destroy(
                                    *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                                );
                            } else {
                                gl(|gl| {
                                    gl.DeleteProgram(*program.add(PROGRAM_GL_PROGRAM).cast::<u32>())
                                });
                            }
                            *program.add(PROGRAM_GL_PROGRAM).cast::<u32>() = 4294967294u32;
                        }
                    }
                }
                i_2 = i_2.wrapping_add(1u32);
            }
        }
    }
}

// Shaders::returnShader

// Return the id of a shader
pub(crate) unsafe extern "C" fn shaders_return_shader(
    this: Ptr,
    path: Ptr,
    type_value: u32,
    definitions: Ptr,
) -> i32 {
    unsafe {
        let full_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let full_path = full_path_storage.create(|dst| {
            ffi::init_basic_string(dst);
        });
        ffi::basic_string_assign(full_path, path);
        {
            let range1: Ptr = definitions;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let definition: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_add_assign(
                                full_path,
                                tmp.create(|dst| {
                                    ffi::std_add(dst, c_text(c" #"), definition);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<248>(this.add(SHADERS_SHADERS)).len() {
                {
                    if ffi::std_equal_2(
                        full_path,
                        (view::elements::<248>(this.add(SHADERS_SHADERS)).get(i as u64))
                            .add(SHADER_FULL_NAME),
                    ) {
                        return i as i32;
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        static mut k_buf_size: i32 = 512i32;
        let abs_path_storage = std::pin::pin!(Storage::<512>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if ffi::find_file_path(
            path,
            abs_path,
            k_buf_size,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        ) == 1i32.wrapping_neg()
        {
            ffi::fatal_error_2(
                c_text(c"Error"),
                c_text(c"Could not find path for shader: %s"),
                path,
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<248>::new(Some(ffi::drop_shader)));
            ffi::vector_push_back_3(
                this.add(SHADERS_SHADERS),
                tmp_2.create(|dst| {
                    ffi::init_shader(dst);
                }),
            );
        }
        let shader: Ptr = view::elements::<248>(this.add(SHADERS_SHADERS)).back();
        ffi::basic_string_assign(shader.add(SHADER_NAME), abs_path);
        ffi::basic_string_assign_2(shader.add(SHADER_FULL_NAME), full_path);
        *shader.add(SHADER_GL_SHADER).cast::<u32>() = 4294967294u32;
        ffi::vector_assign(shader.add(SHADER_DEFINITIONS), definitions);
        ffi::text_file_read(shader.add(SHADER_NAME), shader.add(SHADER_TEXT));
        ffi::anonymous_namespace_preprocess(
            shader,
            type_value,
            definitions,
            this.add(SHADERS_SHADER_DIR_PATH),
        );
        *shader.add(SHADER_MODIFIED).cast::<i64>() =
            ffi::get_date_modified_int64(view::characters(shader.add(SHADER_NAME)).first);
        (view::elements::<248>(this.add(SHADERS_SHADERS)).len()).wrapping_sub(1i32 as u64) as i32
    }
}

// Shaders::createShader
pub(crate) unsafe extern "C" fn shaders_create_shader(
    this: Ptr,
    which: i32,
    type_value: u32,
) -> bool {
    unsafe {
        let shader: Ptr = view::elements::<248>(this.add(SHADERS_SHADERS)).get(which as u64);
        if *shader.add(SHADER_GL_SHADER).cast::<u32>() != 4294967294u32 {
            return true;
        }
        if ffi::use_vulkan() {
            *shader.add(SHADER_GL_SHADER).cast::<u32>() = crate::graphics::state::next_render_id();
        } else {
            if (type_value as i32) == (VERTEX as i32) {
                *shader.add(SHADER_GL_SHADER).cast::<u32>() =
                    gl(|gl| gl.CreateShader(35633i32 as u32));
            } else {
                if (type_value as i32) == (FRAGMENT as i32) {
                    *shader.add(SHADER_GL_SHADER).cast::<u32>() =
                        gl(|gl| gl.CreateShader(35632i32 as u32));
                } else {
                    if (type_value as i32) == (GEOM as i32) {
                        *shader.add(SHADER_GL_SHADER).cast::<u32>() =
                            gl(|gl| gl.CreateShader(36313i32 as u32));
                    } else {
                        if (type_value as i32) == (TESS_CTRL as i32) {
                            *shader.add(SHADER_GL_SHADER).cast::<u32>() =
                                gl(|gl| gl.CreateShader(36488i32 as u32));
                        } else {
                            if (type_value as i32) == (TESS_EVAL as i32) {
                                *shader.add(SHADER_GL_SHADER).cast::<u32>() =
                                    gl(|gl| gl.CreateShader(36487i32 as u32));
                            }
                        }
                    }
                }
            }
        }
        *shader.add(SHADER_TYPE).cast::<u32>() = type_value;
        if !ffi::use_vulkan() {
            let sources_storage = std::pin::pin!(Storage::<8>::new(None));
            let sources = sources_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<Ptr>() = view::characters(shader.add(SHADER_TEXT)).first;
                };
            });
            gl(|gl| {
                gl.ShaderSource(
                    *shader.add(SHADER_GL_SHADER).cast::<u32>(),
                    1i32,
                    sources.cast(),
                    std::ptr::null(),
                )
            });
            gl(|gl| gl.CompileShader(*shader.add(SHADER_GL_SHADER).cast::<u32>()));
        }
        // Output shader source to file
        if crate::internal::config::lookup::boolean("shader_debug") {
            let mut last_slash: u64 = ffi::basic_string_rfind(shader.add(SHADER_FULL_NAME), 47i8);
            if last_slash == 18446744073709551615u64 {
                last_slash = ffi::basic_string_rfind(shader.add(SHADER_FULL_NAME), 92i8);
            }
            let hashpos: u64 = ffi::basic_string_find(shader.add(SHADER_FULL_NAME), 35i8);
            let shader_name_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let shader_name = shader_name_storage.create(|dst| {
                ffi::init_basic_string(dst);
            });
            if hashpos != 18446744073709551615u64 {
                // If shader string contains '#' move type identifier to end
                let hashlen: i32 = (view::characters(shader.add(SHADER_FULL_NAME)).len())
                    .wrapping_sub(hashpos) as i32;
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign_3(
                        shader_name,
                        tmp_2.create(|dst| {
                            ffi::basic_string_substr(
                                dst,
                                shader.add(SHADER_FULL_NAME),
                                last_slash.wrapping_add(1i32 as u64),
                                (((view::characters(shader.add(SHADER_FULL_NAME)).len())
                                    .wrapping_sub(last_slash))
                                .wrapping_sub(7i32 as u64))
                                .wrapping_sub(hashlen as u64),
                            );
                        }),
                    );
                }
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_add_assign(
                        shader_name,
                        tmp_3.create(|dst| {
                            ffi::basic_string_substr(
                                dst,
                                shader.add(SHADER_FULL_NAME),
                                hashpos,
                                hashlen as u64,
                            );
                        }),
                    );
                }
                {
                    match *shader.add(SHADER_TYPE).cast::<u32>() as i32 {
                        key if key == (VERTEX as i32) => {
                            ffi::basic_string_add_assign_2(shader_name, c_text(c".vert"));
                        }
                        key if key == (FRAGMENT as i32) => {
                            ffi::basic_string_add_assign_2(shader_name, c_text(c".frag"));
                        }
                        key if key == (GEOM as i32) => {
                            ffi::basic_string_add_assign_2(shader_name, c_text(c".geom"));
                        }
                        key if key == (TESS_EVAL as i32) => {
                            ffi::basic_string_add_assign_2(shader_name, c_text(c".tess_eval"));
                        }
                        key if key == (TESS_CTRL as i32) => {
                            ffi::basic_string_add_assign_2(shader_name, c_text(c".tess_ctrl"));
                        }
                        key if key == (K_MAX_SHADER_TYPES as i32) => {
                            crate::logging::Line::new(ERROR, b"__", b"shaders.cpp", 563)
                                .bytes(b"Invalid enum value")
                                .newline();
                        }
                        _ => {}
                    }
                }
            } else {
                // Otherwise just remove directory from full name
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign_3(
                        shader_name,
                        tmp_5.create(|dst| {
                            ffi::basic_string_substr(
                                dst,
                                shader.add(SHADER_FULL_NAME),
                                last_slash.wrapping_add(1i32 as u64),
                                ((view::characters(shader.add(SHADER_FULL_NAME)).len())
                                    .wrapping_sub(last_slash))
                                .wrapping_sub(1i32 as u64),
                            );
                        }),
                    );
                }
            }
            let buf_storage = std::pin::pin!(Storage::<2048>::new(None));
            let buf = buf_storage.zeroed();
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string(
                    buf,
                    2048i32,
                    c_text(c"%sData/CompiledShaders/%s"),
                    view::characters(tmp_6.create(|dst| {
                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                    }))
                    .first,
                    view::characters(shader_name).first,
                );
            }
            ffi::basic_string_assign_2(shader.add(SHADER_DUMP_NAME), shader_name);
            let file: Ptr = ffi::my_fopen(buf, c_text(c"w"));
            if !file.is_null() {
                ffi::fwrite(
                    view::characters(shader.add(SHADER_TEXT)).first,
                    1u64,
                    view::characters(shader.add(SHADER_TEXT)).len(),
                    file,
                );
                ffi::fclose(file);
            }
        }
        let mut status: i32 = 0i32;
        if ffi::use_vulkan() {
            status = 1i32;
        } else {
            gl(|gl| {
                gl.GetShaderiv(
                    *shader.add(SHADER_GL_SHADER).cast::<u32>(),
                    35713i32 as u32,
                    (&raw mut status).cast(),
                )
            });
        }
        if !(status != 0i32) {
            let mut len: i32 = 0i32;
            let buffer_storage = std::pin::pin!(Storage::<1025>::new(None));
            let buffer = buffer_storage.create(|dst| {
                {
                    zero_bytes(dst, 1025);
                    *dst.add(0).cast::<i8>() = 0i32 as i8;
                };
            });
            gl(|gl| {
                gl.GetShaderInfoLog(
                    *shader.add(SHADER_GL_SHADER).cast::<u32>(),
                    1024i32,
                    (&raw mut len).cast(),
                    buffer.cast(),
                )
            });
            if len != 0i32 {
                let errorbuffer_storage = std::pin::pin!(Storage::<512>::new(None));
                let errorbuffer = errorbuffer_storage.zeroed();
                let mut last_slash_2: i32 = 0i32;
                {
                    let mut i: i32 = 0i32;
                    let len_2: i32 = view::characters(shader.add(SHADER_FULL_NAME)).len() as i32;
                    while i < len_2 {
                        {
                            let chr: i8 = *(view::characters(shader.add(SHADER_FULL_NAME))
                                .get(i as u64))
                            .cast::<i8>();
                            if ((chr as i32) == (47i8 as i32)) || ((chr as i32) == (92i8 as i32)) {
                                last_slash_2 = i.wrapping_add(1i32);
                            }
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
                ffi::format_string_3(
                    errorbuffer,
                    512i32,
                    c_text(c"Error(s) in %s"),
                    array_element::<1>(
                        view::characters(shader.add(SHADER_FULL_NAME)).first,
                        last_slash_2 as isize,
                    ),
                );
                if (status == 0i32) || crate::internal::config::lookup::boolean("shader_debug") {
                    let k_buf_size: i32 = 2048i32;
                    let err_buf_storage = std::pin::pin!(Storage::<2048>::new(None));
                    let err_buf = err_buf_storage.zeroed();
                    ffi::format_string_4(
                        err_buf,
                        k_buf_size,
                        c_text(c"%s\x0a%s"),
                        array_element::<1>(
                            view::characters(shader.add(SHADER_FULL_NAME)).first,
                            last_slash_2 as isize,
                        ),
                        buffer,
                    );
                    // fatal error or shader debugging requested, show to user
                    let response: u32 = ffi::display_error(errorbuffer, err_buf, OK_CANCEL_RETRY);
                    if (response as i32) == (RETRY as i32) {
                        ffi::shaders_reload_shader(this, which, type_value);
                        return ffi::shaders_create_shader(this, which, type_value);
                    }
                } else {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"shaders.cpp", 612)
                            .c_string(errorbuffer)
                            .bytes(b" ")
                            .c_string(buffer)
                            .newline();
                    }
                }
            }
            {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back(
                    this.add(SHADERS_COMPILE_FAILURES),
                    tmp_10.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_9.create(|dst| {
                                ffi::std_add_3(dst, shader.add(SHADER_FULL_NAME), c_text(c": "));
                            }),
                            buffer,
                        );
                    }),
                );
            }
            if (((type_value as i32) == (GEOM as i32))
                || ((type_value as i32) == (TESS_EVAL as i32)))
                || ((type_value as i32) == (TESS_CTRL as i32))
            {
                gl(|gl| gl.DeleteShader(*shader.add(SHADER_GL_SHADER).cast::<u32>()));
                *shader.add(SHADER_GL_SHADER).cast::<u32>() = 4294967294u32;
                return false;
            }
        }
        true
    }
}

// Shaders::returnShaderVariable

// Return the id of a shader variable
pub(crate) unsafe extern "C" fn shaders_return_shader_variable(
    this: Ptr,
    name: Ptr,
    which: i32,
) -> i32 {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::sherwood_v3_table_find(
                dst,
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                    .add(PROGRAM_UNIFORM_ADDRESS_CACHE),
                name,
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_equal(
                iter,
                tmp.create(|dst| {
                    ffi::sherwood_v3_table_end(
                        dst,
                        (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                            .add(PROGRAM_UNIFORM_ADDRESS_CACHE),
                    );
                }),
            )
        } {
            let mut addr_value: i32 = if ffi::use_vulkan() {
                1i32.wrapping_neg()
            } else {
                gl(|gl| {
                    gl.GetUniformLocation(
                        *((view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                            .add(PROGRAM_GL_PROGRAM))
                        .cast::<u32>(),
                        (view::characters(name).first).cast(),
                    )
                })
            };
            if (addr_value == 1i32.wrapping_neg())
                && !(view::elements::<1>(
                    (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                        .add(PROGRAM_SHADOW_DATA),
                )
                .is_empty())
            {
                // Overgrowth Online (GL 4.6 stage 3.4): a member of the default block
                let member_storage = std::pin::pin!(Storage::<8>::new(None));
                let member = member_storage.create(|dst| {
                    ffi::sherwood_v3_table_find(
                        dst,
                        (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                            .add(PROGRAM_SHADOW_MEMBER_IDS),
                        name,
                    );
                });
                if {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::ska_detailv3_different(
                        member,
                        tmp_2.create(|dst| {
                            ffi::sherwood_v3_table_end(
                                dst,
                                (view::elements::<400>(this.add(SHADERS_PROGRAMS))
                                    .get(which as u64))
                                .add(PROGRAM_SHADOW_MEMBER_IDS),
                            );
                        }),
                    )
                } {
                    addr_value = 1073741824i32.wrapping_add(
                        *ffi::templated_iterator_get(member)
                            .add(PAIR_SECOND)
                            .cast::<i32>(),
                    );
                }
            }
            *(ffi::flat_hash_map_at(
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                    .add(PROGRAM_UNIFORM_ADDRESS_CACHE),
                name,
            ))
            .cast::<i32>() = addr_value;
            addr_value
        } else {
            *ffi::templated_iterator_get(iter)
                .add(PAIR_SECOND)
                .cast::<i32>()
        }
    }
}

// Shaders::returnShaderVariableIndex
pub(crate) unsafe extern "C" fn shaders_return_shader_variable_index(
    this: Ptr,
    name: Ptr,
    program_id: i32,
) -> i32 {
    unsafe {
        let key_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let key_value = key_value_storage.create(|dst| {
            ffi::std_add(dst, c_text(c"#index "), name);
        });
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::sherwood_v3_table_find(
                dst,
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(program_id as u64))
                    .add(PROGRAM_UNIFORM_ADDRESS_CACHE),
                key_value,
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_equal(
                iter,
                tmp.create(|dst| {
                    ffi::sherwood_v3_table_end(
                        dst,
                        (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(program_id as u64))
                            .add(PROGRAM_UNIFORM_ADDRESS_CACHE),
                    );
                }),
            )
        } {
            let mut index: u32 = 4294967295u32;
            let mut name_cstr: Ptr = view::characters(name).first;
            if ffi::use_vulkan() {
                let m: i32 = ffi::vk_programs_member_index(
                    *((view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(program_id as u64))
                        .add(PROGRAM_GL_PROGRAM))
                    .cast::<u32>(),
                    name,
                );
                index = if m < 0i32 { 4294967295u32 } else { m as u32 };
            } else {
                gl(|gl| {
                    gl.GetUniformIndices(
                        *((view::elements::<400>(this.add(SHADERS_PROGRAMS))
                            .get(program_id as u64))
                        .add(PROGRAM_GL_PROGRAM))
                        .cast::<u32>(),
                        1i32,
                        (&raw mut name_cstr).cast(),
                        (&raw mut index).cast(),
                    )
                });
            }
            *(ffi::flat_hash_map_at(
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(program_id as u64))
                    .add(PROGRAM_UNIFORM_ADDRESS_CACHE),
                key_value,
            ))
            .cast::<i32>() = index as i32;
            index as i32
        } else {
            *ffi::templated_iterator_get(iter)
                .add(PAIR_SECOND)
                .cast::<i32>()
        }
    }
}

// Shaders::returnShaderVariableOffset
pub(crate) unsafe extern "C" fn shaders_return_shader_variable_offset(
    this: Ptr,
    mut uniform_index: i32,
    program_id: i32,
) -> i32 {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::sherwood_v3_table_find_2(
                dst,
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(program_id as u64))
                    .add(PROGRAM_UNIFORM_OFFSET_CACHE),
                (&raw mut uniform_index).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_equal_2(
                iter,
                tmp.create(|dst| {
                    ffi::sherwood_v3_table_end_2(
                        dst,
                        (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(program_id as u64))
                            .add(PROGRAM_UNIFORM_OFFSET_CACHE),
                    );
                }),
            )
        } {
            let mut index: u32 = uniform_index as u32;
            let mut offset: i32 = 1i32.wrapping_neg();
            if ffi::use_vulkan() {
                offset = ffi::vk_programs_member_offset(
                    *((view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(program_id as u64))
                        .add(PROGRAM_GL_PROGRAM))
                    .cast::<u32>(),
                    index as i32,
                );
            } else {
                gl(|gl| {
                    gl.GetActiveUniformsiv(
                        *((view::elements::<400>(this.add(SHADERS_PROGRAMS))
                            .get(program_id as u64))
                        .add(PROGRAM_GL_PROGRAM))
                        .cast::<u32>(),
                        1i32,
                        (&raw mut index).cast(),
                        35387i32 as u32,
                        (&raw mut offset).cast(),
                    )
                });
            }
            *(ffi::flat_hash_map_at_2(
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(program_id as u64))
                    .add(PROGRAM_UNIFORM_OFFSET_CACHE),
                (&raw mut uniform_index).cast::<u8>(),
            ))
            .cast::<i32>() = offset;
            offset
        } else {
            *ffi::templated_iterator_get_2(iter)
                .add(PAIR_SECOND_2)
                .cast::<i32>()
        }
    }
}

// Shaders::returnShaderBlockSize
pub(crate) unsafe extern "C" fn shaders_return_shader_block_size(
    this: Ptr,
    block_index: i32,
    program_id: i32,
) -> i32 {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            iter_storage.create(|dst| {
                ffi::sherwood_v3_table_find_2(
                    dst,
                    (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(program_id as u64))
                        .add(PROGRAM_UNIFORM_OFFSET_CACHE),
                    tmp.put(block_index.wrapping_neg().wrapping_sub(1i32)),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_equal_2(
                iter,
                tmp_2.create(|dst| {
                    ffi::sherwood_v3_table_end_2(
                        dst,
                        (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(program_id as u64))
                            .add(PROGRAM_UNIFORM_OFFSET_CACHE),
                    );
                }),
            )
        } {
            let mut block_size: i32 = 0i32;
            if ffi::use_vulkan() {
                block_size = ffi::vk_programs_block_size(
                    *((view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(program_id as u64))
                        .add(PROGRAM_GL_PROGRAM))
                    .cast::<u32>(),
                    block_index,
                );
            } else {
                gl(|gl| {
                    gl.GetActiveUniformBlockiv(
                        *((view::elements::<400>(this.add(SHADERS_PROGRAMS))
                            .get(program_id as u64))
                        .add(PROGRAM_GL_PROGRAM))
                        .cast::<u32>(),
                        block_index as u32,
                        35392i32 as u32,
                        (&raw mut block_size).cast(),
                    )
                });
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                *(ffi::flat_hash_map_at_3(
                    (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(program_id as u64))
                        .add(PROGRAM_UNIFORM_OFFSET_CACHE),
                    tmp_3.put(block_index.wrapping_neg().wrapping_sub(1i32)),
                ))
                .cast::<i32>() = block_size;
            }
            block_size
        } else {
            *ffi::templated_iterator_get_2(iter)
                .add(PAIR_SECOND_2)
                .cast::<i32>()
        }
    }
}

// Shaders::returnShaderAttrib
pub(crate) unsafe extern "C" fn shaders_return_shader_attrib(
    this: Ptr,
    name: Ptr,
    which: i32,
) -> i32 {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::sherwood_v3_table_find(
                dst,
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                    .add(PROGRAM_ATTRIB_ADDRESS_CACHE),
                name,
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_equal(
                iter,
                tmp.create(|dst| {
                    ffi::sherwood_v3_table_end(
                        dst,
                        (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                            .add(PROGRAM_ATTRIB_ADDRESS_CACHE),
                    );
                }),
            )
        } {
            let addr_value: i32 = if ffi::use_vulkan() {
                1i32.wrapping_neg()
            } else {
                gl(|gl| {
                    gl.GetAttribLocation(
                        *((view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                            .add(PROGRAM_GL_PROGRAM))
                        .cast::<u32>(),
                        (view::characters(name).first).cast(),
                    )
                })
            };
            *(ffi::flat_hash_map_at(
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                    .add(PROGRAM_ATTRIB_ADDRESS_CACHE),
                name,
            ))
            .cast::<i32>() = addr_value;
            addr_value
        } else {
            *ffi::templated_iterator_get(iter)
                .add(PAIR_SECOND)
                .cast::<i32>()
        }
    }
}

// Shaders::ProgramSourcesExist
pub(crate) unsafe extern "C" fn shaders_program_sources_exist(this: Ptr, name: Ptr) -> bool {
    unsafe {
        let short_name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let short_name = short_name_storage.create(|dst| {
            ffi::basic_string_substr(dst, name, 0i32 as u64, ffi::basic_string_find(name, 32i8));
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::file_exists(
                view::characters(tmp.create(|dst| {
                    ffi::get_shader_path(
                        dst,
                        short_name,
                        this.add(SHADERS_SHADER_DIR_PATH),
                        VERTEX,
                    );
                }))
                .first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            ) && ffi::file_exists(
                view::characters(tmp_2.create(|dst| {
                    ffi::get_shader_path(
                        dst,
                        short_name,
                        this.add(SHADERS_SHADER_DIR_PATH),
                        FRAGMENT,
                    );
                }))
                .first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            )
        }
    }
}

// Shaders::returnProgram
pub(crate) unsafe extern "C" fn shaders_return_program(
    this: Ptr,
    name: Ptr,
    optional_shaders: u32,
) -> i32 {
    unsafe {
        let short_name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let short_name = short_name_storage.create(|dst| {
            ffi::init_basic_string(dst);
        });
        if ffi::basic_string_find(name, 32i8) != 18446744073709551615u64 {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_3(
                    short_name,
                    tmp.create(|dst| {
                        ffi::basic_string_substr(
                            dst,
                            name,
                            0i32 as u64,
                            ffi::basic_string_find(name, 32i8),
                        );
                    }),
                );
            }
        } else {
            ffi::basic_string_assign_2(short_name, name);
        }
        let num_programs: u32 = view::elements::<400>(this.add(SHADERS_PROGRAMS)).len() as u32;
        {
            let mut i: u32 = 0i32 as u32;
            while i < num_programs {
                {
                    if ffi::std_equal_2(
                        name,
                        (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(i as u64))
                            .add(PROGRAM_NAME),
                    ) {
                        return i as i32;
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        let _p736 = crate::graphics::frame_timers::zone(c"Assemble shader program");
        {
            let tmp_2 = std::pin::pin!(Storage::<400>::new(Some(ffi::drop_program)));
            ffi::vector_push_back_4(
                this.add(SHADERS_PROGRAMS),
                tmp_2.create(|dst| {
                    ffi::init_program(dst);
                }),
            );
        }
        let program: Ptr = view::elements::<400>(this.add(SHADERS_PROGRAMS)).back();
        ffi::basic_string_assign_2(program.add(PROGRAM_NAME), name);
        *program.add(PROGRAM_GL_PROGRAM).cast::<u32>() = 4294967294u32;
        *program.add(PROGRAM_OPTIONAL_SHADERS).cast::<i32>() = optional_shaders as i32;
        if crate::internal::config::lookup::boolean("shader_manifest") {
            let path_storage = std::pin::pin!(Storage::<2048>::new(None));
            let path = path_storage.zeroed();
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_3(
                    path,
                    2048i32,
                    c_text(c"%sData/shader_manifest.txt"),
                    view::characters(tmp_4.create(|dst| {
                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                    }))
                    .first,
                );
            }
            let file: Ptr = ffi::my_fopen(path, c_text(c"a"));
            if !file.is_null() {
                ffi::fprintf(
                    file,
                    c_text(c"%d\x09%s\x0a"),
                    optional_shaders as i32,
                    view::characters(name).first,
                );
                ffi::fclose(file);
            }
        }
        let definitions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let definitions = definitions_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        let name_len: u64 = view::characters(name).len().wrapping_add(1i32 as u64);
        let mut def_start: i32 = 1i32.wrapping_neg();
        let min_definition_length: i32 = 3i32;
        {
            let mut i_2: u64 = 0i32 as u64;
            while i_2 < name_len {
                {
                    {
                        match *view::characters(name).get(i_2).cast::<i8>() as i32 {
                            key if key == (35i8 as i32) => {
                                def_start = i_2.wrapping_add(1i32 as u64) as i32;
                            }
                            key if key == (32i8 as i32) || key == (0i8 as i32) => {
                                if (def_start != 1i32.wrapping_neg())
                                    && (def_start
                                        < (i_2 as i32)
                                            .wrapping_sub(min_definition_length.wrapping_sub(1i32)))
                                {
                                    {
                                        let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::vector_push_back(
                                            definitions,
                                            tmp_5.create(|dst| {
                                                ffi::init_basic_string_3(
                                                    dst,
                                                    view::characters(name).get(def_start as u64),
                                                    i_2.wrapping_sub(def_start as u64),
                                                );
                                            }),
                                        );
                                    }
                                }
                                def_start = 1i32.wrapping_neg();
                            }
                            _ => {}
                        }
                    }
                }
                i_2 = i_2.wrapping_add(1u64);
            }
        }
        let vertex_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let vertex_path = vertex_path_storage.create(|dst| {
            ffi::get_shader_path(dst, short_name, this.add(SHADERS_SHADER_DIR_PATH), VERTEX);
        });
        let fragment_path_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let fragment_path = fragment_path_storage.create(|dst| {
            ffi::get_shader_path(dst, short_name, this.add(SHADERS_SHADER_DIR_PATH), FRAGMENT);
        });
        let geom_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let geom_path = geom_path_storage.create(|dst| {
            ffi::get_shader_path(dst, short_name, this.add(SHADERS_SHADER_DIR_PATH), GEOM);
        });
        let tess_eval_path_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let tess_eval_path = tess_eval_path_storage.create(|dst| {
            ffi::get_shader_path(
                dst,
                short_name,
                this.add(SHADERS_SHADER_DIR_PATH),
                TESS_EVAL,
            );
        });
        let tess_ctrl_path_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let tess_ctrl_path = tess_ctrl_path_storage.create(|dst| {
            ffi::get_shader_path(
                dst,
                short_name,
                this.add(SHADERS_SHADER_DIR_PATH),
                TESS_CTRL,
            );
        });
        if (((optional_shaders as i32) & (K_GEOMETRY as i32)) != 0i32)
            && ffi::file_exists(
                view::characters(geom_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            )
        {
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back(
                    definitions,
                    tmp_6.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"HAS_GEOM"));
                    }),
                );
            }
        }
        if ((optional_shaders as i32) & (K_TESSELATION as i32)) != 0i32 {
            if ffi::file_exists(
                view::characters(tess_eval_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            ) {
                {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::vector_push_back(
                        definitions,
                        tmp_7.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"HAS_TESS_EVAL"));
                        }),
                    );
                }
            }
            if ffi::file_exists(
                view::characters(tess_ctrl_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            ) {
                {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::vector_push_back(
                        definitions,
                        tmp_8.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"HAS_TESS_CTRL"));
                        }),
                    );
                }
            }
        }
        {
            let range1: Ptr = program.add(PROGRAM_SHADER_IDS);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((5i64 as isize) * 4);
            while begin1 != end1 {
                {
                    let shader_id: Ptr = begin1;
                    {
                        *shader_id.cast::<i32>() = -1i32;
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
        *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), VERTEX as isize)).cast::<i32>() =
            ffi::shaders_return_shader(
                this,
                view::characters(vertex_path).first,
                VERTEX,
                definitions,
            );
        *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), FRAGMENT as isize)).cast::<i32>() =
            ffi::shaders_return_shader(
                this,
                view::characters(fragment_path).first,
                FRAGMENT,
                definitions,
            );
        if (((optional_shaders as i32) & (K_GEOMETRY as i32)) != 0i32)
            && ffi::file_exists(
                view::characters(geom_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            )
        {
            *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), GEOM as isize)).cast::<i32>() =
                ffi::shaders_return_shader(
                    this,
                    view::characters(geom_path).first,
                    GEOM,
                    definitions,
                );
        }
        if ((optional_shaders as i32) & (K_TESSELATION as i32)) != 0i32 {
            if ffi::file_exists(
                view::characters(tess_eval_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            ) {
                *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), TESS_EVAL as isize))
                    .cast::<i32>() = ffi::shaders_return_shader(
                    this,
                    view::characters(tess_eval_path).first,
                    TESS_EVAL,
                    definitions,
                );
            }
            if ffi::file_exists(
                view::characters(tess_ctrl_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            ) {
                *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), TESS_CTRL as isize))
                    .cast::<i32>() = ffi::shaders_return_shader(
                    this,
                    view::characters(tess_ctrl_path).first,
                    TESS_CTRL,
                    definitions,
                );
            }
        }
        (view::elements::<400>(this.add(SHADERS_PROGRAMS)).len()).wrapping_sub(1i32 as u64) as i32
    }
}

// Shaders::IsProgramTransparent
pub(crate) unsafe extern "C" fn shaders_is_program_transparent(
    this: Ptr,
    which_program: i32,
) -> bool {
    unsafe {
        *((view::elements::<248>(this.add(SHADERS_SHADERS)).get(
            *(array_element::<4>(
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which_program as u64))
                    .add(PROGRAM_SHADER_IDS),
                FRAGMENT as isize,
            ))
            .cast::<i32>() as u64,
        ))
        .add(SHADER_TRANSPARENT))
        .cast::<bool>()
    }
}

// Shaders::GetProgramOvergrowthVersion
pub(crate) unsafe extern "C" fn shaders_get_program_overgrowth_version(
    this: Ptr,
    which_program: i32,
    vertex_version_major: Ptr,
    vertex_version_minor: Ptr,
    fragment_version_major: Ptr,
    fragment_version_minor: Ptr,
) {
    unsafe {
        let vertex_shader: Ptr = view::elements::<248>(this.add(SHADERS_SHADERS)).get(
            *(array_element::<4>(
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which_program as u64))
                    .add(PROGRAM_SHADER_IDS),
                VERTEX as isize,
            ))
            .cast::<i32>() as u64,
        );
        *vertex_version_major.cast::<i32>() =
            *vertex_shader.add(SHADER_OG_VERSION_MAJOR).cast::<i32>();
        *vertex_version_minor.cast::<i32>() =
            *vertex_shader.add(SHADER_OG_VERSION_MINOR).cast::<i32>();
        let fragment_shader: Ptr = view::elements::<248>(this.add(SHADERS_SHADERS)).get(
            *(array_element::<4>(
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which_program as u64))
                    .add(PROGRAM_SHADER_IDS),
                FRAGMENT as isize,
            ))
            .cast::<i32>() as u64,
        );
        *fragment_version_major.cast::<i32>() =
            *fragment_shader.add(SHADER_OG_VERSION_MAJOR).cast::<i32>();
        *fragment_version_minor.cast::<i32>() =
            *fragment_shader.add(SHADER_OG_VERSION_MINOR).cast::<i32>();
    }
}

// Shaders::createProgram
pub(crate) unsafe extern "C" fn shaders_create_program(this: Ptr, which_program: i32) {
    unsafe {
        let _p842 = crate::graphics::frame_timers::zone(c"Shaders::createProgram");
        let program: Ptr =
            view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which_program as u64);
        if *program.add(PROGRAM_GL_PROGRAM).cast::<u32>() != 4294967294u32 {
            return;
        }
        *program.add(PROGRAM_GL_PROGRAM).cast::<u32>() = if ffi::use_vulkan() {
            crate::graphics::state::next_render_id()
        } else {
            gl(|gl| gl.CreateProgram())
        };
        let vulkan_dir_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let vulkan_dir = vulkan_dir_storage.create(|dst| {
            vulkan_glsl_dir(dst, program);
        });
        if !view::characters(vulkan_dir).is_empty() {
            // The Vulkan backend consumes the packaged stages itself. The GL
            // compatibility path compiles just the stages that exist on disk.
            if !ffi::use_vulkan() {
                for (stage, kind) in STAGES {
                    let Some(mut bytes) = stage_bytes(crate::text::bytes(vulkan_dir), stage) else {
                        continue;
                    };
                    bytes.push(0);
                    let mut shader: u32 = gl(|gl| gl.CreateShader(kind));
                    let mut source: Ptr = bytes.as_mut_ptr();
                    gl(|gl| {
                        gl.ShaderSource(shader, 1i32, (&raw mut source).cast(), std::ptr::null())
                    });
                    gl(|gl| gl.CompileShader(shader));
                    let mut ok: i32 = 0i32;
                    gl(|gl| gl.GetShaderiv(shader, 35713i32 as u32, (&raw mut ok).cast()));
                    if !(ok != 0i32) {
                        let log_storage = std::pin::pin!(Storage::<1025>::new(None));
                        let log = log_storage.create(|dst| {
                            {
                                zero_bytes(dst, 1025);
                                *dst.add(0).cast::<i8>() = 0i32 as i8;
                            };
                        });
                        gl(|gl| {
                            gl.GetShaderInfoLog(shader, 1024i32, std::ptr::null_mut(), log.cast())
                        });
                        {
                            crate::logging::Line::new(ERROR, b"__", b"shaders.cpp", 871)
                                .bytes(b"Vulkan-built ")
                                .c_string(c_text(stage))
                                .bytes(b" of ")
                                .text(program.add(PROGRAM_NAME))
                                .bytes(b": ")
                                .c_string(log)
                                .newline();
                        }
                        {
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_8 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_9 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::vector_push_back(
                                this.add(SHADERS_COMPILE_FAILURES),
                                tmp_9.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        tmp_8.create(|dst| {
                                            ffi::std_add_2(
                                                dst,
                                                tmp_7.create(|dst| {
                                                    ffi::std_add_2(
                                                        dst,
                                                        tmp_6.create(|dst| {
                                                            ffi::std_add_3(
                                                                dst,
                                                                vulkan_dir,
                                                                c_text(c"/"),
                                                            );
                                                        }),
                                                        c_text(stage),
                                                    );
                                                }),
                                                c_text(c": "),
                                            );
                                        }),
                                        log,
                                    );
                                }),
                            );
                        }
                    }
                    gl(|gl| {
                        gl.AttachShader(*program.add(PROGRAM_GL_PROGRAM).cast::<u32>(), shader)
                    });
                    ffi::vector_push_back_5(
                        program.add(PROGRAM_OWN_SHADERS),
                        (&raw mut shader).cast::<u8>(),
                    );
                }
            }
        } else {
            ffi::shaders_create_shader(
                this,
                *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), VERTEX as isize))
                    .cast::<i32>(),
                VERTEX,
            );
            {
                let mut i: i32 = GEOM as i32;
                while i < (K_MAX_SHADER_TYPES as i32) {
                    {
                        if *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), i as isize))
                            .cast::<i32>()
                            >= 0i32
                        {
                            let success: bool = ffi::shaders_create_shader(
                                this,
                                *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), i as isize))
                                    .cast::<i32>(),
                                i as u32,
                            );
                            // FIXME: this is a really bad hack
                            if !success {
                                *(array_element::<4>(
                                    program.add(PROGRAM_SHADER_IDS),
                                    i as isize,
                                ))
                                .cast::<i32>() = -1i32;
                            }
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            ffi::shaders_create_shader(
                this,
                *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), FRAGMENT as isize))
                    .cast::<i32>(),
                FRAGMENT,
            );
            let frag_shader: Ptr = view::elements::<248>(this.add(SHADERS_SHADERS)).get(
                *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), FRAGMENT as isize))
                    .cast::<i32>() as u64,
            );
            if (*frag_shader.add(SHADER_DEPTH_ONLY).cast::<bool>() as i32) == (false as i32) {
                if *frag_shader.add(SHADER_BIND_OUT_COLOR).cast::<bool>() {
                    if !ffi::use_vulkan() {
                        gl(|gl| {
                            gl.BindFragDataLocation(
                                *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                                0i32 as u32,
                                (c_text(c"out_color")).cast(),
                            )
                        });
                    }
                    {
                        crate::logging::Line::new(INFO, b"__", b"shaders.cpp", 904)
                            .bytes(b"Binding out color for ")
                            .text(frag_shader.add(SHADER_NAME))
                            .newline();
                    }
                }
                if (*frag_shader.add(SHADER_PARTICLE).cast::<bool>() as i32) == (false as i32) {
                    if *frag_shader.add(SHADER_BIND_OUT_VEL).cast::<bool>() {
                        if !ffi::use_vulkan() {
                            gl(|gl| {
                                gl.BindFragDataLocation(
                                    *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                                    1i32 as u32,
                                    (c_text(c"out_vel")).cast(),
                                )
                            });
                            gl(|gl| {
                                gl.BindFragDataLocation(
                                    *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                                    2i32 as u32,
                                    (c_text(c"out_mv")).cast(),
                                )
                            });
                        }
                        {
                            crate::logging::Line::new(INFO, b"__", b"shaders.cpp", 914)
                                .bytes(b"Binding out vel for ")
                                .text(frag_shader.add(SHADER_NAME))
                                .newline();
                        }
                    }
                }
            }
            if !ffi::use_vulkan() {
                gl(|gl| {
                    gl.AttachShader(
                        *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                        *((view::elements::<248>(this.add(SHADERS_SHADERS)).get(
                            *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), VERTEX as isize))
                                .cast::<i32>() as u64,
                        ))
                        .add(SHADER_GL_SHADER))
                        .cast::<u32>(),
                    )
                });
                {
                    let mut i_2: i32 = GEOM as i32;
                    while i_2 < (K_MAX_SHADER_TYPES as i32) {
                        {
                            if *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), i_2 as isize))
                                .cast::<i32>()
                                >= 0i32
                            {
                                gl(|gl| {
                                    gl.AttachShader(
                                        *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                                        *((view::elements::<248>(this.add(SHADERS_SHADERS)).get(
                                            *(array_element::<4>(
                                                program.add(PROGRAM_SHADER_IDS),
                                                (i_2 as u32) as isize,
                                            ))
                                            .cast::<i32>()
                                                as u64,
                                        ))
                                        .add(SHADER_GL_SHADER))
                                        .cast::<u32>(),
                                    )
                                });
                            }
                        }
                        i_2 = i_2.wrapping_add(1i32);
                    }
                }
                gl(|gl| {
                    gl.AttachShader(
                        *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                        *((view::elements::<248>(this.add(SHADERS_SHADERS)).get(
                            *(array_element::<4>(
                                program.add(PROGRAM_SHADER_IDS),
                                FRAGMENT as isize,
                            ))
                            .cast::<i32>() as u64,
                        ))
                        .add(SHADER_GL_SHADER))
                        .cast::<u32>(),
                    )
                });
            }
        }
        if ffi::use_vulkan() {
            // Overgrowth Online (GL 4.6 stage 5.4): the program's stages from the SPIR-V
            // build, read by reflection (VkPrograms fills what GL's link gave: the default
            // block's members, the units it samples, its attribute locations)
            ffi::vector_clear_5(program.add(PROGRAM_OWN_SHADERS));
            ffi::sherwood_v3_table_clear(program.add(PROGRAM_UNIFORM_ADDRESS_CACHE));
            ffi::sherwood_v3_table_clear_2(program.add(PROGRAM_UNIFORM_VALUE_CACHE));
            ffi::sherwood_v3_table_clear_3(program.add(PROGRAM_UNIFORM_OFFSET_CACHE));
            if view::characters(vulkan_dir).is_empty() {
                // Overgrowth Online (GL 4.6 stage 5.5): not in the SPIR-V build: compiled now
                // from the stages' text (VkCompile keeps it in the write directory)
                static ONCE_K_COMPILE_STAGE: OnceValue<20> = OnceValue::new(None);
                let k_compile_stage = ONCE_K_COMPILE_STAGE.get(|dst| {
                    {
                        zero_bytes(dst, 20);
                        *dst.add(0).cast::<i32>() = K_VERT as i32;
                        *dst.add(4).cast::<i32>() = K_FRAG as i32;
                        *dst.add(8).cast::<i32>() = K_GEOM as i32;
                        *dst.add(12).cast::<i32>() = K_TESC as i32;
                        *dst.add(16).cast::<i32>() = K_TESE as i32;
                    };
                });
                let sources_storage = std::pin::pin!(Storage::<40>::new(None));
                let sources = sources_storage.create(|dst| {
                    zero_bytes(dst, 40);
                });
                {
                    let mut t_2: i32 = 0i32;
                    while t_2 < (K_MAX_SHADER_TYPES as i32) {
                        {
                            if *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), t_2 as isize))
                                .cast::<i32>()
                                >= 0i32
                            {
                                *(array_element::<8>(
                                    sources,
                                    *(array_element::<4>(k_compile_stage, t_2 as isize))
                                        .cast::<i32>() as isize,
                                ))
                                .cast::<Ptr>() = view::characters(
                                    (view::elements::<248>(this.add(SHADERS_SHADERS)).get(
                                        *(array_element::<4>(
                                            program.add(PROGRAM_SHADER_IDS),
                                            t_2 as isize,
                                        ))
                                        .cast::<i32>()
                                            as u64,
                                    ))
                                    .add(SHADER_TEXT),
                                )
                                .first;
                            }
                        }
                        t_2 = t_2.wrapping_add(1i32);
                    }
                }
                {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign_3(
                        vulkan_dir,
                        tmp_12.create(|dst| {
                            ffi::vk_compile_program_dir(dst, program.add(PROGRAM_NAME), sources);
                        }),
                    );
                }
            }
            if view::characters(vulkan_dir).is_empty() {
                {
                    crate::logging::Line::new(ERROR, b"__", b"shaders.cpp", 951)
                        .bytes(b"Vulkan: no SPIR-V build of ")
                        .text(program.add(PROGRAM_NAME))
                        .bytes(b" (flags ")
                        .number((program.add(PROGRAM_OPTIONAL_SHADERS)).cast::<i32>().read())
                        .bytes(b"): config shader_vulkan_glsl")
                        .newline();
                }
                {
                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::vector_push_back(
                        this.add(SHADERS_COMPILE_FAILURES),
                        tmp_14.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"no SPIR-V build of "),
                                program.add(PROGRAM_NAME),
                            );
                        }),
                    );
                }
                {
                    let tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::vector_assign_2(
                        program.add(PROGRAM_TEX_UNIFORM),
                        32i32 as u64,
                        tmp_15.put(1i32.wrapping_neg()),
                    );
                }
                ffi::vector_clear_6(program.add(PROGRAM_SAMPLER_UNITS));
                ffi::sherwood_v3_table_clear(program.add(PROGRAM_ATTRIB_ADDRESS_CACHE));
                ffi::reflect_shadow_block(program);
            } else {
                if !(ffi::vk_programs_create(
                    *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                    vulkan_dir,
                    program,
                )) {
                    {
                        let tmp_16 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_17 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_18 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_19 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::vector_push_back(
                            this.add(SHADERS_COMPILE_FAILURES),
                            tmp_19.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp_18.create(|dst| {
                                        ffi::std_add_4(
                                            dst,
                                            tmp_17.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    tmp_16.create(|dst| {
                                                        ffi::std_add(
                                                            dst,
                                                            c_text(c"Vulkan program "),
                                                            program.add(PROGRAM_NAME),
                                                        );
                                                    }),
                                                    c_text(c" ("),
                                                );
                                            }),
                                            vulkan_dir,
                                        );
                                    }),
                                    c_text(c")"),
                                );
                            }),
                        );
                    }
                }
            }
            {
                let tmp_20 = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_assign_2(
                    program.add(PROGRAM_COMMON_SHADER_UNIFORMS),
                    MAX_COMMON_UNIFORMS as u64,
                    tmp_20.put(1i32.wrapping_neg()),
                );
            }
            {
                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *(view::elements::<4>(program.add(PROGRAM_COMMON_SHADER_UNIFORMS))
                    .get(NORMAL_MATRIX as u64))
                .cast::<i32>() = ffi::shaders_return_shader_variable(
                    this,
                    tmp_21.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"normalMatrix"));
                    }),
                    which_program,
                );
            }
            {
                let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *(view::elements::<4>(program.add(PROGRAM_COMMON_SHADER_UNIFORMS))
                    .get(MODEL_MATRIX as u64))
                .cast::<i32>() = ffi::shaders_return_shader_variable(
                    this,
                    tmp_22.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"modelMatrix"));
                    }),
                    which_program,
                );
            }
            return;
        }
        gl(|gl| gl.LinkProgram(*program.add(PROGRAM_GL_PROGRAM).cast::<u32>()));
        {
            let range1: Ptr = program.add(PROGRAM_OWN_SHADERS);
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
                    let own: u32 = *view::cursor(begin1).cast::<u32>();
                    {
                        gl(|gl| gl.DeleteShader(own));
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        ffi::vector_clear_5(program.add(PROGRAM_OWN_SHADERS));
        let mut status: i32 = 0i32;
        gl(|gl| {
            gl.GetProgramiv(
                *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                35714i32 as u32,
                (&raw mut status).cast(),
            )
        });
        let mut len: i32 = 0i32;
        let buffer_storage = std::pin::pin!(Storage::<1025>::new(None));
        let buffer = buffer_storage.create(|dst| {
            {
                zero_bytes(dst, 1025);
                *dst.add(0).cast::<i8>() = 0i32 as i8;
            };
        });
        gl(|gl| {
            gl.GetProgramInfoLog(
                *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                1024i32,
                (&raw mut len).cast(),
                buffer.cast(),
            )
        });
        if len != 0i32 {
            let errorbuffer_storage = std::pin::pin!(Storage::<512>::new(None));
            let errorbuffer = errorbuffer_storage.zeroed();
            ffi::format_string_3(
                errorbuffer,
                512i32,
                c_text(c"Error(s) linking program \x22%s\x22"),
                view::characters(program.add(PROGRAM_NAME)).first,
            );
            if (status == 0i32) || crate::internal::config::lookup::boolean("shader_debug") {
                // fatal error or shader debugging requested, show to user
                let response: u32 = ffi::display_error(errorbuffer, buffer, OK_CANCEL_RETRY);
                if (response as i32) == (RETRY as i32) {
                    ffi::shaders_reload_shader(
                        this,
                        *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), VERTEX as isize))
                            .cast::<i32>(),
                        VERTEX,
                    );
                    ffi::shaders_reload_shader(
                        this,
                        *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), GEOM as isize))
                            .cast::<i32>(),
                        GEOM,
                    );
                    ffi::shaders_reload_shader(
                        this,
                        *(array_element::<4>(program.add(PROGRAM_SHADER_IDS), FRAGMENT as isize))
                            .cast::<i32>(),
                        FRAGMENT,
                    );
                    gl(|gl| gl.DeleteProgram(*program.add(PROGRAM_GL_PROGRAM).cast::<u32>()));
                    *program.add(PROGRAM_GL_PROGRAM).cast::<u32>() = 4294967294u32;
                    ffi::shaders_create_program(this, which_program);
                    return;
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"shaders.cpp", 999)
                        .c_string(errorbuffer)
                        .bytes(b" ")
                        .c_string(buffer)
                        .newline();
                }
            }
        }
        if !(status != 0i32) {
            {
                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back(
                    this.add(SHADERS_COMPILE_FAILURES),
                    tmp_27.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_26.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp_25.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"link "),
                                            program.add(PROGRAM_NAME),
                                        );
                                    }),
                                    c_text(c": "),
                                );
                            }),
                            buffer,
                        );
                    }),
                );
            }
        }
        if crate::internal::config::lookup::boolean("shader_debug") {
            {
                crate::logging::Line::new(INFO, b"__", b"shaders.cpp", 1011)
                    .bytes(b"Shader: ")
                    .text(program.add(PROGRAM_NAME))
                    .newline();
            }
            let mut num_raw_uniforms: i32 = 0i32;
            gl(|gl| {
                gl.GetProgramiv(
                    *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                    35718i32 as u32,
                    (&raw mut num_raw_uniforms).cast(),
                )
            });
            {
                crate::logging::Line::new(INFO, b"__", b"shaders.cpp", 1014)
                    .bytes(b"Active uniforms: ")
                    .number((num_raw_uniforms) as i32)
                    .newline();
            }
            let mut max_name_uni_len: i32 = 0i32;
            gl(|gl| {
                gl.GetProgramiv(
                    *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                    35719i32 as u32,
                    (&raw mut max_name_uni_len).cast(),
                )
            });
            {
                crate::logging::Line::new(INFO, b"__", b"shaders.cpp", 1018)
                    .bytes(b"Uniform name max length: ")
                    .number((max_name_uni_len) as i32)
                    .newline();
            }
            let name_buf_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let name_buf = {
                let tmp_32 = std::pin::pin!(Storage::<1>::new(None));
                name_buf_storage.create(|dst| {
                    ffi::init_vector_2(
                        dst,
                        max_name_uni_len.wrapping_add(1i32) as u64,
                        tmp_32.put(0i8),
                    );
                })
            };
            {
                crate::logging::Line::new(INFO, b"__", b"shaders.cpp", 1022)
                    .bytes(b"Uniforms:")
                    .newline();
            }
            {
                let mut i_3: i32 = 0i32;
                while i_3 < num_raw_uniforms {
                    {
                        let mut real_len: i32 = 0i32;
                        let mut attr_size: i32 = 0i32;
                        let mut gltype: u32 = 0i32 as u32;
                        gl(|gl| {
                            gl.GetActiveUniform(
                                *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                                i_3 as u32,
                                max_name_uni_len,
                                (&raw mut real_len).cast(),
                                (&raw mut attr_size).cast(),
                                (&raw mut gltype).cast(),
                                (view::elements::<1>(name_buf).get(0i32 as u64)).cast(),
                            )
                        });
                        {
                            crate::logging::Line::new(INFO, b"__", b"shaders.cpp", 1028)
                                .bytes(b"Uniform #")
                                .number((i_3) as i32)
                                .bytes(b" ")
                                .optional_string(view::elements::<1>(name_buf).get(0i32 as u64))
                                .bytes(b" length ")
                                .number((real_len) as i32)
                                .bytes(b", size ")
                                .number((attr_size) as i32)
                                .bytes(b" type ")
                                .number((gltype) as u32)
                                .newline();
                        }
                    }
                    i_3 = i_3.wrapping_add(1i32);
                }
            }
        }
        let mut active_attribs: i32 = 0i32;
        gl(|gl| {
            gl.GetProgramiv(
                *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                35721i32 as u32,
                (&raw mut active_attribs).cast(),
            )
        });
        samplers::initialize(program);
        ffi::sherwood_v3_table_clear(program.add(PROGRAM_ATTRIB_ADDRESS_CACHE));
        ffi::sherwood_v3_table_clear(program.add(PROGRAM_UNIFORM_ADDRESS_CACHE));
        ffi::sherwood_v3_table_clear_2(program.add(PROGRAM_UNIFORM_VALUE_CACHE));
        ffi::sherwood_v3_table_clear_3(program.add(PROGRAM_UNIFORM_OFFSET_CACHE));
        ffi::vector_resize(
            program.add(PROGRAM_COMMON_SHADER_UNIFORMS),
            MAX_COMMON_UNIFORMS as u64,
        );
        samplers::bind_blocks(program);
        ffi::reflect_shadow_block(program);
        // (after the reflection: a member of the default block when made from the Vulkan
        // build, which Program::SetUniform used to miss)
        {
            let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(view::elements::<4>(program.add(PROGRAM_COMMON_SHADER_UNIFORMS))
                .get(NORMAL_MATRIX as u64))
            .cast::<i32>() = ffi::shaders_return_shader_variable(
                this,
                tmp_39.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"normalMatrix"));
                }),
                which_program,
            );
        }
        {
            let tmp_40 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(view::elements::<4>(program.add(PROGRAM_COMMON_SHADER_UNIFORMS))
                .get(MODEL_MATRIX as u64))
            .cast::<i32>() = ffi::shaders_return_shader_variable(
                this,
                tmp_40.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"modelMatrix"));
                }),
                which_program,
            );
        }
    }
}

// Shaders::GetTexUniform
pub(crate) unsafe extern "C" fn shaders_get_tex_uniform(this: Ptr, which: i32) -> i32 {
    unsafe {
        *(view::elements::<4>(
            (view::elements::<400>(this.add(SHADERS_PROGRAMS))
                .get(*this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() as u64))
            .add(PROGRAM_TEX_UNIFORM),
        )
        .get(which as u64))
        .cast::<i32>()
    }
}

// Shaders::setProgram

// Bind a shader program
pub(crate) unsafe extern "C" fn shaders_set_program(this: Ptr, which: i32) {
    unsafe {
        if which == 1i32.wrapping_neg() {
            ffi::shaders_no_program(this);
            return;
        }
        if *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() == which {
            return;
        }
        if *((view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
            .add(PROGRAM_GL_PROGRAM))
        .cast::<u32>()
            == 4294967294u32
        {
            if *this.add(SHADERS_CREATE_PROGRAM_WARNING).cast::<bool>() {
                {
                    crate::logging::Line::new(WARNING, b"__", b"shaders.cpp", 1151)
                        .bytes(b"Loading shader which should be preloaded. ")
                        .c_string(ffi::path_get_original_path(this.add(SHADERS_LEVEL_PATH)))
                        .bytes(b": ")
                        .text(
                            (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                                .add(PROGRAM_NAME),
                        )
                        .newline();
                }
            }
            ffi::shaders_create_program(this, which);
        }
        if !ffi::use_vulkan() {
            gl(|gl| {
                gl.UseProgram(
                    *((view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                        .add(PROGRAM_GL_PROGRAM))
                    .cast::<u32>(),
                )
            });
        }
        // Overgrowth Online (GL 4.6 stage 2.1): not every unit emptied any more, only
        // the ones this program samples: a sampler a draw leaves unbound still reads
        // zero, not the last program's texture; other units keep theirs. Samplers have
        // their units since link, nothing to re-set (a draw that relied on the old
        // per-bind units sets its sampler itself: detail objects' decal atlas)
        ffi::textures_clear_units(
            ffi::textures_instance(),
            (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which as u64))
                .add(PROGRAM_SAMPLER_UNITS),
        );
        *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() = which;
    }
}

// Shaders::noProgram

// Stop using shaders
pub(crate) unsafe extern "C" fn shaders_no_program(this: Ptr) {
    unsafe {
        if *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() == 1i32.wrapping_neg() {
            return;
        }
        if !ffi::use_vulkan() {
            gl(|gl| gl.UseProgram(0i32 as u32));
        }
        *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() = 1i32.wrapping_neg();
    }
}

// Shaders::ShadowWrite

// Overgrowth Online (GL 4.6 stage 3.4): `elements` values of `columns` x `rows`
// components into a default-block member, as glUniform* would set a loose uniform
// (a type that doesn't match is ignored, as GL would refuse it)
pub(crate) unsafe extern "C" fn shaders_shadow_write(
    this: Ptr,
    var_id: i32,
    src_value: Ptr,
    elements: i32,
    columns: i32,
    rows: i32,
    is_int: bool,
) {
    unsafe {
        if (*this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() == 1i32.wrapping_neg())
            || (src_value == NULL)
        {
            return;
        }
        let program: Ptr = view::elements::<400>(this.add(SHADERS_PROGRAMS))
            .get(*this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() as u64);
        let index: i32 = var_id.wrapping_sub(1073741824i32);
        if (index < 0i32)
            || (index >= (view::elements::<24>(program.add(PROGRAM_SHADOW_MEMBERS)).len() as i32))
        {
            return;
        }
        let m: Ptr = view::elements::<24>(program.add(PROGRAM_SHADOW_MEMBERS)).get(index as u64);
        // The setter has to fit the member's type exactly, as glUniform* must (GL refuses a
        // glUniform3fv on a vec4, and leaves the value as it was); bools take ints or floats
        let mut want: u32 = 0u32;
        if (columns == 4i32) && (rows == 4i32) {
            want = 35676i32 as u32;
        } else {
            if (columns == 3i32) && (rows == 3i32) {
                want = 35675i32 as u32;
            } else {
                if is_int {
                    let k_ints_storage = std::pin::pin!(Storage::<16>::new(None));
                    let k_ints = k_ints_storage.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(0).cast::<u32>() = 5124i32 as u32;
                            *dst.add(4).cast::<u32>() = 35667i32 as u32;
                            *dst.add(8).cast::<u32>() = 35668i32 as u32;
                            *dst.add(12).cast::<u32>() = 35669i32 as u32;
                        };
                    });
                    want = *(array_element::<4>(k_ints, rows.wrapping_sub(1i32) as isize))
                        .cast::<u32>();
                } else {
                    let k_floats_storage = std::pin::pin!(Storage::<16>::new(None));
                    let k_floats = k_floats_storage.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(0).cast::<u32>() = 5126i32 as u32;
                            *dst.add(4).cast::<u32>() = 35664i32 as u32;
                            *dst.add(8).cast::<u32>() = 35665i32 as u32;
                            *dst.add(12).cast::<u32>() = 35666i32 as u32;
                        };
                    });
                    want = *(array_element::<4>(k_floats, rows.wrapping_sub(1i32) as isize))
                        .cast::<u32>();
                }
            }
        }
        let k_bools_storage = std::pin::pin!(Storage::<16>::new(None));
        let k_bools = k_bools_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<u32>() = 35670i32 as u32;
                *dst.add(4).cast::<u32>() = 35671i32 as u32;
                *dst.add(8).cast::<u32>() = 35672i32 as u32;
                *dst.add(12).cast::<u32>() = 35673i32 as u32;
            };
        });
        let to_bool: bool = (*m.add(SHADOW_MEMBER_IS_BOOL).cast::<bool>() && (columns == 1i32))
            && (*m.add(SHADOW_MEMBER_TYPE).cast::<u32>()
                == *(array_element::<4>(k_bools, rows.wrapping_sub(1i32) as isize)).cast::<u32>());
        if (*m.add(SHADOW_MEMBER_TYPE).cast::<u32>() != want) && !to_bool {
            if !(*m.add(SHADOW_MEMBER_REFUSED_LOGGED).cast::<bool>()) {
                *m.add(SHADOW_MEMBER_REFUSED_LOGGED).cast::<bool>() = true;
                {
                    crate::logging::Line::new(WARNING, b"__", b"shaders.cpp", 1209)
                        .bytes(b"Uniform write refused (type ")
                        .number((m.add(SHADOW_MEMBER_TYPE)).cast::<u32>().read())
                        .bytes(b", given ")
                        .number((want) as u32)
                        .bytes(b") in ")
                        .text(program.add(PROGRAM_NAME))
                        .newline();
                }
            }
            return;
        }
        let in_value: Ptr = src_value;
        let count: i32 = crate::math::scalar::minimum::<i32>(
            elements,
            (m.add(SHADOW_MEMBER_SIZE)).cast::<i32>().read(),
        );
        {
            let mut e: i32 = 0i32;
            while e < count {
                {
                    {
                        let mut c: i32 = 0i32;
                        while c < columns {
                            {
                                let at: u64 = ((*m.add(SHADOW_MEMBER_OFFSET).cast::<i32>())
                                    .wrapping_add(e.wrapping_mul(
                                        *m.add(SHADOW_MEMBER_ARRAY_STRIDE).cast::<i32>(),
                                    )))
                                .wrapping_add(
                                    c.wrapping_mul(if columns > 1i32 {
                                        *m.add(SHADOW_MEMBER_MATRIX_STRIDE).cast::<i32>()
                                    } else {
                                        0i32
                                    }),
                                ) as u64;
                                let bytes: u64 = rows.wrapping_mul(4i32) as u64;
                                let mut from: Ptr = in_value.wrapping_offset(
                                    (((e as u64).wrapping_mul(columns as u64))
                                        .wrapping_add(c as u64))
                                    .wrapping_mul(bytes)
                                        as isize,
                                );
                                if at.wrapping_add(bytes)
                                    > view::elements::<1>(program.add(PROGRAM_SHADOW_DATA)).len()
                                {
                                    return;
                                }
                                let converted_storage = std::pin::pin!(Storage::<16>::new(None));
                                let converted = converted_storage.zeroed();
                                if to_bool {
                                    {
                                        let mut k: i32 = 0i32;
                                        while k < rows {
                                            {
                                                let mut v: u32 = (if is_int {
                                                    *(array_element::<4>(from, k as isize))
                                                        .cast::<i32>()
                                                        != 0i32
                                                } else {
                                                    *(array_element::<4>(from, k as isize))
                                                        .cast::<f32>()
                                                        != 0.0f32
                                                })
                                                    as u32;
                                                ffi::memcpy(
                                                    converted.wrapping_offset(
                                                        k.wrapping_mul(4i32) as isize
                                                    ),
                                                    (&raw mut v).cast::<u8>(),
                                                    4i32 as u64,
                                                );
                                            }
                                            k = k.wrapping_add(1i32);
                                        }
                                    }
                                    from = converted;
                                }
                                if ffi::memcmp(
                                    view::elements::<1>(program.add(PROGRAM_SHADOW_DATA)).get(at),
                                    from,
                                    bytes,
                                ) != 0i32
                                {
                                    ffi::memcpy(
                                        view::elements::<1>(program.add(PROGRAM_SHADOW_DATA))
                                            .get(at),
                                        from,
                                        bytes,
                                    );
                                    *program.add(PROGRAM_SHADOW_DIRTY).cast::<bool>() = true;
                                }
                            }
                            c = c.wrapping_add(1i32);
                        }
                    }
                }
                e = e.wrapping_add(1i32);
            }
        }
    }
}

// Shaders::FlushShadowBlock
pub(crate) unsafe extern "C" fn shaders_flush_shadow_block(this: Ptr) {
    unsafe {
        if *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() == 1i32.wrapping_neg() {
            return;
        }
        let program: Ptr = view::elements::<400>(this.add(SHADERS_PROGRAMS))
            .get(*this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() as u64);
        if view::elements::<1>(program.add(PROGRAM_SHADOW_DATA)).is_empty() {
            return;
        }
        if *program.add(PROGRAM_SHADOW_DIRTY).cast::<bool>()
            || (*program.add(PROGRAM_SHADOW_SENT_FRAME).cast::<u64>() != ffi::frame_ring_frame())
        {
            static mut alignment: i32 = 0i32;
            if alignment == 0i32 {
                resources::get_integerv(35380i32 as u32, (&raw mut alignment).cast::<u8>());
            }
            let a_storage = std::pin::pin!(Storage::<16>::new(None));
            let a = a_storage.put(ffi::frame_ring_allocate(
                view::elements::<1>(program.add(PROGRAM_SHADOW_DATA)).len(),
                alignment as u64,
            ));
            ffi::memcpy(
                *a.add(ALLOCATION_PTR).cast::<Ptr>(),
                view::elements::<1>(program.add(PROGRAM_SHADOW_DATA)).get(0i32 as u64),
                view::elements::<1>(program.add(PROGRAM_SHADOW_DATA)).len(),
            );
            *program.add(PROGRAM_SHADOW_SENT_BUFFER).cast::<u32>() =
                *a.add(ALLOCATION_BUFFER).cast::<u32>();
            *program.add(PROGRAM_SHADOW_SENT_OFFSET).cast::<u32>() =
                *a.add(ALLOCATION_OFFSET).cast::<u32>();
            *program.add(PROGRAM_SHADOW_SENT_FRAME).cast::<u64>() = ffi::frame_ring_frame();
            *program.add(PROGRAM_SHADOW_DIRTY).cast::<bool>() = false;
        }
        // (always bound: other code binds uniform buffers by index too)
        if ffi::use_vulkan() {
            ffi::vk_draw_set_uniform_buffer(
                3u32,
                *program.add(PROGRAM_SHADOW_SENT_BUFFER).cast::<u32>(),
                *program.add(PROGRAM_SHADOW_SENT_OFFSET).cast::<u32>() as u64,
                view::elements::<1>(program.add(PROGRAM_SHADOW_DATA)).len(),
            );
        } else {
            gl(|gl| {
                gl.BindBufferRange(
                    35345i32 as u32,
                    3u32,
                    *program.add(PROGRAM_SHADOW_SENT_BUFFER).cast::<u32>(),
                    (*program.add(PROGRAM_SHADOW_SENT_OFFSET).cast::<u32>() as i64) as isize,
                    (view::elements::<1>(program.add(PROGRAM_SHADOW_DATA)).len() as i64) as isize,
                )
            });
        }
    }
}

// ReflectShadowBlock

// The default block's layout, by reflection
pub(crate) unsafe extern "C" fn reflect_shadow_block(program: Ptr) {
    unsafe {
        ffi::vector_clear_7(program.add(PROGRAM_SHADOW_DATA));
        ffi::vector_clear_8(program.add(PROGRAM_SHADOW_MEMBERS));
        ffi::sherwood_v3_table_clear(program.add(PROGRAM_SHADOW_MEMBER_IDS));
        *program.add(PROGRAM_SHADOW_DIRTY).cast::<bool>() = true;
        *program.add(PROGRAM_SHADOW_SENT_FRAME).cast::<u64>() = !0u64;
        if ffi::use_vulkan() {
            return;
        }
        let mut num_blocks: i32 = 0i32;
        gl(|gl| {
            gl.GetProgramiv(
                *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                35382i32 as u32,
                (&raw mut num_blocks).cast(),
            )
        });
        {
            let mut b: i32 = 0i32;
            'cycle_1: while b < num_blocks {
                'body_1: {
                    let block_name_storage = std::pin::pin!(Storage::<256>::new(None));
                    let block_name = block_name_storage.create(|dst| {
                        {
                            zero_bytes(dst, 256);
                            *dst.add(0).cast::<i8>() = 0i32 as i8;
                        };
                    });
                    gl(|gl| {
                        gl.GetActiveUniformBlockName(
                            *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                            b as u32,
                            256u64 as i32,
                            std::ptr::null_mut(),
                            block_name.cast(),
                        )
                    });
                    if ffi::strstr(block_name, c_text(c"gl_DefaultUniformBlock")) == NULL {
                        break 'body_1;
                    }
                    let mut size: i32 = 0i32;
                    let mut count: i32 = 0i32;
                    gl(|gl| {
                        gl.GetActiveUniformBlockiv(
                            *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                            b as u32,
                            35392i32 as u32,
                            (&raw mut size).cast(),
                        )
                    });
                    gl(|gl| {
                        gl.GetActiveUniformBlockiv(
                            *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                            b as u32,
                            35394i32 as u32,
                            (&raw mut count).cast(),
                        )
                    });
                    let indices_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                    let indices = indices_storage.create(|dst| {
                        ffi::init_vector_3(dst, count as u64);
                    });
                    gl(|gl| {
                        gl.GetActiveUniformBlockiv(
                            *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                            b as u32,
                            35395i32 as u32,
                            (view::elements::<4>(indices).get(0i32 as u64)).cast(),
                        )
                    });
                    let uindices_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                    let uindices = {
                        let tmp = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        uindices_storage.create(|dst| {
                            ffi::init_vector_4(
                                dst,
                                tmp.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(indices).first);
                                }),
                                tmp_2.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(indices).last);
                                }),
                            );
                        })
                    };
                    let offsets_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                    let offsets = offsets_storage.create(|dst| {
                        ffi::init_vector_3(dst, count as u64);
                    });
                    let array_strides_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                    let array_strides = array_strides_storage.create(|dst| {
                        ffi::init_vector_3(dst, count as u64);
                    });
                    let matrix_strides_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                    let matrix_strides = matrix_strides_storage.create(|dst| {
                        ffi::init_vector_3(dst, count as u64);
                    });
                    let types_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                    let types = types_storage.create(|dst| {
                        ffi::init_vector_3(dst, count as u64);
                    });
                    let sizes_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                    let sizes = sizes_storage.create(|dst| {
                        ffi::init_vector_3(dst, count as u64);
                    });
                    gl(|gl| {
                        gl.GetActiveUniformsiv(
                            *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                            count,
                            (view::elements::<4>(uindices).get(0i32 as u64)).cast(),
                            35387i32 as u32,
                            (view::elements::<4>(offsets).get(0i32 as u64)).cast(),
                        )
                    });
                    gl(|gl| {
                        gl.GetActiveUniformsiv(
                            *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                            count,
                            (view::elements::<4>(uindices).get(0i32 as u64)).cast(),
                            35388i32 as u32,
                            (view::elements::<4>(array_strides).get(0i32 as u64)).cast(),
                        )
                    });
                    gl(|gl| {
                        gl.GetActiveUniformsiv(
                            *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                            count,
                            (view::elements::<4>(uindices).get(0i32 as u64)).cast(),
                            35389i32 as u32,
                            (view::elements::<4>(matrix_strides).get(0i32 as u64)).cast(),
                        )
                    });
                    gl(|gl| {
                        gl.GetActiveUniformsiv(
                            *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                            count,
                            (view::elements::<4>(uindices).get(0i32 as u64)).cast(),
                            35383i32 as u32,
                            (view::elements::<4>(types).get(0i32 as u64)).cast(),
                        )
                    });
                    gl(|gl| {
                        gl.GetActiveUniformsiv(
                            *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                            count,
                            (view::elements::<4>(uindices).get(0i32 as u64)).cast(),
                            35384i32 as u32,
                            (view::elements::<4>(sizes).get(0i32 as u64)).cast(),
                        )
                    });
                    {
                        let tmp_3 = std::pin::pin!(Storage::<1>::new(None));
                        ffi::vector_assign_3(
                            program.add(PROGRAM_SHADOW_DATA),
                            size as u64,
                            tmp_3.put(0i32 as u8),
                        );
                    }
                    {
                        let mut i: i32 = 0i32;
                        while i < count {
                            {
                                let name_storage = std::pin::pin!(Storage::<256>::new(None));
                                let name = name_storage.create(|dst| {
                                    {
                                        zero_bytes(dst, 256);
                                        *dst.add(0).cast::<i8>() = 0i32 as i8;
                                    };
                                });
                                gl(|gl| {
                                    gl.GetActiveUniformName(
                                        *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                                        *(view::elements::<4>(uindices).get(i as u64))
                                            .cast::<u32>(),
                                        256u64 as i32,
                                        std::ptr::null_mut(),
                                        name.cast(),
                                    )
                                });
                                let member_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let member = member_storage.create(|dst| {
                                    ffi::init_basic_string_2(dst, name);
                                });
                                let dot: u64 = ffi::basic_string_rfind(member, 46i8);
                                if dot != 18446744073709551615u64 {
                                    {
                                        let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign_3(
                                            member,
                                            tmp_4.create(|dst| {
                                                ffi::basic_string_substr_2(
                                                    dst,
                                                    member,
                                                    dot.wrapping_add(1i32 as u64),
                                                );
                                            }),
                                        );
                                    }
                                }
                                let m_storage = std::pin::pin!(Storage::<24>::new(None));
                                let m = m_storage.create(|dst| {
                                    zero_bytes(dst, 24);
                                });
                                *m.add(SHADOW_MEMBER_OFFSET).cast::<i32>() =
                                    *(view::elements::<4>(offsets).get(i as u64)).cast::<i32>();
                                *m.add(SHADOW_MEMBER_ARRAY_STRIDE).cast::<i32>() =
                                    *(view::elements::<4>(array_strides).get(i as u64))
                                        .cast::<i32>();
                                *m.add(SHADOW_MEMBER_MATRIX_STRIDE).cast::<i32>() =
                                    *(view::elements::<4>(matrix_strides).get(i as u64))
                                        .cast::<i32>();
                                {
                                    *m.add(SHADOW_MEMBER_SIZE).cast::<i32>() =
                                        crate::math::scalar::maximum::<i32>(
                                            1i32,
                                            (view::elements::<4>(sizes).get(i as u64))
                                                .cast::<i32>()
                                                .read(),
                                        );
                                }
                                let t: i32 =
                                    *(view::elements::<4>(types).get(i as u64)).cast::<i32>();
                                *m.add(SHADOW_MEMBER_TYPE).cast::<u32>() = t as u32;
                                *m.add(SHADOW_MEMBER_IS_BOOL).cast::<bool>() =
                                    (((t == 35670i32) || (t == 35671i32)) || (t == 35672i32))
                                        || (t == 35673i32);
                                *m.add(SHADOW_MEMBER_REFUSED_LOGGED).cast::<bool>() = false;
                                let id: i32 =
                                    view::elements::<24>(program.add(PROGRAM_SHADOW_MEMBERS)).len()
                                        as i32;
                                ffi::vector_push_back_7(program.add(PROGRAM_SHADOW_MEMBERS), m);
                                *(ffi::flat_hash_map_at(
                                    program.add(PROGRAM_SHADOW_MEMBER_IDS),
                                    member,
                                ))
                                .cast::<i32>() = id;
                                if (view::characters(member).len() > (3i32 as u64))
                                    && (ffi::basic_string_compare(
                                        member,
                                        view::characters(member).len().wrapping_sub(3i32 as u64),
                                        3i32 as u64,
                                        c_text(c"[0]"),
                                    ) == 0i32)
                                {
                                    {
                                        let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        *(ffi::flat_hash_map_at_4(
                                            program.add(PROGRAM_SHADOW_MEMBER_IDS),
                                            tmp_6.create(|dst| {
                                                ffi::basic_string_substr(
                                                    dst,
                                                    member,
                                                    0i32 as u64,
                                                    view::characters(member)
                                                        .len()
                                                        .wrapping_sub(3i32 as u64),
                                                );
                                            }),
                                        ))
                                        .cast::<i32>() = id;
                                    }
                                }
                            }
                            i = i.wrapping_add(1i32);
                        }
                    }
                    gl(|gl| {
                        gl.UniformBlockBinding(
                            *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                            b as u32,
                            3u32,
                        )
                    });
                    break 'cycle_1;
                }
                b = b.wrapping_add(1i32);
            }
        }
    }
}

// VulkanGlslDir

// a program in it is made from those instead of its source
unsafe fn vulkan_glsl_dir(output: Ptr, program: Ptr) -> Ptr {
    unsafe {
        static mut loaded: bool = false;
        static ONCE_DIRS: OnceValue<48> = OnceValue::new(Some(ffi::drop_map));
        let dirs = ONCE_DIRS.get(|dst| {
            ffi::init_map(dst);
        });
        if !loaded {
            loaded = true;
            let root_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let root = {
                root_storage.create(|dst| {
                    ffi::string_variant_str(
                        dst,
                        crate::internal::config::lookup::global_value("shader_vulkan_glsl"),
                    );
                })
            };
            if !view::characters(root).is_empty() {
                let index_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let index = index_storage.create(|dst| {
                    ffi::init_value(dst);
                });
                if stage_bytes(crate::text::bytes(root), c"index.json").is_some_and(|mut bytes| {
                    // The original stream reader used 0xff as a delimiter.
                    let n = bytes.iter().position(|&x| x == 0xff).unwrap_or(bytes.len());
                    let first = bytes.as_mut_ptr();
                    crate::json::jsoncpp::reader::parse_range(first, first.add(n), index, true)
                }) {
                    {
                        let range4: Ptr = index;
                        let begin4_storage = std::pin::pin!(Storage::<16>::new(None));
                        let begin4 = begin4_storage.create(|dst| {
                            ffi::value_begin(dst, range4);
                        });
                        let end4_storage = std::pin::pin!(Storage::<16>::new(None));
                        let end4 = end4_storage.create(|dst| {
                            ffi::value_end(dst, range4);
                        });
                        while ffi::value_iterator_base_different(begin4, end4) {
                            {
                                let entry: Ptr = ffi::value_iterator_star(begin4);
                                {
                                    let sub_storage = std::pin::pin!(Storage::<16>::new(None));
                                    let sub = sub_storage.zeroed();
                                    ffi::format_string_2(
                                        sub,
                                        16u64 as i32,
                                        c_text(c"%04d"),
                                        ffi::value_as_int(ffi::value_at(entry, c_text(c"index"))),
                                    );
                                    {
                                        let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign_3(
                                            ffi::map_at(
                                                dirs,
                                                tmp_6.create(|dst| {
                                                    ffi::std_add_5(
                                                        dst,
                                                        tmp_4.create(|dst| {
                                                            ffi::std_add_2(
                                                                dst,
                                                                tmp_3.create(|dst| {
                                                                    ffi::value_as_string(
                                                                        dst,
                                                                        ffi::value_at(
                                                                            entry,
                                                                            c_text(c"name"),
                                                                        ),
                                                                    );
                                                                }),
                                                                c_text(c"|"),
                                                            );
                                                        }),
                                                        tmp_5.create(|dst| {
                                                            ffi::std_to_string(
                                                                dst,
                                                                ffi::value_as_int(ffi::value_at(
                                                                    entry,
                                                                    c_text(c"flags"),
                                                                )),
                                                            );
                                                        }),
                                                    );
                                                }),
                                            ),
                                            tmp_8.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    tmp_7.create(|dst| {
                                                        ffi::std_add_3(dst, root, c_text(c"/"));
                                                    }),
                                                    sub,
                                                );
                                            }),
                                        );
                                    }
                                }
                            }
                            ffi::value_iterator_next(begin4);
                        }
                    }
                    {
                        crate::logging::Line::new(INFO, b"__", b"shaders.cpp", 1346)
                            .bytes(b"Vulkan-built shaders: ")
                            .number((ffi::map_size(dirs)) as u64)
                            .bytes(b" programs from ")
                            .text(root)
                            .newline();
                    }
                } else {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"shaders.cpp", 1348)
                            .bytes(b"No Vulkan-built shader index in ")
                            .text(root)
                            .newline();
                    }
                }
            }
        }
        if ffi::map_empty(dirs) {
            ffi::init_basic_string(output);
            return output;
        }
        // (shader_vulkan_glsl_filter: only programs whose name has it, for bisecting)
        static ONCE_FILTER: OnceValue<32> = OnceValue::new(Some(ffi::drop_basic_string));
        let filter = ONCE_FILTER.get(|dst| {
            {
                ffi::string_variant_str(
                    dst,
                    crate::internal::config::lookup::global_value("shader_vulkan_glsl_filter"),
                )
            };
        });
        if !view::characters(filter).is_empty()
            && (ffi::basic_string_find_2(program.add(PROGRAM_NAME), filter)
                == 18446744073709551615u64)
        {
            ffi::init_basic_string(output);
            return output;
        }
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            it_storage.create(|dst| {
                ffi::map_find(
                    dst,
                    dirs,
                    tmp_15.create(|dst| {
                        ffi::std_add_5(
                            dst,
                            tmp_13.create(|dst| {
                                ffi::std_add_3(dst, program.add(PROGRAM_NAME), c_text(c"|"));
                            }),
                            tmp_14.create(|dst| {
                                ffi::std_to_string(
                                    dst,
                                    *program.add(PROGRAM_OPTIONAL_SHADERS).cast::<i32>(),
                                );
                            }),
                        );
                    }),
                );
            })
        };
        {
            let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
            (if ffi::std_equal_3(
                it,
                tmp_16.create(|dst| {
                    ffi::map_end(dst, dirs);
                }),
            ) {
                ffi::init_basic_string(output)
            } else {
                ffi::init_basic_string_5(output, ffi::rb_tree_iterator_get(it).add(PAIR_SECOND_3))
            });
            output
        }
    }
}

// Shaders::SetUniformMat4
pub(crate) unsafe extern "C" fn shaders_set_uniform_mat4(this: Ptr, var_name: Ptr, data: Ptr) {
    unsafe {
        let var_id: i32 = ffi::shaders_return_shader_variable(
            this,
            var_name,
            *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>(),
        );
        ffi::shaders_set_uniform_mat4(this, var_id, data);
    }
}

// Shaders::SetUniformMat4
pub(crate) unsafe extern "C" fn shaders_set_uniform_mat4_2(this: Ptr, mut var_id: i32, data: Ptr) {
    unsafe {
        if var_id == 1i32.wrapping_neg() {
            return;
        }
        if var_id >= 1073741824i32 {
            ffi::shaders_shadow_write(this, var_id, data, 1i32, 4i32, 4i32, false);
            return;
        }
        let value: Ptr = ffi::flat_hash_map_at_5(
            (view::elements::<400>(this.add(SHADERS_PROGRAMS))
                .get(*this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() as u64))
            .add(PROGRAM_UNIFORM_VALUE_CACHE),
            (&raw mut var_id).cast::<u8>(),
        );
        let mut changed: bool = false;
        if view::elements::<4>(value).len() != (16i32 as u64) {
            ffi::vector_resize_2(value, 16i32 as u64);
            changed = true;
        }
        {
            let mut i: i32 = 0i32;
            while i < 16i32 {
                {
                    if *(view::elements::<4>(value).get(i as u64)).cast::<f32>()
                        != *(array_element::<4>(data, i as isize)).cast::<f32>()
                    {
                        changed = true;
                        *(view::elements::<4>(value).get(i as u64)).cast::<f32>() =
                            *(array_element::<4>(data, i as isize)).cast::<f32>();
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if changed && !ffi::use_vulkan() {
            gl(|gl| gl.UniformMatrix4fv(var_id, 1i32, 0i32 as u8, data.cast()));
        }
    }
}

// Shaders::SetUniformMat3
pub(crate) unsafe extern "C" fn shaders_set_uniform_mat3(this: Ptr, var_name: Ptr, data: Ptr) {
    unsafe {
        let var_id: i32 = ffi::shaders_return_shader_variable(
            this,
            var_name,
            *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>(),
        );
        ffi::shaders_set_uniform_mat3(this, var_id, data);
    }
}

// Shaders::SetUniformMat3
pub(crate) unsafe extern "C" fn shaders_set_uniform_mat3_2(this: Ptr, mut var_id: i32, data: Ptr) {
    unsafe {
        if var_id == 1i32.wrapping_neg() {
            return;
        }
        if var_id >= 1073741824i32 {
            ffi::shaders_shadow_write(this, var_id, data, 1i32, 3i32, 3i32, false);
            return;
        }
        let value: Ptr = ffi::flat_hash_map_at_5(
            (view::elements::<400>(this.add(SHADERS_PROGRAMS))
                .get(*this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() as u64))
            .add(PROGRAM_UNIFORM_VALUE_CACHE),
            (&raw mut var_id).cast::<u8>(),
        );
        let mut changed: bool = false;
        if view::elements::<4>(value).len() != (9i32 as u64) {
            ffi::vector_resize_2(value, 9i32 as u64);
            changed = true;
        }
        {
            let mut i: i32 = 0i32;
            while i < 9i32 {
                {
                    if *(view::elements::<4>(value).get(i as u64)).cast::<f32>()
                        != *(array_element::<4>(data, i as isize)).cast::<f32>()
                    {
                        changed = true;
                        *(view::elements::<4>(value).get(i as u64)).cast::<f32>() =
                            *(array_element::<4>(data, i as isize)).cast::<f32>();
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if changed && !ffi::use_vulkan() {
            gl(|gl| gl.UniformMatrix3fv(var_id, 1i32, 0i32 as u8, data.cast()));
        }
    }
}

// Shaders::SetUniformVec3
pub(crate) unsafe extern "C" fn shaders_set_uniform_vec3(this: Ptr, var_name: Ptr, data_vec: Ptr) {
    unsafe {
        let var_id: i32 = ffi::shaders_return_shader_variable(
            this,
            var_name,
            *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>(),
        );
        ffi::shaders_set_uniform_vec3(this, var_id, data_vec);
    }
}

// Shaders::SetUniformVec3
pub(crate) unsafe extern "C" fn shaders_set_uniform_vec3_2(this: Ptr, var_id: i32, data_vec: Ptr) {
    unsafe {
        if var_id == 1i32.wrapping_neg() {
            return;
        }
        let data: Ptr = data_vec;
        ffi::shaders_set_uniform_vec3_2(this, var_id, data);
    }
}

// Shaders::SetUniformVec3
pub(crate) unsafe extern "C" fn shaders_set_uniform_vec3_3(this: Ptr, mut var_id: i32, data: Ptr) {
    unsafe {
        if var_id == 1i32.wrapping_neg() {
            return;
        }
        if var_id >= 1073741824i32 {
            ffi::shaders_shadow_write(this, var_id, data, 1i32, 1i32, 3i32, false);
            return;
        }
        let value: Ptr = ffi::flat_hash_map_at_5(
            (view::elements::<400>(this.add(SHADERS_PROGRAMS))
                .get(*this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() as u64))
            .add(PROGRAM_UNIFORM_VALUE_CACHE),
            (&raw mut var_id).cast::<u8>(),
        );
        let mut changed: bool = false;
        if view::elements::<4>(value).len() != (3i32 as u64) {
            ffi::vector_resize_2(value, 3i32 as u64);
            changed = true;
        }
        {
            let mut i: i32 = 0i32;
            while i < 3i32 {
                {
                    if *(view::elements::<4>(value).get(i as u64)).cast::<f32>()
                        != *(array_element::<4>(data, i as isize)).cast::<f32>()
                    {
                        changed = true;
                        *(view::elements::<4>(value).get(i as u64)).cast::<f32>() =
                            *(array_element::<4>(data, i as isize)).cast::<f32>();
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if changed && !ffi::use_vulkan() {
            gl(|gl| gl.Uniform3fv(var_id, 1i32, data.cast()));
        }
    }
}

// Shaders::SetUniformVec2
pub(crate) unsafe extern "C" fn shaders_set_uniform_vec2(this: Ptr, var_name: Ptr, data_vec: Ptr) {
    unsafe {
        let var_id: i32 = ffi::shaders_return_shader_variable(
            this,
            var_name,
            *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>(),
        );
        ffi::shaders_set_uniform_vec2(this, var_id, data_vec);
    }
}

// Shaders::SetUniformVec2
pub(crate) unsafe extern "C" fn shaders_set_uniform_vec2_2(this: Ptr, var_id: i32, data_vec: Ptr) {
    unsafe {
        if var_id == 1i32.wrapping_neg() {
            return;
        }
        let data: Ptr = data_vec;
        ffi::shaders_set_uniform_vec2_2(this, var_id, data);
    }
}

// Shaders::SetUniformVec2
pub(crate) unsafe extern "C" fn shaders_set_uniform_vec2_3(this: Ptr, mut var_id: i32, data: Ptr) {
    unsafe {
        if var_id == 1i32.wrapping_neg() {
            return;
        }
        if var_id >= 1073741824i32 {
            ffi::shaders_shadow_write(this, var_id, data, 1i32, 1i32, 2i32, false);
            return;
        }
        let value: Ptr = ffi::flat_hash_map_at_5(
            (view::elements::<400>(this.add(SHADERS_PROGRAMS))
                .get(*this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() as u64))
            .add(PROGRAM_UNIFORM_VALUE_CACHE),
            (&raw mut var_id).cast::<u8>(),
        );
        let mut changed: bool = false;
        if view::elements::<4>(value).len() != (2i32 as u64) {
            ffi::vector_resize_2(value, 2i32 as u64);
            changed = true;
        }
        {
            let mut i: i32 = 0i32;
            while i < 2i32 {
                {
                    if *(view::elements::<4>(value).get(i as u64)).cast::<f32>()
                        != *(array_element::<4>(data, i as isize)).cast::<f32>()
                    {
                        changed = true;
                        *(view::elements::<4>(value).get(i as u64)).cast::<f32>() =
                            *(array_element::<4>(data, i as isize)).cast::<f32>();
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if changed && !ffi::use_vulkan() {
            gl(|gl| gl.Uniform2fv(var_id, 1i32, data.cast()));
        }
    }
}

// Shaders::SetUniformFloat
pub(crate) unsafe extern "C" fn shaders_set_uniform_float(this: Ptr, var_name: Ptr, data: Ptr) {
    unsafe {
        let var_id: i32 = ffi::shaders_return_shader_variable(
            this,
            var_name,
            *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>(),
        );
        ffi::shaders_set_uniform_float(this, var_id, data);
    }
}

// Shaders::SetUniformFloat
pub(crate) unsafe extern "C" fn shaders_set_uniform_float_2(this: Ptr, mut var_id: i32, data: Ptr) {
    unsafe {
        if var_id == 1i32.wrapping_neg() {
            return;
        }
        if var_id >= 1073741824i32 {
            ffi::shaders_shadow_write(this, var_id, data, 1i32, 1i32, 1i32, false);
            return;
        }
        let value: Ptr = ffi::flat_hash_map_at_5(
            (view::elements::<400>(this.add(SHADERS_PROGRAMS))
                .get(*this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() as u64))
            .add(PROGRAM_UNIFORM_VALUE_CACHE),
            (&raw mut var_id).cast::<u8>(),
        );
        let mut changed: bool = false;
        if view::elements::<4>(value).len() != (1i32 as u64) {
            ffi::vector_resize_2(value, 1i32 as u64);
            changed = true;
        }
        if *(view::elements::<4>(value).get(0i32 as u64)).cast::<f32>() != *data.cast::<f32>() {
            changed = true;
            *(view::elements::<4>(value).get(0i32 as u64)).cast::<f32>() = *data.cast::<f32>();
        }
        if changed && !ffi::use_vulkan() {
            gl(|gl| gl.Uniform1f(var_id, *data.cast::<f32>()));
        }
    }
}

// Shaders::SetUniformInt
pub(crate) unsafe extern "C" fn shaders_set_uniform_int(
    this: Ptr,
    var_name: Ptr,
    data: Ptr,
    force_flag: u32,
) {
    unsafe {
        let var_id: i32 = ffi::shaders_return_shader_variable(
            this,
            var_name,
            *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>(),
        );
        ffi::shaders_set_uniform_int(this, var_id, data, force_flag);
    }
}

// Shaders::SetUniformInt
pub(crate) unsafe extern "C" fn shaders_set_uniform_int_2(
    this: Ptr,
    mut var_id: i32,
    data: Ptr,
    force_flag: u32,
) {
    unsafe {
        if var_id == 1i32.wrapping_neg() {
            return;
        }
        if var_id >= 1073741824i32 {
            ffi::shaders_shadow_write(this, var_id, data, 1i32, 1i32, 1i32, true);
            return;
        }
        let value: Ptr = ffi::flat_hash_map_at_5(
            (view::elements::<400>(this.add(SHADERS_PROGRAMS))
                .get(*this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() as u64))
            .add(PROGRAM_UNIFORM_VALUE_CACHE),
            (&raw mut var_id).cast::<u8>(),
        );
        let mut changed: bool = false;
        if view::elements::<4>(value).len() != (1i32 as u64) {
            ffi::vector_resize_2(value, 1i32 as u64);
            changed = true;
        }
        if *(view::elements::<4>(value).get(0i32 as u64)).cast::<f32>()
            != (*data.cast::<i32>() as f32)
        {
            changed = true;
            *(view::elements::<4>(value).get(0i32 as u64)).cast::<f32>() =
                *data.cast::<i32>() as f32;
        }
        if (changed || ((force_flag as i32) == (K_FORCE as i32))) && !ffi::use_vulkan() {
            gl(|gl| gl.Uniform1i(var_id, *data.cast::<i32>()));
        }
    }
}

// Shaders::GetProgramBlendSrc
pub(crate) unsafe extern "C" fn shaders_get_program_blend_src(
    this: Ptr,
    which_program: i32,
) -> i32 {
    unsafe {
        *((view::elements::<248>(this.add(SHADERS_SHADERS)).get(
            *(array_element::<4>(
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which_program as u64))
                    .add(PROGRAM_SHADER_IDS),
                FRAGMENT as isize,
            ))
            .cast::<i32>() as u64,
        ))
        .add(SHADER_BLEND_SRC))
        .cast::<i32>()
    }
}

// Shaders::GetProgramBlendDst
pub(crate) unsafe extern "C" fn shaders_get_program_blend_dst(
    this: Ptr,
    which_program: i32,
) -> i32 {
    unsafe {
        *((view::elements::<248>(this.add(SHADERS_SHADERS)).get(
            *(array_element::<4>(
                (view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(which_program as u64))
                    .add(PROGRAM_SHADER_IDS),
                FRAGMENT as isize,
            ))
            .cast::<i32>() as u64,
        ))
        .add(SHADER_BLEND_DST))
        .cast::<i32>()
    }
}

// Shaders::SetUniformMat4Array
pub(crate) unsafe extern "C" fn shaders_set_uniform_mat4_array(
    this: Ptr,
    var_name: Ptr,
    transforms: Ptr,
) {
    unsafe {
        let var_id: i32 = ffi::shaders_return_shader_variable(
            this,
            var_name,
            *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>(),
        );
        ffi::shaders_set_uniform_mat4_array(this, var_id, transforms);
    }
}

// Shaders::SetUniformMat4Array
pub(crate) unsafe extern "C" fn shaders_set_uniform_mat4_array_2(
    this: Ptr,
    var_id: i32,
    transforms: Ptr,
) {
    unsafe {
        if var_id == 1i32.wrapping_neg() {
            return;
        }
        if var_id >= 1073741824i32 {
            ffi::shaders_shadow_write(
                this,
                var_id,
                if view::elements::<64>(transforms).is_empty() {
                    NULL
                } else {
                    (view::elements::<64>(transforms).get(0i32 as u64)).add(MAT4_ENTRIES)
                },
                view::elements::<64>(transforms).len() as i32,
                4i32,
                4i32,
                false,
            );
            return;
        }
        if !ffi::use_vulkan() {
            gl(|gl| {
                gl.UniformMatrix4fv(
                    var_id,
                    view::elements::<64>(transforms).len() as i32,
                    0i32 as u8,
                    ((view::elements::<64>(transforms).get(0i32 as u64)).add(MAT4_ENTRIES)).cast(),
                )
            });
        }
    }
}

// Shaders::SetUniformVec3Array
pub(crate) unsafe extern "C" fn shaders_set_uniform_vec3_array(this: Ptr, var_name: Ptr, val: Ptr) {
    unsafe {
        let var_id: i32 = ffi::shaders_return_shader_variable(
            this,
            var_name,
            *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>(),
        );
        ffi::shaders_set_uniform_vec3_array(this, var_id, val);
    }
}

// Shaders::SetUniformVec3Array
pub(crate) unsafe extern "C" fn shaders_set_uniform_vec3_array_2(this: Ptr, var_id: i32, val: Ptr) {
    unsafe {
        if var_id == 1i32.wrapping_neg() {
            return;
        }
        if var_id >= 1073741824i32 {
            ffi::shaders_shadow_write(
                this,
                var_id,
                if view::elements::<12>(val).is_empty() {
                    NULL
                } else {
                    (view::elements::<12>(val).get(0i32 as u64)).add(VEC3_ENTRIES)
                },
                view::elements::<12>(val).len() as i32,
                1i32,
                3i32,
                false,
            );
            return;
        }
        if !ffi::use_vulkan() {
            gl(|gl| {
                gl.Uniform3fv(
                    var_id,
                    view::elements::<12>(val).len() as i32,
                    ((view::elements::<12>(val).get(0i32 as u64)).add(VEC3_ENTRIES)).cast(),
                )
            });
        }
    }
}

// Shaders::ResetVRAM
pub(crate) unsafe extern "C" fn shaders_reset_vram(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(SHADERS_SHADERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<248>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<248>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let shader: Ptr = view::cursor(begin1);
                    {
                        *shader.add(SHADER_GL_SHADER).cast::<u32>() = 4294967294u32;
                    }
                }
                view::advance_cursor(begin1, 248);
            }
        }
        {
            let range1_2: Ptr = this.add(SHADERS_PROGRAMS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<400>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<400>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let program: Ptr = view::cursor(begin1_2);
                    {
                        *program.add(PROGRAM_GL_PROGRAM).cast::<u32>() = 4294967294u32;
                        ffi::sherwood_v3_table_clear(program.add(PROGRAM_ATTRIB_ADDRESS_CACHE));
                        ffi::sherwood_v3_table_clear(program.add(PROGRAM_UNIFORM_ADDRESS_CACHE));
                        ffi::sherwood_v3_table_clear_2(program.add(PROGRAM_UNIFORM_VALUE_CACHE));
                        ffi::sherwood_v3_table_clear_3(program.add(PROGRAM_UNIFORM_OFFSET_CACHE));
                    }
                }
                view::advance_cursor(begin1_2, 400);
            }
        }
    }
}

// Shaders::GetUBOBindIndex
pub(crate) unsafe extern "C" fn shaders_get_ubo_bind_index(
    this: Ptr,
    shader_id: i32,
    name: Ptr,
) -> i32 {
    unsafe {
        if !((shader_id >= 0i32)
            && (shader_id < (view::elements::<400>(this.add(SHADERS_PROGRAMS)).len() as i32)))
        {
            {
                crate::logging::Line::new(FATAL, b"__", b"shaders.cpp", 1689)
                    .bytes(
                        b"Failed assert \x22shader_id >= 0 && shader_id < (int)programs.size()\x22",
                    )
                    .newline();
            }
        }
        let program: Ptr = view::elements::<400>(this.add(SHADERS_PROGRAMS)).get(shader_id as u64);
        if !(*program.add(PROGRAM_GL_PROGRAM).cast::<u32>() != 4294967294u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"shaders.cpp", 1691)
                    .bytes(b"Failed assert \x22program->gl_program != UNLOADED_SHADER_ID\x22")
                    .newline();
            }
        }
        let key_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let key_value = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            key_value_storage.create(|dst| {
                ffi::std_add_2(
                    dst,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"#block "));
                    }),
                    name,
                );
            })
        };
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::sherwood_v3_table_find(dst, program.add(PROGRAM_UNIFORM_ADDRESS_CACHE), key_value);
        });
        if {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_equal(
                iter,
                tmp_4.create(|dst| {
                    ffi::sherwood_v3_table_end(dst, program.add(PROGRAM_UNIFORM_ADDRESS_CACHE));
                }),
            )
        } {
            let program_handle: i32 = *program.add(PROGRAM_GL_PROGRAM).cast::<u32>() as i32;
            let mut block_index: u32 = 0u32;
            if ffi::use_vulkan() {
                let b: i32 = ffi::vk_programs_block_index(
                    *program.add(PROGRAM_GL_PROGRAM).cast::<u32>(),
                    name,
                );
                block_index = if b < 0i32 { 4294967295u32 } else { b as u32 };
            } else {
                block_index = gl(|gl| gl.GetUniformBlockIndex(program_handle as u32, name.cast()));
            }
            *(ffi::flat_hash_map_at(program.add(PROGRAM_UNIFORM_ADDRESS_CACHE), key_value))
                .cast::<i32>() = block_index as i32;
            block_index as i32
        } else {
            *ffi::templated_iterator_get(iter)
                .add(PAIR_SECOND)
                .cast::<i32>()
        }
    }
}

// Shaders::SetUniformVec4
pub(crate) unsafe extern "C" fn shaders_set_uniform_vec4(this: Ptr, var_name: Ptr, data_vec: Ptr) {
    unsafe {
        let var_id: i32 = ffi::shaders_return_shader_variable(
            this,
            var_name,
            *this.add(SHADERS_BOUND_PROGRAM).cast::<i32>(),
        );
        ffi::shaders_set_uniform_vec4(this, var_id, data_vec);
    }
}

// Shaders::SetUniformVec4
pub(crate) unsafe extern "C" fn shaders_set_uniform_vec4_2(this: Ptr, var_id: i32, data_vec: Ptr) {
    unsafe {
        if var_id == 1i32.wrapping_neg() {
            return;
        }
        let data: Ptr = data_vec;
        ffi::shaders_set_uniform_vec4_2(this, var_id, data);
    }
}

// Shaders::SetUniformVec4
pub(crate) unsafe extern "C" fn shaders_set_uniform_vec4_3(this: Ptr, mut var_id: i32, data: Ptr) {
    unsafe {
        if var_id == 1i32.wrapping_neg() {
            return;
        }
        if var_id >= 1073741824i32 {
            ffi::shaders_shadow_write(this, var_id, data, 1i32, 1i32, 4i32, false);
            return;
        }
        if data == NULL {
            {
                crate::logging::Line::new(ERROR, b"__", b"shaders.cpp", 1739)
                    .bytes(b"Data pointer is null.")
                    .newline();
            }
            return;
        }
        let value: Ptr = ffi::flat_hash_map_at_5(
            (view::elements::<400>(this.add(SHADERS_PROGRAMS))
                .get(*this.add(SHADERS_BOUND_PROGRAM).cast::<i32>() as u64))
            .add(PROGRAM_UNIFORM_VALUE_CACHE),
            (&raw mut var_id).cast::<u8>(),
        );
        let mut changed: bool = false;
        if view::elements::<4>(value).len() != (4i32 as u64) {
            ffi::vector_resize_2(value, 4i32 as u64);
            changed = true;
        }
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    if *(view::elements::<4>(value).get(i as u64)).cast::<f32>()
                        != *(array_element::<4>(data, i as isize)).cast::<f32>()
                    {
                        changed = true;
                        *(view::elements::<4>(value).get(i as u64)).cast::<f32>() =
                            *(array_element::<4>(data, i as isize)).cast::<f32>();
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if changed && !ffi::use_vulkan() {
            gl(|gl| gl.Uniform4fv(var_id, 1i32, data.cast()));
        }
    }
}

// GetShaderPath
pub(crate) unsafe extern "C" fn get_shader_path(
    output: Ptr,
    shader_name: Ptr,
    shader_dir_path: Ptr,
    type_value: u32,
) -> Ptr {
    unsafe {
        {
            match type_value as i32 {
                key if key == (VERTEX as i32) => {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::std_add_2(
                        output,
                        tmp.create(|dst| {
                            ffi::std_add_6(dst, shader_dir_path, shader_name);
                        }),
                        c_text(c".vert"),
                    );
                    output
                }
                key if key == (FRAGMENT as i32) => {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::std_add_2(
                        output,
                        tmp_2.create(|dst| {
                            ffi::std_add_6(dst, shader_dir_path, shader_name);
                        }),
                        c_text(c".frag"),
                    );
                    output
                }
                key if key == (GEOM as i32) => {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::std_add_2(
                        output,
                        tmp_3.create(|dst| {
                            ffi::std_add_6(dst, shader_dir_path, shader_name);
                        }),
                        c_text(c".geom"),
                    );
                    output
                }
                key if key == (TESS_EVAL as i32) => {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::std_add_2(
                        output,
                        tmp_4.create(|dst| {
                            ffi::std_add_6(dst, shader_dir_path, shader_name);
                        }),
                        c_text(c".tess_eval"),
                    );
                    output
                }
                key if key == (TESS_CTRL as i32) => {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::std_add_2(
                        output,
                        tmp_5.create(|dst| {
                            ffi::std_add_6(dst, shader_dir_path, shader_name);
                        }),
                        c_text(c".tess_ctrl"),
                    );
                    output
                }
                _ => {
                    ffi::init_basic_string_2(output, c_text(c""));
                    output
                }
            }
        }
    }
}

/// Copy the optional dump name for the live diagnostic shader inspector.
pub(crate) unsafe fn stage_dump_name(out: Ptr, this: Ptr, program: i32, stage: i32) {
    unsafe {
        let programs = view::elements::<400>(this.add(SHADERS_PROGRAMS));
        if program as u64 >= programs.len() || stage as u32 >= K_MAX_SHADER_TYPES {
            return crate::text::empty(out);
        }
        let ids = programs
            .get(program as u64)
            .add(PROGRAM_SHADER_IDS)
            .cast::<i32>();
        let id = ids.add(stage as usize).read();
        let shaders = view::elements::<248>(this.add(SHADERS_SHADERS));
        if (id as u64) < shaders.len() {
            crate::text::copy(out, shaders.get(id as u64).add(SHADER_DUMP_NAME));
        } else {
            crate::text::empty(out);
        }
    }
}
