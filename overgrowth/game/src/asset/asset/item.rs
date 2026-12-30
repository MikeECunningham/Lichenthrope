//! Asset/Asset/item from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: item.cpp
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
#[path = "bindings/item.rs"]
mod ffi;
use crate::{Ptr, Storage, array_element, c_text, view};

const ITEM_SUB_ERROR: usize = 56;
const ASSET_PATH: usize = 16;
const ITEM_OBJ_PATH: usize = 504;
const ITEM_TYPE: usize = 944;
const ITEM_MASS: usize = 952;
const ITEM_RANGE_EXTENDER: usize = 956;
const ITEM_RANGE_MULTIPLIER: usize = 960;
const ITEM_POINTS: usize = 536;
const ITEM_HANDS: usize = 948;
const ITEM_SOUND_MODIFIER: usize = 880;
const ITEM_ANIM_OVERRIDE_FLAGS: usize = 704;
const ITEM_ANIM_BLEND: usize = 752;
const ITEM_ANIM_OVERRIDES: usize = 608;
const ITEM_ATTACK_OVERRIDES: usize = 800;
const ITEM_ATTACHMENTS: usize = 480;
const ITEM_ATTACHMENT: usize = 64;
const ITEM_ATTACHMENT_IK_LABEL: usize = 8;
const ITEM_ATTACHMENT_ANIM: usize = 40;
const ITEM_ATTACHMENT_EXISTS: usize = 0;
const ITEM_ATTACHMENT_ANIM_BASE: usize = 72;
const ITEM_LINES: usize = 584;
const WEAPON_LINE_MATERIAL: usize = 0;
const WEAPON_LINE_START: usize = 32;
const WEAPON_LINE_END: usize = 64;
const ITEM_LABEL: usize = 912;
const ITEM_REACTION_OVERRIDES: usize = 656;
const ITEM_CONTAINS: usize = 848;
const PAIR_SECOND: usize = 32;
const PAIR_SECOND_2: usize = 32;
const ITEM_NO_TYPE: u32 = 0u32;
const ANM_MIRRORED: u32 = 2u32;
const AT_GRIP: u32 = 0u32;
const AT_SHEATHE: u32 = 1u32;
const WEAPON: u32 = 1u32;
const MISC: u32 = 2u32;
const COLLECTABLE: u32 = 3u32;

