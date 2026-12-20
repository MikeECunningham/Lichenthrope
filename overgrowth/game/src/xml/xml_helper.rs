//! XML/xml_helper from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: xml_helper.cpp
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
#[path = "bindings/xml_helper.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, view};

const ALLOCATION_STACK: usize = 0;
const TIXML_SUCCESS: u32 = 0u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const K_ABS_PATH: u32 = 8u32;
const OK_CANCEL_RETRY: u32 = 0u32;
const RETRY: u32 = 0u32;
const FATAL: u32 = 32u32;
const ERROR: u32 = 16u32;
const WARNING: u32 = 8u32;

// XmlHelper::findNode
pub(crate) unsafe extern "C" fn xml_helper_find_node(doc: Ptr, item: Ptr, mut element: Ptr) -> Ptr {
    unsafe {
        while !view::characters(item).is_empty() {
            if element == NULL {
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    element = ffi::ti_xml_node_first_child_element(
                        doc,
                        tmp.create(|dst| {
                            ffi::basic_string_substr(
                                dst,
                                item,
                                0i32 as u64,
                                ffi::basic_string_find(item, 47i8),
                            );
                        }),
                    );
                }
            } else {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    element = ffi::ti_xml_node_first_child_element(
                        element,
                        tmp_2.create(|dst| {
                            ffi::basic_string_substr(
                                dst,
                                item,
                                0i32 as u64,
                                ffi::basic_string_find(item, 47i8),
                            );
                        }),
                    );
                }
            }
            if element == NULL {
                return NULL;
            }
            if 18446744073709551615u64 != ffi::basic_string_find(item, 47i8) {
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        item,
                        tmp_3.create(|dst| {
                            ffi::basic_string_substr_2(
                                dst,
                                item,
                                ffi::basic_string_find(item, 47i8).wrapping_add(1i32 as u64),
                            );
                        }),
                    );
                }
            } else {
                ffi::basic_string_assign_2(item, c_text(c""));
            }
        }
        element
    }
}

// XmlHelper::getNodeValue
pub(crate) unsafe extern "C" fn xml_helper_get_node_value(doc: Ptr, item: Ptr, text: Ptr) -> bool {
    unsafe {
        let istr_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let istr = istr_storage.create(|dst| {
            ffi::init_basic_string(dst, item);
        });
        let element: Ptr = ffi::xml_helper_find_node_2(doc, istr);
        if element != NULL {
            ffi::basic_string_assign_2(text, ffi::ti_xml_element_get_text(element));
            return true;
        }
        false
    }
}

// XmlHelper::getNodeValue
pub(crate) unsafe extern "C" fn xml_helper_get_node_value_3(doc: Ptr, item: Ptr, f: Ptr) -> bool {
    unsafe {
        let text_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let text = text_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let retval: bool = ffi::xml_helper_get_node_value(doc, item, text);
        if retval {
            *f.cast::<f32>() = ffi::atof(view::characters(text).first) as f32;
        }
        retval
    }
}

// GetRange
pub(crate) unsafe extern "C" fn get_range(
    el: Ptr,
    val_str: Ptr,
    min_str: Ptr,
    max_str: Ptr,
    min_val: Ptr,
    max_val: Ptr,
) {
    unsafe {
        let mut result_2: i32 =
            ffi::ti_xml_element_query_float_attribute(el, view::characters(val_str).first, min_val);
        if result_2 != (TIXML_SUCCESS as i32) {
            result_2 = ffi::ti_xml_element_query_float_attribute(
                el,
                view::characters(min_str).first,
                min_val,
            );
            result_2 = ffi::ti_xml_element_query_float_attribute(
                el,
                view::characters(max_str).first,
                max_val,
            );
        } else {
            *max_val.cast::<f32>() = *min_val.cast::<f32>();
        }
    }
}

// LoadXML
pub(crate) unsafe extern "C" fn load_xml(doc: Ptr, path: Ptr, _type_value: Ptr) -> bool {
    unsafe {
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        let _retry: bool = true;
        if ffi::find_file_path(
            view::characters(path).first,
            abs_path,
            2048i32,
            ((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_ABS_PATH as i32),
        ) == 1i32.wrapping_neg()
        {
            return false;
        }
        ffi::ti_xml_document_load_file(doc, abs_path);
        true
    }
}

// LoadXMLRetryable
pub(crate) unsafe extern "C" fn load_xml_retryable(doc: Ptr, path: Ptr, type_value: Ptr) -> bool {
    unsafe {
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        let mut retry: bool = true;
        if ffi::find_file_path(
            view::characters(path).first,
            abs_path,
            2048i32,
            ((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_ABS_PATH as i32),
        ) == 1i32.wrapping_neg()
        {
            let mut err: u32 = 0u32;
            while retry {
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    err = ffi::display_error(
                        c_text(c"Error"),
                        view::characters(tmp_3.create(|dst| {
                            ffi::std_add_3(
                                dst,
                                tmp_2.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        tmp.create(|dst| {
                                            ffi::std_add(dst, type_value, c_text(c" file \x22"));
                                        }),
                                        path,
                                    );
                                }),
                                c_text(c"\x22 did not load correctly."),
                            );
                        }))
                        .first,
                        OK_CANCEL_RETRY,
                    );
                }
                if (err as i32) != (RETRY as i32) {
                    return false;
                }
                if ffi::find_file_path(
                    view::characters(path).first,
                    abs_path,
                    2048i32,
                    ((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_ABS_PATH as i32),
                ) != 1i32.wrapping_neg()
                {
                    retry = false;
                }
            }
        }
        ffi::ti_xml_document_load_file(doc, abs_path);
        true
    }
}

