pub(super) use crate::dispatch::object::get_type as navmesh_connection_object_get_type;
pub(super) use crate::dispatch::object::connect_to as navmesh_connection_object_connect_to;
pub(super) use crate::dispatch::object::disconnect as navmesh_connection_object_disconnect;
pub(super) use crate::dispatch::object::disconnect_origin as navmesh_connection_object_disconnect_2;
// Imports for Objects/navmeshconnectionobject. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::main::scenegraph::scene_graph_get_object_from_id as scene_graph_get_object_from_id;
pub(super) use crate::game::entity_description::entity_description_add_string as entity_description_add_string;
pub(super) use crate::game::entity_description::entity_description_add_nav_mesh_connnection_vec as entity_description_add_nav_mesh_connnection_vec;
pub(super) use crate::game::entity_description::entity_description_field_read_nav_mesh_connection_data_vec as entity_description_field_read_nav_mesh_connection_data_vec;
pub(super) use crate::main::scenegraph::scene_graph_link_update_object as scene_graph_link_update_object;
pub(super) use crate::objects::navmeshconnectionobject::navmesh_connection_object_update_poly_areas as navmesh_connection_object_update_poly_areas;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_add_wire_sphere as debug_draw_add_wire_sphere;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_add_line_2 as debug_draw_add_line;
pub(super) use crate::objects::navmeshconnectionobject::navmesh_connection_object_reset_connection_off_mesh_reference as navmesh_connection_object_reset_connection_off_mesh_reference;
pub(super) use crate::objects::navmeshconnectionobject::navmesh_connection_object_reset_poly_area_assignment as navmesh_connection_object_reset_poly_area_assignment;

pub(super) use crate::sdk::vector_push_back as vector_push_back_2;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::objects::navmeshconnectionobject::navmesh_connection_object_get_connection_to as navmesh_connection_object_get_connection_to;
pub(super) use crate::globals::global_g_debug_runtime_disable_navmesh_connection_object_draw;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::objects::object::translation as object_get_translation;
pub(super) use crate::services::debug_draw_instance;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::objects::object::{
    object_finalize_loaded_connections,
    object_get_desc,
    object_moved,
    object_notify_deleted,
    object_set_from_desc,
};
unsafe extern "C" {
    #[link_name = "_Z6lengthRK4vec3"] pub(super) fn length(a0: Ptr) -> f32;
    #[link_name = "_Z21CStringFromEntityType10EntityType"] pub(super) fn c_string_from_entity_type(a0: u32) -> Ptr;
}
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::next as rb_tree_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_iterator_star;
pub(super) const normal_iterator_next: unsafe fn(crate::Ptr,crate::Ptr,i32) = crate::view::iter::post_contiguous::<12>;
pub(super) use crate::view::iter::copy as init_normal_iterator;

crate::view::vector::bind!(crate::view::records::geometry::NAV_MESH_CONNECTION_DATA, vector_push_back, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::geometry::NAV_MESH_CONNECTION_DATA, vector_erase, erase(dst: Ptr, object: Ptr, a0: Ptr));
pub(super) use crate::view::tree::lookup::find_signed as map_find;
pub(super) use crate::view::tree_ops::sdk_map_at_v4 as map_at;
pub(super) use crate::view::fields::graphics_media_mode as graphics_media_mode;
pub(super) use crate::dispatch::object::get_type as object_get_type;
pub(super) use crate::dispatch::object::connect_to as object_connect_to_2;
pub(super) use crate::objects::object::object_connect_to as object_connect_to;
pub(super) use crate::objects::object::object_disconnect as object_disconnect;
