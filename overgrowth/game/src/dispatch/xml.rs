//! TinyXML 2.6 handles are one borrowed node. An empty handle stays empty
//! across chained lookups. The Rust document owns its nodes, including
//! their strings and circular attribute lists. See abi/xml_xml_helper.cpp.
use crate::{NULL, Ptr, text};

dispatch! {
    "xml";
    parse[3](bytes: Ptr, context: Ptr, encoding: u32) -> Ptr;
    ti_xml_node_to_element[11]() -> Ptr;
}

unsafe extern "C" {
    #[link_name = "_ZN13TiXmlDocument8LoadFileE13TiXmlEncoding"]
    fn load(doc: Ptr, encoding: u32) -> bool;
    #[link_name = "_ZN13TiXmlDocument8LoadFileEPKc13TiXmlEncoding"]
    fn load_named(doc: Ptr, path: Ptr, encoding: u32) -> bool;
    #[link_name = "_ZNK13TiXmlDocument8SaveFileEPKc"]
    fn save_named(doc: Ptr, path: Ptr) -> bool;
    #[link_name = "_ZNK12TiXmlElement20QueryDoubleAttributeEPKcPd"]
    fn query_number(element: Ptr, key: Ptr, value: Ptr) -> i32;
    #[link_name = "_ZNK12TiXmlElement9AttributeEPKc"]
    fn attribute(element: Ptr, key: Ptr) -> Ptr;
    #[link_name = "_ZNK9TiXmlNode10FirstChildEPKc"]
    fn child(node: Ptr, key: Ptr) -> Ptr;
    #[link_name = "_ZNK9TiXmlNode17FirstChildElementEPKc"]
    fn element(node: Ptr, key: Ptr) -> Ptr;
    #[link_name = "_ZNK9TiXmlNode17FirstChildElementEv"]
    fn first_element(node: Ptr) -> Ptr;
}

unsafe fn pointer(object: Ptr, offset: usize) -> Ptr {
    unsafe { object.add(offset).cast::<Ptr>().read() }
}

pub(crate) unsafe fn ti_xml_document_parse(doc: Ptr, source: Ptr) -> Ptr {
    unsafe { parse(doc, source, NULL, 0) }
}
pub(crate) unsafe fn ti_xml_document_load_file(doc: Ptr) -> bool {
    unsafe { load(doc, 0) }
}
pub(crate) unsafe fn ti_xml_document_load_file_v2(doc: Ptr, path: Ptr) -> bool {
    unsafe { load_named(doc, path, 0) }
}
pub(crate) unsafe fn save_file(doc: Ptr, path: Ptr) -> bool {
    unsafe { save_named(doc, pointer(path, 0)) }
}
pub(crate) unsafe fn ti_xml_document_error(doc: Ptr) -> bool {
    unsafe { doc.add(104).read() != 0 }
}
pub(crate) unsafe fn ti_xml_document_error_desc(doc: Ptr) -> Ptr {
    unsafe { pointer(doc, 112) }
}
pub(crate) unsafe fn ti_xml_document_error_row(doc: Ptr) -> i32 {
    unsafe { doc.add(148).cast::<i32>().read().wrapping_add(1) }
}
pub(crate) unsafe fn ti_xml_base_row(base: Ptr) -> i32 {
    unsafe { base.add(8).cast::<i32>().read().wrapping_add(1) }
}
pub(crate) unsafe fn ti_xml_attribute_name(attr: Ptr) -> Ptr {
    unsafe { pointer(attr, 32) }
}
pub(crate) unsafe fn ti_xml_attribute_value(attr: Ptr) -> Ptr {
    unsafe { pointer(attr, 64) }
}
pub(crate) unsafe fn ti_xml_element_first_attribute(element: Ptr) -> Ptr {
    unsafe {
        let sentinel = element.add(104);
        let first = pointer(sentinel, 104);
        if first == sentinel { NULL } else { first }
    }
}

