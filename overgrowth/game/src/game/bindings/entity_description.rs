pub(super) use crate::dispatch::xml::set_value as ti_xml_node_set_value;
pub(super) use crate::math::values::matrix_at as mat4_invoke;
pub(super) use crate::math::values::unit_rotation as q_normalize;
pub(super) use crate::math::values::matrix_at as mat4_invoke_2;
// Imports for Game/EntityDescription. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::game::entity_description::entity_description_add_type as entity_description_add_type;
pub(super) use crate::game::entity_description::entity_description_field_write_path as entity_description_field_write_path;
pub(super) use crate::game::entity_description::entity_description_field_write_int as entity_description_field_write_int;
pub(super) use crate::game::entity_description::entity_description_field_write_int_vec as entity_description_field_write_int_vec;
pub(super) use crate::game::entity_description::entity_description_field_write_string as entity_description_field_write_string;
pub(super) use crate::scripting::scriptparams::write_script_params_to_ram as write_script_params_to_ram;
pub(super) use crate::graphics::palette::write_palette_to_ram as write_palette_to_ram;
pub(super) use crate::game::entity_description::entity_description_field_read_string as entity_description_field_read_string;
pub(super) use crate::game::entity_description::entity_description_field_read_int as entity_description_field_read_int;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::game::entity_description::entity_description_return_paths as entity_description_return_paths;
pub(super) use crate::game::entity_description::entity_description_field_write_item_connection_data_vec as entity_description_field_write_item_connection_data_vec;
pub(super) use crate::game::entity_description::entity_description_field_write_nav_mesh_connection_data_vec as entity_description_field_write_nav_mesh_connection_data_vec;
pub(super) use crate::math::quaternions::initialize_quaternion_quaternion as init_quaternion;
pub(super) use crate::scripting::scriptparams::read_script_parameters_from_ram as read_script_parameters_from_ram;
pub(super) use crate::scripting::scriptparams::write_script_params_to_xml as write_script_params_to_xml;
pub(super) use crate::graphics::palette::read_palette_from_ram as read_palette_from_ram;
pub(super) use crate::graphics::palette::write_palette_to_xml as write_palette_to_xml;
pub(super) use crate::game::entity_description::entity_description_field_read_int_vec as entity_description_field_read_int_vec;
pub(super) use crate::game::entity_description::entity_description_field_read_item_connection_data_vec as entity_description_field_read_item_connection_data_vec;
pub(super) use crate::objects::envobjectattach::deserialize as deserialize;
pub(super) use crate::game::entity_description::entity_description_field_read_nav_mesh_connection_data_vec as entity_description_field_read_nav_mesh_connection_data_vec;
pub(super) use crate::game::entity_description::entity_description_field_read_bool as entity_description_field_read_bool;
pub(super) use crate::game::entity_description::entity_description_save_to_xml as entity_description_save_to_xml;
pub(super) use crate::game::entity_description::get_ts_rinfo as get_ts_rinfo;
pub(super) use crate::game::entity_description::entity_description_add_int as entity_description_add_int;
pub(super) use crate::game::entity_description::get_tsr_einfo as get_tsr_einfo;
pub(super) use crate::game::entity_description::entity_description_add_vec3 as entity_description_add_vec3;
pub(super) use crate::game::entity_description::entity_description_add_quaternion as entity_description_add_quaternion;
pub(super) use crate::scripting::scriptparams::read_script_parameters_from_xml as read_script_parameters_from_xml;
pub(super) use crate::game::entity_description::entity_description_add_script_params as entity_description_add_script_params;
pub(super) use crate::game::entity_description::entity_description_add_entity_type as entity_description_add_entity_type;
pub(super) use crate::game::entity_description::entity_description_add_string as entity_description_add_string;
pub(super) use crate::game::entity_description::entity_description_add_bool as entity_description_add_bool;
pub(super) use crate::game::color_tint_component::color_tint_component_load_description_from_xml as color_tint_component_load_description_from_xml;
pub(super) use crate::game::entity_description::get_tsr_iinfo as get_tsr_iinfo;
pub(super) use crate::game::entity_description::entity_description_add_int_vec as entity_description_add_int_vec;
pub(super) use crate::game::entity_description::load_entity_description_list_from_xml as load_entity_description_list_from_xml;
pub(super) use crate::objects::envobjectattach::serialize as serialize;
pub(super) use crate::game::entity_description::entity_description_add_data as entity_description_add_data;
pub(super) use crate::game::entity_description::entity_description_add_item_connection_vec as entity_description_add_item_connection_vec;
pub(super) use crate::graphics::palette::read_palette_from_xml as read_palette_from_xml;
pub(super) use crate::game::entity_description::entity_description_add_palette as entity_description_add_palette;
pub(super) use crate::game::entity_description::entity_description_add_nav_mesh_connnection_vec as entity_description_add_nav_mesh_connnection_vec;
pub(super) use crate::game::entity_description::entity_description_add_float as entity_description_add_float;
pub(super) use crate::game::entity_description::load_actor_from_xml as load_actor_from_xml;
pub(super) use crate::game::entity_description::load_decal_description_from_xml as load_decal_description_from_xml;
pub(super) use crate::game::entity_description::load_env_description_from_xml as load_env_description_from_xml;
pub(super) use crate::game::entity_description::load_group_description_from_xml as load_group_description_from_xml;
pub(super) use crate::game::entity_description::load_hotspot_from_xml as load_hotspot_from_xml;
pub(super) use crate::game::entity_description::load_prefab_description_from_xml as load_prefab_description_from_xml;
pub(super) use crate::game::entity_description::load_entity_description_from_xml as load_entity_description_from_xml;
pub(super) use crate::game::entity_description::entity_description_get_editable_field as entity_description_get_editable_field;
pub(super) use crate::game::entity_description::clear_desc_id as clear_desc_id;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::empty as init_basic_string;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::runtime::copy as memcpy;
pub(super) use crate::sdk::vector_resize_v2 as vector_resize_2;
pub(super) use crate::sdk::drop_basic_ostringstream as drop_basic_ostringstream;
pub(super) use crate::sdk::init_basic_ostringstream as init_basic_ostringstream;
pub(super) use crate::sdk::std_append as std_append;
pub(super) use crate::sdk::basic_ostringstream_str as basic_ostringstream_str;
pub(super) use crate::text::from_c as init_basic_string_2;
pub(super) use crate::sdk::drop_basic_stringstream as drop_basic_stringstream;
pub(super) use crate::sdk::init_basic_stringstream as init_basic_stringstream;
pub(super) use crate::sdk::basic_stringstream_str as basic_stringstream_str;
pub(super) use crate::text::replace as basic_string_assign_2;
pub(super) use crate::sdk::vector_push_back as vector_push_back;
pub(super) use crate::runtime::length as strlen;
pub(super) use crate::sdk::ti_xml_element_query_string_attribute as ti_xml_element_query_string_attribute;
pub(super) use crate::sdk::init_vector_v11 as init_vector_7;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::math::quaternions::quaternion_from_mat4 as quaternion_from_mat4;
pub(super) use crate::internal::filesystem::sanitize_path_2 as sanitize_path;
pub(super) use crate::math::values::assign_rotation as quaternion_assign;
pub(super) use crate::math::mat4::mat4_load_identity as init_mat4;
pub(super) use crate::sdk::write_integer as basic_ostream_append;
pub(super) use crate::math::quaternions::copy_1 as init_quaternion_2;
pub(super) use crate::internal::path::new as init_path;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    first_element as ti_xml_node_first_child_element_2,
    first_named as ti_xml_node_first_child_element,
    link as ti_xml_node_link_end_child,
    next_element as ti_xml_node_next_sibling_element,
    query_double as ti_xml_element_query_double_attribute,
    query_int as ti_xml_element_query_int_attribute,
    set_int as ti_xml_element_set_attribute,
    set_number as ti_xml_element_set_double_attribute,
    set_text as ti_xml_element_set_attribute_2,
};
unsafe extern "C" {
    #[link_name = "_Z8saysTruePKc"] pub(super) fn says_true(a0: Ptr) -> i32;
    #[link_name = "_Z11nullAsEmptyPKc"] pub(super) fn null_as_empty(a0: Ptr) -> Ptr;
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
}
pub(super) use crate::view::tree::end as set_end;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::release as drop_asset_ref_2;
pub(super) use crate::asset::assetref::get as asset_ref_get_2;
pub(super) use crate::asset::assetref::release as drop_asset_ref_3;
pub(super) use crate::asset::assetref::get as asset_ref_get_3;
pub(super) use crate::asset::assetref::release as drop_asset_ref_4;
pub(super) use crate::asset::assetref::get as asset_ref_get_4;
pub(super) use crate::asset::assetref::release as drop_asset_ref_5;
pub(super) use crate::asset::assetref::get as asset_ref_get_5;
pub(super) use crate::asset::assetref::release as drop_asset_ref_6;
pub(super) use crate::asset::assetref::get as asset_ref_get_6;
pub(super) use crate::asset::assetmanager::sync::object_file::open as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::decal_file::open as asset_manager_load_sync_2;
pub(super) use crate::asset::assetmanager::sync::hotspot_file::open as asset_manager_load_sync_3;
pub(super) use crate::asset::assetmanager::sync::ambient_sound::open as asset_manager_load_sync_4;
pub(super) use crate::asset::assetmanager::sync::actor_file::open as asset_manager_load_sync_5;
pub(super) use crate::asset::assetmanager::sync::item::open as asset_manager_load_sync_6;
pub(super) use crate::view::owners::free as drop_vector_2;
pub(super) use crate::view::owners::vector as init_vector_2;
pub(super) use crate::view::owners::free as drop_vector_6;
pub(super) use crate::view::owners::vector as init_vector_6;
pub(super) use crate::view::owners::clear as vector_clear;
pub(super) use crate::view::owners::tree as init_map;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::vector as init_vector_3;
pub(super) use crate::view::owners::vector as init_vector_4;
pub(super) use crate::view::owners::free as drop_vector_5;
pub(super) use crate::view::owners::vector as init_vector_5;

