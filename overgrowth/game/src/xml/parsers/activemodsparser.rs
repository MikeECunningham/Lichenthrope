//! XML/Parsers/activemodsparser from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: activemodsparser.cpp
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
#[path = "bindings/activemodsparser.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, copy_bytes, view};

const ACTIVE_MODS_PARSER_LOAD_CHECKSUM: usize = 8;
const MOD_INSTANCE_ID: usize = 0;
const MOD_INSTANCE_ACTIVATED: usize = 72;
const MOD_INSTANCE_MODSOURCE: usize = 68;
const MOD_INSTANCE_VERSION: usize = 73;
const ACTIVE_MODS_PARSER_MOD_INSTANCES: usize = 16;
const ACTIVE_MODS_PARSER_SAVE_CHECKSUM: usize = 10;
const MOD_SOURCE_STEAMWORKS: u32 = 2u32;
const MOD_SOURCE_LOCAL_MOD_FOLDER: u32 = 1u32;
const ERROR: u32 = 16u32;
const MOD_SOURCE_UNKNOWN: u32 = 0u32;

// ActiveModsParser::Load
pub(crate) unsafe extern "C" fn active_mods_parser_load(this: Ptr, path: Ptr) -> u32 {
    unsafe {
        *this.add(ACTIVE_MODS_PARSER_LOAD_CHECKSUM).cast::<u16>() = ffi::checksum(path);
        ffi::active_mods_parser_clear(this);
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst, view::characters(path).first);
        });
        ffi::ti_xml_document_load_file(doc);
        if !ffi::ti_xml_document_error(doc) {
            let p_root: Ptr = ffi::ti_xml_document_root_element(doc);
            if !p_root.is_null() {
                let mut e_mod_instance: Ptr =
                    ffi::ti_xml_node_first_child_element(p_root, c_text(c"ModInstance"));
                let mut parse_error: bool = false;
                while !e_mod_instance.is_null() {
                    let mi_storage = std::pin::pin!(Storage::<108>::new(None));
                    let mi = mi_storage.create(|dst| {
                        ffi::init_mod_instance(dst);
                    });
                    let mut err: i32 = 0i32;
                    parse_error = false;
                    err = ffi::strscpy(
                        mi.add(MOD_INSTANCE_ID),
                        ffi::ti_xml_element_attribute(e_mod_instance, c_text(c"id")),
                        65u64,
                    );
                    if err == 1i32 {
                        parse_error = true;
                    } else {
                        if err == 2i32 {
                            parse_error = true;
                        }
                    }
                    let saystrue: i32 = ffi::says_true(ffi::ti_xml_element_attribute(
                        e_mod_instance,
                        c_text(c"activated"),
                    ).cast());
                    if saystrue == 1i32 {
                        *mi.add(MOD_INSTANCE_ACTIVATED).cast::<bool>() = true;
                    } else {
                        if saystrue == 0i32 {
                            *mi.add(MOD_INSTANCE_ACTIVATED).cast::<bool>() = false;
                        } else {
                            if saystrue == 2i32.wrapping_neg() {
                                parse_error = true;
                            } else {
                                if saystrue == 1i32.wrapping_neg() {
                                    parse_error = true;
                                } else {
                                    parse_error = true;
                                }
                            }
                        }
                    }
                    let modsource: Ptr =
                        ffi::ti_xml_element_attribute(e_mod_instance, c_text(c"modsource"));
                    if !modsource.is_null() {
                        if ffi::strmtch(modsource, c_text(c"steamworks")) {
                            *mi.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() = MOD_SOURCE_STEAMWORKS;
                        } else {
                            if ffi::strmtch(modsource, c_text(c"local")) {
                                *mi.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() =
                                    MOD_SOURCE_LOCAL_MOD_FOLDER;
                            } else {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"activemodsparser.cpp",
                                        82,
                                    )
                                    .bytes(b"Unknown modsource ")
                                    .c_string(modsource)
                                    .bytes(b" on ")
                                    .c_string(mi.add(MOD_INSTANCE_ID))
                                    .newline();
                                }
                                parse_error = true;
                            }
                        }
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"activemodsparser.cpp", 86)
                                .bytes(b"Missing modsource attribute")
                                .newline();
                        }
                        parse_error = true;
                    }
                    err = ffi::strscpy(
                        mi.add(MOD_INSTANCE_VERSION),
                        ffi::ti_xml_element_attribute(e_mod_instance, c_text(c"version")),
                        33u64,
                    );
                    if err == 1i32 {
                        parse_error = true;
                    } else {
                        if err == 2i32 {
                            parse_error = true;
                        }
                    }
                    if (parse_error as i32) == (false as i32) {
                        ffi::vector_push_back(this.add(ACTIVE_MODS_PARSER_MOD_INSTANCES), mi);
                    }
                    e_mod_instance = ffi::ti_xml_node_next_sibling_element(e_mod_instance);
                }
            }
        }
        1i32 as u32
    }
}

