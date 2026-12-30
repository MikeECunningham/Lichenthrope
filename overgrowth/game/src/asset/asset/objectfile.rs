//! Asset/Asset/objectfile from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: objectfile.cpp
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
#[path = "bindings/objectfile.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, view};

const OBJECT_FILE_SUB_ERROR: usize = 816;
const DRAW_RANGE: usize = 820;

pub(crate) unsafe fn draw_range(file: Ptr) -> [f32; 2] {
    unsafe { file.add(DRAW_RANGE).cast::<[f32; 2]>().read() }
}
const OBJECT_FILE_MODSOURCE: usize = 760;
const OBJECT_FILE_MODEL_NAME: usize = 56;
const OBJECT_FILE_COLOR_MAP: usize = 88;
const OBJECT_FILE_NORMAL_MAP: usize = 120;
const OBJECT_FILE_SHADER_NAME: usize = 184;
const OBJECT_FILE_MATERIAL_PATH: usize = 312;
const OBJECT_FILE_WEIGHT_MAP: usize = 344;
const OBJECT_FILE_GROUND_OFFSET: usize = 744;
const OBJECT_FILE_PALETTE_MAP_PATH: usize = 376;
const OBJECT_FILE_PALETTE_LABEL: usize = 408;
const OBJECT_FILE_M_DETAIL_COLOR_MAPS: usize = 568;
const OBJECT_FILE_M_DETAIL_NORMAL_MAPS: usize = 592;
const OBJECT_FILE_M_DETAIL_MAP_SCALE: usize = 640;
const OBJECT_FILE_M_DETAIL_MATERIALS: usize = 616;
const OBJECT_FILE_M_DETAIL_OBJECT_LAYERS: usize = 664;
const OBJECT_FILE_TRANSPARENT: usize = 736;
const OBJECT_FILE_BUSH_COLLISION: usize = 742;
const OBJECT_FILE_NO_COLLISION: usize = 740;
const OBJECT_FILE_TERRAIN_FIXED: usize = 738;
const OBJECT_FILE_DOUBLE_SIDED: usize = 737;
const OBJECT_FILE_CLAMP_TEXTURE: usize = 741;
const OBJECT_FILE_DYNAMIC: usize = 739;
const OBJECT_FILE_LABEL: usize = 280;
const OBJECT_FILE_COLOR_TINT: usize = 748;
const OBJECT_FILE_AVG_COLOR: usize = 688;
const OBJECT_FILE_AVG_COLOR_SRGB: usize = 712;
const OBJECT_FILE_TRANSLUCENCY_MAP: usize = 152;
const OBJECT_FILE_WIND_MAP: usize = 216;
const OBJECT_FILE_SHARPNESS_MAP: usize = 248;
const OBJECT_FILE_COLOR_MAP_TEXTURE: usize = 768;
const OBJECT_FILE_NORMAL_MAP_TEXTURE: usize = 784;
const OBJECT_FILE_TRANSLUCENCY_MAP_TEXTURE: usize = 800;
const ASSET_PATH: usize = 16;
const SHADERS_SHADER_DIR_PATH: usize = 56;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const K_ABS_PATH: u32 = 8u32;
const PM_RED: u32 = 0u32;
const PM_GREEN: u32 = 1u32;
const PM_BLUE: u32 = 2u32;
const PM_ALPHA: u32 = 3u32;
const PM_OTHER: u32 = 4u32;
const INFO: u32 = 4u32;
const PX_SRGB: u32 = 1u32;
const VERTEX: u32 = 0u32;
const FRAGMENT: u32 = 1u32;

// ObjectFile::ObjectFile
pub(crate) unsafe extern "C" fn initialize_object_file_object_file(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(OBJECT_FILE_SUB_ERROR).cast::<i32>() = 0i32;
        this.add(DRAW_RANGE).cast::<[f32; 2]>().write([0.; 2]);
    }
}