// Item::Item
pub(crate) unsafe extern "C" fn initialize_item_item(this: Ptr, _owner: Ptr, _asset_id: u32) {
    unsafe {
        *this.add(ITEM_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// Item::Reload
pub(crate) unsafe extern "C" fn item_reload(this: Ptr) {
    unsafe {
        ffi::item_load(this, this.add(ASSET_PATH), 0i32 as u32);
    }
}

// Item::Load
pub(crate) unsafe extern "C" fn item_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_xml_retryable(
                doc,
                path,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Item"));
                }),
            )
        } {
            ffi::basic_string_clear(this.add(ITEM_OBJ_PATH));
            *this.add(ITEM_TYPE).cast::<u32>() = ITEM_NO_TYPE;
            *this.add(ITEM_MASS).cast::<f32>() = 1.0f32;
            *this.add(ITEM_RANGE_EXTENDER).cast::<f32>() = 0.0f32;
            *this.add(ITEM_RANGE_MULTIPLIER).cast::<f32>() = 1.0f32;
            ffi::map_clear(this.add(ITEM_POINTS));
            *this.add(ITEM_HANDS).cast::<i32>() = 1i32;
            ffi::basic_string_clear(this.add(ITEM_SOUND_MODIFIER));
            // Keep both documents alive until all inherited sections have been read.
            let root = ffi::ti_xml_node_first_child_element(doc);
            if root.is_null() {
                return 2;
            }
            let mut fields = Vec::new();
            let mut section = ffi::ti_xml_node_first_child_element(root);
            while !section.is_null() {
                fields.push(section);
                section = ffi::ti_xml_node_next_sibling_element(section);
            }
            let base_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
            let stem = ffi::ti_xml_element_attribute(root, c_text(c"base_item"));
            if !stem.is_null() {
                let name = std::ffi::CStr::from_ptr(stem.cast()).to_bytes();
                if name.is_empty()
                    || !name
                        .iter()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                {
                    return 2;
                }
                let path = [b"Data/Items/".as_slice(), name, b".xml"].concat();
                let base = base_storage.create(|dst| ffi::init_ti_xml_document(dst));
                let filename = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let kind = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                if !ffi::load_xml_retryable(
                    base,
                    filename.create(|dst| {
                        crate::text::from_bytes(dst, path.as_ptr().cast_mut(), path.len() as u64)
                    }),
                    kind.create(|dst| ffi::init_basic_string(dst, c_text(c"Item"))),
                ) {
                    return 2;
                }
                let source = ffi::ti_xml_node_first_child_element(base);
                if source.is_null()
                    || ffi::strcmp(ffi::ti_xml_node_value(source), c_text(c"item")) != 0
                    || !ffi::ti_xml_element_attribute(source, c_text(c"base_item")).is_null()
                {
                    return 2;
                }
                let mut inherited = Vec::new();
                let mut part = ffi::ti_xml_node_first_child_element(source);
                while !part.is_null() {
                    if !fields.iter().any(|&f| {
                        ffi::strcmp(ffi::ti_xml_node_value(f), ffi::ti_xml_node_value(part)) == 0
                    }) {
                        inherited.push(part);
                    }
                    part = ffi::ti_xml_node_next_sibling_element(part);
                }
                inherited.append(&mut fields);
                fields = inherited;
            }
            ffi::vector_resize(this.add(ITEM_LINES), 0);
            for field in fields {
                {
                    let field_str_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let field_str = field_str_storage.create(|dst| {
                        ffi::init_basic_string(dst, ffi::ti_xml_node_value(field));
                    });
                    {
                        match *(view::characters(field_str).get(0i32 as u64)).cast::<i8>() as i32 {
                            key if key == (97i8 as i32) => {
                                match *(view::characters(field_str).get(1i32 as u64)).cast::<i8>()
                                    as i32
                                {
                                    key if key == (110i8 as i32) => {
                                        if ffi::std_equal(field_str, c_text(c"anim_override_flags"))
                                        {
                                            let mut attrib: Ptr =
                                                ffi::ti_xml_element_first_attribute(field);
                                            while !attrib.is_null() {
                                                let val_storage =
                                                    std::pin::pin!(Storage::<32>::new(Some(
                                                        ffi::drop_basic_string,
                                                    )));
                                                let val = val_storage.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        ffi::ti_xml_attribute_value(attrib),
                                                    );
                                                });
                                                let mut flags: i8 = 0i32 as i8;
                                                if ffi::std_equal(val, c_text(c"mirror")) {
                                                    flags = ANM_MIRRORED as i8;
                                                }
                                                {
                                                    let tmp_2 = std::pin::pin!(Storage::<32>::new(
                                                        Some(ffi::drop_basic_string,)
                                                    ));
                                                    *(ffi::map_at(
                                                        this.add(ITEM_ANIM_OVERRIDE_FLAGS),
                                                        tmp_2.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                ffi::ti_xml_attribute_name(attrib),
                                                            );
                                                        }),
                                                    ))
                                                    .cast::<i8>() = flags;
                                                }
                                                attrib = ffi::ti_xml_attribute_next(attrib);
                                            }
                                        } else {
                                            if ffi::std_equal(field_str, c_text(c"anim_blend")) {
                                                let mut attrib_2: Ptr =
                                                    ffi::ti_xml_element_first_attribute(field);
                                                while !attrib_2.is_null() {
                                                    {
                                                        let tmp_3 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        ffi::basic_string_assign(
                                                            ffi::map_at_2(
                                                                this.add(ITEM_ANIM_BLEND),
                                                                tmp_3.create(|dst| {
                                                                    ffi::init_basic_string(
                                                                        dst,
                                                                        ffi::ti_xml_attribute_name(
                                                                            attrib_2,
                                                                        ),
                                                                    );
                                                                }),
                                                            ),
                                                            ffi::ti_xml_attribute_value(attrib_2),
                                                        );
                                                    }
                                                    attrib_2 = ffi::ti_xml_attribute_next(attrib_2);
                                                }
                                            } else {
                                                if ffi::std_equal(
                                                    field_str,
                                                    c_text(c"anim_override"),
                                                ) {
                                                    let mut attrib_3: Ptr =
                                                        ffi::ti_xml_element_first_attribute(field);
                                                    while !attrib_3.is_null() {
                                                        {
                                                            let tmp_4 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            ffi::basic_string_assign(
                                                        ffi::map_at_2(
                                                            this.add(ITEM_ANIM_OVERRIDES),
                                                             tmp_4.create(|dst|{
                                                                ffi::init_basic_string(dst, ffi::ti_xml_attribute_name(attrib_3));
                                                            })
                                                        ),
                                                         ffi::ti_xml_attribute_value(attrib_3)
                                                    );
                                                        }
                                                        attrib_3 =
                                                            ffi::ti_xml_attribute_next(attrib_3);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    key if key == (112i8 as i32) => {
                                        if ffi::std_equal(field_str, c_text(c"appearance")) {
                                            ffi::basic_string_assign(
                                                this.add(ITEM_OBJ_PATH),
                                                ffi::ti_xml_element_attribute(
                                                    field,
                                                    c_text(c"obj_path"),
                                                ),
                                            );
                                        }
                                    }
                                    key if key == (116i8 as i32) => {
                                        if ffi::std_equal(field_str, c_text(c"attack_override")) {
                                            let mut attrib_4: Ptr =
                                                ffi::ti_xml_element_first_attribute(field);
                                            while !attrib_4.is_null() {
                                                {
                                                    let tmp_5 = std::pin::pin!(Storage::<32>::new(
                                                        Some(ffi::drop_basic_string,)
                                                    ));
                                                    ffi::basic_string_assign(
                                                        ffi::map_at_2(
                                                            this.add(ITEM_ATTACK_OVERRIDES),
                                                            tmp_5.create(|dst| {
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                    ffi::ti_xml_attribute_name(
                                                                        attrib_4,
                                                                    ),
                                                                );
                                                            }),
                                                        ),
                                                        ffi::ti_xml_attribute_value(attrib_4),
                                                    );
                                                }
                                                attrib_4 = ffi::ti_xml_attribute_next(attrib_4);
                                            }
                                        } else {
                                            if ffi::std_equal(field_str, c_text(c"attachments")) {
                                                let mut attachment_el: Ptr =
                                                    ffi::ti_xml_node_first_child_element(field);
                                                while !attachment_el.is_null() {
                                                    {
                                                        let tmp_6 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        ffi::list_push_back(
                                                            this.add(ITEM_ATTACHMENTS),
                                                            tmp_6.create(|dst| {
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                    ffi::ti_xml_element_get_text(
                                                                        attachment_el,
                                                                    ),
                                                                );
                                                            }),
                                                        );
                                                    }
                                                    attachment_el =
                                                        ffi::ti_xml_node_next_sibling_element(
                                                            attachment_el,
                                                        );
                                                }
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            key if key == (103i8 as i32) => {
                                if ffi::std_equal(field_str, c_text(c"grip")) {
                                    ffi::basic_string_assign(
                                        (array_element::<104>(
                                            this.add(ITEM_ATTACHMENT),
                                            AT_GRIP as isize,
                                        ))
                                        .add(ITEM_ATTACHMENT_IK_LABEL),
                                        ffi::ti_xml_element_attribute(field, c_text(c"ik_attach")),
                                    );
                                    ffi::basic_string_assign(
                                        (array_element::<104>(
                                            this.add(ITEM_ATTACHMENT),
                                            AT_GRIP as isize,
                                        ))
                                        .add(ITEM_ATTACHMENT_ANIM),
                                        ffi::ti_xml_element_attribute(field, c_text(c"anim")),
                                    );
                                    *((array_element::<104>(
                                        this.add(ITEM_ATTACHMENT),
                                        AT_GRIP as isize,
                                    ))
                                    .add(ITEM_ATTACHMENT_EXISTS))
                                    .cast::<bool>() = true;
                                    let str_value: Ptr =
                                        ffi::ti_xml_element_attribute(field, c_text(c"anim_base"));
                                    if !str_value.is_null() {
                                        ffi::basic_string_assign(
                                            (array_element::<104>(
                                                this.add(ITEM_ATTACHMENT),
                                                AT_GRIP as isize,
                                            ))
                                            .add(ITEM_ATTACHMENT_ANIM_BASE),
                                            str_value,
                                        );
                                    }
                                    ffi::ti_xml_element_query_int_attribute(
                                        field,
                                        c_text(c"hands"),
                                        this.add(ITEM_HANDS),
                                    );
                                }
                            }
                            key if key == (108i8 as i32) => {
                                if ffi::std_equal(field_str, c_text(c"lines")) {
                                    let mut line_field: Ptr =
                                        ffi::ti_xml_node_first_child_element(field);
                                    while !line_field.is_null() {
                                        {
                                            let material_storage = std::pin::pin!(
                                                Storage::<32>::new(Some(ffi::drop_basic_string))
                                            );
                                            let material = material_storage.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    ffi::ti_xml_node_value(line_field),
                                                );
                                            });
                                            let start_storage = std::pin::pin!(Storage::<32>::new(
                                                Some(ffi::drop_basic_string)
                                            ));
                                            let start = start_storage.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    ffi::ti_xml_element_attribute(
                                                        line_field,
                                                        c_text(c"start"),
                                                    ),
                                                );
                                            });
                                            let end_storage = std::pin::pin!(Storage::<32>::new(
                                                Some(ffi::drop_basic_string)
                                            ));
                                            let end = end_storage.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    ffi::ti_xml_element_attribute(
                                                        line_field,
                                                        c_text(c"end"),
                                                    ),
                                                );
                                            });
                                            ffi::vector_resize(
                                                this.add(ITEM_LINES),
                                                (view::elements::<96>(this.add(ITEM_LINES)).len())
                                                    .wrapping_add(1i32 as u64),
                                            );
                                            let line: Ptr =
                                                view::elements::<96>(this.add(ITEM_LINES)).back();
                                            ffi::basic_string_assign_2(
                                                line.add(WEAPON_LINE_MATERIAL),
                                                material,
                                            );
                                            ffi::basic_string_assign_2(
                                                line.add(WEAPON_LINE_START),
                                                start,
                                            );
                                            ffi::basic_string_assign_2(
                                                line.add(WEAPON_LINE_END),
                                                end,
                                            );
                                        }
                                        line_field =
                                            ffi::ti_xml_node_next_sibling_element(line_field);
                                    }
                                } else {
                                    if ffi::std_equal(field_str, c_text(c"label")) {
                                        let label_cstr: Ptr = ffi::ti_xml_element_get_text(field);
                                        if !label_cstr.is_null() {
                                            ffi::basic_string_assign(
                                                this.add(ITEM_LABEL),
                                                ffi::ti_xml_element_get_text(field),
                                            );
                                        }
                                    }
                                }
                            }
                            key if key == (112i8 as i32) => {
                                if ffi::std_equal(field_str, c_text(c"points")) {
                                    let mut point_field: Ptr =
                                        ffi::ti_xml_node_first_child_element(field);
                                    while !point_field.is_null() {
                                        {
                                            let point_name_storage = std::pin::pin!(
                                                Storage::<32>::new(Some(ffi::drop_basic_string))
                                            );
                                            let point_name = point_name_storage.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    ffi::ti_xml_node_value(point_field),
                                                );
                                            });
                                            let point_storage =
                                                std::pin::pin!(Storage::<12>::new(None));
                                            let point = point_storage.create(|dst| {
                                                (view::Components::<3>::splat(0.0)).store(dst);
                                            });
                                            ffi::ti_xml_element_query_float_attribute(
                                                point_field,
                                                c_text(c"x"),
                                                point.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ),
                                            );
                                            ffi::ti_xml_element_query_float_attribute(
                                                point_field,
                                                c_text(c"y"),
                                                point.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ),
                                            );
                                            ffi::ti_xml_element_query_float_attribute(
                                                point_field,
                                                c_text(c"z"),
                                                point.wrapping_offset(
                                                    (2i32 as isize).wrapping_mul(4),
                                                ),
                                            );
                                            {
                                                let tmp_7 = std::pin::pin!(Storage::<48>::new(
                                                    Some(ffi::drop_pair)
                                                ));
                                                let tmp_8 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                tmp_8.create(|dst| {
                                                    ffi::map_insert(
                                                        dst,
                                                        this.add(ITEM_POINTS),
                                                        tmp_7.create(|dst| {
                                                            ffi::init_pair(dst, point_name, point);
                                                        }),
                                                    );
                                                });
                                            }
                                        }
                                        point_field =
                                            ffi::ti_xml_node_next_sibling_element(point_field);
                                    }
                                } else {
                                    if ffi::std_equal(field_str, c_text(c"physics")) {
                                        let sound_modifier_cstring: Ptr =
                                            ffi::ti_xml_element_attribute(
                                                field,
                                                c_text(c"sound_modifier"),
                                            );
                                        if !sound_modifier_cstring.is_null() {
                                            ffi::basic_string_assign(
                                                this.add(ITEM_SOUND_MODIFIER),
                                                sound_modifier_cstring,
                                            );
                                        }
                                        let mass_str_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let mass_str = mass_str_storage.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                ffi::ti_xml_element_attribute(
                                                    field,
                                                    c_text(c"mass"),
                                                ),
                                            );
                                        });
                                        {
                                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                                            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                                            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                                            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                                            tmp_12.create(|dst| {
                                                ffi::std_transform(
                                                    dst,
                                                    tmp_9.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::characters(mass_str).first,
                                                        );
                                                    }),
                                                    tmp_10.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::characters(mass_str).last,
                                                        );
                                                    }),
                                                    tmp_11.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::characters(mass_str).first,
                                                        );
                                                    }),
                                                    libc::tolower as *const () as Ptr,
                                                );
                                            });
                                        }
                                        let first_space: u64 =
                                            ffi::basic_string_find(mass_str, 32i8);
                                        let num_str_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let num_str = num_str_storage.create(|dst| {
                                            ffi::init_basic_string_2(dst);
                                        });
                                        if first_space != 18446744073709551615u64 {
                                            {
                                                let tmp_13 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::basic_string_assign_3(
                                                    num_str,
                                                    tmp_13.create(|dst| {
                                                        ffi::basic_string_substr(
                                                            dst,
                                                            mass_str,
                                                            0i32 as u64,
                                                            first_space,
                                                        );
                                                    }),
                                                );
                                            }
                                        } else {
                                            ffi::basic_string_assign_2(num_str, mass_str);
                                        }
                                        let type_str_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let type_str = type_str_storage.create(|dst| {
                                            ffi::init_basic_string_2(dst);
                                        });
                                        let mut convert_mult: f32 = 1.0f32;
                                        if first_space != 18446744073709551615u64 {
                                            {
                                                let tmp_14 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::basic_string_assign_3(
                                                    type_str,
                                                    tmp_14.create(|dst| {
                                                        ffi::basic_string_substr_2(
                                                            dst,
                                                            mass_str,
                                                            first_space.wrapping_add(1i32 as u64),
                                                        );
                                                    }),
                                                );
                                            }
                                            if (*(view::characters(type_str).get(0i32 as u64))
                                                .cast::<i8>()
                                                as i32)
                                                == (108i8 as i32)
                                            {
                                                let lb_to_kg: f32 = 0.454_f32;
                                                convert_mult = lb_to_kg;
                                            }
                                        }
                                        *this.add(ITEM_MASS).cast::<f32>() =
                                            (ffi::atof(view::characters(num_str).first) as f32)
                                                * convert_mult;
                                    }
                                }
                            }
                            key if key == (114i8 as i32) => {
                                if ffi::std_equal(field_str, c_text(c"range")) {
                                    ffi::ti_xml_element_query_float_attribute(
                                        field,
                                        c_text(c"extend"),
                                        this.add(ITEM_RANGE_EXTENDER),
                                    );
                                    ffi::ti_xml_element_query_float_attribute(
                                        field,
                                        c_text(c"multiply"),
                                        this.add(ITEM_RANGE_MULTIPLIER),
                                    );
                                } else {
                                    if ffi::std_equal(field_str, c_text(c"reaction_override")) {
                                        let mut child: Ptr =
                                            ffi::ti_xml_node_first_child_element(field);
                                        while !child.is_null() {
                                            {
                                                let mut attrib_5: Ptr =
                                                    ffi::ti_xml_element_first_attribute(child);
                                                let old_path_storage =
                                                    std::pin::pin!(Storage::<32>::new(Some(
                                                        ffi::drop_basic_string
                                                    ),));
                                                let old_path = old_path_storage.create(|dst| {
                                                    ffi::init_basic_string_2(dst);
                                                });
                                                let new_path_storage =
                                                    std::pin::pin!(Storage::<32>::new(Some(
                                                        ffi::drop_basic_string
                                                    ),));
                                                let new_path = new_path_storage.create(|dst| {
                                                    ffi::init_basic_string_2(dst);
                                                });
                                                while !attrib_5.is_null() {
                                                    if ffi::strcmp(
                                                        ffi::ti_xml_attribute_name(attrib_5),
                                                        c_text(c"old"),
                                                    ) == 0i32
                                                    {
                                                        ffi::basic_string_assign(
                                                            old_path,
                                                            ffi::ti_xml_attribute_value(attrib_5),
                                                        );
                                                    } else {
                                                        if ffi::strcmp(
                                                            ffi::ti_xml_attribute_name(attrib_5),
                                                            c_text(c"new"),
                                                        ) == 0i32
                                                        {
                                                            ffi::basic_string_assign(
                                                                new_path,
                                                                ffi::ti_xml_attribute_value(
                                                                    attrib_5,
                                                                ),
                                                            );
                                                        }
                                                    }
                                                    attrib_5 = ffi::ti_xml_attribute_next(attrib_5);
                                                }
                                                ffi::basic_string_assign_2(
                                                    ffi::map_at_3(
                                                        this.add(ITEM_REACTION_OVERRIDES),
                                                        old_path,
                                                    ),
                                                    new_path,
                                                );
                                            }
                                            child = ffi::ti_xml_node_next_sibling_element(child);
                                        }
                                    }
                                }
                            }
                            key if key == (115i8 as i32) => {
                                if ffi::std_equal(field_str, c_text(c"sheathe")) {
                                    ffi::basic_string_assign(
                                        (array_element::<104>(
                                            this.add(ITEM_ATTACHMENT),
                                            AT_SHEATHE as isize,
                                        ))
                                        .add(ITEM_ATTACHMENT_IK_LABEL),
                                        ffi::ti_xml_element_attribute(field, c_text(c"ik_attach")),
                                    );
                                    ffi::basic_string_assign(
                                        (array_element::<104>(
                                            this.add(ITEM_ATTACHMENT),
                                            AT_SHEATHE as isize,
                                        ))
                                        .add(ITEM_ATTACHMENT_ANIM),
                                        ffi::ti_xml_element_attribute(field, c_text(c"anim")),
                                    );
                                    let str2: Ptr =
                                        ffi::ti_xml_element_attribute(field, c_text(c"contains"));
                                    if !str2.is_null() {
                                        ffi::basic_string_assign(this.add(ITEM_CONTAINS), str2);
                                    }
                                    *((array_element::<104>(
                                        this.add(ITEM_ATTACHMENT),
                                        AT_SHEATHE as isize,
                                    ))
                                    .add(ITEM_ATTACHMENT_EXISTS))
                                    .cast::<bool>() = true;
                                    let str_value_2: Ptr =
                                        ffi::ti_xml_element_attribute(field, c_text(c"anim_base"));
                                    if !str_value_2.is_null() {
                                        ffi::basic_string_assign(
                                            (array_element::<104>(
                                                this.add(ITEM_ATTACHMENT),
                                                AT_SHEATHE as isize,
                                            ))
                                            .add(ITEM_ATTACHMENT_ANIM_BASE),
                                            str_value_2,
                                        );
                                    }
                                }
                            }
                            key if key == (116i8 as i32) => {
                                if ffi::std_equal(field_str, c_text(c"type")) {
                                    if ffi::strcmp(
                                        ffi::ti_xml_element_get_text(field),
                                        c_text(c"weapon"),
                                    ) == 0i32
                                    {
                                        *this.add(ITEM_TYPE).cast::<u32>() = WEAPON;
                                    } else {
                                        if ffi::strcmp(
                                            ffi::ti_xml_element_get_text(field),
                                            c_text(c"misc"),
                                        ) == 0i32
                                        {
                                            *this.add(ITEM_TYPE).cast::<u32>() = MISC;
                                        } else {
                                            if ffi::strcmp(
                                                ffi::ti_xml_element_get_text(field),
                                                c_text(c"collectable"),
                                            ) == 0i32
                                            {
                                                *this.add(ITEM_TYPE).cast::<u32>() = COLLECTABLE;
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            0i32
        } else {
            2i32
        }
    }
}

// Item::GetLoadErrorString
pub(crate) unsafe extern "C" fn item_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(ITEM_SUB_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                _ => c_text(c"Unknown error"),
            }
        }
    }
}

