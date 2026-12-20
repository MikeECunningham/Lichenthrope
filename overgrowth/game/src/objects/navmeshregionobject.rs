//! Objects/navmeshregionobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: navmeshregionobject.cpp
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
#[path = "bindings/navmeshregionobject.rs"]
mod ffi;
use crate::{Ptr, Storage, view};

const OBJECT_PERMISSION_FLAGS: usize = 40;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const OBJECT_BOX_COLOR: usize = 48;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const CAN_TRANSLATE: u32 = 2u32;
const CAN_SCALE: u32 = 4u32;
const CAN_SELECT: u32 = 8u32;
const CAN_COPY: u32 = 32u32;
const CAN_DELETE: u32 = 16u32;
const K_IN_GAME: u32 = 0u32;
const K_PREVIEW_CAMERA: u32 = 2u32;

// NavmeshRegionObject::NavmeshRegionObject
pub(crate) unsafe extern "C" fn initialize_navmesh_region_object_navmesh_region_object(this: Ptr) {
    unsafe {
        *this.add(OBJECT_PERMISSION_FLAGS).cast::<i32>() =
            ((((CAN_TRANSLATE as i32) | (CAN_SCALE as i32)) | (CAN_SELECT as i32))
                | (CAN_COPY as i32))
                | (CAN_DELETE as i32);
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(1.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            view::Components::<4>::load(tmp_2.create(|dst| {
                (view::Components::<4>([0.1_f32, 0.1_f32, 1.0f32, 1.0f32])).store(dst);
            }))
            .store(this.add(OBJECT_BOX_COLOR));
        }
    }
}

// NavmeshRegionObject::Draw
pub(crate) unsafe extern "C" fn navmesh_region_object_draw(this: Ptr) {
    unsafe {
        // Check if we should be drawn.
        if (((*((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
            .cast::<Ptr>())
        .add(MAP_EDITOR_STATE))
        .cast::<u32>() as i32)
            == (K_IN_GAME as i32))
            || ffi::graphics_media_mode(ffi::graphics_instance()))
            || (ffi::camera_get_flags(ffi::active_cameras_get()) == (K_PREVIEW_CAMERA as i32))
        {
        }
    }
}

// NavmeshRegionObject::GetDesc
pub(crate) unsafe extern "C" fn navmesh_region_object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::object_get_desc(this, desc);
    }
}

// NavmeshRegionObject::SetFromDesc
pub(crate) unsafe extern "C" fn navmesh_region_object_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe { ffi::object_set_from_desc(this, desc) }
}

// NavmeshRegionObject::Initialize
pub(crate) unsafe extern "C" fn navmesh_region_object_initialize(_this: Ptr) -> bool {
    true
}

// NavmeshRegionObject::GetMinBounds
pub(crate) unsafe extern "C" fn navmesh_region_object_get_min_bounds(
    this: Ptr,
) -> crate::view::Components<3> {
    let mut corner = [-0.5f32, -0.5f32, -0.5f32, 1.0];
    unsafe { ffi::mat4_star(ffi::object_get_transform(this), corner.as_mut_ptr().cast()).xyz() }
}

// NavmeshRegionObject::GetMaxBounds
pub(crate) unsafe extern "C" fn navmesh_region_object_get_max_bounds(
    this: Ptr,
) -> crate::view::Components<3> {
    let mut corner = [0.5f32, 0.5f32, 0.5f32, 1.0];
    unsafe { ffi::mat4_star(ffi::object_get_transform(this), corner.as_mut_ptr().cast()).xyz() }
}

pub(in crate::objects) mod lifetime;
