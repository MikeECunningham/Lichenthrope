//! Objects/ambientsoundobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: ambientsoundobject.cpp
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
#[path = "bindings/ambientsoundobject.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const AMBIENT_SOUND_OBJECT_AS_REF: usize = 656;
const SOUND_PLAY_INFO_PATH: usize = 48;
const SOUND_PLAY_INFO_LOOPING: usize = 44;
const SOUND_PLAY_INFO_POSITION: usize = 0;
const SOUND_PLAY_INFO_OCCLUSION_POSITION: usize = 12;
const AMBIENT_SOUND_OBJECT_SOUND_HANDLE: usize = 672;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const ASSET_PATH: usize = 16;
const OBJECT_OBJ_FILE: usize = 144;
const AMBIENT_SOUND_OBJECT_DELAY: usize = 648;
const OBJECT_SCENEGRAPH: usize = 344;
const CONTINUOUS: u32 = 0u32;
const EDF_FILE_PATH: u32 = 9u32;
const OCCASIONAL: u32 = 1u32;
const K_TRANSLATE: u32 = 1u32;

// AmbientSoundObject::Initialize
pub(crate) unsafe extern "C" fn ambient_sound_object_initialize(this: Ptr) -> bool {
    unsafe {
        if !ffi::asset_ref_valid(this.add(AMBIENT_SOUND_OBJECT_AS_REF)) {
            return false;
        }
        if (ffi::ambient_sound_get_sound_type(ffi::asset_ref_get(
            this.add(AMBIENT_SOUND_OBJECT_AS_REF),
        )) as i32)
            == (CONTINUOUS as i32)
        {
            let spi_storage = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
            let spi = spi_storage.create(|dst| {
                ffi::init_sound_play_info(dst);
            });
            ffi::basic_string_assign(
                spi.add(SOUND_PLAY_INFO_PATH),
                ffi::ambient_sound_get_path(ffi::asset_ref_get(
                    this.add(AMBIENT_SOUND_OBJECT_AS_REF),
                )),
            );
            *spi.add(SOUND_PLAY_INFO_LOOPING).cast::<bool>() = true;
            view::Components::<3>::load(ffi::object_get_translation(this))
                .store(spi.add(SOUND_PLAY_INFO_POSITION));
            view::Components::<3>::load(spi.add(SOUND_PLAY_INFO_POSITION))
                .store(spi.add(SOUND_PLAY_INFO_OCCLUSION_POSITION));
            *this.add(AMBIENT_SOUND_OBJECT_SOUND_HANDLE).cast::<i32>() =
                ffi::threaded_sound_create_handle(
                    ffi::engine_get_sound(ffi::engine_instance()),
                    c_text(c"Initialize"),
                ) as i32;
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
                ffi::threaded_sound_play(
                    ffi::engine_get_sound(ffi::engine_instance()),
                    tmp.put(*this.add(AMBIENT_SOUND_OBJECT_SOUND_HANDLE).cast::<i32>() as u64),
                    tmp_2.create(|dst| {
                        ffi::init_sound_play_info_2(dst, spi);
                    }),
                );
            }
        }
        true
    }
}

