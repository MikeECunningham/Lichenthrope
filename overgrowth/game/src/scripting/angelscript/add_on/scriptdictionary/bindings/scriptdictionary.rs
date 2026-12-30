pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dict_value_op_assign as c_script_dict_value_op_assign;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dict_value_op_cast as c_script_dict_value_op_cast;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dict_value_op_assign_4 as c_script_dict_value_op_assign_2;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dict_value_op_assign_3 as c_script_dict_value_op_assign_3;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dict_value_op_assign_2 as c_script_dict_value_op_assign_4;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dict_value_construct as c_script_dict_value_construct;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dict_value_destruct as c_script_dict_value_destruct;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::s_dictionary_cache_setup as s_dictionary_cache_setup;
pub(super) const delete_s_dictionary_cache: unsafe extern "C" fn(Ptr) = crate::view::allocations::delete_scalar::<16>;
// Imports for Scripting/angelscript/add_on/scriptdictionary/scriptdictionary. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dictionary_init as c_script_dictionary_init;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dictionary_create as c_script_dictionary_create;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dictionary_create_2 as c_script_dictionary_create_2;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dictionary_add_ref as c_script_dictionary_add_ref;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dictionary_release as c_script_dictionary_release;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dictionary_get_ref_count as c_script_dictionary_get_ref_count;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dictionary_set_gc_flag as c_script_dictionary_set_gc_flag;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::c_script_dictionary_get_gc_flag as c_script_dictionary_get_gc_flag;

