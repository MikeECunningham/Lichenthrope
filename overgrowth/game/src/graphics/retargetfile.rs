//! Graphics/retargetfile from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: retargetfile.cpp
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
#[path = "bindings/retargetfile.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view};

const ANIMATION_RETARGETER_PATH: usize = 0;
const ANIMATION_RETARGETER_DATE_MODIFIED: usize = 32;
const ANIMATION_RETARGETER_ANIM_SKELETON: usize = 88;
const ANIMATION_RETARGETER_ANIM_NO_RETARGET: usize = 40;
const PAIR_SECOND: usize = 32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const ERROR: u32 = 16u32;

// AnimationRetargeter::Reload
pub(crate) unsafe extern "C" fn animation_retargeter_reload(this: Ptr) {
    unsafe {
        let new_date_modified: i64 = ffi::get_date_modified_int64(
            view::characters(this.add(ANIMATION_RETARGETER_PATH)).first,
        );
        if new_date_modified > *this.add(ANIMATION_RETARGETER_DATE_MODIFIED).cast::<i64>() {
            ffi::animation_retargeter_load(
                this,
                view::characters(this.add(ANIMATION_RETARGETER_PATH)).first,
            );
        }
    }
}

// AnimationRetargeter::Load
pub(crate) unsafe extern "C" fn animation_retargeter_load(this: Ptr, path: Ptr) {
    unsafe {
        static mut k_buf_size: i32 = 512i32;
        let buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let buf = buf_storage.zeroed();
        if ffi::find_file_path(
            path,
            buf,
            k_buf_size,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        ) == 1i32.wrapping_neg()
        {
            ffi::fatal_error(c_text(c"Error"), c_text(c"Could not find: %s"), path);
        }
        let mut mem: Ptr = NULL;
        if !(ffi::load_text((&raw mut mem).cast::<u8>(), buf)) {
            ffi::fatal_error(c_text(c"Error"), c_text(c"Could not read: %s"), path);
        }
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        ffi::ti_xml_document_parse(doc, mem);
        ffi::og_free(mem);
        if ffi::ti_xml_document_error(doc) {
            {
                crate::logging::Line::new(ERROR, b"__", b"retargetfile.cpp", 58)
                    .bytes(b"Unable to load xml file ")
                    .c_string(path)
                    .bytes(b". Error: \x22")
                    .c_string(ffi::ti_xml_document_error_desc(doc))
                    .bytes(b"\x22 on row ")
                    .number((ffi::ti_xml_document_error_row(doc)) as i32)
                    .newline();
            }
        } else {
            ffi::basic_string_assign(this.add(ANIMATION_RETARGETER_PATH), buf);
            *this.add(ANIMATION_RETARGETER_DATE_MODIFIED).cast::<i64>() =
                ffi::get_date_modified_int64(buf);
            ffi::map_clear(this.add(ANIMATION_RETARGETER_ANIM_SKELETON));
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
            if field.is_null() {
                ffi::fatal_error_2(
                    c_text(c"Error"),
                    c_text(c"Retargeter file has no first field"),
                );
            }
            while !field.is_null() {
                {
                    let field_str_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let field_str = field_str_storage.create(|dst| {
                        ffi::init_basic_string(dst, ffi::ti_xml_node_value(field));
                    });
                    if ffi::std_equal(field_str, c_text(c"rig")) {
                        let path_str: Ptr = ffi::ti_xml_element_attribute(field, c_text(c"path"));
                        if path_str.is_null() {
                            ffi::fatal_error_2(
                                c_text(c"Error"),
                                c_text(c"Retargeter field has no path attribute"),
                            );
                        }
                        let skeleton_path_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let skeleton_path = skeleton_path_storage.create(|dst| {
                            ffi::init_basic_string(dst, path_str);
                        });
                        let mut anim: Ptr = ffi::ti_xml_node_first_child_element(field);
                        while !anim.is_null() {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign_2(
                                    ffi::map_at(
                                        this.add(ANIMATION_RETARGETER_ANIM_SKELETON),
                                        tmp_3.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                ffi::ti_xml_element_get_text(anim),
                                            );
                                        }),
                                    ),
                                    skeleton_path,
                                );
                            }
                            let path_str_2: Ptr =
                                ffi::ti_xml_element_attribute(anim, c_text(c"no_retarget"));
                            if !path_str_2.is_null()
                                && (ffi::strcmp(path_str_2, c_text(c"true")) == 0i32)
                            {
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    *(ffi::map_at_2(
                                        this.add(ANIMATION_RETARGETER_ANIM_NO_RETARGET),
                                        tmp_4.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                ffi::ti_xml_element_get_text(anim),
                                            );
                                        }),
                                    ))
                                    .cast::<bool>() = true;
                                }
                            }
                            anim = ffi::ti_xml_node_next_sibling_element(anim);
                        }
                    }
                }
                field = ffi::ti_xml_node_next_sibling_element(field);
            }
        }
    }
}

