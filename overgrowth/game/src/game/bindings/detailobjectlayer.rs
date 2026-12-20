// Imports for Game/detailobjectlayer. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::game::detailobjectlayer::initialize_detail_object_layer_detail_object_layer as init_detail_object_layer;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::replace as basic_string_assign;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::equal_c as std_equal;
pub(super) use crate::text::equal as std_equal_2;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::internal::filesystem::sanitize_path_2 as sanitize_path;
pub(super) use crate::xml::nodes::attribute as ti_xml_element_attribute;
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::view::release::detail_object_layer as drop_detail_object_layer;
pub(super) use crate::game::terraininfo::storage::take_layer as init_detail_object_layer_2;
