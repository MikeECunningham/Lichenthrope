//! XML/Parsers/manifestparser from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: manifestparser.cpp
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
#[path = "bindings/manifestparser.rs"]
mod ffi;
pub(crate) mod descriptors;
use crate::{Ptr, Storage, c_text, view};

const ITEM_PATH: usize = 0;
const ITEM_TYPE: usize = 32;
const ITEM_HASH: usize = 64;
const BUILDER_RESULT_SUCCESS: usize = 160;
const BUILDER_RESULT_FRESH_BUILT: usize = 161;
const BUILDER_RESULT_ITEMS: usize = 168;
const GENERATOR_RESULT_DEST: usize = 0;
const GENERATOR_RESULT_DEST_HASH: usize = 32;
const GENERATOR_RESULT_GENERATOR: usize = 64;
const GENERATOR_RESULT_GENERATOR_VERSION: usize = 96;
const GENERATOR_RESULT_TYPE: usize = 128;
const GENERATOR_RESULT_SUCCESS: usize = 160;
const GENERATOR_RESULT_FRESH_BUILT: usize = 161;
const MANIFEST_BUILDER_RESULTS: usize = 0;
const MANIFEST_GENERATOR_RESULTS: usize = 24;
const MANIFEST_XML_PARSER_MANIFEST: usize = 8;
const ERROR: u32 = 16u32;

// ManifestXMLParser::Item::Item
pub(crate) unsafe extern "C" fn initialize_item_item(
    this: Ptr,
    path: Ptr,
    type_value: Ptr,
    hash: Ptr,
) {
    unsafe {
        ffi::init_basic_string(this.add(ITEM_PATH), path);
        ffi::init_basic_string(this.add(ITEM_TYPE), type_value);
        ffi::init_basic_string(this.add(ITEM_HASH), hash);
    }
}

// ManifestXMLParser::GeneratorResult::GeneratorResult
pub(crate) unsafe extern "C" fn initialize_generator_result_generator_result(
    this: Ptr,
    dest: Ptr,
    dest_hash: Ptr,
    generator: Ptr,
    generator_version: Ptr,
    type_value: Ptr,
    success: bool,
    fresh_built: bool,
) {
    unsafe {
        ffi::init_basic_string(this.add(GENERATOR_RESULT_DEST), dest);
        ffi::init_basic_string(this.add(GENERATOR_RESULT_DEST_HASH), dest_hash);
        ffi::init_basic_string(this.add(GENERATOR_RESULT_GENERATOR), generator);
        ffi::init_basic_string(
            this.add(GENERATOR_RESULT_GENERATOR_VERSION),
            generator_version,
        );
        ffi::init_basic_string(this.add(GENERATOR_RESULT_TYPE), type_value);
        *this.add(GENERATOR_RESULT_SUCCESS).cast::<bool>() = success;
        *this.add(GENERATOR_RESULT_FRESH_BUILT).cast::<bool>() = fresh_built;
    }
}

