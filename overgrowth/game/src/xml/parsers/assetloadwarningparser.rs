//! XML/Parsers/assetloadwarningparser from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: assetloadwarningparser.cpp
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
#[path = "bindings/assetloadwarningparser.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, text, view};
use view::tree::{lookup::Key, mutation::Ops};

const ASSET_WARNING_PATH: usize = 0;
const ASSET_WARNING_LOAD_FLAGS: usize = 32;
const ASSET_WARNING_ASSET_TYPE: usize = 40;
const ASSET_WARNING_LEVEL_NAME: usize = 72;
const ASSET_LOAD_WARNING_PARSER_ASSET_WARNINGS: usize = 8;

// A warning is ordered by type, flags, path and level. The SDK can also
// construct this set through an inline AssetManager::LoadSync<T> instantiation.
// The layout and key offsets are checked in the parser's ABI file.
const WARNING_SIZE: usize = 104;
const WARNINGS: Ops = Ops::owned(32 + WARNING_SIZE, 0, copy_warning, destroy_warning);

unsafe extern "C" fn copy_warning(out: Ptr, value: Ptr, _: Ptr) {
    unsafe {
        initialize_asset_warning_asset_warning(
            out,
            value,
            value.add(ASSET_WARNING_LOAD_FLAGS).cast::<u32>().read(),
            value.add(ASSET_WARNING_ASSET_TYPE),
            value.add(ASSET_WARNING_LEVEL_NAME),
        );
    }
}

unsafe extern "C" fn destroy_warning(warning: Ptr) {
    unsafe {
        text::destroy(warning.add(ASSET_WARNING_LEVEL_NAME));
        text::destroy(warning.add(ASSET_WARNING_ASSET_TYPE));
        text::destroy(warning.add(ASSET_WARNING_PATH));
    }
}

/// The loader supplies a string path and borrowed C names. Copy before
/// returning, since a nested load can replace the level name or its buffer.
pub(crate) unsafe fn record(parser: Ptr, path: Ptr, flags: u32, name: Ptr, level: Ptr) {
    unsafe {
        let value = std::pin::pin!(Storage::<WARNING_SIZE>::new(Some(destroy_warning)));
        let warning = value.create(|dst| {
            text::copy(dst, path);
            dst.add(ASSET_WARNING_LOAD_FLAGS).cast::<u32>().write(flags);
            text::from_c(dst.add(ASSET_WARNING_ASSET_TYPE), name);
            text::from_c(dst.add(ASSET_WARNING_LEVEL_NAME), level);
        });
        asset_load_warning_parser_add_asset_warning(parser, warning);
    }
}

// AssetLoadWarningParser::AssetWarning::AssetWarning
pub(crate) unsafe extern "C" fn initialize_asset_warning_asset_warning(
    this: Ptr,
    path: Ptr,
    load_flags: u32,
    asset_type: Ptr,
    level_name: Ptr,
) {
    unsafe {
        text::copy(this.add(ASSET_WARNING_PATH), path);
        *this.add(ASSET_WARNING_LOAD_FLAGS).cast::<u32>() = load_flags;
        text::copy(this.add(ASSET_WARNING_ASSET_TYPE), asset_type);
        text::copy(this.add(ASSET_WARNING_LEVEL_NAME), level_name);
    }
}

// AssetLoadWarningParser::Load
pub(crate) unsafe extern "C" fn asset_load_warning_parser_load(this: Ptr, path: Ptr) -> u32 {
    unsafe {
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst, view::characters(path).first);
        });
        ffi::ti_xml_document_load_file(doc);
        if !ffi::ti_xml_document_error(doc) {
            let p_root: Ptr = ffi::ti_xml_document_root_element(doc);
            if !p_root.is_null() {
                let mut e: Ptr =
                    ffi::ti_xml_node_first_child_element(p_root, c_text(c"AssetWarning"));
                while !e.is_null() {
                    let attr =
                        |name| ffi::null_as_empty(ffi::ti_xml_element_attribute(e, c_text(name)).cast());
                    let mut flags = 0u32;
                    ffi::string_flags_to_uint32((&raw mut flags).cast(), attr(c"load_flags"));
                    let path = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
                    record(
                        this,
                        path.create(|dst| text::from_c(dst, attr(c"path").cast_mut().cast())),
                        flags,
                        attr(c"asset_type").cast_mut().cast(),
                        attr(c"level_name").cast_mut().cast(),
                    );
                    e = ffi::ti_xml_node_next_sibling_element(e, c_text(c"AssetWarning"));
                }
            }
        }
        0i32 as u32
    }
}

