// Imports for Asset/Asset/soundgroupinfo. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::xml::xml_helper::stack_load_text as stack_load_text;
pub(super) use crate::asset::asset::soundgroupinfo::sound_group_info_parse_xml as sound_group_info_parse_xml;

pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_parse as ti_xml_document_parse;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_element as ti_xml_handle_first_child_element;
pub(super) use crate::sdk::ti_xml_handle_to_element as ti_xml_handle_to_element;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_add_v4 as std_add_2;
pub(super) use crate::sdk::drop_basic_ostringstream as drop_basic_ostringstream;
pub(super) use crate::sdk::init_basic_ostringstream as init_basic_ostringstream;
pub(super) use crate::text::substring as basic_string_substr;
pub(super) use crate::sdk::std_append_v2 as std_append;
pub(super) use crate::sdk::std_append as std_append_2;
pub(super) use crate::sdk::basic_ostringstream_str as basic_ostringstream_str;
pub(super) use crate::asset::asset::soundgroupinfo::sound_group_info_get_sound_path as sound_group_info_get_sound_path;
pub(super) use crate::globals::global_alloc;
pub(super) use crate::sdk::write_integer as basic_ostream_append;
pub(super) use crate::xml::nodes::{
    document as init_ti_xml_document,
    query_int as ti_xml_element_query_int_attribute,
};
unsafe extern "C" {
    #[link_name = "_ZN14StackAllocator4FreeEPv"] pub(super) fn stack_allocator_free(object: Ptr, a0: Ptr);
}
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) const strmtch: unsafe extern "C" fn(Ptr,Ptr) -> bool = crate::text::matching::<false, false>;