// ObjectFile::Load
pub(crate) unsafe extern "C" fn object_file_load(
    this: Ptr,
    rel_path: Ptr,
    _load_flags: u32,
) -> i32 {
    unsafe {
        *this.add(OBJECT_FILE_SUB_ERROR).cast::<i32>() = 0i32;
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        let modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let modsource = modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        if ffi::find_file_path(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            ((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_ABS_PATH as i32),
            true,
            NULL,
            modsource,
        ) == 1i32.wrapping_neg()
        {
            return 2i32;
        } else {
            ffi::mod_id_assign(this.add(OBJECT_FILE_MODSOURCE), modsource);
            {
                let tmp = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
                ffi::ti_xml_document_assign(
                    doc,
                    tmp.create(|dst| {
                        ffi::init_ti_xml_document_2(dst, abs_path);
                    }),
                );
            }
        }
        ffi::ti_xml_document_load_file(doc);
        if ffi::ti_xml_document_error(doc) {
            return 6i32;
        }
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Object/Model"),
            this.add(OBJECT_FILE_MODEL_NAME),
        )) {
            *this.add(OBJECT_FILE_SUB_ERROR).cast::<i32>() = 1i32;
            return 10i32;
        }
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Object/ColorMap"),
            this.add(OBJECT_FILE_COLOR_MAP),
        )) {
            *this.add(OBJECT_FILE_SUB_ERROR).cast::<i32>() = 2i32;
            return 10i32;
        }
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Object/NormalMap"),
            this.add(OBJECT_FILE_NORMAL_MAP),
        )) {
            *this.add(OBJECT_FILE_SUB_ERROR).cast::<i32>() = 3i32;
            return 10i32;
        }
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Object/ShaderName"),
            this.add(OBJECT_FILE_SHADER_NAME),
        )) {
            *this.add(OBJECT_FILE_SUB_ERROR).cast::<i32>() = 4i32;
            return 10i32;
        }
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Object/MaterialPath"),
            this.add(OBJECT_FILE_MATERIAL_PATH),
        )) {
            ffi::basic_string_assign(
                this.add(OBJECT_FILE_MATERIAL_PATH),
                c_text(c"Data/Materials/default.xml"),
            );
        }
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Object/WeightMap"),
            this.add(OBJECT_FILE_WEIGHT_MAP),
        )) {}
        if !(ffi::xml_helper_get_node_value_2(
            doc,
            c_text(c"Object/GroundOffset"),
            this.add(OBJECT_FILE_GROUND_OFFSET),
        )) {
            *this.add(OBJECT_FILE_GROUND_OFFSET).cast::<f32>() = 0.0f32;
        }
        let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
        let h_doc = h_doc_storage.create(|dst| {
            ffi::init_ti_xml_handle(dst, doc);
        });
        let palette_map_element: Ptr = {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp_3.create(|dst| {
                ffi::ti_xml_handle_first_child_element(
                    dst,
                    tmp_2.create(|dst| {
                        ffi::ti_xml_handle_first_child_element(dst, h_doc, c_text(c"Object"));
                    }),
                    c_text(c"PaletteMap"),
                );
            }))
        };
        if !palette_map_element.is_null() {
            ffi::basic_string_assign(
                this.add(OBJECT_FILE_PALETTE_MAP_PATH),
                ffi::ti_xml_element_get_text(palette_map_element),
            );
            ffi::load_attrib_into_string(
                palette_map_element,
                c_text(c"label_red"),
                array_element::<32>(this.add(OBJECT_FILE_PALETTE_LABEL), PM_RED as isize),
            );
            ffi::load_attrib_into_string(
                palette_map_element,
                c_text(c"label_green"),
                array_element::<32>(this.add(OBJECT_FILE_PALETTE_LABEL), PM_GREEN as isize),
            );
            ffi::load_attrib_into_string(
                palette_map_element,
                c_text(c"label_blue"),
                array_element::<32>(this.add(OBJECT_FILE_PALETTE_LABEL), PM_BLUE as isize),
            );
            ffi::load_attrib_into_string(
                palette_map_element,
                c_text(c"label_alpha"),
                array_element::<32>(this.add(OBJECT_FILE_PALETTE_LABEL), PM_ALPHA as isize),
            );
            ffi::load_attrib_into_string(
                palette_map_element,
                c_text(c"label_other"),
                array_element::<32>(this.add(OBJECT_FILE_PALETTE_LABEL), PM_OTHER as isize),
            );
        }
        let mut detail_map_element: Ptr = {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp_6.create(|dst| {
                ffi::ti_xml_handle_first_child_element(
                    dst,
                    tmp_5.create(|dst| {
                        ffi::ti_xml_handle_first_child_element(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::ti_xml_handle_first_child_element(
                                    dst,
                                    h_doc,
                                    c_text(c"Object"),
                                );
                            }),
                            c_text(c"DetailMaps"),
                        );
                    }),
                    c_text(c"DetailMap"),
                );
            }))
        };
        // All four channels share one weight map. Check the optional legacy
        // layers before committing any slices. The base maps and collision
        // material still describe a complete object if a pack is absent.
        let shader = this.add(OBJECT_FILE_SHADER_NAME);
        let legacy = matches!(
            crate::text::bytes(shader),
            b"detailmap4" | b"detailmap4tangent"
        );
        let mut layers = [None; 4];
        'collect: for slot in &mut layers {
            if detail_map_element.is_null() {
                break;
            }
            let color = ffi::ti_xml_element_attribute(detail_map_element, c_text(c"colorpath"));
            let normal = ffi::ti_xml_element_attribute(detail_map_element, c_text(c"normalpath"));
            for path in [color, normal] {
                let image = (!path.is_null()).then(|| std::ffi::CStr::from_ptr(path.cast()));
                if legacy && !image.is_some_and(crate::internal::filesystem::image_available) {
                    eprintln!(
                        "Missing detail texture {} in {}. Using base maps.",
                        image.unwrap_or(c"(unspecified)").to_string_lossy(),
                        String::from_utf8_lossy(crate::text::bytes(rel_path)),
                    );
                    ffi::basic_string_assign(shader, c_text(c"envobject #TANGENT"));
                    layers.fill(None);
                    break 'collect;
                }
                if image.is_none() {
                    this.add(OBJECT_FILE_SUB_ERROR).cast::<i32>().write(5);
                    return 10;
                }
            }
            *slot = Some((detail_map_element, color, normal));
            detail_map_element =
                crate::xml::nodes::sibling(detail_map_element, c_text(c"DetailMap"));
        }
        for (detail_map_element, color, normal) in layers.into_iter().flatten() {
            for (offset, source) in [
                (OBJECT_FILE_M_DETAIL_COLOR_MAPS, color),
                (OBJECT_FILE_M_DETAIL_NORMAL_MAPS, normal),
            ] {
                let text = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back(
                    this.add(offset),
                    text.create(|dst| ffi::init_basic_string(dst, source)),
                );
            }
            let material: Ptr =
                ffi::ti_xml_element_attribute(detail_map_element, c_text(c"materialpath"));
            {
                let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_push_back_2(
                    this.add(OBJECT_FILE_M_DETAIL_MAP_SCALE),
                    tmp_9.put(1.0f32),
                );
            }
            ffi::ti_xml_element_query_float_attribute(
                detail_map_element,
                c_text(c"scale"),
                view::elements::<4>(this.add(OBJECT_FILE_M_DETAIL_MAP_SCALE)).back(),
            );
            if !material.is_null() {
                {
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::vector_push_back(
                        this.add(OBJECT_FILE_M_DETAIL_MATERIALS),
                        tmp_10.create(|dst| {
                            ffi::init_basic_string(dst, material);
                        }),
                    );
                }
            } else {
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::vector_push_back(
                        this.add(OBJECT_FILE_M_DETAIL_MATERIALS),
                        tmp_11.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Data/Materials/default.xml"));
                        }),
                    );
                }
            }
        }
        let mut detail_object_element: Ptr = {
            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp_14.create(|dst| {
                ffi::ti_xml_handle_first_child_element(
                    dst,
                    tmp_13.create(|dst| {
                        ffi::ti_xml_handle_first_child_element(
                            dst,
                            tmp_12.create(|dst| {
                                ffi::ti_xml_handle_first_child_element(
                                    dst,
                                    h_doc,
                                    c_text(c"Object"),
                                );
                            }),
                            c_text(c"DetailObjects"),
                        );
                    }),
                    c_text(c"DetailObject"),
                );
            }))
        };
        while !detail_object_element.is_null() {
            {
                let tmp_15 =
                    std::pin::pin!(Storage::<112>::new(Some(ffi::drop_detail_object_layer)));
                ffi::vector_push_back_3(
                    this.add(OBJECT_FILE_M_DETAIL_OBJECT_LAYERS),
                    tmp_15.create(|dst| {
                        ffi::read_detail_object_layer_xml(dst, detail_object_element);
                    }),
                );
            }
            detail_object_element = ffi::ti_xml_node_next_sibling_element(detail_object_element);
        }
        *this.add(OBJECT_FILE_TRANSPARENT).cast::<bool>() = false;
        *this.add(OBJECT_FILE_BUSH_COLLISION).cast::<bool>() = false;
        *this.add(OBJECT_FILE_NO_COLLISION).cast::<bool>() = false;
        *this.add(OBJECT_FILE_TERRAIN_FIXED).cast::<bool>() = false;
        *this.add(OBJECT_FILE_DOUBLE_SIDED).cast::<bool>() = false;
        *this.add(OBJECT_FILE_CLAMP_TEXTURE).cast::<bool>() = false;
        *this.add(OBJECT_FILE_DYNAMIC).cast::<bool>() = false;
        let flags: Ptr = {
            let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp_17.create(|dst| {
                ffi::ti_xml_handle_first_child_element(
                    dst,
                    tmp_16.create(|dst| {
                        ffi::ti_xml_handle_first_child_element(dst, h_doc, c_text(c"Object"));
                    }),
                    c_text(c"flags"),
                );
            }))
        };
        if !flags.is_null() {
            let mut tf: Ptr = NULL;
            tf = ffi::ti_xml_element_attribute(flags, c_text(c"transparent"));
            if !tf.is_null() && (ffi::strcmp(tf, c_text(c"true")) == 0i32) {
                *this.add(OBJECT_FILE_TRANSPARENT).cast::<bool>() = true;
            }
            tf = ffi::ti_xml_element_attribute(flags, c_text(c"no_collision"));
            if !tf.is_null() && (ffi::strcmp(tf, c_text(c"true")) == 0i32) {
                *this.add(OBJECT_FILE_NO_COLLISION).cast::<bool>() = true;
            }
            tf = ffi::ti_xml_element_attribute(flags, c_text(c"clamp_texture"));
            if !tf.is_null() && (ffi::strcmp(tf, c_text(c"true")) == 0i32) {
                *this.add(OBJECT_FILE_CLAMP_TEXTURE).cast::<bool>() = true;
            }
            tf = ffi::ti_xml_element_attribute(flags, c_text(c"bush_collision"));
            if !tf.is_null() && (ffi::strcmp(tf, c_text(c"true")) == 0i32) {
                *this.add(OBJECT_FILE_BUSH_COLLISION).cast::<bool>() = true;
            }
            tf = ffi::ti_xml_element_attribute(flags, c_text(c"terrain_fixed"));
            if !tf.is_null() && (ffi::strcmp(tf, c_text(c"true")) == 0i32) {
                *this.add(OBJECT_FILE_TERRAIN_FIXED).cast::<bool>() = true;
            }
            tf = ffi::ti_xml_element_attribute(flags, c_text(c"dynamic"));
            if !tf.is_null() && (ffi::strcmp(tf, c_text(c"true")) == 0i32) {
                *this.add(OBJECT_FILE_DYNAMIC).cast::<bool>() = true;
            }
            tf = ffi::ti_xml_element_attribute(flags, c_text(c"double_sided"));
            if !tf.is_null() && (ffi::strcmp(tf, c_text(c"true")) == 0i32) {
                *this.add(OBJECT_FILE_DOUBLE_SIDED).cast::<bool>() = true;
                {
                    crate::logging::Line::new(INFO, b"__", b"objectfile.cpp", 160)
                        .text(rel_path)
                        .bytes(b" is double sided!")
                        .newline();
                }
            }
        }
        let label_elem: Ptr = {
            let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp_20.create(|dst| {
                ffi::ti_xml_handle_first_child_element(
                    dst,
                    tmp_19.create(|dst| {
                        ffi::ti_xml_handle_first_child_element(dst, h_doc, c_text(c"Object"));
                    }),
                    c_text(c"label"),
                );
            }))
        };
        if !label_elem.is_null() {
            let label_cstr: Ptr = ffi::ti_xml_element_get_text(label_elem);
            if !label_cstr.is_null() {
                ffi::basic_string_assign(
                    this.add(OBJECT_FILE_LABEL),
                    ffi::ti_xml_element_get_text(label_elem),
                );
            }
        }
        {
            let tmp_21 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_21.create(|dst| {
                (view::Components::<3>::splat(1.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_FILE_COLOR_TINT));
        }
        let limits: Ptr = {
            let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp_23.create(|dst| {
                ffi::ti_xml_handle_first_child_element(
                    dst,
                    tmp_22.create(|dst| {
                        ffi::ti_xml_handle_first_child_element(dst, h_doc, c_text(c"Object"));
                    }),
                    c_text(c"DrawRange"),
                );
            }))
        };
        let mut bounds = [0f32; 2];
        if !limits.is_null() {
            for (dst, key) in bounds.iter_mut().zip([c"near", c"far"]) {
                ffi::ti_xml_element_query_float_attribute(
                    limits,
                    c_text(key),
                    std::ptr::from_mut(dst).cast(),
                );
            }
        }
        this.add(DRAW_RANGE)
            .cast::<[f32; 2]>()
            .write(bounds.map(|v| v.max(0.)));
        let ct: Ptr = {
            let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp_23.create(|dst| {
                ffi::ti_xml_handle_first_child_element(
                    dst,
                    tmp_22.create(|dst| {
                        ffi::ti_xml_handle_first_child_element(dst, h_doc, c_text(c"Object"));
                    }),
                    c_text(c"ColorTint"),
                );
            }))
        };
        if !ct.is_null() {
            ffi::ti_xml_element_query_float_attribute(
                ct,
                c_text(c"r"),
                this.add(OBJECT_FILE_COLOR_TINT)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)),
            );
            ffi::ti_xml_element_query_float_attribute(
                ct,
                c_text(c"g"),
                this.add(OBJECT_FILE_COLOR_TINT)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)),
            );
            ffi::ti_xml_element_query_float_attribute(
                ct,
                c_text(c"b"),
                this.add(OBJECT_FILE_COLOR_TINT)
                    .wrapping_offset((2i32 as isize).wrapping_mul(4)),
            );
        }
        let ac: Ptr = {
            let tmp_24 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_25 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp_25.create(|dst| {
                ffi::ti_xml_handle_first_child_element(
                    dst,
                    tmp_24.create(|dst| {
                        ffi::ti_xml_handle_first_child_element(dst, h_doc, c_text(c"Object"));
                    }),
                    c_text(c"avg_color"),
                );
            }))
        };
        if !ac.is_null() {
            ffi::vector_resize(this.add(OBJECT_FILE_AVG_COLOR), 3i32 as u64);
            ffi::vector_resize(this.add(OBJECT_FILE_AVG_COLOR_SRGB), 3i32 as u64);
            ffi::ti_xml_element_query_int_attribute(
                ac,
                c_text(c"r"),
                view::elements::<4>(this.add(OBJECT_FILE_AVG_COLOR)).get(0i32 as u64),
            );
            ffi::ti_xml_element_query_int_attribute(
                ac,
                c_text(c"g"),
                view::elements::<4>(this.add(OBJECT_FILE_AVG_COLOR)).get(1i32 as u64),
            );
            ffi::ti_xml_element_query_int_attribute(
                ac,
                c_text(c"b"),
                view::elements::<4>(this.add(OBJECT_FILE_AVG_COLOR)).get(2i32 as u64),
            );
            *(view::elements::<4>(this.add(OBJECT_FILE_AVG_COLOR_SRGB)).get(0i32 as u64))
                .cast::<i32>() = (ffi::std_pow(
                (*(view::elements::<4>(this.add(OBJECT_FILE_AVG_COLOR)).get(0i32 as u64))
                    .cast::<i32>() as f32)
                    / 255.0f32,
                2.2_f32,
            ) * 255_f32) as i32;
            *(view::elements::<4>(this.add(OBJECT_FILE_AVG_COLOR_SRGB)).get(1i32 as u64))
                .cast::<i32>() = (ffi::std_pow(
                (*(view::elements::<4>(this.add(OBJECT_FILE_AVG_COLOR)).get(1i32 as u64))
                    .cast::<i32>() as f32)
                    / 255.0f32,
                2.2_f32,
            ) * 255_f32) as i32;
            *(view::elements::<4>(this.add(OBJECT_FILE_AVG_COLOR_SRGB)).get(2i32 as u64))
                .cast::<i32>() = (ffi::std_pow(
                (*(view::elements::<4>(this.add(OBJECT_FILE_AVG_COLOR)).get(2i32 as u64))
                    .cast::<i32>() as f32)
                    / 255.0f32,
                2.2_f32,
            ) * 255_f32) as i32;
        } else {
            {
                let tmp_26 = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_resize_2(
                    this.add(OBJECT_FILE_AVG_COLOR),
                    3i32 as u64,
                    tmp_26.put(200i32),
                );
            }
            {
                let tmp_27 = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_resize_2(
                    this.add(OBJECT_FILE_AVG_COLOR_SRGB),
                    3i32 as u64,
                    tmp_27.put(150i32),
                );
            }
        }
        ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Object/TranslucencyMap"),
            this.add(OBJECT_FILE_TRANSLUCENCY_MAP),
        );
        ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Object/WindMap"),
            this.add(OBJECT_FILE_WIND_MAP),
        );
        ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Object/SharpnessMap"),
            this.add(OBJECT_FILE_SHARPNESS_MAP),
        );
        if *this.add(OBJECT_FILE_CLAMP_TEXTURE).cast::<bool>() {
            ffi::textures_set_wrap(ffi::textures_instance(), 33071i32 as u32);
        } else {
            ffi::textures_set_wrap(ffi::textures_instance(), 10497i32 as u32);
        }
        {
            let tmp_28 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(OBJECT_FILE_COLOR_MAP_TEXTURE),
                tmp_28.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        this.add(OBJECT_FILE_COLOR_MAP),
                        PX_SRGB,
                        0i32 as u32,
                    );
                }),
            );
        }
        if (ffi::asset_ref_valid(this.add(OBJECT_FILE_COLOR_MAP_TEXTURE)) as i32) == (false as i32)
        {
            return 10i32;
        }
        {
            let tmp_29 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(OBJECT_FILE_NORMAL_MAP_TEXTURE),
                tmp_29.create(|dst| {
                    ffi::asset_manager_load_sync_2(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        this.add(OBJECT_FILE_NORMAL_MAP),
                    );
                }),
            );
        }
        if (ffi::asset_ref_valid(this.add(OBJECT_FILE_NORMAL_MAP_TEXTURE)) as i32) == (false as i32)
        {
            return 10i32;
        }
        if (view::characters(this.add(OBJECT_FILE_TRANSLUCENCY_MAP)).is_empty() as i32)
            == (false as i32)
        {
            {
                let tmp_30 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(OBJECT_FILE_TRANSLUCENCY_MAP_TEXTURE),
                    tmp_30.create(|dst| {
                        ffi::asset_manager_load_sync_2(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            this.add(OBJECT_FILE_TRANSLUCENCY_MAP),
                        );
                    }),
                );
            }
            if (ffi::asset_ref_valid(this.add(OBJECT_FILE_TRANSLUCENCY_MAP_TEXTURE)) as i32)
                == (false as i32)
            {
                return 10i32;
            }
        }
        0i32
    }
}