pub(super) use crate::text::destroy as basic_string_basic_string;
pub(super) use crate::scripting::angelscript::add_on::scriptdictionary::scriptdictionary::{
    destroy_c_script_dict_value_c_script_dict_value as c_script_dict_value_c_script_dict_value,
    initialize_c_script_dict_value_c_script_dict_value as init_c_script_dict_value,
    initialize_c_script_dictionary_c_script_dictionary as init_c_script_dictionary,
    initialize_c_script_dictionary_c_script_dictionary_2 as init_c_script_dictionary_2,
};
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::{
    at as c_script_array_at,
    create as c_script_array_create,
};
pub(super) use lichenthrope_language::host::current as as_get_active_context;
pub(super) use lichenthrope_language::host::allocate as as_alloc_mem;
pub(super) use lichenthrope_language::host::public_increment as as_atomic_inc;
pub(super) use lichenthrope_language::host::public_decrement as as_atomic_dec;
pub(super) use lichenthrope_language::host::release as as_free_mem;
pub(super) use lichenthrope_language::host::as_get_library_options;
pub(super) use crate::dictionary::assign as c_script_dictionary_assign;
pub(super) use crate::dictionary::set as c_script_dictionary_set;
pub(super) use crate::dictionary::put_int as c_script_dictionary_set_2;
pub(super) use crate::dictionary::put_double as c_script_dictionary_set_3;
pub(super) use crate::dictionary::get as c_script_dictionary_get;
pub(super) use crate::dictionary::read_int as c_script_dictionary_get_2;
pub(super) use crate::dictionary::read_double as c_script_dictionary_get_3;
pub(super) use crate::dictionary::exists as c_script_dictionary_exists;
pub(super) use crate::dictionary::empty as c_script_dictionary_is_empty;
pub(super) use crate::dictionary::len as c_script_dictionary_get_size;
pub(super) use crate::dictionary::delete as c_script_dictionary_delete;
pub(super) use crate::dictionary::delete_all as c_script_dictionary_delete_all;
pub(super) use crate::dictionary::enumerate as c_script_dictionary_enum_references;
pub(super) use crate::dictionary::release_all as c_script_dictionary_release_all_references;
pub(super) use crate::dictionary::keys as c_script_dictionary_get_keys;
pub(super) use crate::dictionary::index as c_script_dictionary_at;
pub(super) use crate::dictionary::lookup as c_script_dictionary_at_2;
pub(super) use crate::dictionary::set_value as c_script_dict_value_set;
pub(super) use crate::dictionary::release as c_script_dict_value_free_value;
pub(super) use crate::dictionary::copy_value as c_script_dict_value_set_2;
pub(super) use crate::dictionary::get_value as c_script_dict_value_get;
pub(super) use crate::dictionary::get_double as c_script_dict_value_get_2;
pub(super) use crate::dictionary::get_int as c_script_dict_value_get_3;
pub(super) use crate::dictionary::lich_dictionary_new;
pub(super) use crate::dictionary::lich_dictionary_list;
pub(super) use crate::dictionary::lich_dictionary_drop;
unsafe extern "C" {
    #[link_name = "strstr"] pub(super) fn strstr(a0: Ptr, a1: Ptr) -> Ptr;
}
pub(super) use crate::dispatch::script::engine_get_user_data as as_i_script_engine_get_user_data;
pub(super) use crate::dispatch::script::engine_set_user_data as as_i_script_engine_set_user_data;
pub(super) use crate::dispatch::script::engine_set_engine_user_data_cleanup_callback as as_i_script_engine_set_engine_user_data_cleanup_callback;
pub(super) use crate::dispatch::script::engine_get_type_info_by_name as as_i_script_engine_get_type_info_by_name;
pub(super) use crate::dispatch::script::engine_get_type_info_by_decl as as_i_script_engine_get_type_info_by_decl;
pub(super) use crate::dispatch::script::context_set_exception as as_i_script_context_set_exception;
pub(super) use crate::dispatch::script::engine_gc_enum_callback as as_i_script_engine_gc_enum_callback;
pub(super) use crate::dispatch::script::engine_get_type_info_by_id as as_i_script_engine_get_type_info_by_id;
pub(super) use crate::dispatch::script::engine_create_script_object as as_i_script_engine_create_script_object;
pub(super) use crate::dispatch::script::engine_release_script_object as as_i_script_engine_release_script_object;
pub(super) use crate::dispatch::script::engine_add_ref_script_object as as_i_script_engine_add_ref_script_object;
pub(super) use crate::dispatch::script::engine_create_script_object_copy as as_i_script_engine_create_script_object_copy;
pub(super) use crate::dispatch::script::engine_assign_script_object as as_i_script_engine_assign_script_object;
pub(super) use crate::dispatch::script::engine_ref_cast_object_default as as_i_script_engine_ref_cast_object;
pub(super) use crate::dispatch::script::type_info_get_flags as as_i_type_info_get_flags;
pub(super) use crate::dispatch::script::type_info_get_size as as_i_type_info_get_size;
pub(super) use crate::dispatch::script::engine_notify_garbage_collector_of_new_object as as_i_script_engine_notify_garbage_collector_of_new_object;
pub(super) use crate::dispatch::script::context_get_engine as as_i_script_context_get_engine;
pub(super) use crate::dispatch::script::generic_get_engine as as_i_script_generic_get_engine;
pub(super) use crate::dispatch::script::generic_get_address_of_return_location as as_i_script_generic_get_address_of_return_location;
pub(super) use crate::dispatch::script::generic_get_arg_address as as_i_script_generic_get_arg_address;
pub(super) use crate::dispatch::script::generic_get_object as as_i_script_generic_get_object;
pub(super) use crate::dispatch::script::generic_get_address_of_arg as as_i_script_generic_get_address_of_arg;
pub(super) use crate::dispatch::script::generic_get_arg_type_id_default as as_i_script_generic_get_arg_type_id;
pub(super) use crate::dispatch::script::generic_get_arg_q_word as as_i_script_generic_get_arg_q_word;
pub(super) use crate::dispatch::script::generic_get_arg_double as as_i_script_generic_get_arg_double;
pub(super) use crate::dispatch::script::engine_register_object_type as as_i_script_engine_register_object_type;
pub(super) use crate::view::release::virtual_first as c_script_dictionary_c_script_dictionary;

pub(super) const new_s_dictionary_cache: unsafe fn() -> Ptr = crate::view::allocations::new_scalar::<16>;
