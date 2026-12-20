pub(super) const init_contact_info: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<32>;
pub(super) const init_ray_contact_info: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<40>;
// Imports for Physics/bulletcollision. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::sdk::vector_push_back as vector_push_back;
pub(super) use crate::objects::object::id as object_get_id;

pub(super) use super::query::append_contact as vector_emplace_back;
pub(super) use crate::view::tree_ops::main_engine_map_at_2 as map_at;
pub(super) use super::query::insert as set_insert;
pub(super) use crate::dispatch::object::get_type as object_get_type;
pub(super) use crate::physics::body::user as bt_collision_object_get_user_pointer;
pub(super) use crate::physics::body::wrapped_body as bt_collision_object_wrapper_get_collision_object;
pub(super) use crate::physics::body::assign as bt_vector3_assign;
pub(super) const bt_aligned_object_array_push_back: unsafe fn(Ptr, Ptr) = crate::physics::body::array_push::<32>;
pub(super) const bt_aligned_object_array_push_back_2: unsafe fn(Ptr, Ptr) = crate::physics::body::array_push::<40>;
pub(super) const init_pair: unsafe fn(Ptr) = crate::view::pair::empty::<u32, u32>;
