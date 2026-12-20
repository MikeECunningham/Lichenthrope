//! Graphics/text from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: text.cpp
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
#[path = "bindings/text.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const TEXT_CANVAS_WIDTH: usize = 4;
const TEXT_CANVAS_HEIGHT: usize = 8;
const TEXT_CANVAS_PIXELS: usize = 16;
const TEXT_CANVAS_PEN_COLOR: usize = 0;
const PEN_COLOR_R: usize = 0;
const PEN_COLOR_G: usize = 1;
const PEN_COLOR_B: usize = 2;
const PEN_COLOR_A: usize = 3;
const TEXT_CANVAS_TEXTURE_IMPL_PEN_ROTATION: usize = 88;
const TEXT_CANVAS_TEXTURE_IMPL_PEN: usize = 72;
const PEN_X: usize = 0;
const PEN_Y: usize = 8;
const TEXT_CANVAS_TEXTURE_IMPL: usize = 0;
const TEXT_CANVAS_TEXTURE_IMPL_TEXT_CANVAS: usize = 32;
const TEXT_CANVAS_TEXTURE_IMPL_BGRA_BLOCK: usize = 0;
const TEXT_CANVAS_TEXTURE_IMPL_TEXTURE_REF: usize = 24;
const ROTATION_XX: usize = 0;
const ROTATION_XY: usize = 8;
const ROTATION_YX: usize = 16;
const ROTATION_YY: usize = 24;
const TEXT_METRICS_ADVANCE: usize = 0;
const TEXT_METRICS_BOUNDS: usize = 8;
const CANVAS_TEXT_STYLE_FONT_FACE_ID: usize = 0;
const CANVAS_TEXT_STYLE_ALIGNMENT: usize = 4;
const TEXT_CANVAS_TEXTURE_DEBUG_DRAW_BILLBOARD_ID: usize = 8;
const AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER_SETUP: usize = 108216;
const AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER: usize = 17944;
const AS_TEXT_CONTEXT_ATLASES: usize = 16;
const CACHED_TEXT_ATLASES_NUM_ATLASES: usize = 0;
const CACHED_TEXT_ATLASES_CACHED: usize = 8;
const CACHED_TEXT_ATLAS_PATH: usize = 0;
const CACHED_TEXT_ATLAS_PIXEL_HEIGHT: usize = 512;
const CACHED_TEXT_ATLAS_FLAGS: usize = 516;
const CACHED_TEXT_ATLAS_ATLAS: usize = 520;
const AS_TEXT_CONTEXT_FONT_RENDERER: usize = 0;
const TEXT_ATLAS_RENDERER_NUM_CHARACTERS: usize = 0;
const AS_TEXT_CONTEXT_GRAPHICS: usize = 8;
const TEXT_METRICS_ASCENDER_RATIO: usize = 24;
const CHARACTER_INFO_LOWERCASE: usize = 4;
const CHARACTER_INFO_CODEPOINT: usize = 0;
const CHARACTER_INFO_WIDTH: usize = 8;
const CHARACTER_INFO_POS: usize = 20;
const CHARACTER_INFO_HEIGHT: usize = 12;
const TEXT_ATLAS_ALPHABET: usize = 8;
const CHARACTER_INFO_ADVANCE_X: usize = 16;
const CHARACTER_INFO_BEARING: usize = 28;
const TEXT_ATLAS_ATLAS_DIMS: usize = 0;
const TEXT_ATLAS_TEXTURE: usize = 32;
const TEXT_ATLAS_PIXEL_HEIGHT: usize = 36;
const TEXT_ATLAS_RENDERER_SHADER_ID: usize = 90248;
const TEXT_ATLAS_RENDERER_SHADER_ATTRIB_VERT_COORD: usize = 90252;
const TEXT_ATLAS_RENDERER_SHADER_ATTRIB_TEX_COORD: usize = 90256;
const TEXT_ATLAS_RENDERER_UNIFORM_MVP_MAT: usize = 90260;
const TEXT_ATLAS_RENDERER_UNIFORM_COLOR: usize = 90264;
const TEXT_ATLAS_RENDERER_INDEX_VBO: usize = 90184;
const TEXT_ATLAS_RENDERER_VERT_VBO: usize = 90120;
const TEXT_ATLAS_RENDERER_VERTS: usize = 24580;
const TEXT_ATLAS_RENDERER_INDICES: usize = 4;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GL_STATE_DEPTH_TEST: usize = 0;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const RCB_RENDER: u32 = 2u32;
const TMF_DRAW: u32 = 2u32;
const TMF_AUTO_NEWLINE: u32 = 4u32;
const TMF_METRICS: u32 = 1u32;
const INFO_HEIGHT: u32 = 2u32;
const RCB_METRIC: u32 = 1u32;
const RIGHT: u32 = 3u32;
const K_PREMULTIPLIED: u32 = 0u32;
const AS_OBJ_VALUE: u32 = 2u32;
const AS_OBJ_APP_CLASS_CD: u32 = 1792u32;
const AS_BEHAVE_CONSTRUCT: u32 = 0u32;
const AS_BEHAVE_DESTRUCT: u32 = 2u32;
const AS_OBJ_POD: u32 = 8u32;
const AS_OBJ_APP_CLASS_CA: u32 = 2816u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const K_SMALL_LOWERCASE: u32 = 1u32;
const AS_CALL_THISCALL_ASGLOBAL: u32 = 2u32;
const FATAL: u32 = 32u32;
const INFO_ASCENDER: u32 = 0u32;
const K_TEXT_SHADOW: u32 = 1u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_STREAM: u32 = 16u32;
const K_VBO_FRAME: u32 = 64u32;
const K_VBO_ELEMENT: u32 = 1u32;

// TextCanvas::width
pub(crate) unsafe extern "C" fn text_canvas_width(this: Ptr) -> i32 {
    unsafe { *this.add(TEXT_CANVAS_WIDTH).cast::<i32>() }
}

// TextCanvas::height
pub(crate) unsafe extern "C" fn text_canvas_height(this: Ptr) -> i32 {
    unsafe { *this.add(TEXT_CANVAS_HEIGHT).cast::<i32>() }
}

// TextCanvas::Create
pub(crate) unsafe extern "C" fn text_canvas_create(this: Ptr, width: i32, height: i32) {
    unsafe {
        *this.add(TEXT_CANVAS_WIDTH).cast::<i32>() = width;
        *this.add(TEXT_CANVAS_HEIGHT).cast::<i32>() = height;
        // Allocate 4 bytes per pixel
        {
            let tmp = std::pin::pin!(Storage::<1>::new(None));
            ffi::vector_resize(
                this.add(TEXT_CANVAS_PIXELS),
                ((*this.add(TEXT_CANVAS_WIDTH).cast::<i32>())
                    .wrapping_mul(*this.add(TEXT_CANVAS_HEIGHT).cast::<i32>()))
                .wrapping_mul(4i32) as u64,
                tmp.put(0i32 as u8),
            );
        }
        *this
            .add(TEXT_CANVAS_PEN_COLOR)
            .add(PEN_COLOR_R)
            .cast::<u8>() = 0i32 as u8;
        *this
            .add(TEXT_CANVAS_PEN_COLOR)
            .add(PEN_COLOR_G)
            .cast::<u8>() = 0i32 as u8;
        *this
            .add(TEXT_CANVAS_PEN_COLOR)
            .add(PEN_COLOR_B)
            .cast::<u8>() = 0i32 as u8;
        *this
            .add(TEXT_CANVAS_PEN_COLOR)
            .add(PEN_COLOR_A)
            .cast::<u8>() = 255i32 as u8;
    }
}