// ObjectFile::GetLoadErrorString
pub(crate) unsafe extern "C" fn object_file_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(OBJECT_FILE_SUB_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                1i32 => c_text(c"Model name not found. Aborting object load."),
                2i32 => c_text(c"Color map not found. Aborting object load."),
                3i32 => c_text(c"Normal map not found. Aborting object load."),
                4i32 => c_text(c"Shader name not found. Aborting object load."),
                5 => c_text(c"Detail map missing a color or normal image."),
                _ => c_text(c"Undefined error"),
            }
        }
    }
}

// ObjectFile::Unload
pub(crate) unsafe extern "C" fn object_file_unload(_this: Ptr) {
    {}
}

// ObjectFile::ReportLoad
pub(crate) unsafe extern "C" fn object_file_report_load(_this: Ptr) {
    {}
}

// ObjectFile::ReturnPaths
pub(crate) unsafe extern "C" fn object_file_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"object "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        if !(view::characters(this.add(OBJECT_FILE_MODEL_NAME)).is_empty()) {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                tmp_4.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_3.create(|dst| {
                            ffi::std_add(dst, c_text(c"model "), this.add(OBJECT_FILE_MODEL_NAME));
                        }),
                    );
                });
            }
        }
        if !(view::characters(this.add(OBJECT_FILE_COLOR_MAP)).is_empty()) {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                tmp_6.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_5.create(|dst| {
                            ffi::std_add(dst, c_text(c"texture "), this.add(OBJECT_FILE_COLOR_MAP));
                        }),
                    );
                });
            }
        }
        if !(view::characters(this.add(OBJECT_FILE_NORMAL_MAP)).is_empty()) {
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                tmp_8.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_7.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"texture "),
                                this.add(OBJECT_FILE_NORMAL_MAP),
                            );
                        }),
                    );
                });
            }
        }
        if !(view::characters(this.add(OBJECT_FILE_TRANSLUCENCY_MAP)).is_empty()) {
            {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                tmp_10.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_9.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"texture "),
                                this.add(OBJECT_FILE_TRANSLUCENCY_MAP),
                            );
                        }),
                    );
                });
            }
        }
        if !(view::characters(this.add(OBJECT_FILE_SHADER_NAME)).is_empty()) {
            {
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
                tmp_13.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_12.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                c_text(c"shader "),
                                tmp_11.create(|dst| {
                                    ffi::get_shader_path(
                                        dst,
                                        this.add(OBJECT_FILE_SHADER_NAME),
                                        ffi::shaders_instance().add(SHADERS_SHADER_DIR_PATH),
                                        VERTEX,
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
            {
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_16 = std::pin::pin!(Storage::<16>::new(None));
                tmp_16.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_15.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                c_text(c"shader "),
                                tmp_14.create(|dst| {
                                    ffi::get_shader_path(
                                        dst,
                                        this.add(OBJECT_FILE_SHADER_NAME),
                                        ffi::shaders_instance().add(SHADERS_SHADER_DIR_PATH),
                                        FRAGMENT,
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
        }
        if !(view::characters(this.add(OBJECT_FILE_WIND_MAP)).is_empty()) {
            {
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_18 = std::pin::pin!(Storage::<16>::new(None));
                tmp_18.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_17.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"image_sample "),
                                this.add(OBJECT_FILE_WIND_MAP),
                            );
                        }),
                    );
                });
            }
        }
        if !(view::characters(this.add(OBJECT_FILE_SHARPNESS_MAP)).is_empty()) {
            {
                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_20 = std::pin::pin!(Storage::<16>::new(None));
                tmp_20.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_19.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"image_sample "),
                                this.add(OBJECT_FILE_SHARPNESS_MAP),
                            );
                        }),
                    );
                });
            }
        }
        if !(view::characters(this.add(OBJECT_FILE_MATERIAL_PATH)).is_empty()) {
            {
                let tmp_21 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                ffi::material_return_paths(
                    ffi::asset_ref_get(tmp_21.create(|dst| {
                        ffi::asset_manager_load_sync_3(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            this.add(OBJECT_FILE_MATERIAL_PATH),
                        );
                    })),
                    path_set,
                );
            }
        }
        if !(view::characters(this.add(OBJECT_FILE_WEIGHT_MAP)).is_empty()) {
            {
                let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_23 = std::pin::pin!(Storage::<16>::new(None));
                tmp_23.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_22.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"texture "),
                                this.add(OBJECT_FILE_WEIGHT_MAP),
                            );
                        }),
                    );
                });
            }
        }
        if !(view::characters(this.add(OBJECT_FILE_PALETTE_MAP_PATH)).is_empty()) {
            {
                let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
                tmp_25.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_24.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"texture "),
                                this.add(OBJECT_FILE_PALETTE_MAP_PATH),
                            );
                        }),
                    );
                });
            }
        }
        {
            let range1: Ptr = this.add(OBJECT_FILE_M_DETAIL_COLOR_MAPS);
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
                    let detail_color_map: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp_26 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_27 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_27.create(|dst| {
                                ffi::set_insert(
                                    dst,
                                    path_set,
                                    tmp_26.create(|dst| {
                                        ffi::std_add(dst, c_text(c"texture "), detail_color_map);
                                    }),
                                );
                            });
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        {
            let range1_2: Ptr = this.add(OBJECT_FILE_M_DETAIL_NORMAL_MAPS);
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
                    let detail_normal_map: Ptr = view::cursor(begin1_2);
                    {
                        {
                            let tmp_28 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_29 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_29.create(|dst| {
                                ffi::set_insert(
                                    dst,
                                    path_set,
                                    tmp_28.create(|dst| {
                                        ffi::std_add(dst, c_text(c"texture "), detail_normal_map);
                                    }),
                                );
                            });
                        }
                    }
                }
                view::advance_cursor(begin1_2, 32);
            }
        }
        {
            let range1_3: Ptr = this.add(OBJECT_FILE_M_DETAIL_MATERIALS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let detail_material: Ptr = view::cursor(begin1_3);
                    {
                        {
                            let tmp_30 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                            ffi::material_return_paths(
                                ffi::asset_ref_get(tmp_30.create(|dst| {
                                    ffi::asset_manager_load_sync_3(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        detail_material,
                                    );
                                })),
                                path_set,
                            );
                        }
                    }
                }
                view::advance_cursor(begin1_3, 32);
            }
        }
        {
            let range1_4: Ptr = this.add(OBJECT_FILE_M_DETAIL_OBJECT_LAYERS);
            let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1_4).first);
            });
            let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1_4).last);
            });
            while view::cursor(begin1_4) != view::cursor(end1_4) {
                {
                    let detail_object_layer: Ptr = view::cursor(begin1_4);
                    {
                        ffi::detail_object_layer_return_paths(detail_object_layer, path_set);
                    }
                }
                view::advance_cursor(begin1_4, 112);
            }
        }
    }
}

