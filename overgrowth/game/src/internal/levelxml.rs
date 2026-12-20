//! Internal/levelxml from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: levelxml.cpp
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
#[path = "bindings/levelxml.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view};

const DETAIL_MAP_INFO_COLORPATH: usize = 0;
const DETAIL_MAP_INFO_NORMALPATH: usize = 32;
const DETAIL_MAP_INFO_MATERIALPATH: usize = 64;
const TERRAIN_INFO_COLORMAP: usize = 40;
const TERRAIN_INFO_DETAIL_MAP_INFO: usize = 168;
const TERRAIN_INFO_DETAIL_OBJECT_INFO: usize = 192;
const TERRAIN_INFO_HEIGHTMAP: usize = 8;
const TERRAIN_INFO_MODEL_OVERRIDE: usize = 104;
const TERRAIN_INFO_SHADER_EXTRA: usize = 136;
const TERRAIN_INFO_WEIGHTMAP: usize = 72;
const SKY_INFO_DOME_TEXTURE_PATH: usize = 0;
const SKY_INFO_RAY_TO_SUN: usize = 40;
const SKY_INFO_SUN_ANGULAR_RAD: usize = 32;
const SKY_INFO_SUN_COLOR_ANGLE: usize = 36;
const OUT_OF_DATE_INFO_SHADOW: usize = 0;
const OUT_OF_DATE_INFO_AO: usize = 1;
const OUT_OF_DATE_INFO_NAV_MESH: usize = 2;
const OUT_OF_DATE_INFO_NAV_MESH_PARAM_HASH: usize = 4;
const SPAWNER_ITEM_DISPLAY_NAME: usize = 32;
const SPAWNER_ITEM_PATH: usize = 64;
const SPAWNER_ITEM_THUMBNAIL_PATH: usize = 96;
const LOADING_SCREEN_IMAGE: usize = 0;
const LEVEL_INFO_XML_VERSION: usize = 0;
const LEVEL_INFO_LEVEL_NAME: usize = 32;
const LEVEL_INFO_PATH: usize = 64;
const LEVEL_INFO_AMBIENT_SOUNDS: usize = 288;
const LEVEL_INFO_DESC_LIST: usize = 656;
const LEVEL_INFO_SPM: usize = 680;
const LEVEL_INFO_VISIBLE_DESCRIPTION: usize = 256;
const LEVEL_INFO_LOADING_SCREEN: usize = 344;
const LEVEL_INFO_NAV_MESH_PARAMETERS: usize = 312;
const LEVEL_INFO_VISIBLE_NAME: usize = 224;
const LEVEL_INFO_NPC_SCRIPT: usize = 192;
const LEVEL_INFO_OUT_OF_DATE_INFO: usize = 592;
const LEVEL_INFO_PC_SCRIPT: usize = 160;
const LEVEL_INFO_RECENTLY_CREATED_ITEMS: usize = 752;
const LEVEL_INFO_SHADER: usize = 96;
const LEVEL_INFO_SHADOWS: usize = 776;
const LEVEL_INFO_SCRIPT: usize = 128;
const LEVEL_INFO_SKY_INFO: usize = 600;
const LEVEL_INFO_TERRAIN_INFO: usize = 376;
const ERROR: u32 = 16u32;
const WARNING: u32 = 8u32;

// ExtractLevelName
pub(crate) unsafe extern "C" fn extract_level_name(path: Ptr, str_value: Ptr) {
    unsafe {
        let slash_position: i32 =
            ffi::basic_string_rfind(path, 47i8).wrapping_add(1i32 as u64) as i32;
        let dot_position: i32 = ffi::basic_string_rfind(path, 46i8) as i32;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                str_value,
                tmp.create(|dst| {
                    ffi::basic_string_substr(
                        dst,
                        path,
                        slash_position as u64,
                        dot_position.wrapping_sub(slash_position) as u64,
                    );
                }),
            );
        }
    }
}

