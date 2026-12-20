//! AI/mesh_loader_obj from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: mesh_loader_obj.cpp
//      Developer: External
//         Author:
//    Description: This is a utility file from the Recast project which has been
//                 extracted and modified by Wolfire Games LLC
//        License: Read below
//-----------------------------------------------------------------------------

//
// Copyright (c) 2009-2010 Mikko Mononen memon@inside.org
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.
//


#[rustfmt::skip]
#[path = "bindings/mesh_loader_obj.rs"]
mod ffi;
use crate::{NULL, Ptr};

const RC_MESH_LOADER_OBJ_M_FILENAME: usize = 0;
const RC_MESH_LOADER_OBJ_M_SCALE: usize = 32;
const RC_MESH_LOADER_OBJ_M_VERTS: usize = 40;
const RC_MESH_LOADER_OBJ_M_TRIS: usize = 48;
const RC_MESH_LOADER_OBJ_M_NORMALS: usize = 56;
const RC_MESH_LOADER_OBJ_M_VERT_COUNT: usize = 64;
const RC_MESH_LOADER_OBJ_M_TRI_COUNT: usize = 68;

// rcMeshLoaderObj::rcMeshLoaderObj
pub(crate) unsafe fn initialize_rc_mesh_loader_obj_rc_mesh_loader_obj(this: Ptr) {
    unsafe {
        ffi::init_basic_string(this.add(RC_MESH_LOADER_OBJ_M_FILENAME));
        *this.add(RC_MESH_LOADER_OBJ_M_SCALE).cast::<f32>() = 1.0f32;
        *this.add(RC_MESH_LOADER_OBJ_M_VERTS).cast::<Ptr>() = NULL;
        *this.add(RC_MESH_LOADER_OBJ_M_TRIS).cast::<Ptr>() = NULL;
        *this.add(RC_MESH_LOADER_OBJ_M_NORMALS).cast::<Ptr>() = NULL;
        *this.add(RC_MESH_LOADER_OBJ_M_VERT_COUNT).cast::<i32>() = 0i32;
        *this.add(RC_MESH_LOADER_OBJ_M_TRI_COUNT).cast::<i32>() = 0i32;
    }
}

// rcMeshLoaderObj::~rcMeshLoaderObj
#[unsafe(export_name = "_ZN15rcMeshLoaderObjD1Ev")]
pub(crate) unsafe extern "C" fn destroy_rc_mesh_loader_obj_rc_mesh_loader_obj(this: Ptr) {
    unsafe {
        ffi::delete_float(*this.add(RC_MESH_LOADER_OBJ_M_VERTS).cast::<Ptr>());
        ffi::delete_float(*this.add(RC_MESH_LOADER_OBJ_M_NORMALS).cast::<Ptr>());
        ffi::delete_int(*this.add(RC_MESH_LOADER_OBJ_M_TRIS).cast::<Ptr>());
        crate::text::destroy(this.add(RC_MESH_LOADER_OBJ_M_FILENAME));
    }
}

pub(crate) unsafe extern "C" fn rc_mesh_loader_obj_load_store(
    ptr_2: Ptr,
    v: Ptr,
    nv: i32,
    t: Ptr,
    n: Ptr,
    nt: i32,
) {
    unsafe {
        {
            let dest: Ptr = ptr_2;
            ffi::delete_float(*dest.add(RC_MESH_LOADER_OBJ_M_VERTS).cast::<Ptr>());
            ffi::delete_int(*dest.add(RC_MESH_LOADER_OBJ_M_TRIS).cast::<Ptr>());
            ffi::delete_float(*dest.add(RC_MESH_LOADER_OBJ_M_NORMALS).cast::<Ptr>());
            *dest.add(RC_MESH_LOADER_OBJ_M_VERTS).cast::<Ptr>() =
                ffi::new_array_float(3i32.wrapping_mul(nv) as u64);
            *dest.add(RC_MESH_LOADER_OBJ_M_TRIS).cast::<Ptr>() =
                ffi::new_array_int(3i32.wrapping_mul(nt) as u64);
            *dest.add(RC_MESH_LOADER_OBJ_M_NORMALS).cast::<Ptr>() =
                ffi::new_array_float(3i32.wrapping_mul(nt) as u64);
            if nv != 0i32 {
                ffi::memcpy(
                    *dest.add(RC_MESH_LOADER_OBJ_M_VERTS).cast::<Ptr>(),
                    v,
                    (3i32.wrapping_mul(nv) as u64).wrapping_mul(4u64),
                );
            }
            if nt != 0i32 {
                ffi::memcpy(
                    *dest.add(RC_MESH_LOADER_OBJ_M_TRIS).cast::<Ptr>(),
                    t,
                    (3i32.wrapping_mul(nt) as u64).wrapping_mul(4u64),
                );
                ffi::memcpy(
                    *dest.add(RC_MESH_LOADER_OBJ_M_NORMALS).cast::<Ptr>(),
                    n,
                    (3i32.wrapping_mul(nt) as u64).wrapping_mul(4u64),
                );
            }
            *dest.add(RC_MESH_LOADER_OBJ_M_VERT_COUNT).cast::<i32>() = nv;
            *dest.add(RC_MESH_LOADER_OBJ_M_TRI_COUNT).cast::<i32>() = nt;
        }
    }
}
