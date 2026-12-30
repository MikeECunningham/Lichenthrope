// Integration fixture. Compile exactly the live handle and text operations.
#![allow(dead_code, unused_imports)]
include!("sdk_text.rs");
const NULL: Ptr = std::ptr::null_mut();
#[macro_use]
#[path = "../../game/src/member.rs"]
mod member;
use member::Member;
#[path = "../../game/src/dispatch/xml.rs"]
mod dispatch_xml;
use dispatch_xml::*;
use std::ffi::CStr;

// This fixture deliberately passes nodes owned by libtinyxml. The client
// imports the Rust document operations directly.
mod xml {
    pub(crate) mod document {
        use crate::Ptr;
        unsafe extern "C" {
            #[link_name = "_ZN13TiXmlDocument8LoadFileE13TiXmlEncoding"]
            pub(crate) fn load(doc: Ptr, encoding: u32) -> bool;
            #[link_name = "_ZN13TiXmlDocument8LoadFileEPKc13TiXmlEncoding"]
            pub(crate) fn load_named(doc: Ptr, path: Ptr, encoding: u32) -> bool;
            #[link_name = "_ZNK13TiXmlDocument8SaveFileEPKc"]
            pub(crate) fn save(doc: Ptr, path: Ptr) -> bool;
            #[link_name = "_ZNK12TiXmlElement20QueryDoubleAttributeEPKcPd"]
            pub(crate) fn query_double(element: Ptr, key: Ptr, value: Ptr) -> i32;
            #[link_name = "_ZNK12TiXmlElement9AttributeEPKc"]
            pub(crate) fn attribute(element: Ptr, key: Ptr) -> Ptr;
            #[link_name = "_ZNK9TiXmlNode10FirstChildEPKc"]
            pub(crate) fn child(node: Ptr, key: Ptr) -> Ptr;
            #[link_name = "_ZNK9TiXmlNode17FirstChildElementEPKc"]
            pub(crate) fn first_named(node: Ptr, key: Ptr) -> Ptr;
            #[link_name = "_ZNK9TiXmlNode17FirstChildElementEv"]
            pub(crate) fn first_element(node: Ptr) -> Ptr;
            #[link_name = "_ZN9TiXmlNodeC2ENS_8NodeTypeE"]
            pub(crate) fn base_node(dst: Ptr, kind: i32);
            #[link_name = "_ZTV9TiXmlText"]
            static TABLE: [usize; 3];
        }
        pub(crate) unsafe fn place_text(dst: Ptr, value: &[u8]) {
            // This document is allocated and virtually deleted by libtinyxml.
            unsafe {
                base_node(dst, 4);
                dst.cast::<*const usize>()
                    .write((&raw const TABLE).cast::<usize>().add(2));
                crate::text::assign_n(dst.add(56), value.as_ptr().cast_mut(), value.len() as u64);
                dst.add(104).cast::<bool>().write(false);
            }
        }
        pub(crate) mod file {
            pub(crate) use super::{load, load_named, save};
        }
    }
}

unsafe extern "C" {
    fn verify_declaration(node: Ptr);
}
#[unsafe(no_mangle)]
unsafe extern "C" fn init_xml_text(node: Ptr, value: Ptr, counted: bool) {
    unsafe {
        if counted {
            dispatch_xml::init_text::<true>(node, value)
        } else {
            dispatch_xml::init_text::<false>(node, value)
        }
    }
}

unsafe fn bytes<'a>(s: Ptr) -> &'a [u8] {
    unsafe { CStr::from_ptr(s.cast()).to_bytes() }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn verify_xml(
    doc: Ptr,
    source: Ptr,
    expected: Ptr,
    name: Ptr,
    line: i32,
    path: Ptr,
    _: Ptr,
    reload: Ptr,
) {
    unsafe {
        ti_xml_document_parse(doc, source);
        assert_eq!(bytes(ti_xml_document_error_desc(doc)), bytes(expected));
        assert_eq!(bytes(ti_xml_node_value(doc)), bytes(name));
        assert_eq!(ti_xml_document_error_row(doc), line);
        if !ti_xml_document_error(doc) {
            assert!(save_file(doc, path));
            assert!(ti_xml_document_load_file_v2(
                reload,
                path.cast::<Ptr>().read()
            ));
            assert!(ti_xml_document_load_file(reload));
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn verify_tree(doc: Ptr, source: Ptr, value: Ptr, key: Ptr, path: Ptr) {
    unsafe {
        ti_xml_document_parse(doc, source);
        assert!(!ti_xml_document_error(doc));
        let mut handles = [NULL; 4];
        let h = handles.as_mut_ptr();
        let (a, b, c, d) = (h.cast(), h.add(1).cast(), h.add(2).cast(), h.add(3).cast());
        init_ti_xml_handle(a, doc);
        ti_xml_handle_first_child_v2(b, a);
        verify_declaration(ti_xml_handle_to_node(b));
        assert!(ti_xml_handle_element(b).is_null());
        ti_xml_handle_first_child_element(b, a);
        let root = ti_xml_handle_to_element(b);
        assert_eq!(ti_xml_base_row(root), 2);
        assert_eq!(bytes(ti_xml_node_value(root)), b"Root");
        assert!(ti_xml_element_first_attribute(root).is_null());
        ti_xml_handle_first_child(c, b, c_text(c"Place"));
        let item = ti_xml_handle_to_element(c);
        assert_eq!(child_element(root, key), item);
        assert_eq!(ti_xml_base_row(item), 3);
        let attr = ti_xml_element_first_attribute(item);
        assert_eq!(bytes(ti_xml_attribute_name(attr)), b"name");
        assert_eq!(bytes(ti_xml_attribute_value(attr)), [b'R'; 320]);
        let mut x = 42.0_f32;
        let out = (&raw mut x).cast();
        assert_eq!(
            ti_xml_element_query_float_attribute(item, c_text(c"missing"), out),
            1
        );
        assert_eq!(
            ti_xml_element_query_float_attribute(item, c_text(c"invalid"), out),
            2
        );
        assert_eq!(x, 42.);
        assert_eq!(
            ti_xml_element_query_float_attribute(item, c_text(c"offset"), out),
            0
        );
        assert_eq!(x, -2.5);
        assert_eq!(
            ti_xml_element_query_string_attribute(item, c_text(c"missing"), value),
            1
        );
        assert_eq!(text::bytes(value), b"unchanged");
        assert_eq!(
            ti_xml_element_query_string_attribute(item, c_text(c"name"), value),
            0
        );
        assert_eq!(text::bytes(value), [b'R'; 320]);
        ti_xml_handle_first_child_element_v2(d, b, c_text(c"Marker"));
        let next = ti_xml_handle_to_element(d);
        assert_eq!(next_sibling(item), next);
        assert!(next_sibling(next).is_null());
        assign_handle(a, d, c);
        assert_eq!(ti_xml_handle_to_node(a), item);
        assert_eq!(ti_xml_handle_to_node(d), item);
        ti_xml_handle_first_child_element_v2(d, b, c_text(c"Absent"));
        ti_xml_handle_first_child_element(c, d);
        assert!(ti_xml_handle_to_node(c).is_null());
        assert!(ti_xml_handle_to_element(d).is_null());
        set_value(item, c_text(c"Edited"));
        assert!(save_file(doc, path));
    }
}