crate::view::vector::bind!(crate::view::records::FIELD, vector_resize, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::live::COLORS, drop_vector, free(object: Ptr));
crate::view::vector::bind!(crate::view::records::connections::DATA, drop_vector_3, free(object: Ptr));
crate::view::vector::bind!(crate::view::records::FIELD, vector_reserve, reserve(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::blend::channels::ENVIRONMENT, vector_push_back_2, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::connections::DATA, vector_push_back_3, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::geometry::NAV_MESH_CONNECTION_DATA, vector_push_back_4, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::ENTITY, vector_push_back_5, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::BYTE, vector_assign, assign_iter(object: Ptr, a0: Ptr, a1: Ptr));
crate::view::vector::bind!(crate::blend::channels::ENVIRONMENT, drop_vector_4, free(object: Ptr));
pub(super) use crate::view::tree::lookup::find_text as set_find;
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::view::tree_ops::game_entity_description_drop_map as drop_map;
pub(super) use crate::internal::printing::prompt as display_error;
pub(super) use crate::internal::printing::fatal_text as fatal_error;
pub(super) use crate::internal::path::assign as path_assign;
pub(super) use crate::calls::asset as find_file_path;
pub(super) use crate::dispatch::resources::asset_info_return_paths as object_file_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as decal_file_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as hotspot_file_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as ambient_sound_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as actor_file_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as item_return_paths;
pub(super) use crate::view::records::release as drop_entity_description;
pub(super) use crate::view::records::init as init_entity_description;
pub(super) use crate::view::factory::ti_xml_element as new_ti_xml_element;
pub(super) use crate::view::release::trivial as drop_attached_env_object;
pub(super) use crate::view::release::trivial as drop_bone_connect;
pub(super) use crate::view::release::item_connection_data as drop_item_connection_data;
pub(super) use crate::view::initial::item_connection_data as init_item_connection_data;
pub(super) use crate::text::assign_iterators as basic_string_assign_3;
pub(super) use crate::view::records::connections::attached as init_attached_env_object;
pub(super) use crate::view::records::connections::bone as init_bone_connect;

pub(super) const bone_connect_assign: unsafe fn(Ptr,Ptr)->Ptr=crate::view::fixed::assign::<72>;
pub(super) use crate::view::buffers::store as memwrite;
pub(super) use crate::view::buffers::read_first as memread;
pub(super) use crate::view::buffers::read_at as memread_2;
