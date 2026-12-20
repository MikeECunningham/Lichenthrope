//! Game/detailobjectlayer from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: detailobjectlayer.cpp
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
#[path = "bindings/detailobjectlayer.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text};

const DETAIL_OBJECT_LAYER_OBJ_PATH: usize = 0;
const DETAIL_OBJECT_LAYER_WEIGHT_PATH: usize = 32;
const DETAIL_OBJECT_LAYER_DENSITY: usize = 64;
const DETAIL_OBJECT_LAYER_NORMAL_CONFORM: usize = 68;
const DETAIL_OBJECT_LAYER_MIN_EMBED: usize = 72;
const DETAIL_OBJECT_LAYER_MAX_EMBED: usize = 76;
const DETAIL_OBJECT_LAYER_MIN_SCALE: usize = 80;
const DETAIL_OBJECT_LAYER_MAX_SCALE: usize = 84;
const DETAIL_OBJECT_LAYER_VIEW_DIST: usize = 88;
const DETAIL_OBJECT_LAYER_OVERBRIGHT: usize = 96;
const DETAIL_OBJECT_LAYER_JITTER_DEGREES: usize = 92;
const DETAIL_OBJECT_LAYER_TINT_WEIGHT: usize = 100;
const DETAIL_OBJECT_LAYER_COLLISION_TYPE: usize = 104;
const STATIC_VALUE: u32 = 1u32;
const PLANT: u32 = 2u32;
const NONE: u32 = 0u32;

// ReadDetailObjectLayerXML
pub(crate) unsafe extern "C" fn read_detail_object_layer_xml(
    output: Ptr,
    detail_object_element: Ptr,
) -> Ptr {
    unsafe {
        let detail_object_layer_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_detail_object_layer)));
        let detail_object_layer = detail_object_layer_storage.create(|dst| {
            ffi::init_detail_object_layer(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                detail_object_layer.add(DETAIL_OBJECT_LAYER_OBJ_PATH),
                tmp.create(|dst| {
                    ffi::sanitize_path(
                        dst,
                        ffi::ti_xml_element_attribute(detail_object_element, c_text(c"obj_path")),
                    );
                }),
            );
        }
        {
            let str_value: Ptr =
                ffi::ti_xml_element_attribute(detail_object_element, c_text(c"weight_path"));
            if !str_value.is_null() {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        detail_object_layer.add(DETAIL_OBJECT_LAYER_WEIGHT_PATH),
                        tmp_2.create(|dst| {
                            ffi::sanitize_path(
                                dst,
                                ffi::ti_xml_element_attribute(
                                    detail_object_element,
                                    c_text(c"weight_path"),
                                ),
                            );
                        }),
                    );
                }
            }
        }
        ffi::ti_xml_element_query_float_attribute(
            detail_object_element,
            c_text(c"density"),
            detail_object_layer.add(DETAIL_OBJECT_LAYER_DENSITY),
        );
        ffi::ti_xml_element_query_float_attribute(
            detail_object_element,
            c_text(c"normal_conform"),
            detail_object_layer.add(DETAIL_OBJECT_LAYER_NORMAL_CONFORM),
        );
        ffi::ti_xml_element_query_float_attribute(
            detail_object_element,
            c_text(c"min_embed"),
            detail_object_layer.add(DETAIL_OBJECT_LAYER_MIN_EMBED),
        );
        ffi::ti_xml_element_query_float_attribute(
            detail_object_element,
            c_text(c"max_embed"),
            detail_object_layer.add(DETAIL_OBJECT_LAYER_MAX_EMBED),
        );
        ffi::ti_xml_element_query_float_attribute(
            detail_object_element,
            c_text(c"min_scale"),
            detail_object_layer.add(DETAIL_OBJECT_LAYER_MIN_SCALE),
        );
        ffi::ti_xml_element_query_float_attribute(
            detail_object_element,
            c_text(c"max_scale"),
            detail_object_layer.add(DETAIL_OBJECT_LAYER_MAX_SCALE),
        );
        ffi::ti_xml_element_query_float_attribute(
            detail_object_element,
            c_text(c"view_distance"),
            detail_object_layer.add(DETAIL_OBJECT_LAYER_VIEW_DIST),
        );
        ffi::ti_xml_element_query_float_attribute(
            detail_object_element,
            c_text(c"overbright"),
            detail_object_layer.add(DETAIL_OBJECT_LAYER_OVERBRIGHT),
        );
        ffi::ti_xml_element_query_float_attribute(
            detail_object_element,
            c_text(c"jitter_degrees"),
            detail_object_layer.add(DETAIL_OBJECT_LAYER_JITTER_DEGREES),
        );
        ffi::ti_xml_element_query_float_attribute(
            detail_object_element,
            c_text(c"tint_weight"),
            detail_object_layer.add(DETAIL_OBJECT_LAYER_TINT_WEIGHT),
        );
        {
            let chr: Ptr =
                ffi::ti_xml_element_attribute(detail_object_element, c_text(c"collision_type"));
            if !chr.is_null() {
                let str_value_2_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let str_value_2 = str_value_2_storage.create(|dst| {
                    ffi::init_basic_string(dst, chr);
                });
                if ffi::std_equal(str_value_2, c_text(c"static")) {
                    *detail_object_layer
                        .add(DETAIL_OBJECT_LAYER_COLLISION_TYPE)
                        .cast::<u32>() = STATIC_VALUE;
                } else {
                    if ffi::std_equal(str_value_2, c_text(c"plant")) {
                        *detail_object_layer
                            .add(DETAIL_OBJECT_LAYER_COLLISION_TYPE)
                            .cast::<u32>() = PLANT;
                    }
                }
            }
        }
        ffi::init_detail_object_layer_2(output, detail_object_layer);
        output
    }
}

