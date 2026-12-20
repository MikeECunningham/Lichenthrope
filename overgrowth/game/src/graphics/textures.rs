//! Graphics/textures from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: textures.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: The textures class loads, manages, and binds textures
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
#[path = "bindings/textures.rs"]
mod ffi;
pub(crate) mod lifetime;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const TEXTURE_TEX_TARGET: usize = 176;
const TEXTURE_GL_TEXTURE_ID: usize = 64;
const TEXTURE_SAMPLER: usize = 112;
const TEXTURE_GL_SAMPLER: usize = 148;
const TEXTURES_TEXTURES: usize = 8;
const TEXTURE_CUBE_MAP: usize = 60;
const TEXTURE_NUM_SLICES: usize = 56;
const TEXTURE_SUB_TEXTURES: usize = 72;
const SUB_TEXTURE_TEXTURE_NAME: usize = 8;
const TEXTURE_GL_BUFFER_ID: usize = 68;
const TEXTURE_NAME: usize = 8;
const TEXTURE_REF_COUNT: usize = 156;
const TEXTURE_SIZE: usize = 52;
const TEXTURE_INTERNAL_FORMAT: usize = 168;
const TEXTURE_WIDTH: usize = 40;
const TEXTURE_HEIGHT: usize = 44;
const TEXTURE_FORMAT: usize = 172;
const TEXTURE_WRAP_S: usize = 100;
const TEXTURE_WRAP_T: usize = 96;
const TEXTURE_MIN_FILTER: usize = 104;
const TEXTURE_MAG_FILTER: usize = 108;
const TEXTURE_USE_SRGB: usize = 162;
const TEXTURE_NO_MIPMAP: usize = 160;
const TEXTURES_PROCESS_POOL: usize = 0;
const TEXTURES_TEXTURE_MUTEX: usize = 56;
const TEXTURES_BOUND_TEXTURE: usize = 112;
const TEXTURES_M_WRAP_T: usize = 96;
const TEXTURES_M_WRAP_S: usize = 100;
const TEXTURES_MIN_FILTER: usize = 104;
const TEXTURES_MAG_FILTER: usize = 108;
const TEXTURES_ACTIVE_TEXTURE: usize = 1368;
const TEXTURES_CONVERT_FILE_TYPE: usize = 1376;
const ALLOCATION_STACK: usize = 0;
const TEXTURE_GL_SAMPLER_SCENE: usize = 152;
const TEXTURE_NO_REDUCE: usize = 161;
const TEXTURE_NO_LIVE_UPDATE: usize = 163;
const TEXTURE_FLAGS: usize = 164;
const TEXTURE_NOTIFY_ON_DISPOSE: usize = 0;
const SUB_TEXTURE_TEXTURE_DATA: usize = 0;
const TEXTURES_FREE_SPACES: usize = 32;
const TEXTURES_BLANK_TEXTURE_REF: usize = 1304;
const TEXTURES_BLANK_NORMAL_TEXTURE_REF: usize = 1320;
const TEXTURES_DETAIL_COLOR_TEXTURE_REF: usize = 1336;
const TEXTURES_DETAIL_NORMAL_TEXTURE_REF: usize = 1340;
const TEXTURES_SAMPLER_CACHE: usize = 1408;
const PAIR_SECOND: usize = 36;
const SUB_TEXTURE_LOAD_NAME: usize = 40;
const SUB_TEXTURE_ORIG_MODIFIED: usize = 80;
const TEXTURE_REF_ID: usize = 0;
const SAMPLER_STATE_MIN_FILTER: usize = 0;
const SAMPLER_STATE_MAG_FILTER: usize = 4;
const SAMPLER_STATE_WRAP_S: usize = 8;
const SAMPLER_STATE_WRAP_T: usize = 12;
const SAMPLER_STATE_WRAP_R: usize = 16;
const SAMPLER_STATE_COMPARE_MODE: usize = 20;
const SAMPLER_STATE_COMPARE_FUNC: usize = 24;
const SAMPLER_STATE_LOD_BIAS: usize = 28;
const SAMPLER_STATE_MAX_ANISOTROPY: usize = 32;
const TEXTURES_UNIT_SAMPLER: usize = 1168;
const PAIR_FIRST: usize = 0;
const TEXTURES_SCENE_LOD_BIAS: usize = 1296;
const TEXTURES_MIP_VIEWS: usize = 1432;
const MIP_VIEW_PARENT: usize = 0;
const MIP_VIEW_LEVEL: usize = 8;
const MIP_VIEW_NUM_LEVELS: usize = 12;
const MIP_VIEW_PARENT_GL: usize = 4;
const MIP_VIEW_VIEW: usize = 16;
const GRAPHICS_CONFIG: usize = 100;
const TEXTURES_DEFERRED_DELETE_TEXTURES: usize = 1344;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GL_STATE_DEPTH_TEST: usize = 0;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const TEXTURE_DEPTH: usize = 48;
const SUB_TEXTURE_MODSOURCE: usize = 72;
const TEXTURE_ASSET_ID: usize = 56;
const TEXTURES_UNIT_TEXTURE: usize = 240;
const DIGEST_NAME: usize = 0;
const DIGEST_WIDTH: usize = 32;
const DIGEST_HEIGHT: usize = 36;
const DIGEST_LAYERS: usize = 40;
const DIGEST_FORMAT: usize = 44;
const DIGEST_HASH: usize = 48;
const TEXTURES_FRAME_RING_TEXEL_UNIT: usize = 1456;
const TEXTURES_PINNED_UNIT: usize = 1136;
const TEXTURES_SCENE_SAMPLERS_BIAS: usize = 1300;
const FATAL: u32 = 32u32;
const K_CUBEMAP: u32 = 2u32;
const K_ARRAY: u32 = 1u32;
const K_SIMPLE: u32 = 0u32;
const K_BUFFER: u32 = 3u32;
const K_UNKNOWN: u32 = 4u32;
const IM_GUI_COL_POPUP_BG: u32 = 4u32;
const MIPMAPS: u32 = 0u32;
const INFO: u32 = 4u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const K_WRITE_DIR: u32 = 2u32;
const K_MOD_WRITE_DIRS: u32 = 16u32;
const PX_NOCONVERT: u32 = 4u32;
const DEBUG: u32 = 2u32;
const K_ANY_PATH: u32 = 31u32;
const FAST: u32 = 1u32;
const WARNING: u32 = 8u32;
const ERROR: u32 = 16u32;
const S_RGB: u32 = 1u32;
const LINEAR: u32 = 0u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_STATIC: u32 = 4u32;
const K_VBO_ELEMENT: u32 = 1u32;
const NO_MIPMAPS: u32 = 1u32;
const PX_SRGB: u32 = 1u32;
const PX_NOMIPMAP: u32 = 2u32;
const PX_NOREDUCE: u32 = 16u32;
const PX_NOLIVEUPDATE: u32 = 8u32;
const K_ABS_PATH: u32 = 8u32;
const K_UNIT_CUBE: u32 = 1u32;
const K_UNIT2_D_ARRAY: u32 = 2u32;
const K_UNIT3_D: u32 = 3u32;
const K_UNIT_BUFFER: u32 = 4u32;
const K_UNIT2_D_MULTISAMPLE: u32 = 5u32;
const K_UNIT_CUBE_ARRAY: u32 = 6u32;
const K_UNIT2_D: u32 = 0u32;
const K_UNIT_KINDS: u32 = 7u32;
const PIXEL_FMT_DXT5: u32 = 894720068u32;
const NICE: u32 = 0u32;

// GetAverageColor
pub(crate) unsafe extern "C" fn get_average_color(abs_path: Ptr) -> crate::view::Components<4> {
    let path = unsafe { crate::images::raster::filename(abs_path) };
    let average = crate::images::texture_data::surface::Texture::load(path)
        .and_then(|image| image.average())
        .unwrap_or_else(|error| {
            eprintln!("Cannot read average color of {} ({error})", path.display());
            [0.; 4]
        });
    view::Components(average)
}

// IsCompressedGLFormat
pub(crate) unsafe extern "C" fn is_compressed_gl_format(format: u32) -> bool {
    {
        match format {
            key if key == (33776i32 as u32)
                || key == (33777i32 as u32)
                || key == (33778i32 as u32)
                || key == (33779i32 as u32)
                || key == (35916i32 as u32)
                || key == (35917i32 as u32)
                || key == (35918i32 as u32)
                || key == (35919i32 as u32) =>
            {
                true
            }
            key if key == (33190i32 as u32)
                || key == (36012i32 as u32)
                || key == (32849i32 as u32)
                || key == (32856i32 as u32)
                || key == (6408i32 as u32)
                || key == (35905i32 as u32)
                || key == (35907i32 as u32) =>
            {
                false
            }
            _ => {
                if !false {
                    {
                        crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 126)
                            .bytes(b"Failed assert \x22false\x22")
                            .newline();
                    }
                }
                false
            }
        }
    }
}

// GetLinearGLFormat
pub(crate) unsafe extern "C" fn get_linear_gl_format(format: u32) -> bool {
    {
        {
            match format {
                key if key == (35916i32 as u32) => {
                    return 33776i32 != 0i32;
                }
                key if key == (35917i32 as u32) => {
                    return 33777i32 != 0i32;
                }
                key if key == (35918i32 as u32) => {
                    return 33778i32 != 0i32;
                }
                key if key == (35919i32 as u32) => {
                    return 33779i32 != 0i32;
                }
                key if key == (35905i32 as u32) => {
                    return 32849i32 != 0i32;
                }
                key if key == (35907i32 as u32) => {
                    return 32856i32 != 0i32;
                }
                key if key == (35906i32 as u32) => {
                    return 6408i32 != 0i32;
                }
                _ => {}
            }
        }
        format != 0u32
    }
}

// SizedFormat

// Overgrowth Online (GL 4.6 stage 2.1): textures are created with DSA and
// immutable storage, which takes only sized formats. Unsized ones map to what
// the driver picked for them before (the texture keeps reporting the original)
pub(crate) unsafe extern "C" fn sized_format(internal_format: u32) -> u32 {
    {
        {
            match internal_format {
                key if key == (6408i32 as u32) => 32856i32 as u32,
                key if key == (6407i32 as u32) => 32849i32 as u32,
                key if key == (33319i32 as u32) => 33323i32 as u32,
                key if key == (6403i32 as u32) => 33321i32 as u32,
                key if key == (35906i32 as u32) => 35907i32 as u32,
                key if key == (35904i32 as u32) => 35905i32 as u32,
                key if key == (6402i32 as u32) => 33190i32 as u32,
                key if key == (34041i32 as u32) => 35056i32 as u32,
                _ => internal_format,
            }
        }
    }
}

/// Each step halves the largest dimension, rounding down. Keep one
/// level for empty texture descriptors, as the original upload paths do.
fn mip_levels(width: i32, height: i32, depth: i32) -> i32 {
    1 + width.max(height).max(depth).max(1).ilog2() as i32
}

fn mip_levels_2d(width: i32, height: i32) -> i32 {
    mip_levels(width, height, 1)
}

#[test]
fn mip_chain_includes_the_single_texel_level() {
    assert_eq!(mip_levels_2d(0, 0), 1);
    assert_eq!(mip_levels_2d(-1, 1), 1);
    assert_eq!(mip_levels_2d(1, 4095), 12);
    assert_eq!(mip_levels_2d(4096, 1), 13);
    assert_eq!(mip_levels(512, 512, 1024), 11);
    assert_eq!(mip_levels(i32::MAX, 0, 0), 31);
}

// CreateGLTexture
pub(crate) unsafe extern "C" fn create_gl_texture(target: u32) -> u32 {
    unsafe {
        let mut id: u32 = 0i32 as u32;
        resources::create_textures(target, 1i32, (&raw mut id).cast::<u8>());
        id
    }
}

// CreateGLTexture

// (a new GL object has GL's default parameters, and so has its sampler state)
pub(crate) unsafe extern "C" fn create_gl_texture_2(tex: Ptr) {
    unsafe {
        *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() =
            ffi::create_gl_texture(*tex.add(TEXTURE_TEX_TARGET).cast::<u32>());
        {
            let tmp = std::pin::pin!(Storage::<36>::new(None));
            ffi::sampler_state_assign(
                tex.add(TEXTURE_SAMPLER),
                tmp.create(|dst| {
                    ffi::init_sampler_state(dst);
                }),
            );
        }
        *tex.add(TEXTURE_GL_SAMPLER).cast::<u32>() = 0i32 as u32;
    }
}

// CStringFromGLEnum
pub(crate) unsafe extern "C" fn c_string_from_gl_enum(val: u32) -> Ptr {
    {
        {
            match val {
                key if key == (6406i32 as u32) => c_text(c"GL_ALPHA"),
                key if key == (6407i32 as u32) => c_text(c"GL_RGB"),
                key if key == (6408i32 as u32) => c_text(c"GL_RGBA"),
                key if key == (33779i32 as u32) => c_text(c"GL_COMPRESSED_RGBA_S3TC_DXT5_EXT"),
                key if key == (35919i32 as u32) => {
                    c_text(c"GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT")
                }
                key if key == (34836i32 as u32) => c_text(c"GL_RGBA32F"),
                key if key == (33334i32 as u32) => c_text(c"GL_R32UI"),
                key if key == (34842i32 as u32) => c_text(c"GL_RGBA16F"),
                key if key == (34843i32 as u32) => c_text(c"GL_RGB16F"),
                key if key == (34837i32 as u32) => c_text(c"GL_RGB32F"),
                key if key == (6402i32 as u32) => c_text(c"GL_DEPTH_COMPONENT"),
                key if key == (33190i32 as u32) => c_text(c"GL_DEPTH_COMPONENT24"),
                key if key == (36012i32 as u32) => c_text(c"GL_DEPTH_COMPONENT32F"),
                key if key == (5121i32 as u32) => c_text(c"GL_UNSIGNED_BYTE"),
                key if key == (5126i32 as u32) => c_text(c"GL_FLOAT"),
                key if key == (9728i32 as u32) => c_text(c"GL_NEAREST"),
                key if key == (9729i32 as u32) => c_text(c"GL_LINEAR"),
                key if key == (9984i32 as u32) => c_text(c"GL_NEAREST_MIPMAP_NEAREST"),
                key if key == (9985i32 as u32) => c_text(c"GL_LINEAR_MIPMAP_NEAREST"),
                key if key == (9986i32 as u32) => c_text(c"GL_NEAREST_MIPMAP_LINEAR"),
                key if key == (9987i32 as u32) => c_text(c"GL_LINEAR_MIPMAP_LINEAR"),
                key if key == (10497i32 as u32) => c_text(c"GL_REPEAT"),
                key if key == (33071i32 as u32) => c_text(c"GL_CLAMP_TO_EDGE"),
                key if key == (32847i32 as u32) => c_text(c"GL_RGB4"),
                key if key == (32848i32 as u32) => c_text(c"GL_RGB5"),
                key if key == (32849i32 as u32) => c_text(c"GL_RGB8"),
                key if key == (32850i32 as u32) => c_text(c"GL_RGB10"),
                key if key == (32851i32 as u32) => c_text(c"GL_RGB12"),
                key if key == (32852i32 as u32) => c_text(c"GL_RGB16"),
                key if key == (32853i32 as u32) => c_text(c"GL_RGBA2"),
                key if key == (32854i32 as u32) => c_text(c"GL_RGBA4"),
                key if key == (32855i32 as u32) => c_text(c"GL_RGB5_A1"),
                key if key == (32856i32 as u32) => c_text(c"GL_RGBA8"),
                key if key == (32857i32 as u32) => c_text(c"GL_RGB10_A2"),
                key if key == (32858i32 as u32) => c_text(c"GL_RGBA12"),
                key if key == (32859i32 as u32) => c_text(c"GL_RGBA16"),
                key if key == (0i32 as u32) => c_text(c"NULL"),
                _ => c_text(c"Unknown GL enum"),
            }
        }
    }
}