pub(crate) unsafe fn ti_xml_element_query_float_attribute(element: Ptr, key: Ptr, out: Ptr) -> i32 {
    unsafe {
        let mut value = 0.0f64;
        let status = query_number(element, key, (&raw mut value).cast());
        if status == 0 {
            out.cast::<f32>().write(value as f32);
        }
        status
    }
}
pub(crate) unsafe fn ti_xml_element_query_string_attribute(
    element: Ptr,
    key: Ptr,
    out: Ptr,
) -> i32 {
    unsafe {
        let data = attribute(element, key);
        if data.is_null() {
            return 1;
        }
        text::assign_c(out, data);
        0
    }
}
// TinyXML declares both text constructors inline. The library builds
// the base and still owns virtual deletion via TiXmlNode. Initialize the
// final text vptr and keep counted strings distinct from C strings.
pub(crate) unsafe fn init_text<const COUNTED: bool>(dst: Ptr, src: Ptr) {
    unsafe extern "C" {
        #[link_name = "_ZN9TiXmlNodeC2ENS_8NodeTypeE"]
        fn init_node(dst: Ptr, kind: i32);
        #[link_name = "_ZTV9TiXmlText"]
        static TABLE: [usize; 3];
    }
    unsafe {
        init_node(dst, 4);
        dst.cast::<*const usize>()
            .write((&raw const TABLE).cast::<usize>().add(2));
        if COUNTED {
            text::assign(dst.add(56), src);
        } else {
            set_value(dst, src);
        }
        dst.add(104).cast::<bool>().write(false);
    }
}

pub(crate) unsafe fn ti_xml_node_value(node: Ptr) -> Ptr {
    unsafe { pointer(node, 56) }
}
pub(crate) unsafe fn set_value(node: Ptr, value: Ptr) {
    unsafe {
        text::assign_c(node.add(56), value);
    }
}
pub(crate) unsafe fn next_sibling(node: Ptr) -> Ptr {
    unsafe { pointer(node, 96) }
}
pub(crate) unsafe fn child_element(node: Ptr, name: Ptr) -> Ptr {
    unsafe { element(node, pointer(name, 0)) }
}

pub(crate) unsafe fn init_ti_xml_handle(dst: Ptr, node: Ptr) {
    unsafe { dst.cast::<Ptr>().write(node) }
}
pub(crate) unsafe fn assign_handle(dst: Ptr, this: Ptr, other: Ptr) {
    unsafe {
        let node = ti_xml_handle_to_node(other);
        init_ti_xml_handle(this, node);
        init_ti_xml_handle(dst, node);
    }
}
pub(crate) unsafe fn ti_xml_handle_to_node(handle: Ptr) -> Ptr {
    unsafe { pointer(handle, 0) }
}
pub(crate) unsafe fn ti_xml_handle_to_element(handle: Ptr) -> Ptr {
    unsafe {
        let node = ti_xml_handle_to_node(handle);
        if node.is_null() || ti_xml_node_to_element(node).is_null() {
            NULL
        } else {
            // Match TinyXML's virtual dispatch even for a user node.
            ti_xml_node_to_element(node)
        }
    }
}
pub(crate) use ti_xml_handle_to_element as ti_xml_handle_element;

unsafe fn lookup(dst: Ptr, handle: Ptr, find: impl FnOnce(Ptr) -> Ptr) {
    unsafe {
        let node = ti_xml_handle_to_node(handle);
        init_ti_xml_handle(dst, if node.is_null() { NULL } else { find(node) });
    }
}
pub(crate) unsafe fn ti_xml_handle_first_child(dst: Ptr, handle: Ptr, key: Ptr) {
    unsafe { lookup(dst, handle, |node| child(node, key)) }
}
pub(crate) unsafe fn ti_xml_handle_first_child_v2(dst: Ptr, handle: Ptr) {
    unsafe { lookup(dst, handle, |node| pointer(node, 40)) }
}
pub(crate) unsafe fn ti_xml_handle_first_child_element(dst: Ptr, handle: Ptr) {
    unsafe { lookup(dst, handle, |node| first_element(node)) }
}
pub(crate) unsafe fn ti_xml_handle_first_child_element_v2(dst: Ptr, handle: Ptr, key: Ptr) {
    unsafe { lookup(dst, handle, |node| element(node, key)) }
}
