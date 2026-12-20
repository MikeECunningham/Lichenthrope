//! Game/color_tint_component from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: color_tint_component.cpp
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
#[path = "bindings/color_tint_component.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const COLOR_TINT_COMPONENT_TINT: usize = 12;
const VEC3_ENTRIES: usize = 0;
const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const COLOR_TINT_COMPONENT_OVERBRIGHT: usize = 24;
const TIXML_SUCCESS: u32 = 0u32;
const EDF_COLOR: u32 = 6u32;
const EDF_OVERBRIGHT: u32 = 7u32;
const SET_COLOR: u32 = 4u32;
const SET_OVERBRIGHT: u32 = 5u32;

// ColorTintComponent::LoadDescriptionFromXML
pub(crate) unsafe extern "C" fn color_tint_component_load_description_from_xml(desc: Ptr, el: Ptr) {
    unsafe {
        let mut dval: f64 = 0.0f64;
        let color_tint_storage = std::pin::pin!(Storage::<12>::new(None));
        let color_tint = color_tint_storage.create(|dst| {
            (view::Components::<3>::splat(1.0f32)).store(dst);
        });
        let mut overbright: f32 = 0.0f32;
        if ffi::ti_xml_element_query_double_attribute(
            el,
            c_text(c"color_r"),
            (&raw mut dval).cast::<u8>(),
        ) == (TIXML_SUCCESS as i32)
        {
            *(color_tint.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() =
                dval as f32;
        }
        if ffi::ti_xml_element_query_double_attribute(
            el,
            c_text(c"color_g"),
            (&raw mut dval).cast::<u8>(),
        ) == (TIXML_SUCCESS as i32)
        {
            *(color_tint.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() =
                dval as f32;
        }
        if ffi::ti_xml_element_query_double_attribute(
            el,
            c_text(c"color_b"),
            (&raw mut dval).cast::<u8>(),
        ) == (TIXML_SUCCESS as i32)
        {
            *(color_tint.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>() =
                dval as f32;
        }
        if ffi::ti_xml_element_query_double_attribute(
            el,
            c_text(c"overbright"),
            (&raw mut dval).cast::<u8>(),
        ) == (TIXML_SUCCESS as i32)
        {
            overbright = dval as f32;
        }
        let mut max_val: f32 = 0.0f32;
        {
            let mut i: i32 = 0i32;
            while i < 3i32 {
                {
                    if *(color_tint.wrapping_offset((i as isize).wrapping_mul(4))).cast::<f32>()
                        > max_val
                    {
                        max_val = *(color_tint.wrapping_offset((i as isize).wrapping_mul(4)))
                            .cast::<f32>();
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if max_val > 1.0f32 {
            {
                let mut i_2: i32 = 0i32;
                while i_2 < 3i32 {
                    {
                        {
                            let place = color_tint.wrapping_offset((i_2 as isize).wrapping_mul(4));
                            *place.cast::<f32>() = *place.cast::<f32>() / max_val;
                        };
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
            overbright = overbright + ((max_val - 1.0f32) / 0.3_f32);
        }
        ffi::entity_description_add_vec3(desc, EDF_COLOR, color_tint);
        ffi::entity_description_add_float(desc, EDF_OVERBRIGHT, (&raw mut overbright).cast::<u8>());
    }
}

// ColorTintComponent::SetFromDescription
pub(crate) unsafe extern "C" fn color_tint_component_set_from_description(this: Ptr, desc: Ptr) {
    unsafe {
        {
            let range1: Ptr = desc.add(ENTITY_DESCRIPTION_FIELDS);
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
                    let field: Ptr = view::cursor(begin1);
                    {
                        {
                            match *field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>() {
                                key if key == (EDF_COLOR as i32) => {
                                    ffi::memread(
                                        this.add(COLOR_TINT_COMPONENT_TINT).add(VEC3_ENTRIES),
                                        4u64,
                                        3i32 as u64,
                                        field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                    );
                                }
                                key if key == (EDF_OVERBRIGHT as i32) => {
                                    ffi::memread(
                                        this.add(COLOR_TINT_COMPONENT_OVERBRIGHT),
                                        4u64,
                                        1i32 as u64,
                                        field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                    );
                                }
                                _ => {}
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
    }
}

// ColorTintComponent::SaveToXML
pub(crate) unsafe extern "C" fn color_tint_component_save_to_xml(this: Ptr, el: Ptr) {
    unsafe {
        ffi::ti_xml_element_set_double_attribute(
            el,
            c_text(c"color_r"),
            *(this
                .add(COLOR_TINT_COMPONENT_TINT)
                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
            .cast::<f32>() as f64,
        );
        ffi::ti_xml_element_set_double_attribute(
            el,
            c_text(c"color_g"),
            *(this
                .add(COLOR_TINT_COMPONENT_TINT)
                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
            .cast::<f32>() as f64,
        );
        ffi::ti_xml_element_set_double_attribute(
            el,
            c_text(c"color_b"),
            *(this
                .add(COLOR_TINT_COMPONENT_TINT)
                .wrapping_offset((2i32 as isize).wrapping_mul(4)))
            .cast::<f32>() as f64,
        );
        ffi::ti_xml_element_set_double_attribute(
            el,
            c_text(c"overbright"),
            *this.add(COLOR_TINT_COMPONENT_OVERBRIGHT).cast::<f32>() as f64,
        );
    }
}

// ColorTintComponent::AddToDescription
pub(crate) unsafe extern "C" fn color_tint_component_add_to_description(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::entity_description_add_vec3(desc, EDF_COLOR, this.add(COLOR_TINT_COMPONENT_TINT));
        ffi::entity_description_add_float(
            desc,
            EDF_OVERBRIGHT,
            this.add(COLOR_TINT_COMPONENT_OVERBRIGHT),
        );
    }
}

// ColorTintComponent::ReceiveObjectMessageVAList
pub(crate) unsafe extern "C" fn color_tint_component_receive_object_message_va_list(
    this: Ptr,
    type_value: u32,
    args: Ptr,
) {
    unsafe {
        {
            match type_value as i32 {
                key if key == (SET_COLOR as i32) => {
                    view::Components::<3>::load(ffi::next_vec3(args))
                        .store(this.add(COLOR_TINT_COMPONENT_TINT));
                }
                key if key == (SET_OVERBRIGHT as i32) => {
                    *this.add(COLOR_TINT_COMPONENT_OVERBRIGHT).cast::<f32>() =
                        *ffi::next_float(args).cast::<f32>();
                }
                _ => {}
            }
        }
    }
}

pub(crate) mod lifetime;