// Item::Unload
pub(crate) unsafe extern "C" fn item_unload(_this: Ptr) {
    {}
}

// Item::ReportLoad
pub(crate) unsafe extern "C" fn item_report_load(_this: Ptr) {
    {}
}

// Item::GetObjPath
pub(crate) unsafe extern "C" fn item_get_obj_path(this: Ptr) -> Ptr {
    unsafe { this.add(ITEM_OBJ_PATH) }
}

// Item::GetItemType
pub(crate) unsafe extern "C" fn item_get_item_type(this: Ptr) -> u32 {
    unsafe { *this.add(ITEM_TYPE).cast::<u32>() }
}

// Item::GetNumHands
pub(crate) unsafe extern "C" fn item_get_num_hands(this: Ptr) -> i32 {
    unsafe { *this.add(ITEM_HANDS).cast::<i32>() }
}

// Item::HasAttachment
pub(crate) unsafe extern "C" fn item_has_attachment(this: Ptr, type_value: u32) -> bool {
    unsafe {
        *((array_element::<104>(this.add(ITEM_ATTACHMENT), type_value as isize))
            .add(ITEM_ATTACHMENT_EXISTS))
        .cast::<bool>()
    }
}

// Item::GetIKAttach
pub(crate) unsafe extern "C" fn item_get_ik_attach(this: Ptr, type_value: u32) -> Ptr {
    unsafe {
        (array_element::<104>(this.add(ITEM_ATTACHMENT), type_value as isize))
            .add(ITEM_ATTACHMENT_IK_LABEL)
    }
}

