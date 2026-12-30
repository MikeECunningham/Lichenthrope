//! Asset/Asset/particletype from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: particletype.cpp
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
#[path = "bindings/particletype.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text};

const PARTICLE_TYPE_SUB_ERROR: usize = 792;
const PARTICLE_TYPE_AE_REF: usize = 600;
const PARTICLE_TYPE_COLOR_MAP: usize = 568;
const PARTICLE_TYPE_NORMAL_MAP: usize = 584;
const PARTICLE_TYPE_SHADER_NAME: usize = 56;
const PARTICLE_TYPE_SIZE_RANGE: usize = 616;
const PARTICLE_TYPE_ROTATION_RANGE: usize = 624;
const PARTICLE_TYPE_COLOR_RANGE: usize = 632;
const PARTICLE_TYPE_INERTIA: usize = 664;
const PARTICLE_TYPE_GRAVITY: usize = 668;
const PARTICLE_TYPE_WIND: usize = 672;
const PARTICLE_TYPE_SIZE_DECAY_RATE: usize = 676;
const PARTICLE_TYPE_OPACITY_DECAY_RATE: usize = 680;
const PARTICLE_TYPE_OPACITY_RAMP_TIME: usize = 684;
const PARTICLE_TYPE_QUADRATIC_EXPANSION: usize = 688;
const PARTICLE_TYPE_QE_SPEED: usize = 692;
const PARTICLE_TYPE_QUADRATIC_DISPERSION: usize = 696;
const PARTICLE_TYPE_QD_MULT: usize = 700;
const PARTICLE_TYPE_VELOCITY_AXIS: usize = 704;
const PARTICLE_TYPE_SPEED_STRETCH: usize = 705;
const PARTICLE_TYPE_MIN_SQUASH: usize = 712;
const PARTICLE_TYPE_SPEED_MULT: usize = 708;
const PARTICLE_TYPE_NO_ROTATION: usize = 713;
const PARTICLE_TYPE_COLLISION: usize = 714;
const PARTICLE_TYPE_COLLISION_DESTROY: usize = 715;
const PARTICLE_TYPE_CHARACTER_COLLIDE: usize = 716;
const PARTICLE_TYPE_CHARACTER_ADD_BLOOD: usize = 717;
const PARTICLE_TYPE_COLLISION_DECAL: usize = 720;
const PARTICLE_TYPE_COLLISION_EVENT: usize = 760;
const PARTICLE_TYPE_COLLISION_DECAL_SIZE_MULT: usize = 752;
const ASSET_PATH: usize = 16;

// LoadXMLTex
pub(crate) unsafe extern "C" fn load_xml_tex(output: Ptr, el: Ptr, label: Ptr) -> Ptr {
    unsafe {
        let str_value: Ptr = ffi::ti_xml_element_attribute(el, label);
        if !str_value.is_null() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::asset_manager_load_sync(
                    output,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, str_value);
                    }),
                );
                output
            }
        } else {
            ffi::init_asset_ref(output);
            output
        }
    }
}

// LoadXMLAERef
pub(crate) unsafe extern "C" fn load_xmlae_ref(output: Ptr, el: Ptr, label: Ptr) -> Ptr {
    unsafe {
        let str_value: Ptr = ffi::ti_xml_element_attribute(el, label);
        if !str_value.is_null() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::asset_manager_load_sync_2(
                    output,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, str_value);
                    }),
                );
                output
            }
        } else {
            ffi::init_asset_ref_2(output);
            output
        }
    }
}