// Textures::DrawImGuiDebug
pub(crate) unsafe extern "C" fn textures_draw_im_gui_debug(this: Ptr) {
    unsafe {
        if crate::gui::dimgui::format::tree(
            c_text(c"Textures"),
            format!(
                "Textures: {}",
                view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() as i32
            ),
        ) {
            let color_tex_num: Ptr = c_text(c"\x1bFFFFFFFF");
            let color_cubemap: Ptr = c_text(c"\x1b99ecffFF");
            let color_array: Ptr = c_text(c"\x1b99ff87FF");
            let color_simple: Ptr = c_text(c"\x1bd1d1d1FF");
            let color_buffer: Ptr = c_text(c"\x1bbea0ffFF");
            let color_default: Ptr = c_text(c"\x1bFFFFFFFF");
            let color_label: Ptr = c_text(c"\x1b8dff87FF");
            let color_value: Ptr = c_text(c"\x1bFFFFFFFF");
            let color_enum: Ptr = c_text(c"\x1b9ccbd6FF");
            let k_buf_size: i32 = 256i32;
            let buf_storage = std::pin::pin!(Storage::<256>::new(None));
            let buf = buf_storage.zeroed();
            {
                let mut i: i32 = 0i32;
                let len: i32 = view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() as i32;
                while i < len {
                    {
                        let tex: Ptr =
                            view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(i as u64);
                        let mut drawable: bool = false;
                        let mut type_value: u32 = 0u32;
                        if *tex.add(TEXTURE_CUBE_MAP).cast::<bool>() {
                            ffi::format_string(
                                buf,
                                k_buf_size,
                                c_text(c"%s%d:%s cubemap"),
                                color_tex_num,
                                i,
                                color_cubemap,
                            );
                            type_value = K_CUBEMAP;
                        } else {
                            if *tex.add(TEXTURE_NUM_SLICES).cast::<u32>() > (1i32 as u32) {
                                ffi::format_string_2(
                                    buf,
                                    k_buf_size,
                                    c_text(c"%s%d:%s texture array (%d slices)"),
                                    color_tex_num,
                                    i,
                                    color_array,
                                    *tex.add(TEXTURE_NUM_SLICES).cast::<u32>(),
                                );
                                type_value = K_ARRAY;
                            } else {
                                if (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).len()
                                    == (1i32 as u64))
                                    && !(view::characters(
                                        (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                            .get(0i32 as u64))
                                        .add(SUB_TEXTURE_TEXTURE_NAME),
                                    )
                                    .is_empty())
                                {
                                    ffi::format_string_3(
                                        buf,
                                        k_buf_size,
                                        c_text(c"%s%d:%s %s"),
                                        color_tex_num,
                                        i,
                                        color_simple,
                                        view::characters(
                                            (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                                .get(0i32 as u64))
                                            .add(SUB_TEXTURE_TEXTURE_NAME),
                                        )
                                        .first,
                                    );
                                    drawable = true;
                                    type_value = K_SIMPLE;
                                } else {
                                    if *tex.add(TEXTURE_GL_BUFFER_ID).cast::<u32>() != 4294967294u32
                                    {
                                        ffi::format_string(
                                            buf,
                                            k_buf_size,
                                            c_text(c"%s%d:%s texture buffer"),
                                            color_tex_num,
                                            i,
                                            color_buffer,
                                        );
                                        type_value = K_BUFFER;
                                    } else {
                                        if *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>()
                                            != 4294967294u32
                                        {
                                            ffi::format_string(
                                                buf,
                                                k_buf_size,
                                                c_text(c"%s%d:%s generated texture"),
                                                color_tex_num,
                                                i,
                                                color_simple,
                                            );
                                            drawable = *tex.add(TEXTURE_TEX_TARGET).cast::<u32>()
                                                != (37120i32 as u32);
                                            type_value = K_SIMPLE;
                                        } else {
                                            ffi::format_string_4(
                                                buf,
                                                k_buf_size,
                                                c_text(c"%s%d: unknown"),
                                                color_tex_num,
                                                i,
                                            );
                                            type_value = K_UNKNOWN;
                                        }
                                    }
                                }
                            }
                        }
                        if !(view::characters(tex.add(TEXTURE_NAME)).is_empty()) {
                            let mut color: Ptr = color_default;
                            {
                                match type_value as i32 {
                                    key if key == (K_SIMPLE as i32) => {
                                        color = color_simple;
                                    }
                                    key if key == (K_ARRAY as i32) => {
                                        color = color_array;
                                    }
                                    key if key == (K_CUBEMAP as i32) => {
                                        color = color_cubemap;
                                    }
                                    key if key == (K_BUFFER as i32) => {
                                        color = color_buffer;
                                    }
                                    key if key == (K_UNKNOWN as i32) => {}
                                    _ => {}
                                }
                            }
                            ffi::format_string_3(
                                buf,
                                k_buf_size,
                                c_text(c"%s%d:%s %s"),
                                color_tex_num,
                                i,
                                color,
                                view::characters(tex.add(TEXTURE_NAME)).first,
                            );
                        }
                        if (type_value as i32) != (K_UNKNOWN as i32) {
                            ffi::im_gui_push_id(i);
                            if crate::gui::dimgui::format::tree(
                                c_text(c""),
                                crate::gui::controls::string(buf),
                            ) {
                                ffi::im_gui_pop_id();
                                ffi::im_gui_indent(ffi::im_gui_get_tree_node_to_label_spacing());
                                crate::gui::dimgui::format::text(format!(
                                    "{}References:{} {}",
                                    crate::gui::controls::string(color_label),
                                    crate::gui::controls::string(color_value),
                                    *tex.add(TEXTURE_REF_COUNT).cast::<i32>()
                                ));
                                if (type_value as i32) == (K_BUFFER as i32) {
                                    crate::gui::dimgui::format::text(format!(
                                        "{}Size: {}{}",
                                        crate::gui::controls::string(color_label),
                                        crate::gui::controls::string(color_value),
                                        *tex.add(TEXTURE_SIZE).cast::<u32>()
                                    ));
                                    crate::gui::dimgui::format::text(format!(
                                        "{}Format: {}{}",
                                        crate::gui::controls::string(color_label),
                                        crate::gui::controls::string(color_value),
                                        crate::gui::controls::string(ffi::c_string_from_gl_enum(
                                            *tex.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>(),
                                        ))
                                    ));
                                } else {
                                    if (type_value as i32) == (K_ARRAY as i32) {
                                        crate::gui::dimgui::format::text(format!(
                                            "{}Size: {}{} x {} x {}",
                                            crate::gui::controls::string(color_label),
                                            crate::gui::controls::string(color_value),
                                            *tex.add(TEXTURE_WIDTH).cast::<i32>(),
                                            *tex.add(TEXTURE_HEIGHT).cast::<i32>(),
                                            *tex.add(TEXTURE_NUM_SLICES).cast::<u32>()
                                        ));
                                    } else {
                                        if ((type_value as i32) == (K_SIMPLE as i32))
                                            || ((type_value as i32) == (K_CUBEMAP as i32))
                                        {
                                            crate::gui::dimgui::format::text(format!(
                                                "{}Size: {}{} x {}",
                                                crate::gui::controls::string(color_label),
                                                crate::gui::controls::string(color_value),
                                                *tex.add(TEXTURE_WIDTH).cast::<i32>(),
                                                *tex.add(TEXTURE_HEIGHT).cast::<i32>()
                                            ));
                                        }
                                    }
                                }
                                if (((type_value as i32) == (K_ARRAY as i32))
                                    || ((type_value as i32) == (K_SIMPLE as i32)))
                                    || ((type_value as i32) == (K_CUBEMAP as i32))
                                {
                                    crate::gui::dimgui::format::text(format!(
                                        "{}{} / {}",
                                        crate::gui::controls::string(color_enum),
                                        crate::gui::controls::string(ffi::c_string_from_gl_enum(
                                            *tex.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>(),
                                        )),
                                        crate::gui::controls::string(ffi::c_string_from_gl_enum(
                                            *tex.add(TEXTURE_FORMAT).cast::<u32>(),
                                        ))
                                    ));
                                    crate::gui::dimgui::format::text(format!(
                                        "{}{} / {}",
                                        crate::gui::controls::string(color_enum),
                                        crate::gui::controls::string(ffi::c_string_from_gl_enum(
                                            *tex.add(TEXTURE_WRAP_S).cast::<u32>(),
                                        )),
                                        crate::gui::controls::string(ffi::c_string_from_gl_enum(
                                            *tex.add(TEXTURE_WRAP_T).cast::<u32>(),
                                        ))
                                    ));
                                    crate::gui::dimgui::format::text(format!(
                                        "{}{} / {}",
                                        crate::gui::controls::string(color_enum),
                                        crate::gui::controls::string(ffi::c_string_from_gl_enum(
                                            *tex.add(TEXTURE_MIN_FILTER).cast::<u32>(),
                                        )),
                                        crate::gui::controls::string(ffi::c_string_from_gl_enum(
                                            *tex.add(TEXTURE_MAG_FILTER).cast::<u32>(),
                                        ))
                                    ));
                                    let mut temp_2: bool = false;
                                    temp_2 = *tex.add(TEXTURE_USE_SRGB).cast::<bool>();
                                    ffi::im_gui_checkbox(
                                        c_text(c"sRGB"),
                                        (&raw mut temp_2).cast::<u8>(),
                                    );
                                    temp_2 = !(*tex.add(TEXTURE_NO_MIPMAP).cast::<bool>());
                                    ffi::im_gui_checkbox(
                                        c_text(c"Mipmaps"),
                                        (&raw mut temp_2).cast::<u8>(),
                                    );
                                }
                                ffi::im_gui_unindent(ffi::im_gui_get_tree_node_to_label_spacing());
                                ffi::im_gui_tree_pop();
                            } else {
                                ffi::im_gui_pop_id();
                                if ffi::im_gui_is_item_hovered() && drawable {
                                    if *tex.add(TEXTURE_FORMAT).cast::<u32>() != (6402i32 as u32) {
                                        {
                                            let tmp = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::im_gui_push_style_color(
                                                IM_GUI_COL_POPUP_BG as i32,
                                                tmp.create(|dst| {
                                                    ffi::init_im_vec4(
                                                        dst,
                                                        0.5f64 as f32,
                                                        0.5f64 as f32,
                                                        1.0f64 as f32,
                                                        0.5f64 as f32,
                                                    );
                                                }),
                                            );
                                        }
                                        ffi::im_gui_begin_tooltip();
                                        ffi::im_gui_push_text_wrap_pos(450.0f32);
                                        ffi::textures_ensure_in_vram(ffi::textures_instance(), i);
                                        {
                                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                            ffi::im_gui_image(
                                                (i.wrapping_add(1i32) as u64) as Ptr,
                                                tmp_2.create(|dst| {
                                                    ffi::init_im_vec2(dst, 128_f32, 128_f32);
                                                }),
                                                tmp_3.create(|dst| {
                                                    ffi::init_im_vec2(
                                                        dst,
                                                        0i32 as f32,
                                                        0i32 as f32,
                                                    );
                                                }),
                                                tmp_4.create(|dst| {
                                                    ffi::init_im_vec2(dst, 1_f32, 1_f32);
                                                }),
                                            );
                                        }
                                        ffi::im_gui_pop_text_wrap_pos();
                                        ffi::im_gui_end_tooltip();
                                        ffi::im_gui_pop_style_color(1i32);
                                    }
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            ffi::im_gui_tree_pop();
        }
    }
}

// Textures::Textures
pub(crate) unsafe extern "C" fn initialize_textures_textures(this: Ptr) {
    unsafe {
        #[cfg(unix)]
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(TEXTURES_PROCESS_POOL).cast::<Ptr>() =
                ffi::new_process_pool(tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"OvergrowthWorker.bin.x86_64"));
                }));
        }
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        {
            let range1: Ptr = this.add(TEXTURES_BOUND_TEXTURE);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((32i64 as isize) * 4);
            while begin1 != end1 {
                {
                    let i: Ptr = begin1;
                    {
                        *i.cast::<u32>() = 4294967295u32;
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
        *this.add(TEXTURES_M_WRAP_T).cast::<u32>() = 10497i32 as u32;
        *this.add(TEXTURES_M_WRAP_S).cast::<u32>() = 10497i32 as u32;
        *this.add(TEXTURES_MIN_FILTER).cast::<u32>() = 9987i32 as u32;
        *this.add(TEXTURES_MAG_FILTER).cast::<u32>() = 9729i32 as u32;
        *this.add(TEXTURES_ACTIVE_TEXTURE).cast::<i32>() = 0i32;
        if crate::internal::config::lookup::boolean("save_as_crunch") {
            ffi::basic_string_assign(
                this.add(TEXTURES_CONVERT_FILE_TYPE),
                c_text(c"_converted.ddz"),
            );
        } else {
            ffi::basic_string_assign(
                this.add(TEXTURES_CONVERT_FILE_TYPE),
                c_text(c"_converted.dds"),
            );
        }
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

// Textures::SaveCubeMapMipmapsHDR
pub(crate) unsafe extern "C" fn textures_save_cube_map_mipmaps_hdr(
    which: Ptr,
    filename: Ptr,
    mut width: i32,
) {
    unsafe {
        let gl_id: u32 = ffi::textures_return_texture(ffi::textures_instance(), which);
        let mut mip_level: i32 = 0i32;
        let mut old_width: i32 = width;
        let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let data = data_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        while width > 1i32 {
            {
                let mut i: i32 = 0i32;
                while i < 6i32 {
                    {
                        let start_size: i32 = view::elements::<4>(data).len() as i32;
                        ffi::vector_resize_2(
                            data,
                            (view::elements::<4>(data).len())
                                .wrapping_add(width.wrapping_mul(width).wrapping_mul(4i32) as u64),
                        );
                        resources::get_texture_sub_image(
                            gl_id,
                            mip_level,
                            0i32,
                            0i32,
                            i,
                            width,
                            width,
                            1i32,
                            32993i32 as u32,
                            5126i32 as u32,
                            (width.wrapping_mul(width).wrapping_mul(4i32) as u64).wrapping_mul(4u64)
                                as i32,
                            view::elements::<4>(data).get(start_size as u64),
                        );
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            mip_level = mip_level.wrapping_add(1i32);
            width = width.wrapping_div(2i32);
        }
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            path_storage.create(|dst| {
                ffi::std_add(
                    dst,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, filename);
                    }),
                    c_text(c".hdrcube"),
                );
            })
        };
        ffi::create_parent_dirs(view::characters(path).first);
        let cache_file: Ptr = ffi::my_fopen(view::characters(path).first, c_text(c"wb"));
        if !cache_file.is_null() {
            ffi::fwrite(
                {
                    static CONSTANT: i32 = 2i32;
                    (&raw const CONSTANT).cast_mut().cast::<u8>()
                },
                4u64,
                1i32 as u64,
                cache_file,
            );
            {
                let mut size: i32 = view::elements::<4>(data).len() as i32;
                ffi::fwrite((&raw mut size).cast::<u8>(), 4u64, 1i32 as u64, cache_file);
            }
            ffi::fwrite(
                (&raw mut old_width).cast::<u8>(),
                4u64,
                1i32 as u64,
                cache_file,
            );
            ffi::fwrite(
                view::elements::<4>(data).get(0i32 as u64),
                4u64,
                view::elements::<4>(data).len(),
                cache_file,
            );
            ffi::fclose(cache_file);
        }
    }
}

// Textures::LoadCubeMapMipmapsHDR
pub(crate) unsafe extern "C" fn textures_load_cube_map_mipmaps_hdr(
    output: Ptr,
    filename: Ptr,
) -> Ptr {
    unsafe {
        let tex_storage = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let tex = tex_storage.create(|dst| {
            ffi::init_texture_ref(dst);
        });
        let cache_file: Ptr = ffi::my_fopen(filename, c_text(c"rb"));
        if !cache_file.is_null() {
            let mut version: i32 = 0i32;
            ffi::fread(
                (&raw mut version).cast::<u8>(),
                4u64,
                1i32 as u64,
                cache_file,
            );
            if version == 2i32 {
                let mut size: i32 = 0i32;
                let mut width: i32 = 0i32;
                ffi::fread((&raw mut size).cast::<u8>(), 4u64, 1i32 as u64, cache_file);
                ffi::fread((&raw mut width).cast::<u8>(), 4u64, 1i32 as u64, cache_file);
                let data: Ptr = ffi::stack_allocator_alloc(
                    ffi::global_alloc().add(ALLOCATION_STACK),
                    4u64.wrapping_mul(size as u64),
                );
                ffi::fread(data, 4u64, size as u64, cache_file);
                ffi::fclose(cache_file);
                {
                    let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::texture_ref_assign(
                        tex,
                        tmp.create(|dst| {
                            ffi::textures_make_cubemap_texture(
                                dst,
                                ffi::textures_instance(),
                                128i32,
                                128i32,
                                34842i32,
                                6408i32,
                                MIPMAPS,
                            );
                        }),
                    );
                }
                ffi::textures_set_texture_name(ffi::textures_instance(), tex, filename);
                let gl_id: u32 = ffi::textures_return_texture(ffi::textures_instance(), tex);
                let mut mip_level: i32 = 0i32;
                let mut index: i32 = 0i32;
                while width > 1i32 {
                    {
                        let mut i: i32 = 0i32;
                        while i < 6i32 {
                            {
                                resources::texture_sub_image3_d(
                                    gl_id,
                                    mip_level,
                                    0i32,
                                    0i32,
                                    i,
                                    width,
                                    width,
                                    1i32,
                                    32993i32 as u32,
                                    5126i32 as u32,
                                    array_element::<4>(data, index as isize),
                                );
                                index = index
                                    .wrapping_add(width.wrapping_mul(width).wrapping_mul(4i32));
                            }
                            i = i.wrapping_add(1i32);
                        }
                    }
                    mip_level = mip_level.wrapping_add(1i32);
                    width = width.wrapping_div(2i32);
                }
                ffi::stack_allocator_free(ffi::global_alloc().add(ALLOCATION_STACK), data);
            }
        }
        ffi::init_texture_ref_2(output, tex);
        output
    }
}

// Texture::Init
pub(crate) unsafe extern "C" fn texture_init(this: Ptr) {
    unsafe {
        *this.add(TEXTURE_WIDTH).cast::<i32>() = 0i32;
        *this.add(TEXTURE_HEIGHT).cast::<i32>() = 0i32;
        *this.add(TEXTURE_SIZE).cast::<u32>() = 0i32 as u32;
        *this.add(TEXTURE_NUM_SLICES).cast::<u32>() = 1i32 as u32;
        *this.add(TEXTURE_CUBE_MAP).cast::<bool>() = false;
        *this.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() = 4294967294u32;
        *this.add(TEXTURE_GL_BUFFER_ID).cast::<u32>() = 4294967294u32;
        *this.add(TEXTURE_WRAP_T).cast::<u32>() = 0i32 as u32;
        *this.add(TEXTURE_WRAP_S).cast::<u32>() = 0i32 as u32;
        *this.add(TEXTURE_MIN_FILTER).cast::<u32>() = 0i32 as u32;
        *this.add(TEXTURE_MAG_FILTER).cast::<u32>() = 0i32 as u32;
        {
            let tmp = std::pin::pin!(Storage::<36>::new(None));
            ffi::sampler_state_assign(
                this.add(TEXTURE_SAMPLER),
                tmp.create(|dst| {
                    ffi::init_sampler_state(dst);
                }),
            );
        }
        *this.add(TEXTURE_GL_SAMPLER).cast::<u32>() = 0i32 as u32;
        *this.add(TEXTURE_GL_SAMPLER_SCENE).cast::<u32>() = 0i32 as u32;
        *this.add(TEXTURE_REF_COUNT).cast::<i32>() = 1i32;
        *this.add(TEXTURE_NO_MIPMAP).cast::<bool>() = false;
        *this.add(TEXTURE_NO_REDUCE).cast::<bool>() = false;
        *this.add(TEXTURE_USE_SRGB).cast::<bool>() = false;
        *this.add(TEXTURE_NO_LIVE_UPDATE).cast::<bool>() = true;
        *this.add(TEXTURE_FLAGS).cast::<u8>() = 0i32 as u8;
        *this.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>() = 0i32 as u32;
        *this.add(TEXTURE_FORMAT).cast::<u32>() = 0i32 as u32;
        *this.add(TEXTURE_TEX_TARGET).cast::<u32>() = 0i32 as u32;
        ffi::vector_clear(this.add(TEXTURE_SUB_TEXTURES));
        ffi::basic_string_clear(this.add(TEXTURE_NAME));
    }
}

// Textures::DisposeTexture

// #pragma optimize(", off)
pub(crate) unsafe extern "C" fn textures_dispose_texture(this: Ptr, which: i32, free_space: bool) {
    unsafe {
        let texture: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        if *texture.add(TEXTURE_NOTIFY_ON_DISPOSE).cast::<bool>() {
            {
                crate::logging::Line::new(INFO, b"__", b"textures.cpp", 574)
                    .bytes(b"Disposed texture ")
                    .text(texture.add(TEXTURE_NAME))
                    .bytes(b" with gl id ")
                    .number((texture.add(TEXTURE_GL_TEXTURE_ID)).cast::<u32>().read())
                    .newline();
            }
        }
        {
            let range1: Ptr = texture.add(TEXTURE_SUB_TEXTURES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<96>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<96>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let sub_texture: Ptr = view::cursor(begin1);
                    {
                        ffi::delete_texture_data(
                            *sub_texture.add(SUB_TEXTURE_TEXTURE_DATA).cast::<Ptr>(),
                        );
                    }
                }
                view::advance_cursor(begin1, 96);
            }
        }
        ffi::vector_clear(texture.add(TEXTURE_SUB_TEXTURES));
        ffi::textures_remove_texture_from_vram(this, which);
        *texture.add(TEXTURE_WIDTH).cast::<i32>() = 0i32;
        *texture.add(TEXTURE_HEIGHT).cast::<i32>() = 0i32;
        *texture.add(TEXTURE_SIZE).cast::<u32>() = 0i32 as u32;
        *texture.add(TEXTURE_NUM_SLICES).cast::<u32>() = 1i32 as u32;
        ffi::basic_string_assign(texture.add(TEXTURE_NAME), c_text(c"Disposed"));
        *texture.add(TEXTURE_REF_COUNT).cast::<i32>() = 0i32;
        *texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() = 4294967294u32;
        *texture.add(TEXTURE_GL_BUFFER_ID).cast::<u32>() = 4294967294u32;
        if free_space {
            {
                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_push_back(this.add(TEXTURES_FREE_SPACES), tmp_2.put(which as u32));
            }
        }
    }
}

// Textures::Dispose
pub(crate) unsafe extern "C" fn textures_dispose(this: Ptr) {
    unsafe {
        ffi::asset_ref_clear(this.add(TEXTURES_BLANK_TEXTURE_REF));
        ffi::asset_ref_clear(this.add(TEXTURES_BLANK_NORMAL_TEXTURE_REF));
        ffi::texture_ref_clear(this.add(TEXTURES_DETAIL_COLOR_TEXTURE_REF));
        ffi::texture_ref_clear(this.add(TEXTURES_DETAIL_NORMAL_TEXTURE_REF));
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() {
                {
                    ffi::textures_dispose_texture(this, i as i32);
                }
                i = i.wrapping_add(1u32);
            }
        }
        ffi::vector_clear_2(this.add(TEXTURES_TEXTURES));
        {
            let range1: Ptr = this.add(TEXTURES_SAMPLER_CACHE);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let entry: Ptr = view::cursor(begin1);
                    {
                        resources::delete_samplers(1i32, entry.add(PAIR_SECOND));
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
        ffi::vector_clear_3(this.add(TEXTURES_SAMPLER_CACHE));
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

// Textures::ReloadInternal
pub(crate) unsafe extern "C" fn textures_reload_internal(this: Ptr) {
    unsafe {
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() {
                'body_1: {
                    let texture: Ptr =
                        view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(i as u64);
                    if *texture.add(TEXTURE_NO_LIVE_UPDATE).cast::<bool>() {
                        break 'body_1;
                    }
                    let it_storage = std::pin::pin!(Storage::<8>::new(None));
                    let it = {
                        let tmp = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        it_storage.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::std_find(
                                        dst,
                                        tmp.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(this.add(TEXTURES_FREE_SPACES))
                                                    .first,
                                            );
                                        }),
                                        tmp_2.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(this.add(TEXTURES_FREE_SPACES))
                                                    .last,
                                            );
                                        }),
                                        (&raw mut i).cast::<u8>(),
                                    );
                                }),
                            );
                        })
                    };
                    if {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        view::cursor(it)
                            != view::cursor(tmp_4.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<4>(this.add(TEXTURES_FREE_SPACES)).last,
                                );
                            }))
                    } {
                        if !(*texture.add(TEXTURE_WIDTH).cast::<i32>() == 0i32) {
                            {
                                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 634)
                                    .bytes(b"Failed assert \x22texture.width == 0\x22")
                                    .newline();
                            }
                        }
                        if !(*texture.add(TEXTURE_HEIGHT).cast::<i32>() == 0i32) {
                            {
                                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 635)
                                    .bytes(b"Failed assert \x22texture.height == 0\x22")
                                    .newline();
                            }
                        }
                        if !(view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES)).is_empty()) {
                            {
                                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 636)
                                    .bytes(b"Failed assert \x22texture.sub_textures.empty()\x22")
                                    .newline();
                            }
                        }
                        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() == 4294967294u32) {
                            {
                                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 637)
                                    .bytes(b"Failed assert \x22texture.gl_texture_id == UNLOADED_ID\x22")
                                    .newline();
                            }
                        }
                        if !(*texture.add(TEXTURE_GL_BUFFER_ID).cast::<u32>() == 4294967294u32) {
                            {
                                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 638)
                                    .bytes(b"Failed assert \x22texture.gl_buffer_id == UNLOADED_ID\x22")
                                    .newline();
                            }
                        }
                        break 'body_1;
                    }
                    if !(!(view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES)).is_empty())) {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 642)
                                .bytes(b"Failed assert \x22!texture.sub_textures.empty()\x22")
                                .newline();
                        }
                    }
                    let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
                    let abs_path = abs_path_storage.zeroed();
                    if view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES)).len()
                        == (1i32 as u64)
                    {
                        if !(*texture.add(TEXTURE_NUM_SLICES).cast::<u32>() == (1i32 as u32)) {
                            {
                                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 647)
                                    .bytes(b"Failed assert \x22texture.num_slices == 1\x22")
                                    .newline();
                            }
                        }
                        let sub: Ptr = view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES))
                            .get(0i32 as u64);
                        if !(!(view::characters(sub.add(SUB_TEXTURE_TEXTURE_NAME)).is_empty())) {
                            {
                                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 650)
                                    .bytes(b"Failed assert \x22!sub.texture_name.empty()\x22")
                                    .newline();
                            }
                        }
                        if ffi::find_image_path(
                            view::characters(sub.add(SUB_TEXTURE_TEXTURE_NAME)).first,
                            abs_path,
                            2048i32,
                            (((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_WRITE_DIR as i32))
                                | (K_MOD_WRITE_DIRS as i32),
                            false,
                        ) == 0i32
                        {
                            if (ffi::strcmp(
                                abs_path,
                                view::characters(sub.add(SUB_TEXTURE_LOAD_NAME)).first,
                            ) == 0i32)
                                && (ffi::get_date_modified_int64(abs_path)
                                    == *sub.add(SUB_TEXTURE_ORIG_MODIFIED).cast::<i64>())
                            {
                                break 'body_1;
                            }
                        } else {
                            break 'body_1;
                        }
                        let name_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let name = name_storage.create(|dst| {
                            ffi::init_basic_string_2(dst, sub.add(SUB_TEXTURE_TEXTURE_NAME));
                        });
                        let flags: u8 = *texture.add(TEXTURE_FLAGS).cast::<u8>();
                        ffi::textures_dispose_texture_2(this, i as i32, false);
                        ffi::textures_load_texture(
                            this,
                            name,
                            i,
                            ((flags as i32) | (PX_NOCONVERT as i32)) as u8,
                        );
                    } else {
                        if !(*texture.add(TEXTURE_NUM_SLICES).cast::<u32>() > (1i32 as u32)) {
                            {
                                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 666)
                                    .bytes(b"Failed assert \x22texture.num_slices > 1\x22")
                                    .newline();
                            }
                        }
                        {
                            crate::logging::Line::new(DEBUG, b"tex", b"textures.cpp", 668)
                                .bytes(b"Checking if array texture ")
                                .number((i) as u32)
                                .bytes(b" (with ")
                                .number(
                                    (view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES)).len())
                                        as u64,
                                )
                                .bytes(b" slices) needs reload...")
                                .newline();
                        }
                        let mut needs_reload: bool = false;
                        {
                            let mut s: u32 = 0i32 as u32;
                            while (s as u64)
                                < view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES)).len()
                            {
                                {
                                    let sub_2: Ptr =
                                        view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES))
                                            .get(s as u64);
                                    if !(!(view::characters(sub_2.add(SUB_TEXTURE_TEXTURE_NAME))
                                        .is_empty()))
                                    {
                                        {
                                            crate::logging::Line::new(
                                                FATAL,
                                                b"__",
                                                b"textures.cpp",
                                                674,
                                            )
                                            .bytes(
                                                b"Failed assert \x22!sub.texture_name.empty()\x22",
                                            )
                                            .newline();
                                        }
                                    }
                                    let modsource_storage = std::pin::pin!(Storage::<4>::new(None));
                                    let modsource = modsource_storage.create(|dst| {
                                        ffi::init_mod_id(dst);
                                    });
                                    if ffi::find_image_path_2(
                                        view::characters(sub_2.add(SUB_TEXTURE_TEXTURE_NAME)).first,
                                        abs_path,
                                        2048i32,
                                        K_ANY_PATH as i32,
                                        false,
                                        NULL,
                                        true,
                                        true,
                                        modsource,
                                    ) == 0i32
                                    {
                                        if (ffi::strcmp(
                                            abs_path,
                                            view::characters(sub_2.add(SUB_TEXTURE_LOAD_NAME))
                                                .first,
                                        ) == 0i32)
                                            && (ffi::get_date_modified_int64(abs_path)
                                                == *sub_2
                                                    .add(SUB_TEXTURE_ORIG_MODIFIED)
                                                    .cast::<i64>())
                                        {
                                            {
                                                crate::logging::Line::new(
                                                    DEBUG,
                                                    b"tex",
                                                    b"textures.cpp",
                                                    678,
                                                )
                                                .bytes(b" slice ")
                                                .number((s) as u32)
                                                .bytes(b": \x22")
                                                .text(sub_2.add(SUB_TEXTURE_TEXTURE_NAME))
                                                .bytes(b"\x22 no")
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    DEBUG,
                                                    b"tex",
                                                    b"textures.cpp",
                                                    680,
                                                )
                                                .bytes(b" slice ")
                                                .number((s) as u32)
                                                .bytes(b": \x22")
                                                .text(sub_2.add(SUB_TEXTURE_TEXTURE_NAME))
                                                .bytes(b"\x22 yes")
                                                .newline();
                                            }
                                            ffi::delete_texture_data(
                                                *sub_2.add(SUB_TEXTURE_TEXTURE_DATA).cast::<Ptr>(),
                                            );
                                            let dst_path_storage = std::pin::pin!(
                                                Storage::<32>::new(Some(ffi::drop_basic_string))
                                            );
                                            let dst_path = {
                                                let tmp_19 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_20 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_21 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                dst_path_storage.create(|dst|{
                                                    ffi::assemble_path(
                                                        dst,
                                                         tmp_19.create(|dst|{ffi::get_write_path(dst, modsource);}),
                                                         tmp_21.create(|dst|{
                                                            ffi::sanitize_path(
                                                                dst,
                                                                 tmp_20.create(|dst|{
                                                                    ffi::std_add_2(
                                                                        dst,
                                                                         sub_2.add(SUB_TEXTURE_TEXTURE_NAME),
                                                                         this.add(TEXTURES_CONVERT_FILE_TYPE)
                                                                    );
                                                                })
                                                            );
                                                        })
                                                    );
                                                })
                                            };
                                            {
                                                let tmp_22 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_23 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_24 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_25 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::convert_image(
                                                    tmp_22.create(|dst| {
                                                        ffi::init_basic_string(dst, abs_path);
                                                    }),
                                                    tmp_23.create(|dst| {
                                                        ffi::init_basic_string_2(dst, dst_path);
                                                    }),
                                                    tmp_25.create(|dst| {
                                                        ffi::get_temp_dds_path(
                                                            dst,
                                                            tmp_24.create(|dst| {
                                                                ffi::init_basic_string_2(
                                                                    dst, dst_path,
                                                                );
                                                            }),
                                                            true,
                                                            *ffi::global_conversion_num()
                                                                .cast::<i32>(),
                                                        );
                                                    }),
                                                    FAST,
                                                );
                                            }
                                            *sub_2.add(SUB_TEXTURE_TEXTURE_DATA).cast::<Ptr>() =
                                                ffi::new_texture_data();
                                            ffi::texture_data_load(
                                                *sub_2.add(SUB_TEXTURE_TEXTURE_DATA).cast::<Ptr>(),
                                                view::characters(dst_path).first,
                                            );
                                            *sub_2.add(SUB_TEXTURE_ORIG_MODIFIED).cast::<i64>() =
                                                ffi::get_date_modified_int64(abs_path);
                                            needs_reload = true;
                                            *texture.add(TEXTURE_WIDTH).cast::<i32>() = 0i32;
                                            *texture.add(TEXTURE_HEIGHT).cast::<i32>() = 0i32;
                                        }
                                    } else {
                                        {
                                            crate::logging::Line::new(
                                                WARNING,
                                                b"tex",
                                                b"textures.cpp",
                                                692,
                                            )
                                            .bytes(b" slice ")
                                            .number((s) as u32)
                                            .bytes(b": \x22")
                                            .text(sub_2.add(SUB_TEXTURE_TEXTURE_NAME))
                                            .bytes(b"\x22 no longer exists!")
                                            .newline();
                                        }
                                    }
                                }
                                s = s.wrapping_add(1u32);
                            }
                        }
                        if needs_reload {
                            ffi::textures_remove_texture_from_vram(this, i as i32);
                        }
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// Textures::Reload
pub(crate) unsafe extern "C" fn textures_reload(this: Ptr) {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        ffi::textures_reload_internal(this);
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

// Textures::setWrap

// Set texture to wrap or clamp to edge
pub(crate) unsafe extern "C" fn textures_set_wrap(this: Ptr, wrap: u32) {
    unsafe {
        *this.add(TEXTURES_M_WRAP_S).cast::<u32>() = wrap;
        *this.add(TEXTURES_M_WRAP_T).cast::<u32>() = wrap;
    }
}

// Textures::setWrap
pub(crate) unsafe extern "C" fn textures_set_wrap_2(this: Ptr, wrap_s: u32, wrap_t: u32) {
    unsafe {
        *this.add(TEXTURES_M_WRAP_S).cast::<u32>() = wrap_s;
        *this.add(TEXTURES_M_WRAP_T).cast::<u32>() = wrap_t;
    }
}

// Textures::setFilters

// Set minification and magnification filters
pub(crate) unsafe extern "C" fn textures_set_filters(this: Ptr, min: u32, mag: u32) {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        *this.add(TEXTURES_MIN_FILTER).cast::<u32>() = min;
        *this.add(TEXTURES_MAG_FILTER).cast::<u32>() = mag;
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

#[cfg(unix)]
// GetCompletePath
pub(crate) unsafe extern "C" fn get_complete_path(path_utf8_ptr: Ptr) {
    unsafe {
        let path_utf8: Ptr = path_utf8_ptr;
        let _buf_size: i32 = 4096i32;
        let full_path_utf8_storage = std::pin::pin!(Storage::<4096>::new(None));
        let full_path_utf8 = full_path_utf8_storage.zeroed();
        ffi::realpath(view::characters(path_utf8).first, full_path_utf8);
        ffi::basic_string_assign(path_utf8, full_path_utf8);
    }
}

// Textures::IncrementRefCount
pub(crate) unsafe extern "C" fn textures_increment_ref_count(this: Ptr, id: u32) {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        if (id != 4294967295u32)
            && ((id as u64) < view::elements::<184>(this.add(TEXTURES_TEXTURES)).len())
        {
            {
                let place = (view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(id as u64))
                    .add(TEXTURE_REF_COUNT);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

// Textures::DecrementRefCount
pub(crate) unsafe extern "C" fn textures_decrement_ref_count(this: Ptr, id: u32) {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        if (id != 4294967295u32)
            && ((id as u64) < view::elements::<184>(this.add(TEXTURES_TEXTURES)).len())
        {
            {
                let place = (view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(id as u64))
                    .add(TEXTURE_REF_COUNT);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
            };
        }
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

// Textures::GenerateMipmap
pub(crate) unsafe extern "C" fn textures_generate_mipmap(this: Ptr, tex_ref: Ptr) {
    unsafe {
        let _p794 = crate::graphics::frame_timers::gpu_zone(c"Textures::GenerateMipmap");
        ffi::textures_ensure_in_vram_2(this, tex_ref);
        resources::generate_texture_mipmap(ffi::textures_return_texture(this, tex_ref));
    }
}

// Textures::SetSamplingi
pub(crate) unsafe extern "C" fn textures_set_samplingi(
    this: Ptr,
    tex: Ptr,
    pname: u32,
    value: i32,
) {
    unsafe {
        if *tex.add(TEXTURE_TEX_TARGET).cast::<u32>() == (37120i32 as u32) {
            return;
        }
        if !ffi::use_vulkan() {
            gl(|gl| {
                gl.TextureParameteri(*tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(), pname, value)
            });
        }
        let st: Ptr = tex.add(TEXTURE_SAMPLER);
        {
            match pname {
                key if key == (10241i32 as u32) => {
                    *st.add(SAMPLER_STATE_MIN_FILTER).cast::<i32>() = value;
                }
                key if key == (10240i32 as u32) => {
                    *st.add(SAMPLER_STATE_MAG_FILTER).cast::<i32>() = value;
                }
                key if key == (10242i32 as u32) => {
                    *st.add(SAMPLER_STATE_WRAP_S).cast::<i32>() = value;
                }
                key if key == (10243i32 as u32) => {
                    *st.add(SAMPLER_STATE_WRAP_T).cast::<i32>() = value;
                }
                key if key == (32882i32 as u32) => {
                    *st.add(SAMPLER_STATE_WRAP_R).cast::<i32>() = value;
                }
                key if key == (34892i32 as u32) => {
                    *st.add(SAMPLER_STATE_COMPARE_MODE).cast::<i32>() = value;
                }
                key if key == (34893i32 as u32) => {
                    *st.add(SAMPLER_STATE_COMPARE_FUNC).cast::<i32>() = value;
                }
                _ => {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"textures.cpp", 837)
                            .bytes(b"Not a sampling parameter: ")
                            .number((pname) as u32)
                            .newline();
                    }
                    return;
                }
            }
        }
        ffi::textures_sampling_changed(this, tex);
    }
}

// Textures::SetSamplingf
pub(crate) unsafe extern "C" fn textures_set_samplingf(
    this: Ptr,
    tex: Ptr,
    pname: u32,
    mut value: f32,
) {
    unsafe {
        if pname == (34046i32 as u32) {
            {
                value = crate::math::scalar::maximum::<f32>(1.0f32, value);
            }
        }
        if !ffi::use_vulkan() {
            gl(|gl| {
                gl.TextureParameterf(*tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(), pname, value)
            });
        }
        let st: Ptr = tex.add(TEXTURE_SAMPLER);
        {
            match pname {
                key if key == (34049i32 as u32) => {
                    *st.add(SAMPLER_STATE_LOD_BIAS).cast::<f32>() = value;
                }
                key if key == (34046i32 as u32) => {
                    *st.add(SAMPLER_STATE_MAX_ANISOTROPY).cast::<f32>() = value;
                }
                _ => {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"textures.cpp", 853)
                            .bytes(b"Not a sampling parameter: ")
                            .number((pname) as u32)
                            .newline();
                    }
                    return;
                }
            }
        }
        ffi::textures_sampling_changed(this, tex);
    }
}

// Textures::SamplingChanged
pub(crate) unsafe extern "C" fn textures_sampling_changed(this: Ptr, tex: Ptr) {
    unsafe {
        *tex.add(TEXTURE_GL_SAMPLER).cast::<u32>() = 0i32 as u32;
        *tex.add(TEXTURE_GL_SAMPLER_SCENE).cast::<u32>() = 0i32 as u32;
        {
            let mut unit: u32 = 0i32 as u32;
            while unit < 32u32 {
                {
                    if (*(array_element::<4>(this.add(TEXTURES_BOUND_TEXTURE), unit as isize))
                        .cast::<u32>()
                        != 4294967295u32)
                        && (view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(
                            *(array_element::<4>(this.add(TEXTURES_BOUND_TEXTURE), unit as isize))
                                .cast::<u32>() as u64,
                        ) == tex)
                    {
                        *(array_element::<4>(this.add(TEXTURES_UNIT_SAMPLER), unit as isize))
                            .cast::<u32>() = ffi::textures_sampler_for(this, tex);
                        if !ffi::use_vulkan() {
                            gl(|gl| {
                                gl.BindSampler(
                                    unit,
                                    *(array_element::<4>(
                                        this.add(TEXTURES_UNIT_SAMPLER),
                                        unit as isize,
                                    ))
                                    .cast::<u32>(),
                                )
                            });
                        }
                    }
                }
                unit = unit.wrapping_add(1u32);
            }
        }
    }
}

// Textures::GetSampler
pub(crate) unsafe extern "C" fn textures_get_sampler(this: Ptr, state: Ptr) -> u32 {
    unsafe {
        {
            let range1: Ptr = this.add(TEXTURES_SAMPLER_CACHE);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let entry: Ptr = view::cursor(begin1);
                    {
                        if sampler_state_equal(entry.add(PAIR_FIRST), state) {
                            return *entry.add(PAIR_SECOND).cast::<u32>();
                        }
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
        let mut id: u32 = 0i32 as u32;
        resources::create_samplers(1i32, (&raw mut id).cast::<u8>());
        resources::sampler_parameteri(
            id,
            10241i32 as u32,
            *state.add(SAMPLER_STATE_MIN_FILTER).cast::<i32>(),
        );
        resources::sampler_parameteri(
            id,
            10240i32 as u32,
            *state.add(SAMPLER_STATE_MAG_FILTER).cast::<i32>(),
        );
        resources::sampler_parameteri(
            id,
            10242i32 as u32,
            *state.add(SAMPLER_STATE_WRAP_S).cast::<i32>(),
        );
        resources::sampler_parameteri(
            id,
            10243i32 as u32,
            *state.add(SAMPLER_STATE_WRAP_T).cast::<i32>(),
        );
        resources::sampler_parameteri(
            id,
            32882i32 as u32,
            *state.add(SAMPLER_STATE_WRAP_R).cast::<i32>(),
        );
        resources::sampler_parameteri(
            id,
            34892i32 as u32,
            *state.add(SAMPLER_STATE_COMPARE_MODE).cast::<i32>(),
        );
        static ONCE_DEBUG_COMPARE: OnceValue<4> = OnceValue::new(None);
        let debug_compare = ONCE_DEBUG_COMPARE.get(|dst| {
            {
                *dst.cast::<i32>() =
                    crate::internal::config::lookup::integer("debug_shadow_compare")
            };
        });
        resources::sampler_parameteri(
            id,
            34893i32 as u32,
            if *debug_compare.cast::<i32>() == 1i32 {
                519i32
            } else {
                if *debug_compare.cast::<i32>() == 2i32 {
                    512i32
                } else {
                    *state.add(SAMPLER_STATE_COMPARE_FUNC).cast::<i32>()
                }
            },
        );
        resources::sampler_parameterf(
            id,
            34049i32 as u32,
            *state.add(SAMPLER_STATE_LOD_BIAS).cast::<f32>(),
        );
        resources::sampler_parameterf(
            id,
            34046i32 as u32,
            *state.add(SAMPLER_STATE_MAX_ANISOTROPY).cast::<f32>(),
        );
        ffi::vector_emplace_back(
            this.add(TEXTURES_SAMPLER_CACHE),
            state,
            (&raw mut id).cast::<u8>(),
        );
        id
    }
}

// Textures::SamplerFor
pub(crate) unsafe extern "C" fn textures_sampler_for(this: Ptr, tex: Ptr) -> u32 {
    unsafe {
        // Overgrowth Online (DLSS): a file's mipmapped texture, the scene's bias added
        let min: i32 = *tex
            .add(TEXTURE_SAMPLER)
            .add(SAMPLER_STATE_MIN_FILTER)
            .cast::<i32>();
        let mipmapped: bool =
            (((min == 9984i32) || (min == 9985i32)) || (min == 9986i32)) || (min == 9987i32);
        if ((*this.add(TEXTURES_SCENE_LOD_BIAS).cast::<f32>() != 0.0f32) && mipmapped)
            && !(view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).is_empty())
        {
            if *tex.add(TEXTURE_GL_SAMPLER_SCENE).cast::<u32>() == (0i32 as u32) {
                let biased_storage = std::pin::pin!(Storage::<36>::new(None));
                let biased = biased_storage.create(|dst| {
                    copy_bytes(tex.add(TEXTURE_SAMPLER), dst, 36);
                });
                {
                    let place = biased.add(SAMPLER_STATE_LOD_BIAS);
                    *place.cast::<f32>() =
                        *place.cast::<f32>() + *this.add(TEXTURES_SCENE_LOD_BIAS).cast::<f32>();
                };
                *tex.add(TEXTURE_GL_SAMPLER_SCENE).cast::<u32>() =
                    ffi::textures_get_sampler(this, biased);
            }
            return *tex.add(TEXTURE_GL_SAMPLER_SCENE).cast::<u32>();
        }
        if *tex.add(TEXTURE_GL_SAMPLER).cast::<u32>() == (0i32 as u32) {
            *tex.add(TEXTURE_GL_SAMPLER).cast::<u32>() =
                ffi::textures_get_sampler(this, tex.add(TEXTURE_SAMPLER));
        }
        *tex.add(TEXTURE_GL_SAMPLER).cast::<u32>()
    }
}

// Textures::SetSamplingParameter
pub(crate) unsafe extern "C" fn textures_set_sampling_parameter(
    this: Ptr,
    tex_ref: Ptr,
    pname: u32,
    value: i32,
) {
    unsafe {
        ffi::textures_ensure_in_vram_2(this, tex_ref);
        ffi::textures_set_samplingi(
            this,
            view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*tex_ref.add(TEXTURE_REF_ID).cast::<i32>() as u64),
            pname,
            value,
        );
    }
}

// Textures::GetSamplerState
pub(crate) unsafe extern "C" fn textures_get_sampler_state(
    output: Ptr,
    this: Ptr,
    tex_ref: Ptr,
) -> Ptr {
    unsafe {
        ffi::textures_ensure_in_vram_2(this, tex_ref);
        copy_bytes(
            (view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*tex_ref.add(TEXTURE_REF_ID).cast::<i32>() as u64))
            .add(TEXTURE_SAMPLER),
            output,
            36,
        );
        output
    }
}

// Textures::BindSampler
pub(crate) unsafe extern "C" fn textures_bind_sampler(this: Ptr, which_unit: i32, state: Ptr) {
    unsafe {
        let sampler: u32 = ffi::textures_get_sampler(this, state);
        *(array_element::<4>(this.add(TEXTURES_UNIT_SAMPLER), which_unit as isize)).cast::<u32>() =
            sampler;
        if !ffi::use_vulkan() {
            gl(|gl| gl.BindSampler(which_unit as u32, sampler));
        }
    }
}

// Textures::GetMipView
pub(crate) unsafe extern "C" fn textures_get_mip_view(
    output: Ptr,
    this: Ptr,
    tex_ref: Ptr,
    level: i32,
    num_levels: i32,
) -> Ptr {
    unsafe {
        ffi::textures_ensure_in_vram_2(this, tex_ref);
        let parent_gl: u32 = *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*tex_ref.add(TEXTURE_REF_ID).cast::<i32>() as u64))
        .add(TEXTURE_GL_TEXTURE_ID))
        .cast::<u32>();
        let mut found: Ptr = NULL;
        {
            let range1: Ptr = this.add(TEXTURES_MIP_VIEWS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<20>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<20>(range1).last);
            });
            'cycle_1: while view::cursor(begin1) != view::cursor(end1) {
                {
                    let v: Ptr = view::cursor(begin1);
                    {
                        if ((*v.add(MIP_VIEW_PARENT).cast::<u32>()
                            == (*tex_ref.add(TEXTURE_REF_ID).cast::<i32>() as u32))
                            && (*v.add(MIP_VIEW_LEVEL).cast::<i32>() == level))
                            && (*v.add(MIP_VIEW_NUM_LEVELS).cast::<i32>() == num_levels)
                        {
                            found = v;
                            break 'cycle_1;
                        }
                    }
                }
                view::advance_cursor(begin1, 20);
            }
        }
        if (!found.is_null() && (*found.add(MIP_VIEW_PARENT_GL).cast::<u32>() == parent_gl))
            && (*((view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*found.add(MIP_VIEW_VIEW).add(TEXTURE_REF_ID).cast::<i32>() as u64))
            .add(TEXTURE_GL_TEXTURE_ID))
            .cast::<u32>()
                != 4294967294u32)
        {
            ffi::init_texture_ref_2(output, found.add(MIP_VIEW_VIEW));
            return output;
        }
        let mut which: u32 = 0u32;
        if !found.is_null() {
            which = *found.add(MIP_VIEW_VIEW).add(TEXTURE_REF_ID).cast::<i32>() as u32;
            ffi::textures_remove_texture_from_vram(this, which as i32);
        } else {
            which = ffi::textures_allocate_free_slot(this) as u32;
            ffi::texture_init(view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64));
            let v_2_storage = std::pin::pin!(Storage::<20>::new(Some(ffi::drop_mip_view)));
            let v_2 = v_2_storage.create(|dst| {
                ffi::init_mip_view(dst);
            });
            *v_2.add(MIP_VIEW_PARENT).cast::<u32>() =
                *tex_ref.add(TEXTURE_REF_ID).cast::<i32>() as u32;
            *v_2.add(MIP_VIEW_LEVEL).cast::<i32>() = level;
            *v_2.add(MIP_VIEW_NUM_LEVELS).cast::<i32>() = num_levels;
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    v_2.add(MIP_VIEW_VIEW),
                    tmp.create(|dst| {
                        ffi::init_texture_ref_3(dst, which as i32);
                    }),
                );
            }
            ffi::textures_decrement_ref_count(this, which);
            ffi::vector_push_back_2(this.add(TEXTURES_MIP_VIEWS), v_2);
            found = view::elements::<20>(this.add(TEXTURES_MIP_VIEWS)).back();
        }
        let parent: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*tex_ref.add(TEXTURE_REF_ID).cast::<i32>() as u64);
        let view: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign_2(
                view.add(TEXTURE_NAME),
                tmp_2.create(|dst| {
                    ffi::std_add_3(dst, parent.add(TEXTURE_NAME), c_text(c" (mip view)"));
                }),
            );
        }
        {
            *view.add(TEXTURE_WIDTH).cast::<i32>() = crate::math::scalar::maximum::<i32>(
                1i32,
                (*parent.add(TEXTURE_WIDTH).cast::<i32>()).wrapping_shr(level as u32),
            );
        }
        {
            *view.add(TEXTURE_HEIGHT).cast::<i32>() = crate::math::scalar::maximum::<i32>(
                1i32,
                (*parent.add(TEXTURE_HEIGHT).cast::<i32>()).wrapping_shr(level as u32),
            );
        }
        *view.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>() =
            *parent.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>();
        *view.add(TEXTURE_FORMAT).cast::<u32>() = *parent.add(TEXTURE_FORMAT).cast::<u32>();
        *view.add(TEXTURE_TEX_TARGET).cast::<u32>() = *parent.add(TEXTURE_TEX_TARGET).cast::<u32>();
        *view.add(TEXTURE_NO_MIPMAP).cast::<bool>() = num_levels == 1i32;
        let mut storage_format: i32 = 0i32;
        let mut id: u32 = 0i32 as u32;
        resources::get_texture_level_parameteriv(
            parent_gl,
            0i32,
            4099i32 as u32,
            (&raw mut storage_format).cast::<u8>(),
        );
        resources::gen_textures(1i32, (&raw mut id).cast::<u8>());
        resources::texture_view(
            id,
            *parent.add(TEXTURE_TEX_TARGET).cast::<u32>(),
            parent_gl,
            storage_format as u32,
            level as u32,
            num_levels as u32,
            0i32 as u32,
            (if *parent.add(TEXTURE_TEX_TARGET).cast::<u32>() == (34067i32 as u32) {
                6i32
            } else {
                1i32
            }) as u32,
        );
        *view.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() = id;
        ffi::sampler_state_assign_2(view.add(TEXTURE_SAMPLER), parent.add(TEXTURE_SAMPLER));
        *view.add(TEXTURE_GL_SAMPLER).cast::<u32>() = 0i32 as u32;
        *found.add(MIP_VIEW_PARENT_GL).cast::<u32>() = parent_gl;
        ffi::init_texture_ref_2(output, found.add(MIP_VIEW_VIEW));
        output
    }
}