// Item::GetContains
pub(crate) unsafe extern "C" fn item_get_contains(this: Ptr) -> Ptr {
    unsafe { this.add(ITEM_CONTAINS) }
}

// Item::GetAttachAnimPath
pub(crate) unsafe extern "C" fn item_get_attach_anim_path(this: Ptr, type_value: u32) -> Ptr {
    unsafe {
        (array_element::<104>(this.add(ITEM_ATTACHMENT), type_value as isize))
            .add(ITEM_ATTACHMENT_ANIM)
    }
}

// Item::GetMass
pub(crate) unsafe extern "C" fn item_get_mass(this: Ptr) -> f32 {
    unsafe { *this.add(ITEM_MASS).cast::<f32>() }
}

// Item::GetAnimOverride
pub(crate) unsafe extern "C" fn item_get_anim_override(this: Ptr, anim: Ptr) -> Ptr {
    unsafe { ffi::map_at_3(this.add(ITEM_ANIM_OVERRIDES), anim) }
}

// Item::HasAnimOverride
pub(crate) unsafe extern "C" fn item_has_anim_override(this: Ptr, anim: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                tmp.create(|dst| {
                    ffi::map_find(dst, this.add(ITEM_ANIM_OVERRIDES), anim);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(ITEM_ANIM_OVERRIDES));
                }),
            )
        }
    }
}

