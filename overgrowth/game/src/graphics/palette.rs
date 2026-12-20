//! Graphics/palette from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: palette.cpp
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
#[path = "bindings/palette.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const LABELED_COLOR_LABEL: usize = 0;
const LABELED_COLOR_COLOR: usize = 32;
const LABELED_COLOR_CHANNEL: usize = 44;

// ReadPaletteFromRAM
pub(crate) unsafe extern "C" fn read_palette_from_ram(palette: Ptr, data: Ptr) {
    unsafe {
        let mut index: i32 = 0i32;
        let mut num_colors: i32 = 0i32;
        ffi::memread(
            (&raw mut num_colors).cast::<u8>(),
            4u64,
            1i32 as u64,
            data,
            (&raw mut index).cast::<u8>(),
        );
        ffi::vector_resize(palette, num_colors as u64);
        {
            let mut i: i32 = 0i32;
            while i < num_colors {
                {
                    let lc: Ptr = view::elements::<48>(palette).get(i as u64);
                    let mut str_len: i32 = 0i32;
                    ffi::memread(
                        (&raw mut str_len).cast::<u8>(),
                        4u64,
                        1i32 as u64,
                        data,
                        (&raw mut index).cast::<u8>(),
                    );
                    ffi::basic_string_resize(lc.add(LABELED_COLOR_LABEL), str_len as u64);
                    ffi::memread(
                        view::characters(lc.add(LABELED_COLOR_LABEL)).get(0i32 as u64),
                        1u64,
                        str_len as u64,
                        data,
                        (&raw mut index).cast::<u8>(),
                    );
                    ffi::memread(
                        lc.add(LABELED_COLOR_COLOR),
                        12u64,
                        1i32 as u64,
                        data,
                        (&raw mut index).cast::<u8>(),
                    );
                    ffi::memread(
                        lc.add(LABELED_COLOR_CHANNEL),
                        1u64,
                        1i32 as u64,
                        data,
                        (&raw mut index).cast::<u8>(),
                    );
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// WritePaletteToRAM
pub(crate) unsafe extern "C" fn write_palette_to_ram(palette: Ptr, data: Ptr) {
    unsafe {
        let mut num_colors: i32 = view::elements::<48>(palette).len() as i32;
        ffi::memwrite((&raw mut num_colors).cast::<u8>(), 4u64, 1i32 as u64, data);
        {
            let mut i: i32 = 0i32;
            while i < num_colors {
                {
                    let lc: Ptr = view::elements::<48>(palette).get(i as u64);
                    let mut str_len: i32 =
                        view::characters(lc.add(LABELED_COLOR_LABEL)).len() as i32;
                    ffi::memwrite((&raw mut str_len).cast::<u8>(), 4u64, 1i32 as u64, data);
                    ffi::memwrite(
                        view::characters(lc.add(LABELED_COLOR_LABEL)).get(0i32 as u64),
                        1u64,
                        str_len as u64,
                        data,
                    );
                    ffi::memwrite(lc.add(LABELED_COLOR_COLOR), 12u64, 1i32 as u64, data);
                    ffi::memwrite(lc.add(LABELED_COLOR_CHANNEL), 1u64, 1i32 as u64, data);
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// WritePaletteToXML
pub(crate) unsafe extern "C" fn write_palette_to_xml(palette: Ptr, palette_el: Ptr) {
    unsafe {
        {
            let range1: Ptr = palette;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        let color_el: Ptr = ffi::new_ti_xml_element(c_text(c"Color"));
                        ffi::ti_xml_node_link_end_child(palette_el, color_el);
                        let label: Ptr = i.add(LABELED_COLOR_LABEL);
                        let color: Ptr = i.add(LABELED_COLOR_COLOR);
                        let channel: Ptr = i.add(LABELED_COLOR_CHANNEL);
                        ffi::ti_xml_element_set_attribute(
                            color_el,
                            c_text(c"label"),
                            view::characters(label).first,
                        );
                        ffi::ti_xml_element_set_attribute_2(
                            color_el,
                            c_text(c"channel"),
                            *channel.cast::<i8>() as i32,
                        );
                        ffi::ti_xml_element_set_double_attribute(
                            color_el,
                            c_text(c"red"),
                            *(color.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                                as f64,
                        );
                        ffi::ti_xml_element_set_double_attribute(
                            color_el,
                            c_text(c"green"),
                            *(color.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                                as f64,
                        );
                        ffi::ti_xml_element_set_double_attribute(
                            color_el,
                            c_text(c"blue"),
                            *(color.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                                as f64,
                        );
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// ReadPaletteFromXML
pub(crate) unsafe extern "C" fn read_palette_from_xml(palette: Ptr, palette_el: Ptr) {
    unsafe {
        let mut color_el: Ptr = ffi::ti_xml_node_first_child_element(palette_el, c_text(c"Color"));
        while !color_el.is_null() {
            let lc_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_labeled_color)));
            let lc = lc_storage.create(|dst| {
                ffi::init_labeled_color(dst);
            });
            let color: Ptr = lc.add(LABELED_COLOR_COLOR);
            let label: Ptr = lc.add(LABELED_COLOR_LABEL);
            let channel: Ptr = lc.add(LABELED_COLOR_CHANNEL);
            ffi::ti_xml_element_query_float_attribute(
                color_el,
                c_text(c"red"),
                color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
            );
            ffi::ti_xml_element_query_float_attribute(
                color_el,
                c_text(c"green"),
                color.wrapping_offset((1i32 as isize).wrapping_mul(4)),
            );
            ffi::ti_xml_element_query_float_attribute(
                color_el,
                c_text(c"blue"),
                color.wrapping_offset((2i32 as isize).wrapping_mul(4)),
            );
            let mut channel_int: i32 = 0i32;
            ffi::ti_xml_element_query_int_attribute(
                color_el,
                c_text(c"channel"),
                (&raw mut channel_int).cast::<u8>(),
            );
            *channel.cast::<i8>() = channel_int as i8;
            let c: Ptr = ffi::ti_xml_element_attribute(color_el, c_text(c"label"));
            if !c.is_null() {
                ffi::basic_string_assign(label, c);
            }
            if !view::characters(label).is_empty() && ((*channel.cast::<i8>() as i32) < 5i32) {
                ffi::vector_push_back(palette, lc);
            }
            color_el = ffi::ti_xml_node_next_sibling_element(color_el);
        }
    }
}