// Textures::subImage
pub(crate) unsafe extern "C" fn textures_sub_image_2(
    this: Ptr,
    destination: Ptr,
    source: Ptr,
    mut xoffset: i32,
    mut yoffset: i32,
) {
    unsafe {
        if ffi::texture_ref_valid(destination) && ffi::texture_ref_valid(source) {
            let source_tex: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*source.add(TEXTURE_REF_ID).cast::<i32>() as u64);
            let dst_tex: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*destination.add(TEXTURE_REF_ID).cast::<i32>() as u64);
            if view::elements::<96>(source_tex.add(TEXTURE_SUB_TEXTURES)).is_empty() {
                ffi::display_error(c_text(c"Error"), c_text(c"Sub image has no sub_textures"));
                return;
            }
            let tex_data: Ptr = *((view::elements::<96>(source_tex.add(TEXTURE_SUB_TEXTURES))
                .get(0i32 as u64))
            .add(SUB_TEXTURE_TEXTURE_DATA))
            .cast::<Ptr>();
            if tex_data.is_null() {
                ffi::display_error(
                    c_text(c"Error"),
                    c_text(c"Trying to subImage from texture with no data"),
                );
                return;
            }
            ffi::texture_data_ensure_in_ram(tex_data);
            if ffi::texture_data_get_gl_internal_format(tex_data)
                != *dst_tex.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>()
            {
                // only continue if error is because sRGB/linear mismatch
                if (ffi::get_linear_gl_format(ffi::texture_data_get_gl_internal_format(tex_data))
                    as i32)
                    != (ffi::get_linear_gl_format(
                        *dst_tex.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>(),
                    ) as i32)
                {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"textures.cpp", 1013)
                            .bytes(b"Trying to subImage texture of format ")
                            .number((ffi::texture_data_get_gl_internal_format(tex_data)) as u32)
                            .bytes(b" into texture of different format ")
                            .number((dst_tex.add(TEXTURE_INTERNAL_FORMAT)).cast::<u32>().read())
                            .newline();
                    }
                    return;
                }
            }
            let _p1018 = crate::graphics::frame_timers::gpu_zone(c"Textures::subImage");
            ffi::graphics_debug_trace_print(
                ffi::graphics_instance(),
                view::characters(
                    (view::elements::<96>(source_tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                        .add(SUB_TEXTURE_TEXTURE_NAME),
                )
                .first,
            );
            ffi::textures_ensure_in_vram_2(this, destination);
            let dst_id: u32 = *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*destination.add(TEXTURE_REF_ID).cast::<i32>() as u64))
            .add(TEXTURE_GL_TEXTURE_ID))
            .cast::<u32>();
            let mut regen_mipmap: bool = (false as i32)
                == (*((view::elements::<184>(this.add(TEXTURES_TEXTURES))
                    .get(*destination.add(TEXTURE_REF_ID).cast::<i32>() as u64))
                .add(TEXTURE_NO_MIPMAP))
                .cast::<bool>() as i32);
            if ffi::texture_data_is_compressed(tex_data) {
                let reduction_factor: i32 = ffi::graphics_config_texture_reduction_factor(
                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                );
                let mut data_mip_level: i32 = 0i32;
                let mip_levels: i32 = ffi::texture_data_get_mip_levels(tex_data) as i32;
                if !(mip_levels > 0i32) {
                    {
                        crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1030)
                            .bytes(b"Failed assert \x22mipLevels > 0\x22")
                            .newline();
                    }
                }
                let mut target_width: i32 = ffi::texture_data_get_width(tex_data)
                    .wrapping_div(reduction_factor as u32)
                    as i32;
                let mut target_height: i32 = ffi::texture_data_get_height(tex_data)
                    .wrapping_div(reduction_factor as u32)
                    as i32;
                if target_width < 4i32 {
                    target_width = 4i32;
                }
                if target_height < 4i32 {
                    target_height = 4i32;
                }
                {
                    let mut i: i32 = 0i32;
                    'cycle_1: while i < mip_levels {
                        {
                            let width: i32 =
                                ffi::texture_data_get_mip_width(tex_data, data_mip_level as u32)
                                    as i32;
                            let height: i32 =
                                ffi::texture_data_get_mip_height(tex_data, data_mip_level as u32)
                                    as i32;
                            if (width > target_width) && (height > target_height) {
                                data_mip_level = data_mip_level.wrapping_add(1i32);
                            } else {
                                break 'cycle_1;
                            }
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
                {
                    let mut i_2: i32 = 0i32;
                    'cycle_2: while i_2 < mip_levels {
                        {
                            let width_2: i32 =
                                ffi::texture_data_get_mip_width(tex_data, data_mip_level as u32)
                                    as i32;
                            let height_2: i32 =
                                ffi::texture_data_get_mip_height(tex_data, data_mip_level as u32)
                                    as i32;
                            if (width_2 < 4i32) || (height_2 < 4i32) {
                                // TODO: we should also set TEXTURE_MAX_LEVEL
                                // so we don't end up using the mip levels which are not valid
                                // currently since this is only used by decals and those are 512x512
                                // you really shouldn't get far enough away that it matters
                                break 'cycle_2;
                            }
                            resources::compressed_texture_sub_image2_d(
                                dst_id,
                                i_2,
                                xoffset,
                                yoffset,
                                width_2,
                                height_2,
                                *dst_tex.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>(),
                                ffi::texture_data_get_mip_data_size(
                                    tex_data,
                                    0i32 as u32,
                                    data_mip_level as u32,
                                ) as i32,
                                ffi::texture_data_get_mip_data(
                                    tex_data,
                                    0i32 as u32,
                                    data_mip_level as u32,
                                ),
                            );
                            if data_mip_level.wrapping_add(1i32) < mip_levels {
                                data_mip_level = data_mip_level.wrapping_add(1i32);
                            }
                            xoffset = xoffset.wrapping_add(1i32).wrapping_div(2i32);
                            yoffset = yoffset.wrapping_add(1i32).wrapping_div(2i32);
                        }
                        i_2 = i_2.wrapping_add(1i32);
                    }
                }
                regen_mipmap = false;
            } else {
                resources::texture_sub_image2_d(
                    dst_id,
                    0i32,
                    xoffset,
                    yoffset,
                    ffi::texture_data_get_mip_width(tex_data, 0i32 as u32) as i32,
                    ffi::texture_data_get_mip_height(tex_data, 0i32 as u32) as i32,
                    ffi::texture_data_get_gl_base_format(tex_data),
                    ffi::texture_data_get_gl_type(tex_data),
                    ffi::texture_data_get_mip_data(tex_data, 0i32 as u32, 0i32 as u32),
                );
            }
            if regen_mipmap {
                resources::generate_texture_mipmap(dst_id);
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"textures.cpp", 1080)
                    .bytes(b"subImage")
                    .bytes(b": Source or destination is invalid")
                    .newline();
            }
        }
    }
}

