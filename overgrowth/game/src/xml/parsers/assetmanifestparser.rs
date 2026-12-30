//! XML/Parsers/assetmanifestparser from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: assetmanifestparser.cpp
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
#[path = "bindings/assetmanifestparser.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const ASSET_ID: usize = 0;
const ASSET_PATH: usize = 40;
const ASSET_ASSET_TYPE: usize = 32;
const ASSET_PRELOAD: usize = 72;
const ASSET_LOAD_FLAGS: usize = 76;
const ASSET_MANIFEST_PARSER_ASSETS: usize = 8;
const UNKNOWN: u32 = 0u32;

// AssetManifestParser::Load
pub(crate) unsafe extern "C" fn asset_manifest_parser_load(this: Ptr, path: Ptr) -> u32 {
    unsafe {
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst, view::characters(path).first);
        });
        ffi::ti_xml_document_load_file(doc);
        if !ffi::ti_xml_document_error(doc) {
            let p_root: Ptr = ffi::ti_xml_document_root_element(doc);
            if !p_root.is_null() {
                let mut e: Ptr = ffi::ti_xml_node_first_child_element(p_root, c_text(c"Asset"));
                while !e.is_null() {
                    let a_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_asset)));
                    let a = a_storage.create(|dst| {
                        ffi::init_asset(dst);
                    });
                    ffi::strscpy(
                        a.add(ASSET_ID),
                        ffi::ti_xml_element_attribute(e, c_text(c"id")),
                        32u64,
                    );
                    ffi::basic_string_assign(
                        a.add(ASSET_PATH),
                        ffi::null_as_empty(ffi::ti_xml_element_attribute(e, c_text(c"path")).cast()).cast_mut().cast(),
                    );
                    *a.add(ASSET_ASSET_TYPE).cast::<u32>() = ffi::get_asset_type_value(
                        ffi::null_as_empty(ffi::ti_xml_element_attribute(e, c_text(c"asset_type")).cast()),
                    );
                    *a.add(ASSET_PRELOAD).cast::<bool>() =
                        ffi::says_true(ffi::ti_xml_element_attribute(e, c_text(c"preload")).cast())
                            != 0i32;
                    ffi::string_flags_to_uint32(
                        a.add(ASSET_LOAD_FLAGS).cast(),
                        ffi::null_as_empty(ffi::ti_xml_element_attribute(e, c_text(c"load_flags")).cast()),
                    );
                    ffi::vector_push_back(this.add(ASSET_MANIFEST_PARSER_ASSETS), a);
                    e = ffi::ti_xml_node_next_sibling_element(e, c_text(c"Asset"));
                }
            }
        }
        0i32 as u32
    }
}

// AssetManifestParser::Save
pub(crate) unsafe extern "C" fn asset_manifest_parser_save(_this: Ptr, _path: Ptr) -> bool {
    false
}

// AssetManifestParser::Clear
pub(crate) unsafe extern "C" fn asset_manifest_parser_clear(this: Ptr) {
    unsafe {
        ffi::vector_clear(this.add(ASSET_MANIFEST_PARSER_ASSETS));
    }
}

// AssetManifestParser::Asset::Asset
pub(crate) unsafe extern "C" fn initialize_asset_asset(this: Ptr) {
    unsafe {
        ffi::init_basic_string(this.add(ASSET_PATH));
        *this.add(ASSET_LOAD_FLAGS).cast::<u32>() = 0i32 as u32;
        *this.add(ASSET_ID).cast::<i8>() = 0i8;
        *this.add(ASSET_ASSET_TYPE).cast::<u32>() = UNKNOWN;
        *this.add(ASSET_PRELOAD).cast::<bool>() = false;
    }
}

pub(crate) mod interface {
    use super::{
        asset_manifest_parser_clear as clear, asset_manifest_parser_load as load,
        asset_manifest_parser_save as save,
    };
    crate::class::derived_class!("19AssetManifestParser", crate::xml::parsers::base::INFO;load,save,clear);
}
