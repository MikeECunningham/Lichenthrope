pub(super) use crate::objects::object::base_dispose as object_dispose;
pub(super) use crate::view::allocations::delete_array as delete_float;
pub(super) const new_array_float: unsafe extern "C" fn(u64) -> Ptr = crate::view::allocations::new_array::<4>;
// Imports for Objects/lightprobeobject. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::scripting::scriptparams::script_params_as_add_int_checkbox as script_params_as_add_int_checkbox;
pub(super) use crate::scripting::scriptparams::script_params_as_get_int as script_params_as_get_int;
pub(super) use crate::graphics::lightprobecollection::light_probe_collection_add_probe as light_probe_collection_add_probe;
pub(super) use crate::graphics::lightprobecollection::light_probe_collection_set_negative as light_probe_collection_set_negative;
pub(super) use crate::graphics::lightprobecollection::light_probe_collection_move_probe as light_probe_collection_move_probe;
pub(super) use crate::graphics::lightprobecollection::light_probe_collection_delete_probe as light_probe_collection_delete_probe;
pub(super) use crate::graphics::lightprobecollection::light_probe_collection_get_probe_from_id as light_probe_collection_get_probe_from_id;
pub(super) use crate::game::entity_description::entity_description_add_data as entity_description_add_data;
pub(super) use crate::game::entity_description::entity_description_field_read_int as entity_description_field_read_int;
pub(super) use crate::scripting::scriptparams::script_params_as_set_int as script_params_as_set_int;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::sdk::init_vector_v11 as init_vector;
pub(super) use crate::runtime::copy as memcpy;
pub(super) use crate::objects::object::translation as object_get_translation;
pub(super) use crate::objects::object::{
    object_get_desc,
    object_moved,
    object_set_from_desc,
    object_set_script_params,
};
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::fields::object_get_script_params as object_get_script_params;