// Item::GetAnimBlend
pub(crate) unsafe extern "C" fn item_get_anim_blend(this: Ptr, anim: Ptr) -> Ptr {
    unsafe { ffi::map_at_3(this.add(ITEM_ANIM_BLEND), anim) }
}

// Item::HasAnimBlend
pub(crate) unsafe extern "C" fn item_has_anim_blend(this: Ptr, anim: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                tmp.create(|dst| {
                    ffi::map_find(dst, this.add(ITEM_ANIM_BLEND), anim);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(ITEM_ANIM_BLEND));
                }),
            )
        }
    }
}

// Item::HasAttackOverride
pub(crate) unsafe extern "C" fn item_has_attack_override(this: Ptr, anim: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                tmp.create(|dst| {
                    ffi::map_find(dst, this.add(ITEM_ATTACK_OVERRIDES), anim);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(ITEM_ATTACK_OVERRIDES));
                }),
            )
        }
    }
}

// Item::HasReactionOverride
pub(crate) unsafe extern "C" fn item_has_reaction_override(this: Ptr, anim: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                tmp.create(|dst| {
                    ffi::map_find(dst, this.add(ITEM_REACTION_OVERRIDES), anim);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(ITEM_REACTION_OVERRIDES));
                }),
            )
        }
    }
}