// Textures::TextureToVRAM
pub(crate) unsafe extern "C" fn textures_texture_to_vram(this: Ptr, which: u32) {
    unsafe {
        let _p1085 = crate::graphics::frame_timers::gpu_zone(c"TextureToVRAM");
        if !(ffi::list_empty(this.add(TEXTURES_DEFERRED_DELETE_TEXTURES))) {
            {
                let range2: Ptr = this.add(TEXTURES_DEFERRED_DELETE_TEXTURES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::list_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::list_end(dst, range2);
                });
                while ffi::std_different(begin2, end2) {
                    {
                        let mut tex_id: u32 = *ffi::list_iterator_star(begin2).cast::<u32>();
                        {
                            {
                                crate::logging::Line::new(INFO, b"__", b"textures.cpp", 1090)
                                    .bytes(b"Deferred delete of texture ")
                                    .number((tex_id) as u32)
                                    .newline();
                            }
                            ffi::graphics_forget_render_targets(ffi::graphics_instance(), tex_id);
                            resources::delete_textures(1i32, (&raw mut tex_id).cast::<u8>());
                        }
                    }
                    ffi::list_iterator_next(begin2);
                }
            }
            ffi::list_clear(this.add(TEXTURES_DEFERRED_DELETE_TEXTURES));
        }
        let tex: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        if view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).is_empty() {
            {
                crate::logging::Line::new(WARNING, b"__", b"textures.cpp", 1100)
                    .bytes(b"Calling TextureToVRAM on a texture with no sub_textures")
                    .newline();
            }
            return;
        }
        ffi::graphics_debug_trace_print(
            ffi::graphics_instance(),
            view::characters(
                (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                    .add(SUB_TEXTURE_TEXTURE_NAME),
            )
            .first,
        );
        let tex_compressed: bool = ffi::texture_data_is_compressed(
            *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                .add(SUB_TEXTURE_TEXTURE_DATA))
            .cast::<Ptr>(),
        );
        // TODO: silently fix the issue
        {
            let mut i: i32 = 1i32;
            let len: i32 = view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).len() as i32;
            while i < len {
                {
                    let s: Ptr = view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(i as u64);
                    if (ffi::texture_data_is_compressed(
                        *s.add(SUB_TEXTURE_TEXTURE_DATA).cast::<Ptr>(),
                    ) as i32)
                        != (tex_compressed as i32)
                    {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"textures.cpp", 1111)
                                .bytes(b"TextureToVRAM failed (compression mismatch) for ")
                                .text(s.add(SUB_TEXTURE_LOAD_NAME))
                                .newline();
                        }
                        return;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967294u32 {
            return;
        }
        {
            let range1: Ptr = tex.add(TEXTURE_SUB_TEXTURES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<96>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<96>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let sub_texture: Ptr = view::cursor(begin1);
                    {
                        ffi::texture_data_ensure_in_ram(
                            *sub_texture.add(SUB_TEXTURE_TEXTURE_DATA).cast::<Ptr>(),
                        );
                    }
                }
                view::advance_cursor(begin1, 96);
            }
        }
        let is_array: bool =
            view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).len() > (1i32 as u64);
        let is_cube: bool = ffi::texture_data_is_cube(
            *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                .add(SUB_TEXTURE_TEXTURE_DATA))
            .cast::<Ptr>(),
        );
        if is_array && is_cube {
            {
                crate::logging::Line::new(ERROR, b"__", b"textures.cpp", 1127)
                    .bytes(b"cube map arrays not supported")
                    .newline();
            }
            return;
        }
        if *tex.add(TEXTURE_USE_SRGB).cast::<bool>() {
            if (ffi::texture_data_get_color_space(
                *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                    .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>(),
            ) as i32)
                != (S_RGB as i32)
            {}
            ffi::texture_data_set_color_space(
                *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                    .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>(),
                S_RGB,
            );
        } else {
            if (ffi::texture_data_get_color_space(
                *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                    .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>(),
            ) as i32)
                != (LINEAR as i32)
            {}
        }
        // TODO fill this here
        let internal_format: Ptr = tex.add(TEXTURE_INTERNAL_FORMAT);
        let mut num_mips: u32 = ffi::texture_data_get_mip_levels(
            *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                .add(SUB_TEXTURE_TEXTURE_DATA))
            .cast::<Ptr>(),
        );
        if is_array {
            if !(*tex.add(TEXTURE_WIDTH).cast::<i32>() == 0i32) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1150)
                        .bytes(b"Failed assert \x22tex.width == 0\x22")
                        .newline();
                }
            }
            if !(*tex.add(TEXTURE_HEIGHT).cast::<i32>() == 0i32) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1151)
                        .bytes(b"Failed assert \x22tex.height == 0\x22")
                        .newline();
                }
            }
            let mut width: u32 = ffi::texture_data_get_width(
                *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                    .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>(),
            );
            let mut height: u32 = ffi::texture_data_get_height(
                *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                    .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>(),
            );
            {
                let mut i_2: u32 = 1i32 as u32;
                while (i_2 as u64) < view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).len() {
                    {
                        {
                            let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                            width = *(ffi::std_min(
                                (&raw mut width).cast::<u8>(),
                                tmp_7.put(ffi::texture_data_get_width(
                                    *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                        .get(i_2 as u64))
                                    .add(SUB_TEXTURE_TEXTURE_DATA))
                                    .cast::<Ptr>(),
                                )),
                            ))
                            .cast::<u32>();
                        }
                        {
                            let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
                            height = *(ffi::std_min(
                                (&raw mut height).cast::<u8>(),
                                tmp_8.put(ffi::texture_data_get_height(
                                    *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                        .get(i_2 as u64))
                                    .add(SUB_TEXTURE_TEXTURE_DATA))
                                    .cast::<Ptr>(),
                                )),
                            ))
                            .cast::<u32>();
                        }
                        {
                            let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                            num_mips = *(ffi::std_min(
                                (&raw mut num_mips).cast::<u8>(),
                                tmp_9.put(ffi::texture_data_get_mip_levels(
                                    *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                        .get(i_2 as u64))
                                    .add(SUB_TEXTURE_TEXTURE_DATA))
                                    .cast::<Ptr>(),
                                )),
                            ))
                            .cast::<u32>();
                        }
                    }
                    i_2 = i_2.wrapping_add(1u32);
                }
            }
            *tex.add(TEXTURE_WIDTH).cast::<i32>() = width as i32;
            *tex.add(TEXTURE_HEIGHT).cast::<i32>() = height as i32;
        }
        if !(*tex.add(TEXTURE_NO_REDUCE).cast::<bool>()) {
            {
                let place = tex.add(TEXTURE_WIDTH);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_div(
                    ffi::graphics_config_texture_reduction_factor(
                        ffi::graphics_instance().add(GRAPHICS_CONFIG),
                    ),
                );
            };
            {
                let place = tex.add(TEXTURE_HEIGHT);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_div(
                    ffi::graphics_config_texture_reduction_factor(
                        ffi::graphics_instance().add(GRAPHICS_CONFIG),
                    ),
                );
            };
        }
        // the reduced-size paths used to ask for more than the smaller size has)
        let anisotropy: f32 =
            ffi::graphics_config_anisotropy(ffi::graphics_instance().add(GRAPHICS_CONFIG));
        if (tex_compressed as i32) == (false as i32) {
            let _p1178 = crate::graphics::frame_timers::gpu_zone(c"Uncompressed");
            *tex.add(TEXTURE_TEX_TARGET).cast::<u32>() =
                (if is_array { 35866i32 } else { 3553i32 }) as u32;
            ffi::create_gl_texture_2(tex);
            let id: u32 = *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>();
            if !(*tex.add(TEXTURE_NO_MIPMAP).cast::<bool>()) && (num_mips > (1i32 as u32)) {
                ffi::textures_set_samplingi(
                    this,
                    tex,
                    10241i32 as u32,
                    *tex.add(TEXTURE_MIN_FILTER).cast::<u32>() as i32,
                );
            } else {
                ffi::textures_set_samplingi(this, tex, 10241i32 as u32, 9729i32);
            }
            ffi::textures_set_samplingi(
                this,
                tex,
                10240i32 as u32,
                *tex.add(TEXTURE_MAG_FILTER).cast::<u32>() as i32,
            );
            ffi::textures_set_samplingi(
                this,
                tex,
                10242i32 as u32,
                *tex.add(TEXTURE_WRAP_S).cast::<u32>() as i32,
            );
            ffi::textures_set_samplingi(
                this,
                tex,
                10243i32 as u32,
                *tex.add(TEXTURE_WRAP_T).cast::<u32>() as i32,
            );
            if anisotropy != 0.0f32 {
                ffi::textures_set_samplingf(this, tex, 34046i32 as u32, anisotropy);
            }
            *internal_format.cast::<u32>() = 6408i32 as u32;
            let mut allocated: bool = false;
            let mut levels: i32 = 1i32;
            {
                let mut slice: u32 = 0i32 as u32;
                while slice < *tex.add(TEXTURE_NUM_SLICES).cast::<u32>() {
                    {
                        let tex_data: Ptr =
                            *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                .get(slice as u64))
                            .add(SUB_TEXTURE_TEXTURE_DATA))
                            .cast::<Ptr>();
                        // TODO: check formats
                        if tex_data.is_null() {
                            ffi::fatal_error(
                                c_text(c"Error"),
                                c_text(c"Compressed slice in uncompressed texture array"),
                            );
                        }
                        ffi::texture_data_ensure_in_ram(tex_data);
                        if !(*tex.add(TEXTURE_NO_MIPMAP).cast::<bool>())
                            && !ffi::texture_data_has_mipmaps(tex_data)
                        {
                            let _p1212 =
                                crate::graphics::frame_timers::gpu_zone(c"GenerateMipmaps");
                            let success: bool = ffi::texture_data_generate_mipmaps(tex_data);
                            if !success {
                                ffi::fatal_error(
                                    c_text(c"Error"),
                                    c_text(c"Mipmap generation failed"),
                                );
                            }
                            {};
                        }
                        let mut start_mip: u32 = 0i32 as u32;
                        while (start_mip < ffi::texture_data_get_mip_levels(tex_data))
                            && ((ffi::texture_data_get_mip_width(tex_data, start_mip) as i32)
                                > *tex.add(TEXTURE_WIDTH).cast::<i32>())
                        {
                            start_mip = start_mip.wrapping_add(1u32);
                        }
                        *internal_format.cast::<u32>() =
                            ffi::texture_data_get_gl_internal_format(tex_data);
                        *tex.add(TEXTURE_FORMAT).cast::<u32>() =
                            ffi::texture_data_get_gl_base_format(tex_data);
                        if !allocated {
                            // The levels uploaded below (as before: startMip up to num_mips)
                            let base: u32 = {
                                let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
                                *(ffi::std_min(
                                    (&raw mut start_mip).cast::<u8>(),
                                    tmp_10.put(
                                        ffi::texture_data_get_mip_levels(tex_data)
                                            .wrapping_sub(1i32 as u32),
                                    ),
                                ))
                                .cast::<u32>()
                            };
                            let width_2: i32 =
                                ffi::texture_data_get_mip_width(tex_data, base) as i32;
                            let height_2: i32 =
                                ffi::texture_data_get_mip_height(tex_data, base) as i32;
                            {
                                levels = crate::math::scalar::maximum::<i32>(
                                    1i32,
                                    crate::math::scalar::minimum::<i32>(
                                        (num_mips as i32).wrapping_sub(start_mip as i32),
                                        mip_levels_2d(width_2, height_2),
                                    ),
                                );
                            }
                            if is_array {
                                resources::texture_storage3_d(
                                    id,
                                    levels,
                                    ffi::sized_format(*internal_format.cast::<u32>()),
                                    width_2,
                                    height_2,
                                    *tex.add(TEXTURE_NUM_SLICES).cast::<u32>() as i32,
                                );
                            } else {
                                resources::texture_storage2_d(
                                    id,
                                    levels,
                                    ffi::sized_format(*internal_format.cast::<u32>()),
                                    width_2,
                                    height_2,
                                );
                            }
                            allocated = true;
                        }
                        if is_array {
                            if !((ffi::texture_data_get_width(tex_data)
                                == ffi::texture_data_get_width(
                                    *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                        .get(0i32 as u64))
                                    .add(SUB_TEXTURE_TEXTURE_DATA))
                                    .cast::<Ptr>(),
                                ))
                                && (ffi::texture_data_get_height(tex_data)
                                    == ffi::texture_data_get_height(
                                        *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                            .get(0i32 as u64))
                                        .add(SUB_TEXTURE_TEXTURE_DATA))
                                        .cast::<Ptr>(),
                                    )))
                            {
                                {
                                    crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1244)
                                        .bytes(b"Failed assert \x22tex_data->GetWidth() == tex.sub_textures[0].texture_data->GetWidth() && tex_data->GetHeight() == tex.sub_textures[0].texture_data->GetHeight()\x22")
                                        .newline();
                                }
                            }
                            {
                                let mut i_3: u32 = start_mip;
                                while (i_3 < num_mips)
                                    && ((i_3.wrapping_sub(start_mip) as i32) < levels)
                                {
                                    {
                                        let _p1246 = crate::graphics::frame_timers::gpu_zone(
                                            c"glTextureSubImage3D",
                                        );
                                        resources::texture_sub_image3_d(
                                            id,
                                            i_3.wrapping_sub(start_mip) as i32,
                                            0i32,
                                            0i32,
                                            slice as i32,
                                            ffi::texture_data_get_mip_width(tex_data, i_3) as i32,
                                            ffi::texture_data_get_mip_height(tex_data, i_3) as i32,
                                            1i32,
                                            ffi::texture_data_get_gl_base_format(tex_data),
                                            ffi::texture_data_get_gl_type(tex_data),
                                            ffi::texture_data_get_mip_data(
                                                tex_data,
                                                0i32 as u32,
                                                i_3,
                                            ),
                                        );
                                    }
                                    i_3 = i_3.wrapping_add(1u32);
                                }
                            }
                        } else {
                            {
                                let mut i_4: u32 = start_mip;
                                while (i_4 < num_mips)
                                    && ((i_4.wrapping_sub(start_mip) as i32) < levels)
                                {
                                    {
                                        let _p1254 = crate::graphics::frame_timers::gpu_zone(
                                            c"glTextureSubImage2D",
                                        );
                                        resources::texture_sub_image2_d(
                                            id,
                                            i_4.wrapping_sub(start_mip) as i32,
                                            0i32,
                                            0i32,
                                            ffi::texture_data_get_mip_width(tex_data, i_4) as i32,
                                            ffi::texture_data_get_mip_height(tex_data, i_4) as i32,
                                            ffi::texture_data_get_gl_base_format(tex_data),
                                            ffi::texture_data_get_gl_type(tex_data),
                                            ffi::texture_data_get_mip_data(
                                                tex_data,
                                                0i32 as u32,
                                                i_4,
                                            ),
                                        );
                                    }
                                    i_4 = i_4.wrapping_add(1u32);
                                }
                            }
                        }
                    }
                    slice = slice.wrapping_add(1u32);
                }
            }
        } else {
            let _p1267 = crate::graphics::frame_timers::gpu_zone(c"Compressed");
            let mut skip_levels: i32 = 0i32;
            if !(*tex.add(TEXTURE_NO_REDUCE).cast::<bool>()) {
                skip_levels = ffi::graphics_config_texture_reduce(
                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                );
            }
            if is_cube {
                *tex.add(TEXTURE_TEX_TARGET).cast::<u32>() = 34067i32 as u32;
                ffi::create_gl_texture_2(tex);
                let id_2: u32 = *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>();
                ffi::textures_set_samplingi(
                    this,
                    tex,
                    10241i32 as u32,
                    *tex.add(TEXTURE_MIN_FILTER).cast::<u32>() as i32,
                );
                ffi::textures_set_samplingi(
                    this,
                    tex,
                    10240i32 as u32,
                    *tex.add(TEXTURE_MAG_FILTER).cast::<u32>() as i32,
                );
                ffi::textures_set_samplingi(this, tex, 10242i32 as u32, 33071i32);
                ffi::textures_set_samplingi(this, tex, 10243i32 as u32, 33071i32);
                ffi::textures_set_samplingi(this, tex, 32882i32 as u32, 33071i32);
                *tex.add(TEXTURE_CUBE_MAP).cast::<bool>() = true;
                if anisotropy != 0.0f32 {
                    ffi::textures_set_samplingf(this, tex, 34046i32 as u32, anisotropy);
                }
                let tex_data_2: Ptr = *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                    .get(0i32 as u64))
                .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>();
                if tex_data_2.is_null() {
                    {
                        crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1293)
                            .bytes(b"Failed assert \x22tex_data\x22")
                            .newline();
                    }
                }
                *internal_format.cast::<u32>() =
                    ffi::texture_data_get_gl_internal_format(tex_data_2);
                ffi::texture_data_ensure_in_ram(tex_data_2);
                // The levels uploaded below: from skip_levels to the first empty one
                let mut mip_count: i32 = 0i32;
                while ((mip_count < (ffi::texture_data_get_mip_levels(tex_data_2) as i32))
                    && (ffi::texture_data_get_mip_width(tex_data_2, mip_count as u32)
                        != (0i32 as u32)))
                    && (ffi::texture_data_get_mip_height(tex_data_2, mip_count as u32)
                        != (0i32 as u32))
                {
                    mip_count = mip_count.wrapping_add(1i32);
                }
                {
                    skip_levels = crate::math::scalar::maximum::<i32>(
                        0i32,
                        crate::math::scalar::minimum::<i32>(
                            skip_levels,
                            mip_count.wrapping_sub(1i32),
                        ),
                    );
                }
                let base_width: i32 =
                    ffi::texture_data_get_mip_width(tex_data_2, skip_levels as u32) as i32;
                let base_height: i32 =
                    ffi::texture_data_get_mip_height(tex_data_2, skip_levels as u32) as i32;
                let levels_2: i32 = {
                    crate::math::scalar::maximum::<i32>(
                        1i32,
                        crate::math::scalar::minimum::<i32>(
                            mip_count.wrapping_sub(skip_levels),
                            mip_levels_2d(base_width, base_height),
                        ),
                    )
                };
                resources::texture_storage2_d(
                    id_2,
                    levels_2,
                    ffi::sized_format(*internal_format.cast::<u32>()),
                    base_width,
                    base_height,
                );
                {
                    let mut j: u32 = 0i32 as u32;
                    while j < ffi::texture_data_get_num_faces(tex_data_2) {
                        {
                            {
                                let mut i_5: i32 = skip_levels;
                                while i_5 < skip_levels.wrapping_add(levels_2) {
                                    {
                                        let width_3: i32 =
                                            ffi::texture_data_get_mip_width(tex_data_2, i_5 as u32)
                                                as i32;
                                        let height_3: i32 = ffi::texture_data_get_mip_height(
                                            tex_data_2, i_5 as u32,
                                        )
                                            as i32;
                                        if ffi::texture_data_is_compressed(tex_data_2) {
                                            resources::compressed_texture_sub_image3_d(
                                                id_2,
                                                i_5.wrapping_sub(skip_levels),
                                                0i32,
                                                0i32,
                                                j as i32,
                                                width_3,
                                                height_3,
                                                1i32,
                                                *internal_format.cast::<u32>(),
                                                ffi::texture_data_get_mip_data_size(
                                                    tex_data_2, j, i_5 as u32,
                                                )
                                                    as i32,
                                                ffi::texture_data_get_mip_data(
                                                    tex_data_2,
                                                    (34069i32 as u32).wrapping_add(j),
                                                    i_5 as u32,
                                                ),
                                            );
                                        } else {
                                            resources::texture_sub_image3_d(
                                                id_2,
                                                i_5.wrapping_sub(skip_levels),
                                                0i32,
                                                0i32,
                                                j as i32,
                                                width_3,
                                                height_3,
                                                1i32,
                                                ffi::texture_data_get_gl_base_format(tex_data_2),
                                                ffi::texture_data_get_gl_type(tex_data_2),
                                                ffi::texture_data_get_mip_data(
                                                    tex_data_2,
                                                    (34069i32 as u32).wrapping_add(j),
                                                    i_5 as u32,
                                                ),
                                            );
                                        }
                                    }
                                    i_5 = i_5.wrapping_add(1i32);
                                }
                            }
                        }
                        j = j.wrapping_add(1u32);
                    }
                }
                if !(view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).len() == (1i32 as u64)) {
                    {
                        crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1328)
                            .bytes(b"Failed assert \x22tex.sub_textures.size() == 1\x22")
                            .newline();
                    }
                }
            } else {
                if !(!(view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).is_empty())) {
                    {
                        crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1330)
                            .bytes(b"Failed assert \x22!tex.sub_textures.empty()\x22")
                            .newline();
                    }
                }
                *tex.add(TEXTURE_TEX_TARGET).cast::<u32>() =
                    (if is_array { 35866i32 } else { 3553i32 }) as u32;
                ffi::create_gl_texture_2(tex);
                let id_3: u32 = *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>();
                ffi::textures_set_samplingi(
                    this,
                    tex,
                    10241i32 as u32,
                    *tex.add(TEXTURE_MIN_FILTER).cast::<u32>() as i32,
                );
                ffi::textures_set_samplingi(
                    this,
                    tex,
                    10240i32 as u32,
                    *tex.add(TEXTURE_MAG_FILTER).cast::<u32>() as i32,
                );
                ffi::textures_set_samplingi(
                    this,
                    tex,
                    10242i32 as u32,
                    *tex.add(TEXTURE_WRAP_S).cast::<u32>() as i32,
                );
                ffi::textures_set_samplingi(
                    this,
                    tex,
                    10243i32 as u32,
                    *tex.add(TEXTURE_WRAP_T).cast::<u32>() as i32,
                );
                if anisotropy != 0.0f32 {
                    ffi::textures_set_samplingf(this, tex, 34046i32 as u32, anisotropy);
                }
                if !is_array {
                    let tex_data_3: Ptr = *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                        .get(0i32 as u64))
                    .add(SUB_TEXTURE_TEXTURE_DATA))
                    .cast::<Ptr>();
                    if tex_data_3.is_null() {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1347)
                                .bytes(b"Failed assert \x22tex_data\x22")
                                .newline();
                        }
                    }
                    *internal_format.cast::<u32>() =
                        ffi::texture_data_get_gl_internal_format(tex_data_3);
                    ffi::texture_data_ensure_in_ram(tex_data_3);
                    let mip_count_2: i32 = ffi::texture_data_get_mip_levels(tex_data_3) as i32;
                    let temp_skip_levels: i32 = {
                        crate::math::scalar::maximum::<i32>(
                            0i32,
                            crate::math::scalar::minimum::<i32>(
                                skip_levels,
                                mip_count_2.wrapping_sub(1i32),
                            ),
                        )
                    };
                    let base_width_2: i32 =
                        ffi::texture_data_get_mip_width(tex_data_3, temp_skip_levels as u32) as i32;
                    let base_height_2: i32 =
                        ffi::texture_data_get_mip_height(tex_data_3, temp_skip_levels as u32)
                            as i32;
                    let levels_3: i32 = {
                        crate::math::scalar::maximum::<i32>(
                            1i32,
                            crate::math::scalar::minimum::<i32>(
                                mip_count_2.wrapping_sub(temp_skip_levels),
                                mip_levels_2d(base_width_2, base_height_2),
                            ),
                        )
                    };
                    resources::texture_storage2_d(
                        id_3,
                        levels_3,
                        ffi::sized_format(*internal_format.cast::<u32>()),
                        base_width_2,
                        base_height_2,
                    );
                    {
                        let mut i_6: i32 = temp_skip_levels;
                        while i_6 < temp_skip_levels.wrapping_add(levels_3) {
                            {
                                if ffi::texture_data_is_compressed(tex_data_3) {
                                    resources::compressed_texture_sub_image2_d(
                                        id_3,
                                        i_6.wrapping_sub(temp_skip_levels),
                                        0i32,
                                        0i32,
                                        ffi::texture_data_get_mip_width(tex_data_3, i_6 as u32)
                                            as i32,
                                        ffi::texture_data_get_mip_height(tex_data_3, i_6 as u32)
                                            as i32,
                                        *internal_format.cast::<u32>(),
                                        ffi::texture_data_get_mip_data_size(
                                            tex_data_3,
                                            0i32 as u32,
                                            i_6 as u32,
                                        ) as i32,
                                        ffi::texture_data_get_mip_data(
                                            tex_data_3,
                                            0i32 as u32,
                                            i_6 as u32,
                                        ),
                                    );
                                } else {
                                    resources::texture_sub_image2_d(
                                        id_3,
                                        i_6.wrapping_sub(temp_skip_levels),
                                        0i32,
                                        0i32,
                                        ffi::texture_data_get_mip_width(tex_data_3, i_6 as u32)
                                            as i32,
                                        ffi::texture_data_get_mip_height(tex_data_3, i_6 as u32)
                                            as i32,
                                        ffi::texture_data_get_gl_base_format(tex_data_3),
                                        ffi::texture_data_get_gl_type(tex_data_3),
                                        ffi::texture_data_get_mip_data(
                                            tex_data_3,
                                            0i32 as u32,
                                            i_6 as u32,
                                        ),
                                    );
                                }
                            }
                            i_6 = i_6.wrapping_add(1i32);
                        }
                    }
                } else {
                    // array texture
                    let tex_data_4: Ptr = *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                        .get(0i32 as u64))
                    .add(SUB_TEXTURE_TEXTURE_DATA))
                    .cast::<Ptr>();
                    if tex_data_4.is_null() {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1382)
                                .bytes(b"Failed assert \x22tex_data\x22")
                                .newline();
                        }
                    }
                    *internal_format.cast::<u32>() =
                        ffi::texture_data_get_gl_internal_format(tex_data_4);
                    ffi::texture_data_ensure_in_ram(tex_data_4);
                    let levels_4: i32 = {
                        crate::math::scalar::maximum::<i32>(
                            1i32,
                            crate::math::scalar::minimum::<i32>(
                                num_mips as i32,
                                mip_levels_2d(
                                    *tex.add(TEXTURE_WIDTH).cast::<i32>(),
                                    *tex.add(TEXTURE_HEIGHT).cast::<i32>(),
                                ),
                            ),
                        )
                    };
                    resources::texture_storage3_d(
                        id_3,
                        levels_4,
                        ffi::sized_format(*internal_format.cast::<u32>()),
                        *tex.add(TEXTURE_WIDTH).cast::<i32>(),
                        *tex.add(TEXTURE_HEIGHT).cast::<i32>(),
                        *tex.add(TEXTURE_NUM_SLICES).cast::<u32>() as i32,
                    );
                    {
                        let mut slice_2: u32 = 0i32 as u32;
                        while slice_2 < *tex.add(TEXTURE_NUM_SLICES).cast::<u32>() {
                            {
                                let tex_data_5: Ptr =
                                    *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                        .get(slice_2 as u64))
                                    .add(SUB_TEXTURE_TEXTURE_DATA))
                                    .cast::<Ptr>();
                                let mut width_4: i32 =
                                    ffi::texture_data_get_width(tex_data_5) as i32;
                                let mut height_4: i32 =
                                    ffi::texture_data_get_height(tex_data_5) as i32;
                                if !ffi::texture_data_is_compressed(tex_data_5) {
                                    {
                                        crate::logging::Line::new(
                                            FATAL,
                                            b"__",
                                            b"textures.cpp",
                                            1397,
                                        )
                                        .bytes(b"Failed assert \x22tex_data->IsCompressed()\x22")
                                        .newline();
                                    }
                                }
                                if !(num_mips <= ffi::texture_data_get_mip_levels(tex_data_5)) {
                                    {
                                        crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1398)
                                            .bytes(b"Failed assert \x22num_mips <= tex_data->GetMipLevels()\x22")
                                            .newline();
                                    }
                                }
                                // in case the slice is larger than others find the starting level
                                let mut start_mip_2: u32 = 0u32;
                                {
                                    start_mip_2 = 0i32 as u32;
                                    'cycle_14: while start_mip_2
                                        < ffi::texture_data_get_mip_levels(tex_data_5)
                                    {
                                        {
                                            if (width_4 == *tex.add(TEXTURE_WIDTH).cast::<i32>())
                                                && (height_4
                                                    == *tex.add(TEXTURE_HEIGHT).cast::<i32>())
                                            {
                                                break 'cycle_14;
                                            }
                                            {
                                                width_4 = crate::math::scalar::maximum::<i32>(
                                                    1i32,
                                                    width_4.wrapping_add(1i32).wrapping_div(2i32),
                                                );
                                            }
                                            {
                                                height_4 = crate::math::scalar::maximum::<i32>(
                                                    1i32,
                                                    height_4.wrapping_add(1i32).wrapping_div(2i32),
                                                );
                                            }
                                        }
                                        start_mip_2 = start_mip_2.wrapping_add(1u32);
                                    }
                                }
                                {
                                    let mut i_7: u32 = start_mip_2;
                                    while (i_7 < ffi::texture_data_get_mip_levels(tex_data_5))
                                        && ((i_7.wrapping_sub(start_mip_2) as i32) < levels_4)
                                    {
                                        {
                                            resources::compressed_texture_sub_image3_d(
                                                id_3,
                                                i_7.wrapping_sub(start_mip_2) as i32,
                                                0i32,
                                                0i32,
                                                slice_2 as i32,
                                                width_4,
                                                height_4,
                                                1i32,
                                                *internal_format.cast::<u32>(),
                                                ffi::texture_data_get_mip_data_size(
                                                    tex_data_5,
                                                    0i32 as u32,
                                                    i_7,
                                                )
                                                    as i32,
                                                ffi::texture_data_get_mip_data(
                                                    tex_data_5,
                                                    0i32 as u32,
                                                    i_7,
                                                ),
                                            );
                                            {
                                                width_4 = crate::math::scalar::maximum::<i32>(
                                                    1i32,
                                                    width_4.wrapping_add(1i32).wrapping_div(2i32),
                                                );
                                            }
                                            {
                                                height_4 = crate::math::scalar::maximum::<i32>(
                                                    1i32,
                                                    height_4.wrapping_add(1i32).wrapping_div(2i32),
                                                );
                                            }
                                        }
                                        i_7 = i_7.wrapping_add(1u32);
                                    }
                                }
                            }
                            slice_2 = slice_2.wrapping_add(1u32);
                        }
                    }
                }
            }
        }
        if *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() == 4294967294u32 {
            ffi::display_error(
                c_text(c"Error"),
                c_text(c"Texture ID is overlapping with UNLOADED_ID"),
            );
        }
        if {
            (crate::internal::config::lookup::boolean("texture_minimize_ram") as i32)
                == (true as i32)
        } {
            ffi::texture_data_unload_data(
                *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                    .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>(),
            );
        }
        if !(*tex.add(TEXTURE_TEX_TARGET).cast::<u32>() != (0i32 as u32)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1440)
                    .bytes(b"Failed assert \x22tex.tex_target != 0\x22")
                    .newline();
            }
        }
    }
}

// Textures::drawTexture
pub(crate) unsafe extern "C" fn textures_draw_texture(
    this: Ptr,
    id: Ptr,
    mut where_value: crate::view::Components<3>,
    mut size: f32,
    mut rotation: f32,
) {
    let where_value = (&raw mut where_value).cast::<u8>();
    unsafe {
        // no coloring
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let shader_id: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"simple_2d #TEXTURE #FLIPPED"));
                }),
            )
        };
        ffi::shaders_create_program(shaders, shader_id);
        let uniform_mvp_mat: i32 = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                }),
                shader_id,
            )
        };
        let uniform_color: i32 = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color"));
                }),
                shader_id,
            )
        };
        ffi::shaders_set_program(shaders, shader_id);
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
        ffi::graphics_set_gl_state(graphics, gl_state);
        let proj_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_mat = proj_mat_storage.create(|dst| {
            ffi::init_tmat4x4(dst);
        });
        {
            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<64>::new(None));
            ffi::tmat4x4_assign(
                proj_mat,
                tmp_9.create(|dst| {
                    ffi::reverse_z(
                        dst,
                        tmp_8.create(|dst| {
                            ffi::glm_ortho(
                                dst,
                                tmp_4.put(0.0f32),
                                tmp_5.put(*graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32),
                                tmp_6.put(0.0f32),
                                tmp_7.put(
                                    *graphics
                                        .add(GRAPHICS_WINDOW_DIMS)
                                        .wrapping_add(4)
                                        .cast::<i32>() as f32,
                                ),
                            );
                        }),
                    );
                }),
            );
        }
        let modelview_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let modelview_mat = {
            let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
            modelview_mat_storage.create(|dst| {
                ffi::init_tmat4x4_2(dst, tmp_10.put(1.0f32));
            })
        };
        {
            let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_12 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_13 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_15 = std::pin::pin!(Storage::<64>::new(None));
            ffi::tmat4x4_assign(
                modelview_mat,
                tmp_15.create(|dst| {
                    ffi::glm_translate(
                        dst,
                        modelview_mat,
                        tmp_14.create(|dst| {
                            ffi::init_tvec3(
                                dst,
                                tmp_11.put(
                                    *(where_value.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        - (size * 0.5f32),
                                ),
                                tmp_12.put(
                                    *(where_value.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        - (size * 0.5f32),
                                ),
                                tmp_13.put(0i32),
                            );
                        }),
                    );
                }),
            );
        }
        {
            let tmp_16 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_18 = std::pin::pin!(Storage::<64>::new(None));
            ffi::tmat4x4_assign(
                modelview_mat,
                tmp_18.create(|dst| {
                    ffi::glm_scale(
                        dst,
                        modelview_mat,
                        tmp_17.create(|dst| {
                            ffi::init_tvec3_2(
                                dst,
                                (&raw mut size).cast::<u8>(),
                                (&raw mut size).cast::<u8>(),
                                tmp_16.put(1.0f32),
                            );
                        }),
                    );
                }),
            );
        }
        {
            let tmp_19 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_20 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_21 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_22 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_23 = std::pin::pin!(Storage::<64>::new(None));
            ffi::tmat4x4_assign(
                modelview_mat,
                tmp_23.create(|dst| {
                    ffi::glm_translate(
                        dst,
                        modelview_mat,
                        tmp_22.create(|dst| {
                            ffi::init_tvec3_2(
                                dst,
                                tmp_19.put(0.5f32),
                                tmp_20.put(0.5f32),
                                tmp_21.put(0.5f32),
                            );
                        }),
                    );
                }),
            );
        }
        {
            let tmp_24 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_25 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_26 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_27 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_28 = std::pin::pin!(Storage::<64>::new(None));
            ffi::tmat4x4_assign(
                modelview_mat,
                tmp_28.create(|dst| {
                    ffi::glm_rotate(
                        dst,
                        modelview_mat,
                        (&raw mut rotation).cast::<u8>(),
                        tmp_27.create(|dst| {
                            ffi::init_tvec3_2(
                                dst,
                                tmp_24.put(0.0f32),
                                tmp_25.put(0.0f32),
                                tmp_26.put(1.0f32),
                            );
                        }),
                    );
                }),
            );
        }
        {
            let tmp_29 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_30 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_31 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_32 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_33 = std::pin::pin!(Storage::<64>::new(None));
            ffi::tmat4x4_assign(
                modelview_mat,
                tmp_33.create(|dst| {
                    ffi::glm_translate(
                        dst,
                        modelview_mat,
                        tmp_32.create(|dst| {
                            ffi::init_tvec3_2(
                                dst,
                                tmp_29.put(-0.5f32),
                                tmp_30.put(-0.5f32),
                                tmp_31.put(-0.5f32),
                            );
                        }),
                    );
                }),
            );
        }
        let mvp_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let mvp_mat = mvp_mat_storage.create(|dst| {
            ffi::glm_detail_star(dst, proj_mat, modelview_mat);
        });
        static ONCE_VERTS: OnceValue<64> = OnceValue::new(None);
        let verts = ONCE_VERTS.get(|dst| {
            {
                zero_bytes(dst, 64);
                *dst.add(0).cast::<f32>() = 0i32 as f32;
                *dst.add(4).cast::<f32>() = 0i32 as f32;
                *dst.add(8).cast::<f32>() = 0i32 as f32;
                *dst.add(12).cast::<f32>() = 0i32 as f32;
                *dst.add(16).cast::<f32>() = 1_f32;
                *dst.add(20).cast::<f32>() = 0i32 as f32;
                *dst.add(24).cast::<f32>() = 1_f32;
                *dst.add(28).cast::<f32>() = 0i32 as f32;
                *dst.add(32).cast::<f32>() = 1_f32;
                *dst.add(36).cast::<f32>() = 1_f32;
                *dst.add(40).cast::<f32>() = 1_f32;
                *dst.add(44).cast::<f32>() = 1_f32;
                *dst.add(48).cast::<f32>() = 0i32 as f32;
                *dst.add(52).cast::<f32>() = 1_f32;
                *dst.add(56).cast::<f32>() = 0i32 as f32;
                *dst.add(60).cast::<f32>() = 1_f32;
            };
        });
        static ONCE_INDICES: OnceValue<24> = OnceValue::new(None);
        let indices = ONCE_INDICES.get(|dst| {
            {
                zero_bytes(dst, 24);
                *dst.add(0).cast::<u32>() = 0i32 as u32;
                *dst.add(4).cast::<u32>() = 1i32 as u32;
                *dst.add(8).cast::<u32>() = 2i32 as u32;
                *dst.add(12).cast::<u32>() = 0i32 as u32;
                *dst.add(16).cast::<u32>() = 2i32 as u32;
                *dst.add(20).cast::<u32>() = 3i32 as u32;
            };
        });
        static ONCE_VERT_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
        let vert_vbo = ONCE_VERT_VBO.get(|dst| {
            ffi::init_vbo_container(dst);
        });
        static ONCE_INDEX_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
        let index_vbo = ONCE_INDEX_VBO.get(|dst| {
            ffi::init_vbo_container(dst);
        });
        static mut vbo_filled: bool = false;
        if !vbo_filled {
            ffi::vbo_container_fill(
                vert_vbo,
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                64u64 as u32,
                verts,
            );
            ffi::vbo_container_fill(
                index_vbo,
                ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                24u64 as u32,
                indices,
            );
            vbo_filled = true;
        }
        // Overgrowth Online (GL 4.6 stage 2.4): the textured quad, interleaved
        // (vertex 2, tex coord 2)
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
                    *dst.add(0).cast::<u32>() = ffi::vbo_container_id(vert_vbo);
                    *dst.add(4).cast::<u32>() = ffi::vbo_container_id(vert_vbo);
                };
            });
            let offsets_storage = std::pin::pin!(Storage::<16>::new(None));
            let offsets = offsets_storage.create(|dst| {
                {
                    zero_bytes(dst, 16);
                    *dst.add(0).cast::<i64>() = 0i32 as i64;
                    *dst.add(8).cast::<i64>() = 0i32 as i64;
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
                shader_id,
                3i32 as u32,
                buffers,
                offsets,
                strides,
                ffi::vbo_container_id(index_vbo),
            );
        }
        let num_indices: i32 = 6i32;
        ffi::shaders_set_uniform_mat4(ffi::shaders_instance(), uniform_mvp_mat, mvp_mat);
        let color_storage = std::pin::pin!(Storage::<16>::new(None));
        let color = color_storage.create(|dst| {
            (view::Components::<4>::splat(1.0f32)).store(dst);
        });
        ffi::shaders_set_uniform_vec4(
            ffi::shaders_instance(),
            uniform_color,
            color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
        );
        ffi::textures_bind_texture(this, id, 0i32);
        ffi::graphics_draw_elements(
            graphics,
            4i32 as u32,
            num_indices as u32,
            5125i32 as u32,
            NULL,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_bind_element_vbo(graphics, 0i32);
        ffi::graphics_bind_array_vbo(graphics, 0i32);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}

// Textures::AllocateFreeSlot
pub(crate) unsafe extern "C" fn textures_allocate_free_slot(this: Ptr) -> i32 {
    unsafe {
        if view::elements::<4>(this.add(TEXTURES_FREE_SPACES)).is_empty() {
            let id: i32 = view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() as i32;
            ffi::vector_resize_3(this.add(TEXTURES_TEXTURES), id.wrapping_add(1i32) as u64);
            *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(id as u64))
                .add(TEXTURE_REF_COUNT))
            .cast::<i32>() = 1i32;
            *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(id as u64))
                .add(TEXTURE_NOTIFY_ON_DISPOSE))
            .cast::<bool>() = false;
            id
        } else {
            let which_space: i32 =
                *(view::elements::<4>(this.add(TEXTURES_FREE_SPACES)).back()).cast::<u32>() as i32;
            ffi::vector_resize_4(
                this.add(TEXTURES_FREE_SPACES),
                (view::elements::<4>(this.add(TEXTURES_FREE_SPACES)).len())
                    .wrapping_sub(1i32 as u64),
            );
            if !(*((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which_space as u64))
                .add(TEXTURE_REF_COUNT))
            .cast::<i32>()
                == 0i32)
            {
                {
                    crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1540)
                        .bytes(b"Failed assert \x22textures[which_space].ref_count == 0\x22")
                        .newline();
                }
            }
            if !(*((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which_space as u64))
                .add(TEXTURE_GL_TEXTURE_ID))
            .cast::<u32>()
                == 4294967294u32)
            {
                {
                    crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1541)
                        .bytes(b"Failed assert \x22textures[which_space].gl_texture_id == UNLOADED_ID\x22")
                        .newline();
                }
            }
            if !(ffi::std_equal(
                (view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which_space as u64))
                    .add(TEXTURE_NAME),
                c_text(c"Disposed"),
            )) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1542)
                        .bytes(
                            b"Failed assert \x22textures[which_space].name == \x22Disposed\x22\x22",
                        )
                        .newline();
                }
            }
            *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which_space as u64))
                .add(TEXTURE_NOTIFY_ON_DISPOSE))
            .cast::<bool>() = false;
            *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which_space as u64))
                .add(TEXTURE_REF_COUNT))
            .cast::<i32>() = 1i32;
            which_space
        }
    }
}

