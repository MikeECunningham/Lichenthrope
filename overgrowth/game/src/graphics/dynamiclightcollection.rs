//! Graphics/dynamiclightcollection from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: dynamiclightcollection.cpp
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
#[path = "bindings/dynamiclightcollection.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, view};

const DYNAMIC_LIGHT_COLLECTION_NEXT_ID: usize = 24;
const DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS: usize = 0;
const DYNAMIC_LIGHT_POS: usize = 4;
const DYNAMIC_LIGHT_ID: usize = 0;
const DYNAMIC_LIGHT_COLOR: usize = 16;
const DYNAMIC_LIGHT_RADIUS: usize = 28;

// DynamicLightCollection::DynamicLightCollection
pub(crate) unsafe extern "C" fn initialize_dynamic_light_collection_dynamic_light_collection(
    this: Ptr,
) {
    unsafe {
        crate::view::owners::vector(this.add(DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS));
        *this.add(DYNAMIC_LIGHT_COLLECTION_NEXT_ID).cast::<i32>() = 0i32;
    }
}

// DynamicLightCollection::AddLight
pub(crate) unsafe extern "C" fn dynamic_light_collection_add_light(
    this: Ptr,
    pos: Ptr,
    color: Ptr,
    radius: f32,
) -> i32 {
    unsafe {
        ffi::vector_resize(
            this.add(DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS),
            (view::elements::<32>(this.add(DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS)).len())
                .wrapping_add(1i32 as u64),
        );
        let light: Ptr =
            view::elements::<32>(this.add(DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS)).back();
        view::Components::<3>::load(pos).store(light.add(DYNAMIC_LIGHT_POS));
        *light.add(DYNAMIC_LIGHT_ID).cast::<i32>() = {
            let place = this.add(DYNAMIC_LIGHT_COLLECTION_NEXT_ID);
            let previous = *place.cast::<i32>();
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            previous
        };
        view::Components::<3>::load(color).store(light.add(DYNAMIC_LIGHT_COLOR));
        *light.add(DYNAMIC_LIGHT_RADIUS).cast::<f32>() = radius;
        *light.add(DYNAMIC_LIGHT_ID).cast::<i32>()
    }
}

// DynamicLightCollection::DeleteLight
pub(crate) unsafe extern "C" fn dynamic_light_collection_delete_light(this: Ptr, id: i32) -> bool {
    unsafe {
        {
            let mut i: i32 = 0i32;
            let len: i32 = view::elements::<32>(this.add(DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS))
                .len() as i32;
            while i < len {
                {
                    if *((view::elements::<32>(this.add(DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS))
                        .get(i as u64))
                    .add(DYNAMIC_LIGHT_ID))
                    .cast::<i32>()
                        == id
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_4.create(|dst|{
                                ffi::vector_erase(
                                    dst,
                                     this.add(DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS),
                                     tmp_3.create(|dst|{
                                        ffi::init_normal_iterator(
                                            dst,
                                             tmp_2.create(|dst|{
                                                view::set_pointer(
                                                    dst,
                                                    view::cursor(
                                                        tmp.create(|dst|{
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<32>(this.add(DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS)).first
                                                            );
                                                        })
                                                    ).wrapping_offset(((i as i64) as isize).wrapping_mul(32))
                                                );
                                            })
                                        );
                                    })
                                );
                            });
                        }
                        return true;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        false
    }
}

// DynamicLightCollection::Init
pub(crate) unsafe extern "C" fn dynamic_light_collection_init(_this: Ptr) {
    {}
}

// DynamicLightCollection::Dispose
pub(crate) unsafe extern "C" fn dynamic_light_collection_dispose(_this: Ptr) {
    {}
}

// DynamicLightCollection::GetLightFromID
pub(crate) unsafe extern "C" fn dynamic_light_collection_get_light_from_id(
    this: Ptr,
    id: i32,
) -> Ptr {
    unsafe {
        {
            let range1: Ptr = this.add(DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS);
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
                    let dynamic_light: Ptr = view::cursor(begin1);
                    {
                        if *dynamic_light.add(DYNAMIC_LIGHT_ID).cast::<i32>() == id {
                            return dynamic_light;
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        NULL
    }
}

// DynamicLightCollection::Draw
pub(crate) unsafe extern "C" fn dynamic_light_collection_draw(_this: Ptr, _bw: Ptr) {
    {}
}

pub(crate) unsafe extern "C" fn lights(this: Ptr) -> Ptr {
    unsafe { this.add(DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS) }
}

pub(crate) unsafe extern "C" fn release_1(p: crate::Ptr) {
    unsafe {
        crate::view::vector::Ops::plain(32).free(p.add(DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS));
    }
}