// ObjectFile::NewLoader
pub(crate) unsafe extern "C" fn object_file_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::objectfile() }
}

crate::view::nodes::record!(DetailStorage,112,{path:crate::view::nodes::Text,weight:crate::view::nodes::Text,options:crate::view::nodes::Plain<[u32;11]>});

crate::asset::lifetime::asset!(
    "10ObjectFile", crate::asset::assetinfobase::INFO, 832;
    super::object_file_report_load, super::object_file_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::object_file_return_paths;
    members {
        56 => crate::view::nodes::Text,
        88 => crate::view::nodes::Text,
        120 => crate::view::nodes::Text,
        152 => crate::view::nodes::Text,
        184 => crate::view::nodes::Text,
        216 => crate::view::nodes::Text,
        248 => crate::view::nodes::Text,
        280 => crate::view::nodes::Text,
        312 => crate::view::nodes::Text,
        344 => crate::view::nodes::Text,
        376 => crate::view::nodes::Text,
        408 => crate::view::nodes::Text,
        440 => crate::view::nodes::Text,
        472 => crate::view::nodes::Text,
        504 => crate::view::nodes::Text,
        536 => crate::view::nodes::Text,
        568 => crate::view::nodes::Strings,
        592 => crate::view::nodes::Strings,
        616 => crate::view::nodes::Strings,
        640 => crate::view::nodes::Array<4>,
        664 => crate::view::nodes::Entries<super::DetailStorage>,
        688 => crate::view::nodes::Array<4>,
        712 => crate::view::nodes::Array<4>,
        760 => crate::view::nodes::Unassigned,
        768 => crate::asset::assetref::Texture,
        784 => crate::asset::assetref::Texture,
        800 => crate::asset::assetref::Texture,
    }
    initialize super::initialize_object_file_object_file;
);
