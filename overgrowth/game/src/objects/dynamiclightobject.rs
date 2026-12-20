//! Objects/dynamiclightobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: dynamiclightobject.cpp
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
#[path = "bindings/dynamiclightobject.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, copy_bytes, view};

const DYNAMIC_LIGHT_OBJECT_LIGHT_ID: usize = 648;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION: usize = 584;
const OBJECT_SELECTED: usize = 352;
const OBJECT_SCALE: usize = 544;
const OBJECT_TRANSLATION: usize = 556;
const DYNAMIC_LIGHT_COLOR: usize = 16;
const DYNAMIC_LIGHT_OBJECT_COLOR: usize = 652;
const DYNAMIC_LIGHT_OBJECT_OVERBRIGHT: usize = 664;
const DYNAMIC_LIGHT_RADIUS: usize = 28;
const DYNAMIC_LIGHT_POS: usize = 4;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const VEC3_ENTRIES: usize = 0;
const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const OBJECT_ENABLED: usize = 45;
const K_IN_GAME: u32 = 0u32;
const K_POINT_LIGHT: u32 = 4u32;
const DELETE_ON_DRAW: u32 = 0u32;
const FATAL: u32 = 32u32;
const EDF_COLOR: u32 = 6u32;
const EDF_OVERBRIGHT: u32 = 7u32;
const SET_COLOR: u32 = 4u32;
const SET_OVERBRIGHT: u32 = 5u32;

// RadiusFromScale
pub(crate) unsafe extern "C" fn radius_from_scale(mut scale: crate::view::Components<3>) -> f32 {
    let scale = (&raw mut scale).cast::<u8>();
    unsafe {
        {
            crate::math::scalar::minimum::<f32>(
                ffi::std_fabs(*scale.wrapping_add(0).cast::<f32>()),
                crate::math::scalar::minimum::<f32>(
                    ffi::std_fabs(*scale.wrapping_add(4).cast::<f32>()),
                    ffi::std_fabs(*scale.wrapping_add(8).cast::<f32>()),
                ),
            )
        }
    }
}

// DynamicLightObject::Draw
pub(crate) unsafe extern "C" fn dynamic_light_object_draw(this: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_dynamic_light_object_draw().cast::<bool>() {
            return;
        }
        if ((!(ffi::graphics_media_mode(ffi::graphics_instance()))
            && (*this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() != 1i32.wrapping_neg()))
            && !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null())
            && ((*((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .add(MAP_EDITOR_STATE))
            .cast::<u32>() as i32)
                != (K_IN_GAME as i32))
        {
            let light: Ptr = ffi::dynamic_light_collection_get_light_from_id(
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION),
                *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>(),
            );
            if !light.is_null() {
                let transform_storage = std::pin::pin!(Storage::<64>::new(None));
                let transform = transform_storage.create(|dst| {
                    ffi::init_mat4(dst);
                });
                if *this.add(OBJECT_SELECTED).cast::<u32>() != 0u32 {
                    {
                        let tmp = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::mat4_set_scale(
                            transform,
                            tmp_2.create(|dst| {
                                (view::Components::<3>::splat(ffi::radius_from_scale(
                                    crate::view::Components::<3>::load(tmp.create(|dst| {
                                        copy_bytes(this.add(OBJECT_SCALE), dst, 12);
                                    })),
                                )))
                                .store(dst);
                            }),
                        );
                    }
                    ffi::mat4_set_translation_part(transform, this.add(OBJECT_TRANSLATION));
                    {
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::debug_draw_add_wire_mesh(
                            ffi::debug_draw_instance(),
                            tmp_3.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    crate::globals::asset_path(K_POINT_LIGHT),
                                );
                            }),
                            transform,
                            tmp_4.create(|dst| {
                                ({
                                    let v =
                                        view::Components::<3>::load(light.add(DYNAMIC_LIGHT_COLOR))
                                            .0;
                                    view::Components::<4>([v[0], v[1], v[2], 0.025_f32])
                                })
                                .store(dst);
                            }),
                            DELETE_ON_DRAW,
                        );
                    }
                }
                {
                    let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::mat4_set_scale(
                        transform,
                        tmp_5.create(|dst| {
                            (view::Components::<3>::splat(0.1_f32)).store(dst);
                        }),
                    );
                }
                ffi::mat4_set_translation_part(transform, this.add(OBJECT_TRANSLATION));
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::debug_draw_add_wire_mesh(
                        ffi::debug_draw_instance(),
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, crate::globals::asset_path(K_POINT_LIGHT));
                        }),
                        transform,
                        tmp_7.create(|dst| {
                            ({
                                let v =
                                    view::Components::<3>::load(light.add(DYNAMIC_LIGHT_COLOR)).0;
                                view::Components::<4>([v[0], v[1], v[2], 0.25f32])
                            })
                            .store(dst);
                        }),
                        DELETE_ON_DRAW,
                    );
                }
            }
        }
    }
}