// Item::GetAttackOverride
pub(crate) unsafe extern "C" fn item_get_attack_override(this: Ptr, anim: Ptr) -> Ptr {
    unsafe { ffi::map_at_3(this.add(ITEM_ATTACK_OVERRIDES), anim) }
}

// Item::GetReactionOverride
pub(crate) unsafe extern "C" fn item_get_reaction_override(this: Ptr, anim: Ptr) -> Ptr {
    unsafe { ffi::map_at_3(this.add(ITEM_REACTION_OVERRIDES), anim) }
}

// Item::GetRangeExtender
pub(crate) unsafe extern "C" fn item_get_range_extender(this: Ptr) -> f32 {
    unsafe { *this.add(ITEM_RANGE_EXTENDER).cast::<f32>() }
}

// Item::GetRangeMultiplier
pub(crate) unsafe extern "C" fn item_get_range_multiplier(this: Ptr) -> f32 {
    unsafe { *this.add(ITEM_RANGE_MULTIPLIER).cast::<f32>() }
}

// Item::GetAttachAnimBasePath
pub(crate) unsafe extern "C" fn item_get_attach_anim_base_path(this: Ptr, type_value: u32) -> Ptr {
    unsafe {
        (array_element::<104>(this.add(ITEM_ATTACHMENT), type_value as isize))
            .add(ITEM_ATTACHMENT_ANIM_BASE)
    }
}