// GetXMLVersionFromDoc
pub(crate) unsafe extern "C" fn get_xml_version_from_doc(doc: Ptr, str_value: Ptr) {
    unsafe {
        let version = (*doc.cast::<crate::xml::Document>()).version();
        crate::text::assign_n(str_value, version.as_ptr().cast_mut(), version.len() as u64);
    }
}

// HandleDetailMaps
pub(crate) unsafe extern "C" fn handle_detail_maps(dmiv: Ptr, mut field: Ptr) {
    unsafe {
        ffi::vector_clear(dmiv);
        while !field.is_null() {
            ffi::vector_resize(
                dmiv,
                (view::elements::<96>(dmiv).len()).wrapping_add(1i32 as u64),
            );
            let dmi: Ptr = view::elements::<96>(dmiv).back();
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    dmi.add(DETAIL_MAP_INFO_COLORPATH),
                    tmp.create(|dst| {
                        ffi::sanitize_path(
                            dst,
                            ffi::ti_xml_element_attribute(field, c_text(c"colorpath")),
                        );
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    dmi.add(DETAIL_MAP_INFO_NORMALPATH),
                    tmp_2.create(|dst| {
                        ffi::sanitize_path(
                            dst,
                            ffi::ti_xml_element_attribute(field, c_text(c"normalpath")),
                        );
                    }),
                );
            }
            let material: Ptr = ffi::ti_xml_element_attribute(field, c_text(c"materialpath"));
            if !material.is_null() {
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        dmi.add(DETAIL_MAP_INFO_MATERIALPATH),
                        tmp_3.create(|dst| {
                            ffi::sanitize_path(dst, material);
                        }),
                    );
                }
            } else {
                ffi::basic_string_assign_2(
                    dmi.add(DETAIL_MAP_INFO_MATERIALPATH),
                    c_text(c"Data/Materials/default.xml"),
                );
            }
            field = ffi::ti_xml_node_next_sibling_element(field);
        }
        if view::elements::<96>(dmiv).len() < (4i32 as u64) {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Detail textures are not specified"),
            );
        }
    }
}

// HandleDetailObjects
pub(crate) unsafe extern "C" fn handle_detail_objects(dolv: Ptr, mut field: Ptr) {
    unsafe {
        ffi::vector_clear_2(dolv);
        while !field.is_null() {
            {
                let tmp = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_detail_object_layer)));
                ffi::vector_push_back(
                    dolv,
                    tmp.create(|dst| {
                        ffi::read_detail_object_layer_xml(dst, field);
                    }),
                );
            }
            field = ffi::ti_xml_node_next_sibling_element(field);
        }
    }
}

