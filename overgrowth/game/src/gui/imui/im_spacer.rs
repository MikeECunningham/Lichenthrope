//! GUI/IMUI/im_spacer from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: im_spacer.cpp
//      Developer: Wolfire Games LLC
//    Description: Blank space element class for creating adhoc GUIs as part
//                 of the UI tools. You probably don't want to create these
//                 yourself, instead use the method in Divider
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
#[path = "bindings/im_spacer.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const IM_SPACER_ORIENTATION: usize = 392;
const IM_SPACER_IS_STATIC: usize = 396;
const DO_VERTICAL: u32 = 0u32;

// IMSpacer::IMSpacer
pub(crate) unsafe fn initialize_im_spacer_im_spacer(this: Ptr, orientation: u32, size: f32) {
    unsafe {
        super::im_element::initialize_unnamed(this);
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(392).write_bytes(0, 8);

        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_spacer_get_element_type_name(dst, this);
                }),
            );
        }
        *this.add(IM_SPACER_ORIENTATION).cast::<u32>() = orientation;
        if (*this.add(IM_SPACER_ORIENTATION).cast::<u32>() as i32) == (DO_VERTICAL as i32) {
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_element_set_size(
                    this,
                    tmp_2.create(|dst| {
                        (view::Components::<2>([*ffi::global_undefinedsize().cast::<f32>(), size]))
                            .store(dst);
                    }),
                );
            }
        } else {
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_element_set_size(
                    this,
                    tmp_3.create(|dst| {
                        (view::Components::<2>([size, *ffi::global_undefinedsize().cast::<f32>()]))
                            .store(dst);
                    }),
                );
            }
        }
        *this.add(IM_SPACER_IS_STATIC).cast::<bool>() = true;
    }
}

// IMSpacer::IMSpacer
pub(crate) unsafe fn initialize_im_spacer_im_spacer_2(this: Ptr, orientation: u32) {
    unsafe {
        super::im_element::initialize_unnamed(this);
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(392).write_bytes(0, 8);

        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_spacer_get_element_type_name(dst, this);
                }),
            );
        }
        // Start with 0 size, we'll
        if (*this.add(IM_SPACER_ORIENTATION).cast::<u32>() as i32) == (DO_VERTICAL as i32) {
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_element_set_size(
                    this,
                    tmp_2.create(|dst| {
                        (view::Components::<2>([
                            *ffi::global_undefinedsize().cast::<f32>(),
                            0.0f32,
                        ]))
                        .store(dst);
                    }),
                );
            }
        } else {
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_element_set_size(
                    this,
                    tmp_3.create(|dst| {
                        (view::Components::<2>([
                            0.0f32,
                            *ffi::global_undefinedsize().cast::<f32>(),
                        ]))
                        .store(dst);
                    }),
                );
            }
        }
        *this.add(IM_SPACER_ORIENTATION).cast::<u32>() = orientation;
        *this.add(IM_SPACER_IS_STATIC).cast::<bool>() = false;
    }
}

// IMSpacer::getElementTypeName
pub(crate) unsafe extern "C" fn im_spacer_get_element_type_name(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, c_text(c"Spacer"));
        output
    }
}

// IMSpacer::~IMSpacer
pub(crate) unsafe extern "C" fn destroy_im_spacer_im_spacer(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_remove_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_spacer_get_element_type_name(dst, this);
                }),
            );
        }

        super::im_element::destroy_im_element_im_element(this);
    }
}

unsafe extern "C" fn delete_widget(this: Ptr) {
    unsafe {
        destroy_im_spacer_im_spacer(this);
        crate::view::allocations::delete_scalar::<400>(this)
    }
}

crate::class::derived_class!("8IMSpacer","9IMElement"; @table 95, {
    let mut entries=super::im_element::methods();
    entries[2]=im_spacer_get_element_type_name as *const ();
    entries[93]=destroy_im_spacer_im_spacer as *const ();
    entries[94]=delete_widget as *const ();
    entries
});