// max
pub(crate) unsafe extern "C" fn max(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

// The live canvas owns the RGBA bytes for the duration of this draw.
pub(super) unsafe fn text_canvas_add_bitmap(
    this: Ptr,
    x: i32,
    y: i32,
    bitmap: &super::glyph::Bitmap,
) {
    unsafe {
        let dim = this.add(TEXT_CANVAS_WIDTH).cast::<[i32; 2]>().read();
        let ink = this.add(TEXT_CANVAS_PEN_COLOR).cast::<[u8; 4]>().read();
        let bytes = view::elements::<1>(this.add(TEXT_CANVAS_PIXELS)).write_slice();
        bitmap.composite(bytes, dim, [x, y], ink);
    }
}

// TextCanvas::GetBGRA
pub(crate) unsafe extern "C" fn text_canvas_get_bgra(this: Ptr, mem_to_fill: Ptr) {
    unsafe {
        let num_pixels: u32 = view::elements::<1>(this.add(TEXT_CANVAS_PIXELS)).len() as u32;
        ffi::vector_resize_2(mem_to_fill, num_pixels as u64);
        {
            let mut i: u32 = 0i32 as u32;
            while i < num_pixels {
                {
                    *(ffi::vector_at(mem_to_fill, i as u64)).cast::<u8>() =
                        *(view::elements::<1>(this.add(TEXT_CANVAS_PIXELS)).get(i as u64))
                            .cast::<u8>();
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// TextCanvas::Clear
pub(crate) unsafe extern "C" fn text_canvas_clear(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(TEXT_CANVAS_PIXELS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<1>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<1>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let pixel: Ptr = view::cursor(begin1);
                    {
                        *pixel.cast::<u8>() = 0i32 as u8;
                    }
                }
                view::advance_cursor(begin1, 1);
            }
        }
    }
}

// TextCanvas::SetPenColor
pub(crate) unsafe extern "C" fn text_canvas_set_pen_color(
    this: Ptr,
    r: i32,
    g: i32,
    b: i32,
    a: i32,
) {
    unsafe {
        *this
            .add(TEXT_CANVAS_PEN_COLOR)
            .add(PEN_COLOR_R)
            .cast::<u8>() = r as u8;
        *this
            .add(TEXT_CANVAS_PEN_COLOR)
            .add(PEN_COLOR_G)
            .cast::<u8>() = g as u8;
        *this
            .add(TEXT_CANVAS_PEN_COLOR)
            .add(PEN_COLOR_B)
            .cast::<u8>() = b as u8;
        *this
            .add(TEXT_CANVAS_PEN_COLOR)
            .add(PEN_COLOR_A)
            .cast::<u8>() = a as u8;
    }
}

// CreateTextureFromBGRABlock
pub(crate) unsafe extern "C" fn create_texture_from_bgra_block(
    output: Ptr,
    bgra_block: Ptr,
    width: i32,
    height: i32,
) -> Ptr {
    unsafe {
        let texture_ref_storage = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let texture_ref = texture_ref_storage.create(|dst| {
            ffi::textures_make_texture(
                dst,
                ffi::textures_instance(),
                width,
                height,
                6408i32,
                6408i32,
                true,
            );
        });
        ffi::textures_update_region(
            ffi::textures_instance(),
            texture_ref,
            0i32,
            0i32,
            0i32,
            width,
            height,
            6408i32 as u32,
            5121i32 as u32,
            view::elements::<1>(bgra_block).get(0i32 as u64),
        );
        ffi::textures_generate_mipmap(ffi::textures_instance(), texture_ref);
        ffi::init_texture_ref(output, texture_ref);
        output
    }
}

// TextCanvasTextureImpl::TextCanvasTextureImpl
pub(crate) unsafe extern "C" fn initialize_text_canvas_texture_impl_text_canvas_texture_impl(
    this: Ptr,
) {
    unsafe {
        *this
            .add(TEXT_CANVAS_TEXTURE_IMPL_PEN_ROTATION)
            .cast::<f32>() = 0.0f32;
        *this
            .add(TEXT_CANVAS_TEXTURE_IMPL_PEN)
            .add(PEN_X)
            .cast::<i64>() = 0i32 as i64;
        *this
            .add(TEXT_CANVAS_TEXTURE_IMPL_PEN)
            .add(PEN_Y)
            .cast::<i64>() = 0i32 as i64;
    }
}

// TextCanvasTexture::Create
pub(crate) unsafe extern "C" fn text_canvas_texture_create(this: Ptr, width: i32, height: i32) {
    unsafe {
        let text_canvas: Ptr = (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
            .add(TEXT_CANVAS_TEXTURE_IMPL_TEXT_CANVAS);
        let bgra_block: Ptr = (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
            .add(TEXT_CANVAS_TEXTURE_IMPL_BGRA_BLOCK);
        let texture_ref: Ptr = (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
            .add(TEXT_CANVAS_TEXTURE_IMPL_TEXTURE_REF);
        ffi::text_canvas_create(text_canvas, width, height);
        ffi::text_canvas_get_bgra(text_canvas, bgra_block);
        {
            let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                texture_ref,
                tmp.create(|dst| {
                    ffi::create_texture_from_bgra_block(dst, bgra_block, width, height);
                }),
            );
        }
        ffi::textures_set_texture_name(
            ffi::textures_instance(),
            texture_ref,
            c_text(c"Text Canvas Texture"),
        );
    }
}

// FillTextureFromBGRABlock
pub(crate) unsafe extern "C" fn fill_texture_from_bgra_block(
    texture_ref: Ptr,
    bgra_block: Ptr,
    width: i32,
    height: i32,
) {
    unsafe {
        ffi::textures_update_region(
            ffi::textures_instance(),
            texture_ref,
            0i32,
            0i32,
            0i32,
            width,
            height,
            6408i32 as u32,
            5121i32 as u32,
            view::elements::<1>(bgra_block).get(0i32 as u64),
        );
        ffi::textures_generate_mipmap(ffi::textures_instance(), texture_ref);
    }
}

// TextCanvasTexture::UploadTextCanvasToTexture
pub(crate) unsafe extern "C" fn text_canvas_texture_upload_text_canvas_to_texture(this: Ptr) {
    unsafe {
        let text_canvas: Ptr = (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
            .add(TEXT_CANVAS_TEXTURE_IMPL_TEXT_CANVAS);
        let bgra_block: Ptr = (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
            .add(TEXT_CANVAS_TEXTURE_IMPL_BGRA_BLOCK);
        let texture_ref: Ptr = (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
            .add(TEXT_CANVAS_TEXTURE_IMPL_TEXTURE_REF);
        ffi::text_canvas_get_bgra(text_canvas, bgra_block);
        ffi::fill_texture_from_bgra_block(
            texture_ref,
            bgra_block,
            ffi::text_canvas_width(text_canvas),
            ffi::text_canvas_height(text_canvas),
        );
    }
}

// TextCanvasTexture::ClearTextCanvas
pub(crate) unsafe extern "C" fn text_canvas_texture_clear_text_canvas(this: Ptr) {
    unsafe {
        ffi::text_canvas_clear(
            (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                .add(TEXT_CANVAS_TEXTURE_IMPL_TEXT_CANVAS),
        );
    }
}

// TextCanvasTexture::SetPenPosition
pub(crate) unsafe extern "C" fn text_canvas_texture_set_pen_position(this: Ptr, point: Ptr) {
    unsafe {
        *(((*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
            .add(TEXT_CANVAS_TEXTURE_IMPL_PEN))
        .add(PEN_X))
        .cast::<i64>() = (*(point.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
            * 64_f32) as i64;
        *(((*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
            .add(TEXT_CANVAS_TEXTURE_IMPL_PEN))
        .add(PEN_Y))
        .cast::<i64>() = (-(*(point.wrapping_offset((1i32 as isize).wrapping_mul(4)))
            .cast::<f32>())
            * 64_f32) as i64;
    }
}

// TextCanvasTexture::GetPenPosition
pub(crate) unsafe extern "C" fn text_canvas_texture_get_pen_position(
    this: Ptr,
) -> crate::view::Components<2> {
    unsafe {
        view::Components::<2>([
            ((*(((*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                .add(TEXT_CANVAS_TEXTURE_IMPL_PEN))
            .add(PEN_X))
            .cast::<i64>() as f32)
                / 64.0f32),
            (((*(((*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                .add(TEXT_CANVAS_TEXTURE_IMPL_PEN))
            .add(PEN_Y))
            .cast::<i64>())
            .wrapping_neg() as f32)
                / 64.0f32),
        ])
    }
}

// TextCanvasTexture::AddText
pub(crate) unsafe extern "C" fn text_canvas_texture_add_text(
    this: Ptr,
    str_value: Ptr,
    length: i32,
    style: Ptr,
    char_limit: u32,
) {
    unsafe {
        let metrics_storage = std::pin::pin!(Storage::<28>::new(None));
        let metrics = metrics_storage.create(|dst| {
            zero_bytes(dst, 28);
        });
        ffi::text_canvas_texture_render_text(
            this, str_value, length, style, metrics, TMF_DRAW, char_limit,
        );
    }
}

// TextCanvasTexture::AddTextMultiline
pub(crate) unsafe extern "C" fn text_canvas_texture_add_text_multiline(
    this: Ptr,
    str_value: Ptr,
    length: i32,
    style: Ptr,
    char_limit: u32,
) {
    unsafe {
        let metrics_storage = std::pin::pin!(Storage::<28>::new(None));
        let metrics = metrics_storage.create(|dst| {
            zero_bytes(dst, 28);
        });
        ffi::text_canvas_texture_render_text(
            this,
            str_value,
            length,
            style,
            metrics,
            ((TMF_DRAW as i32) | (TMF_AUTO_NEWLINE as i32)) as u32,
            char_limit,
        );
    }
}

// TextCanvasTexture::GetTextMetricsInfo
pub(crate) unsafe extern "C" fn text_canvas_texture_get_text_metrics_info(
    this: Ptr,
    str_value: Ptr,
    length: i32,
    style: Ptr,
    metrics: Ptr,
    char_limit: u32,
) {
    unsafe {
        ffi::text_canvas_texture_render_text(
            this,
            str_value,
            length,
            style,
            metrics,
            TMF_METRICS,
            char_limit,
        );
    }
}

// FTMatrixFromAngle
pub(crate) unsafe extern "C" fn ft_matrix_from_angle(matrix: Ptr, degrees: f32) {
    unsafe {
        let angle: f32 = (degrees / 180.0f32) * 3.141_592_7_f32;
        *matrix.add(ROTATION_XX).cast::<i64>() = (ffi::std_cos(angle) * 65536_f32) as i64;
        *matrix.add(ROTATION_XY).cast::<i64>() = (-ffi::std_sin(angle) * 65536_f32) as i64;
        *matrix.add(ROTATION_YX).cast::<i64>() = (ffi::std_sin(angle) * 65536_f32) as i64;
        *matrix.add(ROTATION_YY).cast::<i64>() = (ffi::std_cos(angle) * 65536_f32) as i64;
    }
}

// ClearTextMetrics
pub(crate) unsafe extern "C" fn clear_text_metrics(metrics: Ptr) {
    unsafe {
        *metrics.add(TEXT_METRICS_ADVANCE).cast::<i32>() = 0i32;
        *metrics
            .add(TEXT_METRICS_ADVANCE)
            .wrapping_add(4)
            .cast::<i32>() = 0i32;
        *metrics.add(TEXT_METRICS_BOUNDS).cast::<i32>() = 2147483647i32;
        *metrics
            .add(TEXT_METRICS_BOUNDS)
            .wrapping_add(4)
            .cast::<i32>() = 2147483647i32.wrapping_neg().wrapping_sub(1i32);
        *metrics
            .add(TEXT_METRICS_BOUNDS)
            .wrapping_add(8)
            .cast::<i32>() = 2147483647i32;
        *metrics
            .add(TEXT_METRICS_BOUNDS)
            .wrapping_add(12)
            .cast::<i32>() = 2147483647i32.wrapping_neg().wrapping_sub(1i32);
    }
}

pub(super) unsafe fn apply_glyph_slot_to_text_metrics(metrics: Ptr, glyph: &super::glyph::Glyph) {
    // TextMetrics starts with two advance coordinates and four bounds.
    glyph.include(unsafe { &mut *metrics.cast::<[i32; 6]>() });
}

// TextCanvasTexture::RenderText
pub(crate) unsafe extern "C" fn text_canvas_texture_render_text(
    this: Ptr,
    str_value: Ptr,
    length: i32,
    style: Ptr,
    metrics: Ptr,
    mode: u32,
    char_limit: u32,
) {
    unsafe {
        let utf32_string_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let utf32_string = utf32_string_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let begin = str_value;
            let end = str_value.wrapping_offset(length as isize);
            if !begin.is_null() && begin < end {
                let bytes = std::slice::from_raw_parts(
                    begin,
                    (end as usize).saturating_sub(begin as usize),
                );
                let valid = match std::str::from_utf8(bytes) {
                    Ok(value) => value,
                    Err(error) => {
                        eprintln!(
                            "UI text truncated at invalid UTF-8 byte {}",
                            error.valid_up_to()
                        );
                        std::str::from_utf8_unchecked(&bytes[..error.valid_up_to()])
                    }
                };
                let chars: Vec<u32> = valid.chars().map(u32::from).collect();
                ffi::text_scalars(
                    utf32_string,
                    chars.as_ptr().cast_mut().cast(),
                    chars.len() as u64,
                );
            }
        }
        let font_renderer: Ptr = ffi::font_renderer_instance();
        let matrix_storage = std::pin::pin!(Storage::<32>::new(None));
        let matrix = matrix_storage.create(|dst| {
            zero_bytes(dst, 32);
        });
        ffi::ft_matrix_from_angle(
            matrix,
            *((*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                .add(TEXT_CANVAS_TEXTURE_IMPL_PEN_ROTATION))
            .cast::<f32>(),
        );
        let orig_pen_x: i32 = *(((*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
            .add(TEXT_CANVAS_TEXTURE_IMPL_PEN))
        .add(PEN_X))
        .cast::<i64>() as i32;
        let line_height: i32 = ffi::font_renderer_get_font_info(
            font_renderer,
            *style.add(CANVAS_TEXT_STYLE_FONT_FACE_ID).cast::<i32>(),
            INFO_HEIGHT,
        );
        let mut line_start: i32 = 0i32;
        let zero_vec_storage = std::pin::pin!(Storage::<16>::new(None));
        let zero_vec = zero_vec_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(PEN_X).cast::<i64>() = 0i32 as i64;
            };
        });
        ffi::clear_text_metrics(metrics);
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) <= view::elements::<4>(utf32_string).len() {
                {
                    if ((i as u64) == view::elements::<4>(utf32_string).len())
                        || (*(view::elements::<4>(utf32_string).get(i as u64)).cast::<u32>()
                            == (10i8 as u32))
                    {
                        let line_metrics_storage = std::pin::pin!(Storage::<28>::new(None));
                        let line_metrics = line_metrics_storage.create(|dst| {
                            zero_bytes(dst, 28);
                        });
                        let mut need_to_reset: bool = true;
                        let mut next_end_id: i32 = 0i32;
                        // Create newlines when the lines are too long.
                        // This includes the entire string, not just what we want to show based on
                        // char limit
                        while need_to_reset {
                            ffi::clear_text_metrics(line_metrics);
                            need_to_reset = false;
                            {
                                let mut j: u32 = line_start as u32;
                                'cycle_3: while j < i {
                                    {
                                        ffi::font_renderer_set_transform(
                                            font_renderer,
                                            *style
                                                .add(CANVAS_TEXT_STYLE_FONT_FACE_ID)
                                                .cast::<i32>(),
                                            matrix,
                                            zero_vec,
                                        );
                                        let slot_2 = ffi::font_renderer_render_character_bitmap(
                                            font_renderer,
                                            *style
                                                .add(CANVAS_TEXT_STYLE_FONT_FACE_ID)
                                                .cast::<i32>(),
                                            *(view::elements::<4>(utf32_string).get(j as u64))
                                                .cast::<u32>(),
                                            RCB_METRIC,
                                        );
                                        ffi::apply_glyph_slot_to_text_metrics(
                                            line_metrics,
                                            &slot_2,
                                        );
                                        if (mode & TMF_AUTO_NEWLINE) != 0u32 {
                                            if ((*line_metrics
                                                .add(TEXT_METRICS_ADVANCE)
                                                .cast::<i32>()
                                                as i64)
                                                .wrapping_add(
                                                    *(((*this
                                                        .add(TEXT_CANVAS_TEXTURE_IMPL)
                                                        .cast::<Ptr>())
                                                    .add(TEXT_CANVAS_TEXTURE_IMPL_PEN))
                                                    .add(PEN_X))
                                                    .cast::<i64>(),
                                                ))
                                            .wrapping_add(slot_2.metrics.width)
                                                >= ((ffi::text_canvas_width(
                                                    (*this
                                                        .add(TEXT_CANVAS_TEXTURE_IMPL)
                                                        .cast::<Ptr>())
                                                    .add(TEXT_CANVAS_TEXTURE_IMPL_TEXT_CANVAS),
                                                ))
                                                .wrapping_mul(64i32)
                                                    as i64)
                                            {
                                                {
                                                    let mut k: i32 = j as i32;
                                                    'cycle_4: while k > 0i32 {
                                                        {
                                                            if *(view::elements::<4>(utf32_string)
                                                                .get(k as u64))
                                                            .cast::<u32>()
                                                                == (32i8 as u32)
                                                            {
                                                                j = k as u32;
                                                                break 'cycle_4;
                                                            }
                                                        }
                                                        k = k.wrapping_sub(1i32);
                                                    }
                                                }
                                                need_to_reset = true;
                                                next_end_id = j as i32;
                                                break 'cycle_3;
                                            }
                                        }
                                    }
                                    j = j.wrapping_add(1u32);
                                }
                            }
                            if need_to_reset {
                                i = next_end_id as u32;
                            }
                        }
                        {
                            match *style.add(CANVAS_TEXT_STYLE_ALIGNMENT).cast::<u32>() as i32 {
                                key if key == (RIGHT as i32) => {
                                    if (mode & TMF_DRAW) != 0u32 {
                                        *(((*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                                            .add(TEXT_CANVAS_TEXTURE_IMPL_PEN))
                                        .add(PEN_X))
                                        .cast::<i64>() = ((ffi::text_canvas_width(
                                            (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                                                .add(TEXT_CANVAS_TEXTURE_IMPL_TEXT_CANVAS),
                                        ))
                                        .wrapping_mul(64i32))
                                        .wrapping_sub(
                                            *line_metrics
                                                .add(TEXT_METRICS_BOUNDS)
                                                .wrapping_add(4)
                                                .cast::<i32>(),
                                        )
                                            as i64;
                                    }
                                    *metrics.add(TEXT_METRICS_ADVANCE).cast::<i32>() =
                                        (*line_metrics
                                            .add(TEXT_METRICS_BOUNDS)
                                            .wrapping_add(4)
                                            .cast::<i32>())
                                        .wrapping_neg();
                                }
                                _ => {}
                            }
                        }
                        {
                            let mut j_2: u32 = line_start as u32;
                            while j_2 < i {
                                {
                                    if (mode & TMF_DRAW) != 0u32 {
                                        ffi::font_renderer_set_transform(
                                            font_renderer,
                                            *style
                                                .add(CANVAS_TEXT_STYLE_FONT_FACE_ID)
                                                .cast::<i32>(),
                                            matrix,
                                            (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                                                .add(TEXT_CANVAS_TEXTURE_IMPL_PEN),
                                        );
                                    } else {
                                        ffi::font_renderer_set_transform(
                                            font_renderer,
                                            *style
                                                .add(CANVAS_TEXT_STYLE_FONT_FACE_ID)
                                                .cast::<i32>(),
                                            matrix,
                                            zero_vec,
                                        );
                                    }
                                    let slot_3;
                                    if (mode & TMF_DRAW) != 0u32 {
                                        slot_3 = ffi::font_renderer_render_character_bitmap(
                                            font_renderer,
                                            *style
                                                .add(CANVAS_TEXT_STYLE_FONT_FACE_ID)
                                                .cast::<i32>(),
                                            *(view::elements::<4>(utf32_string).get(j_2 as u64))
                                                .cast::<u32>(),
                                            RCB_RENDER,
                                        );
                                        let bitmap = &slot_3.bitmap;
                                        if j_2 < char_limit {
                                            ffi::text_canvas_add_bitmap(
                                                (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                                                    .add(TEXT_CANVAS_TEXTURE_IMPL_TEXT_CANVAS),
                                                slot_3.bitmap.left,
                                                (slot_3.bitmap.top).wrapping_neg(),
                                                bitmap,
                                            );
                                            {
                                                let place = ((*this
                                                    .add(TEXT_CANVAS_TEXTURE_IMPL)
                                                    .cast::<Ptr>())
                                                .add(TEXT_CANVAS_TEXTURE_IMPL_PEN))
                                                .add(PEN_X);
                                                *place.cast::<i64>() = (*place.cast::<i64>())
                                                    .wrapping_add(slot_3.advance[0]);
                                            };
                                            {
                                                let place = ((*this
                                                    .add(TEXT_CANVAS_TEXTURE_IMPL)
                                                    .cast::<Ptr>())
                                                .add(TEXT_CANVAS_TEXTURE_IMPL_PEN))
                                                .add(PEN_Y);
                                                *place.cast::<i64>() = (*place.cast::<i64>())
                                                    .wrapping_add(slot_3.advance[1]);
                                            };
                                        }
                                    } else {
                                        slot_3 = ffi::font_renderer_render_character_bitmap(
                                            font_renderer,
                                            *style
                                                .add(CANVAS_TEXT_STYLE_FONT_FACE_ID)
                                                .cast::<i32>(),
                                            *(view::elements::<4>(utf32_string).get(j_2 as u64))
                                                .cast::<u32>(),
                                            RCB_METRIC,
                                        );
                                    }
                                    ffi::apply_glyph_slot_to_text_metrics(metrics, &slot_3);
                                }
                                j_2 = j_2.wrapping_add(1u32);
                            }
                        }
                        if (i as u64) != view::elements::<4>(utf32_string).len() {
                            {
                                let place = ((*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                                    .add(TEXT_CANVAS_TEXTURE_IMPL_PEN))
                                .add(PEN_Y);
                                *place.cast::<i64>() =
                                    (*place.cast::<i64>()).wrapping_sub(line_height as i64);
                            };
                            *(((*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                                .add(TEXT_CANVAS_TEXTURE_IMPL_PEN))
                            .add(PEN_X))
                            .cast::<i64>() = orig_pen_x as i64;
                            {
                                let place = metrics.add(TEXT_METRICS_ADVANCE).wrapping_add(4);
                                *place.cast::<i32>() =
                                    (*place.cast::<i32>()).wrapping_add(line_height);
                            };
                            *metrics.add(TEXT_METRICS_ADVANCE).cast::<i32>() = 0i32;
                        }
                        line_start = i.wrapping_add(1i32 as u32) as i32;
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// TextCanvasTexture::GetLetterPosXY

// Get the coordinates of the cursor after a given letter in an edit field

// TextCanvasTexture::GetCursorPos

// Get the cursor index given a mouse click position (text canvas space)

// TextCanvasTexture::DebugDrawBillboard
pub(crate) unsafe extern "C" fn text_canvas_texture_debug_draw_billboard(
    this: Ptr,
    pos: Ptr,
    scale: f32,
    lifespan_int: i32,
) {
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        ffi::text_canvas_texture_remove_debug_draw_billboard(this);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            *this
                .add(TEXT_CANVAS_TEXTURE_DEBUG_DRAW_BILLBOARD_ID)
                .cast::<i32>() = ffi::debug_draw_add_billboard(
                ffi::debug_draw_instance(),
                (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                    .add(TEXT_CANVAS_TEXTURE_IMPL_TEXTURE_REF),
                pos,
                scale,
                tmp.create(|dst| {
                    (view::Components::<4>::splat(1.0f32)).store(dst);
                }),
                K_PREMULTIPLIED,
                lifespan,
            );
        }
    }
}

// TextCanvasTexture::RemoveDebugDrawBillboard
pub(crate) unsafe extern "C" fn text_canvas_texture_remove_debug_draw_billboard(this: Ptr) {
    unsafe {
        if *this
            .add(TEXT_CANVAS_TEXTURE_DEBUG_DRAW_BILLBOARD_ID)
            .cast::<i32>()
            != 1i32.wrapping_neg()
        {
            ffi::debug_draw_remove(
                ffi::debug_draw_instance(),
                *this
                    .add(TEXT_CANVAS_TEXTURE_DEBUG_DRAW_BILLBOARD_ID)
                    .cast::<i32>(),
            );
            *this
                .add(TEXT_CANVAS_TEXTURE_DEBUG_DRAW_BILLBOARD_ID)
                .cast::<i32>() = 1i32.wrapping_neg();
        }
    }
}

// TextCanvasTexture::TextCanvasTexture
pub(crate) unsafe extern "C" fn initialize_text_canvas_texture_text_canvas_texture(this: Ptr) {
    unsafe {
        *this
            .add(TEXT_CANVAS_TEXTURE_DEBUG_DRAW_BILLBOARD_ID)
            .cast::<i32>() = 1i32.wrapping_neg();
        *this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>() = ffi::new_text_canvas_texture_impl();
    }
}

// TextCanvasTexture::~TextCanvasTexture
pub(crate) unsafe extern "C" fn destroy_text_canvas_texture_text_canvas_texture(this: Ptr) {
    unsafe {
        ffi::text_canvas_texture_remove_debug_draw_billboard(this);
        ffi::delete_text_canvas_texture_impl(*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>());
    }
}

// TextCanvasTexture::Reset
pub(crate) unsafe extern "C" fn text_canvas_texture_reset(this: Ptr) {
    unsafe {
        ffi::delete_text_canvas_texture_impl(*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>());
        *this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>() = ffi::new_text_canvas_texture_impl();
    }
}

// TextCanvasTexture::SetPenColor
pub(crate) unsafe extern "C" fn text_canvas_texture_set_pen_color(
    this: Ptr,
    r: i32,
    g: i32,
    b: i32,
    a: i32,
) {
    unsafe {
        ffi::text_canvas_set_pen_color(
            (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                .add(TEXT_CANVAS_TEXTURE_IMPL_TEXT_CANVAS),
            r,
            g,
            b,
            a,
        );
    }
}

// TextCanvasTexture::SetPenRotation
pub(crate) unsafe extern "C" fn text_canvas_texture_set_pen_rotation(this: Ptr, degrees: f32) {
    unsafe {
        *((*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
            .add(TEXT_CANVAS_TEXTURE_IMPL_PEN_ROTATION))
        .cast::<f32>() = degrees;
    }
}

// TextCanvasTexture::GetTexture
pub(crate) unsafe extern "C" fn text_canvas_texture_get_texture(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_texture_ref(
            output,
            (*this.add(TEXT_CANVAS_TEXTURE_IMPL).cast::<Ptr>())
                .add(TEXT_CANVAS_TEXTURE_IMPL_TEXTURE_REF),
        );
        output
    }
}

// ASGetFontFaceID
pub(crate) unsafe extern "C" fn as_get_font_face_id(path: Ptr, pixel_height: i32) -> i32 {
    unsafe {
        ffi::font_renderer_get_font_face_id(ffi::font_renderer_instance(), path, pixel_height)
    }
}

// TextStyleDefaultConstructor
pub(crate) unsafe extern "C" fn text_style_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_canvas_text_style(placement);
            placement
        };
    }
}

// TextStyledestructor
pub(crate) unsafe extern "C" fn text_styledestructor(_: Ptr) {}

// TextStyleAlignment
pub(crate) unsafe extern "C" fn text_style_alignment(alignment: i32, self_value: Ptr) {
    unsafe {
        *self_value.add(CANVAS_TEXT_STYLE_ALIGNMENT).cast::<u32>() = alignment as u32;
    }
}

// ASAddText
pub(crate) unsafe extern "C" fn as_add_text(
    tct: Ptr,
    str_value: Ptr,
    style: Ptr,
    char_count_output: u32,
) {
    unsafe {
        ffi::text_canvas_texture_add_text(
            tct,
            view::characters(str_value).first,
            view::characters(str_value).len() as i32,
            style,
            char_count_output,
        );
    }
}

// ASAddTextMultiline
pub(crate) unsafe extern "C" fn as_add_text_multiline(
    tct: Ptr,
    str_value: Ptr,
    style: Ptr,
    char_count_output: u32,
) {
    unsafe {
        ffi::text_canvas_texture_add_text_multiline(
            tct,
            view::characters(str_value).first,
            view::characters(str_value).len() as i32,
            style,
            char_count_output,
        );
    }
}

// ASGetTextMetricsInfo
pub(crate) unsafe extern "C" fn as_get_text_metrics_info(
    tct: Ptr,
    str_value: Ptr,
    style: Ptr,
    metrics: Ptr,
    char_count_output: u32,
) {
    unsafe {
        ffi::text_canvas_texture_get_text_metrics_info(
            tct,
            view::characters(str_value).first,
            view::characters(str_value).len() as i32,
            style,
            metrics,
            char_count_output,
        );
    }
}

// ASTextContext::ASDrawTextAtlas
pub(crate) unsafe extern "C" fn as_text_context_as_draw_text_atlas(
    this: Ptr,
    path: Ptr,
    pixel_height: i32,
    flags: i32,
    txt: Ptr,
    x: i32,
    y: i32,
    mut color: crate::view::Components<4>,
) {
    let color = (&raw mut color).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::as_text_context_as_draw_text_atlas2(
                this,
                path,
                pixel_height,
                flags,
                txt,
                x,
                y,
                crate::view::Components::<4>::load(tmp.create(|dst| {
                    copy_bytes(color, dst, 16);
                })),
                u32::MAX,
            );
        }
    }
}

// ASTextContext::ASDrawTextAtlas2
pub(crate) unsafe extern "C" fn as_text_context_as_draw_text_atlas2(
    this: Ptr,
    path: Ptr,
    pixel_height: i32,
    flags: i32,
    txt: Ptr,
    x: i32,
    y: i32,
    mut color: crate::view::Components<4>,
    char_limit: u32,
) {
    let color = (&raw mut color).cast::<u8>();
    unsafe {
        if !(*this
            .add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER_SETUP)
            .cast::<bool>())
        {
            ffi::text_atlas_renderer_init(this.add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER));
            *this
                .add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER_SETUP)
                .cast::<bool>() = true;
        }
        if view::characters(path).len() >= (512u32 as u64) {
            ffi::display_error(c_text(c"Error"), c_text(c"Font path is too long"));
        } else {
            let mut found: i32 = 1i32.wrapping_neg();
            {
                let mut i: i32 = 0i32;
                while i < *this
                    .add(AS_TEXT_CONTEXT_ATLASES)
                    .add(CACHED_TEXT_ATLASES_NUM_ATLASES)
                    .cast::<i32>()
                {
                    {
                        let cached: Ptr = array_element::<560>(
                            this.add(AS_TEXT_CONTEXT_ATLASES)
                                .add(CACHED_TEXT_ATLASES_CACHED),
                            i as isize,
                        );
                        if ((ffi::strcmp(
                            cached.add(CACHED_TEXT_ATLAS_PATH),
                            view::characters(path).first,
                        ) == 0i32)
                            && (pixel_height
                                == *cached.add(CACHED_TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>()))
                            && (flags == *cached.add(CACHED_TEXT_ATLAS_FLAGS).cast::<i32>())
                        {
                            found = i;
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            if found == 1i32.wrapping_neg() {
                if *this
                    .add(AS_TEXT_CONTEXT_ATLASES)
                    .add(CACHED_TEXT_ATLASES_NUM_ATLASES)
                    .cast::<i32>()
                    >= 32i32
                {
                    ffi::display_error(c_text(c"Error"), c_text(c"Too many cached text atlases"));
                } else {
                    found = {
                        let place = this
                            .add(AS_TEXT_CONTEXT_ATLASES)
                            .add(CACHED_TEXT_ATLASES_NUM_ATLASES);
                        let previous = *place.cast::<i32>();
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                        previous
                    };
                    let new_atlas: Ptr = array_element::<560>(
                        this.add(AS_TEXT_CONTEXT_ATLASES)
                            .add(CACHED_TEXT_ATLASES_CACHED),
                        found as isize,
                    );
                    ffi::strncpy(
                        new_atlas.add(CACHED_TEXT_ATLAS_PATH),
                        view::characters(path).first,
                        512u32 as u64,
                    );
                    *new_atlas.add(CACHED_TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>() = pixel_height;
                    *new_atlas.add(CACHED_TEXT_ATLAS_FLAGS).cast::<i32>() = flags;
                    ffi::text_atlas_create(
                        new_atlas.add(CACHED_TEXT_ATLAS_ATLAS),
                        view::characters(path).first,
                        pixel_height,
                        *this.add(AS_TEXT_CONTEXT_FONT_RENDERER).cast::<Ptr>(),
                        flags,
                    );
                }
            }
            if found != 1i32.wrapping_neg() {
                let atlas: Ptr = (array_element::<560>(
                    this.add(AS_TEXT_CONTEXT_ATLASES)
                        .add(CACHED_TEXT_ATLASES_CACHED),
                    found as isize,
                ))
                .add(CACHED_TEXT_ATLAS_ATLAS);
                let pos_storage = std::pin::pin!(Storage::<8>::new(None));
                let pos = pos_storage.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<i32>() = x;
                        *dst.add(4).cast::<i32>() = y;
                    };
                });
                *this
                    .add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER)
                    .add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS)
                    .cast::<i32>() = 0i32;
                ffi::text_atlas_renderer_add_text(
                    this.add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER),
                    atlas,
                    view::characters(txt).first,
                    pos,
                    *this.add(AS_TEXT_CONTEXT_FONT_RENDERER).cast::<Ptr>(),
                    char_limit,
                );
                ffi::text_atlas_renderer_draw(
                    this.add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER),
                    atlas,
                    *this.add(AS_TEXT_CONTEXT_GRAPHICS).cast::<Ptr>(),
                    0i32 as i8,
                    color,
                );
            }
        }
    }
}

// ASTextContext::ASGetTextAtlasMetrics
pub(crate) unsafe extern "C" fn as_text_context_as_get_text_atlas_metrics(
    output: Ptr,
    this: Ptr,
    path: Ptr,
    pixel_height: i32,
    flags: i32,
    txt: Ptr,
) -> Ptr {
    unsafe {
        ffi::as_text_context_as_get_text_atlas_metrics2(
            output,
            this,
            path,
            pixel_height,
            flags,
            txt,
            u32::MAX,
        );
        output
    }
}

// ASTextContext::ASGetTextAtlasMetrics2
pub(crate) unsafe extern "C" fn as_text_context_as_get_text_atlas_metrics2(
    output: Ptr,
    this: Ptr,
    path: Ptr,
    pixel_height: i32,
    flags: i32,
    txt: Ptr,
    char_limit: u32,
) -> Ptr {
    unsafe {
        let metrics_storage = std::pin::pin!(Storage::<28>::new(None));
        let metrics = metrics_storage.create(|dst| {
            zero_bytes(dst, 28);
        });
        if !(*this
            .add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER_SETUP)
            .cast::<bool>())
        {
            ffi::text_atlas_renderer_init(this.add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER));
            *this
                .add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER_SETUP)
                .cast::<bool>() = true;
        }
        if view::characters(path).len() >= (512u32 as u64) {
            ffi::display_error(c_text(c"Error"), c_text(c"Font path is too long"));
        } else {
            let mut found: i32 = 1i32.wrapping_neg();
            {
                let mut i: i32 = 0i32;
                while i < *this
                    .add(AS_TEXT_CONTEXT_ATLASES)
                    .add(CACHED_TEXT_ATLASES_NUM_ATLASES)
                    .cast::<i32>()
                {
                    {
                        let cached: Ptr = array_element::<560>(
                            this.add(AS_TEXT_CONTEXT_ATLASES)
                                .add(CACHED_TEXT_ATLASES_CACHED),
                            i as isize,
                        );
                        if ((ffi::strcmp(
                            cached.add(CACHED_TEXT_ATLAS_PATH),
                            view::characters(path).first,
                        ) == 0i32)
                            && (pixel_height
                                == *cached.add(CACHED_TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>()))
                            && (flags == *cached.add(CACHED_TEXT_ATLAS_FLAGS).cast::<i32>())
                        {
                            found = i;
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            if found == 1i32.wrapping_neg() {
                if *this
                    .add(AS_TEXT_CONTEXT_ATLASES)
                    .add(CACHED_TEXT_ATLASES_NUM_ATLASES)
                    .cast::<i32>()
                    >= 32i32
                {
                    ffi::display_error(c_text(c"Error"), c_text(c"Too many cached text atlases"));
                } else {
                    found = {
                        let place = this
                            .add(AS_TEXT_CONTEXT_ATLASES)
                            .add(CACHED_TEXT_ATLASES_NUM_ATLASES);
                        let previous = *place.cast::<i32>();
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                        previous
                    };
                    let new_atlas: Ptr = array_element::<560>(
                        this.add(AS_TEXT_CONTEXT_ATLASES)
                            .add(CACHED_TEXT_ATLASES_CACHED),
                        found as isize,
                    );
                    ffi::strncpy(
                        new_atlas.add(CACHED_TEXT_ATLAS_PATH),
                        view::characters(path).first,
                        512u32 as u64,
                    );
                    *new_atlas.add(CACHED_TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>() = pixel_height;
                    *new_atlas.add(CACHED_TEXT_ATLAS_FLAGS).cast::<i32>() = flags;
                    ffi::text_atlas_create(
                        new_atlas.add(CACHED_TEXT_ATLAS_ATLAS),
                        view::characters(path).first,
                        pixel_height,
                        *this.add(AS_TEXT_CONTEXT_FONT_RENDERER).cast::<Ptr>(),
                        flags,
                    );
                }
            }
            if found != 1i32.wrapping_neg() {
                let atlas: Ptr = (array_element::<560>(
                    this.add(AS_TEXT_CONTEXT_ATLASES)
                        .add(CACHED_TEXT_ATLASES_CACHED),
                    found as isize,
                ))
                .add(CACHED_TEXT_ATLAS_ATLAS);
                *this
                    .add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER)
                    .add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS)
                    .cast::<i32>() = 0i32;
                {
                    let tmp = std::pin::pin!(Storage::<28>::new(None));
                    ffi::text_metrics_assign(
                        metrics,
                        tmp.create(|dst| {
                            ffi::text_atlas_renderer_get_metrics(
                                dst,
                                this.add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER),
                                atlas,
                                view::characters(txt).first,
                                *this.add(AS_TEXT_CONTEXT_FONT_RENDERER).cast::<Ptr>(),
                                char_limit,
                            );
                        }),
                    );
                }
            }
        }
        copy_bytes(metrics, output, 28);
        output
    }
}

// DisposeTextAtlases
pub(crate) unsafe extern "C" fn dispose_text_atlases() {
    unsafe {
        {
            let mut i: i32 = 0i32;
            while i < *ffi::global_g_as_text_context()
                .add(AS_TEXT_CONTEXT_ATLASES)
                .add(CACHED_TEXT_ATLASES_NUM_ATLASES)
                .cast::<i32>()
            {
                {
                    ffi::text_atlas_dispose(
                        (array_element::<560>(
                            ffi::global_g_as_text_context()
                                .add(AS_TEXT_CONTEXT_ATLASES)
                                .add(CACHED_TEXT_ATLASES_CACHED),
                            i as isize,
                        ))
                        .add(CACHED_TEXT_ATLAS_ATLAS),
                    );
                }
                i = i.wrapping_add(1i32);
            }
        }
        // Reset the cached atlas counter
        *ffi::global_g_as_text_context()
            .add(AS_TEXT_CONTEXT_ATLASES)
            .add(CACHED_TEXT_ATLASES_NUM_ATLASES)
            .cast::<i32>() = 0i32;
    }
}

// AttachTextCanvasTextureToASContext
pub(crate) unsafe extern "C" fn attach_text_canvas_texture_to_as_context(ctx: Ptr) {
    unsafe {
        *ffi::global_g_as_text_context()
            .add(AS_TEXT_CONTEXT_FONT_RENDERER)
            .cast::<Ptr>() = ffi::font_renderer_instance();
        *ffi::global_g_as_text_context()
            .add(AS_TEXT_CONTEXT_GRAPHICS)
            .cast::<Ptr>() = ffi::graphics_instance();
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"TextStyle"),
            8u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CD as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"TextStyle"),
            c_text(c"int font_face_id"),
            0u64 as i32,
        );
        HostCall::ObjectLast(crate::graphics::text::text_style_default_constructor as *const ())
            .behaviour(ctx, c"TextStyle", AS_BEHAVE_CONSTRUCT, c"void f()", None);
        HostCall::ObjectLast(crate::graphics::text::text_styledestructor as *const ()).behaviour(
            ctx,
            c"TextStyle",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(crate::graphics::text::text_style_alignment as *const ()).method(
            ctx,
            c"TextStyle",
            c"void SetAlignment(int i)",
            None,
        );
        ffi::as_context_docs_close_brace(ctx);
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"TextMetrics"),
            28u64 as i32,
            (((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_CA as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"TextMetrics"),
            c_text(c"int advance_x"),
            TEXT_METRICS_ADVANCE as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"TextMetrics"),
            c_text(c"int advance_y"),
            (TEXT_METRICS_ADVANCE + 4) as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"TextMetrics"),
            c_text(c"int bounds_x"),
            (TEXT_METRICS_BOUNDS + 8) as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"TextMetrics"),
            c_text(c"int bounds_y"),
            (TEXT_METRICS_BOUNDS + 12) as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"TextMetrics"),
            c_text(c"float ascenderRatio"),
            TEXT_METRICS_ASCENDER_RATIO as i32,
        );
        ffi::as_context_docs_close_brace(ctx);
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"TextCanvasTexture"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        HostCall::Method(crate::graphics::text::text_canvas_texture_create as *const ()).method(
            ctx,
            c"TextCanvasTexture",
            c"void Create(int width, int height)",
            None,
        );
        HostCall::Method(crate::graphics::text::text_canvas_texture_clear_text_canvas as *const ())
            .method(ctx, c"TextCanvasTexture", c"void ClearTextCanvas()", None);
        HostCall::Method(
            crate::graphics::text::text_canvas_texture_upload_text_canvas_to_texture as *const (),
        )
        .method(
            ctx,
            c"TextCanvasTexture",
            c"void UploadTextCanvasToTexture()",
            None,
        );
        HostCall::Method(
            crate::graphics::text::text_canvas_texture_debug_draw_billboard as *const (),
        )
        .method(
            ctx,
            c"TextCanvasTexture",
            c"void DebugDrawBillboard(const vec3 &in pos, float scale, int lifespan)",
            None,
        );
        HostCall::ObjectFirst(crate::graphics::text::as_add_text as *const ()).method(
            ctx,
            c"TextCanvasTexture",
            c"void AddText(const string &in, const TextStyle &in, uint char_limit)",
            None,
        );
        HostCall::ObjectFirst(crate::graphics::text::as_add_text_multiline as *const ()).method(
            ctx,
            c"TextCanvasTexture",
            c"void AddTextMultiline(const string &in, const TextStyle &in, uint char_limit)",
            None,
        );
        HostCall::ObjectFirst(crate::graphics::text::as_get_text_metrics_info as *const ()).method(
            ctx,
            c"TextCanvasTexture",
            c"void GetTextMetrics(const string &in, const TextStyle &in, TextMetrics &out, uint char_limit)",
            None,
        );
        HostCall::Method(crate::graphics::text::text_canvas_texture_set_pen_position as *const ())
            .method(
                ctx,
                c"TextCanvasTexture",
                c"void SetPenPosition(const vec2 &in)",
                None,
            );
        HostCall::Method(crate::graphics::text::text_canvas_texture_get_pen_position as *const ())
            .method(
                ctx,
                c"TextCanvasTexture",
                c"vec2 GetPenPosition() const",
                None,
            );
        HostCall::Method(crate::graphics::text::text_canvas_texture_set_pen_color as *const ())
            .method(
                ctx,
                c"TextCanvasTexture",
                c"void SetPenColor(int r, int g, int b, int a)",
                None,
            );
        HostCall::Method(crate::graphics::text::text_canvas_texture_set_pen_rotation as *const ())
            .method(
                ctx,
                c"TextCanvasTexture",
                c"void SetPenRotation(float rotation)",
                None,
            );
        ffi::as_context_docs_close_brace(ctx);
        ffi::as_context_register_enum(ctx, c_text(c"TextAtlasFlags"));
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"TextAtlasFlags"),
            c_text(c"kSmallLowercase"),
            K_SMALL_LOWERCASE as i32,
        );
        ffi::as_context_docs_close_brace(ctx);
        HostCall::Cdecl(crate::graphics::text::as_get_font_face_id as *const ()).function(
            ctx,
            c"int GetFontFaceID(const string &in path, int pixel_height)",
            None,
        );
        HostCall::Cdecl(crate::graphics::text::dispose_text_atlases as *const ()).function(
            ctx,
            c"void DisposeTextAtlases()",
            None,
        );
        {
            let tmp_17 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function_this(
                ctx,
                 c_text(
                    c"void DrawTextAtlas(const string &in path, int pixel_height, int flags, const string &in txt, int x, int y, vec4 color)"
                ),
                 tmp_17.create(|dst|{
                    crate::scripting::angelscript::callable::bound(dst,crate::graphics::text::as_text_context_as_draw_text_atlas as *const () as Ptr,);
                }),
                 AS_CALL_THISCALL_ASGLOBAL,
                 ffi::global_g_as_text_context()
            );
        }
        {
            let tmp_18 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function_this(
                ctx,
                 c_text(
                    c"void DrawTextAtlas2(const string &in path, int pixel_height, int flags, const string &in txt, int x, int y, vec4 color, uint char_limit)"
                ),
                 tmp_18.create(|dst|{
                    crate::scripting::angelscript::callable::bound(dst,crate::graphics::text::as_text_context_as_draw_text_atlas2 as *const () as Ptr,);
                }),
                 AS_CALL_THISCALL_ASGLOBAL,
                 ffi::global_g_as_text_context()
            );
        }
        {
            let tmp_19 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function_this(
                ctx,
                 c_text(
                    c"TextMetrics GetTextAtlasMetrics(const string &in path, int pixel_height, int flags, const string &in txt )"
                ),
                 tmp_19.create(|dst|{
                    crate::scripting::angelscript::callable::bound(dst,crate::graphics::text::as_text_context_as_get_text_atlas_metrics as *const () as Ptr,
                    );
                }),
                 AS_CALL_THISCALL_ASGLOBAL,
                 ffi::global_g_as_text_context()
            );
        }
        {
            let tmp_20 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function_this(
                ctx,
                 c_text(
                    c"TextMetrics GetTextAtlasMetrics2(const string &in path, int pixel_height, int flags, const string &in txt, uint char_limit )"
                ),
                 tmp_20.create(|dst|{
                    crate::scripting::angelscript::callable::bound(dst,crate::graphics::text::as_text_context_as_get_text_atlas_metrics2 as *const () as Ptr,
                    );
                }),
                 AS_CALL_THISCALL_ASGLOBAL,
                 ffi::global_g_as_text_context()
            );
        }
    }
}

// TextAtlas::Pack
pub(crate) unsafe extern "C" fn text_atlas_pack(
    pixels: Ptr,
    atlas_dims: Ptr,
    font_face_id: i32,
    lowercase_font_face_id: i32,
    font_renderer: Ptr,
    alphabet: Ptr,
) -> bool {
    unsafe {
        let _p768 = crate::graphics::frame_timers::zone(c"TextAtlas::Pack");
        {
            let mut i: i32 = 0i32;
            let len: i32 =
                (*atlas_dims.cast::<i32>()).wrapping_mul(*atlas_dims.wrapping_add(4).cast::<i32>());
            while i < len {
                {
                    *(array_element::<1>(pixels, i as isize)).cast::<u8>() = 0i32 as u8;
                }
                i = i.wrapping_add(1i32);
            }
        }
        let draw_storage = std::pin::pin!(Storage::<8>::new(None));
        let draw = draw_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<i32>() = 0i32;
                *dst.add(4).cast::<i32>() = 0i32;
            };
        });
        let mut max_height: i32 = 0i32;
        let character_storage = std::pin::pin!(Storage::<8>::new(None));
        let character = character_storage.create(|dst| {
            view::set_pointer(dst, view::elements::<36>(alphabet).first);
        });
        while {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(character)
                != view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<36>(alphabet).last);
                }))
        } {
            {
                let lowercase: bool = *view::cursor(character)
                    .add(CHARACTER_INFO_LOWERCASE)
                    .cast::<bool>()
                    && (lowercase_font_face_id != 1i32.wrapping_neg());
                let slot_2 = ffi::font_renderer_render_atlas_character_bitmap(
                    font_renderer,
                    if lowercase {
                        lowercase_font_face_id
                    } else {
                        font_face_id
                    },
                    *view::cursor(character)
                        .add(CHARACTER_INFO_CODEPOINT)
                        .cast::<u32>(),
                );
                let bitmap = &slot_2.bitmap;
                if (*view::cursor(character)
                    .add(CHARACTER_INFO_WIDTH)
                    .cast::<i32>())
                .wrapping_add(*draw.cast::<i32>())
                    > *atlas_dims.cast::<i32>()
                {
                    *draw.cast::<i32>() = 0i32;
                    {
                        let place = draw.wrapping_add(4);
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(max_height);
                    };
                    max_height = 0i32;
                }
                *view::cursor(character)
                    .add(CHARACTER_INFO_POS)
                    .cast::<i32>() = *draw.cast::<i32>();
                *view::cursor(character)
                    .add(CHARACTER_INFO_POS)
                    .wrapping_add(4)
                    .cast::<i32>() = *draw.wrapping_add(4).cast::<i32>();
                max_height = ffi::max(
                    max_height,
                    *view::cursor(character)
                        .add(CHARACTER_INFO_HEIGHT)
                        .cast::<i32>(),
                );
                {
                    let mut x: i32 = 0i32;
                    while x < *view::cursor(character)
                        .add(CHARACTER_INFO_WIDTH)
                        .cast::<i32>()
                    {
                        {
                            {
                                let mut y: i32 = 0i32;
                                while y < *view::cursor(character)
                                    .add(CHARACTER_INFO_HEIGHT)
                                    .cast::<i32>()
                                {
                                    {
                                        if ((*draw.cast::<i32>()).wrapping_add(x)
                                            < *atlas_dims.cast::<i32>())
                                            && ((*draw.wrapping_add(4).cast::<i32>())
                                                .wrapping_add(y)
                                                < *atlas_dims.wrapping_add(4).cast::<i32>())
                                        {
                                            *(array_element::<1>(
                                                pixels,
                                                ((((*draw.wrapping_add(4).cast::<i32>())
                                                    .wrapping_add(y))
                                                .wrapping_mul(*atlas_dims.cast::<i32>()))
                                                .wrapping_add(*draw.cast::<i32>()))
                                                .wrapping_add(x)
                                                    as isize,
                                            ))
                                            .cast::<u8>() = bitmap.coverage(x, y);
                                        } else {
                                            return false;
                                        }
                                    }
                                    y = y.wrapping_add(1i32);
                                }
                            }
                        }
                        x = x.wrapping_add(1i32);
                    }
                }
                {
                    let place = draw;
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(
                        *view::cursor(character)
                            .add(CHARACTER_INFO_WIDTH)
                            .cast::<i32>(),
                    );
                };
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                tmp.create(|dst| {
                    ffi::normal_iterator_next(dst, character, 0i32);
                });
            }
        }
        true
    }
}