// ManifestXMLParser::Load
pub(crate) unsafe extern "C" fn manifest_xml_parser_load(this: Ptr, manifest_path: Ptr) -> bool {
    unsafe {
        ffi::manifest_xml_parser_clear(this);
        let cr_storage = std::pin::pin!(Storage::<1>::new(None));
        let cr = cr_storage.create(|dst| {
            ffi::init_common_regex(dst.cast());
        });
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst, view::characters(manifest_path).first);
        });
        ffi::ti_xml_document_load_file(doc);
        if !ffi::ti_xml_document_error(doc) {
            let p_root: Ptr = ffi::ti_xml_document_root_element(doc);
            if !p_root.is_null() {
                let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
                let h_root = h_root_storage.create(|dst| {
                    ffi::init_ti_xml_handle(dst, p_root);
                });
                let mut n_result: Ptr = {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    ffi::ti_xml_handle_to_node(tmp.create(|dst| {
                        ffi::ti_xml_handle_first_child(dst, h_root);
                    }))
                };
                let builder_results_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let builder_results = builder_results_storage.create(|dst| {
                    ffi::init_vector_4(dst);
                });
                let generator_results_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let generator_results = generator_results_storage.create(|dst| {
                    ffi::init_vector_5(dst);
                });
                while !n_result.is_null() {
                    let e_result: Ptr = ffi::ti_xml_node_to_element(n_result);
                    if !e_result.is_null() {
                        if ffi::strcmp(ffi::ti_xml_node_value(e_result), c_text(c"BuilderResult"))
                            == 0i32
                        {
                            let dest: Ptr =
                                ffi::ti_xml_element_attribute(e_result, c_text(c"dest"));
                            let dest_hash: Ptr =
                                ffi::ti_xml_element_attribute(e_result, c_text(c"dest_hash"));
                            let builder: Ptr =
                                ffi::ti_xml_element_attribute(e_result, c_text(c"builder"));
                            let builder_version: Ptr =
                                ffi::ti_xml_element_attribute(e_result, c_text(c"builder_version"));
                            let type_value: Ptr =
                                ffi::ti_xml_element_attribute(e_result, c_text(c"type"));
                            let success: bool = ffi::common_regex_says_true(
                                cr.cast(),
                                ffi::ti_xml_element_attribute(e_result, c_text(c"success")).cast(),
                            );
                            let fresh_built: bool = ffi::common_regex_says_true(
                                cr.cast(),
                                ffi::ti_xml_element_attribute(e_result, c_text(c"fresh_built")).cast(),
                            );
                            let dest_s_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let dest_s = dest_s_storage.create(|dst| {
                                ffi::init_basic_string_2(dst);
                            });
                            if !dest.is_null() {
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_assign(
                                        dest_s,
                                        tmp_2.create(|dst| {
                                            ffi::init_basic_string_3(dst, dest);
                                        }),
                                    );
                                }
                            }
                            let dest_hash_s_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let dest_hash_s = dest_hash_s_storage.create(|dst| {
                                ffi::init_basic_string_2(dst);
                            });
                            if !dest_hash.is_null() {
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_assign(
                                        dest_hash_s,
                                        tmp_3.create(|dst| {
                                            ffi::init_basic_string_3(dst, dest_hash);
                                        }),
                                    );
                                }
                            }
                            let builder_s_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let builder_s = builder_s_storage.create(|dst| {
                                ffi::init_basic_string_2(dst);
                            });
                            if !builder.is_null() {
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_assign(
                                        builder_s,
                                        tmp_4.create(|dst| {
                                            ffi::init_basic_string_3(dst, builder);
                                        }),
                                    );
                                }
                            }
                            let builder_version_s_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let builder_version_s = builder_version_s_storage.create(|dst| {
                                ffi::init_basic_string_2(dst);
                            });
                            if !builder_version.is_null() {
                                {
                                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_assign(
                                        builder_version_s,
                                        tmp_5.create(|dst| {
                                            ffi::init_basic_string_3(dst, builder_version);
                                        }),
                                    );
                                }
                            }
                            let type_s_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let type_s = type_s_storage.create(|dst| {
                                ffi::init_basic_string_2(dst);
                            });
                            if !type_value.is_null() {
                                {
                                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_assign(
                                        type_s,
                                        tmp_6.create(|dst| {
                                            ffi::init_basic_string_3(dst, type_value);
                                        }),
                                    );
                                }
                            }
                            let items_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                            let items = items_storage.create(|dst| {
                                ffi::init_vector_6(dst);
                            });
                            let mut e_item: Ptr = ffi::ti_xml_node_to_element(
                                ffi::ti_xml_node_first_child(n_result, c_text(c"Item")),
                            );
                            while !e_item.is_null() {
                                let item_path: Ptr =
                                    ffi::ti_xml_element_attribute(e_item, c_text(c"path"));
                                let item_type: Ptr =
                                    ffi::ti_xml_element_attribute(e_item, c_text(c"type"));
                                let item_hash: Ptr =
                                    ffi::ti_xml_element_attribute(e_item, c_text(c"hash"));
                                let item_path_s_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let item_path_s = item_path_s_storage.create(|dst| {
                                    ffi::init_basic_string_2(dst);
                                });
                                if !item_path.is_null() {
                                    {
                                        let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            item_path_s,
                                            tmp_7.create(|dst| {
                                                ffi::init_basic_string_3(dst, item_path);
                                            }),
                                        );
                                    }
                                }
                                let item_type_s_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let item_type_s = item_type_s_storage.create(|dst| {
                                    ffi::init_basic_string_2(dst);
                                });
                                if !item_type.is_null() {
                                    {
                                        let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            item_type_s,
                                            tmp_8.create(|dst| {
                                                ffi::init_basic_string_3(dst, item_type);
                                            }),
                                        );
                                    }
                                }
                                let item_hash_s_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let item_hash_s = item_hash_s_storage.create(|dst| {
                                    ffi::init_basic_string_2(dst);
                                });
                                if !item_hash.is_null() {
                                    {
                                        let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            item_hash_s,
                                            tmp_9.create(|dst| {
                                                ffi::init_basic_string_3(dst, item_hash);
                                            }),
                                        );
                                    }
                                }
                                {
                                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_13 =
                                        std::pin::pin!(Storage::<96>::new(Some(ffi::drop_item)));
                                    ffi::vector_push_back(
                                        items,
                                        tmp_13.create(|dst| {
                                            ffi::init_item(
                                                dst,
                                                tmp_10.create(|dst| {
                                                    ffi::init_basic_string(dst, item_path_s);
                                                }),
                                                tmp_11.create(|dst| {
                                                    ffi::init_basic_string(dst, item_type_s);
                                                }),
                                                tmp_12.create(|dst| {
                                                    ffi::init_basic_string(dst, item_hash_s);
                                                }),
                                            );
                                        }),
                                    );
                                }
                                e_item =
                                    ffi::ti_xml_node_next_sibling_element(e_item, c_text(c"Item"));
                            }
                            {
                                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_19 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                                let tmp_20 = std::pin::pin!(Storage::<192>::new(Some(
                                    ffi::drop_builder_result
                                )));
                                ffi::vector_push_back_2(
                                    builder_results,
                                    tmp_20.create(|dst| {
                                        ffi::init_builder_result(
                                            dst,
                                            tmp_14.create(|dst| {
                                                ffi::init_basic_string(dst, dest_s);
                                            }),
                                            tmp_15.create(|dst| {
                                                ffi::init_basic_string(dst, dest_hash_s);
                                            }),
                                            tmp_16.create(|dst| {
                                                ffi::init_basic_string(dst, builder_s);
                                            }),
                                            tmp_17.create(|dst| {
                                                ffi::init_basic_string(dst, builder_version_s);
                                            }),
                                            tmp_18.create(|dst| {
                                                ffi::init_basic_string(dst, type_s);
                                            }),
                                            success,
                                            fresh_built,
                                            tmp_19.create(|dst| {
                                                ffi::init_vector(dst, items);
                                            }),
                                        );
                                    }),
                                );
                            }
                        } else {
                            if ffi::strcmp(
                                ffi::ti_xml_node_value(e_result),
                                c_text(c"GeneratorResult"),
                            ) == 0i32
                            {
                                let dest_2: Ptr =
                                    ffi::ti_xml_element_attribute(e_result, c_text(c"dest"));
                                let dest_hash_2: Ptr =
                                    ffi::ti_xml_element_attribute(e_result, c_text(c"dest_hash"));
                                let generator: Ptr =
                                    ffi::ti_xml_element_attribute(e_result, c_text(c"generator"));
                                let generator_version: Ptr = ffi::ti_xml_element_attribute(
                                    e_result,
                                    c_text(c"generator_version"),
                                );
                                let type_value_2: Ptr =
                                    ffi::ti_xml_element_attribute(e_result, c_text(c"type"));
                                let success_2: bool = ffi::common_regex_says_true(
                                    cr.cast(),
                                    ffi::ti_xml_element_attribute(e_result, c_text(c"success")).cast(),
                                );
                                let fresh_built_2: bool = ffi::common_regex_says_true(
                                    cr.cast(),
                                    ffi::ti_xml_element_attribute(e_result, c_text(c"fresh_built")).cast(),
                                );
                                let dest_s_2_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let dest_s_2 = dest_s_2_storage.create(|dst| {
                                    ffi::init_basic_string_2(dst);
                                });
                                if !dest_2.is_null() {
                                    {
                                        let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            dest_s_2,
                                            tmp_21.create(|dst| {
                                                ffi::init_basic_string_3(dst, dest_2);
                                            }),
                                        );
                                    }
                                }
                                let dest_hash_s_2_storage = std::pin::pin!(Storage::<32>::new(
                                    Some(ffi::drop_basic_string)
                                ));
                                let dest_hash_s_2 = dest_hash_s_2_storage.create(|dst| {
                                    ffi::init_basic_string_2(dst);
                                });
                                if !dest_hash_2.is_null() {
                                    {
                                        let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            dest_hash_s_2,
                                            tmp_22.create(|dst| {
                                                ffi::init_basic_string_3(dst, dest_hash_2);
                                            }),
                                        );
                                    }
                                }
                                let generator_s_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let generator_s = generator_s_storage.create(|dst| {
                                    ffi::init_basic_string_2(dst);
                                });
                                if !generator.is_null() {
                                    {
                                        let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            generator_s,
                                            tmp_23.create(|dst| {
                                                ffi::init_basic_string_3(dst, generator);
                                            }),
                                        );
                                    }
                                }
                                let generator_version_s_storage = std::pin::pin!(
                                    Storage::<32>::new(Some(ffi::drop_basic_string))
                                );
                                let generator_version_s =
                                    generator_version_s_storage.create(|dst| {
                                        ffi::init_basic_string_2(dst);
                                    });
                                if !generator_version.is_null() {
                                    {
                                        let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            generator_version_s,
                                            tmp_24.create(|dst| {
                                                ffi::init_basic_string_3(dst, generator_version);
                                            }),
                                        );
                                    }
                                }
                                let type_s_2_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let type_s_2 = type_s_2_storage.create(|dst| {
                                    ffi::init_basic_string_2(dst);
                                });
                                if !type_value_2.is_null() {
                                    {
                                        let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            type_s_2,
                                            tmp_25.create(|dst| {
                                                ffi::init_basic_string_3(dst, type_value_2);
                                            }),
                                        );
                                    }
                                }
                                {
                                    let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_31 = std::pin::pin!(Storage::<168>::new(Some(
                                        ffi::drop_generator_result
                                    )));
                                    ffi::vector_push_back_3(
                                        generator_results,
                                        tmp_31.create(|dst| {
                                            ffi::init_generator_result(
                                                dst,
                                                tmp_26.create(|dst| {
                                                    ffi::init_basic_string(dst, dest_s_2);
                                                }),
                                                tmp_27.create(|dst| {
                                                    ffi::init_basic_string(dst, dest_hash_s_2);
                                                }),
                                                tmp_28.create(|dst| {
                                                    ffi::init_basic_string(dst, generator_s);
                                                }),
                                                tmp_29.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        generator_version_s,
                                                    );
                                                }),
                                                tmp_30.create(|dst| {
                                                    ffi::init_basic_string(dst, type_s_2);
                                                }),
                                                success_2,
                                                fresh_built_2,
                                            );
                                        }),
                                    );
                                }
                            } else {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"manifestparser.cpp",
                                        168,
                                    )
                                    .bytes(b"Unknown element name: ")
                                    .c_string(ffi::ti_xml_node_value(e_result))
                                    .newline();
                                }
                            }
                        }
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"manifestparser.cpp", 171)
                                .bytes(b"Malformed element in manifest")
                                .newline();
                        }
                    }
                    n_result = ffi::ti_xml_node_next_sibling(n_result);
                }
                {
                    let tmp_34 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                    let tmp_35 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                    let tmp_36 = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_manifest)));
                    ffi::manifest_assign(
                        this.add(MANIFEST_XML_PARSER_MANIFEST),
                        tmp_36.create(|dst| {
                            ffi::init_manifest(
                                dst,
                                tmp_34.create(|dst| {
                                    ffi::init_vector_2(dst, builder_results);
                                }),
                                tmp_35.create(|dst| {
                                    ffi::init_vector_3(dst, generator_results);
                                }),
                            );
                        }),
                    );
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"manifestparser.cpp", 179)
                        .bytes(b"Problem loading manifest file")
                        .text(manifest_path)
                        .newline();
                }
                return false;
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"manifestparser.cpp", 183)
                    .bytes(b"Error parsing manifest file: \x22")
                    .c_string(ffi::ti_xml_document_error_desc(doc))
                    .bytes(b"\x22")
                    .newline();
            }
            return false;
        }
        true
    }
}

// ManifestXMLParser::Save
pub(crate) unsafe extern "C" fn manifest_xml_parser_save(_this: Ptr, _manifest: Ptr) -> bool {
    {
        crate::logging::Line::new(ERROR, b"__", b"manifestparser.cpp", 190)
            .bytes(b"No manifest save function implemented")
            .newline();
    }
    false
}

// ManifestXMLParser::Clear
pub(crate) unsafe extern "C" fn manifest_xml_parser_clear(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_manifest)));
            ffi::manifest_assign(
                this.add(MANIFEST_XML_PARSER_MANIFEST),
                tmp.create(|dst| {
                    ffi::init_manifest_2(dst);
                }),
            );
        }
    }
}

pub(crate) mod interface {
    use super::{
        manifest_xml_parser_clear as clear, manifest_xml_parser_load as load,
        manifest_xml_parser_save as save,
    };
    crate::class::root_class!("17ManifestXMLParser";load,save,clear);
    pub(crate) unsafe extern "C" fn create(p: crate::Ptr) {
        unsafe {
            p.write_bytes(0, 56);
            p.cast::<*const ()>().write(VIRTUALS);
        }
    }
}