// ActiveModsParser::SerializeInto
pub(crate) unsafe extern "C" fn active_mods_parser_serialize_into(this: Ptr, doc: Ptr) -> bool {
    unsafe {
        let decl: Ptr = ffi::new_ti_xml_declaration(c_text(c"2.0"), c_text(c""), c_text(c""));
        let root: Ptr = ffi::new_ti_xml_element(c_text(c"ActiveMods"));
        {
            let range1: Ptr = this.add(ACTIVE_MODS_PARSER_MOD_INSTANCES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<108>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<108>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mod_instance: Ptr = view::cursor(begin1);
                    {
                        let mi: Ptr = ffi::new_ti_xml_element(c_text(c"ModInstance"));
                        ffi::ti_xml_element_set_attribute(
                            mi,
                            c_text(c"id"),
                            mod_instance.add(MOD_INSTANCE_ID),
                        );
                        ffi::ti_xml_element_set_attribute(
                            mi,
                            c_text(c"activated"),
                            if *mod_instance.add(MOD_INSTANCE_ACTIVATED).cast::<bool>() {
                                c_text(c"true")
                            } else {
                                c_text(c"false")
                            },
                        );
                        let mut modsource: Ptr = c_text(c"");
                        {
                            match *mod_instance.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32 {
                                key if key == (MOD_SOURCE_LOCAL_MOD_FOLDER as i32) => {
                                    modsource = c_text(c"local");
                                }
                                key if key == (MOD_SOURCE_STEAMWORKS as i32) => {
                                    modsource = c_text(c"steamworks");
                                }
                                key if key == (MOD_SOURCE_UNKNOWN as i32) => {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"activemodsparser.cpp",
                                            124,
                                        )
                                        .bytes(b"Serializing mod with modsource ModSourceUnknown")
                                        .newline();
                                    }
                                    modsource = c_text(c"unknown");
                                }
                                _ => {}
                            }
                        }
                        ffi::ti_xml_element_set_attribute(mi, c_text(c"modsource"), modsource);
                        ffi::ti_xml_element_set_attribute(
                            mi,
                            c_text(c"version"),
                            mod_instance.add(MOD_INSTANCE_VERSION),
                        );
                        ffi::ti_xml_node_link_end_child(root, mi);
                    }
                }
                view::advance_cursor(begin1, 108);
            }
        }
        ffi::ti_xml_node_link_end_child(doc, decl);
        ffi::ti_xml_node_link_end_child(doc, root);
        !ffi::ti_xml_document_error(doc)
    }
}

// ActiveModsParser::Save
pub(crate) unsafe extern "C" fn active_mods_parser_save(this: Ptr, path: Ptr) -> bool {
    unsafe {
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document_2(dst);
        });
        ffi::active_mods_parser_serialize_into(this, doc);
        ffi::ti_xml_document_save_file(doc, view::characters(path).first);
        *this.add(ACTIVE_MODS_PARSER_SAVE_CHECKSUM).cast::<u16>() = ffi::checksum(path);
        !ffi::ti_xml_document_error(doc)
    }
}