// HandleTerrain
pub(crate) unsafe extern "C" fn handle_terrain(ti: Ptr, old: Ptr) {
    unsafe {
        {
            let mut field: Ptr = old;
            while !field.is_null() {
                {
                    let val: Ptr = ffi::ti_xml_node_value(field);
                    {
                        match *val.cast::<i8>() as i32 {
                            key if key == (67i8 as i32) => {
                                if ffi::strcmp(c_text(c"ColorMap"), val) == 0i32 {
                                    {
                                        let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            ti.add(TERRAIN_INFO_COLORMAP),
                                            tmp.create(|dst| {
                                                ffi::sanitize_path(
                                                    dst,
                                                    ffi::ti_xml_element_get_text(field),
                                                );
                                            }),
                                        );
                                    }
                                }
                            }
                            key if key == (68i8 as i32) => {
                                match *val.wrapping_add(6).cast::<i8>() as i32 {
                                    key if key == (77i8 as i32) => {
                                        if ffi::strcmp(c_text(c"DetailMaps"), val) == 0i32 {
                                            ffi::handle_detail_maps(
                                                ti.add(TERRAIN_INFO_DETAIL_MAP_INFO),
                                                ffi::ti_xml_node_first_child_element(field),
                                            );
                                        }
                                    }
                                    key if key == (79i8 as i32) => {
                                        if ffi::strcmp(c_text(c"DetailObjects"), val) == 0i32 {
                                            ffi::handle_detail_objects(
                                                ti.add(TERRAIN_INFO_DETAIL_OBJECT_INFO),
                                                ffi::ti_xml_node_first_child_element(field),
                                            );
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            key if key == (72i8 as i32) => {
                                if ffi::strcmp(c_text(c"Heightmap"), val) == 0i32 {
                                    {
                                        let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            ti.add(TERRAIN_INFO_HEIGHTMAP),
                                            tmp_2.create(|dst| {
                                                ffi::sanitize_path(
                                                    dst,
                                                    ffi::ti_xml_element_get_text(field),
                                                );
                                            }),
                                        );
                                    }
                                }
                            }
                            key if key == (77i8 as i32) => {
                                if ffi::strcmp(c_text(c"ModelOverride"), val) == 0i32 {
                                    {
                                        let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            ti.add(TERRAIN_INFO_MODEL_OVERRIDE),
                                            tmp_3.create(|dst| {
                                                ffi::sanitize_path(
                                                    dst,
                                                    ffi::ti_xml_element_get_text(field),
                                                );
                                            }),
                                        );
                                    }
                                }
                            }
                            key if key == (83i8 as i32) => {
                                if ffi::strcmp(c_text(c"ShaderExtra"), val) == 0i32 {
                                    if ffi::ti_xml_element_get_text(field) != NULL {
                                        ffi::basic_string_assign_2(
                                            ti.add(TERRAIN_INFO_SHADER_EXTRA),
                                            ffi::ti_xml_element_get_text(field),
                                        );
                                    } else {
                                        ffi::basic_string_assign_2(
                                            ti.add(TERRAIN_INFO_SHADER_EXTRA),
                                            c_text(c""),
                                        );
                                    }
                                }
                            }
                            key if key == (87i8 as i32) => {
                                if ffi::strcmp(c_text(c"WeightMap"), val) == 0i32 {
                                    {
                                        let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            ti.add(TERRAIN_INFO_WEIGHTMAP),
                                            tmp_4.create(|dst| {
                                                ffi::sanitize_path(
                                                    dst,
                                                    ffi::ti_xml_element_get_text(field),
                                                );
                                            }),
                                        );
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
                field = ffi::ti_xml_node_next_sibling_element(field);
            }
        }
    }
}

// HandleSky
pub(crate) unsafe extern "C" fn handle_sky(si: Ptr, old: Ptr) {
    unsafe {
        {
            let mut field: Ptr = old;
            while !field.is_null() {
                {
                    let val: Ptr = ffi::ti_xml_node_value(field);
                    {
                        match *val.cast::<i8>() as i32 {
                            key if key == (68i8 as i32) => {
                                if ffi::strcmp(c_text(c"DomeTexture"), val) == 0i32 {
                                    let c: Ptr = ffi::ti_xml_element_get_text(field);
                                    if !c.is_null() {
                                        {
                                            let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::basic_string_assign(
                                                si.add(SKY_INFO_DOME_TEXTURE_PATH),
                                                tmp.create(|dst| {
                                                    ffi::sanitize_path(dst, c);
                                                }),
                                            );
                                        }
                                    }
                                }
                            }
                            key if key == (82i8 as i32) => {
                                if ffi::strcmp(c_text(c"RayToSun"), val) == 0i32 {
                                    ffi::ti_xml_element_query_float_attribute(
                                        field,
                                        c_text(c"r0"),
                                        si.add(SKY_INFO_RAY_TO_SUN)
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                    );
                                    ffi::ti_xml_element_query_float_attribute(
                                        field,
                                        c_text(c"r1"),
                                        si.add(SKY_INFO_RAY_TO_SUN)
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)),
                                    );
                                    ffi::ti_xml_element_query_float_attribute(
                                        field,
                                        c_text(c"r2"),
                                        si.add(SKY_INFO_RAY_TO_SUN)
                                            .wrapping_offset((2i32 as isize).wrapping_mul(4)),
                                    );
                                }
                            }
                            key if key == (83i8 as i32) => {
                                match *val.wrapping_add(1).cast::<i8>() as i32 {
                                    key if key == (117i8 as i32) => {
                                        match *val.wrapping_add(3).cast::<i8>() as i32 {
                                            key if key == (65i8 as i32) => {
                                                if ffi::strcmp(c_text(c"SunAngularRad"), val)
                                                    == 0i32
                                                {
                                                    *si.add(SKY_INFO_SUN_ANGULAR_RAD)
                                                        .cast::<f32>() = ffi::atof(
                                                        ffi::ti_xml_element_get_text(field),
                                                    )
                                                        as f32;
                                                }
                                            }
                                            key if key == (67i8 as i32) => {
                                                if ffi::strcmp(c_text(c"SunColorAngle"), val)
                                                    == 0i32
                                                {
                                                    *si.add(SKY_INFO_SUN_COLOR_ANGLE)
                                                        .cast::<f32>() = ffi::atof(
                                                        ffi::ti_xml_element_get_text(field),
                                                    )
                                                        as f32;
                                                }
                                            }
                                            _ => {}
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            _ => {}
                        }
                    }
                }
                field = ffi::ti_xml_node_next_sibling_element(field);
            }
        }
    }
}

// GetBoolFieldAttribute
pub(crate) unsafe extern "C" fn get_bool_field_attribute(field: Ptr, attr: Ptr) -> bool {
    unsafe {
        let cstr: Ptr = ffi::ti_xml_element_attribute(field, view::characters(attr).first);
        if !cstr.is_null() && (ffi::strcmp(cstr, c_text(c"false")) == 0i32) {
            return false;
        }
        true
    }
}

// GetIntFieldAttribute
pub(crate) unsafe extern "C" fn get_int_field_attribute(field: Ptr, attr: Ptr) -> i32 {
    unsafe {
        let mut v: i32 = 0i32;
        ffi::ti_xml_element_query_int_attribute(
            field,
            view::characters(attr).first,
            (&raw mut v).cast::<u8>(),
        );
        v
    }
}

// HandleOutOfDate
pub(crate) unsafe extern "C" fn handle_out_of_date(oodi: Ptr, field: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *oodi.add(OUT_OF_DATE_INFO_SHADOW).cast::<bool>() = ffi::get_bool_field_attribute(
                field,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Shadow"));
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *oodi.add(OUT_OF_DATE_INFO_AO).cast::<bool>() = ffi::get_bool_field_attribute(
                field,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"AO"));
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *oodi.add(OUT_OF_DATE_INFO_NAV_MESH).cast::<bool>() = ffi::get_bool_field_attribute(
                field,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"NavMesh"));
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *oodi.add(OUT_OF_DATE_INFO_NAV_MESH_PARAM_HASH).cast::<i32>() =
                ffi::get_int_field_attribute(
                    field,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"NavMeshParamHash"));
                    }),
                );
        }
    }
}

// HandleAmbientSounds
pub(crate) unsafe extern "C" fn handle_ambient_sounds(as_value: Ptr, old: Ptr) {
    unsafe {
        {
            let mut field: Ptr = old;
            while !field.is_null() {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::vector_push_back_2(
                            as_value,
                            tmp.create(|dst| {
                                ffi::sanitize_path(
                                    dst,
                                    ffi::ti_xml_element_attribute(field, c_text(c"path")),
                                );
                            }),
                        );
                    }
                }
                field = ffi::ti_xml_node_next_sibling_element(field);
            }
        }
    }
}

