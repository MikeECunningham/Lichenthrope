//! XML/Parsers/jobxmlparser from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: jobxmlparser.cpp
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
#[path = "bindings/jobxmlparser.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view};

const JOB_XML_PARSER_INPUTS: usize = 8;
const SEARCHER_TYPE_PATTERN_RE: usize = 8;
const SEARCHER_PATH_ENDING: usize = 40;
const SEARCHER_SEARCHER: usize = 72;
const SEARCHER_ROW: usize = 0;
const JOB_XML_PARSER_SEARCHERS: usize = 32;
const ITEM_PATH: usize = 40;
const ITEM_TYPE: usize = 8;
const ITEM_RECURSIVE: usize = 72;
const ITEM_PATH_ENDING: usize = 80;
const ITEM_ROW: usize = 0;
const JOB_XML_PARSER_ITEMS: usize = 56;
const BUILDER_TYPE_PATTERN_RE: usize = 8;
const BUILDER_PATH_ENDING: usize = 40;
const BUILDER_BUILDER: usize = 72;
const BUILDER_ROW: usize = 0;
const JOB_XML_PARSER_BUILDERS: usize = 80;
const GENERATOR_GENERATOR: usize = 8;
const GENERATOR_ROW: usize = 0;
const JOB_XML_PARSER_GENERATORS: usize = 104;
const ERROR: u32 = 16u32;