// Textures::DeleteUnusedTextures
pub(crate) unsafe extern "C" fn textures_delete_unused_textures(this: Ptr) {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let mut num_deleted: i32 = 0i32;
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() {
                {
                    if (*((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(i as u64))
                        .add(TEXTURE_REF_COUNT))
                    .cast::<i32>()
                        <= 0i32)
                        && ((*((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(i as u64))
                            .add(TEXTURE_GL_TEXTURE_ID))
                        .cast::<u32>()
                            != 4294967294u32)
                            || !(view::elements::<96>(
                                (view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(i as u64))
                                    .add(TEXTURE_SUB_TEXTURES),
                            )
                            .is_empty()))
                    {
                        ffi::textures_dispose_texture(this, i as i32);
                        num_deleted = num_deleted.wrapping_add(1i32);
                    } else {
                        if *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(i as u64))
                            .add(TEXTURE_REF_COUNT))
                        .cast::<i32>()
                            > 0i32
                        {}
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

// Textures::makeCubemapTextureInternal
pub(crate) unsafe extern "C" fn textures_make_cubemap_texture_internal(
    this: Ptr,
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
    mipmap_param: u32,
) -> u32 {
    unsafe {
        let which: u32 = ffi::textures_allocate_free_slot(this) as u32;
        let texture: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        ffi::texture_init(texture);
        *texture.add(TEXTURE_CUBE_MAP).cast::<bool>() = true;
        *texture.add(TEXTURE_WIDTH).cast::<i32>() = width;
        *texture.add(TEXTURE_HEIGHT).cast::<i32>() = height;
        *texture.add(TEXTURE_TEX_TARGET).cast::<u32>() = 34067i32 as u32;
        *texture.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>() = internal_format as u32;
        *texture.add(TEXTURE_FORMAT).cast::<u32>() = format as u32;
        *texture.add(TEXTURE_USE_SRGB).cast::<bool>() = internal_format == 35906i32;
        ffi::create_gl_texture_2(texture);
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967295u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1583)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != INVALID_ID\x22")
                    .newline();
            }
        }
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967294u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1584)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != UNLOADED_ID\x22")
                    .newline();
            }
        }
        *texture.add(TEXTURE_MAG_FILTER).cast::<u32>() = 9729i32 as u32;
        if (mipmap_param as i32) == (NO_MIPMAPS as i32) {
            *texture.add(TEXTURE_MIN_FILTER).cast::<u32>() = 9729i32 as u32;
        } else {
            *texture.add(TEXTURE_MIN_FILTER).cast::<u32>() = 9987i32 as u32;
        }
        *texture.add(TEXTURE_WRAP_S).cast::<u32>() = 33071i32 as u32;
        *texture.add(TEXTURE_WRAP_T).cast::<u32>() = 33071i32 as u32;
        let id: u32 = *texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>();
        ffi::textures_set_samplingi(
            this,
            texture,
            10241i32 as u32,
            *texture.add(TEXTURE_MIN_FILTER).cast::<u32>() as i32,
        );
        ffi::textures_set_samplingi(
            this,
            texture,
            10240i32 as u32,
            *texture.add(TEXTURE_MAG_FILTER).cast::<u32>() as i32,
        );
        ffi::textures_set_samplingi(
            this,
            texture,
            10242i32 as u32,
            *texture.add(TEXTURE_WRAP_S).cast::<u32>() as i32,
        );
        ffi::textures_set_samplingi(
            this,
            texture,
            10243i32 as u32,
            *texture.add(TEXTURE_WRAP_T).cast::<u32>() as i32,
        );
        ffi::textures_set_samplingi(this, texture, 32882i32 as u32, 33071i32);
        // (the levels it had: halving until a side reaches 0)
        let mut levels: i32 = 0i32;
        {
            let mut w: i32 = width;
            let mut h: i32 = height;
            while ((w >= 1i32) && (h >= 1i32))
                && (((mipmap_param as i32) == (MIPMAPS as i32)) || (levels == 0i32))
            {
                {
                    levels = levels.wrapping_add(1i32);
                }
                {
                    {
                        w = w.wrapping_div(2i32);
                        w
                    };
                    {
                        h = h.wrapping_div(2i32);
                        h
                    }
                };
            }
        }
        {
            resources::texture_storage2_d(
                id,
                crate::math::scalar::maximum::<i32>(1i32, levels),
                ffi::sized_format(internal_format as u32),
                width,
                height,
            );
        }
        which
    }
}

// Textures::makeCubemapTexture
pub(crate) unsafe extern "C" fn textures_make_cubemap_texture(
    output: Ptr,
    this: Ptr,
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
    mipmap_param: u32,
) -> Ptr {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let t: u32 = ffi::textures_make_cubemap_texture_internal(
            this,
            width,
            height,
            internal_format,
            format,
            mipmap_param,
        );
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        let tex_ref_storage = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let tex_ref = tex_ref_storage.create(|dst| {
            ffi::init_texture_ref_3(dst, t as i32);
        });
        ffi::textures_decrement_ref_count(this, t);
        ffi::init_texture_ref_2(output, tex_ref);
        output
    }
}

// Textures::makeTextureInternal
pub(crate) unsafe extern "C" fn textures_make_texture_internal_2(
    this: Ptr,
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
    mipmap: bool,
    data: Ptr,
) -> u32 {
    unsafe {
        let _p1658 = crate::graphics::frame_timers::zone(c"Textures::makeTextureInternal(int width, int height, GLint internal_format, GLint format, bool mipmap, void* data)");
        let which: u32 = ffi::textures_allocate_free_slot(this) as u32;
        let texture: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        ffi::texture_init(texture);
        ffi::vector_resize_5(texture.add(TEXTURE_SUB_TEXTURES), 1i32 as u64);
        *texture.add(TEXTURE_WIDTH).cast::<i32>() = width;
        *texture.add(TEXTURE_HEIGHT).cast::<i32>() = height;
        *texture.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>() = internal_format as u32;
        *texture.add(TEXTURE_FORMAT).cast::<u32>() = format as u32;
        *texture.add(TEXTURE_TEX_TARGET).cast::<u32>() = 3553i32 as u32;
        ffi::create_gl_texture_2(texture);
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967295u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1672)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != INVALID_ID\x22")
                    .newline();
            }
        }
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967294u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1673)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != UNLOADED_ID\x22")
                    .newline();
            }
        }
        let id: u32 = *texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>();
        // Level 0, or the whole chain for a mipmapped one (as the old code ended up with)
        let levels: i32 = if mipmap {
            mip_levels_2d(width, height)
        } else {
            1i32
        };
        resources::texture_storage2_d(
            id,
            levels,
            ffi::sized_format(internal_format as u32),
            width,
            height,
        );
        if ffi::is_compressed_gl_format(internal_format as u32) {
            let _p1682 = crate::graphics::frame_timers::zone(c"glCompressedTextureSubImage2D");
            let mut data_size: i32 = (width
                .wrapping_add(3i32)
                .wrapping_div(4i32)
                .wrapping_mul(height.wrapping_add(3i32).wrapping_div(4i32)))
            .wrapping_mul(16i32);
            let zeros_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let zeros = {
                let tmp_3 = std::pin::pin!(Storage::<1>::new(None));
                zeros_storage.create(|dst| {
                    ffi::init_vector_3(dst, data_size as u64, tmp_3.put(0i32 as i8));
                })
            };
            let mut temp_width: i32 = width;
            let mut temp_height: i32 = height;
            {
                let mut temp_level: i32 = 0i32;
                while temp_level < levels {
                    {
                        data_size = (temp_width
                            .wrapping_add(3i32)
                            .wrapping_div(4i32)
                            .wrapping_mul(temp_height.wrapping_add(3i32).wrapping_div(4i32)))
                        .wrapping_mul(16i32);
                        resources::compressed_texture_sub_image2_d(
                            id,
                            temp_level,
                            0i32,
                            0i32,
                            temp_width,
                            temp_height,
                            internal_format as u32,
                            data_size,
                            view::elements::<1>(zeros).get(0i32 as u64),
                        );
                        {
                            temp_width = crate::math::scalar::maximum::<i32>(
                                1i32,
                                temp_width.wrapping_div(2i32),
                            );
                        }
                        {
                            temp_height = crate::math::scalar::maximum::<i32>(
                                1i32,
                                temp_height.wrapping_div(2i32),
                            );
                        }
                    }
                    temp_level = temp_level.wrapping_add(1i32);
                }
            }
        } else {
            if data != NULL {
                resources::texture_sub_image2_d(
                    id,
                    0i32,
                    0i32,
                    0i32,
                    width,
                    height,
                    format as u32,
                    (if internal_format == 34842i32 {
                        5126i32
                    } else {
                        5121i32
                    }) as u32,
                    data,
                );
            }
        }
        if mipmap {
            *texture.add(TEXTURE_MIN_FILTER).cast::<u32>() = 9987i32 as u32;
        } else {
            *texture.add(TEXTURE_MIN_FILTER).cast::<u32>() = 9729i32 as u32;
        }
        *texture.add(TEXTURE_MAG_FILTER).cast::<u32>() = 9729i32 as u32;
        *texture.add(TEXTURE_WRAP_S).cast::<u32>() = 33071i32 as u32;
        *texture.add(TEXTURE_WRAP_T).cast::<u32>() = 33071i32 as u32;
        ffi::textures_set_samplingi(
            this,
            texture,
            10242i32 as u32,
            *texture.add(TEXTURE_WRAP_S).cast::<u32>() as i32,
        );
        ffi::textures_set_samplingi(
            this,
            texture,
            10243i32 as u32,
            *texture.add(TEXTURE_WRAP_T).cast::<u32>() as i32,
        );
        ffi::textures_set_samplingi(
            this,
            texture,
            10241i32 as u32,
            *texture.add(TEXTURE_MIN_FILTER).cast::<u32>() as i32,
        );
        ffi::textures_set_samplingi(
            this,
            texture,
            10240i32 as u32,
            *texture.add(TEXTURE_MAG_FILTER).cast::<u32>() as i32,
        );
        if ffi::graphics_config_anisotropy(ffi::graphics_instance().add(GRAPHICS_CONFIG)) != 0.0f32
        {
            ffi::textures_set_samplingf(
                this,
                texture,
                34046i32 as u32,
                ffi::graphics_config_anisotropy(ffi::graphics_instance().add(GRAPHICS_CONFIG)),
            );
        }
        if mipmap && !(ffi::is_compressed_gl_format(internal_format as u32)) {
            let _p1713 = crate::graphics::frame_timers::zone(c"glGenerateTextureMipmap");
            resources::generate_texture_mipmap(id);
        }
        which
    }
}

// Textures::make3DTextureInternal
pub(crate) unsafe extern "C" fn textures_make3_d_texture_internal(
    this: Ptr,
    dims: Ptr,
    internal_format: i32,
    format: i32,
    mipmap: bool,
    data: Ptr,
) -> u32 {
    unsafe {
        let which: u32 = ffi::textures_allocate_free_slot(this) as u32;
        let texture: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        ffi::texture_init(texture);
        *texture.add(TEXTURE_WIDTH).cast::<i32>() = *dims.cast::<i32>();
        *texture.add(TEXTURE_HEIGHT).cast::<i32>() = *dims.wrapping_add(4).cast::<i32>();
        *texture.add(TEXTURE_DEPTH).cast::<i32>() = *dims.wrapping_add(8).cast::<i32>();
        *texture.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>() = internal_format as u32;
        *texture.add(TEXTURE_FORMAT).cast::<u32>() = format as u32;
        *texture.add(TEXTURE_TEX_TARGET).cast::<u32>() = 32879i32 as u32;
        ffi::create_gl_texture_2(texture);
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967295u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1735)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != INVALID_ID\x22")
                    .newline();
            }
        }
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967294u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1736)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != UNLOADED_ID\x22")
                    .newline();
            }
        }
        let id: u32 = *texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>();
        resources::texture_storage3_d(
            id,
            if mipmap {
                mip_levels(
                    *dims.cast::<i32>(),
                    *dims.wrapping_add(4).cast::<i32>(),
                    *dims.wrapping_add(8).cast::<i32>(),
                )
            } else {
                1i32
            },
            ffi::sized_format(internal_format as u32),
            *dims.cast::<i32>(),
            *dims.wrapping_add(4).cast::<i32>(),
            *dims.wrapping_add(8).cast::<i32>(),
        );
        if data != NULL {
            resources::texture_sub_image3_d(
                id,
                0i32,
                0i32,
                0i32,
                0i32,
                *dims.cast::<i32>(),
                *dims.wrapping_add(4).cast::<i32>(),
                *dims.wrapping_add(8).cast::<i32>(),
                format as u32,
                (if internal_format == 34842i32 {
                    5126i32
                } else {
                    5121i32
                }) as u32,
                data,
            );
        }
        if mipmap {
            ffi::textures_set_samplingi(this, texture, 10241i32 as u32, 9987i32);
        } else {
            ffi::textures_set_samplingi(this, texture, 10241i32 as u32, 9729i32);
        }
        ffi::textures_set_samplingi(this, texture, 10240i32 as u32, 9729i32);
        ffi::textures_set_samplingi(this, texture, 10242i32 as u32, 33071i32);
        ffi::textures_set_samplingi(this, texture, 10243i32 as u32, 33071i32);
        ffi::textures_set_samplingi(this, texture, 32882i32 as u32, 33071i32);
        if ffi::graphics_config_anisotropy(ffi::graphics_instance().add(GRAPHICS_CONFIG)) != 0.0f32
        {
            ffi::textures_set_samplingf(
                this,
                texture,
                34046i32 as u32,
                ffi::graphics_config_anisotropy(ffi::graphics_instance().add(GRAPHICS_CONFIG)),
            );
        }
        if mipmap {
            let _p1758 = crate::graphics::frame_timers::zone(c"glGenerateTextureMipmap");
            resources::generate_texture_mipmap(id);
        }
        which
    }
}

// Textures::makeTexture
pub(crate) unsafe extern "C" fn textures_make_texture_2(
    output: Ptr,
    this: Ptr,
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
    mipmap: bool,
    data: Ptr,
) -> Ptr {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let t: u32 = ffi::textures_make_texture_internal_2(
            this,
            width,
            height,
            internal_format,
            format,
            mipmap,
            data,
        );
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        let tex_ref_storage = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let tex_ref = tex_ref_storage.create(|dst| {
            ffi::init_texture_ref_3(dst, t as i32);
        });
        ffi::textures_decrement_ref_count(this, t);
        ffi::init_texture_ref_2(output, tex_ref);
        output
    }
}

// Textures::make3DTexture
pub(crate) unsafe extern "C" fn textures_make3_d_texture(
    output: Ptr,
    this: Ptr,
    width: i32,
    height: i32,
    depth: i32,
    internal_format: i32,
    format: i32,
    mipmap: bool,
    data: Ptr,
) -> Ptr {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let dims_storage = std::pin::pin!(Storage::<12>::new(None));
        let dims = dims_storage.create(|dst| {
            {
                zero_bytes(dst, 12);
                *dst.add(0).cast::<i32>() = width;
                *dst.add(4).cast::<i32>() = height;
                *dst.add(8).cast::<i32>() = depth;
            };
        });
        let t: u32 = ffi::textures_make3_d_texture_internal(
            this,
            dims,
            internal_format,
            format,
            mipmap,
            data,
        );
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        let tex_ref_storage = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let tex_ref = tex_ref_storage.create(|dst| {
            ffi::init_texture_ref_3(dst, t as i32);
        });
        ffi::textures_decrement_ref_count(this, t);
        ffi::init_texture_ref_2(output, tex_ref);
        output
    }
}

// Textures::makeTextureColorInternal
pub(crate) unsafe extern "C" fn textures_make_texture_color_internal(
    this: Ptr,
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
    mipmap: bool,
) -> u32 {
    unsafe {
        let which: u32 = ffi::textures_allocate_free_slot(this) as u32;
        let texture: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        ffi::texture_init(texture);
        *texture.add(TEXTURE_WIDTH).cast::<i32>() = width;
        *texture.add(TEXTURE_HEIGHT).cast::<i32>() = height;
        *texture.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>() = internal_format as u32;
        *texture.add(TEXTURE_FORMAT).cast::<u32>() = format as u32;
        *texture.add(TEXTURE_NO_MIPMAP).cast::<bool>() = !mipmap;
        *texture.add(TEXTURE_TEX_TARGET).cast::<u32>() = 3553i32 as u32;
        let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let data = data_storage.create(|dst| {
            ffi::init_vector_4(dst, width.wrapping_mul(height).wrapping_mul(4i32) as u64);
        });
        let red_byte: u8 = (red * 255_f32) as u8;
        let green_byte: u8 = (green * 255_f32) as u8;
        let blue_byte: u8 = (blue * 255_f32) as u8;
        let alpha_byte: u8 = (alpha * 255_f32) as u8;
        let mut index: i32 = 0i32;
        {
            let mut j: i32 = 0i32;
            while j < width {
                {
                    {
                        let mut i: i32 = 0i32;
                        while i < height {
                            {
                                index = (i.wrapping_add(j.wrapping_mul(height))).wrapping_mul(4i32);
                                *(view::elements::<1>(data).get(index.wrapping_add(0i32) as u64))
                                    .cast::<u8>() = red_byte;
                                *(view::elements::<1>(data).get(index.wrapping_add(1i32) as u64))
                                    .cast::<u8>() = green_byte;
                                *(view::elements::<1>(data).get(index.wrapping_add(2i32) as u64))
                                    .cast::<u8>() = blue_byte;
                                *(view::elements::<1>(data).get(index.wrapping_add(3i32) as u64))
                                    .cast::<u8>() = alpha_byte;
                            }
                            i = i.wrapping_add(1i32);
                        }
                    }
                }
                j = j.wrapping_add(1i32);
            }
        }
        ffi::create_gl_texture_2(texture);
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967295u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1817)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != INVALID_ID\x22")
                    .newline();
            }
        }
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967294u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 1818)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != UNLOADED_ID\x22")
                    .newline();
            }
        }
        let id: u32 = *texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>();
        resources::texture_storage2_d(
            id,
            if mipmap {
                mip_levels_2d(width, height)
            } else {
                1i32
            },
            ffi::sized_format(internal_format as u32),
            width,
            height,
        );
        resources::texture_sub_image2_d(
            id,
            0i32,
            0i32,
            0i32,
            width,
            height,
            format as u32,
            5121i32 as u32,
            view::elements::<1>(data).get(0i32 as u64),
        );
        if mipmap {
            ffi::textures_set_samplingi(this, texture, 10241i32 as u32, 9987i32);
        } else {
            ffi::textures_set_samplingi(this, texture, 10241i32 as u32, 9729i32);
        }
        ffi::textures_set_samplingi(this, texture, 10240i32 as u32, 9729i32);
        ffi::textures_set_samplingi(this, texture, 10242i32 as u32, 33071i32);
        ffi::textures_set_samplingi(this, texture, 10243i32 as u32, 33071i32);
        if mipmap {
            resources::generate_texture_mipmap(id);
        }
        which
    }
}

// Textures::makeTextureColor
pub(crate) unsafe extern "C" fn textures_make_texture_color(
    output: Ptr,
    this: Ptr,
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
    mipmap: bool,
) -> Ptr {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let t: u32 = ffi::textures_make_texture_color_internal(
            this,
            width,
            height,
            internal_format,
            format,
            red,
            green,
            blue,
            alpha,
            mipmap,
        );
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        let tex_ref_storage = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let tex_ref = tex_ref_storage.create(|dst| {
            ffi::init_texture_ref_3(dst, t as i32);
        });
        ffi::textures_decrement_ref_count(this, t);
        ffi::init_texture_ref_2(output, tex_ref);
        output
    }
}

// Textures::makeArrayTextureInternal
pub(crate) unsafe extern "C" fn textures_make_array_texture_internal(
    this: Ptr,
    num_slices: u32,
    flags: u8,
) -> u32 {
    unsafe {
        let which: u32 = ffi::textures_allocate_free_slot(this) as u32;
        let texture: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        ffi::texture_init(texture);
        *texture.add(TEXTURE_NUM_SLICES).cast::<u32>() = 0i32 as u32;
        ffi::vector_reserve(texture.add(TEXTURE_SUB_TEXTURES), num_slices as u64);
        *texture.add(TEXTURE_USE_SRGB).cast::<bool>() = ((flags as i32) & (PX_SRGB as i32)) != 0i32;
        *texture.add(TEXTURE_NO_MIPMAP).cast::<bool>() =
            ((flags as i32) & (PX_NOMIPMAP as i32)) != 0i32;
        *texture.add(TEXTURE_NO_REDUCE).cast::<bool>() =
            ((flags as i32) & (PX_NOREDUCE as i32)) != 0i32;
        *texture.add(TEXTURE_NO_LIVE_UPDATE).cast::<bool>() =
            ((flags as i32) & (PX_NOLIVEUPDATE as i32)) != 0i32;
        *texture.add(TEXTURE_WRAP_S).cast::<u32>() = *this.add(TEXTURES_M_WRAP_S).cast::<u32>();
        *texture.add(TEXTURE_WRAP_T).cast::<u32>() = *this.add(TEXTURES_M_WRAP_T).cast::<u32>();
        *texture.add(TEXTURE_MIN_FILTER).cast::<u32>() =
            *this.add(TEXTURES_MIN_FILTER).cast::<u32>();
        *texture.add(TEXTURE_MAG_FILTER).cast::<u32>() =
            *this.add(TEXTURES_MAG_FILTER).cast::<u32>();
        *texture.add(TEXTURE_TEX_TARGET).cast::<u32>() = 35866i32 as u32;
        which
    }
}

// Textures::makeFlatCubemapArrayTextureInternal
pub(crate) unsafe extern "C" fn textures_make_flat_cubemap_array_texture_internal(
    this: Ptr,
    num_slices: i32,
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
    flags: u8,
) -> u32 {
    unsafe {
        let which: u32 = ffi::textures_allocate_free_slot(this) as u32;
        let texture: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        ffi::texture_init(texture);
        *texture.add(TEXTURE_NUM_SLICES).cast::<u32>() = num_slices as u32;
        *texture.add(TEXTURE_WIDTH).cast::<i32>() = width.wrapping_mul(6i32);
        *texture.add(TEXTURE_HEIGHT).cast::<i32>() = height;
        *texture.add(TEXTURE_TEX_TARGET).cast::<u32>() = 35866i32 as u32;
        *texture.add(TEXTURE_FORMAT).cast::<u32>() = format as u32;
        *texture.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>() = internal_format as u32;
        *texture.add(TEXTURE_USE_SRGB).cast::<bool>() = ((flags as i32) & (PX_SRGB as i32)) != 0i32;
        *texture.add(TEXTURE_NO_MIPMAP).cast::<bool>() =
            ((flags as i32) & (PX_NOMIPMAP as i32)) != 0i32;
        *texture.add(TEXTURE_NO_REDUCE).cast::<bool>() =
            ((flags as i32) & (PX_NOREDUCE as i32)) != 0i32;
        ffi::create_gl_texture_2(texture);
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967295u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 2023)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != INVALID_ID\x22")
                    .newline();
            }
        }
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967294u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 2024)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != UNLOADED_ID\x22")
                    .newline();
            }
        }
        let id: u32 = *texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>();
        *texture.add(TEXTURE_WRAP_S).cast::<u32>() = *this.add(TEXTURES_M_WRAP_S).cast::<u32>();
        *texture.add(TEXTURE_WRAP_T).cast::<u32>() = *this.add(TEXTURES_M_WRAP_T).cast::<u32>();
        *texture.add(TEXTURE_MIN_FILTER).cast::<u32>() =
            *this.add(TEXTURES_MIN_FILTER).cast::<u32>();
        *texture.add(TEXTURE_MAG_FILTER).cast::<u32>() =
            *this.add(TEXTURES_MAG_FILTER).cast::<u32>();
        ffi::textures_set_samplingi(
            this,
            texture,
            10241i32 as u32,
            *texture.add(TEXTURE_MIN_FILTER).cast::<u32>() as i32,
        );
        ffi::textures_set_samplingi(
            this,
            texture,
            10240i32 as u32,
            *texture.add(TEXTURE_MAG_FILTER).cast::<u32>() as i32,
        );
        ffi::textures_set_samplingi(
            this,
            texture,
            10242i32 as u32,
            *texture.add(TEXTURE_WRAP_S).cast::<u32>() as i32,
        );
        ffi::textures_set_samplingi(
            this,
            texture,
            10243i32 as u32,
            *texture.add(TEXTURE_WRAP_T).cast::<u32>() as i32,
        );
        let pixels_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let pixels = {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            pixels_storage.create(|dst| {
                ffi::init_vector_6(
                    dst,
                    width
                        .wrapping_mul(height)
                        .wrapping_mul(num_slices)
                        .wrapping_mul(6i32)
                        .wrapping_mul(4i32) as u64,
                    tmp_3.put(0.0f32),
                );
            })
        };
        resources::texture_storage3_d(
            id,
            mip_levels_2d(width.wrapping_mul(6i32), height),
            ffi::sized_format(internal_format as u32),
            width.wrapping_mul(6i32),
            height,
            num_slices,
        );
        resources::texture_sub_image3_d(
            id,
            0i32,
            0i32,
            0i32,
            0i32,
            width.wrapping_mul(6i32),
            height,
            num_slices,
            format as u32,
            5126i32 as u32,
            view::elements::<4>(pixels).get(0i32 as u64),
        );
        resources::generate_texture_mipmap(id);
        which
    }
}

// Textures::getDetailColorArray
pub(crate) unsafe extern "C" fn textures_get_detail_color_array(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        if !(ffi::texture_ref_valid(this.add(TEXTURES_DETAIL_COLOR_TEXTURE_REF))) {
            ffi::textures_set_wrap(this, 10497i32 as u32, 10497i32 as u32);
            let t: u32 =
                ffi::textures_make_array_texture_internal(this, 0i32 as u32, PX_SRGB as u8);
            ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(TEXTURES_DETAIL_COLOR_TEXTURE_REF),
                    tmp.create(|dst| {
                        ffi::init_texture_ref_3(dst, t as i32);
                    }),
                );
            }
            ffi::textures_decrement_ref_count(this, t);
            ffi::textures_set_texture_name(
                this,
                this.add(TEXTURES_DETAIL_COLOR_TEXTURE_REF),
                c_text(c"Detail Texture Array - Color"),
            );
        } else {
            ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        }
        ffi::init_texture_ref_2(output, this.add(TEXTURES_DETAIL_COLOR_TEXTURE_REF));
        output
    }
}

// Textures::getDetailNormalArray
pub(crate) unsafe extern "C" fn textures_get_detail_normal_array(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        if !(ffi::texture_ref_valid(this.add(TEXTURES_DETAIL_NORMAL_TEXTURE_REF))) {
            ffi::textures_set_wrap(this, 10497i32 as u32, 10497i32 as u32);
            let t: u32 = ffi::textures_make_array_texture_internal(this, 0i32 as u32, 0i32 as u8);
            ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(TEXTURES_DETAIL_NORMAL_TEXTURE_REF),
                    tmp.create(|dst| {
                        ffi::init_texture_ref_3(dst, t as i32);
                    }),
                );
            }
            ffi::textures_decrement_ref_count(this, t);
            ffi::textures_set_texture_name(
                this,
                this.add(TEXTURES_DETAIL_NORMAL_TEXTURE_REF),
                c_text(c"Detail Texture Array - Normals"),
            );
        } else {
            ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        }
        ffi::init_texture_ref_2(output, this.add(TEXTURES_DETAIL_NORMAL_TEXTURE_REF));
        output
    }
}

// Textures::makeArrayTexture
pub(crate) unsafe extern "C" fn textures_make_array_texture(
    output: Ptr,
    this: Ptr,
    num_slices: u32,
    flags: u8,
) -> Ptr {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let t: u32 = ffi::textures_make_array_texture_internal(this, num_slices, flags);
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        let tex_ref_storage = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let tex_ref = tex_ref_storage.create(|dst| {
            ffi::init_texture_ref_3(dst, t as i32);
        });
        ffi::textures_decrement_ref_count(this, t);
        ffi::init_texture_ref_2(output, tex_ref);
        output
    }
}

// Textures::makeFlatCubemapArrayTexture
pub(crate) unsafe extern "C" fn textures_make_flat_cubemap_array_texture(
    output: Ptr,
    this: Ptr,
    num_slices: i32,
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
    flags: u8,
) -> Ptr {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let t: u32 = ffi::textures_make_flat_cubemap_array_texture_internal(
            this,
            num_slices,
            width,
            height,
            internal_format,
            format,
            flags,
        );
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        let tex_ref_storage = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let tex_ref = tex_ref_storage.create(|dst| {
            ffi::init_texture_ref_3(dst, t as i32);
        });
        ffi::textures_decrement_ref_count(this, t);
        ffi::init_texture_ref_2(output, tex_ref);
        output
    }
}