// Item::GetPoint
pub(crate) unsafe extern "C" fn item_get_point(this: Ptr, name: Ptr) -> crate::view::Components<3> {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_rb_tree_const_iterator(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::rb_tree_const_iterator_assign(
                iter,
                tmp_2.create(|dst| {
                    ffi::init_rb_tree_const_iterator_2(
                        dst,
                        tmp.create(|dst| {
                            ffi::map_find_2(dst, this.add(ITEM_POINTS), name);
                        }),
                    );
                }),
            );
        }
        if {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp_4.create(|dst| {
                    ffi::init_rb_tree_const_iterator_2(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::map_end_2(dst, this.add(ITEM_POINTS));
                        }),
                    );
                }),
            )
        } {
            crate::view::Components::<3>::load(
                ffi::rb_tree_const_iterator_get(iter).add(PAIR_SECOND),
            )
        } else {
            view::Components::<3>([0.0f32, 0.0f32, 0.0f32])
        }
    }
}

// Item::GetNumLines
pub(crate) unsafe extern "C" fn item_get_num_lines(this: Ptr) -> u64 {
    unsafe { view::elements::<96>(this.add(ITEM_LINES)).len() }
}

// Item::GetLineStart
pub(crate) unsafe extern "C" fn item_get_line_start(this: Ptr, which: i32) -> Ptr {
    unsafe {
        ffi::map_at_4(
            this.add(ITEM_POINTS),
            (view::elements::<96>(this.add(ITEM_LINES)).get(which as u64)).add(WEAPON_LINE_START),
        )
    }
}

// Item::GetLineEnd
pub(crate) unsafe extern "C" fn item_get_line_end(this: Ptr, which: i32) -> Ptr {
    unsafe {
        ffi::map_at_4(
            this.add(ITEM_POINTS),
            (view::elements::<96>(this.add(ITEM_LINES)).get(which as u64)).add(WEAPON_LINE_END),
        )
    }
}

// Item::GetLineMaterial
pub(crate) unsafe extern "C" fn item_get_line_material(this: Ptr, which: i32) -> Ptr {
    unsafe {
        (view::elements::<96>(this.add(ITEM_LINES)).get(which as u64)).add(WEAPON_LINE_MATERIAL)
    }
}

// Item::GetAnimOverrideFlags
pub(crate) unsafe extern "C" fn item_get_anim_override_flags(this: Ptr, anim: Ptr) -> i8 {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            iter_storage.create(|dst| {
                ffi::init_rb_tree_const_iterator_3(
                    dst,
                    tmp.create(|dst| {
                        ffi::map_find_3(dst, this.add(ITEM_ANIM_OVERRIDE_FLAGS), anim);
                    }),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                iter,
                tmp_3.create(|dst| {
                    ffi::init_rb_tree_const_iterator_3(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::map_end_3(dst, this.add(ITEM_ANIM_OVERRIDE_FLAGS));
                        }),
                    );
                }),
            )
        } {
            *(ffi::map_at_5(this.add(ITEM_ANIM_OVERRIDE_FLAGS), anim)).cast::<i8>()
        } else {
            0i32 as i8
        }
    }
}