// HandleRecentItems
pub(crate) unsafe extern "C" fn handle_recent_items(siv: Ptr, el: Ptr) {
    unsafe {
        let mut spawner: Ptr = ffi::ti_xml_node_first_child_element_2(el, c_text(c"SpawnerItem"));
        while spawner != NULL {
            let si_storage = std::pin::pin!(Storage::<128>::new(Some(ffi::drop_spawner_item)));
            let si = si_storage.create(|dst| {
                crate::view::records::editor::empty(dst);
            });
            ffi::basic_string_assign_2(
                si.add(SPAWNER_ITEM_DISPLAY_NAME),
                ffi::ti_xml_element_attribute(spawner, c_text(c"display_name")),
            );
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    si.add(SPAWNER_ITEM_PATH),
                    tmp.create(|dst| {
                        ffi::sanitize_path(
                            dst,
                            ffi::ti_xml_element_attribute(spawner, c_text(c"path")),
                        );
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    si.add(SPAWNER_ITEM_THUMBNAIL_PATH),
                    tmp_2.create(|dst| {
                        ffi::sanitize_path(
                            dst,
                            ffi::ti_xml_element_attribute(spawner, c_text(c"thumbnail_path")),
                        );
                    }),
                );
            }
            ffi::vector_push_back_4(siv, si);
            spawner = ffi::ti_xml_node_next_sibling_element_2(spawner, c_text(c"SpawnerItem"));
        }
    }
}

