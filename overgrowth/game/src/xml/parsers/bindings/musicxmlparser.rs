pub(super) use crate::dispatch::resources::parser_clear as music_xml_parser_clear;
pub(super) const init_music: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<24>;
// Imports for XML/Parsers/musicxmlparser. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;


pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file as ti_xml_document_load_file;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child as ti_xml_handle_first_child;
pub(super) use crate::sdk::ti_xml_handle_element as ti_xml_handle_element;
pub(super) use crate::sdk::ti_xml_document_error_desc as ti_xml_document_error_desc;
pub(super) use crate::xml::parsers::musicxmlparser::{
    initialize_segment_segment as init_segment,
    initialize_song_ref_song_ref as init_song_ref,
};
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document_named as init_ti_xml_document,
    first_element as ti_xml_document_root_element,
    first_named as ti_xml_node_first_child_element,
    sibling as ti_xml_node_next_sibling_element,
};
pub(super) use crate::view::iter::init as init_normal_iterator;
pub(super) use crate::view::iter::assign as normal_iterator_assign;
pub(super) const normal_iterator_next: unsafe fn(crate::Ptr,crate::Ptr,i32) = crate::view::iter::post_contiguous::<288>;

crate::view::vector::bind!(crate::xml::parsers::musicxmlparser::library::SEGMENTS, vector_push_back, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::xml::parsers::musicxmlparser::library::REFERENCES, vector_push_back_2, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::xml::parsers::musicxmlparser::library::SONGS, vector_push_back_3, push(object: Ptr, a0: Ptr));
pub(super) use crate::view::scan_ops::xml_parsers_musicxmlparser_std_find as std_find;
pub(super) use crate::view::scan_ops::xml_parsers_musicxmlparser_std_find_2 as std_find_2;
pub(super) const strmtch: unsafe extern "C" fn(Ptr,Ptr) -> bool = crate::text::matching::<false, false>;
pub(super) use crate::runtime::c_string::copy_terminated as strscpy;
pub(super) use crate::view::release::song as drop_song;

pub(super) use crate::xml::parsers::musicxmlparser::initialize_song_song as init_song;
pub(super) use crate::xml::parsers::musicxmlparser::library::transfer as music_assign;
pub(super) use crate::xml::parsers::musicxmlparser::library::destroy as drop_music;
