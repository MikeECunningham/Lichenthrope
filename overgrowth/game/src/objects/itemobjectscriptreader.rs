//! Objects/itemobjectscriptreader from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: itemobjectscriptreader.cpp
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
#[path = "bindings/itemobjectscriptreader.rs"]
mod ffi;
use crate::{NULL, Ptr};

const ITEM_OBJECT_SCRIPT_READER_INVALIDATE_CALLBACK: usize = 136;
const ITEM_OBJECT_SCRIPT_READER_CALLBACK_PTR: usize = 128;
const ITEM_OBJECT_SCRIPT_READER_OBJ: usize = 8;
const ITEM_OBJECT_SCRIPT_READER_CONSTRAINT: usize = 16;
const ITEM_OBJECT_SCRIPT_READER_JUST_CREATED: usize = 88;
const ITEM_OBJECT_SCRIPT_READER_HOLDING: usize = 89;
const ITEM_OBJECT_SCRIPT_READER_STUCK: usize = 90;
const ITEM_OBJECT_SCRIPT_READER_CHAR_ID: usize = 92;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE: usize = 96;
const AT_UNSPECIFIED: u32 = 3u32;

// ItemObjectScriptReader::Invalidate
pub(crate) unsafe extern "C" fn item_object_script_reader_invalidate(this: Ptr) {
    unsafe {
        if !(*this
            .add(ITEM_OBJECT_SCRIPT_READER_INVALIDATE_CALLBACK)
            .cast::<Ptr>())
        .is_null()
        {
            std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr, Ptr) -> ()>(
                *this
                    .add(ITEM_OBJECT_SCRIPT_READER_INVALIDATE_CALLBACK)
                    .cast::<Ptr>(),
            )(
                this,
                *this
                    .add(ITEM_OBJECT_SCRIPT_READER_CALLBACK_PTR)
                    .cast::<Ptr>(),
            );
        }
    }
}

// ItemObjectScriptReader::Detach
pub(crate) unsafe extern "C" fn item_object_script_reader_detach(this: Ptr) {
    unsafe {
        if !(*this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>()).is_null() {
            ffi::item_object_remove_reader(
                *this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>(),
                this,
            );
            if !(*this.add(ITEM_OBJECT_SCRIPT_READER_CONSTRAINT).cast::<Ptr>()).is_null() {
                ffi::item_object_remove_constraint(
                    *this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>(),
                    this.add(ITEM_OBJECT_SCRIPT_READER_CONSTRAINT),
                );
            }
        }
        *this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>() = NULL;
    }
}

// ItemObjectScriptReader::AttachToItemObject
pub(crate) unsafe extern "C" fn item_object_script_reader_attach_to_item_object(
    this: Ptr,
    obj: Ptr,
) {
    unsafe {
        ffi::item_object_script_reader_detach(this);
        *this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>() = obj;
        ffi::item_object_add_reader(*this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>(), this);
    }
}

// ItemObjectScriptReader::~ItemObjectScriptReader
pub(crate) unsafe extern "C" fn destroy_item_object_script_reader_item_object_script_reader(
    this: Ptr,
) {
    unsafe {
        ffi::item_object_script_reader_detach(this);
    }
}

// ItemObjectScriptReader::valid
pub(crate) unsafe extern "C" fn item_object_script_reader_valid(this: Ptr) -> bool {
    unsafe { *this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>() != NULL }
}

// ItemObjectScriptReader::ItemObjectScriptReader
pub(crate) unsafe extern "C" fn initialize_item_object_script_reader_item_object_script_reader(
    this: Ptr,
) {
    unsafe {
        *this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>() = NULL;
        *this.add(ITEM_OBJECT_SCRIPT_READER_CONSTRAINT).cast::<Ptr>() = NULL;
        *this
            .add(ITEM_OBJECT_SCRIPT_READER_JUST_CREATED)
            .cast::<bool>() = true;
        *this.add(ITEM_OBJECT_SCRIPT_READER_HOLDING).cast::<bool>() = false;
        *this.add(ITEM_OBJECT_SCRIPT_READER_STUCK).cast::<bool>() = false;
        *this.add(ITEM_OBJECT_SCRIPT_READER_CHAR_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this
            .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE)
            .cast::<u32>() = AT_UNSPECIFIED;
    }
}

