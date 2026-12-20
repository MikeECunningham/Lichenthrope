//! Objects/lightprobeobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: lightprobeobject.cpp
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
#[path = "bindings/lightprobeobject.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view};

const LIGHT_PROBE_OBJECT_PROBE_ID: usize = 648;
const OBJECT_SP: usize = 360;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_LIGHT_PROBE_COLLECTION: usize = 272;
const LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS: usize = 656;
const OBJECT_OBJ_FILE: usize = 144;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const LIGHT_PROBE_AMBIENT_CUBE_COLOR: usize = 20;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const FATAL: u32 = 32u32;
const EDF_GI_COEFFICIENTS: u32 = 29u32;
const EDF_NEGATIVE_LIGHT_PROBE: u32 = 28u32;

// LightProbeObject::Initialize
pub(crate) unsafe extern "C" fn light_probe_object_initialize(this: Ptr) -> bool {
    unsafe {
        if !(*this.add(LIGHT_PROBE_OBJECT_PROBE_ID).cast::<i32>() == 1i32.wrapping_neg()) {
            {
                crate::logging::Line::new(FATAL, b"__", b"lightprobeobject.cpp", 30)
                    .bytes(b"Failed assert \x22probe_id_ == -1\x22")
                    .newline();
            }
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_add_int_checkbox(
                this.add(OBJECT_SP),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Negative"));
                }),
                false,
            );
        }
        let negative: bool = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_get_int(
                ffi::object_get_script_params(this),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Negative"));
                }),
            ) == 1i32
        };
        *this.add(LIGHT_PROBE_OBJECT_PROBE_ID).cast::<i32>() =
            ffi::light_probe_collection_add_probe(
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                ffi::object_get_translation(this),
                negative,
                *this
                    .add(LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS)
                    .cast::<Ptr>(),
            );
        if !(*this
            .add(LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS)
            .cast::<Ptr>())
        .is_null()
        {
            ffi::delete_float(
                *this
                    .add(LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS)
                    .cast::<Ptr>(),
            );
            *this
                .add(LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS)
                .cast::<Ptr>() = NULL;
        }
        ffi::basic_string_assign(this.add(OBJECT_OBJ_FILE), c_text(c"light_probe_object"));
        true
    }
}

// LightProbeObject::SetScriptParams
pub(crate) unsafe extern "C" fn light_probe_object_set_script_params(this: Ptr, spm: Ptr) {
    unsafe {
        ffi::object_set_script_params(this, spm);
        if !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null() {
            let negative: bool = {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_as_get_int(
                    ffi::object_get_script_params(this),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Negative"));
                    }),
                ) == 1i32
            };
            let success: bool = ffi::light_probe_collection_set_negative(
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                *this.add(LIGHT_PROBE_OBJECT_PROBE_ID).cast::<i32>(),
                negative,
            );
            if !success {
                {
                    crate::logging::Line::new(FATAL, b"__", b"lightprobeobject.cpp", 48)
                        .bytes(b"Failed assert \x22success\x22")
                        .newline();
                }
            }
        }
    }
}

// LightProbeObject::Moved
pub(crate) unsafe extern "C" fn light_probe_object_moved(this: Ptr, type_value: u32) {
    unsafe {
        ffi::object_moved(this, type_value);
        if !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null() {
            let success: bool = ffi::light_probe_collection_move_probe(
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                *this.add(LIGHT_PROBE_OBJECT_PROBE_ID).cast::<i32>(),
                ffi::object_get_translation(this),
            );
            if !success {
                {
                    crate::logging::Line::new(FATAL, b"__", b"lightprobeobject.cpp", 56)
                        .bytes(b"Failed assert \x22success\x22")
                        .newline();
                }
            }
        }
    }
}

// LightProbeObject::Dispose
pub(crate) unsafe extern "C" fn light_probe_object_dispose(this: Ptr) {
    unsafe {
        ffi::object_dispose(this);
        if !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null() {
            let success: bool = ffi::light_probe_collection_delete_probe(
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                *this.add(LIGHT_PROBE_OBJECT_PROBE_ID).cast::<i32>(),
            );
            if !success {
                {
                    crate::logging::Line::new(FATAL, b"__", b"lightprobeobject.cpp", 64)
                        .bytes(b"Failed assert \x22success\x22")
                        .newline();
                }
            }
            *this.add(LIGHT_PROBE_OBJECT_PROBE_ID).cast::<i32>() = 1i32.wrapping_neg();
        }
    }
}