// HandleLoadingScreen
pub(crate) unsafe extern "C" fn handle_loading_screen(siv: Ptr, el: Ptr) {
    unsafe {
        let image: Ptr = ffi::ti_xml_node_first_child_element_2(el, c_text(c"Image"));
        if !image.is_null() {
            let c_image: Ptr = ffi::ti_xml_element_get_text(image);
            if !c_image.is_null() {
                ffi::basic_string_assign_2(siv.add(LOADING_SCREEN_IMAGE), c_image);
            }
        }
    }
}

// ParseLevelXML
pub(crate) unsafe extern "C" fn parse_level_xml(path: Ptr, li: Ptr) {
    unsafe {
        {
            let mut i: i32 = 0i32;
            let len: i32 = view::characters(path).len() as i32;
            while i < len {
                {
                    if (*(view::characters(path).get(i as u64)).cast::<i8>() as i32)
                        == (92i8 as i32)
                    {
                        let ss_storage =
                            std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
                        let ss = ss_storage.create(|dst| {
                            ffi::init_basic_stringstream(dst);
                        });
                        ffi::std_append(
                            ffi::std_append(
                                ffi::std_append(
                                    ss.add(16),
                                    c_text(c"Path to ParseLevelXML should not contain \x5c \x22"),
                                ),
                                view::characters(path).first,
                            ),
                            c_text(c"\x22"),
                        );
                        {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::display_error(
                                c_text(c"Error"),
                                view::characters(tmp.create(|dst| {
                                    ffi::basic_stringstream_str(dst, ss);
                                }))
                                .first,
                            );
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if !(ffi::check_file_access(view::characters(path).first)) {
            ffi::fatal_error_2(
                c_text(c"Error"),
                c_text(c"Could not find level file: %s"),
                view::characters(path).first,
            );
        }
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        if !(ffi::ti_xml_document_load_file(doc, view::characters(path).first)) {
            ffi::fatal_error_3(
                c_text(c"Error"),
                c_text(c"Bad xml data in level file %s\x0a%s on row %d"),
                view::characters(path).first,
                ffi::ti_xml_document_error_desc(doc),
                ffi::ti_xml_document_error_row(doc),
            );
        }
        ffi::level_info_set_defaults(li);
        ffi::get_xml_version_from_doc(doc, li.add(LEVEL_INFO_XML_VERSION));
        ffi::extract_level_name(path, li.add(LEVEL_INFO_LEVEL_NAME));
        ffi::basic_string_assign_3(li.add(LEVEL_INFO_PATH), path);
        let mut root: Ptr = ffi::ti_xml_document_root_element(doc);
        if !root.is_null() && (ffi::strcmp(ffi::ti_xml_node_value(root), c_text(c"Level")) == 0i32)
        {
            root = ffi::ti_xml_node_first_child_element(root);
        }
        if root.is_null() {
            {
                crate::logging::Line::new(ERROR, b"__", b"levelxml.cpp", 271)
                    .bytes(b"Level Root is null!")
                    .newline();
            }
        }
        {
            let mut field: Ptr = root;
            while !field.is_null() {
                {
                    let val: Ptr = ffi::ti_xml_node_value(field);
                    {
                        match *val.cast::<i8>() as i32 {
                            key if key == (65i8 as i32) => {
                                match *val.wrapping_add(1).cast::<i8>() as i32 {
                                    key if key == (109i8 as i32) => {
                                        if ffi::strcmp(c_text(c"AmbientSounds"), val) == 0i32 {
                                            ffi::handle_ambient_sounds(
                                                li.add(LEVEL_INFO_AMBIENT_SOUNDS),
                                                ffi::ti_xml_node_first_child_element(field),
                                            );
                                        }
                                    }
                                    key if key == (99i8 as i32) => {
                                        match *val.wrapping_add(2).cast::<i8>() as i32 {
                                            key if key == (116i8 as i32) => {
                                                if ffi::strcmp(c_text(c"ActorObjects"), val) == 0i32
                                                {
                                                    ffi::load_entity_description_list_from_xml(
                                                        li.add(LEVEL_INFO_DESC_LIST),
                                                        field,
                                                    );
                                                }
                                            }
                                            key if key == (104i8 as i32) => {
                                                if ffi::strcmp(c_text(c"Achievements"), val) == 0i32
                                                {
                                                    if !ffi::ti_xml_element_get_text(field)
                                                        .is_null()
                                                    {
                                                        let sp_storage =
                                                            std::pin::pin!(Storage::<88>::new(
                                                                Some(ffi::drop_script_param),
                                                            ));
                                                        let sp = sp_storage.create(|dst| {
                                                            ffi::init_script_param(dst);
                                                        });
                                                        {
                                                            let tmp_3 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            ffi::script_param_set_string(
                                                    sp,
                                                     tmp_3.create(|dst|{
                                                        ffi::init_basic_string(dst, ffi::ti_xml_element_get_text(field));
                                                    })
                                                );
                                                        }
                                                        {
                                                            let tmp_4 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            ffi::script_param_assign(
                                                                ffi::map_at(
                                                                    li.add(LEVEL_INFO_SPM),
                                                                    tmp_4.create(|dst| {
                                                                        ffi::init_basic_string(
                                                                            dst,
                                                                            c_text(c"Achievements"),
                                                                        );
                                                                    }),
                                                                ),
                                                                sp,
                                                            );
                                                        }
                                                    }
                                                }
                                            }
                                            _ => {}
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            key if key == (68i8 as i32) => {
                                match *val.wrapping_add(2).cast::<i8>() as i32 {
                                    key if key == (99i8 as i32) => {
                                        if ffi::strcmp(c_text(c"Decals"), val) == 0i32 {
                                            ffi::load_entity_description_list_from_xml(
                                                li.add(LEVEL_INFO_DESC_LIST),
                                                field,
                                            );
                                        }
                                    }
                                    key if key == (115i8 as i32) => {
                                        if ffi::strcmp(c_text(c"Description"), val) == 0i32 {
                                            if !ffi::ti_xml_element_get_text(field).is_null() {
                                                ffi::basic_string_assign_2(
                                                    li.add(LEVEL_INFO_VISIBLE_DESCRIPTION),
                                                    ffi::ti_xml_element_get_text(field),
                                                );
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            key if key == (69i8 as i32) => {
                                if ffi::strcmp(c_text(c"EnvObjects"), val) == 0i32 {
                                    ffi::load_entity_description_list_from_xml(
                                        li.add(LEVEL_INFO_DESC_LIST),
                                        field,
                                    );
                                }
                            }
                            key if key == (71i8 as i32) => {
                                if ffi::strcmp(c_text(c"Groups"), val) == 0i32 {
                                    ffi::load_entity_description_list_from_xml(
                                        li.add(LEVEL_INFO_DESC_LIST),
                                        field,
                                    );
                                }
                            }
                            key if key == (72i8 as i32) => {
                                if ffi::strcmp(c_text(c"Hotspots"), val) == 0i32 {
                                    ffi::load_entity_description_list_from_xml(
                                        li.add(LEVEL_INFO_DESC_LIST),
                                        field,
                                    );
                                }
                            }
                            key if key == (76i8 as i32) => {
                                if ffi::strcmp(c_text(c"LevelScriptParameters"), val) == 0i32 {
                                    ffi::read_script_parameters_from_xml(
                                        li.add(LEVEL_INFO_SPM),
                                        field,
                                    );
                                }
                                if ffi::strcmp(c_text(c"LoadingScreen"), val) == 0i32 {
                                    ffi::handle_loading_screen(
                                        li.add(LEVEL_INFO_LOADING_SCREEN),
                                        field,
                                    );
                                }
                            }
                            key if key == (78i8 as i32) => {
                                if ffi::strmtch(c_text(c"NavMeshParameters"), val) {
                                    ffi::read_nav_mesh_parameters_from_xml(
                                        li.add(LEVEL_INFO_NAV_MESH_PARAMETERS),
                                        field,
                                    );
                                } else {
                                    if ffi::strmtch(c_text(c"Name"), val) {
                                        if !ffi::ti_xml_element_get_text(field).is_null() {
                                            ffi::basic_string_assign_2(
                                                li.add(LEVEL_INFO_VISIBLE_NAME),
                                                ffi::ti_xml_element_get_text(field),
                                            );
                                        }
                                    } else {
                                        if ffi::strcmp(c_text(c"NPCScript"), val) == 0i32 {
                                            let txt: Ptr = ffi::ti_xml_element_get_text(field);
                                            if !txt.is_null() {
                                                ffi::basic_string_assign_2(
                                                    li.add(LEVEL_INFO_NPC_SCRIPT),
                                                    txt,
                                                );
                                            } else {
                                                ffi::basic_string_assign_2(
                                                    li.add(LEVEL_INFO_NPC_SCRIPT),
                                                    c_text(c""),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            key if key == (79i8 as i32) => {
                                match *val.wrapping_add(1).cast::<i8>() as i32 {
                                    key if key == (117i8 as i32) => {
                                        if ffi::strcmp(c_text(c"OutOfDate"), val) == 0i32 {
                                            ffi::handle_out_of_date(
                                                li.add(LEVEL_INFO_OUT_OF_DATE_INFO),
                                                field,
                                            );
                                        }
                                    }
                                    key if key == (98i8 as i32) => {
                                        if ffi::strcmp(c_text(c"Objectives"), val) == 0i32 {
                                            if !ffi::ti_xml_element_get_text(field).is_null() {
                                                let sp_2_storage =
                                                    std::pin::pin!(Storage::<88>::new(Some(
                                                        ffi::drop_script_param,
                                                    )));
                                                let sp_2 = sp_2_storage.create(|dst| {
                                                    ffi::init_script_param(dst);
                                                });
                                                {
                                                    let tmp_5 = std::pin::pin!(Storage::<32>::new(
                                                        Some(ffi::drop_basic_string,)
                                                    ));
                                                    ffi::script_param_set_string(
                                                        sp_2,
                                                        tmp_5.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                ffi::ti_xml_element_get_text(field),
                                                            );
                                                        }),
                                                    );
                                                }
                                                {
                                                    let tmp_6 = std::pin::pin!(Storage::<32>::new(
                                                        Some(ffi::drop_basic_string,)
                                                    ));
                                                    ffi::script_param_assign(
                                                        ffi::map_at(
                                                            li.add(LEVEL_INFO_SPM),
                                                            tmp_6.create(|dst| {
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                    c_text(c"Objectives"),
                                                                );
                                                            }),
                                                        ),
                                                        sp_2,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            key if key == (80i8 as i32) => {
                                if ffi::strcmp(c_text(c"PCScript"), val) == 0i32 {
                                    let txt_2: Ptr = ffi::ti_xml_element_get_text(field);
                                    if !txt_2.is_null() {
                                        ffi::basic_string_assign_2(
                                            li.add(LEVEL_INFO_PC_SCRIPT),
                                            txt_2,
                                        );
                                    } else {
                                        ffi::basic_string_assign_2(
                                            li.add(LEVEL_INFO_PC_SCRIPT),
                                            c_text(c""),
                                        );
                                    }
                                }
                            }
                            key if key == (82i8 as i32) => {
                                if ffi::strcmp(c_text(c"RecentItems"), val) == 0i32 {
                                    ffi::handle_recent_items(
                                        li.add(LEVEL_INFO_RECENTLY_CREATED_ITEMS),
                                        field,
                                    );
                                }
                            }
                            key if key == (83i8 as i32) => {
                                match *val.wrapping_add(1).cast::<i8>() as i32 {
                                    key if key == (104i8 as i32) => {
                                        if ffi::strcmp(c_text(c"Shader"), val) == 0i32 {
                                            ffi::basic_string_assign_2(
                                                li.add(LEVEL_INFO_SHADER),
                                                ffi::ti_xml_element_get_text(field),
                                            );
                                        } else {
                                            if ffi::strcmp(c_text(c"Shadows"), val) == 0i32 {
                                                *li.add(LEVEL_INFO_SHADOWS).cast::<bool>() =
                                                    (ffi::strcmp(
                                                        ffi::ti_xml_element_get_text(field),
                                                        c_text(c"1"),
                                                    ) == 0i32)
                                                        || (ffi::strcmp(
                                                            ffi::ti_xml_element_get_text(field),
                                                            c_text(c"true"),
                                                        ) == 0i32);
                                            }
                                        }
                                    }
                                    key if key == (99i8 as i32) => {
                                        if ffi::strcmp(c_text(c"Script"), val) == 0i32 {
                                            let txt_3: Ptr = ffi::ti_xml_element_get_text(field);
                                            if !txt_3.is_null() {
                                                ffi::basic_string_assign_2(
                                                    li.add(LEVEL_INFO_SCRIPT),
                                                    txt_3,
                                                );
                                            } else {
                                                ffi::basic_string_assign_2(
                                                    li.add(LEVEL_INFO_SCRIPT),
                                                    c_text(c""),
                                                );
                                            }
                                        }
                                    }
                                    key if key == (107i8 as i32) => {
                                        if ffi::strcmp(c_text(c"Sky"), val) == 0i32 {
                                            ffi::handle_sky(
                                                li.add(LEVEL_INFO_SKY_INFO),
                                                ffi::ti_xml_node_first_child_element(field),
                                            );
                                        }
                                    }
                                    key if key == (112i8 as i32) => {
                                        crate::logging::Line::new(
                                            WARNING,
                                            b"__",
                                            b"levelxml.cpp",
                                            417,
                                        )
                                        .bytes(b"SpawnPoints is outdated")
                                        .newline();
                                    }
                                    _ => {}
                                }
                            }
                            key if key == (84i8 as i32) => {
                                match *val.wrapping_add(1).cast::<i8>() as i32 {
                                    key if key == (101i8 as i32) => {
                                        if ffi::strcmp(c_text(c"Terrain"), val) == 0i32 {
                                            ffi::handle_terrain(
                                                li.add(LEVEL_INFO_TERRAIN_INFO),
                                                ffi::ti_xml_node_first_child_element(field),
                                            );
                                        }
                                    }
                                    key if key == (121i8 as i32) => {}
                                    _ => {}
                                }
                            }
                            _ => {}
                        }
                    }
                }
                field = ffi::ti_xml_node_next_sibling_element(field);
            }
        }
        if *li
            .add(LEVEL_INFO_OUT_OF_DATE_INFO)
            .add(OUT_OF_DATE_INFO_NAV_MESH_PARAM_HASH)
            .cast::<i32>()
            != (ffi::hash_nav_mesh_parameters(li.add(LEVEL_INFO_NAV_MESH_PARAMETERS)) as i32)
        {
            {
                crate::logging::Line::new(WARNING, b"__", b"levelxml.cpp", 436)
                    .bytes(b"Mismatch between navmesh build data and navmesh level parameters")
                    .newline();
            }
            *li.add(LEVEL_INFO_OUT_OF_DATE_INFO)
                .add(OUT_OF_DATE_INFO_NAV_MESH)
                .cast::<bool>() = true;
        }
    }
}