// ItemObjectScriptReader::SetPhysicsTransform
pub(crate) unsafe extern "C" fn item_object_script_reader_set_physics_transform(
    this: Ptr,
    transform: Ptr,
) {
    unsafe {
        if !(*this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>()).is_null() {
            ffi::item_object_set_physics_transform(
                *this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>(),
                transform,
            );
        }
    }
}

// ItemObjectScriptReader::ActivatePhysics
pub(crate) unsafe extern "C" fn item_object_script_reader_activate_physics(this: Ptr) {
    unsafe {
        if !(*this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>()).is_null() {
            ffi::item_object_activate_physics(
                *this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>(),
            );
        }
    }
}

// ItemObjectScriptReader::SetInterpInfo
pub(crate) unsafe extern "C" fn item_object_script_reader_set_interp_info(
    this: Ptr,
    count: i32,
    period: i32,
) {
    unsafe {
        if !(*this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>()).is_null() {
            ffi::item_object_set_interpolation(
                *this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>(),
                period.wrapping_sub(count),
                period,
            );
        }
    }
}

// ItemObjectScriptReader::GetAttached
pub(crate) unsafe extern "C" fn item_object_script_reader_get_attached(this: Ptr) -> Ptr {
    unsafe { *this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>() }
}

// ItemObjectScriptReader::SetInvalidateCallback
pub(crate) unsafe extern "C" fn item_object_script_reader_set_invalidate_callback(
    this: Ptr,
    func: Ptr,
    callback_ptr: Ptr,
) {
    unsafe {
        *this
            .add(ITEM_OBJECT_SCRIPT_READER_INVALIDATE_CALLBACK)
            .cast::<Ptr>() = func;
        *this
            .add(ITEM_OBJECT_SCRIPT_READER_CALLBACK_PTR)
            .cast::<Ptr>() = callback_ptr;
    }
}

// ItemObjectScriptReader::AddConstraint
pub(crate) unsafe extern "C" fn item_object_script_reader_add_constraint(
    this: Ptr,
    bullet_object: Ptr,
) {
    unsafe {
        ffi::item_object_script_reader_remove_constraint(this);
        *this.add(ITEM_OBJECT_SCRIPT_READER_CONSTRAINT).cast::<Ptr>() =
            ffi::item_object_add_constraint(
                *this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>(),
                bullet_object,
            );
    }
}

// ItemObjectScriptReader::RemoveConstraint
pub(crate) unsafe extern "C" fn item_object_script_reader_remove_constraint(this: Ptr) {
    unsafe {
        if !(*this.add(ITEM_OBJECT_SCRIPT_READER_CONSTRAINT).cast::<Ptr>()).is_null() {
            ffi::item_object_remove_constraint(
                *this.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>(),
                this.add(ITEM_OBJECT_SCRIPT_READER_CONSTRAINT),
            );
        }
    }
}

mod lifetime {
    use crate::{
        Ptr,
        view::{allocations, nodes::Field, records::attachments::Reader},
    };
    crate::class::root_class!("22ItemObjectScriptReader"; release, deleting);
    pub(crate) const ADDRESS: *const () = VIRTUALS;
    unsafe extern "C" fn release(p: Ptr) {
        unsafe { Reader::release(p) }
    }
    unsafe extern "C" fn deleting(p: Ptr) {
        unsafe {
            Reader::release(p);
            allocations::delete_scalar::<144>(p);
        }
    }
}
pub(crate) use lifetime::ADDRESS;