// TextAtlas::Create
pub(crate) unsafe extern "C" fn text_atlas_create(
    this: Ptr,
    path: Ptr,
    pixel_height: i32,
    font_renderer: Ptr,
    flags: i32,
) {
    unsafe {
        let _p808 = crate::graphics::frame_timers::zone(c"TextAtlas::Create");
        let font_face_id: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::font_renderer_get_font_face_id(
                font_renderer,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, path);
                }),
                pixel_height,
            )
        };
        // For fonts that only have uppercase letters, we might want to use 'lowercase' letters that are just
        // the uppercase ones at a smaller size
        let mut lowercase_font_face_id: i32 = 1i32.wrapping_neg();
        if (flags & (K_SMALL_LOWERCASE as i32)) != 0i32 {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                lowercase_font_face_id = ffi::font_renderer_get_font_face_id(
                    font_renderer,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, path);
                    }),
                    pixel_height.wrapping_mul(2i32).wrapping_div(3i32),
                );
            }
        }
        // Get metrics for each letter
        let character_storage = std::pin::pin!(Storage::<8>::new(None));
        let character = character_storage.create(|dst| {
            view::set_pointer(
                dst,
                view::elements::<36>(this.add(TEXT_ATLAS_ALPHABET)).first,
            );
        });
        while {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(character)
                != view::cursor(tmp_4.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<36>(this.add(TEXT_ATLAS_ALPHABET)).last,
                    );
                }))
        } {
            {
                let lowercase: bool = *view::cursor(character)
                    .add(CHARACTER_INFO_LOWERCASE)
                    .cast::<bool>()
                    && (lowercase_font_face_id != 1i32.wrapping_neg());
                let slot_2 = ffi::font_renderer_render_atlas_character_bitmap(
                    font_renderer,
                    if lowercase {
                        lowercase_font_face_id
                    } else {
                        font_face_id
                    },
                    *view::cursor(character)
                        .add(CHARACTER_INFO_CODEPOINT)
                        .cast::<u32>(),
                );
                *view::cursor(character)
                    .add(CHARACTER_INFO_WIDTH)
                    .cast::<i32>() = slot_2.bitmap.width as i32;
                *view::cursor(character)
                    .add(CHARACTER_INFO_HEIGHT)
                    .cast::<i32>() = slot_2.bitmap.height as i32;
                *view::cursor(character)
                    .add(CHARACTER_INFO_ADVANCE_X)
                    .cast::<i32>() = (slot_2.metrics.horizontal).wrapping_div(64i32 as i64) as i32;
                *view::cursor(character)
                    .add(CHARACTER_INFO_BEARING)
                    .cast::<i32>() = slot_2.bitmap.left;
                *view::cursor(character)
                    .add(CHARACTER_INFO_BEARING)
                    .wrapping_add(4)
                    .cast::<i32>() = slot_2.bitmap.top;
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                tmp_3.create(|dst| {
                    ffi::normal_iterator_next(dst, character, 0i32);
                });
            }
        }
        // Pack all characters into the smallest possible atlas
        *this.add(TEXT_ATLAS_ATLAS_DIMS).cast::<i32>() = 32i32;
        *this
            .add(TEXT_ATLAS_ATLAS_DIMS)
            .wrapping_add(4)
            .cast::<i32>() = 32i32;
        let mut pixels: Ptr = ffi::og_malloc(
            (*this.add(TEXT_ATLAS_ATLAS_DIMS).cast::<i32>()).wrapping_mul(
                *this
                    .add(TEXT_ATLAS_ATLAS_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>(),
            ) as u64,
            0i32 as u8,
        );
        while !(ffi::text_atlas_pack(
            pixels,
            this.add(TEXT_ATLAS_ATLAS_DIMS),
            font_face_id,
            lowercase_font_face_id,
            font_renderer,
            this.add(TEXT_ATLAS_ALPHABET),
        )) {
            ffi::og_free(pixels);
            {
                let place = this.add(TEXT_ATLAS_ATLAS_DIMS);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_mul(2i32);
            };
            {
                let place = this.add(TEXT_ATLAS_ATLAS_DIMS).wrapping_add(4);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_mul(2i32);
            };
            pixels = ffi::og_malloc(
                (*this.add(TEXT_ATLAS_ATLAS_DIMS).cast::<i32>()).wrapping_mul(
                    *this
                        .add(TEXT_ATLAS_ATLAS_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>(),
                ) as u64,
                0i32 as u8,
            );
        }
        // Prepare atlas to send to GPU as a texture
        let mut atlas_export: Ptr = NULL;
        atlas_export = ffi::og_malloc(
            ((*this.add(TEXT_ATLAS_ATLAS_DIMS).cast::<i32>()).wrapping_mul(
                *this
                    .add(TEXT_ATLAS_ATLAS_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>(),
            ))
            .wrapping_mul(4i32) as u64,
            0i32 as u8,
        );
        {
            let mut i: i32 = 0i32;
            let len: i32 = ((*this.add(TEXT_ATLAS_ATLAS_DIMS).cast::<i32>()).wrapping_mul(
                *this
                    .add(TEXT_ATLAS_ATLAS_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>(),
            ))
            .wrapping_mul(4i32);
            while i < len {
                {
                    {
                        let mut j: i32 = 0i32;
                        while j < 4i32 {
                            {
                                *(array_element::<1>(atlas_export, i.wrapping_add(j) as isize))
                                    .cast::<u8>() = 255i32 as u8;
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                    let mut pixel: f32 =
                        ((*(array_element::<1>(pixels, i.wrapping_div(4i32) as isize)).cast::<u8>()
                            as i32) as f32)
                            / 255.0f32;
                    pixel = crate::math::scalar::power(pixel, 1.0f64 / 2.2_f64) as f32;
                    *(array_element::<1>(atlas_export, i.wrapping_add(3i32) as isize))
                        .cast::<u8>() = (pixel * 255.0f32) as u8;
                }
                i = i.wrapping_add(4i32);
            }
        }
        // (Overgrowth Online stage 5.0: through the Textures class: nearest, clamped)
        let textures: Ptr = ffi::textures_instance();
        {
            let tmp_5 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(TEXT_ATLAS_TEXTURE),
                tmp_5.create(|dst| {
                    ffi::textures_make_texture_2(
                        dst,
                        textures,
                        *this.add(TEXT_ATLAS_ATLAS_DIMS).cast::<i32>(),
                        *this
                            .add(TEXT_ATLAS_ATLAS_DIMS)
                            .wrapping_add(4)
                            .cast::<i32>(),
                        6408i32,
                        6408i32,
                        false,
                        atlas_export,
                    );
                }),
            );
        }
        ffi::textures_set_texture_name(
            textures,
            this.add(TEXT_ATLAS_TEXTURE),
            c_text(c"Text Atlas"),
        );
        ffi::textures_set_sampling_parameter(
            textures,
            this.add(TEXT_ATLAS_TEXTURE),
            10241i32 as u32,
            9728i32,
        );
        ffi::textures_set_sampling_parameter(
            textures,
            this.add(TEXT_ATLAS_TEXTURE),
            10240i32 as u32,
            9728i32,
        );
        ffi::textures_set_sampling_parameter(
            textures,
            this.add(TEXT_ATLAS_TEXTURE),
            10242i32 as u32,
            33071i32,
        );
        ffi::textures_set_sampling_parameter(
            textures,
            this.add(TEXT_ATLAS_TEXTURE),
            10243i32 as u32,
            33071i32,
        );
        // Export the atlas for debug purposes?
        static mut k_save_atlas: bool = false;
        if k_save_atlas {
            ffi::image_export_save_png(
                c_text(c"text_atlas_test.png"),
                atlas_export,
                *this.add(TEXT_ATLAS_ATLAS_DIMS).cast::<i32>() as u64,
                *this
                    .add(TEXT_ATLAS_ATLAS_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>() as u64,
                0i32 as u16,
            );
        }
        ffi::og_free(atlas_export);
        ffi::og_free(pixels);
        *this.add(TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>() = pixel_height;
    }
}

// TextAtlas::Dispose
pub(crate) unsafe extern "C" fn text_atlas_dispose(this: Ptr) {
    unsafe {
        ffi::texture_ref_clear(this.add(TEXT_ATLAS_TEXTURE));
    }
}

// TextAtlas::TextAtlas
pub(crate) unsafe extern "C" fn initialize_text_atlas_text_atlas(this: Ptr) {
    unsafe {
        crate::view::owners::vector(this.add(TEXT_ATLAS_ALPHABET));
        super::textureref::initialize_texture_ref_texture_ref(this.add(TEXT_ATLAS_TEXTURE));
        static mut k_ascii_first: u32 = 32u32;
        static mut k_ascii_last: u32 = 126u32;
        static mut k_latin_base2_first: u32 = 161u32;
        static mut k_latin_base2_last: u32 = 255u32;
        {
            let mut i: u32 = k_ascii_first;
            while i <= k_ascii_last {
                {
                    let character_storage = std::pin::pin!(Storage::<36>::new(None));
                    let character = character_storage.create(|dst| {
                        zero_bytes(dst, 36);
                    });
                    *character.add(CHARACTER_INFO_CODEPOINT).cast::<u32>() = i;
                    // Unicode and ascii lower case range
                    if (i >= (97i32 as u32)) && (i <= (122i32 as u32)) {
                        *character.add(CHARACTER_INFO_LOWERCASE).cast::<bool>() = true;
                    } else {
                        *character.add(CHARACTER_INFO_LOWERCASE).cast::<bool>() = false;
                    }
                    ffi::vector_push_back(this.add(TEXT_ATLAS_ALPHABET), character);
                }
                i = i.wrapping_add(1u32);
            }
        }
        {
            let mut i_2: u32 = k_latin_base2_first;
            while i_2 <= k_latin_base2_last {
                {
                    let character_2_storage = std::pin::pin!(Storage::<36>::new(None));
                    let character_2 = character_2_storage.create(|dst| {
                        zero_bytes(dst, 36);
                    });
                    *character_2.add(CHARACTER_INFO_CODEPOINT).cast::<u32>() = i_2;
                    // Lower case unicode latin base ranges
                    if ((i_2 >= (223i32 as u32)) && (i_2 <= (246i32 as u32)))
                        || ((i_2 > (248i32 as u32)) && (i_2 <= (255i32 as u32)))
                    {
                        *character_2.add(CHARACTER_INFO_LOWERCASE).cast::<bool>() = true;
                    } else {
                        *character_2.add(CHARACTER_INFO_LOWERCASE).cast::<bool>() = false;
                    }
                    ffi::vector_push_back(this.add(TEXT_ATLAS_ALPHABET), character_2);
                }
                i_2 = i_2.wrapping_add(1u32);
            }
        }
    }
}

// TextAtlas::~TextAtlas
pub(crate) unsafe extern "C" fn destroy_text_atlas_text_atlas(this: Ptr) {
    unsafe {
        if !(!(ffi::texture_ref_valid(this.add(TEXT_ATLAS_TEXTURE)))) {
            {
                crate::logging::Line::new(FATAL, b"__", b"text.cpp", 914)
                    .bytes(b"Failed assert \x22!texture.valid()\x22")
                    .newline();
            }
        }
        super::textureref::destroy_texture_ref_texture_ref(this.add(TEXT_ATLAS_TEXTURE));
        crate::view::vector::Ops::plain(36).free(this.add(TEXT_ATLAS_ALPHABET));
    }
}

// TextAtlasRenderer::Init
pub(crate) unsafe extern "C" fn text_atlas_renderer_init(this: Ptr) {
    unsafe {
        *this.add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS).cast::<i32>() = 0i32;
        let shaders: Ptr = ffi::shaders_instance();
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(TEXT_ATLAS_RENDERER_SHADER_ID).cast::<i32>() = ffi::shaders_return_program(
                shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"simple_2d #TEXTURE"));
                }),
            );
        }
        ffi::shaders_create_program(
            shaders,
            *this.add(TEXT_ATLAS_RENDERER_SHADER_ID).cast::<i32>(),
        );
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(TEXT_ATLAS_RENDERER_SHADER_ATTRIB_VERT_COORD)
                .cast::<i32>() = ffi::shaders_return_shader_attrib(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"vert_coord"));
                }),
                *this.add(TEXT_ATLAS_RENDERER_SHADER_ID).cast::<i32>(),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(TEXT_ATLAS_RENDERER_SHADER_ATTRIB_TEX_COORD)
                .cast::<i32>() = ffi::shaders_return_shader_attrib(
                shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"tex_coord"));
                }),
                *this.add(TEXT_ATLAS_RENDERER_SHADER_ID).cast::<i32>(),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(TEXT_ATLAS_RENDERER_UNIFORM_MVP_MAT).cast::<i32>() =
                ffi::shaders_return_shader_variable(
                    shaders,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                    }),
                    *this.add(TEXT_ATLAS_RENDERER_SHADER_ID).cast::<i32>(),
                );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(TEXT_ATLAS_RENDERER_UNIFORM_COLOR).cast::<i32>() =
                ffi::shaders_return_shader_variable(
                    shaders,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"color"));
                    }),
                    *this.add(TEXT_ATLAS_RENDERER_SHADER_ID).cast::<i32>(),
                );
        }
    }
}

