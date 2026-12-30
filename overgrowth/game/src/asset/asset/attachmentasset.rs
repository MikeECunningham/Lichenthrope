//! Asset/Asset/attachmentasset from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: attachementasset.cpp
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
#[path = "bindings/attachmentasset.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text};

const ATTACHMENT_ANIM: usize = 56;
const ATTACHMENT_IK_CHAIN_LABEL: usize = 88;
const ATTACHMENT_IK_CHAIN_BONE: usize = 120;
const ATTACHMENT_MIRROR_ALLOWED: usize = 124;

// Attachment::clear
pub(crate) unsafe extern "C" fn attachment_clear(this: Ptr) {
    unsafe {
        ffi::basic_string_clear(this.add(ATTACHMENT_ANIM));
        ffi::basic_string_clear(this.add(ATTACHMENT_IK_CHAIN_LABEL));
        *this.add(ATTACHMENT_IK_CHAIN_BONE).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(ATTACHMENT_MIRROR_ALLOWED).cast::<bool>() = false;
    }
}

// Attachment::Load
pub(crate) unsafe extern "C" fn attachment_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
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
                    ffi::init_basic_string(dst, c_text(c"Attachment"));
                }),
            )
        } {
            ffi::attachment_clear(this);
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
                    if ffi::std_equal(field_str, c_text(c"anim")) {
                        ffi::basic_string_assign(
                            this.add(ATTACHMENT_ANIM),
                            ffi::ti_xml_element_get_text(field),
                        );
                    } else {
                        if ffi::std_equal(field_str, c_text(c"attach")) {
                            let mut tf: Ptr = NULL;
                            tf = ffi::ti_xml_element_attribute(field, c_text(c"ik_chain"));
                            if !tf.is_null() {
                                ffi::basic_string_assign(this.add(ATTACHMENT_IK_CHAIN_LABEL), tf);
                            }
                            ffi::ti_xml_element_query_int_attribute(
                                field,
                                c_text(c"bone"),
                                this.add(ATTACHMENT_IK_CHAIN_BONE),
                            );
                        } else {
                            if ffi::std_equal(field_str, c_text(c"mirror")) {
                                let mut tf_2: Ptr = NULL;
                                tf_2 = ffi::ti_xml_element_attribute(field, c_text(c"allow"));
                                if !tf_2.is_null() && (ffi::strcmp(tf_2, c_text(c"true")) == 0i32) {
                                    *this.add(ATTACHMENT_MIRROR_ALLOWED).cast::<bool>() = true;
                                }
                            }
                        }
                    }
                }
                field = ffi::ti_xml_node_next_sibling_element(field);
            }
        } else {
            return 2i32;
        }
        0i32
    }
}

// Attachment::GetLoadErrorString
pub(crate) unsafe extern "C" fn attachment_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// Attachment::Unload
pub(crate) unsafe extern "C" fn attachment_unload(_this: Ptr) {
    {}
}

// Attachment::ReportLoad
pub(crate) unsafe extern "C" fn attachment_report_load(_this: Ptr) {
    {}
}

// Attachment::NewLoader
pub(crate) unsafe extern "C" fn attachment_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::attachmentasset() }
}

crate::asset::lifetime::asset!(
    "10Attachment", crate::asset::assetbase::INFO, 128;
    super::attachment_report_load, super::attachment_new_loader;
    members {
        56 => crate::view::nodes::Text,
        88 => crate::view::nodes::Text,
    }
);