// ParticleType::Load
pub(crate) unsafe extern "C" fn particle_type_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        *this.add(PARTICLE_TYPE_SUB_ERROR).cast::<i32>() = 0i32;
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
                    ffi::init_basic_string(dst, c_text(c"Particle"));
                }),
            )
        } {
            ffi::particle_type_clear(this);
            let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
            let h_doc = h_doc_storage.create(|dst| {
                ffi::init_ti_xml_handle(dst, doc);
            });
            let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
            let h_root = h_root_storage.create(|dst| {
                ffi::ti_xml_handle_first_child_element(dst, h_doc);
            });
            let mut field: Ptr =
                ffi::ti_xml_node_first_child_element(ffi::ti_xml_handle_to_element(h_root));
            while !field.is_null() {
                {
                    let field_str_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let field_str = field_str_storage.create(|dst| {
                        ffi::init_basic_string(dst, ffi::ti_xml_node_value(field));
                    });
                    if ffi::std_equal(field_str, c_text(c"textures")) {
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_ref_assign(
                                this.add(PARTICLE_TYPE_AE_REF),
                                tmp_2.create(|dst| {
                                    ffi::load_xmlae_ref(dst, field, c_text(c"animation_effect"));
                                }),
                            );
                        }
                        {
                            let tmp_3 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                            ffi::asset_ref_assign_2(
                                this.add(PARTICLE_TYPE_COLOR_MAP),
                                tmp_3.create(|dst| {
                                    ffi::load_xml_tex(dst, field, c_text(c"color_map"));
                                }),
                            );
                        }
                        {
                            let tmp_4 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                            ffi::asset_ref_assign_2(
                                this.add(PARTICLE_TYPE_NORMAL_MAP),
                                tmp_4.create(|dst| {
                                    ffi::load_xml_tex(dst, field, c_text(c"normal_map"));
                                }),
                            );
                        }
                        let shader_str: Ptr =
                            ffi::ti_xml_element_attribute(field, c_text(c"shader"));
                        let soft_shader_str: Ptr =
                            ffi::ti_xml_element_attribute(field, c_text(c"soft_shader"));
                        if !soft_shader_str.is_null() {
                            ffi::format_string(
                                this.add(PARTICLE_TYPE_SHADER_NAME),
                                512i32,
                                c_text(c"%s"),
                                soft_shader_str,
                            );
                        } else {
                            ffi::format_string(
                                this.add(PARTICLE_TYPE_SHADER_NAME),
                                512i32,
                                c_text(c"%s"),
                                shader_str,
                            );
                        }
                    } else {
                        if ffi::std_equal(field_str, c_text(c"size")) {
                            {
                                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::get_range(
                                    field,
                                    tmp_5.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"val"));
                                    }),
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"min"));
                                    }),
                                    tmp_7.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"max"));
                                    }),
                                    this.add(PARTICLE_TYPE_SIZE_RANGE),
                                    this.add(PARTICLE_TYPE_SIZE_RANGE).wrapping_add(4),
                                );
                            }
                        } else {
                            if ffi::std_equal(field_str, c_text(c"rotation")) {
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::get_range(
                                        field,
                                        tmp_8.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"val"));
                                        }),
                                        tmp_9.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"min"));
                                        }),
                                        tmp_10.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"max"));
                                        }),
                                        this.add(PARTICLE_TYPE_ROTATION_RANGE),
                                        this.add(PARTICLE_TYPE_ROTATION_RANGE).wrapping_add(4),
                                    );
                                }
                            } else {
                                if ffi::std_equal(field_str, c_text(c"color")) {
                                    {
                                        let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::get_range(
                                            field,
                                            tmp_11.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"red"));
                                            }),
                                            tmp_12.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"red_min"));
                                            }),
                                            tmp_13.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"red_max"));
                                            }),
                                            this.add(PARTICLE_TYPE_COLOR_RANGE)
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                            this.add(PARTICLE_TYPE_COLOR_RANGE)
                                                .wrapping_add(16)
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                        );
                                    }
                                    {
                                        let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::get_range(
                                            field,
                                            tmp_14.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"green"));
                                            }),
                                            tmp_15.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"green_min"));
                                            }),
                                            tmp_16.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"green_max"));
                                            }),
                                            this.add(PARTICLE_TYPE_COLOR_RANGE)
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)),
                                            this.add(PARTICLE_TYPE_COLOR_RANGE)
                                                .wrapping_add(16)
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)),
                                        );
                                    }
                                    {
                                        let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::get_range(
                                            field,
                                            tmp_17.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"blue"));
                                            }),
                                            tmp_18.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"blue_min"));
                                            }),
                                            tmp_19.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"blue_max"));
                                            }),
                                            this.add(PARTICLE_TYPE_COLOR_RANGE)
                                                .wrapping_offset((2i32 as isize).wrapping_mul(4)),
                                            this.add(PARTICLE_TYPE_COLOR_RANGE)
                                                .wrapping_add(16)
                                                .wrapping_offset((2i32 as isize).wrapping_mul(4)),
                                        );
                                    }
                                    {
                                        let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::get_range(
                                            field,
                                            tmp_20.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"alpha"));
                                            }),
                                            tmp_21.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"alpha_min"));
                                            }),
                                            tmp_22.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"alpha_max"));
                                            }),
                                            this.add(PARTICLE_TYPE_COLOR_RANGE)
                                                .wrapping_offset((3i32 as isize).wrapping_mul(4)),
                                            this.add(PARTICLE_TYPE_COLOR_RANGE)
                                                .wrapping_add(16)
                                                .wrapping_offset((3i32 as isize).wrapping_mul(4)),
                                        );
                                    }
                                } else {
                                    if ffi::std_equal(field_str, c_text(c"behavior")) {
                                        ffi::ti_xml_element_query_float_attribute(
                                            field,
                                            c_text(c"inertia"),
                                            this.add(PARTICLE_TYPE_INERTIA),
                                        );
                                        ffi::ti_xml_element_query_float_attribute(
                                            field,
                                            c_text(c"gravity"),
                                            this.add(PARTICLE_TYPE_GRAVITY),
                                        );
                                        ffi::ti_xml_element_query_float_attribute(
                                            field,
                                            c_text(c"wind"),
                                            this.add(PARTICLE_TYPE_WIND),
                                        );
                                        ffi::ti_xml_element_query_float_attribute(
                                            field,
                                            c_text(c"size_decay_rate"),
                                            this.add(PARTICLE_TYPE_SIZE_DECAY_RATE),
                                        );
                                        ffi::ti_xml_element_query_float_attribute(
                                            field,
                                            c_text(c"opacity_decay_rate"),
                                            this.add(PARTICLE_TYPE_OPACITY_DECAY_RATE),
                                        );
                                        *this.add(PARTICLE_TYPE_OPACITY_RAMP_TIME).cast::<f32>() =
                                            0.0f32;
                                        ffi::ti_xml_element_query_float_attribute(
                                            field,
                                            c_text(c"opacity_ramp_time"),
                                            this.add(PARTICLE_TYPE_OPACITY_RAMP_TIME),
                                        );
                                    } else {
                                        if ffi::std_equal(field_str, c_text(c"quadratic_expansion"))
                                        {
                                            *this
                                                .add(PARTICLE_TYPE_QUADRATIC_EXPANSION)
                                                .cast::<bool>() = true;
                                            ffi::ti_xml_element_query_float_attribute(
                                                field,
                                                c_text(c"speed"),
                                                this.add(PARTICLE_TYPE_QE_SPEED),
                                            );
                                        } else {
                                            if ffi::std_equal(
                                                field_str,
                                                c_text(c"quadratic_dispersion"),
                                            ) {
                                                *this
                                                    .add(PARTICLE_TYPE_QUADRATIC_DISPERSION)
                                                    .cast::<bool>() = true;
                                                ffi::ti_xml_element_query_float_attribute(
                                                    field,
                                                    c_text(c"persistence"),
                                                    this.add(PARTICLE_TYPE_QD_MULT),
                                                );
                                            } else {
                                                if ffi::std_equal(field_str, c_text(c"stretch")) {
                                                    let mut tf: Ptr = NULL;
                                                    tf = ffi::ti_xml_element_attribute(
                                                        field,
                                                        c_text(c"velocity_axis"),
                                                    );
                                                    *this
                                                        .add(PARTICLE_TYPE_VELOCITY_AXIS)
                                                        .cast::<bool>() = !tf.is_null()
                                                        && (ffi::strcmp(tf, c_text(c"true"))
                                                            == 0i32);
                                                    tf = ffi::ti_xml_element_attribute(
                                                        field,
                                                        c_text(c"speed_stretch"),
                                                    );
                                                    *this
                                                        .add(PARTICLE_TYPE_SPEED_STRETCH)
                                                        .cast::<bool>() = !tf.is_null()
                                                        && (ffi::strcmp(tf, c_text(c"true"))
                                                            == 0i32);
                                                    tf = ffi::ti_xml_element_attribute(
                                                        field,
                                                        c_text(c"min_squash"),
                                                    );
                                                    *this
                                                        .add(PARTICLE_TYPE_MIN_SQUASH)
                                                        .cast::<bool>() = !tf.is_null()
                                                        && (ffi::strcmp(tf, c_text(c"true"))
                                                            == 0i32);
                                                    tf = ffi::ti_xml_element_attribute(
                                                        field,
                                                        c_text(c"speed_mult"),
                                                    );
                                                    *this
                                                        .add(PARTICLE_TYPE_SPEED_MULT)
                                                        .cast::<f32>() = 1.0f32;
                                                    ffi::ti_xml_element_query_float_attribute(
                                                        field,
                                                        c_text(c"speed_mult"),
                                                        this.add(PARTICLE_TYPE_SPEED_MULT),
                                                    );
                                                } else {
                                                    if ffi::std_equal(
                                                        field_str,
                                                        c_text(c"no_rotation"),
                                                    ) {
                                                        *this
                                                            .add(PARTICLE_TYPE_NO_ROTATION)
                                                            .cast::<bool>() = true;
                                                    } else {
                                                        if ffi::std_equal(
                                                            field_str,
                                                            c_text(c"collision"),
                                                        ) {
                                                            *this
                                                                .add(PARTICLE_TYPE_COLLISION)
                                                                .cast::<bool>() = true;
                                                            let mut tf_2: Ptr = NULL;
                                                            tf_2 = ffi::ti_xml_element_attribute(
                                                                field,
                                                                c_text(c"destroy"),
                                                            );
                                                            *this
                                                                .add(
                                                                    PARTICLE_TYPE_COLLISION_DESTROY,
                                                                )
                                                                .cast::<bool>() = !tf_2.is_null()
                                                                && (ffi::strcmp(
                                                                    tf_2,
                                                                    c_text(c"true"),
                                                                ) == 0i32);
                                                            tf_2 = ffi::ti_xml_element_attribute(
                                                                field,
                                                                c_text(c"character_collide"),
                                                            );
                                                            *this
                                                                .add(
                                                                    PARTICLE_TYPE_CHARACTER_COLLIDE,
                                                                )
                                                                .cast::<bool>() = !tf_2.is_null()
                                                                && (ffi::strcmp(
                                                                    tf_2,
                                                                    c_text(c"true"),
                                                                ) == 0i32);
                                                            tf_2 = ffi::ti_xml_element_attribute(
                                                                field,
                                                                c_text(c"character_add_blood"),
                                                            );
                                                            *this.add(PARTICLE_TYPE_CHARACTER_ADD_BLOOD).cast::<bool>() = !tf_2.is_null() && (ffi::strcmp(tf_2, c_text(c"true")) == 0i32);
                                                            let mut c_str: Ptr =
                                                                ffi::ti_xml_element_attribute(
                                                                    field,
                                                                    c_text(c"decal"),
                                                                );
                                                            if !c_str.is_null() {
                                                                ffi::basic_string_assign(this.add(PARTICLE_TYPE_COLLISION_DECAL), c_str);
                                                            }
                                                            c_str = ffi::ti_xml_element_attribute(
                                                                field,
                                                                c_text(c"materialevent"),
                                                            );
                                                            if !c_str.is_null() {
                                                                ffi::basic_string_assign(this.add(PARTICLE_TYPE_COLLISION_EVENT), c_str);
                                                            }
                                                            ffi::ti_xml_element_query_float_attribute(
                                                                field,
                                                                 c_text(c"decal_size_mult"),
                                                                 this.add(PARTICLE_TYPE_COLLISION_DECAL_SIZE_MULT)
                                                            );
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                field = ffi::ti_xml_node_next_sibling_element(field);
            }
            0i32
        } else {
            2i32
        }
    }
}

// ParticleType::GetLoadErrorString
pub(crate) unsafe extern "C" fn particle_type_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// ParticleType::Unload
pub(crate) unsafe extern "C" fn particle_type_unload(_this: Ptr) {
    {}
}

// ParticleType::ReportLoad
pub(crate) unsafe extern "C" fn particle_type_report_load(_this: Ptr) {
    {}
}

// ParticleType::clear
pub(crate) unsafe extern "C" fn particle_type_clear(this: Ptr) {
    unsafe {
        *this.add(PARTICLE_TYPE_SIZE_DECAY_RATE).cast::<f32>() = 1.0f32;
        *this.add(PARTICLE_TYPE_OPACITY_DECAY_RATE).cast::<f32>() = 1.0f32;
        *this.add(PARTICLE_TYPE_QUADRATIC_EXPANSION).cast::<bool>() = false;
        *this.add(PARTICLE_TYPE_QE_SPEED).cast::<f32>() = 1.0f32;
        *this.add(PARTICLE_TYPE_QUADRATIC_DISPERSION).cast::<bool>() = false;
        *this.add(PARTICLE_TYPE_NO_ROTATION).cast::<bool>() = false;
        *this.add(PARTICLE_TYPE_QD_MULT).cast::<f32>() = 1.0f32;
        *this.add(PARTICLE_TYPE_GRAVITY).cast::<f32>() = 0.0f32;
        *this.add(PARTICLE_TYPE_INERTIA).cast::<f32>() = 1.0f32;
        *this.add(PARTICLE_TYPE_WIND).cast::<f32>() = 0.0f32;
        *this.add(PARTICLE_TYPE_VELOCITY_AXIS).cast::<bool>() = false;
        *this.add(PARTICLE_TYPE_SPEED_STRETCH).cast::<bool>() = false;
        *this.add(PARTICLE_TYPE_MIN_SQUASH).cast::<bool>() = false;
        *this.add(PARTICLE_TYPE_SPEED_MULT).cast::<f32>() = 0.0f32;
        *this
            .add(PARTICLE_TYPE_COLLISION_DECAL_SIZE_MULT)
            .cast::<f32>() = 1.0f32;
        ffi::basic_string_clear(this.add(PARTICLE_TYPE_COLLISION_DECAL));
        ffi::basic_string_clear(this.add(PARTICLE_TYPE_COLLISION_EVENT));
        *this.add(PARTICLE_TYPE_COLLISION_DESTROY).cast::<bool>() = false;
        *this.add(PARTICLE_TYPE_COLLISION).cast::<bool>() = false;
        *this.add(PARTICLE_TYPE_CHARACTER_COLLIDE).cast::<bool>() = false;
        *this.add(PARTICLE_TYPE_CHARACTER_ADD_BLOOD).cast::<bool>() = false;
        *this.add(PARTICLE_TYPE_ROTATION_RANGE).cast::<f32>() = -360.0f32;
        *this
            .add(PARTICLE_TYPE_ROTATION_RANGE)
            .wrapping_add(4)
            .cast::<f32>() = 360.0f32;
        *this.add(PARTICLE_TYPE_OPACITY_RAMP_TIME).cast::<f32>() = 0.0f32;
    }
}

// ParticleType::Reload
pub(crate) unsafe extern "C" fn particle_type_reload(this: Ptr) {
    unsafe {
        ffi::particle_type_load(this, this.add(ASSET_PATH), 0i32 as u32);
    }
}

// ParticleType::NewLoader
pub(crate) unsafe extern "C" fn particle_type_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::particletype() }
}

crate::asset::lifetime::asset!(
    "12ParticleType", crate::asset::assetbase::INFO, 800;
    super::particle_type_report_load, super::particle_type_new_loader;
    members {
        568 => crate::asset::assetref::Texture,
        584 => crate::asset::assetref::Texture,
        600 => crate::asset::assetref::AnimationEffect,
        632 => crate::asset::lifetime::Color,
        648 => crate::asset::lifetime::Color,
        720 => crate::view::nodes::Text,
        760 => crate::view::nodes::Text,
    }
);
