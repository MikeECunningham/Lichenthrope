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
unsafe extern "C" {
    #[link_name = "asGetActiveContext"] pub(super) fn as_get_active_context() -> Ptr;
    #[link_name = "asAllocMem"] pub(super) fn as_alloc_mem(a0: u64) -> Ptr;
    #[link_name = "lich_dictionary_new"] pub(super) fn lich_dictionary_new(a0: Ptr);
    #[link_name = "lich_dictionary_list"] pub(super) fn lich_dictionary_list(a0: Ptr, a1: Ptr);
    #[link_name = "lich_dictionary_drop"] pub(super) fn lich_dictionary_drop(a0: Ptr);
    #[link_name = "asAtomicInc"] pub(super) fn as_atomic_inc(a0: Ptr) -> i32;
    #[link_name = "asAtomicDec"] pub(super) fn as_atomic_dec(a0: Ptr) -> i32;
    #[link_name = "asFreeMem"] pub(super) fn as_free_mem(a0: Ptr);
    #[link_name = "_ZN17CScriptDictionaryaSERKS_"] pub(super) fn c_script_dictionary_assign(object: Ptr, a0: Ptr) -> Ptr;
    #[link_name = "_ZN17CScriptDictionary3SetERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPvi"] pub(super) fn c_script_dictionary_set(object: Ptr, a0: Ptr, a1: Ptr, a2: i32);
    #[link_name = "_ZN17CScriptDictionary3SetERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKl"] pub(super) fn c_script_dictionary_set_2(object: Ptr, a0: Ptr, a1: Ptr);
    #[link_name = "_ZN17CScriptDictionary3SetERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKd"] pub(super) fn c_script_dictionary_set_3(object: Ptr, a0: Ptr, a1: Ptr);
    #[link_name = "_ZNK17CScriptDictionary3GetERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPvi"] pub(super) fn c_script_dictionary_get(object: Ptr, a0: Ptr, a1: Ptr, a2: i32) -> bool;
    #[link_name = "_ZNK17CScriptDictionary3GetERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERl"] pub(super) fn c_script_dictionary_get_2(object: Ptr, a0: Ptr, a1: Ptr) -> bool;
    #[link_name = "_ZNK17CScriptDictionary3GetERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERd"] pub(super) fn c_script_dictionary_get_3(object: Ptr, a0: Ptr, a1: Ptr) -> bool;
    #[link_name = "_ZNK17CScriptDictionary6ExistsERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"] pub(super) fn c_script_dictionary_exists(object: Ptr, a0: Ptr) -> bool;
    #[link_name = "_ZNK17CScriptDictionary7IsEmptyEv"] pub(super) fn c_script_dictionary_is_empty(object: Ptr) -> bool;
    #[link_name = "_ZNK17CScriptDictionary7GetSizeEv"] pub(super) fn c_script_dictionary_get_size(object: Ptr) -> u32;
    #[link_name = "_ZN17CScriptDictionary6DeleteERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"] pub(super) fn c_script_dictionary_delete(object: Ptr, a0: Ptr) -> bool;
    #[link_name = "_ZN17CScriptDictionary9DeleteAllEv"] pub(super) fn c_script_dictionary_delete_all(object: Ptr);
    #[link_name = "_ZN17CScriptDictionary14EnumReferencesEP15asIScriptEngine"] pub(super) fn c_script_dictionary_enum_references(object: Ptr, a0: Ptr);
    #[link_name = "_ZN17CScriptDictionary20ReleaseAllReferencesEP15asIScriptEngine"] pub(super) fn c_script_dictionary_release_all_references(object: Ptr, a0: Ptr);
    #[link_name = "_ZNK17CScriptDictionary7GetKeysEv"] pub(super) fn c_script_dictionary_get_keys(object: Ptr) -> Ptr;
    #[link_name = "_ZN17CScriptDictionaryixERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"] pub(super) fn c_script_dictionary_at(object: Ptr, a0: Ptr) -> Ptr;
    #[link_name = "_ZNK17CScriptDictionaryixERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"] pub(super) fn c_script_dictionary_at_2(object: Ptr, a0: Ptr) -> Ptr;
    #[link_name = "_ZN16CScriptDictValue3SetEP15asIScriptEnginePvi"] pub(super) fn c_script_dict_value_set(object: Ptr, a0: Ptr, a1: Ptr, a2: i32);
    #[link_name = "_ZN16CScriptDictValue9FreeValueEP15asIScriptEngine"] pub(super) fn c_script_dict_value_free_value(object: Ptr, a0: Ptr);
    #[link_name = "_ZN16CScriptDictValue3SetEP15asIScriptEngineRS_"] pub(super) fn c_script_dict_value_set_2(object: Ptr, a0: Ptr, a1: Ptr);
    #[link_name = "_ZNK16CScriptDictValue3GetEP15asIScriptEnginePvi"] pub(super) fn c_script_dict_value_get(object: Ptr, a0: Ptr, a1: Ptr, a2: i32) -> bool;
    #[link_name = "_ZNK16CScriptDictValue3GetEP15asIScriptEngineRd"] pub(super) fn c_script_dict_value_get_2(object: Ptr, a0: Ptr, a1: Ptr) -> bool;
    #[link_name = "_ZNK16CScriptDictValue3GetEP15asIScriptEngineRl"] pub(super) fn c_script_dict_value_get_3(object: Ptr, a0: Ptr, a1: Ptr) -> bool;
    #[link_name = "asGetLibraryOptions"] pub(super) fn as_get_library_options() -> Ptr;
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