// LightProbeObject::LightProbeObject
pub(crate) unsafe extern "C" fn initialize_light_probe_object_light_probe_object(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(1.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
        *this.add(LIGHT_PROBE_OBJECT_PROBE_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this
            .add(LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS)
            .cast::<Ptr>() = NULL;
    }
}

// LightProbeObject::~LightProbeObject
pub(crate) unsafe extern "C" fn destroy_light_probe_object_light_probe_object(this: Ptr) {
    unsafe {
        if !(*this.add(LIGHT_PROBE_OBJECT_PROBE_ID).cast::<i32>() == 1i32.wrapping_neg()) {
            {
                crate::logging::Line::new(FATAL, b"__", b"lightprobeobject.cpp", 76)
                    .bytes(b"Failed assert \x22probe_id_ == -1\x22")
                    .newline();
            }
        }
    }
}

// LightProbeObject::GetDesc
pub(crate) unsafe extern "C" fn light_probe_object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        if !(*this.add(LIGHT_PROBE_OBJECT_PROBE_ID).cast::<i32>() != 1i32.wrapping_neg()) {
            {
                crate::logging::Line::new(FATAL, b"__", b"lightprobeobject.cpp", 80)
                    .bytes(b"Failed assert \x22probe_id_ != -1\x22")
                    .newline();
            }
        }
        if (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null() {
            {
                crate::logging::Line::new(FATAL, b"__", b"lightprobeobject.cpp", 81)
                    .bytes(b"Failed assert \x22scenegraph_\x22")
                    .newline();
            }
        }
        ffi::object_get_desc(this, desc);
        let data_size: u64 = (18u32 as u64).wrapping_mul(4u64);
        let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let data = data_storage.create(|dst| {
            ffi::init_vector(dst, data_size);
        });
        ffi::memcpy(
            view::elements::<1>(data).get(0i32 as u64),
            (ffi::light_probe_collection_get_probe_from_id(
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                *this.add(LIGHT_PROBE_OBJECT_PROBE_ID).cast::<i32>(),
            ))
            .add(LIGHT_PROBE_AMBIENT_CUBE_COLOR),
            data_size,
        );
        ffi::entity_description_add_data(desc, EDF_GI_COEFFICIENTS, data);
    }
}

// LightProbeObject::SetFromDesc
pub(crate) unsafe extern "C" fn light_probe_object_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe {
        if !(*this.add(LIGHT_PROBE_OBJECT_PROBE_ID).cast::<i32>() == 1i32.wrapping_neg()) {
            {
                crate::logging::Line::new(FATAL, b"__", b"lightprobeobject.cpp", 92)
                    .bytes(b"Failed assert \x22probe_id_ == -1\x22")
                    .newline();
            }
        }
        if !((*this
            .add(LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS)
            .cast::<Ptr>())
        .is_null())
        {
            {
                crate::logging::Line::new(FATAL, b"__", b"lightprobeobject.cpp", 93)
                    .bytes(b"Failed assert \x22!stored_coefficients\x22")
                    .newline();
            }
        }
        let ret: bool = ffi::object_set_from_desc(this, desc);
        if ret {
            {
                let range2: Ptr = desc.add(ENTITY_DESCRIPTION_FIELDS);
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
                        let field: Ptr = view::cursor(begin2);
                        {
                            'choice_2: {
                                match *field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>() {
                                    key if key == (EDF_NEGATIVE_LIGHT_PROBE as i32) => {
                                        {
                                            let mut negative_int: i32 = 0i32;
                                            ffi::entity_description_field_read_int(
                                                field,
                                                (&raw mut negative_int).cast::<u8>(),
                                            );
                                            {
                                                let tmp_3 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::script_params_as_add_int_checkbox(
                                                    this.add(OBJECT_SP),
                                                    tmp_3.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Negative"),
                                                        );
                                                    }),
                                                    false,
                                                );
                                            }
                                            {
                                                let tmp_4 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::script_params_as_set_int(
                                                    this.add(OBJECT_SP),
                                                    tmp_4.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Negative"),
                                                        );
                                                    }),
                                                    negative_int,
                                                );
                                            }
                                            break 'choice_2;
                                        }
                                        {
                                            if !((*this
                                                .add(LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS)
                                                .cast::<Ptr>())
                                            .is_null())
                                            {
                                                {
                                                    crate::logging::Line::new(FATAL, b"__", b"lightprobeobject.cpp", 107)
                                                        .bytes(b"Failed assert \x22!stored_coefficients\x22")
                                                        .newline();
                                                }
                                            }
                                            *this
                                                .add(LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS)
                                                .cast::<Ptr>() = ffi::new_array_float(18u32 as u64);
                                            ffi::memcpy(
                                                *this
                                                    .add(LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS)
                                                    .cast::<Ptr>(),
                                                view::elements::<1>(
                                                    field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                                )
                                                .get(0i32 as u64),
                                                (18u32 as u64).wrapping_mul(4u64),
                                            );
                                            break 'choice_2;
                                        }
                                    }
                                    key if key == (EDF_GI_COEFFICIENTS as i32) => {
                                        if !((*this
                                            .add(LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS)
                                            .cast::<Ptr>())
                                        .is_null())
                                        {
                                            {
                                                crate::logging::Line::new(
                                                    FATAL,
                                                    b"__",
                                                    b"lightprobeobject.cpp",
                                                    107,
                                                )
                                                .bytes(
                                                    b"Failed assert \x22!stored_coefficients\x22",
                                                )
                                                .newline();
                                            }
                                        }
                                        *this
                                            .add(LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS)
                                            .cast::<Ptr>() = ffi::new_array_float(18u32 as u64);
                                        ffi::memcpy(
                                            *this
                                                .add(LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS)
                                                .cast::<Ptr>(),
                                            view::elements::<1>(
                                                field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                            )
                                            .get(0i32 as u64),
                                            (18u32 as u64).wrapping_mul(4u64),
                                        );
                                        break 'choice_2;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 32);
                }
            }
        }
        ret
    }
}

pub(in crate::objects) mod lifetime;