// DetailObjectLayer::operator==
pub(crate) unsafe extern "C" fn detail_object_layer_equal(this: Ptr, other: Ptr) -> bool {
    unsafe {
        (((((((((ffi::std_equal_2(
            this.add(DETAIL_OBJECT_LAYER_OBJ_PATH),
            other.add(DETAIL_OBJECT_LAYER_OBJ_PATH),
        ) && ffi::std_equal_2(
            this.add(DETAIL_OBJECT_LAYER_WEIGHT_PATH),
            other.add(DETAIL_OBJECT_LAYER_WEIGHT_PATH),
        )) && (*this.add(DETAIL_OBJECT_LAYER_DENSITY).cast::<f32>()
            == *other.add(DETAIL_OBJECT_LAYER_DENSITY).cast::<f32>()))
            && (*this.add(DETAIL_OBJECT_LAYER_MIN_EMBED).cast::<f32>()
                == *other.add(DETAIL_OBJECT_LAYER_MIN_EMBED).cast::<f32>()))
            && (*this.add(DETAIL_OBJECT_LAYER_MAX_EMBED).cast::<f32>()
                == *other.add(DETAIL_OBJECT_LAYER_MAX_EMBED).cast::<f32>()))
            && (*this.add(DETAIL_OBJECT_LAYER_MIN_SCALE).cast::<f32>()
                == *other.add(DETAIL_OBJECT_LAYER_MIN_SCALE).cast::<f32>()))
            && (*this.add(DETAIL_OBJECT_LAYER_MAX_SCALE).cast::<f32>()
                == *other.add(DETAIL_OBJECT_LAYER_MAX_SCALE).cast::<f32>()))
            && (*this.add(DETAIL_OBJECT_LAYER_VIEW_DIST).cast::<f32>()
                == *other.add(DETAIL_OBJECT_LAYER_VIEW_DIST).cast::<f32>()))
            && (*this.add(DETAIL_OBJECT_LAYER_NORMAL_CONFORM).cast::<f32>()
                == *other.add(DETAIL_OBJECT_LAYER_NORMAL_CONFORM).cast::<f32>()))
            && (*this.add(DETAIL_OBJECT_LAYER_OVERBRIGHT).cast::<f32>()
                == *other.add(DETAIL_OBJECT_LAYER_OVERBRIGHT).cast::<f32>()))
            && (*this.add(DETAIL_OBJECT_LAYER_JITTER_DEGREES).cast::<f32>()
                == *other.add(DETAIL_OBJECT_LAYER_JITTER_DEGREES).cast::<f32>())
    }
}

// DetailObjectLayer::DetailObjectLayer
pub(crate) unsafe extern "C" fn initialize_detail_object_layer_detail_object_layer(this: Ptr) {
    unsafe {
        ffi::init_basic_string_2(this.add(DETAIL_OBJECT_LAYER_OBJ_PATH));
        ffi::init_basic_string_2(this.add(DETAIL_OBJECT_LAYER_WEIGHT_PATH));
        *this.add(DETAIL_OBJECT_LAYER_DENSITY).cast::<f32>() = 1.0f32;
        *this.add(DETAIL_OBJECT_LAYER_NORMAL_CONFORM).cast::<f32>() = 0.0f32;
        *this.add(DETAIL_OBJECT_LAYER_MIN_EMBED).cast::<f32>() = 0.0f32;
        *this.add(DETAIL_OBJECT_LAYER_MAX_EMBED).cast::<f32>() = 0.0f32;
        *this.add(DETAIL_OBJECT_LAYER_MIN_SCALE).cast::<f32>() = 1.0f32;
        *this.add(DETAIL_OBJECT_LAYER_MAX_SCALE).cast::<f32>() = 1.0f32;
        *this.add(DETAIL_OBJECT_LAYER_VIEW_DIST).cast::<f32>() = 30.0f32;
        *this.add(DETAIL_OBJECT_LAYER_JITTER_DEGREES).cast::<f32>() = 0.0f32;
        *this.add(DETAIL_OBJECT_LAYER_OVERBRIGHT).cast::<f32>() = 0.0f32;
        *this.add(DETAIL_OBJECT_LAYER_TINT_WEIGHT).cast::<f32>() = 1.0f32;
        *this.add(DETAIL_OBJECT_LAYER_COLLISION_TYPE).cast::<u32>() = NONE;
    }
}

// DetailObjectLayer::ReturnPaths
pub(crate) unsafe extern "C" fn detail_object_layer_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(
                            dst,
                            c_text(c"object "),
                            this.add(DETAIL_OBJECT_LAYER_OBJ_PATH),
                        );
                    }),
                );
            });
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            tmp_4.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp_3.create(|dst| {
                        ffi::std_add(
                            dst,
                            c_text(c"image_sample "),
                            this.add(DETAIL_OBJECT_LAYER_WEIGHT_PATH),
                        );
                    }),
                );
            });
        }
    }
}