// Item::ReturnPaths
pub(crate) unsafe extern "C" fn item_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"item "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        {
            let range1: Ptr = this.add(ITEM_ATTACHMENT);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((4i64 as isize) * 104);
            while begin1 != end1 {
                {
                    let i: Ptr = begin1;
                    {
                        if *i.add(ITEM_ATTACHMENT_EXISTS).cast::<bool>() {
                            {
                                let tmp_3 =
                                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                                ffi::asset_info_return_paths(
                                    ffi::asset_ref_get(tmp_3.create(|dst| {
                                        ffi::return_animation_asset_ref(
                                            dst,
                                            i.add(ITEM_ATTACHMENT_ANIM),
                                        );
                                    })),
                                    path_set,
                                );
                            }
                            if !(view::characters(i.add(ITEM_ATTACHMENT_ANIM_BASE)).is_empty()) {
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<16>::new(Some(
                                        ffi::drop_asset_ref
                                    )));
                                    ffi::asset_info_return_paths(
                                        ffi::asset_ref_get(tmp_4.create(|dst| {
                                            ffi::return_animation_asset_ref(
                                                dst,
                                                i.add(ITEM_ATTACHMENT_ANIM_BASE),
                                            );
                                        })),
                                        path_set,
                                    );
                                }
                            }
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 104);
            }
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
            ffi::object_file_return_paths(
                ffi::asset_ref_get_2(tmp_5.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        this.add(ITEM_OBJ_PATH),
                    );
                })),
                path_set,
            );
        }
        {
            let range1_2: Ptr = this.add(ITEM_ANIM_OVERRIDES);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end(dst, range1_2);
            });
            while ffi::std_different(begin1_2, end1_2) {
                {
                    let anim_override: Ptr = ffi::rb_tree_iterator_star(begin1_2);
                    {
                        {
                            let tmp_6 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_info_return_paths(
                                ffi::asset_ref_get(tmp_6.create(|dst| {
                                    ffi::return_animation_asset_ref(
                                        dst,
                                        anim_override.add(PAIR_SECOND_2),
                                    );
                                })),
                                path_set,
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1_2);
            }
        }
        {
            let range1_3: Ptr = this.add(ITEM_ANIM_BLEND);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::map_begin(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::map_end(dst, range1_3);
            });
            while ffi::std_different(begin1_3, end1_3) {
                {
                    let iter: Ptr = ffi::rb_tree_iterator_star(begin1_3);
                    {
                        {
                            let tmp_7 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_info_return_paths(
                                ffi::asset_ref_get(tmp_7.create(|dst| {
                                    ffi::return_animation_asset_ref(dst, iter.add(PAIR_SECOND_2));
                                })),
                                path_set,
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1_3);
            }
        }
        {
            let range1_4: Ptr = this.add(ITEM_ATTACK_OVERRIDES);
            let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                ffi::map_begin(dst, range1_4);
            });
            let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                ffi::map_end(dst, range1_4);
            });
            while ffi::std_different(begin1_4, end1_4) {
                {
                    let attack_override: Ptr = ffi::rb_tree_iterator_star(begin1_4);
                    {
                        {
                            let tmp_8 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                            ffi::attack_return_paths(
                                ffi::asset_ref_get_3(tmp_8.create(|dst| {
                                    ffi::asset_manager_load_sync_2(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        attack_override.add(PAIR_SECOND_2),
                                    );
                                })),
                                path_set,
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1_4);
            }
        }
        {
            let range1_5: Ptr = this.add(ITEM_REACTION_OVERRIDES);
            let begin1_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_5 = begin1_5_storage.create(|dst| {
                ffi::map_begin(dst, range1_5);
            });
            let end1_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_5 = end1_5_storage.create(|dst| {
                ffi::map_end(dst, range1_5);
            });
            while ffi::std_different(begin1_5, end1_5) {
                {
                    let reaction_override: Ptr = ffi::rb_tree_iterator_star(begin1_5);
                    {
                        {
                            let tmp_9 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
                            ffi::reaction_return_paths(
                                ffi::asset_ref_get_4(tmp_9.create(|dst| {
                                    ffi::asset_manager_load_sync_3(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        reaction_override.add(PAIR_SECOND_2),
                                    );
                                })),
                                path_set,
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1_5);
            }
        }
    }
}

// Item::GetSoundModifier
pub(crate) unsafe extern "C" fn item_get_sound_modifier(this: Ptr) -> Ptr {
    unsafe { this.add(ITEM_SOUND_MODIFIER) }
}

// Item::GetAttachmentList
pub(crate) unsafe extern "C" fn item_get_attachment_list(this: Ptr) -> Ptr {
    unsafe { this.add(ITEM_ATTACHMENTS) }
}

// Item::GetLabel
pub(crate) unsafe extern "C" fn item_get_label(this: Ptr) -> Ptr {
    unsafe { this.add(ITEM_LABEL) }
}

// Item::NewLoader
pub(crate) unsafe extern "C" fn item_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::item() }
}

crate::view::nodes::record!(AttachmentStorage,104,{exists:crate::view::nodes::Byte,label:crate::view::nodes::Text,animation:crate::view::nodes::Text,base:crate::view::nodes::Text});

crate::asset::lifetime::asset!(
    "4Item", crate::asset::assetinfobase::INFO, 968;
    super::item_report_load, super::item_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::item_return_paths;
    members {
        64 => super::AttachmentStorage,
        168 => super::AttachmentStorage,
        272 => super::AttachmentStorage,
        376 => super::AttachmentStorage,
        480 => crate::asset::lifetime::TextList,
        504 => crate::view::nodes::Text,
        536 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Point>,
        584 => crate::view::nodes::Entries<crate::view::records::geometry::WeaponLine>,
        608 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Text>,
        656 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Text>,
        704 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Byte>,
        752 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Text>,
        800 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Text>,
        848 => crate::view::nodes::Text,
        880 => crate::view::nodes::Text,
        912 => crate::view::nodes::Text,
    }
    initialize super::initialize_item_item;
);