// JobXMLParser::Load
pub(crate) unsafe extern "C" fn job_xml_parser_load(this: Ptr, path: Ptr) -> u32 {
    unsafe {
        let cr_storage = std::pin::pin!(Storage::<1>::new(None));
        let cr = cr_storage.create(|dst| {
            ffi::init_common_regex(dst.cast());
        });
        ffi::job_xml_parser_clear(this);
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst, view::characters(path).first);
        });
        ffi::ti_xml_document_load_file(doc);
        if !ffi::ti_xml_document_error(doc) {
            let p_root: Ptr = ffi::ti_xml_document_root_element(doc);
            if !p_root.is_null() {
                let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
                let h_root = h_root_storage.create(|dst| {
                    ffi::init_ti_xml_handle(dst, p_root);
                });
                let e_inputs: Ptr = {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    ffi::ti_xml_handle_element(tmp.create(|dst| {
                        ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Inputs"));
                    }))
                };
                if !e_inputs.is_null() {
                    let mut n_inputs_it: Ptr = NULL;
                    while !({
                        n_inputs_it = ffi::ti_xml_node_iterate_children(e_inputs, n_inputs_it);
                        n_inputs_it
                    })
                    .is_null()
                    {
                        if ffi::strcmp(ffi::ti_xml_node_value(n_inputs_it), c_text(c"Input"))
                            == 0i32
                        {
                            let e_input: Ptr = ffi::ti_xml_node_to_element(n_inputs_it);
                            if !e_input.is_null() {
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::vector_push_back(
                                        this.add(JOB_XML_PARSER_INPUTS),
                                        tmp_2.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                ffi::ti_xml_element_get_text(e_input),
                                            );
                                        }),
                                    );
                                }
                            }
                        } else {
                            if ffi::ti_xml_node_to_comment(n_inputs_it) == NULL {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"jobxmlparser.cpp",
                                        60,
                                    )
                                    .bytes(b"Found invalid tag \x22<")
                                    .c_string(ffi::ti_xml_node_value(n_inputs_it))
                                    .bytes(b">\x22 in <Inputs>")
                                    .newline();
                                }
                            }
                        }
                    }
                }
                let e_searcher: Ptr = {
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::ti_xml_handle_element(tmp_4.create(|dst| {
                        ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Searchers"));
                    }))
                };
                if !e_searcher.is_null() {
                    let mut n_searcher_it: Ptr = NULL;
                    while !({
                        n_searcher_it =
                            ffi::ti_xml_node_iterate_children(e_searcher, n_searcher_it);
                        n_searcher_it
                    })
                    .is_null()
                    {
                        if ffi::strcmp(ffi::ti_xml_node_value(n_searcher_it), c_text(c"Searcher"))
                            == 0i32
                        {
                            let e_searcher_2: Ptr = ffi::ti_xml_node_to_element(n_searcher_it);
                            if !e_searcher_2.is_null() {
                                let s_searcher_storage =
                                    std::pin::pin!(Storage::<104>::new(Some(ffi::drop_searcher)));
                                let s_searcher = s_searcher_storage.create(|dst| {
                                    ffi::init_searcher(dst);
                                });
                                let type_pattern_re: Ptr = ffi::ti_xml_element_attribute(
                                    e_searcher_2,
                                    c_text(c"type_pattern_re"),
                                );
                                let path_ending: Ptr = ffi::ti_xml_element_attribute(
                                    e_searcher_2,
                                    c_text(c"path_ending"),
                                );
                                let searcher: Ptr = ffi::ti_xml_element_attribute(
                                    e_searcher_2,
                                    c_text(c"searcher"),
                                );
                                if !type_pattern_re.is_null() {
                                    {
                                        let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            s_searcher.add(SEARCHER_TYPE_PATTERN_RE),
                                            tmp_5.create(|dst| {
                                                ffi::init_basic_string(dst, type_pattern_re);
                                            }),
                                        );
                                    }
                                }
                                if !path_ending.is_null() {
                                    {
                                        let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            s_searcher.add(SEARCHER_PATH_ENDING),
                                            tmp_6.create(|dst| {
                                                ffi::init_basic_string(dst, path_ending);
                                            }),
                                        );
                                    }
                                }
                                if !searcher.is_null() {
                                    {
                                        let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            s_searcher.add(SEARCHER_SEARCHER),
                                            tmp_7.create(|dst| {
                                                ffi::init_basic_string(dst, searcher);
                                            }),
                                        );
                                    }
                                }
                                *s_searcher.add(SEARCHER_ROW).cast::<i32>() =
                                    ffi::ti_xml_base_row(e_searcher_2);
                                ffi::vector_push_back_2(
                                    this.add(JOB_XML_PARSER_SEARCHERS),
                                    s_searcher,
                                );
                            }
                        } else {
                            if ffi::ti_xml_node_to_comment(n_searcher_it) == NULL {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"jobxmlparser.cpp",
                                        94,
                                    )
                                    .bytes(b"Found invalid tag \x22<")
                                    .c_string(ffi::ti_xml_node_value(n_searcher_it))
                                    .bytes(b">\x22 in <Searchers>")
                                    .newline();
                                }
                            }
                        }
                    }
                }
                let e_items: Ptr = {
                    let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::ti_xml_handle_element(tmp_9.create(|dst| {
                        ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Items"));
                    }))
                };
                if !e_items.is_null() {
                    let mut n_items_it: Ptr = NULL;
                    while !({
                        n_items_it = ffi::ti_xml_node_iterate_children(e_items, n_items_it);
                        n_items_it
                    })
                    .is_null()
                    {
                        if ffi::strcmp(ffi::ti_xml_node_value(n_items_it), c_text(c"Item")) == 0i32
                        {
                            let e_item: Ptr = ffi::ti_xml_node_to_element(n_items_it);
                            if !e_item.is_null() {
                                let item_storage =
                                    std::pin::pin!(Storage::<112>::new(Some(ffi::drop_item)));
                                let item = item_storage.create(|dst| {
                                    ffi::init_item(dst);
                                });
                                let path_2: Ptr = ffi::ti_xml_element_get_text(e_item);
                                if !path_2.is_null() {
                                    {
                                        let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            item.add(ITEM_PATH),
                                            tmp_10.create(|dst| {
                                                ffi::init_basic_string(dst, path_2);
                                            }),
                                        );
                                    }
                                }
                                let type_value: Ptr =
                                    ffi::ti_xml_element_attribute(e_item, c_text(c"type"));
                                if !type_value.is_null() {
                                    {
                                        let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            item.add(ITEM_TYPE),
                                            tmp_11.create(|dst| {
                                                ffi::init_basic_string(dst, type_value);
                                            }),
                                        );
                                    }
                                }
                                let recursive: bool = ffi::common_regex_says_true(
                                    cr.cast(),
                                    ffi::ti_xml_element_attribute(e_item, c_text(c"recursive")).cast(),
                                );
                                *item.add(ITEM_RECURSIVE).cast::<bool>() = recursive;
                                let path_ending_2: Ptr =
                                    ffi::ti_xml_element_attribute(e_item, c_text(c"path_ending"));
                                if !path_ending_2.is_null() {
                                    {
                                        let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            item.add(ITEM_PATH_ENDING),
                                            tmp_12.create(|dst| {
                                                ffi::init_basic_string(dst, path_ending_2);
                                            }),
                                        );
                                    }
                                }
                                *item.add(ITEM_ROW).cast::<i32>() = ffi::ti_xml_base_row(e_item);
                                ffi::vector_push_back_3(this.add(JOB_XML_PARSER_ITEMS), item);
                            }
                        } else {
                            if ffi::ti_xml_node_to_comment(n_items_it) == NULL {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"jobxmlparser.cpp",
                                        133,
                                    )
                                    .bytes(b"Found invalid tag \x22<")
                                    .c_string(ffi::ti_xml_node_value(n_items_it))
                                    .bytes(b">\x22 in <Items>")
                                    .newline();
                                }
                            }
                        }
                    }
                }
                let e_builders: Ptr = {
                    let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::ti_xml_handle_element(tmp_14.create(|dst| {
                        ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Builders"));
                    }))
                };
                if !e_builders.is_null() {
                    let mut n_builder_it: Ptr = NULL;
                    while !({
                        n_builder_it = ffi::ti_xml_node_iterate_children(e_builders, n_builder_it);
                        n_builder_it
                    })
                    .is_null()
                    {
                        if ffi::strcmp(ffi::ti_xml_node_value(n_builder_it), c_text(c"Builder"))
                            == 0i32
                        {
                            let e_builder: Ptr = ffi::ti_xml_node_to_element(n_builder_it);
                            if !e_builder.is_null() {
                                let b_storage =
                                    std::pin::pin!(Storage::<104>::new(Some(ffi::drop_builder)));
                                let b = b_storage.create(|dst| {
                                    ffi::init_builder(dst);
                                });
                                let type_pattern_re_2: Ptr = ffi::ti_xml_element_attribute(
                                    e_builder,
                                    c_text(c"type_pattern_re"),
                                );
                                let path_ending_3: Ptr = ffi::ti_xml_element_attribute(
                                    e_builder,
                                    c_text(c"path_ending"),
                                );
                                let builder: Ptr =
                                    ffi::ti_xml_element_attribute(e_builder, c_text(c"builder"));
                                if !type_pattern_re_2.is_null() {
                                    {
                                        let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            b.add(BUILDER_TYPE_PATTERN_RE),
                                            tmp_15.create(|dst| {
                                                ffi::init_basic_string(dst, type_pattern_re_2);
                                            }),
                                        );
                                    }
                                }
                                if !path_ending_3.is_null() {
                                    {
                                        let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            b.add(BUILDER_PATH_ENDING),
                                            tmp_16.create(|dst| {
                                                ffi::init_basic_string(dst, path_ending_3);
                                            }),
                                        );
                                    }
                                }
                                if !builder.is_null() {
                                    {
                                        let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            b.add(BUILDER_BUILDER),
                                            tmp_17.create(|dst| {
                                                ffi::init_basic_string(dst, builder);
                                            }),
                                        );
                                    }
                                }
                                *b.add(BUILDER_ROW).cast::<i32>() = ffi::ti_xml_base_row(e_builder);
                                ffi::vector_push_back_4(this.add(JOB_XML_PARSER_BUILDERS), b);
                            }
                        } else {
                            if ffi::ti_xml_node_to_comment(n_builder_it) == NULL {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"jobxmlparser.cpp",
                                        167,
                                    )
                                    .bytes(b"Found invalid tag \x22<")
                                    .c_string(ffi::ti_xml_node_value(n_builder_it))
                                    .bytes(b">\x22 in <Builders>")
                                    .newline();
                                }
                            }
                        }
                    }
                }
                let e_generators: Ptr = {
                    let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::ti_xml_handle_element(tmp_19.create(|dst| {
                        ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Generators"));
                    }))
                };
                if !e_generators.is_null() {
                    let mut n_generator_it: Ptr = NULL;
                    while !({
                        n_generator_it =
                            ffi::ti_xml_node_iterate_children(e_generators, n_generator_it);
                        n_generator_it
                    })
                    .is_null()
                    {
                        if ffi::strcmp(ffi::ti_xml_node_value(n_generator_it), c_text(c"Generator"))
                            == 0i32
                        {
                            let e_generator: Ptr = ffi::ti_xml_node_to_element(n_generator_it);
                            if !e_generator.is_null() {
                                let b_2_storage =
                                    std::pin::pin!(Storage::<40>::new(Some(ffi::drop_generator)));
                                let b_2 = b_2_storage.create(|dst| {
                                    ffi::init_generator(dst);
                                });
                                let generator: Ptr = ffi::ti_xml_element_attribute(
                                    e_generator,
                                    c_text(c"generator"),
                                );
                                if !generator.is_null() {
                                    {
                                        let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            b_2.add(GENERATOR_GENERATOR),
                                            tmp_20.create(|dst| {
                                                ffi::init_basic_string(dst, generator);
                                            }),
                                        );
                                    }
                                }
                                *b_2.add(GENERATOR_ROW).cast::<i32>() =
                                    ffi::ti_xml_base_row(e_generator);
                                ffi::vector_push_back_5(this.add(JOB_XML_PARSER_GENERATORS), b_2);
                            }
                        } else {
                            if ffi::ti_xml_node_to_comment(n_generator_it) == NULL {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"jobxmlparser.cpp",
                                        195,
                                    )
                                    .bytes(b"Found invalid tag \x22<")
                                    .c_string(ffi::ti_xml_node_value(n_generator_it))
                                    .bytes(b">\x22 in <Generators>")
                                    .newline();
                                }
                            }
                        }
                    }
                }
                true as u32
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"jobxmlparser.cpp", 202)
                        .bytes(b"Problem loading job file")
                        .text(path)
                        .newline();
                }
                false as u32
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"jobxmlparser.cpp", 206)
                    .bytes(b"Error parsing job file: \x22")
                    .c_string(ffi::ti_xml_document_error_desc(doc))
                    .bytes(b"\x22")
                    .newline();
            }
            false as u32
        }
    }
}

// JobXMLParser::Save
pub(crate) unsafe extern "C" fn job_xml_parser_save(_this: Ptr, _path: Ptr) -> bool {
    false
}

// JobXMLParser::Clear
pub(crate) unsafe extern "C" fn job_xml_parser_clear(this: Ptr) {
    unsafe {
        ffi::vector_clear(this.add(JOB_XML_PARSER_SEARCHERS));
        ffi::vector_clear_2(this.add(JOB_XML_PARSER_ITEMS));
        ffi::vector_clear_3(this.add(JOB_XML_PARSER_BUILDERS));
    }
}

// JobXMLParser::Item::operator<

pub(crate) mod interface {
    use super::{
        job_xml_parser_clear as clear, job_xml_parser_load as load, job_xml_parser_save as save,
    };
    crate::class::derived_class!("12JobXMLParser", crate::xml::parsers::base::INFO;load,save,clear);
}
