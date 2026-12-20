pub(super) use crate::dispatch::object::get_type as group_get_type;
pub(super) use crate::dispatch::values::read_sanity as object_get_sanity;
pub(super) use crate::dispatch::world::group_init_shape as group_init_shape;
pub(super) use crate::dispatch::world::group_init_rel_mats as group_init_rel_mats;
pub(super) use crate::dispatch::world::group_propagate_transforms_down as group_propagate_transforms_down;
pub(super) use crate::dispatch::world::group_get_top_down_complete_children as group_get_top_down_complete_children;
// Imports for Objects/group. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::objects::object::object_line_check_editor_cube as object_line_check_editor_cube;
pub(super) use crate::editors::actors_editor::create_object_from_desc as create_object_from_desc;
pub(super) use crate::game::entity_description::entity_description_get_field as entity_description_get_field;
pub(super) use crate::game::entity_description::entity_description_add_int as entity_description_add_int;
pub(super) use crate::math::quaternions::initialize_quaternion_quaternion as init_quaternion;
pub(super) use crate::objects::group::group_propagate_transforms_down_fast as group_propagate_transforms_down_fast;
pub(super) use crate::editors::object_sanity_state::object_sanity_state_ok as object_sanity_state_ok;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::math::quaternions::invert as invert;
pub(super) use crate::math::quaternions::star as star;
pub(super) use crate::math::quaternions::star_2 as star_2;
pub(super) use crate::math::overgrowth_geometry::box_get_point as box_get_point;
pub(super) use crate::math::mat4::mat4_star_4 as mat4_star;
pub(super) use crate::math::values::assign_rotation as quaternion_assign;
pub(super) use crate::math::values::scale as star_3;
pub(super) use crate::globals::global_g_debug_runtime_disable_group_pre_draw_camera;
pub(super) use crate::globals::global_g_debug_runtime_disable_group_pre_draw_frame;
pub(super) use crate::objects::object::copy_name as object_get_name;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::objects::object::rotation as object_get_rotation;
pub(super) use crate::objects::object::scale as object_get_scale;
pub(super) use crate::objects::object::transform as object_get_transform;
pub(super) use crate::objects::object::translation as object_get_translation;
pub(super) use crate::objects::object::{
    object_finalize_loaded_connections,
    object_get_desc,
    object_moved,
    object_receive_object_message_va_list,
    object_set_from_desc,
    object_set_translation_rotation_fast,
};
pub(super) const normal_iterator_next: unsafe fn(crate::Ptr,crate::Ptr,i32) = crate::view::iter::post_contiguous::<48>;
pub(super) use crate::view::owners::free as drop_vector_2;
pub(super) use crate::view::owners::vector as init_vector_2;
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::owners::vector as init_vector;

crate::view::vector::bind!(crate::view::records::WIDE, vector_resize, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::WIDE, vector_at, at(object: Ptr, a0: u64) -> Ptr);
crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::connections::CHILDREN, vector_resize_2, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::ENTITY, vector_resize_3, resize(object: Ptr, a0: u64));
pub(super) use crate::view::tree_ops::sdk_drop_map as drop_map;
pub(super) use crate::view::tree_ops::sdk_init_map_v3 as init_map;
pub(super) use crate::internal::printing::fatal_i as fatal_error;
pub(super) use crate::internal::printing::format_il as format_string;
pub(super) use crate::internal::printing::format_sl as format_string_2;
pub(super) use crate::dispatch::object::get_bottom_up_complete_children as object_get_bottom_up_complete_children;
pub(super) use crate::dispatch::object::get_top_down_complete_children as object_get_top_down_complete_children;
pub(super) use crate::dispatch::object::set_parent as object_set_parent;
pub(super) use crate::dispatch::object::get_desc as object_get_desc_2;
pub(super) use crate::dispatch::object::get_type as object_get_type;
pub(super) use crate::dispatch::object::selected as object_selected;
pub(super) use crate::dispatch::object::set_rotation as object_set_rotation;
pub(super) use crate::dispatch::object::set_translation as object_set_translation;
pub(super) use crate::dispatch::object::set_scale as object_set_scale;
pub(super) use crate::dispatch::object::pre_draw_frame as object_pre_draw_frame;
pub(super) use crate::dispatch::object::set_translation_rotation_fast as object_set_translation_rotation_fast_2;
pub(super) use crate::dispatch::object::is_group_derived as object_is_group_derived;
pub(super) use crate::dispatch::object::pre_draw_camera as object_pre_draw_camera;
pub(super) use crate::dispatch::object::update_parent_hierarchy as object_update_parent_hierarchy;
pub(super) use crate::dispatch::object::set_enabled as object_set_enabled;
pub(super) use crate::dispatch::object::handle_transformation_occurred as object_handle_transformation_occurred;
pub(super) use crate::dispatch::object::get_connection_ids as object_get_connection_i_ds;
pub(super) use crate::objects::message::notify as object_receive_object_message;
pub(super) use crate::objects::message::next_pointer as next_vec3;
pub(super) use crate::objects::message::with_pointer as object_receive_object_message_2;
pub(super) use crate::view::records::release as drop_entity_description;
pub(super) use crate::view::records::copy as init_entity_description;
pub(super) use crate::calls::owned::object_remap_references as object_remap_references;