// IsCompressedFile
pub(crate) unsafe extern "C" fn is_compressed_file(path: Ptr) -> bool {
    unsafe { crate::images::raster::filename(path) }
        .extension()
        .is_some_and(|e| {
            ["dds", "ddz", "crn"]
                .iter()
                .any(|x| e.eq_ignore_ascii_case(x))
        })
}

// Textures::loadTexture
pub(crate) unsafe extern "C" fn textures_load_texture(
    this: Ptr,
    rel_path: Ptr,
    which: u32,
    flags: u8,
) -> i32 {
    unsafe {
        static mut k_buf_size: i32 = 256i32;
        let buf_storage = std::pin::pin!(Storage::<256>::new(None));
        let buf = buf_storage.zeroed();
        ffi::format_string_5(
            buf,
            k_buf_size,
            c_text(c"loadTexture: %s"),
            view::characters(rel_path).first,
        );
        let _p2118 = crate::graphics::frame_timers::label_zone(buf);
        let no_mipmap: bool = ((flags as i32) & (PX_NOMIPMAP as i32)) != 0i32;
        let use_srgb: bool = ((flags as i32) & (PX_SRGB as i32)) != 0i32;
        let no_live_update: bool = ((flags as i32) & (PX_NOLIVEUPDATE as i32)) != 0i32;
        let no_reduce: bool = ((flags as i32) & (PX_NOREDUCE as i32)) != 0i32;
        let mut no_convert: bool = ((flags as i32) & (PX_NOCONVERT as i32)) != 0i32;
        if {
            (crate::internal::config::lookup::boolean("no_texture_convert") as i32) == (true as i32)
        } {
            no_convert = true;
        }
        // Get absolute path to texture (or compressed equivalent)
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        let mut res_source: u32 = 0u32;
        let modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let modsource = modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        let err: i32 = ffi::find_image_path_2(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            ((((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_WRITE_DIR as i32))
                | (K_ABS_PATH as i32))
                | (K_MOD_WRITE_DIRS as i32),
            true,
            (&raw mut res_source).cast::<u8>(),
            true,
            true,
            modsource,
        );
        if err == 1i32.wrapping_neg() {
            return 2i32;
        }
        // Check if dds file
        let dds_suffix: bool = ffi::is_compressed_file(abs_path);
        if ((!dds_suffix && !no_convert) && (err == 0i32))
            && ((res_source as i32) != (K_ABS_PATH as i32))
        {
            let dst_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let dst_path = {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                dst_path_storage.create(|dst| {
                    ffi::assemble_path(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::get_write_path(dst, modsource);
                        }),
                        tmp_4.create(|dst| {
                            ffi::sanitize_path(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        rel_path,
                                        this.add(TEXTURES_CONVERT_FILE_TYPE),
                                    );
                                }),
                            );
                        }),
                    );
                })
            };
            // The auxiliary texture worker uses POSIX pipes. The shipped
            // pool has zero workers and uses this in-process path as well.
            #[cfg(windows)]
            let in_process = true;
            #[cfg(unix)]
            let in_process =
                ffi::process_pool_num_processes(*this.add(TEXTURES_PROCESS_POOL).cast::<Ptr>())
                    == 0;
            #[cfg(unix)]
            if !in_process {
                let oss_storage =
                    std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
                let oss = oss_storage.create(|dst| {
                    ffi::init_basic_ostringstream(dst);
                });
                let src_complete_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let src_complete = src_complete_storage.create(|dst| {
                    ffi::init_basic_string(dst, abs_path);
                });
                ffi::get_complete_path(src_complete);
                let dst_complete_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let dst_complete = dst_complete_storage.create(|dst| {
                    ffi::init_basic_string_2(dst, dst_path);
                });
                ffi::get_complete_path(dst_complete);
                let tmp_complete_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_complete = {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    tmp_complete_storage.create(|dst| {
                        ffi::get_temp_dds_path(
                            dst,
                            tmp_5.create(|dst| {
                                ffi::init_basic_string_2(dst, dst_path);
                            }),
                            true,
                            *ffi::global_conversion_num().cast::<i32>(),
                        );
                    })
                };
                ffi::get_complete_path(tmp_complete);
                ffi::std_append(
                    ffi::std_append_2(
                        ffi::std_append(
                            ffi::std_append_2(
                                ffi::std_append(
                                    ffi::std_append_2(
                                        ffi::std_append(oss, c_text(c"ConvertTexture \x22")),
                                        src_complete,
                                    ),
                                    c_text(c"\x22 \x22"),
                                ),
                                dst_complete,
                            ),
                            c_text(c"\x22 \x22"),
                        ),
                        tmp_complete,
                    ),
                    c_text(c"\x22"),
                );
                {
                    let place = ffi::global_conversion_num();
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                };
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::process_pool_schedule(
                        *this.add(TEXTURES_PROCESS_POOL).cast::<Ptr>(),
                        tmp_6.create(|dst| {
                            ffi::basic_ostringstream_str(dst, oss);
                        }),
                    );
                }
            }
            if in_process {
                {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::convert_image(
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, abs_path);
                        }),
                        tmp_8.create(|dst| {
                            ffi::init_basic_string_2(dst, dst_path);
                        }),
                        tmp_10.create(|dst| {
                            ffi::get_temp_dds_path(
                                dst,
                                tmp_9.create(|dst| {
                                    ffi::init_basic_string_2(dst, dst_path);
                                }),
                                true,
                                *ffi::global_conversion_num().cast::<i32>(),
                            );
                        }),
                        FAST,
                    );
                }
            }
            ffi::strncpy(
                abs_path,
                view::characters(dst_path).first,
                2048i32.wrapping_sub(1i32) as u64,
            );
        }
        if (which as u64) >= view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() {
            ffi::vector_resize_3(
                this.add(TEXTURES_TEXTURES),
                which.wrapping_add(1i32 as u32) as u64,
            );
        }
        let tex: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        ffi::texture_init(tex);
        *tex.add(TEXTURE_FLAGS).cast::<u8>() = flags;
        ffi::vector_resize_5(tex.add(TEXTURE_SUB_TEXTURES), 1i32 as u64);
        ffi::basic_string_assign_3(
            (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                .add(SUB_TEXTURE_TEXTURE_NAME),
            rel_path,
        );
        ffi::basic_string_assign(
            (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                .add(SUB_TEXTURE_LOAD_NAME),
            abs_path,
        );
        ffi::mod_id_assign(
            (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                .add(SUB_TEXTURE_MODSOURCE),
            modsource,
        );
        *tex.add(TEXTURE_NO_MIPMAP).cast::<bool>() = no_mipmap;
        *tex.add(TEXTURE_NO_REDUCE).cast::<bool>() = no_reduce;
        *tex.add(TEXTURE_NO_LIVE_UPDATE).cast::<bool>() = no_live_update;
        *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
            .add(SUB_TEXTURE_ORIG_MODIFIED))
        .cast::<i64>() = ffi::get_date_modified_int64(abs_path);
        *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
            .add(SUB_TEXTURE_TEXTURE_DATA))
        .cast::<Ptr>() = ffi::new_texture_data();
        // Try loading as .crn
        if dds_suffix {
            let crn_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let crn_path = crn_path_storage.create(|dst| {
                ffi::init_basic_string(dst, abs_path);
            });
            let crnlength: u32 = view::characters(crn_path).len() as u32;
            *(view::characters(crn_path).get(crnlength.wrapping_sub(3i32 as u32) as u64))
                .cast::<i8>() = 99i8;
            *(view::characters(crn_path).get(crnlength.wrapping_sub(2i32 as u32) as u64))
                .cast::<i8>() = 114i8;
            *(view::characters(crn_path).get(crnlength.wrapping_sub(1i32 as u32) as u64))
                .cast::<i8>() = 110i8;
            if ffi::file_exists(
                view::characters(crn_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            ) {
                let _p2190 = crate::graphics::frame_timers::zone(c"Loading crunch texture");
                if !(ffi::texture_data_load(
                    *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                        .add(SUB_TEXTURE_TEXTURE_DATA))
                    .cast::<Ptr>(),
                    view::characters(crn_path).first,
                )) {
                    return 2i32;
                }
            } else {
                let _p2196 = crate::graphics::frame_timers::zone(c"Loading dds texture");
                if !(ffi::texture_data_load(
                    *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                        .add(SUB_TEXTURE_TEXTURE_DATA))
                    .cast::<Ptr>(),
                    abs_path,
                )) {
                    return 2i32;
                }
                {
                    let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::textures_convert_to_dxt5_if_needed(
                        this,
                        view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64),
                        (tmp_11.create(|dst| {
                            copy_bytes(modsource, dst, 4);
                        }))
                        .cast::<i32>()
                        .read_unaligned(),
                    );
                }
            }
        } else {
            let _p2205 = crate::graphics::frame_timers::zone(c"Loading uncompressed texture data");
            ffi::texture_data_load(
                *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                    .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>(),
                abs_path,
            );
        }
        *tex.add(TEXTURE_WIDTH).cast::<i32>() = ffi::texture_data_get_width(
            *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                .add(SUB_TEXTURE_TEXTURE_DATA))
            .cast::<Ptr>(),
        ) as i32;
        *tex.add(TEXTURE_HEIGHT).cast::<i32>() = ffi::texture_data_get_height(
            *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                .add(SUB_TEXTURE_TEXTURE_DATA))
            .cast::<Ptr>(),
        ) as i32;
        if !(*tex.add(TEXTURE_NO_REDUCE).cast::<bool>()) {}
        // Check if width and height are powers of two
        let pot: bool = ffi::is_pow2(*tex.add(TEXTURE_WIDTH).cast::<i32>())
            && ffi::is_pow2(*tex.add(TEXTURE_HEIGHT).cast::<i32>());
        if !pot
            && !(*tex.add(TEXTURE_NO_REDUCE).cast::<bool>()
                && *tex.add(TEXTURE_NO_MIPMAP).cast::<bool>())
        {
            let oss_2_storage =
                std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
            let oss_2 = oss_2_storage.create(|dst| {
                ffi::init_basic_ostringstream(dst);
            });
            ffi::std_append(
                ffi::basic_ostream_append(
                    ffi::std_append(
                        ffi::basic_ostream_append(
                            ffi::std_append(
                                ffi::std_append_2(
                                    ffi::std_append(oss_2, c_text(c"Dimensions of ")),
                                    rel_path,
                                ),
                                c_text(c" are "),
                            ),
                            *tex.add(TEXTURE_WIDTH).cast::<i32>(),
                        ),
                        c_text(c" x "),
                    ),
                    *tex.add(TEXTURE_HEIGHT).cast::<i32>(),
                ),
                c_text(c", should be powers of two."),
            );
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::display_error(
                    c_text(c"Warning"),
                    view::characters(tmp_12.create(|dst| {
                        ffi::basic_ostringstream_str(dst, oss_2);
                    }))
                    .first,
                );
            }
        }
        *tex.add(TEXTURE_WRAP_S).cast::<u32>() = *this.add(TEXTURES_M_WRAP_S).cast::<u32>();
        *tex.add(TEXTURE_WRAP_T).cast::<u32>() = *this.add(TEXTURES_M_WRAP_T).cast::<u32>();
        *tex.add(TEXTURE_MIN_FILTER).cast::<u32>() = *this.add(TEXTURES_MIN_FILTER).cast::<u32>();
        *tex.add(TEXTURE_MAG_FILTER).cast::<u32>() = *this.add(TEXTURES_MAG_FILTER).cast::<u32>();
        *tex.add(TEXTURE_USE_SRGB).cast::<bool>() = use_srgb;
        0i32
    }
}

// Textures::loadArraySlice
pub(crate) unsafe extern "C" fn textures_load_array_slice(
    this: Ptr,
    texref: Ptr,
    slice: u32,
    rel_path: Ptr,
) {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        if !ffi::texture_ref_valid(texref) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 2241)
                    .bytes(b"Failed assert \x22texref.valid()\x22")
                    .newline();
            }
        }
        let tex: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*texref.add(TEXTURE_REF_ID).cast::<i32>() as u64);
        if *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967294u32 {
            *tex.add(TEXTURE_WIDTH).cast::<i32>() = 0i32;
            *tex.add(TEXTURE_HEIGHT).cast::<i32>() = 0i32;
            {
                crate::logging::Line::new(INFO, b"__", b"textures.cpp", 2249)
                    .bytes(b"Deferring delete of texture ")
                    .number((tex.add(TEXTURE_GL_TEXTURE_ID)).cast::<u32>().read())
                    .newline();
            }
            ffi::list_push_back(
                this.add(TEXTURES_DEFERRED_DELETE_TEXTURES),
                tex.add(TEXTURE_GL_TEXTURE_ID),
            );
            *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() = 4294967294u32;
        }
        if !(!(*tex.add(TEXTURE_CUBE_MAP).cast::<bool>())) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 2255)
                    .bytes(b"Failed assert \x22!tex.cube_map\x22")
                    .newline();
            }
        }
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        let modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let modsource = modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        let err: i32 = ffi::find_image_path_2(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            (((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_WRITE_DIR as i32))
                | (K_MOD_WRITE_DIRS as i32),
            true,
            NULL,
            true,
            true,
            modsource,
        );
        if err == 1i32.wrapping_neg() {
            ffi::fatal_error_2(
                c_text(c"Error"),
                c_text(c"Could not find texture: %s"),
                view::characters(rel_path).first,
            );
        }
        let mut dds_suffix: bool = ffi::is_compressed_file(abs_path);
        let dst_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let dst_path = dst_path_storage.create(|dst| {
            ffi::init_basic_string(dst, abs_path);
        });
        if !dds_suffix && (err == 0i32) {
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    dst_path,
                    tmp_7.create(|dst| {
                        ffi::assemble_path(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::get_write_path(dst, modsource);
                            }),
                            tmp_6.create(|dst| {
                                ffi::sanitize_path(
                                    dst,
                                    tmp_5.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            rel_path,
                                            this.add(TEXTURES_CONVERT_FILE_TYPE),
                                        );
                                    }),
                                );
                            }),
                        );
                    }),
                );
            }
            // The auxiliary texture worker uses POSIX pipes. The shipped
            // pool has zero workers and uses this in-process path as well.
            #[cfg(windows)]
            let in_process = true;
            #[cfg(unix)]
            let in_process =
                ffi::process_pool_num_processes(*this.add(TEXTURES_PROCESS_POOL).cast::<Ptr>())
                    == 0;
            #[cfg(unix)]
            if !in_process {
                let oss_storage =
                    std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
                let oss = oss_storage.create(|dst| {
                    ffi::init_basic_ostringstream(dst);
                });
                let src_complete_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let src_complete = src_complete_storage.create(|dst| {
                    ffi::init_basic_string(dst, abs_path);
                });
                ffi::get_complete_path(src_complete);
                let dst_complete_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let dst_complete = dst_complete_storage.create(|dst| {
                    ffi::init_basic_string_2(dst, dst_path);
                });
                ffi::get_complete_path(dst_complete);
                let tmp_complete_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_complete = {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    tmp_complete_storage.create(|dst| {
                        ffi::get_temp_dds_path(
                            dst,
                            tmp_8.create(|dst| {
                                ffi::init_basic_string_2(dst, dst_path);
                            }),
                            true,
                            *ffi::global_conversion_num().cast::<i32>(),
                        );
                    })
                };
                ffi::get_complete_path(tmp_complete);
                ffi::std_append(
                    ffi::std_append_2(
                        ffi::std_append(
                            ffi::std_append_2(
                                ffi::std_append(
                                    ffi::std_append_2(
                                        ffi::std_append(oss, c_text(c"ConvertTexture \x22")),
                                        src_complete,
                                    ),
                                    c_text(c"\x22 \x22"),
                                ),
                                dst_complete,
                            ),
                            c_text(c"\x22 \x22"),
                        ),
                        tmp_complete,
                    ),
                    c_text(c"\x22"),
                );
                {
                    let place = ffi::global_conversion_num();
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                };
                {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::process_pool_schedule(
                        *this.add(TEXTURES_PROCESS_POOL).cast::<Ptr>(),
                        tmp_9.create(|dst| {
                            ffi::basic_ostringstream_str(dst, oss);
                        }),
                    );
                }
            }
            if in_process {
                {
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::convert_image(
                        tmp_10.create(|dst| {
                            ffi::init_basic_string(dst, abs_path);
                        }),
                        tmp_11.create(|dst| {
                            ffi::init_basic_string_2(dst, dst_path);
                        }),
                        tmp_13.create(|dst| {
                            ffi::get_temp_dds_path(
                                dst,
                                tmp_12.create(|dst| {
                                    ffi::init_basic_string_2(dst, dst_path);
                                }),
                                true,
                                *ffi::global_conversion_num().cast::<i32>(),
                            );
                        }),
                        FAST,
                    );
                }
                dds_suffix = true;
            }
            ffi::strncpy(
                abs_path,
                view::characters(dst_path).first,
                2048i32.wrapping_sub(1i32) as u64,
            );
        }
        if slice >= *tex.add(TEXTURE_NUM_SLICES).cast::<u32>() {
            {
                let place = tex.add(TEXTURE_NUM_SLICES);
                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
            };
            ffi::vector_resize_5(
                tex.add(TEXTURE_SUB_TEXTURES),
                *tex.add(TEXTURE_NUM_SLICES).cast::<u32>() as u64,
            );
            if !(slice < *tex.add(TEXTURE_NUM_SLICES).cast::<u32>()) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 2291)
                        .bytes(b"Failed assert \x22slice < tex.num_slices\x22")
                        .newline();
                }
            }
        }
        ffi::basic_string_assign_3(
            (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(slice as u64))
                .add(SUB_TEXTURE_TEXTURE_NAME),
            rel_path,
        );
        ffi::basic_string_assign(
            (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(slice as u64))
                .add(SUB_TEXTURE_LOAD_NAME),
            abs_path,
        );
        ffi::mod_id_assign(
            (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(slice as u64))
                .add(SUB_TEXTURE_MODSOURCE),
            modsource,
        );
        *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(slice as u64))
            .add(SUB_TEXTURE_ORIG_MODIFIED))
        .cast::<i64>() = ffi::get_date_modified_int64(abs_path);
        let k_print_all_slice_loads: bool = false;
        *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(slice as u64))
            .add(SUB_TEXTURE_TEXTURE_DATA))
        .cast::<Ptr>() = ffi::new_texture_data();
        // Try loading as .crn
        if dds_suffix {
            let crn_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let crn_path = crn_path_storage.create(|dst| {
                ffi::init_basic_string_2(dst, dst_path);
            });
            let crnlength: u32 = view::characters(crn_path).len() as u32;
            *(view::characters(crn_path).get(crnlength.wrapping_sub(3i32 as u32) as u64))
                .cast::<i8>() = 99i8;
            *(view::characters(crn_path).get(crnlength.wrapping_sub(2i32 as u32) as u64))
                .cast::<i8>() = 114i8;
            *(view::characters(crn_path).get(crnlength.wrapping_sub(1i32 as u32) as u64))
                .cast::<i8>() = 110i8;
            if ffi::file_exists(
                view::characters(crn_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            ) {
                if !(ffi::texture_data_load(
                    *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(slice as u64))
                        .add(SUB_TEXTURE_TEXTURE_DATA))
                    .cast::<Ptr>(),
                    view::characters(crn_path).first,
                )) {
                    ffi::fatal_error_2(
                        c_text(c"Error"),
                        c_text(c"Failed to load texture: %s"),
                        view::characters(crn_path).first,
                    );
                }
            } else {
                if !(ffi::texture_data_load(
                    *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(slice as u64))
                        .add(SUB_TEXTURE_TEXTURE_DATA))
                    .cast::<Ptr>(),
                    view::characters(dst_path).first,
                )) {
                    ffi::fatal_error_2(
                        c_text(c"Error"),
                        c_text(c"Failed to load texture: %s"),
                        view::characters(dst_path).first,
                    );
                }
                {
                    let tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::textures_convert_to_dxt5_if_needed(
                        this,
                        view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(slice as u64),
                        (tmp_15.create(|dst| {
                            copy_bytes(modsource, dst, 4);
                        }))
                        .cast::<i32>()
                        .read_unaligned(),
                    );
                }
            }
        } else {
            ffi::texture_data_load(
                *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(slice as u64))
                    .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>(),
                abs_path,
            );
        }
        // TODO: generate mipmaps?
        if k_print_all_slice_loads {
            {
                crate::logging::Line::new(INFO, b"__", b"textures.cpp", 2326)
                    .bytes(b"Loading texture array slice ")
                    .number((slice) as u32)
                    .bytes(b" from ")
                    .c_string(abs_path)
                    .bytes(b" size ")
                    .number(
                        (ffi::texture_data_get_width(
                            *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                .get(slice as u64))
                            .add(SUB_TEXTURE_TEXTURE_DATA))
                            .cast::<Ptr>(),
                        )) as u32,
                    )
                    .bytes(b"x")
                    .number(
                        (ffi::texture_data_get_height(
                            *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                .get(slice as u64))
                            .add(SUB_TEXTURE_TEXTURE_DATA))
                            .cast::<Ptr>(),
                        )) as u32,
                    )
                    .newline();
            }
        }
        // first slice we load determines if we're compressed
        if *tex.add(TEXTURE_NUM_SLICES).cast::<u32>() == (1i32 as u32) {
            if !(*tex.add(TEXTURE_WIDTH).cast::<i32>() == 0i32) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 2334)
                        .bytes(b"Failed assert \x22tex.width == 0\x22")
                        .newline();
                }
            }
            if !(*tex.add(TEXTURE_HEIGHT).cast::<i32>() == 0i32) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 2335)
                        .bytes(b"Failed assert \x22tex.height == 0\x22")
                        .newline();
                }
            }
            let width: i32 = ffi::texture_data_get_width(
                *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(slice as u64))
                    .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>(),
            ) as i32;
            let height: i32 = ffi::texture_data_get_height(
                *((view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(slice as u64))
                    .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>(),
            ) as i32;
            // Check if width and height are powers of two
            let pot: bool = ffi::is_pow2(width) && ffi::is_pow2(height);
            if !pot
                && !(*tex.add(TEXTURE_NO_REDUCE).cast::<bool>()
                    && *tex.add(TEXTURE_NO_MIPMAP).cast::<bool>())
            {
                let oss_2_storage =
                    std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
                let oss_2 = oss_2_storage.create(|dst| {
                    ffi::init_basic_ostringstream(dst);
                });
                ffi::std_append(
                    ffi::basic_ostream_append(
                        ffi::std_append(
                            ffi::basic_ostream_append(
                                ffi::std_append(
                                    ffi::std_append_2(
                                        ffi::std_append(oss_2, c_text(c"Dimensions of ")),
                                        rel_path,
                                    ),
                                    c_text(c" are "),
                                ),
                                width,
                            ),
                            c_text(c" x "),
                        ),
                        height,
                    ),
                    c_text(c", should be powers of two."),
                );
                {
                    let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::display_error(
                        c_text(c"Error"),
                        view::characters(tmp_21.create(|dst| {
                            ffi::basic_ostringstream_str(dst, oss_2);
                        }))
                        .first,
                    );
                }
            }
        }
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

// Textures::loadArraySlice
pub(crate) unsafe extern "C" fn textures_load_array_slice_2(
    this: Ptr,
    texref: Ptr,
    rel_path: Ptr,
) -> u32 {
    unsafe {
        let mut slice: u32 = 0u32;
        {
            ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
            if !ffi::texture_ref_valid(texref) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 2360)
                        .bytes(b"Failed assert \x22texref.valid()\x22")
                        .newline();
                }
            }
            let tex: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*texref.add(TEXTURE_REF_ID).cast::<i32>() as u64);
            // check if it's already loaded
            let first_slice: bool = view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).is_empty();
            // tex.compressed is only valid if we already have loaded something
            // and if we're loading the first slice we can't reuse anything anyway
            if !first_slice {
                {
                    slice = 0i32 as u32;
                    'cycle_1: while (slice as u64)
                        < view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).len()
                    {
                        {
                            if ffi::std_equal_2(
                                rel_path,
                                (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                    .get(slice as u64))
                                .add(SUB_TEXTURE_TEXTURE_NAME),
                            ) {
                                ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
                                return slice;
                                break 'cycle_1;
                            }
                        }
                        slice = slice.wrapping_add(1u32);
                    }
                }
            } else {
                slice = 0i32 as u32;
            }
            ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        }
        ffi::textures_load_array_slice(this, texref, slice, rel_path);
        slice
    }
}

// Textures::makeRectangularTextureInternal
pub(crate) unsafe extern "C" fn textures_make_rectangular_texture_internal(
    this: Ptr,
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
) -> u32 {
    unsafe {
        let which: u32 = ffi::textures_allocate_free_slot(this) as u32;
        let texture: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        ffi::texture_init(texture);
        *texture.add(TEXTURE_WIDTH).cast::<i32>() = width;
        *texture.add(TEXTURE_HEIGHT).cast::<i32>() = height;
        *texture.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>() = internal_format as u32;
        *texture.add(TEXTURE_FORMAT).cast::<u32>() = format as u32;
        *texture.add(TEXTURE_TEX_TARGET).cast::<u32>() = 3553i32 as u32;
        ffi::create_gl_texture_2(texture);
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967295u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 2400)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != INVALID_ID\x22")
                    .newline();
            }
        }
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967294u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 2401)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != UNLOADED_ID\x22")
                    .newline();
            }
        }
        let id: u32 = *texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>();
        // The full chain, as before; float and depth formats fall back to RGBA without HDR
        let mut storage_format: u32 = internal_format as u32;
        if (((((internal_format == 34842i32) || (internal_format == 34836i32))
            || (internal_format == 6402i32))
            || (internal_format == 33190i32))
            || (internal_format == 36012i32))
            && !(ffi::graphics_features_hdr_enable(
                ffi::graphics_features(ffi::graphics_instance()),
            ))
        {
            storage_format = 6408i32 as u32;
        }
        resources::texture_storage2_d(
            id,
            mip_levels_2d(width, height),
            ffi::sized_format(storage_format),
            width,
            height,
        );
        ffi::textures_set_samplingi(this, texture, 10241i32 as u32, 9987i32);
        ffi::textures_set_samplingi(this, texture, 10240i32 as u32, 9729i32);
        ffi::textures_set_samplingi(this, texture, 10242i32 as u32, 33071i32);
        ffi::textures_set_samplingi(this, texture, 10243i32 as u32, 33071i32);
        ffi::textures_set_samplingi(this, texture, 34892i32 as u32, 0i32);
        *texture.add(TEXTURE_WRAP_S).cast::<u32>() = 33071i32 as u32;
        *texture.add(TEXTURE_WRAP_T).cast::<u32>() = 33071i32 as u32;
        *texture.add(TEXTURE_MAG_FILTER).cast::<u32>() = 9729i32 as u32;
        *texture.add(TEXTURE_MIN_FILTER).cast::<u32>() = 9987i32 as u32;
        which
    }
}

// Textures::makeRectangularTexture
pub(crate) unsafe extern "C" fn textures_make_rectangular_texture(
    output: Ptr,
    this: Ptr,
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
) -> Ptr {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let t: u32 = ffi::textures_make_rectangular_texture_internal(
            this,
            width,
            height,
            internal_format,
            format,
        );
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        let tex_ref_storage = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let tex_ref = tex_ref_storage.create(|dst| {
            ffi::init_texture_ref_3(dst, t as i32);
        });
        ffi::textures_decrement_ref_count(this, t);
        ffi::init_texture_ref_2(output, tex_ref);
        output
    }
}

// Textures::makeMultisampleTexture
pub(crate) unsafe extern "C" fn textures_make_multisample_texture(
    output: Ptr,
    this: Ptr,
    width: i32,
    height: i32,
    samples: i32,
    internal_format: i32,
) -> Ptr {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let which: u32 = ffi::textures_allocate_free_slot(this) as u32;
        let texture: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        ffi::texture_init(texture);
        *texture.add(TEXTURE_WIDTH).cast::<i32>() = width;
        *texture.add(TEXTURE_HEIGHT).cast::<i32>() = height;
        *texture.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>() = internal_format as u32;
        *texture.add(TEXTURE_FORMAT).cast::<u32>() = internal_format as u32;
        *texture.add(TEXTURE_TEX_TARGET).cast::<u32>() = 37120i32 as u32;
        *texture.add(TEXTURE_NO_MIPMAP).cast::<bool>() = true;
        ffi::create_gl_texture_2(texture);
        resources::texture_storage2_d_multisample(
            *texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(),
            samples,
            ffi::sized_format(internal_format as u32),
            width,
            height,
            1i32 as u8,
        );
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        let tex_ref_storage = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let tex_ref = tex_ref_storage.create(|dst| {
            ffi::init_texture_ref_3(dst, which as i32);
        });
        ffi::textures_decrement_ref_count(this, which);
        ffi::init_texture_ref_2(output, tex_ref);
        output
    }
}

// Textures::SetTextureName
pub(crate) unsafe extern "C" fn textures_set_texture_name(this: Ptr, texture_ref: Ptr, name: Ptr) {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        if *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*texture_ref.add(TEXTURE_REF_ID).cast::<i32>() as u64))
        .add(TEXTURE_NOTIFY_ON_DISPOSE))
        .cast::<bool>()
        {
            {
                crate::logging::Line::new(INFO, b"__", b"textures.cpp", 2461)
                    .bytes(b"Giving texture with gl texture id ")
                    .number(
                        ((view::elements::<184>(this.add(TEXTURES_TEXTURES))
                            .get(*texture_ref.add(TEXTURE_REF_ID).cast::<i32>() as u64))
                        .add(TEXTURE_GL_TEXTURE_ID))
                        .cast::<u32>()
                        .read(),
                    )
                    .bytes(b" the name ")
                    .c_string(name)
                    .newline();
            }
        }
        ffi::basic_string_assign(
            (view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*texture_ref.add(TEXTURE_REF_ID).cast::<i32>() as u64))
            .add(TEXTURE_NAME),
            name,
        );
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