// AmbientSoundObject::AmbientSoundObject
pub(crate) unsafe extern "C" fn initialize_ambient_sound_object_ambient_sound_object(this: Ptr) {
    unsafe {
        *this.add(AMBIENT_SOUND_OBJECT_SOUND_HANDLE).cast::<i32>() = 0i32;
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(1.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
    }
}

// AmbientSoundObject::SetFromDesc
pub(crate) unsafe extern "C" fn ambient_sound_object_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe {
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
                                    key if key == (EDF_FILE_PATH as i32) => {
                                        let type_file_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let type_file = type_file_storage.create(|dst| {
                                            ffi::init_basic_string(dst);
                                        });
                                        ffi::entity_description_field_read_string(field, type_file);
                                        if !(ffi::asset_ref_valid(
                                            this.add(AMBIENT_SOUND_OBJECT_AS_REF),
                                        )) || ffi::std_different(
                                            (ffi::asset_ref_get(
                                                this.add(AMBIENT_SOUND_OBJECT_AS_REF),
                                            ))
                                            .add(ASSET_PATH),
                                            this.add(OBJECT_OBJ_FILE),
                                        ) {
                                            {
                                                let tmp = std::pin::pin!(Storage::<16>::new(Some(
                                                    ffi::drop_asset_ref
                                                )));
                                                ffi::asset_ref_assign(
                                                    this.add(AMBIENT_SOUND_OBJECT_AS_REF),
                                                    tmp.create(|dst| {
                                                        ffi::asset_manager_load_sync(
                                                            dst,
                                                            ffi::engine_get_asset_manager(
                                                                ffi::engine_instance(),
                                                            ),
                                                            type_file,
                                                        );
                                                    }),
                                                );
                                            }
                                            if !ffi::asset_ref_valid(
                                                this.add(AMBIENT_SOUND_OBJECT_AS_REF),
                                            ) {
                                                return false;
                                            }
                                            if (ffi::ambient_sound_get_sound_type(
                                                ffi::asset_ref_get(
                                                    this.add(AMBIENT_SOUND_OBJECT_AS_REF),
                                                ),
                                            )
                                                as i32)
                                                == (OCCASIONAL as i32)
                                            {
                                                *this
                                                    .add(AMBIENT_SOUND_OBJECT_DELAY)
                                                    .cast::<f32>() =
                                                    ffi::ambient_sound_get_delay_no_lower(
                                                        ffi::asset_ref_get(
                                                            this.add(AMBIENT_SOUND_OBJECT_AS_REF),
                                                        ),
                                                    );
                                            }
                                        }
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

// AmbientSoundObject::Moved
pub(crate) unsafe extern "C" fn ambient_sound_object_moved(this: Ptr, type_value: u32) {
    unsafe {
        ffi::object_moved(this, type_value);
        if (((type_value as i32) & (K_TRANSLATE as i32)) != 0i32)
            && !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null()
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::threaded_sound_set_position(
                    ffi::engine_get_sound(ffi::engine_instance()),
                    tmp.put(*this.add(AMBIENT_SOUND_OBJECT_SOUND_HANDLE).cast::<i32>() as u64),
                    ffi::object_get_translation(this),
                );
            }
        }
    }
}

// AmbientSoundObject::InCameraRange
pub(crate) unsafe extern "C" fn ambient_sound_object_in_camera_range(this: Ptr) -> bool {
    unsafe {
        let threshold_distance: f32 = 10.0f32;
        let threshold_distance_squared: f32 = crate::math::scalar::square(threshold_distance);
        let dist_sqrd: f32 = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
            }))
            .sub(view::Components::<3>::load(ffi::object_get_translation(
                this,
            )))
            .length_squared()
        };
        dist_sqrd < threshold_distance_squared
    }
}

// AmbientSoundObject::Update
pub(crate) unsafe extern "C" fn ambient_sound_object_update(this: Ptr, timestep: f32) {
    unsafe {
        if ((ffi::ambient_sound_get_sound_type(ffi::asset_ref_get(
            this.add(AMBIENT_SOUND_OBJECT_AS_REF),
        )) as i32)
            == (OCCASIONAL as i32))
            && ffi::ambient_sound_object_in_camera_range(this)
        {
            {
                let place = this.add(AMBIENT_SOUND_OBJECT_DELAY);
                *place.cast::<f32>() = *place.cast::<f32>() - timestep;
            };
            if *this.add(AMBIENT_SOUND_OBJECT_DELAY).cast::<f32>() <= 0.0f32 {
                let sgr_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                let sgr = sgr_storage.create(|dst| {
                    ffi::asset_manager_load_sync_2(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        ffi::ambient_sound_get_path(ffi::asset_ref_get(
                            this.add(AMBIENT_SOUND_OBJECT_AS_REF),
                        )),
                    );
                });
                let sgpi_storage =
                    std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
                let sgpi = sgpi_storage.create(|dst| {
                    ffi::init_sound_group_play_info(
                        dst,
                        ffi::asset_ref_star(sgr),
                        ffi::object_get_translation(this),
                    );
                });
                let mut handle: u64 = ffi::threaded_sound_create_handle(
                    ffi::engine_get_sound(ffi::engine_instance()),
                    c_text(c"Update"),
                );
                ffi::threaded_sound_play_group(
                    ffi::engine_get_sound(ffi::engine_instance()),
                    (&raw mut handle).cast::<u8>(),
                    sgpi,
                );
                *this.add(AMBIENT_SOUND_OBJECT_DELAY).cast::<f32>() = ffi::ambient_sound_get_delay(
                    ffi::asset_ref_get(this.add(AMBIENT_SOUND_OBJECT_AS_REF)),
                );
            }
        }
    }
}

// AmbientSoundObject::Draw
pub(crate) unsafe extern "C" fn ambient_sound_object_draw(_this: Ptr) {
    {}
}

// AmbientSoundObject::GetDesc
pub(crate) unsafe extern "C" fn ambient_sound_object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::object_get_desc(this, desc);
        ffi::entity_description_add_string(
            desc,
            EDF_FILE_PATH,
            (ffi::asset_ref_get(this.add(AMBIENT_SOUND_OBJECT_AS_REF))).add(ASSET_PATH),
        );
    }
}

pub(in crate::objects) mod lifetime;