// ActiveModsParser::SetModInstanceActive
pub(crate) unsafe extern "C" fn active_mods_parser_set_mod_instance_active(
    this: Ptr,
    id: Ptr,
    modsource: u32,
    activated: bool,
    version: Ptr,
) {
    unsafe {
        let mi_storage = std::pin::pin!(Storage::<108>::new(None));
        let mi = mi_storage.create(|dst| {
            ffi::init_mod_instance_2(dst, id, modsource, activated, version);
        });
        let mut found: i32 = 1i32.wrapping_neg();
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64)
                < view::elements::<108>(this.add(ACTIVE_MODS_PARSER_MOD_INSTANCES)).len()
            {
                {
                    if ffi::strmtch(
                        (view::elements::<108>(this.add(ACTIVE_MODS_PARSER_MOD_INSTANCES))
                            .get(i as u64))
                        .add(MOD_INSTANCE_ID),
                        id,
                    ) && ((*((view::elements::<108>(this.add(ACTIVE_MODS_PARSER_MOD_INSTANCES))
                        .get(i as u64))
                    .add(MOD_INSTANCE_MODSOURCE))
                    .cast::<u32>() as i32)
                        == (modsource as i32))
                    {
                        found = i as i32;
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        if found == 1i32.wrapping_neg() {
            ffi::vector_push_back(this.add(ACTIVE_MODS_PARSER_MOD_INSTANCES), mi);
        } else {
            ffi::mod_instance_assign(
                view::elements::<108>(this.add(ACTIVE_MODS_PARSER_MOD_INSTANCES)).get(found as u64),
                mi,
            );
        }
    }
}

// ActiveModsParser::HasModInstance
pub(crate) unsafe extern "C" fn active_mods_parser_has_mod_instance(
    this: Ptr,
    id: Ptr,
    modsource: u32,
) -> bool {
    unsafe {
        {
            let range1: Ptr = this.add(ACTIVE_MODS_PARSER_MOD_INSTANCES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<108>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<108>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mod_instance: Ptr = view::cursor(begin1);
                    {
                        if ffi::strmtch(mod_instance.add(MOD_INSTANCE_ID), id)
                            && ((*mod_instance.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
                                == (modsource as i32))
                        {
                            return true;
                        }
                    }
                }
                view::advance_cursor(begin1, 108);
            }
        }
        false
    }
}

// ActiveModsParser::GetModInstance
pub(crate) unsafe extern "C" fn active_mods_parser_get_mod_instance(
    output: Ptr,
    this: Ptr,
    id: Ptr,
    modsource: u32,
) -> Ptr {
    unsafe {
        {
            let range1: Ptr = this.add(ACTIVE_MODS_PARSER_MOD_INSTANCES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<108>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<108>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mod_instance: Ptr = view::cursor(begin1);
                    {
                        if ffi::strmtch(mod_instance.add(MOD_INSTANCE_ID), id)
                            && ((*mod_instance.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
                                == (modsource as i32))
                        {
                            copy_bytes(mod_instance, output, 108);
                            return output;
                        }
                    }
                }
                view::advance_cursor(begin1, 108);
            }
        }
        ffi::init_mod_instance_2(output, id, modsource, false, c_text(c""));
        output
    }
}

// ActiveModsParser::Clear
pub(crate) unsafe extern "C" fn active_mods_parser_clear(this: Ptr) {
    unsafe {
        ffi::vector_clear(this.add(ACTIVE_MODS_PARSER_MOD_INSTANCES));
    }
}

// ActiveModsParser::ModInstance::ModInstance
pub(crate) unsafe extern "C" fn initialize_mod_instance_mod_instance(this: Ptr) {
    unsafe {
        *this.add(MOD_INSTANCE_ID).cast::<i8>() = 0i8;
        *this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() = MOD_SOURCE_UNKNOWN;
        *this.add(MOD_INSTANCE_ACTIVATED).cast::<bool>() = false;
        *this.add(MOD_INSTANCE_VERSION).cast::<i8>() = 0i8;
    }
}

// ActiveModsParser::ModInstance::ModInstance
pub(crate) unsafe extern "C" fn initialize_mod_instance_mod_instance_2(
    this: Ptr,
    id: Ptr,
    modsource: u32,
    activated: bool,
    version: Ptr,
) {
    unsafe {
        ffi::strscpy(this.add(MOD_INSTANCE_ID), id, 65u64);
        *this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() = modsource;
        *this.add(MOD_INSTANCE_ACTIVATED).cast::<bool>() = activated;
        ffi::strscpy(this.add(MOD_INSTANCE_VERSION), version, 33u64);
    }
}

pub(crate) mod interface {
    use super::{
        active_mods_parser_clear as clear, active_mods_parser_load as load,
        active_mods_parser_save as save,
    };
    crate::class::derived_class!("16ActiveModsParser", crate::xml::parsers::base::INFO;load,save,clear);
    pub(crate) unsafe extern "C" fn create(p: crate::Ptr) {
        unsafe {
            p.write_bytes(0, 40);
            p.cast::<*const ()>().write(VIRTUALS);
        }
    }
}