// Textures::makeBufferTextureInternal
pub(crate) unsafe extern "C" fn textures_make_buffer_texture_internal(
    this: Ptr,
    size: u64,
    internal_format: i32,
    data: Ptr,
) -> u32 {
    unsafe {
        let which: u32 = ffi::textures_allocate_free_slot(this) as u32;
        let texture: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64);
        ffi::texture_init(texture);
        *texture.add(TEXTURE_WIDTH).cast::<i32>() = 0i32;
        *texture.add(TEXTURE_HEIGHT).cast::<i32>() = 0i32;
        *texture.add(TEXTURE_SIZE).cast::<u32>() = size as u32;
        *texture.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>() = internal_format as u32;
        *texture.add(TEXTURE_TEX_TARGET).cast::<u32>() = 35882i32 as u32;
        resources::gen_buffers(1i32, texture.add(TEXTURE_GL_BUFFER_ID));
        if ffi::use_vulkan() {
            ffi::vkgl_named_buffer_data(
                *texture.add(TEXTURE_GL_BUFFER_ID).cast::<u32>(),
                size as i64,
                data,
                35048i32 as u32,
            );
        } else {
            gl(|gl| {
                gl.BindBuffer(
                    35882i32 as u32,
                    *texture.add(TEXTURE_GL_BUFFER_ID).cast::<u32>(),
                )
            });
            gl(|gl| {
                gl.BufferData(
                    35882i32 as u32,
                    (size as i64) as isize,
                    data.cast(),
                    35048i32 as u32,
                )
            });
        }
        ffi::create_gl_texture_2(texture);
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967295u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 2491)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != INVALID_ID\x22")
                    .newline();
            }
        }
        if !(*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967294u32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 2492)
                    .bytes(b"Failed assert \x22texture.gl_texture_id != UNLOADED_ID\x22")
                    .newline();
            }
        }
        resources::texture_buffer(
            *texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(),
            internal_format as u32,
            *texture.add(TEXTURE_GL_BUFFER_ID).cast::<u32>(),
        );
        which
    }
}

// Textures::makeBufferTexture
pub(crate) unsafe extern "C" fn textures_make_buffer_texture(
    output: Ptr,
    this: Ptr,
    size: u64,
    internal_format: i32,
    data: Ptr,
) -> Ptr {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let t: u32 = ffi::textures_make_buffer_texture_internal(this, size, internal_format, data);
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        let tex_ref_storage = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let tex_ref = tex_ref_storage.create(|dst| {
            ffi::init_texture_ref_3(dst, t as i32);
        });
        ffi::textures_decrement_ref_count(this, t);
        ffi::init_texture_ref_2(output, tex_ref);
        output
    }
}

// Textures::returnTexture

// Return the OpenGL id of a texture
pub(crate) unsafe extern "C" fn textures_return_texture(this: Ptr, which_texture: Ptr) -> u32 {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let ret: u32 = *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*which_texture.add(TEXTURE_REF_ID).cast::<i32>() as u64))
        .add(TEXTURE_GL_TEXTURE_ID))
        .cast::<u32>();
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        ret
    }
}

// Textures::returnTexture
pub(crate) unsafe extern "C" fn textures_return_texture_2(this: Ptr, which_texture: Ptr) -> u32 {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let ret: u32 = *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(
            *ffi::asset_ref_get(which_texture)
                .add(TEXTURE_ASSET_ID)
                .cast::<u32>() as u64,
        ))
        .add(TEXTURE_GL_TEXTURE_ID))
        .cast::<u32>();
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        ret
    }
}

// Textures::getWidth
pub(crate) unsafe extern "C" fn textures_get_width(this: Ptr, which: Ptr) -> i32 {
    unsafe {
        *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*which.add(TEXTURE_REF_ID).cast::<i32>() as u64))
        .add(TEXTURE_WIDTH))
        .cast::<i32>()
    }
}

// Textures::getHeight
pub(crate) unsafe extern "C" fn textures_get_height(this: Ptr, which: Ptr) -> i32 {
    unsafe {
        *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*which.add(TEXTURE_REF_ID).cast::<i32>() as u64))
        .add(TEXTURE_HEIGHT))
        .cast::<i32>()
    }
}

// Textures::getWidth
pub(crate) unsafe extern "C" fn textures_get_width_2(this: Ptr, which: Ptr) -> i32 {
    unsafe {
        *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(
            *ffi::asset_ref_get(which)
                .add(TEXTURE_ASSET_ID)
                .cast::<u32>() as u64,
        ))
        .add(TEXTURE_WIDTH))
        .cast::<i32>()
    }
}

// Textures::getHeight
pub(crate) unsafe extern "C" fn textures_get_height_2(this: Ptr, which: Ptr) -> i32 {
    unsafe {
        *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(
            *ffi::asset_ref_get(which)
                .add(TEXTURE_ASSET_ID)
                .cast::<u32>() as u64,
        ))
        .add(TEXTURE_HEIGHT))
        .cast::<i32>()
    }
}

// Textures::getReducedWidth
pub(crate) unsafe extern "C" fn textures_get_reduced_width(this: Ptr, which: Ptr) -> i32 {
    unsafe {
        ((*((view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*which.add(TEXTURE_REF_ID).cast::<i32>() as u64))
        .add(TEXTURE_WIDTH))
        .cast::<i32>() as f32)
            * (if *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*which.add(TEXTURE_REF_ID).cast::<i32>() as u64))
            .add(TEXTURE_NO_REDUCE))
            .cast::<bool>()
            {
                1.0f32
            } else {
                ffi::graphics_config_texture_reduction_factor(
                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                ) as f32
            })) as i32
    }
}

// Textures::getReducedHeight
pub(crate) unsafe extern "C" fn textures_get_reduced_height(this: Ptr, which: Ptr) -> i32 {
    unsafe {
        ((*((view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*which.add(TEXTURE_REF_ID).cast::<i32>() as u64))
        .add(TEXTURE_HEIGHT))
        .cast::<i32>() as f32)
            * (if *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*which.add(TEXTURE_REF_ID).cast::<i32>() as u64))
            .add(TEXTURE_NO_REDUCE))
            .cast::<bool>()
            {
                1.0f32
            } else {
                ffi::graphics_config_texture_reduction_factor(
                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                ) as f32
            })) as i32
    }
}

// Textures::getReducedWidth
pub(crate) unsafe extern "C" fn textures_get_reduced_width_2(this: Ptr, which: Ptr) -> i32 {
    unsafe {
        ((*((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(
            *ffi::asset_ref_get(which)
                .add(TEXTURE_ASSET_ID)
                .cast::<u32>() as u64,
        ))
        .add(TEXTURE_WIDTH))
        .cast::<i32>() as f32)
            * (if *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(
                *ffi::asset_ref_get(which)
                    .add(TEXTURE_ASSET_ID)
                    .cast::<u32>() as u64,
            ))
            .add(TEXTURE_NO_REDUCE))
            .cast::<bool>()
            {
                1.0f32
            } else {
                ffi::graphics_config_texture_reduction_factor(
                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                ) as f32
            })) as i32
    }
}

// Textures::getReducedHeight
pub(crate) unsafe extern "C" fn textures_get_reduced_height_2(this: Ptr, which: Ptr) -> i32 {
    unsafe {
        ((*((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(
            *ffi::asset_ref_get(which)
                .add(TEXTURE_ASSET_ID)
                .cast::<u32>() as u64,
        ))
        .add(TEXTURE_HEIGHT))
        .cast::<i32>() as f32)
            * (if *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(
                *ffi::asset_ref_get(which)
                    .add(TEXTURE_ASSET_ID)
                    .cast::<u32>() as u64,
            ))
            .add(TEXTURE_NO_REDUCE))
            .cast::<bool>()
            {
                1.0f32
            } else {
                ffi::graphics_config_texture_reduction_factor(
                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                ) as f32
            })) as i32
    }
}

// Textures::EnsureInVRAM
pub(crate) unsafe extern "C" fn textures_ensure_in_vram(this: Ptr, id: Ptr) {
    unsafe {
        ffi::textures_ensure_in_vram(
            this,
            *ffi::asset_ref_get(id).add(TEXTURE_ASSET_ID).cast::<u32>() as i32,
        );
    }
}

// Textures::EnsureInVRAM
pub(crate) unsafe extern "C" fn textures_ensure_in_vram_2(this: Ptr, id: Ptr) {
    unsafe {
        ffi::textures_ensure_in_vram(this, *id.add(TEXTURE_REF_ID).cast::<i32>());
    }
}

// Textures::EnsureInVRAM
pub(crate) unsafe extern "C" fn textures_ensure_in_vram_3(this: Ptr, which_texture: i32) {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        if *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which_texture as u64))
            .add(TEXTURE_GL_TEXTURE_ID))
        .cast::<u32>()
            == 4294967294u32
        {
            ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
            ffi::textures_texture_to_vram(this, which_texture as u32);
        } else {
            ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        }
    }
}

// Textures::RebindTexture
pub(crate) unsafe extern "C" fn textures_rebind_texture(this: Ptr, unit: i32) {
    unsafe {
        if *(array_element::<4>(this.add(TEXTURES_BOUND_TEXTURE), unit as isize)).cast::<u32>()
            == 4294967295u32
        {
            return;
        }
        let texture: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(
            *(array_element::<4>(this.add(TEXTURES_BOUND_TEXTURE), unit as isize)).cast::<u32>()
                as u64,
        );
        // GL_INVALID_OPERATION raised on first level load without this check
        if *texture.add(TEXTURE_REF_COUNT).cast::<i32>() <= 0i32 {
            {
                crate::logging::Line::new(ERROR, b"__", b"textures.cpp", 2595)
                    .bytes(b"Trying to rebind texture with no references ")
                    .text(texture.add(TEXTURE_NAME))
                    .newline();
            }
        } else {
            if (*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() == 4294967295u32)
                || (*texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() == 4294967294u32)
            {
                {
                    crate::logging::Line::new(ERROR, b"__", b"textures.cpp", 2597)
                        .bytes(b"Trying to rebind invalid texture id.")
                        .newline();
                }
            } else {
                let sampler: u32 =
                    if *texture.add(TEXTURE_TEX_TARGET).cast::<u32>() == (35882i32 as u32) {
                        0i32 as u32
                    } else {
                        ffi::textures_sampler_for(this, texture)
                    };
                *(array_element::<4>(
                    array_element::<28>(this.add(TEXTURES_UNIT_TEXTURE), unit as isize),
                    ffi::textures_kind_of(if *texture.add(TEXTURE_CUBE_MAP).cast::<bool>() {
                        34067i32 as u32
                    } else {
                        *texture.add(TEXTURE_TEX_TARGET).cast::<u32>()
                    }) as isize,
                ))
                .cast::<u32>() = *texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>();
                *(array_element::<4>(this.add(TEXTURES_UNIT_SAMPLER), unit as isize))
                    .cast::<u32>() = sampler;
                if !ffi::use_vulkan() {
                    gl(|gl| {
                        gl.BindTextureUnit(
                            unit as u32,
                            *texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(),
                        )
                    });
                    gl(|gl| gl.BindSampler(unit as u32, sampler));
                }
            }
        }
    }
}

// Textures::bindTexture
pub(crate) unsafe extern "C" fn textures_bind_texture(
    this: Ptr,
    which_texture_ref: Ptr,
    which_unit: i32,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::textures_bind_texture(
                this,
                tmp.create(|dst| {
                    ffi::texture_asset_get_texture_ref(dst, ffi::asset_ref_get(which_texture_ref));
                }),
                which_unit,
            );
        }
    }
}

// Textures::bindTexture
pub(crate) unsafe extern "C" fn textures_bind_texture_2(
    this: Ptr,
    which_texture_ref: Ptr,
    which_unit: i32,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::textures_bind_texture_2(
                this,
                tmp.put(*which_texture_ref.add(TEXTURE_REF_ID).cast::<i32>() as u32),
                which_unit,
            );
        }
    }
}

// Textures::bindTexture
pub(crate) unsafe extern "C" fn textures_bind_texture_3(
    this: Ptr,
    which_texture: Ptr,
    which_unit: i32,
) {
    unsafe {
        if *which_texture.cast::<u32>() == 4294967295u32 {
            {
                crate::logging::Line::new(ERROR, b"__", b"textures.cpp", 2634)
                    .bytes(b"Binding invalid teture ID")
                    .newline();
            }
            return;
        }
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        if *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*which_texture.cast::<u32>() as u64))
        .add(TEXTURE_REF_COUNT))
        .cast::<i32>()
            <= 0i32
        {
            {
                crate::logging::Line::new(ERROR, b"__", b"textures.cpp", 2642)
                    .bytes(b"Trying to rebind texture with no references ")
                    .text(
                        (view::elements::<184>(this.add(TEXTURES_TEXTURES))
                            .get(*which_texture.cast::<u32>() as u64))
                        .add(TEXTURE_NAME),
                    )
                    .newline();
            }
        }
        let load_to_vram: bool = *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*which_texture.cast::<u32>() as u64))
        .add(TEXTURE_GL_TEXTURE_ID))
        .cast::<u32>()
            == 4294967294u32;
        if load_to_vram {
            ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
            ffi::textures_texture_to_vram(this, *which_texture.cast::<u32>());
            ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        }
        if *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*which_texture.cast::<u32>() as u64))
        .add(TEXTURE_GL_TEXTURE_ID))
        .cast::<u32>()
            == 4294967294u32
        {
            ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
            return;
        }
        // Overgrowth Online (GL 4.6 stage 2.1): bound straight to the unit (DSA: the
        // active unit stays as it is). The samplers "texN" read unit N in every
        // program, set once at link (Shaders::createProgram), not on each bind
        if *(array_element::<4>(this.add(TEXTURES_BOUND_TEXTURE), which_unit as isize))
            .cast::<u32>()
            != 4294967295u32
        {
            // if new texture has different target (2d, cube map) than previous
            // clear the previous bind
            let old_tex_target: u32 = *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(
                *(array_element::<4>(this.add(TEXTURES_BOUND_TEXTURE), which_unit as isize))
                    .cast::<u32>() as u64,
            ))
            .add(TEXTURE_TEX_TARGET))
            .cast::<u32>();
            if *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*which_texture.cast::<u32>() as u64))
            .add(TEXTURE_TEX_TARGET))
            .cast::<u32>()
                != old_tex_target
            {
                if old_tex_target != (0i32 as u32) {
                    *(array_element::<4>(
                        array_element::<28>(this.add(TEXTURES_UNIT_TEXTURE), which_unit as isize),
                        ffi::textures_kind_of(old_tex_target) as isize,
                    ))
                    .cast::<u32>() = 0i32 as u32;
                }
                if (old_tex_target != (0i32 as u32)) && !ffi::use_vulkan() {
                    gl(|gl| gl.ActiveTexture(33984i32.wrapping_add(which_unit) as u32));
                    gl(|gl| gl.BindTexture(old_tex_target, 0i32 as u32));
                    gl(|gl| {
                        gl.ActiveTexture(
                            33984i32.wrapping_add(*this.add(TEXTURES_ACTIVE_TEXTURE).cast::<i32>())
                                as u32,
                        )
                    });
                }
            }
        }
        *(array_element::<4>(this.add(TEXTURES_BOUND_TEXTURE), which_unit as isize))
            .cast::<u32>() = *which_texture.cast::<u32>();
        ffi::textures_rebind_texture(this, which_unit);
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

// Textures::InvalidateBindCacheInternal
pub(crate) unsafe extern "C" fn textures_invalidate_bind_cache_internal(this: Ptr) {
    unsafe {
        {
            let mut i: u32 = 0i32 as u32;
            while i < 32u32 {
                {
                    if *(array_element::<4>(this.add(TEXTURES_BOUND_TEXTURE), i as isize))
                        .cast::<u32>()
                        != 4294967295u32
                    {
                        // 2D and cube textures only, as before (see ClearUnits)
                        let t: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(
                            *(array_element::<4>(this.add(TEXTURES_BOUND_TEXTURE), i as isize))
                                .cast::<u32>() as u64,
                        );
                        let target: u32 = if *t.add(TEXTURE_CUBE_MAP).cast::<bool>() {
                            34067i32 as u32
                        } else {
                            *t.add(TEXTURE_TEX_TARGET).cast::<u32>()
                        };
                        if (target == (3553i32 as u32)) || (target == (34067i32 as u32)) {
                            *(array_element::<4>(
                                array_element::<28>(this.add(TEXTURES_UNIT_TEXTURE), i as isize),
                                ffi::textures_kind_of(target) as isize,
                            ))
                            .cast::<u32>() = 0i32 as u32;
                        }
                        if ((target == (3553i32 as u32)) || (target == (34067i32 as u32)))
                            && !ffi::use_vulkan()
                        {
                            gl(|gl| gl.ActiveTexture((33984i32 as u32).wrapping_add(i)));
                            gl(|gl| gl.BindTexture(target, 0i32 as u32));
                        }
                        *(array_element::<4>(this.add(TEXTURES_BOUND_TEXTURE), i as isize))
                            .cast::<u32>() = 4294967295u32;
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        // Code with bare GL calls after this expects unit 0 active
        if !ffi::use_vulkan() {
            gl(|gl| gl.ActiveTexture(33984i32 as u32));
        }
        *this.add(TEXTURES_ACTIVE_TEXTURE).cast::<i32>() = 0i32;
    }
}

// Textures::InvalidateBindCache
pub(crate) unsafe extern "C" fn textures_invalidate_bind_cache(this: Ptr) {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        ffi::textures_invalidate_bind_cache_internal(this);
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

// Textures::ImGuiTextureID
pub(crate) unsafe extern "C" fn textures_im_gui_texture_id(this: Ptr, tex_ref: Ptr) -> Ptr {
    unsafe {
        if !ffi::texture_ref_valid(tex_ref) {
            return NULL;
        }
        ffi::textures_ensure_in_vram_2(this, tex_ref);
        ((*tex_ref.add(TEXTURE_REF_ID).cast::<i32>()).wrapping_add(1i32) as u64) as Ptr
    }
}

// Textures::ImGuiTextureID
pub(crate) unsafe extern "C" fn textures_im_gui_texture_id_2(this: Ptr, tex_ref: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::textures_im_gui_texture_id(
                this,
                tmp.create(|dst| {
                    ffi::texture_asset_get_texture_ref(dst, ffi::asset_ref_get(tex_ref));
                }),
            )
        }
    }
}

// Textures::DumpLevel
pub(crate) unsafe extern "C" fn textures_dump_level(
    this: Ptr,
    name: Ptr,
    path: Ptr,
    width: Ptr,
    height: Ptr,
) -> bool {
    unsafe {
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() {
                'body_1: {
                    let tex: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(i);
                    if (ffi::std_different_2(tex.add(TEXTURE_NAME), name)
                        || (*tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() == 4294967294u32))
                        || ((*tex.add(TEXTURE_TEX_TARGET).cast::<u32>() != (3553i32 as u32))
                            && (*tex.add(TEXTURE_TEX_TARGET).cast::<u32>() != (34067i32 as u32)))
                    {
                        break 'body_1;
                    }
                    let faces: i32 =
                        if *tex.add(TEXTURE_TEX_TARGET).cast::<u32>() == (34067i32 as u32) {
                            6i32
                        } else {
                            1i32
                        };
                    let mut w: i32 = 0i32;
                    let mut h: i32 = 0i32;
                    let mut internal: i32 = 0i32;
                    resources::get_texture_level_parameteriv(
                        *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(),
                        0i32,
                        4096i32 as u32,
                        (&raw mut w).cast::<u8>(),
                    );
                    resources::get_texture_level_parameteriv(
                        *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(),
                        0i32,
                        4097i32 as u32,
                        (&raw mut h).cast::<u8>(),
                    );
                    resources::get_texture_level_parameteriv(
                        *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(),
                        0i32,
                        4099i32 as u32,
                        (&raw mut internal).cast::<u8>(),
                    );
                    if (w <= 0i32) || (h <= 0i32) {
                        return false;
                    }
                    let depth: bool = ((((internal == 33190i32) || (internal == 36012i32))
                        || (internal == 6402i32))
                        || (internal == 33189i32))
                        || (internal == 33191i32);
                    let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                    let data = {
                        let tmp = std::pin::pin!(Storage::<4>::new(None));
                        data_storage.create(|dst| {
                            ffi::init_vector_6(
                                dst,
                                (((w as u64).wrapping_mul(h as u64)).wrapping_mul(faces as u64))
                                    .wrapping_mul((if depth { 1i32 } else { 4i32 }) as u64),
                                tmp.put(0.0f32),
                            );
                        })
                    };
                    resources::get_texture_image(
                        *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(),
                        0i32,
                        (if depth { 6402i32 } else { 6408i32 }) as u32,
                        5126i32 as u32,
                        (view::elements::<4>(data).len()).wrapping_mul(4u64) as i32,
                        view::elements::<4>(data).get(0i32 as u64),
                    );
                    let f: Ptr = ffi::fopen(view::characters(path).first, c_text(c"wb"));
                    if f == NULL {
                        return false;
                    }
                    ffi::fwrite(
                        view::elements::<4>(data).get(0i32 as u64),
                        4u64,
                        view::elements::<4>(data).len(),
                        f,
                    );
                    ffi::fclose(f);
                    *width.cast::<i32>() = w;
                    *height.cast::<i32>() = h;
                    return true;
                }
                i = i.wrapping_add(1u64);
            }
        }
        false
    }
}

// Textures::ListNamed
pub(crate) unsafe extern "C" fn textures_list_named(this: Ptr, out_value: Ptr) {
    unsafe {
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() {
                {
                    let tex: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(i);
                    if (!(view::characters(tex.add(TEXTURE_NAME)).is_empty())
                        && (*tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() != 4294967294u32))
                        && view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).is_empty()
                    {
                        let line_storage = std::pin::pin!(Storage::<512>::new(None));
                        let line = line_storage.zeroed();
                        ffi::format_string_6(
                            line,
                            512u64 as i32,
                            c_text(c"%s|0x%x|%dx%dx%d|0x%x"),
                            view::characters(tex.add(TEXTURE_NAME)).first,
                            *tex.add(TEXTURE_TEX_TARGET).cast::<u32>(),
                            *tex.add(TEXTURE_WIDTH).cast::<i32>(),
                            *tex.add(TEXTURE_HEIGHT).cast::<i32>(),
                            *tex.add(TEXTURE_DEPTH).cast::<i32>(),
                            *tex.add(TEXTURE_INTERNAL_FORMAT).cast::<u32>(),
                        );
                        {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::vector_push_back_3(
                                out_value,
                                tmp.create(|dst| {
                                    ffi::init_basic_string(dst, line);
                                }),
                            );
                        }
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
    }
}

// Textures::LevelStats
pub(crate) unsafe extern "C" fn textures_level_stats(
    this: Ptr,
    name: Ptr,
    width: Ptr,
    height: Ptr,
    min: Ptr,
    max: Ptr,
    mean: Ptr,
    nonzero: Ptr,
) -> bool {
    unsafe {
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() {
                'body_1: {
                    let tex: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(i);
                    if (ffi::std_different_2(tex.add(TEXTURE_NAME), name)
                        || (*tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() == 4294967294u32))
                        || (*tex.add(TEXTURE_TEX_TARGET).cast::<u32>() != (3553i32 as u32))
                    {
                        break 'body_1;
                    }
                    let mut w: i32 = 0i32;
                    let mut h: i32 = 0i32;
                    let mut internal: i32 = 0i32;
                    resources::get_texture_level_parameteriv(
                        *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(),
                        0i32,
                        4096i32 as u32,
                        (&raw mut w).cast::<u8>(),
                    );
                    resources::get_texture_level_parameteriv(
                        *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(),
                        0i32,
                        4097i32 as u32,
                        (&raw mut h).cast::<u8>(),
                    );
                    resources::get_texture_level_parameteriv(
                        *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(),
                        0i32,
                        4099i32 as u32,
                        (&raw mut internal).cast::<u8>(),
                    );
                    if (w <= 0i32) || (h <= 0i32) {
                        return false;
                    }
                    let depth: bool = ((((internal == 33190i32) || (internal == 36012i32))
                        || (internal == 6402i32))
                        || (internal == 33189i32))
                        || (internal == 33191i32);
                    let comps: i32 = if depth { 1i32 } else { 4i32 };
                    let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                    let data = {
                        let tmp = std::pin::pin!(Storage::<4>::new(None));
                        data_storage.create(|dst| {
                            ffi::init_vector_6(
                                dst,
                                ((w as u64).wrapping_mul(h as u64)).wrapping_mul(comps as u64),
                                tmp.put(0.0f32),
                            );
                        })
                    };
                    resources::get_texture_image(
                        *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>(),
                        0i32,
                        (if depth { 6402i32 } else { 6408i32 }) as u32,
                        5126i32 as u32,
                        (view::elements::<4>(data).len()).wrapping_mul(4u64) as i32,
                        view::elements::<4>(data).get(0i32 as u64),
                    );
                    let mut sum: f64 = 0.0f64;
                    let mut above: u64 = 0i32 as u64;
                    *min.cast::<f32>() = 1E30_f32;
                    *max.cast::<f32>() = -1E30_f32;
                    {
                        let mut k: u64 = 0i32 as u64;
                        while k < (w as u64).wrapping_mul(h as u64) {
                            {
                                let v: f32 = *(view::elements::<4>(data)
                                    .get(k.wrapping_mul(comps as u64)))
                                .cast::<f32>();
                                *min.cast::<f32>() = crate::math::scalar::minimum::<f32>(
                                    (min).cast::<f32>().read(),
                                    v,
                                );
                                *max.cast::<f32>() = crate::math::scalar::maximum::<f32>(
                                    (max).cast::<f32>().read(),
                                    v,
                                );
                                sum = sum + (v as f64);
                                above = above
                                    .wrapping_add((if v > 0.0f32 { 1i32 } else { 0i32 }) as u64);
                            }
                            k = k.wrapping_add(1u64);
                        }
                    }
                    *width.cast::<i32>() = w;
                    *height.cast::<i32>() = h;
                    *mean.cast::<f32>() = (sum / ((w as f64) * (h as f64))) as f32;
                    *nonzero.cast::<f32>() =
                        (above as f32) / ((w as u64).wrapping_mul(h as u64) as f32);
                    return true;
                }
                i = i.wrapping_add(1u64);
            }
        }
        false
    }
}

// Textures::DigestLoaded
pub(crate) unsafe extern "C" fn textures_digest_loaded(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let out_value_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let out_value = out_value_storage.create(|dst| {
            ffi::init_vector_7(dst);
        });
        let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let data = data_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() {
                'body_1: {
                    let tex: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(i);
                    if (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).is_empty()
                        || (*tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() == 4294967294u32))
                        || (view::characters(
                            (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                                .add(SUB_TEXTURE_LOAD_NAME),
                        )
                        .is_empty()
                            && view::characters(
                                (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES))
                                    .get(0i32 as u64))
                                .add(SUB_TEXTURE_TEXTURE_NAME),
                            )
                            .is_empty())
                    {
                        break 'body_1;
                    }
                    if ((*tex.add(TEXTURE_TEX_TARGET).cast::<u32>() != (3553i32 as u32))
                        && (*tex.add(TEXTURE_TEX_TARGET).cast::<u32>() != (35866i32 as u32)))
                        && (*tex.add(TEXTURE_TEX_TARGET).cast::<u32>() != (34067i32 as u32))
                    {
                        break 'body_1;
                    }
                    let id: u32 = *tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>();
                    let mut w: i32 = 0i32;
                    let mut h: i32 = 0i32;
                    let mut compressed: i32 = 0i32;
                    let mut internal: i32 = 0i32;
                    resources::get_texture_level_parameteriv(
                        id,
                        0i32,
                        4096i32 as u32,
                        (&raw mut w).cast::<u8>(),
                    );
                    resources::get_texture_level_parameteriv(
                        id,
                        0i32,
                        4097i32 as u32,
                        (&raw mut h).cast::<u8>(),
                    );
                    resources::get_texture_level_parameteriv(
                        id,
                        0i32,
                        34465i32 as u32,
                        (&raw mut compressed).cast::<u8>(),
                    );
                    resources::get_texture_level_parameteriv(
                        id,
                        0i32,
                        4099i32 as u32,
                        (&raw mut internal).cast::<u8>(),
                    );
                    let layers: i32 =
                        if *tex.add(TEXTURE_TEX_TARGET).cast::<u32>() == (34067i32 as u32) {
                            6i32
                        } else {
                            if *tex.add(TEXTURE_TEX_TARGET).cast::<u32>() == (35866i32 as u32) {
                                *tex.add(TEXTURE_NUM_SLICES).cast::<u32>() as i32
                            } else {
                                1i32
                            }
                        };
                    if ((w <= 0i32) || (h <= 0i32)) || (layers <= 0i32) {
                        break 'body_1;
                    }
                    let mut size: u64 = 0u64;
                    if compressed != 0i32 {
                        let dxt1: bool = (((internal == 33776i32) || (internal == 33777i32))
                            || (internal == 35916i32))
                            || (internal == 35917i32);
                        size = (((w.wrapping_add(3i32).wrapping_div(4i32) as u64)
                            .wrapping_mul(h.wrapping_add(3i32).wrapping_div(4i32) as u64))
                        .wrapping_mul((if dxt1 { 8i32 } else { 16i32 }) as u64))
                        .wrapping_mul(layers as u64);
                        {
                            let tmp = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_assign(data, size, tmp.put(0i32 as u8));
                        }
                        resources::get_compressed_texture_image(
                            id,
                            0i32,
                            size as i32,
                            view::elements::<1>(data).get(0i32 as u64),
                        );
                    } else {
                        size = (((w as u64).wrapping_mul(h as u64)).wrapping_mul(4i32 as u64))
                            .wrapping_mul(layers as u64);
                        {
                            let tmp_2 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_assign(data, size, tmp_2.put(0i32 as u8));
                        }
                        resources::get_texture_image(
                            id,
                            0i32,
                            6408i32 as u32,
                            5121i32 as u32,
                            size as i32,
                            view::elements::<1>(data).get(0i32 as u64),
                        );
                    }
                    let mut hash: u64 = 1469598103934665603u64;
                    {
                        let mut k: u64 = 0i32 as u64;
                        while k < size {
                            {
                                hash = (hash
                                    ^ (*(view::elements::<1>(data).get(k)).cast::<u8>() as u64))
                                    .wrapping_mul(1099511628211u64);
                            }
                            k = k.wrapping_add(1u64);
                        }
                    }
                    let d_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_digest)));
                    let d = d_storage.create(|dst| {
                        ffi::init_digest(dst);
                    });
                    ffi::basic_string_assign_3(
                        d.add(DIGEST_NAME),
                        if view::characters(
                            (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                                .add(SUB_TEXTURE_LOAD_NAME),
                        )
                        .is_empty()
                        {
                            (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                                .add(SUB_TEXTURE_TEXTURE_NAME)
                        } else {
                            (view::elements::<96>(tex.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                                .add(SUB_TEXTURE_LOAD_NAME)
                        },
                    );
                    *d.add(DIGEST_WIDTH).cast::<i32>() = w;
                    *d.add(DIGEST_HEIGHT).cast::<i32>() = h;
                    *d.add(DIGEST_LAYERS).cast::<i32>() = layers;
                    *d.add(DIGEST_FORMAT).cast::<u32>() = internal as u32;
                    *d.add(DIGEST_HASH).cast::<u64>() = hash;
                    ffi::vector_push_back_4(out_value, d);
                }
                i = i.wrapping_add(1u64);
            }
        }
        ffi::init_vector_8(output, out_value);
        output
    }
}