// DynamicLightObject::Initialize
pub(crate) unsafe extern "C" fn dynamic_light_object_initialize(this: Ptr) -> bool {
    unsafe {
        if !(*this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() == 1i32.wrapping_neg()) {
            {
                crate::logging::Line::new(FATAL, b"__", b"dynamiclightobject.cpp", 66)
                    .bytes(b"Failed assert \x22light_id_ == -1\x22")
                    .newline();
            }
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() =
                ffi::dynamic_light_collection_add_light(
                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION),
                    ffi::object_get_translation(this),
                    tmp_2.create(|dst| {
                        ffi::star(
                            dst,
                            this.add(DYNAMIC_LIGHT_OBJECT_COLOR),
                            1.0f32
                                + (*this.add(DYNAMIC_LIGHT_OBJECT_OVERBRIGHT).cast::<f32>()
                                    * 0.3_f32),
                        );
                    }),
                    ffi::radius_from_scale(crate::view::Components::<3>::load(tmp_3.create(
                        |dst| {
                            copy_bytes(this.add(OBJECT_SCALE), dst, 12);
                        },
                    ))),
                );
        }
        true
    }
}

// DynamicLightObject::Moved
pub(crate) unsafe extern "C" fn dynamic_light_object_moved(this: Ptr, type_value: u32) {
    unsafe {
        ffi::object_moved(this, type_value);
        if !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null()
            && (*this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() != 1i32.wrapping_neg())
        {
            let light: Ptr = ffi::dynamic_light_collection_get_light_from_id(
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION),
                *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>(),
            );
            if !(light != NULL) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"dynamiclightobject.cpp", 75)
                        .bytes(b"Failed assert \x22light != NULL\x22")
                        .newline();
                }
            }
            if !light.is_null() {
                {
                    let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                    *light.add(DYNAMIC_LIGHT_RADIUS).cast::<f32>() = ffi::radius_from_scale(
                        crate::view::Components::<3>::load(tmp_2.create(|dst| {
                            copy_bytes(this.add(OBJECT_SCALE), dst, 12);
                        })),
                    );
                }
                view::Components::<3>::load(this.add(OBJECT_TRANSLATION))
                    .store(light.add(DYNAMIC_LIGHT_POS));
            }
        }
    }
}

// DynamicLightObject::Dispose
pub(crate) unsafe extern "C" fn dynamic_light_object_dispose(this: Ptr) {
    unsafe {
        ffi::object_dispose(this);
        if !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null()
            && (*this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() != 1i32.wrapping_neg())
        {
            let success: bool = ffi::dynamic_light_collection_delete_light(
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION),
                *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>(),
            );
            if !success {
                {
                    crate::logging::Line::new(FATAL, b"__", b"dynamiclightobject.cpp", 87)
                        .bytes(b"Failed assert \x22success\x22")
                        .newline();
                }
            }
            *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() = 1i32.wrapping_neg();
        }
    }
}

// DynamicLightObject::DynamicLightObject
pub(crate) unsafe extern "C" fn initialize_dynamic_light_object_dynamic_light_object(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(1.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
        *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() = 1i32.wrapping_neg();
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                (view::Components::<3>([1.0f32, 1.0f32, 1.0f32])).store(dst);
            }))
            .store(this.add(DYNAMIC_LIGHT_OBJECT_COLOR));
        }
        *this.add(DYNAMIC_LIGHT_OBJECT_OVERBRIGHT).cast::<f32>() = 0.0f32;
    }
}

// DynamicLightObject::~DynamicLightObject
pub(crate) unsafe extern "C" fn destroy_dynamic_light_object_dynamic_light_object(this: Ptr) {
    unsafe {
        if !(*this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() == 1i32.wrapping_neg()) {
            {
                crate::logging::Line::new(FATAL, b"__", b"dynamiclightobject.cpp", 100)
                    .bytes(b"Failed assert \x22light_id_ == -1\x22")
                    .newline();
            }
        }
    }
}

// DynamicLightObject::GetDesc
pub(crate) unsafe extern "C" fn dynamic_light_object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::object_get_desc(this, desc);
        ffi::entity_description_add_vec3(desc, EDF_COLOR, this.add(DYNAMIC_LIGHT_OBJECT_COLOR));
        ffi::entity_description_add_float(
            desc,
            EDF_OVERBRIGHT,
            this.add(DYNAMIC_LIGHT_OBJECT_OVERBRIGHT),
        );
    }
}