// AnimationRetargeter::SkeletonFiles
pub(crate) unsafe extern "C" fn animation_retargeter_skeleton_files(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let files_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let files = files_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let range1: Ptr = this.add(ANIMATION_RETARGETER_ANIM_SKELETON);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let entry: Ptr = ffi::rb_tree_const_iterator_star(begin1);
                    {
                        if {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(tmp_3.create(|dst| {
                                ffi::std_find(
                                    dst,
                                    tmp.create(|dst| {
                                        view::set_pointer(dst, view::elements::<32>(files).first);
                                    }),
                                    tmp_2.create(|dst| {
                                        view::set_pointer(dst, view::elements::<32>(files).last);
                                    }),
                                    entry.add(PAIR_SECOND),
                                );
                            })) == view::cursor(tmp_4.create(|dst| {
                                view::set_pointer(dst, view::elements::<32>(files).last);
                            }))
                        } {
                            ffi::vector_push_back(files, entry.add(PAIR_SECOND));
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next(begin1);
            }
        }
        ffi::init_vector_2(output, files);
        output
    }
}

// AnimationRetargeter::GetSkeletonFile
pub(crate) unsafe extern "C" fn animation_retargeter_get_skeleton_file(
    this: Ptr,
    anim: Ptr,
) -> Ptr {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(ANIMATION_RETARGETER_ANIM_SKELETON), anim);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_2(
                iter,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(ANIMATION_RETARGETER_ANIM_SKELETON));
                }),
            )
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign(
                    iter,
                    tmp_3.create(|dst| {
                        ffi::map_find(
                            dst,
                            this.add(ANIMATION_RETARGETER_ANIM_SKELETON),
                            tmp_2.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"Data/Animations/r_ledge.anm"));
                            }),
                        );
                    }),
                );
            }
            if {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_equal_2(
                    iter,
                    tmp_4.create(|dst| {
                        ffi::map_end_2(dst, this.add(ANIMATION_RETARGETER_ANIM_SKELETON));
                    }),
                )
            } {
                {
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::rb_tree_iterator_assign(
                        iter,
                        tmp_5.create(|dst| {
                            ffi::map_begin_2(dst, this.add(ANIMATION_RETARGETER_ANIM_SKELETON));
                        }),
                    );
                }
            }
        }
        ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND)
    }
}

// Paths are moved from a temporary into the exclusion table only on a miss.
unsafe extern "C" fn exclusion(pair: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        crate::text::move_to(pair, key);
        pair.add(32).write(0);
    }
}
pub(crate) const EXCLUSIONS: view::tree::mutation::Ops =
    view::tree::mutation::Ops::owned(72, 32, exclusion, crate::text::destroy);
pub(crate) unsafe extern "C" fn instance() -> Ptr {
    unsafe extern "C" fn release(owner: Ptr) {
        unsafe {
            ffi::map_clear(owner.add(ANIMATION_RETARGETER_ANIM_SKELETON));
            EXCLUSIONS.free(owner.add(ANIMATION_RETARGETER_ANIM_NO_RETARGET));
            crate::text::destroy(owner.add(ANIMATION_RETARGETER_PATH));
        }
    }
    static OWNER: crate::OnceValue<136> = crate::OnceValue::new(Some(release));
    unsafe {
        OWNER.get(|p| {
            crate::text::empty(p.add(ANIMATION_RETARGETER_PATH));
            view::owners::tree(p.add(ANIMATION_RETARGETER_ANIM_NO_RETARGET));
            view::owners::tree(p.add(ANIMATION_RETARGETER_ANIM_SKELETON));
        })
    }
}