// Textures::KindOf
pub(crate) unsafe extern "C" fn textures_kind_of(target: u32) -> u32 {
    {
        {
            match target {
                key if key == (34067i32 as u32) => K_UNIT_CUBE,
                key if key == (35866i32 as u32) => K_UNIT2_D_ARRAY,
                key if key == (32879i32 as u32) => K_UNIT3_D,
                key if key == (35882i32 as u32) => K_UNIT_BUFFER,
                key if key == (37120i32 as u32) => K_UNIT2_D_MULTISAMPLE,
                key if key == (36873i32 as u32) => K_UNIT_CUBE_ARRAY,
                _ => K_UNIT2_D,
            }
        }
    }
}

// Textures::UnitBinding
pub(crate) unsafe extern "C" fn textures_unit_binding(
    this: Ptr,
    unit: i32,
    kind: u32,
    texture: Ptr,
    sampler: Ptr,
) {
    unsafe {
        if (((unit < 0i32) || (unit >= (32u32 as i32))) || ((kind as i32) < 0i32))
            || ((kind as i32) >= (K_UNIT_KINDS as i32))
        {
            *texture.cast::<u32>() = 0i32 as u32;
            *sampler.cast::<u32>() = 0i32 as u32;
            return;
        }
        *texture.cast::<u32>() = *(array_element::<4>(
            array_element::<28>(this.add(TEXTURES_UNIT_TEXTURE), unit as isize),
            kind as isize,
        ))
        .cast::<u32>();
        *sampler.cast::<u32>() =
            *(array_element::<4>(this.add(TEXTURES_UNIT_SAMPLER), unit as isize)).cast::<u32>();
    }
}

// Textures::BindFrameRingTexels
pub(crate) unsafe extern "C" fn textures_bind_frame_ring_texels(this: Ptr, unit: i32) {
    unsafe {
        if !ffi::use_vulkan() {
            gl(|gl| gl.BindTextureUnit(unit as u32, ffi::frame_ring_buffer_texture()));
            gl(|gl| gl.BindSampler(unit as u32, 0i32 as u32));
        }
        *(array_element::<4>(this.add(TEXTURES_BOUND_TEXTURE), unit as isize)).cast::<u32>() =
            4294967295u32;
        *this.add(TEXTURES_FRAME_RING_TEXEL_UNIT).cast::<i32>() = unit;
        *(array_element::<4>(
            array_element::<28>(this.add(TEXTURES_UNIT_TEXTURE), unit as isize),
            K_UNIT_BUFFER as isize,
        ))
        .cast::<u32>() = ffi::frame_ring_buffer_texture();
        *(array_element::<4>(this.add(TEXTURES_UNIT_SAMPLER), unit as isize)).cast::<u32>() =
            0i32 as u32;
    }
}

// Textures::UpdateRegion
pub(crate) unsafe extern "C" fn textures_update_region(
    this: Ptr,
    tex_ref: Ptr,
    level: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    format: u32,
    type_value: u32,
    data: Ptr,
) {
    unsafe {
        ffi::textures_ensure_in_vram_2(this, tex_ref);
        resources::texture_sub_image2_d(
            *((view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*tex_ref.add(TEXTURE_REF_ID).cast::<i32>() as u64))
            .add(TEXTURE_GL_TEXTURE_ID))
            .cast::<u32>(),
            level,
            x,
            y,
            width,
            height,
            format,
            type_value,
            data,
        );
    }
}

// Textures::ClearUnits
pub(crate) unsafe extern "C" fn textures_clear_units(this: Ptr, units: Ptr) {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        {
            let range1: Ptr = units;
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
                    let unit: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        if (((unit >= 0i32) && (unit < (32u32 as i32)))
                            && (*(array_element::<4>(
                                this.add(TEXTURES_BOUND_TEXTURE),
                                unit as isize,
                            ))
                            .cast::<u32>()
                                != 4294967295u32))
                            && !(*(array_element::<1>(
                                this.add(TEXTURES_PINNED_UNIT),
                                unit as isize,
                            ))
                            .cast::<bool>())
                        {
                            // As the GL 3.2 code did (InvalidateBindCache): only a 2D or cube
                            // texture leaves its unit. Array and 3D textures stay bound across
                            // programs and some draws sample them there: grass (detail objects)
                            // runs inside its object's draw and reads the light probe volume
                            // (tex16), reflection captures (tex19) and detail arrays (tex6/7)
                            // that the object bound. glBindTextureUnit(unit, 0) emptied every
                            // target: the distant grass band went dark (render_compare)
                            let t: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(
                                *(array_element::<4>(
                                    this.add(TEXTURES_BOUND_TEXTURE),
                                    unit as isize,
                                ))
                                .cast::<u32>() as u64,
                            );
                            let target: u32 = if *t.add(TEXTURE_CUBE_MAP).cast::<bool>() {
                                34067i32 as u32
                            } else {
                                *t.add(TEXTURE_TEX_TARGET).cast::<u32>()
                            };
                            if (target == (3553i32 as u32)) || (target == (34067i32 as u32)) {
                                *(array_element::<4>(
                                    array_element::<28>(
                                        this.add(TEXTURES_UNIT_TEXTURE),
                                        unit as isize,
                                    ),
                                    ffi::textures_kind_of(target) as isize,
                                ))
                                .cast::<u32>() = 0i32 as u32;
                            }
                            if ((target == (3553i32 as u32)) || (target == (34067i32 as u32)))
                                && !ffi::use_vulkan()
                            {
                                gl(|gl| gl.ActiveTexture(33984i32.wrapping_add(unit) as u32));
                                gl(|gl| gl.BindTexture(target, 0i32 as u32));
                                gl(|gl| {
                                    gl.ActiveTexture(33984i32.wrapping_add(
                                        *this.add(TEXTURES_ACTIVE_TEXTURE).cast::<i32>(),
                                    ) as u32)
                                });
                            }
                            *(array_element::<4>(
                                this.add(TEXTURES_BOUND_TEXTURE),
                                unit as isize,
                            ))
                            .cast::<u32>() = 4294967295u32;
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

// Textures::PinUnit
pub(crate) unsafe extern "C" fn textures_pin_unit(this: Ptr, unit: i32, pinned: bool) {
    unsafe {
        if (unit >= 0i32) && (unit < (32u32 as i32)) {
            *(array_element::<1>(this.add(TEXTURES_PINNED_UNIT), unit as isize)).cast::<bool>() =
                pinned;
        }
    }
}

// Textures::bindBlankTexture
pub(crate) unsafe extern "C" fn textures_bind_blank_texture(this: Ptr, which_unit: i32) {
    unsafe {
        if !(ffi::asset_ref_valid(this.add(TEXTURES_BLANK_TEXTURE_REF))) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(TEXTURES_BLANK_TEXTURE_REF),
                    tmp_2.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"Data/Textures/diffuse.tga"));
                            }),
                            PX_SRGB,
                            0i32 as u32,
                        );
                    }),
                );
            }
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::textures_bind_texture(
                this,
                tmp_3.create(|dst| {
                    ffi::texture_asset_get_texture_ref(
                        dst,
                        ffi::asset_ref_get(this.add(TEXTURES_BLANK_TEXTURE_REF)),
                    );
                }),
                which_unit,
            );
        }
    }
}

// Textures::bindBlankNormalTexture
pub(crate) unsafe extern "C" fn textures_bind_blank_normal_texture(this: Ptr, which_unit: i32) {
    unsafe {
        if !(ffi::asset_ref_valid(this.add(TEXTURES_BLANK_NORMAL_TEXTURE_REF))) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(TEXTURES_BLANK_NORMAL_TEXTURE_REF),
                    tmp_2.create(|dst| {
                        ffi::asset_manager_load_sync_2(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    c_text(c"Data/Textures/diffusebump.tga"),
                                );
                            }),
                        );
                    }),
                );
            }
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::textures_bind_texture(
                this,
                tmp_3.create(|dst| {
                    ffi::texture_asset_get_texture_ref(
                        dst,
                        ffi::asset_ref_get(this.add(TEXTURES_BLANK_NORMAL_TEXTURE_REF)),
                    );
                }),
                which_unit,
            );
        }
    }
}

// Textures::GetBlankTextureRef
pub(crate) unsafe extern "C" fn textures_get_blank_texture_ref(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if !(ffi::asset_ref_valid(this.add(TEXTURES_BLANK_TEXTURE_REF))) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(TEXTURES_BLANK_TEXTURE_REF),
                    tmp_2.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"Data/Textures/diffuse.tga"));
                            }),
                            PX_SRGB,
                            0i32 as u32,
                        );
                    }),
                );
            }
        }
        ffi::texture_asset_get_texture_ref(
            output,
            ffi::asset_ref_get(this.add(TEXTURES_BLANK_TEXTURE_REF)),
        );
        output
    }
}

// Textures::IsRenderable
pub(crate) unsafe extern "C" fn textures_is_renderable(this: Ptr, texture: Ptr) -> bool {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let mut ret: bool = true;
        if ffi::texture_ref_valid(texture) {
            let t: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*texture.add(TEXTURE_REF_ID).cast::<i32>() as u64);
            if view::elements::<96>(t.add(TEXTURE_SUB_TEXTURES)).len() != (1i32 as u64) {
                ret = false;
            } else {
                let td: Ptr = *((view::elements::<96>(t.add(TEXTURE_SUB_TEXTURES))
                    .get(0i32 as u64))
                .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>();
                if td != NULL {
                    ret = false;
                }
            }
        } else {
            ffi::display_error(
                c_text(c"Error"),
                c_text(c"Checking if an invalid texture is renderable"),
            );
            ret = false;
        }
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        ret
    }
}

// Textures::IsCompressed
pub(crate) unsafe extern "C" fn textures_is_compressed(this: Ptr, texture: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::textures_is_compressed(
                this,
                tmp.create(|dst| {
                    ffi::texture_asset_get_texture_ref(dst, ffi::asset_ref_get(texture));
                }),
            )
        }
    }
}

// Textures::IsCompressed
pub(crate) unsafe extern "C" fn textures_is_compressed_2(this: Ptr, texture: Ptr) -> bool {
    unsafe {
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        let mut ret: bool = false;
        if ffi::texture_ref_valid(texture) {
            let t: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES))
                .get(*texture.add(TEXTURE_REF_ID).cast::<i32>() as u64);
            if view::elements::<96>(t.add(TEXTURE_SUB_TEXTURES)).is_empty() {
                ret = false;
            } else {
                let td: Ptr = *((view::elements::<96>(t.add(TEXTURE_SUB_TEXTURES))
                    .get(0i32 as u64))
                .add(SUB_TEXTURE_TEXTURE_DATA))
                .cast::<Ptr>();
                if td == NULL {
                    ret = false;
                } else {
                    {};
                    ret = ffi::texture_data_is_compressed(td);
                }
            }
        } else {
            ffi::display_error(
                c_text(c"Error"),
                c_text(c"Checking if an invalid texture is compressed"),
            );
            ret = false;
        }
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
        ret
    }
}

// Textures::ReloadAsCompressed
pub(crate) unsafe extern "C" fn textures_reload_as_compressed(this: Ptr, texref: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::textures_reload_as_compressed(
                this,
                tmp.create(|dst| {
                    ffi::texture_asset_get_texture_ref(dst, ffi::asset_ref_get(texref));
                }),
            )
        }
    }
}

// Textures::ReloadAsCompressed
pub(crate) unsafe extern "C" fn textures_reload_as_compressed_2(this: Ptr, texref: Ptr) -> bool {
    unsafe {
        if !ffi::texture_ref_valid(texref) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 3032)
                    .bytes(b"Failed assert \x22texref.valid()\x22")
                    .newline();
            }
        }
        let texture: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES))
            .get(*texref.add(TEXTURE_REF_ID).cast::<i32>() as u64);
        if !(view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES)).len() == (1i32 as u64)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 3036)
                    .bytes(b"Failed assert \x22texture.sub_textures.size() == 1\x22")
                    .newline();
            }
        }
        if !(!(ffi::texture_data_is_compressed(
            *((view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                .add(SUB_TEXTURE_TEXTURE_DATA))
            .cast::<Ptr>(),
        ))) {
            {
                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 3037)
                    .bytes(b"Failed assert \x22!texture.sub_textures[0].texture_data->IsCompressed()\x22")
                    .newline();
            }
        }
        let new_name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let new_name = new_name_storage.create(|dst| {
            ffi::std_add_3(
                dst,
                (view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                    .add(SUB_TEXTURE_TEXTURE_NAME),
                c_text(c"_converted.dds"),
            );
        });
        let new_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let new_path = {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            new_path_storage.create(|dst| {
                ffi::assemble_path(
                    dst,
                    tmp_4.create(|dst| {
                        ffi::get_write_path(
                            dst,
                            (view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES))
                                .get(0i32 as u64))
                            .add(SUB_TEXTURE_MODSOURCE),
                        );
                    }),
                    new_name,
                );
            })
        };
        {
            crate::logging::Line::new(INFO, b"__", b"textures.cpp", 3041)
                .bytes(b"Compressing texture ")
                .text(
                    (view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                        .add(SUB_TEXTURE_TEXTURE_NAME),
                )
                .bytes(b" saving to ")
                .text(new_path)
                .newline();
        }
        ffi::create_parent_dirs(view::characters(new_path).first);
        {
            let range1: Ptr = texture.add(TEXTURE_SUB_TEXTURES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<96>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<96>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let sub_texture: Ptr = view::cursor(begin1);
                    {
                        let tex_data: Ptr =
                            *sub_texture.add(SUB_TEXTURE_TEXTURE_DATA).cast::<Ptr>();
                        if !(tex_data != NULL) {
                            {
                                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 3047)
                                    .bytes(b"Failed assert \x22tex_data != NULL\x22")
                                    .newline();
                            }
                        }
                        if !ffi::texture_data_has_mipmaps(tex_data) {
                            ffi::texture_data_generate_mipmaps(tex_data);
                        }
                        if !ffi::texture_data_has_mipmaps(tex_data) {
                            {
                                crate::logging::Line::new(FATAL, b"__", b"textures.cpp", 3051)
                                    .bytes(b"Failed assert \x22tex_data->HasMipmaps()\x22")
                                    .newline();
                            }
                        }
                        ffi::texture_data_convert_dxt(tex_data, PIXEL_FMT_DXT5, FAST);
                    }
                }
                view::advance_cursor(begin1, 96);
            }
        }
        ffi::texture_data_save_dds(
            *((view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                .add(SUB_TEXTURE_TEXTURE_DATA))
            .cast::<Ptr>(),
            view::characters(new_path).first,
        );
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        let modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let modsource = modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        if ffi::find_image_path_2(
            view::characters(new_name).first,
            abs_path,
            2048i32,
            (K_WRITE_DIR as i32) | (K_MOD_WRITE_DIRS as i32),
            true,
            NULL,
            true,
            true,
            modsource,
        ) == 1i32.wrapping_neg()
        {
            {
                crate::logging::Line::new(ERROR, b"__", b"textures.cpp", 3060)
                    .bytes(b"Texture not found after writing it")
                    .newline();
            }
            return false;
        }
        ffi::textures_remove_texture_from_vram(this, *texref.add(TEXTURE_REF_ID).cast::<i32>());
        ffi::basic_string_assign(
            (view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                .add(SUB_TEXTURE_LOAD_NAME),
            abs_path,
        );
        ffi::mod_id_assign(
            (view::elements::<96>(texture.add(TEXTURE_SUB_TEXTURES)).get(0i32 as u64))
                .add(SUB_TEXTURE_MODSOURCE),
            modsource,
        );
        true
    }
}

// Textures::ResetVRAM
pub(crate) unsafe extern "C" fn textures_reset_vram(this: Ptr) {
    unsafe {
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() {
                {
                    ffi::textures_remove_texture_from_vram(this, i as i32);
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// Textures::RemoveTextureFromVRAM
pub(crate) unsafe extern "C" fn textures_remove_texture_from_vram(this: Ptr, which: i32) {
    unsafe {
        // Overgrowth Online (GL 4.6 stage 2.5): its mip views (they keep its storage)
        // and the render targets made with its name (GL gives the name out again)
        {
            let range1: Ptr = this.add(TEXTURES_MIP_VIEWS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<20>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<20>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let v: Ptr = view::cursor(begin1);
                    {
                        if (*v.add(MIP_VIEW_PARENT).cast::<u32>() == (which as u32))
                            && ((*v.add(MIP_VIEW_VIEW).add(TEXTURE_REF_ID).cast::<i32>() as u32)
                                != (which as u32))
                        {
                            ffi::textures_remove_texture_from_vram(
                                this,
                                *v.add(MIP_VIEW_VIEW).add(TEXTURE_REF_ID).cast::<i32>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 20);
            }
        }
        if (*((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64))
            .add(TEXTURE_GL_TEXTURE_ID))
        .cast::<u32>()
            != 4294967294u32)
            && (*((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64))
                .add(TEXTURE_GL_TEXTURE_ID))
            .cast::<u32>()
                != 4294967295u32)
        {
            ffi::graphics_forget_render_targets(
                ffi::graphics_instance(),
                *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64))
                    .add(TEXTURE_GL_TEXTURE_ID))
                .cast::<u32>(),
            );
            if resources::is_texture(
                *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64))
                    .add(TEXTURE_GL_TEXTURE_ID))
                .cast::<u32>(),
            ) != 0u8
            {
                resources::delete_textures(
                    1i32,
                    (view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64))
                        .add(TEXTURE_GL_TEXTURE_ID),
                );
            }
            *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64))
                .add(TEXTURE_GL_TEXTURE_ID))
            .cast::<u32>() = 4294967294u32;
        }
        if (*((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64))
            .add(TEXTURE_GL_BUFFER_ID))
        .cast::<u32>()
            != 4294967294u32)
            && (*((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64))
                .add(TEXTURE_GL_BUFFER_ID))
            .cast::<u32>()
                != 4294967295u32)
        {
            if resources::is_buffer(
                *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64))
                    .add(TEXTURE_GL_BUFFER_ID))
                .cast::<u32>(),
            ) != 0u8
            {
                resources::delete_buffers(
                    1i32,
                    (view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64))
                        .add(TEXTURE_GL_BUFFER_ID),
                );
            }
            *((view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(which as u64))
                .add(TEXTURE_GL_BUFFER_ID))
            .cast::<u32>() = 4294967294u32;
        }
    }
}

// Textures::ConvertToDXT5IfNeeded
pub(crate) unsafe extern "C" fn textures_convert_to_dxt5_if_needed(
    this: Ptr,
    texture: Ptr,
    mut modsource: i32,
) {
    let modsource = (&raw mut modsource).cast::<u8>();
    unsafe {
        {
            match ffi::texture_data_get_gl_internal_format(
                *texture.add(SUB_TEXTURE_TEXTURE_DATA).cast::<Ptr>(),
            ) {
                key if key == (33776i32 as u32)
                    || key == (33777i32 as u32)
                    || key == (33778i32 as u32)
                    || key == (35916i32 as u32)
                    || key == (35917i32 as u32)
                    || key == (35918i32 as u32) =>
                {
                    let dst_path_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let dst_path = {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        dst_path_storage.create(|dst| {
                            ffi::assemble_path(
                                dst,
                                tmp.create(|dst| {
                                    ffi::get_write_path(dst, modsource);
                                }),
                                tmp_3.create(|dst| {
                                    ffi::sanitize_path(
                                        dst,
                                        tmp_2.create(|dst| {
                                            ffi::std_add_2(
                                                dst,
                                                texture.add(SUB_TEXTURE_TEXTURE_NAME),
                                                this.add(TEXTURES_CONVERT_FILE_TYPE),
                                            );
                                        }),
                                    );
                                }),
                            );
                        })
                    };
                    ffi::texture_data_convert_dxt(
                        *texture.add(SUB_TEXTURE_TEXTURE_DATA).cast::<Ptr>(),
                        PIXEL_FMT_DXT5,
                        NICE,
                    );
                    ffi::create_parent_dirs_2(dst_path);
                    ffi::texture_data_save_dds(
                        *texture.add(SUB_TEXTURE_TEXTURE_DATA).cast::<Ptr>(),
                        view::characters(dst_path).first,
                    );
                    {
                        crate::logging::Line::new(WARNING, b"__", b"textures.cpp", 3131)
                            .text(texture.add(SUB_TEXTURE_TEXTURE_NAME))
                            .bytes(b" is not a DXT5 file, and will be converted")
                            .newline();
                    }
                }
                _ => {}
            }
        }
    }
}

// Textures::~Textures
pub(crate) unsafe extern "C" fn destroy_textures_textures(this: Ptr) {
    #[cfg(unix)]
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"textures.cpp", 3137)
                .bytes(b"Waiting for process pool tasks to complete...")
                .newline();
        }
        ffi::process_pool_clear_queued_tasks(*this.add(TEXTURES_PROCESS_POOL).cast::<Ptr>());
        ffi::process_pool_wait_for_tasks_to_complete(
            *this.add(TEXTURES_PROCESS_POOL).cast::<Ptr>(),
        );
        ffi::delete_process_pool(*this.add(TEXTURES_PROCESS_POOL).cast::<Ptr>());
    }
}

// Textures::SetSceneLodBias
pub(crate) unsafe extern "C" fn textures_set_scene_lod_bias(this: Ptr, bias: f32) {
    unsafe {
        if bias == *this.add(TEXTURES_SCENE_LOD_BIAS).cast::<f32>() {
            return;
        }
        ffi::mutex_lock(this.add(TEXTURES_TEXTURE_MUTEX));
        if (bias != 0.0f32) && (bias != *this.add(TEXTURES_SCENE_SAMPLERS_BIAS).cast::<f32>()) {
            {
                let range2: Ptr = this.add(TEXTURES_TEXTURES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<184>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<184>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let tex: Ptr = view::cursor(begin2);
                        {
                            *tex.add(TEXTURE_GL_SAMPLER_SCENE).cast::<u32>() = 0i32 as u32;
                        }
                    }
                    view::advance_cursor(begin2, 184);
                }
            }
            *this.add(TEXTURES_SCENE_SAMPLERS_BIAS).cast::<f32>() = bias;
        }
        *this.add(TEXTURES_SCENE_LOD_BIAS).cast::<f32>() = bias;
        // What's bound now samples the new way too (the rest as it's bound)
        {
            let mut unit: u32 = 0i32 as u32;
            while unit < 32u32 {
                {
                    if *(array_element::<4>(this.add(TEXTURES_BOUND_TEXTURE), unit as isize))
                        .cast::<u32>()
                        != 4294967295u32
                    {
                        ffi::textures_rebind_texture(this, unit as i32);
                    }
                }
                unit = unit.wrapping_add(1u32);
            }
        }
        ffi::mutex_unlock(this.add(TEXTURES_TEXTURE_MUTEX));
    }
}

// Textures::ApplyAnisotropy
pub(crate) unsafe extern "C" fn textures_apply_anisotropy(this: Ptr) {
    unsafe {
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<184>(this.add(TEXTURES_TEXTURES)).len() {
                'body_1: {
                    let tex: Ptr = view::elements::<184>(this.add(TEXTURES_TEXTURES)).get(i as u64);
                    if ((((*tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() == (0i32 as u32))
                        || (*tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() == 4294967294u32))
                        || (*tex.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() == 4294967295u32))
                        || (*tex.add(TEXTURE_TEX_TARGET).cast::<u32>() == (35882i32 as u32)))
                        || (*tex.add(TEXTURE_TEX_TARGET).cast::<u32>() == (37120i32 as u32))
                    {
                        break 'body_1;
                    }
                    ffi::textures_set_samplingf(
                        this,
                        tex,
                        34046i32 as u32,
                        ffi::graphics_config_anisotropy(
                            ffi::graphics_instance().add(GRAPHICS_CONFIG),
                        ),
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// Replace the entire buffer in one call. No map, discard or staged subrange
// upload is needed. Earlier draws retain their original backing allocation.
pub(crate) unsafe fn textures_update_buffer_texture(
    this: Ptr,
    texture_ref: Ptr,
    size: u64,
    data: Ptr,
) {
    let _zone = crate::graphics::frame_timers::zone(c"updateBufferTexture");
    if size == 0 || size > i32::MAX as u64 || data.is_null() {
        return;
    }
    unsafe {
        if !ffi::texture_ref_valid(texture_ref) {
            return;
        }
        let id = *texture_ref.add(TEXTURE_REF_ID).cast::<i32>();
        let entries = view::elements::<184>(this.add(TEXTURES_TEXTURES));
        if id as u64 >= entries.len() {
            return;
        }
        let texture = entries.get(id as u64);
        let Some(buffer) =
            std::num::NonZeroU32::new(*texture.add(TEXTURE_GL_BUFFER_ID).cast::<u32>())
        else {
            return;
        };
        if *texture.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>() == 0
            || *texture.add(TEXTURE_TEX_TARGET).cast::<u32>() != super::drivers::api::TEXTURE_BUFFER
        {
            crate::logging::Line::new(FATAL, b"__", b"textures.rs", line!() as i32)
                .bytes(b"Expected a live texture buffer")
                .newline();
            return;
        }
        if ffi::use_vulkan() {
            ffi::vkgl_named_buffer_data(
                buffer.get(),
                size as i64,
                data,
                super::drivers::api::DYNAMIC_DRAW,
            );
        } else {
            gl(|gl| {
                gl.BindBuffer(super::drivers::api::TEXTURE_BUFFER, buffer.get());
                gl.BufferData(
                    super::drivers::api::TEXTURE_BUFFER,
                    size as isize,
                    data.cast(),
                    super::drivers::api::DYNAMIC_DRAW,
                );
            });
        }
        *texture.add(TEXTURE_SIZE).cast::<u32>() = size as u32;
    }
}

// Floating-point equality matters here. Signed zero does not change a
// sampler and a NaN must never match an existing cache entry.
unsafe fn sampler_state_equal(a: Ptr, b: Ptr) -> bool {
    unsafe {
        a.cast::<[i32; 7]>().read() == b.cast::<[i32; 7]>().read()
            && [SAMPLER_STATE_LOD_BIAS, SAMPLER_STATE_MAX_ANISOTROPY]
                .into_iter()
                .all(|offset| {
                    a.add(offset).cast::<f32>().read() == b.add(offset).cast::<f32>().read()
                })
    }
}

#[cfg(test)]
mod sampler_tests {
    #[test]
    fn every_sampler_field_participates_in_the_cache_key() {
        let mut a = [0u32; 9];
        let mut b = a;
        let same = |a: &[u32; 9], b: &[u32; 9]| unsafe {
            super::sampler_state_equal(a.as_ptr().cast_mut().cast(), b.as_ptr().cast_mut().cast())
        };
        for i in 0..b.len() {
            b[i] = 1;
            assert!(!same(&a, &b));
            b[i] = 0;
        }
        b[7] = (-0.0f32).to_bits();
        assert!(same(&a, &b));
        a[8] = f32::NAN.to_bits();
        assert!(!same(&a, &a));
    }
}