// DynamicLightObject::SetFromDesc
pub(crate) unsafe extern "C" fn dynamic_light_object_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe {
        if !(*this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() == 1i32.wrapping_neg()) {
            {
                crate::logging::Line::new(FATAL, b"__", b"dynamiclightobject.cpp", 116)
                    .bytes(b"Failed assert \x22light_id_ == -1\x22")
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
                                    key if key == (EDF_COLOR as i32) => {
                                        {
                                            ffi::memread(
                                                this.add(DYNAMIC_LIGHT_OBJECT_COLOR)
                                                    .add(VEC3_ENTRIES),
                                                4u64,
                                                3i32 as u64,
                                                field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                            );
                                            break 'choice_2;
                                        }
                                        {
                                            ffi::memread(
                                                this.add(DYNAMIC_LIGHT_OBJECT_OVERBRIGHT),
                                                4u64,
                                                1i32 as u64,
                                                field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                            );
                                            break 'choice_2;
                                        }
                                    }
                                    key if key == (EDF_OVERBRIGHT as i32) => {
                                        ffi::memread(
                                            this.add(DYNAMIC_LIGHT_OBJECT_OVERBRIGHT),
                                            4u64,
                                            1i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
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

// DynamicLightObject::GetTint
pub(crate) unsafe extern "C" fn dynamic_light_object_get_tint(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe { crate::view::Components::<3>::load(this.add(DYNAMIC_LIGHT_OBJECT_COLOR)) }
}

// DynamicLightObject::GetOverbright
pub(crate) unsafe extern "C" fn dynamic_light_object_get_overbright(this: Ptr) -> f32 {
    unsafe { *this.add(DYNAMIC_LIGHT_OBJECT_OVERBRIGHT).cast::<f32>() }
}

// DynamicLightObject::ReceiveObjectMessageVAList
pub(crate) unsafe extern "C" fn dynamic_light_object_receive_object_message_va_list(
    this: Ptr,
    type_value: u32,
    args: Ptr,
) {
    unsafe {
        let mut light: Ptr = NULL;
        {
            match type_value as i32 {
                key if key == (SET_COLOR as i32) => {
                    if *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() != 1i32.wrapping_neg()
                    {
                        view::Components::<3>::load(ffi::next_vec3(args))
                            .store(this.add(DYNAMIC_LIGHT_OBJECT_COLOR));
                        light = ffi::dynamic_light_collection_get_light_from_id(
                            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION),
                            *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>(),
                        );
                        if !light.is_null() {
                            {
                                let tmp = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp.create(|dst| {
                                    ffi::star(
                                        dst,
                                        this.add(DYNAMIC_LIGHT_OBJECT_COLOR),
                                        1.0f32
                                            + (*this
                                                .add(DYNAMIC_LIGHT_OBJECT_OVERBRIGHT)
                                                .cast::<f32>()
                                                * 0.3_f32),
                                    );
                                }))
                                .store(light.add(DYNAMIC_LIGHT_COLOR));
                            }
                        }
                    }
                }
                key if key == (SET_OVERBRIGHT as i32) => {
                    if *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() != 1i32.wrapping_neg()
                    {
                        *this.add(DYNAMIC_LIGHT_OBJECT_OVERBRIGHT).cast::<f32>() =
                            *ffi::next_float(args).cast::<f32>();
                        light = ffi::dynamic_light_collection_get_light_from_id(
                            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION),
                            *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>(),
                        );
                        if !light.is_null() {
                            {
                                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_2.create(|dst| {
                                    ffi::star(
                                        dst,
                                        this.add(DYNAMIC_LIGHT_OBJECT_COLOR),
                                        1.0f32
                                            + (*this
                                                .add(DYNAMIC_LIGHT_OBJECT_OVERBRIGHT)
                                                .cast::<f32>()
                                                * 0.3_f32),
                                    );
                                }))
                                .store(light.add(DYNAMIC_LIGHT_COLOR));
                            }
                        }
                    }
                }
                _ => {
                    ffi::object_receive_object_message_va_list(this, type_value, args);
                }
            }
        }
    }
}

// DynamicLightObject::SetEnabled
pub(crate) unsafe extern "C" fn dynamic_light_object_set_enabled(this: Ptr, val: bool) {
    unsafe {
        if !(*this.add(OBJECT_ENABLED).cast::<bool>()) && val {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() =
                    ffi::dynamic_light_collection_add_light(
                        (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION),
                        ffi::object_get_translation(this),
                        tmp.create(|dst| {
                            ffi::star(
                                dst,
                                this.add(DYNAMIC_LIGHT_OBJECT_COLOR),
                                1.0f32
                                    + (*this.add(DYNAMIC_LIGHT_OBJECT_OVERBRIGHT).cast::<f32>()
                                        * 0.3_f32),
                            );
                        }),
                        ffi::radius_from_scale(crate::view::Components::<3>::load(tmp_2.create(
                            |dst| {
                                copy_bytes(this.add(OBJECT_SCALE), dst, 12);
                            },
                        ))),
                    );
            }
        } else {
            if *this.add(OBJECT_ENABLED).cast::<bool>() && !val {
                ffi::dynamic_light_collection_delete_light(
                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION),
                    *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>(),
                );
                *this.add(DYNAMIC_LIGHT_OBJECT_LIGHT_ID).cast::<i32>() = 1i32.wrapping_neg();
            }
        }
        ffi::object_set_enabled(this, val);
    }
}

pub(in crate::objects) mod lifetime;