// TextAtlasRenderer::Dispose
pub(crate) unsafe extern "C" fn text_atlas_renderer_dispose(this: Ptr) {
    unsafe {
        ffi::vbo_ring_container_dispose(this.add(TEXT_ATLAS_RENDERER_INDEX_VBO));
        ffi::vbo_ring_container_dispose(this.add(TEXT_ATLAS_RENDERER_VERT_VBO));
    }
}

// TextAtlasRenderer::AddText
pub(crate) unsafe extern "C" fn text_atlas_renderer_add_text(
    this: Ptr,
    atlas: Ptr,
    text: Ptr,
    pos: Ptr,
    font_renderer: Ptr,
    char_output_limit: u32,
) {
    unsafe {
        let _p937 = crate::graphics::frame_timers::zone(c"TextAtlas::AddText");
        let utf32_string_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let utf32_string = utf32_string_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let begin = text;
            let end = text.wrapping_offset(ffi::strlen(text) as isize);
            if !begin.is_null() && begin < end {
                let bytes = std::slice::from_raw_parts(
                    begin,
                    (end as usize).saturating_sub(begin as usize),
                );
                let valid = match std::str::from_utf8(bytes) {
                    Ok(value) => value,
                    Err(error) => {
                        eprintln!(
                            "UI text truncated at invalid UTF-8 byte {}",
                            error.valid_up_to()
                        );
                        std::str::from_utf8_unchecked(&bytes[..error.valid_up_to()])
                    }
                };
                let chars: Vec<u32> = valid.chars().map(u32::from).collect();
                ffi::text_scalars(
                    utf32_string,
                    chars.as_ptr().cast_mut().cast(),
                    chars.len() as u64,
                );
            }
        }
        let draw_pos_storage = std::pin::pin!(Storage::<8>::new(None));
        let draw_pos = draw_pos_storage.zeroed();
        ffi::memcpy(draw_pos, pos, 8u64);
        let mut last_c: i32 = 1i32.wrapping_neg();
        {
            let mut i: u64 = 0i32 as u64;
            let len: u64 = view::elements::<4>(utf32_string).len();
            while (i < len) && (i < (char_output_limit as u64)) {
                {
                    if *this.add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS).cast::<i32>() < 1024i32 {
                        let c: u32 = *(view::elements::<4>(utf32_string).get(i)).cast::<u32>();
                        if c == (10i8 as u32) {
                            {
                                let place = draw_pos.wrapping_add(4);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(
                                    *atlas.add(TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>(),
                                );
                            };
                            *draw_pos.cast::<i32>() = *pos.cast::<i32>();
                        }
                        let character_storage = std::pin::pin!(Storage::<8>::new(None));
                        let character = character_storage.create(|dst| {
                            ffi::init_normal_iterator(dst);
                        });
                        {
                            {
                                let tmp = std::pin::pin!(Storage::<8>::new(None));
                                ffi::normal_iterator_assign(
                                    character,
                                    tmp.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<36>(atlas.add(TEXT_ATLAS_ALPHABET))
                                                .first,
                                        );
                                    }),
                                );
                            }
                            'cycle_2: while {
                                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                view::cursor(character)
                                    != view::cursor(tmp_3.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<36>(atlas.add(TEXT_ATLAS_ALPHABET))
                                                .last,
                                        );
                                    }))
                            } {
                                {
                                    if (*view::cursor(character)
                                        .add(CHARACTER_INFO_CODEPOINT)
                                        .cast::<u32>()
                                        as i64)
                                        == (c as i64)
                                    {
                                        break 'cycle_2;
                                    }
                                }
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                    tmp_2.create(|dst| {
                                        ffi::normal_iterator_next(dst, character, 0i32);
                                    });
                                }
                            }
                        }
                        if {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(character)
                                != view::cursor(tmp_4.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<36>(atlas.add(TEXT_ATLAS_ALPHABET)).last,
                                    );
                                }))
                        } {
                            let mut kerning_x: i32 = 0i32;
                            if last_c != 1i32.wrapping_neg() {
                                let vec_storage = std::pin::pin!(Storage::<16>::new(None));
                                let vec = vec_storage.create(|dst| {
                                    zero_bytes(dst, 16);
                                });
                                ffi::font_renderer_get_kerning(
                                    font_renderer,
                                    0i32,
                                    last_c as i8,
                                    c as i8,
                                    vec,
                                );
                                kerning_x = (*vec.add(PEN_X).cast::<i64>())
                                    .wrapping_div(64i32 as i64)
                                    as i32;
                            }
                            {
                                let place = draw_pos;
                                *place.cast::<i32>() =
                                    (*place.cast::<i32>()).wrapping_add(kerning_x);
                            };
                            let mut vert_index: i32 =
                                ((*this.add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS).cast::<i32>())
                                    .wrapping_mul(4i32))
                                .wrapping_mul(4i32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = (*draw_pos.cast::<i32>() as f32)
                                + (*view::cursor(character)
                                    .add(CHARACTER_INFO_BEARING)
                                    .cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = (*draw_pos.wrapping_add(4).cast::<i32>() as f32)
                                - (*view::cursor(character)
                                    .add(CHARACTER_INFO_BEARING)
                                    .wrapping_add(4)
                                    .cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = (*view::cursor(character)
                                .add(CHARACTER_INFO_POS)
                                .cast::<i32>()
                                as f32)
                                / (*atlas.add(TEXT_ATLAS_ATLAS_DIMS).cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = (*view::cursor(character)
                                .add(CHARACTER_INFO_POS)
                                .wrapping_add(4)
                                .cast::<i32>()
                                as f32)
                                / (*atlas
                                    .add(TEXT_ATLAS_ATLAS_DIMS)
                                    .wrapping_add(4)
                                    .cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = ((*draw_pos.cast::<i32>() as f32)
                                + (*view::cursor(character)
                                    .add(CHARACTER_INFO_WIDTH)
                                    .cast::<i32>() as f32))
                                + (*view::cursor(character)
                                    .add(CHARACTER_INFO_BEARING)
                                    .cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = (*draw_pos.wrapping_add(4).cast::<i32>() as f32)
                                - (*view::cursor(character)
                                    .add(CHARACTER_INFO_BEARING)
                                    .wrapping_add(4)
                                    .cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = ((*view::cursor(character)
                                .add(CHARACTER_INFO_POS)
                                .cast::<i32>())
                            .wrapping_add(
                                *view::cursor(character)
                                    .add(CHARACTER_INFO_WIDTH)
                                    .cast::<i32>(),
                            ) as f32)
                                / (*atlas.add(TEXT_ATLAS_ATLAS_DIMS).cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = (*view::cursor(character)
                                .add(CHARACTER_INFO_POS)
                                .wrapping_add(4)
                                .cast::<i32>()
                                as f32)
                                / (*atlas
                                    .add(TEXT_ATLAS_ATLAS_DIMS)
                                    .wrapping_add(4)
                                    .cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = ((*draw_pos.cast::<i32>() as f32)
                                + (*view::cursor(character)
                                    .add(CHARACTER_INFO_WIDTH)
                                    .cast::<i32>() as f32))
                                + (*view::cursor(character)
                                    .add(CHARACTER_INFO_BEARING)
                                    .cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = ((*draw_pos.wrapping_add(4).cast::<i32>() as f32)
                                + (*view::cursor(character)
                                    .add(CHARACTER_INFO_HEIGHT)
                                    .cast::<i32>() as f32))
                                - (*view::cursor(character)
                                    .add(CHARACTER_INFO_BEARING)
                                    .wrapping_add(4)
                                    .cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = ((*view::cursor(character)
                                .add(CHARACTER_INFO_POS)
                                .cast::<i32>())
                            .wrapping_add(
                                *view::cursor(character)
                                    .add(CHARACTER_INFO_WIDTH)
                                    .cast::<i32>(),
                            ) as f32)
                                / (*atlas.add(TEXT_ATLAS_ATLAS_DIMS).cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = ((*view::cursor(character)
                                .add(CHARACTER_INFO_POS)
                                .wrapping_add(4)
                                .cast::<i32>())
                            .wrapping_add(
                                *view::cursor(character)
                                    .add(CHARACTER_INFO_HEIGHT)
                                    .cast::<i32>(),
                            ) as f32)
                                / (*atlas
                                    .add(TEXT_ATLAS_ATLAS_DIMS)
                                    .wrapping_add(4)
                                    .cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = (*draw_pos.cast::<i32>() as f32)
                                + (*view::cursor(character)
                                    .add(CHARACTER_INFO_BEARING)
                                    .cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = ((*draw_pos.wrapping_add(4).cast::<i32>() as f32)
                                + (*view::cursor(character)
                                    .add(CHARACTER_INFO_HEIGHT)
                                    .cast::<i32>() as f32))
                                - (*view::cursor(character)
                                    .add(CHARACTER_INFO_BEARING)
                                    .wrapping_add(4)
                                    .cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = (*view::cursor(character)
                                .add(CHARACTER_INFO_POS)
                                .cast::<i32>()
                                as f32)
                                / (*atlas.add(TEXT_ATLAS_ATLAS_DIMS).cast::<i32>() as f32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_VERTS), {
                                let previous = vert_index;
                                vert_index = vert_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<f32>() = ((*view::cursor(character)
                                .add(CHARACTER_INFO_POS)
                                .wrapping_add(4)
                                .cast::<i32>())
                            .wrapping_add(
                                *view::cursor(character)
                                    .add(CHARACTER_INFO_HEIGHT)
                                    .cast::<i32>(),
                            ) as f32)
                                / (*atlas
                                    .add(TEXT_ATLAS_ATLAS_DIMS)
                                    .wrapping_add(4)
                                    .cast::<i32>() as f32);
                            let mut indices_index: i32 =
                                (*this.add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS).cast::<i32>())
                                    .wrapping_mul(6i32);
                            let vert_start: i32 =
                                (*this.add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS).cast::<i32>())
                                    .wrapping_mul(4i32);
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_INDICES), {
                                let previous = indices_index;
                                indices_index = indices_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<u32>() = vert_start.wrapping_add(0i32) as u32;
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_INDICES), {
                                let previous = indices_index;
                                indices_index = indices_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<u32>() = vert_start.wrapping_add(1i32) as u32;
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_INDICES), {
                                let previous = indices_index;
                                indices_index = indices_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<u32>() = vert_start.wrapping_add(2i32) as u32;
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_INDICES), {
                                let previous = indices_index;
                                indices_index = indices_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<u32>() = vert_start.wrapping_add(0i32) as u32;
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_INDICES), {
                                let previous = indices_index;
                                indices_index = indices_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<u32>() = vert_start.wrapping_add(2i32) as u32;
                            *(array_element::<4>(this.add(TEXT_ATLAS_RENDERER_INDICES), {
                                let previous = indices_index;
                                indices_index = indices_index.wrapping_add(1i32);
                                previous
                            }
                                as isize))
                            .cast::<u32>() = vert_start.wrapping_add(3i32) as u32;
                            {
                                let place = this.add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                            {
                                let place = draw_pos;
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(
                                    *view::cursor(character)
                                        .add(CHARACTER_INFO_ADVANCE_X)
                                        .cast::<i32>(),
                                );
                            };
                            last_c = c as i32;
                        }
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
    }
}

// TextAtlasRenderer::GetMetrics
pub(crate) unsafe extern "C" fn text_atlas_renderer_get_metrics(
    output: Ptr,
    _this: Ptr,
    atlas: Ptr,
    text: Ptr,
    font_renderer: Ptr,
    _char_limit: u32,
) -> Ptr {
    unsafe {
        let _p1015 = crate::graphics::frame_timers::zone(c"TextAtlas::GetMetrics");
        let metrics_storage = std::pin::pin!(Storage::<28>::new(None));
        let metrics = metrics_storage.create(|dst| {
            zero_bytes(dst, 28);
        });
        *metrics.add(TEXT_METRICS_ADVANCE).cast::<i32>() = 0i32;
        *metrics
            .add(TEXT_METRICS_ADVANCE)
            .wrapping_add(4)
            .cast::<i32>() = 0i32;
        *metrics.add(TEXT_METRICS_BOUNDS).cast::<i32>() = 0i32;
        *metrics
            .add(TEXT_METRICS_BOUNDS)
            .wrapping_add(4)
            .cast::<i32>() = 0i32;
        *metrics
            .add(TEXT_METRICS_BOUNDS)
            .wrapping_add(8)
            .cast::<i32>() = 0i32;
        *metrics
            .add(TEXT_METRICS_BOUNDS)
            .wrapping_add(12)
            .cast::<i32>() = *atlas.add(TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>();
        let mut last_c: i32 = 1i32.wrapping_neg();
        {
            let mut i: i32 = 0i32;
            let len: i32 = ffi::strlen(text) as i32;
            while i < len {
                {
                    let c: i8 = *(array_element::<1>(text, i as isize)).cast::<i8>();
                    if (c as i32) == (10i8 as i32) {
                        *metrics
                            .add(TEXT_METRICS_BOUNDS)
                            .wrapping_add(8)
                            .cast::<i32>() = ffi::max(
                            *metrics
                                .add(TEXT_METRICS_BOUNDS)
                                .wrapping_add(8)
                                .cast::<i32>(),
                            *metrics.add(TEXT_METRICS_ADVANCE).cast::<i32>(),
                        );
                        {
                            let place = metrics.add(TEXT_METRICS_BOUNDS).wrapping_add(12);
                            *place.cast::<i32>() = (*place.cast::<i32>())
                                .wrapping_add(*atlas.add(TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>());
                        };
                        *metrics.add(TEXT_METRICS_ADVANCE).cast::<i32>() = 0i32;
                        {
                            let place = metrics.add(TEXT_METRICS_ADVANCE).wrapping_add(4);
                            *place.cast::<i32>() = (*place.cast::<i32>())
                                .wrapping_add(*atlas.add(TEXT_ATLAS_PIXEL_HEIGHT).cast::<i32>());
                        };
                    }
                    let character_storage = std::pin::pin!(Storage::<8>::new(None));
                    let character = character_storage.create(|dst| {
                        ffi::init_normal_iterator(dst);
                    });
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            ffi::normal_iterator_assign(
                                character,
                                tmp.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<36>(atlas.add(TEXT_ATLAS_ALPHABET)).first,
                                    );
                                }),
                            );
                        }
                        'cycle_2: while {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(character)
                                != view::cursor(tmp_3.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<36>(atlas.add(TEXT_ATLAS_ALPHABET)).last,
                                    );
                                }))
                        } {
                            {
                                if (*view::cursor(character)
                                    .add(CHARACTER_INFO_CODEPOINT)
                                    .cast::<u32>() as i64)
                                    == (c as i64)
                                {
                                    break 'cycle_2;
                                }
                            }
                            {
                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_2.create(|dst| {
                                    ffi::normal_iterator_next(dst, character, 0i32);
                                });
                            }
                        }
                    }
                    if {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        view::cursor(character)
                            != view::cursor(tmp_4.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<36>(atlas.add(TEXT_ATLAS_ALPHABET)).last,
                                );
                            }))
                    } {
                        let mut kerning_x: i32 = 0i32;
                        if last_c != 1i32.wrapping_neg() {
                            let vec_storage = std::pin::pin!(Storage::<16>::new(None));
                            let vec = vec_storage.create(|dst| {
                                zero_bytes(dst, 16);
                            });
                            ffi::font_renderer_get_kerning(
                                font_renderer,
                                0i32,
                                last_c as i8,
                                c,
                                vec,
                            );
                            kerning_x =
                                (*vec.add(PEN_X).cast::<i64>()).wrapping_div(64i32 as i64) as i32;
                        }
                        {
                            let place = metrics.add(TEXT_METRICS_ADVANCE);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(kerning_x);
                        };
                        {
                            let place = metrics.add(TEXT_METRICS_ADVANCE);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(
                                *view::cursor(character)
                                    .add(CHARACTER_INFO_ADVANCE_X)
                                    .cast::<i32>(),
                            );
                        };
                        last_c = c as i32;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        *metrics
            .add(TEXT_METRICS_BOUNDS)
            .wrapping_add(8)
            .cast::<i32>() = ffi::max(
            *metrics
                .add(TEXT_METRICS_BOUNDS)
                .wrapping_add(8)
                .cast::<i32>(),
            *metrics.add(TEXT_METRICS_ADVANCE).cast::<i32>(),
        );
        let line_height: i32 =
            ffi::font_renderer_get_font_info(font_renderer, 0i32, INFO_HEIGHT).wrapping_div(64i32);
        let ascender_height: i32 =
            ffi::font_renderer_get_font_info(font_renderer, 0i32, INFO_ASCENDER)
                .wrapping_div(64i32);
        *metrics.add(TEXT_METRICS_ASCENDER_RATIO).cast::<f32>() =
            (i32::wrapping_abs(ascender_height) as f32) / (i32::wrapping_abs(line_height) as f32);
        copy_bytes(metrics, output, 28);
        output
    }
}

// TextAtlasRenderer::Draw
pub(crate) unsafe extern "C" fn text_atlas_renderer_draw(
    this: Ptr,
    atlas: Ptr,
    graphics: Ptr,
    flags: i8,
    color: Ptr,
) {
    unsafe {
        if *this.add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS).cast::<i32>() == 0i32 {
            return;
        }
        let shaders: Ptr = ffi::shaders_instance();
        let _p1077 = crate::graphics::frame_timers::gpu_zone(c"TextAtlasRenderer::Draw");
        ffi::vbo_ring_container_fill(
            this.add(TEXT_ATLAS_RENDERER_VERT_VBO),
            (65536u64
                .wrapping_mul(*this.add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS).cast::<i32>() as u64))
            .wrapping_div(1024i32 as u64) as u32,
            this.add(TEXT_ATLAS_RENDERER_VERTS),
        );
        ffi::vbo_ring_container_fill(
            this.add(TEXT_ATLAS_RENDERER_INDEX_VBO),
            (24576u64
                .wrapping_mul(*this.add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS).cast::<i32>() as u64))
            .wrapping_div(1024i32 as u64) as u32,
            this.add(TEXT_ATLAS_RENDERER_INDICES),
        );
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
        ffi::graphics_set_gl_state(graphics, gl_state);
        ffi::shaders_set_program(
            shaders,
            *this.add(TEXT_ATLAS_RENDERER_SHADER_ID).cast::<i32>(),
        );
        let proj_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_mat = proj_mat_storage.create(|dst| {
            ffi::init_tmat4x4(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
            ffi::tmat4x4_assign(
                proj_mat,
                tmp_6.create(|dst| {
                    ffi::reverse_z(
                        dst,
                        tmp_5.create(|dst| {
                            ffi::glm_ortho(
                                dst,
                                tmp.put(0.0f32),
                                tmp_2.put(*graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32),
                                tmp_3.put(
                                    *graphics
                                        .add(GRAPHICS_WINDOW_DIMS)
                                        .wrapping_add(4)
                                        .cast::<i32>() as f32,
                                ),
                                tmp_4.put(0.0f32),
                            );
                        }),
                    );
                }),
            );
        }
        ffi::textures_bind_texture(
            ffi::textures_instance(),
            atlas.add(TEXT_ATLAS_TEXTURE),
            0i32,
        );
        // Overgrowth Online (GL 4.6 stage 2.4): position then tex coord, interleaved
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vert_coord"), 0i32 as u32, 2i32);
            ffi::vertex_layout_add_2(
                layout,
                c_text(c"tex_coord"),
                0i32 as u32,
                2i32,
                5126i32 as u32,
                0i32 as u8,
                (2i32 as u64).wrapping_mul(4u64) as u32,
            );
        }
        {
            let buffers_storage = std::pin::pin!(Storage::<8>::new(None));
            let buffers = buffers_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<u32>() =
                        ffi::vbo_ring_container_id(this.add(TEXT_ATLAS_RENDERER_VERT_VBO));
                    *dst.add(4).cast::<u32>() =
                        ffi::vbo_ring_container_id(this.add(TEXT_ATLAS_RENDERER_VERT_VBO));
                };
            });
            let offsets_storage = std::pin::pin!(Storage::<16>::new(None));
            let offsets = offsets_storage.create(|dst| {
                {
                    zero_bytes(dst, 16);
                    *dst.add(0).cast::<i64>() =
                        ffi::vbo_ring_container_offset(this.add(TEXT_ATLAS_RENDERER_VERT_VBO))
                            as i64;
                    *dst.add(8).cast::<i64>() =
                        ffi::vbo_ring_container_offset(this.add(TEXT_ATLAS_RENDERER_VERT_VBO))
                            as i64;
                };
            });
            let strides_storage = std::pin::pin!(Storage::<8>::new(None));
            let strides = strides_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<i32>() = (4i32 as u64).wrapping_mul(4u64) as i32;
                    *dst.add(4).cast::<i32>() = (4i32 as u64).wrapping_mul(4u64) as i32;
                };
            });
            ffi::graphics_begin_vertex_layout(
                graphics,
                layout,
                *this.add(TEXT_ATLAS_RENDERER_SHADER_ID).cast::<i32>(),
                if ffi::vbo_ring_container_valid(this.add(TEXT_ATLAS_RENDERER_VERT_VBO)) {
                    3u32
                } else {
                    0u32
                },
                buffers,
                offsets,
                strides,
                if ffi::vbo_ring_container_valid(this.add(TEXT_ATLAS_RENDERER_INDEX_VBO)) {
                    ffi::vbo_ring_container_id(this.add(TEXT_ATLAS_RENDERER_INDEX_VBO))
                } else {
                    0i32 as u32
                },
            );
        }
        let num_indices: i32 = ((24576u64
            .wrapping_mul(*this.add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS).cast::<i32>() as u64))
        .wrapping_div(1024i32 as u64))
        .wrapping_div(4u64) as i32;
        if ((flags as i32) & (K_TEXT_SHADOW as i32)) != 0i32 {
            let offset_mat_storage = std::pin::pin!(Storage::<64>::new(None));
            let offset_mat = offset_mat_storage.create(|dst| {
                ffi::init_tmat4x4(dst);
            });
            {
                let place = ffi::tvec4_at(ffi::tmat4x4_at(offset_mat, 3i32 as u64), 0i32 as u64);
                *place.cast::<f32>() = *place.cast::<f32>() + 1.0f32;
            };
            {
                let place = ffi::tvec4_at(ffi::tmat4x4_at(offset_mat, 3i32 as u64), 1i32 as u64);
                *place.cast::<f32>() = *place.cast::<f32>() + 1.0f32;
            };
            let mat_storage = std::pin::pin!(Storage::<64>::new(None));
            let mat = mat_storage.create(|dst| {
                ffi::glm_detail_star(dst, proj_mat, offset_mat);
            });
            ffi::shaders_set_uniform_mat4(
                ffi::shaders_instance(),
                *this.add(TEXT_ATLAS_RENDERER_UNIFORM_MVP_MAT).cast::<i32>(),
                mat,
            );
            {
                let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                ffi::shaders_set_uniform_vec4(
                    ffi::shaders_instance(),
                    *this.add(TEXT_ATLAS_RENDERER_UNIFORM_COLOR).cast::<i32>(),
                    tmp_7.create(|dst| {
                        (view::Components::<4>([
                            0.0f32,
                            0.0f32,
                            0.0f32,
                            (*color.wrapping_add(12).cast::<f32>() / 2.0f32),
                        ]))
                        .store(dst);
                    }),
                );
            }
            ffi::graphics_draw_elements(
                graphics,
                4i32 as u32,
                num_indices as u32,
                5125i32 as u32,
                ffi::vbo_ring_container_offset(this.add(TEXT_ATLAS_RENDERER_INDEX_VBO)) as Ptr,
            );
        }
        ffi::shaders_set_uniform_mat4(
            ffi::shaders_instance(),
            *this.add(TEXT_ATLAS_RENDERER_UNIFORM_MVP_MAT).cast::<i32>(),
            proj_mat,
        );
        ffi::shaders_set_uniform_vec4_2(
            ffi::shaders_instance(),
            *this.add(TEXT_ATLAS_RENDERER_UNIFORM_COLOR).cast::<i32>(),
            color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
        );
        ffi::graphics_draw_elements(
            graphics,
            4i32 as u32,
            num_indices as u32,
            5125i32 as u32,
            ffi::vbo_ring_container_offset(this.add(TEXT_ATLAS_RENDERER_INDEX_VBO)) as Ptr,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_bind_element_vbo(graphics, 0i32);
        ffi::graphics_bind_array_vbo(graphics, 0i32);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}

// TextAtlasRenderer::TextAtlasRenderer
pub(crate) unsafe extern "C" fn initialize_text_atlas_renderer_text_atlas_renderer(this: Ptr) {
    unsafe {
        ffi::init_vbo_ring_container(
            this.add(TEXT_ATLAS_RENDERER_VERT_VBO),
            65536i32 as u32,
            (((K_VBO_FLOAT as i32) | (K_VBO_STREAM as i32)) | (K_VBO_FRAME as i32)) as i8,
        );
        ffi::init_vbo_ring_container(
            this.add(TEXT_ATLAS_RENDERER_INDEX_VBO),
            65536i32.wrapping_div(4i32) as u32,
            (((K_VBO_ELEMENT as i32) | (K_VBO_STREAM as i32)) | (K_VBO_FRAME as i32)) as i8,
        );
    }
}

fn alignment_name(alignment: u32) -> Ptr {
    crate::c_text(match alignment {
        1 => c"LEFT",
        2 => c"CENTER",
        RIGHT => c"RIGHT",
        _ => c"(unknown alignment)",
    })
}

pub(crate) mod lifetime;