// StackLoadText
pub(crate) unsafe extern "C" fn stack_load_text(path: Ptr, size_out: Ptr) -> Ptr {
    unsafe {
        let mut mem: Ptr = NULL;
        let mut file_size: i64 = 0i32 as i64;
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        let _retry: bool = true;
        if ffi::find_file_path(
            path,
            abs_path,
            2048i32,
            ((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_ABS_PATH as i32),
        ) != 1i32.wrapping_neg()
        {
            let file: Ptr = ffi::my_fopen(abs_path, c_text(c"rb"));
            if !file.is_null() {
                ffi::fseek(file, 0i32 as i64, 2i32);
                file_size = ffi::ftell(file);
                if file_size > (0i32 as i64) {
                    ffi::rewind(file);
                    if !(file_size < (1024i32.wrapping_mul(1024i32) as i64)) {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"xml_helper.cpp", 189)
                                .bytes(b"Failed assert \x22file_size < (1024 * 1024)\x22")
                                .newline();
                        }
                    }
                    mem = ffi::stack_allocator_alloc(
                        ffi::global_alloc().add(ALLOCATION_STACK),
                        file_size.wrapping_add(1i32 as i64) as u64,
                    );
                    if !mem.is_null() {
                        let count: u64 = ffi::fread(mem, 1i32 as u64, file_size as u64, file);
                        if (count as i64) == file_size {
                            *(array_element::<1>(mem, file_size as isize)).cast::<u8>() = 0i8 as u8;
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"xml_helper.cpp", 197)
                                    .bytes(b"Did not read expected amount of data from file: ")
                                    .c_string(abs_path)
                                    .newline();
                            }
                            ffi::stack_allocator_free(
                                ffi::global_alloc().add(ALLOCATION_STACK),
                                mem,
                            );
                            mem = NULL;
                        }
                    } else {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"xml_helper.cpp", 202)
                                .bytes(b"Could not allocate ")
                                .number((file_size.wrapping_add(1i32 as i64)) as i64)
                                .bytes(b" bytes on stack for file ")
                                .c_string(abs_path)
                                .newline();
                        }
                    }
                }
                ffi::fclose(file);
            }
        }
        if !size_out.is_null() {
            *size_out.cast::<u64>() = file_size as u64;
        }
        mem
    }
}

// LoadText
pub(crate) unsafe extern "C" fn load_text(mem: Ptr, path: Ptr) -> bool {
    unsafe {
        let file: Ptr = ffi::my_fopen(path, c_text(c"rb"));
        if file.is_null() {
            return false;
        }
        ffi::fseek(file, 0i32 as i64, 2i32);
        let file_size: i64 = ffi::ftell(file);
        ffi::rewind(file);
        *mem.cast::<Ptr>() = ffi::og_malloc(file_size.wrapping_add(1i32 as i64) as u64, 0i32 as u8);
        if (*mem.cast::<Ptr>()).is_null() {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not allocate memory for file: %s"),
                path,
            );
        }
        let read: u64 = ffi::fread(*mem.cast::<Ptr>(), 1i32 as u64, file_size as u64, file);
        if read != (file_size as u64) {
            {
                crate::logging::Line::new(WARNING, b"__", b"xml_helper.cpp", 232)
                    .bytes(b"Read less than ftell told us we would!")
                    .newline();
            }
        }
        *(array_element::<1>(*mem.cast::<Ptr>(), read as isize)).cast::<i8>() = 0i8;
        ffi::fclose(file);
        true
    }
}

// LoadAttribIntoString
pub(crate) unsafe extern "C" fn load_attrib_into_string(el: Ptr, attrib: Ptr, str_value: Ptr) {
    unsafe {
        let label: Ptr = ffi::ti_xml_element_attribute(el, attrib);
        if !label.is_null() {
            ffi::basic_string_assign_2(str_value, label);
        }
    }
}