// AssetLoadWarningParser::Save
pub(crate) unsafe extern "C" fn asset_load_warning_parser_save(this: Ptr, path: Ptr) -> bool {
    unsafe {
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document_2(dst);
        });
        let decl: Ptr = ffi::new_ti_xml_declaration(c_text(c"2.0"), c_text(c""), c_text(c""));
        let root: Ptr = ffi::new_ti_xml_element(c_text(c"AssetWarnings"));
        {
            let range1: Ptr = this.add(ASSET_LOAD_WARNING_PARSER_ASSET_WARNINGS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::set_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::set_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let asset_warning: Ptr = ffi::rb_tree_const_iterator_star(begin1);
                    {
                        let e: Ptr = ffi::new_ti_xml_element(c_text(c"AssetWarning"));
                        ffi::ti_xml_element_set_attribute(
                            e,
                            c_text(c"asset_type"),
                            view::characters(asset_warning.add(ASSET_WARNING_ASSET_TYPE)).first,
                        );
                        ffi::ti_xml_element_set_attribute(
                            e,
                            c_text(c"path"),
                            view::characters(asset_warning.add(ASSET_WARNING_PATH)).first,
                        );
                        ffi::ti_xml_element_set_attribute(
                            e,
                            c_text(c"level_name"),
                            view::characters(asset_warning.add(ASSET_WARNING_LEVEL_NAME)).first,
                        );
                        let mut flags = [0; 9];
                        ffi::flags_to_string(
                            &mut flags,
                            *asset_warning.add(ASSET_WARNING_LOAD_FLAGS).cast::<u32>(),
                        );
                        ffi::ti_xml_element_set_attribute(e, c_text(c"load_flags"), flags.as_mut_ptr().cast());
                        ffi::ti_xml_node_link_end_child(root, e);
                    }
                }
                ffi::rb_tree_const_iterator_next(begin1);
            }
        }
        ffi::ti_xml_node_link_end_child(doc, decl);
        ffi::ti_xml_node_link_end_child(doc, root);
        ffi::ti_xml_document_save_file(doc, view::characters(path).first);
        true
    }
}

// AssetLoadWarningParser::Clear
pub(crate) unsafe extern "C" fn asset_load_warning_parser_clear(this: Ptr) {
    unsafe {
        WARNINGS.clear(this.add(ASSET_LOAD_WARNING_PARSER_ASSET_WARNINGS));
    }
}

// AssetLoadWarningParser::AddAssetWarning
pub(crate) unsafe extern "C" fn asset_load_warning_parser_add_asset_warning(
    this: Ptr,
    asset_warning: Ptr,
) {
    unsafe {
        let mut result = [0usize; 2];
        WARNINGS.insert(
            Key::Warning,
            result.as_mut_ptr().cast(),
            this.add(ASSET_LOAD_WARNING_PARSER_ASSET_WARNINGS),
            asset_warning,
            std::ptr::null_mut(),
            false,
        );
    }
}

// operator<

#[cfg(test)]
mod tests {
    use super::*;
    use view::tree;

    #[test]
    fn warnings_own_their_strings_and_sort_by_type_flags_path_and_level() {
        let mut memory = [0usize; 7];
        let parser: Ptr = memory.as_mut_ptr().cast();
        unsafe {
            let set = parser.add(ASSET_LOAD_WARNING_PARSER_ASSET_WARNINGS);
            view::owners::tree(set);
            for (path, flags, kind, level) in [
                (c"b", 1, c"Map", c"cave"),
                (c"a", 1, c"Map", c"tunnel"),
                (c"a", 1, c"Map", c"camp"),
                (c"a", 1, c"Map", c"tunnel"),
                (c"z", 0, c"Map", c"cave"),
                (
                    c"Data/Textures/Characters/long_filename.tga",
                    2,
                    c"Background art texture",
                    c"A very long campaign level name",
                ),
            ] {
                let key = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
                record(
                    parser,
                    key.create(|out| text::from_c(out, c_text(path))),
                    flags,
                    c_text(kind),
                    c_text(level),
                );
            }
            assert_eq!(tree::size(set), 5);
            let mut node = 0usize;
            let it = (&raw mut node).cast();
            tree::begin(it, set);
            for level in [
                "A very long campaign level name",
                "cave",
                "camp",
                "tunnel",
                "cave",
            ] {
                let w = tree::value(it);
                assert_eq!(
                    text::bytes(w.add(ASSET_WARNING_LEVEL_NAME)),
                    level.as_bytes()
                );
                tree::next(it);
            }
            asset_load_warning_parser_clear(parser);
            assert!(tree::empty(set));
        }
    }
}

pub(crate) mod interface {
    use super::{
        asset_load_warning_parser_clear as clear, asset_load_warning_parser_load as load,
        asset_load_warning_parser_save as save,
    };
    crate::class::derived_class!("22AssetLoadWarningParser", crate::xml::parsers::base::INFO;load,save,clear);
    pub(crate) unsafe extern "C" fn create(p: crate::Ptr) {
        unsafe {
            p.write_bytes(0, 56);
            p.cast::<*const ()>().write(VIRTUALS);
            crate::view::owners::tree(p.add(8));
        }
    }
}
