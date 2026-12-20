pub(super) use crate::dispatch::xml::child_element as ti_xml_node_first_child_element;
// Imports for XML/xml_helper. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::xml::xml_helper::xml_helper_get_node_value as xml_helper_get_node_value;
pub(super) use crate::compat::fileio::my_fopen as my_fopen;
pub(super) use crate::memory::allocation::og_malloc as og_malloc;

pub(super) use crate::text::first_byte as basic_string_find;
pub(super) use crate::text::substring as basic_string_substr;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::suffix as basic_string_substr_2;
pub(super) use crate::text::replace as basic_string_assign;
pub(super) use crate::text::assign_c as basic_string_assign_2;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::sdk::ti_xml_document_load_file_v2 as ti_xml_document_load_file;
pub(super) use crate::sdk::std_add_v3 as std_add;
pub(super) use crate::sdk::std_add_v5 as std_add_2;
pub(super) use crate::sdk::std_add as std_add_3;
pub(super) use crate::globals::global_alloc;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    first_text as ti_xml_element_get_text,
};
unsafe extern "C" {
    #[link_name = "fseek"] pub(super) fn fseek(a0: Ptr, a1: i64, a2: i32) -> i32;
    #[link_name = "ftell"] pub(super) fn ftell(a0: Ptr) -> i64;
    #[link_name = "rewind"] pub(super) fn rewind(a0: Ptr);
    #[link_name = "_ZN14StackAllocator5AllocEm"] pub(super) fn stack_allocator_alloc(object: Ptr, a0: u64) -> Ptr;
    #[link_name = "fread"] pub(super) fn fread(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
    #[link_name = "_ZN14StackAllocator4FreeEPv"] pub(super) fn stack_allocator_free(object: Ptr, a0: Ptr);
    #[link_name = "fclose"] pub(super) fn fclose(a0: Ptr) -> i32;
}
pub(super) use crate::internal::printing::prompt_kind as display_error;
pub(super) use crate::internal::printing::fatal_s as fatal_error;
pub(super) use crate::calls::find_file_path_3 as find_file_path;
pub(super) use crate::calls::defaults::xml_helper_find_node_default1 as xml_helper_find_node_2;
pub(super) use crate::runtime::c_string::to_double as atof;
