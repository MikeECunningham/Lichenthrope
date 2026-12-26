//! The compiler engine embeds its registration trees, callback lists,
//! runtime descriptors and collector. Construct in SDK declaration order
//! and keep every field alive until the last cleanup callback returns.
use super::*;
use crate::array::{Array, Record};
use crate::as_objecttype::lifetime as object;
use crate::map::{Map, Qualified};

const SHARED_SCRIPT_TYPES: usize = 4240;
unsafe extern "C" {
    #[link_name = "_ZN19asCGarbageCollectorC1Ev"]
    fn init_collector(gc: Ptr);
    #[link_name = "_ZN19asCGarbageCollectorD1Ev"]
    fn drop_collector(gc: Ptr);
}

unsafe fn init_message(message: Ptr) {
    unsafe {
        message.add(PRE_MESSAGE_T_IS_SET).write(0);
        as_string::init(message.add(PRE_MESSAGE_T_MESSAGE));
        as_string::init(message.add(PRE_MESSAGE_T_SCRIPTNAME));
    }
}

unsafe fn drop_message(message: Ptr) {
    unsafe {
        as_string::destroy(message.add(PRE_MESSAGE_T_SCRIPTNAME));
        as_string::destroy(message.add(PRE_MESSAGE_T_MESSAGE));
    }
}
pub(crate) const METHODS: [*const (); 87] = [
    as_c_script_engine_add_ref as *const (),
    as_c_script_engine_release as *const (),
    as_c_script_engine_shut_down_and_release as *const (),
    as_c_script_engine_set_engine_property as *const (),
    as_c_script_engine_get_engine_property as *const (),
    as_c_script_engine_set_message_callback as *const (),
    as_c_script_engine_clear_message_callback as *const (),
    as_c_script_engine_write_message as *const (),
    as_c_script_engine_set_jit_compiler as *const (),
    as_c_script_engine_get_jit_compiler as *const (),
    as_c_script_engine_register_global_function as *const (),
    as_c_script_engine_get_global_function_count as *const (),
    as_c_script_engine_get_global_function_by_index as *const (),
    as_c_script_engine_get_global_function_by_decl as *const (),
    as_c_script_engine_register_global_property as *const (),
    as_c_script_engine_get_global_property_count as *const (),
    as_c_script_engine_get_global_property_by_index as *const (),
    as_c_script_engine_get_global_property_index_by_name as *const (),
    as_c_script_engine_get_global_property_index_by_decl as *const (),
    as_c_script_engine_register_object_type as *const (),
    as_c_script_engine_register_object_property as *const (),
    as_c_script_engine_register_object_method as *const (),
    as_c_script_engine_register_object_behaviour as *const (),
    as_c_script_engine_register_interface as *const (),
    as_c_script_engine_register_interface_method as *const (),
    as_c_script_engine_get_object_type_count as *const (),
    as_c_script_engine_get_object_type_by_index as *const (),
    as_c_script_engine_register_string_factory as *const (),
    as_c_script_engine_get_string_factory_return_type_id as *const (),
    as_c_script_engine_register_default_array_type as *const (),
    as_c_script_engine_get_default_array_type_id as *const (),
    as_c_script_engine_register_enum as *const (),
    as_c_script_engine_register_enum_value as *const (),
    as_c_script_engine_get_enum_count as *const (),
    as_c_script_engine_get_enum_by_index as *const (),
    as_c_script_engine_register_funcdef as *const (),
    as_c_script_engine_get_funcdef_count as *const (),
    as_c_script_engine_get_funcdef_by_index as *const (),
    as_c_script_engine_register_typedef as *const (),
    as_c_script_engine_get_typedef_count as *const (),
    as_c_script_engine_get_typedef_by_index as *const (),
    as_c_script_engine_begin_config_group as *const (),
    as_c_script_engine_end_config_group as *const (),
    as_c_script_engine_remove_config_group as *const (),
    as_c_script_engine_set_default_access_mask as *const (),
    as_c_script_engine_set_default_namespace as *const (),
    as_c_script_engine_get_default_namespace as *const (),
    as_c_script_engine_get_module as *const (),
    as_c_script_engine_discard_module as *const (),
    as_c_script_engine_get_module_count as *const (),
    as_c_script_engine_get_module_by_index as *const (),
    as_c_script_engine_get_function_by_id as *const (),
    as_c_script_engine_get_type_id_by_decl as *const (),
    as_c_script_engine_get_type_declaration as *const (),
    as_c_script_engine_get_size_of_primitive_type as *const (),
    as_c_script_engine_get_type_info_by_id as *const (),
    as_c_script_engine_get_type_info_by_name as *const (),
    as_c_script_engine_get_type_info_by_decl as *const (),
    as_c_script_engine_create_context as *const (),
    crate::behavior::create as *const (),
    crate::behavior::create_copy as *const (),
    as_c_script_engine_create_uninitialized_script_object as *const (),
    as_c_script_engine_create_delegate as *const (),
    as_c_script_engine_assign_script_object as *const (),
    as_c_script_engine_release_script_object as *const (),
    as_c_script_engine_add_ref_script_object as *const (),
    as_c_script_engine_ref_cast_object as *const (),
    as_c_script_engine_get_weak_ref_flag_of_script_object as *const (),
    as_c_script_engine_request_context as *const (),
    as_c_script_engine_return_context as *const (),
    as_c_script_engine_set_context_callbacks as *const (),
    as_c_script_engine_parse_token as *const (),
    as_c_script_engine_garbage_collect as *const (),
    as_c_script_engine_get_gc_statistics as *const (),
    as_c_script_engine_notify_garbage_collector_of_new_object as *const (),
    as_c_script_engine_get_object_in_gc as *const (),
    as_c_script_engine_gc_enum_callback as *const (),
    as_c_script_engine_set_user_data as *const (),
    as_c_script_engine_get_user_data as *const (),
    as_c_script_engine_set_engine_user_data_cleanup_callback as *const (),
    as_c_script_engine_set_module_user_data_cleanup_callback as *const (),
    as_c_script_engine_set_context_user_data_cleanup_callback as *const (),
    as_c_script_engine_set_function_user_data_cleanup_callback as *const (),
    as_c_script_engine_set_type_info_user_data_cleanup_callback as *const (),
    as_c_script_engine_set_script_object_user_data_cleanup_callback as *const (),
    drop_members as *const (),
    delete as *const (),
];
crate::class::derived_class!("15asCScriptEngine","15asIScriptEngine"; @table 87, METHODS);
#[unsafe(export_name = "_ZN15asCScriptEngineC1Ev")]
pub(crate) unsafe extern "C" fn new(this: Ptr) {
    unsafe {
        crate::binding::init_engine(this);
        this.cast::<*const ()>().write(VIRTUALS);
        as_memory::init(this.add(AS_C_SCRIPT_ENGINE_MEMORY_MGR));
        object::new(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS));
        object::new(this.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES));
        array::init(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS));
        symbols::init(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS));
        symbols::init(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES));
        as_datatype::init(this.add(AS_C_SCRIPT_ENGINE_STRING_TYPE));
        Map::<Qualified, Ptr>::init(this.add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES));
        array::init(this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES));
        array::init(this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES));
        array::init(this.add(AS_C_SCRIPT_ENGINE_LIST_PATTERN_TYPES));
        array::init(this.add(AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES));
        array::init(this.add(AS_C_SCRIPT_ENGINE_FREE_GLOBAL_PROPERTY_IDS));
        Map::<Ptr, Ptr>::init(this.add(AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP));
        array::init(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_SIGNATURE_IDS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES));
        array::init(this.add(AS_C_SCRIPT_ENGINE_DISCARDED_MODULES));
        as_tokenizer::init(this.add(AS_C_SCRIPT_ENGINE_TOK));
        array::init(this.add(SHARED_SCRIPT_TYPES));
        array::init(this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES));
        array::init(this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES));
        Map::<i32, Ptr>::init(this.add(AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO));
        init_collector(this.add(AS_C_SCRIPT_ENGINE_GC));
        as_configgroup::construct_as_c_config_group(this.add(AS_C_SCRIPT_ENGINE_DEFAULT_GROUP));
        array::init(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS));
        callable::init(this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC));
        init_message(this.add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE));
        array::init(this.add(AS_C_SCRIPT_ENGINE_NAME_SPACES));
        array::init(this.add(AS_C_SCRIPT_ENGINE_USER_DATA));
        array::init(this.add(AS_C_SCRIPT_ENGINE_CLEAN_ENGINE_FUNCS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_CLEAN_CONTEXT_FUNCS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS));
        array::init(this.add(AS_C_SCRIPT_ENGINE_CLEAN_SCRIPT_OBJECT_FUNCS));
        as_thread::rw_init(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        initialize_as_c_script_engine_as_c_script_engine(this);
    }
}
#[unsafe(export_name = "_ZN15asCScriptEngineC2Ev")]
unsafe extern "C" fn new_base(this: Ptr) {
    unsafe { new(this) }
}
#[unsafe(export_name = "_ZN15asCScriptEngineD1Ev")]
pub(crate) unsafe extern "C" fn drop_members(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        destroy_as_c_script_engine_as_c_script_engine(this);
        as_thread::rw_destroy(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        Array::<Record<16>>::destroy(this.add(AS_C_SCRIPT_ENGINE_CLEAN_SCRIPT_OBJECT_FUNCS));
        Array::<Record<16>>::destroy(this.add(AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS));
        Array::<Record<16>>::destroy(this.add(AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS));
        Array::<Record<16>>::destroy(this.add(AS_C_SCRIPT_ENGINE_CLEAN_CONTEXT_FUNCS));
        Array::<Record<16>>::destroy(this.add(AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS));
        Array::<Record<16>>::destroy(this.add(AS_C_SCRIPT_ENGINE_CLEAN_ENGINE_FUNCS));
        Array::<u64>::destroy(this.add(AS_C_SCRIPT_ENGINE_USER_DATA));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_NAME_SPACES));
        drop_message(this.add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE));
        callable::dispose(this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS));
        as_configgroup::dispose_as_c_config_group(this.add(AS_C_SCRIPT_ENGINE_DEFAULT_GROUP));
        drop_collector(this.add(AS_C_SCRIPT_ENGINE_GC));
        Map::<i32, Ptr>::dispose(this.add(AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES));
        Array::<Ptr>::destroy(this.add(SHARED_SCRIPT_TYPES));
        as_tokenizer::destroy(this.add(AS_C_SCRIPT_ENGINE_TOK));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_DISCARDED_MODULES));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES));
        Array::<i32>::destroy(this.add(AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_SIGNATURE_IDS));
        Array::<i32>::destroy(this.add(AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS));
        Map::<Ptr, Ptr>::dispose(this.add(AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP));
        Array::<i32>::destroy(this.add(AS_C_SCRIPT_ENGINE_FREE_GLOBAL_PROPERTY_IDS));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_LIST_PATTERN_TYPES));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES));
        Map::<Qualified, Ptr>::dispose(this.add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES));
        as_datatype::destroy(this.add(AS_C_SCRIPT_ENGINE_STRING_TYPE));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS));
        symbols::dispose(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS));
        symbols::dispose(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS));
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES));
        object::drop_members(this.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS));
        object::drop_members(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS));
        as_memory::destroy(this.add(AS_C_SCRIPT_ENGINE_MEMORY_MGR));
        crate::binding::drop_engine(this);
    }
}
#[unsafe(export_name = "_ZN15asCScriptEngineD2Ev")]
unsafe extern "C" fn drop_base(this: Ptr) {
    unsafe { drop_members(this) }
}
#[unsafe(export_name = "_ZN15asCScriptEngineD0Ev")]
unsafe extern "C" fn delete(this: Ptr) {
    unsafe {
        drop_members(this);
        crate::interfaces::delete(this, crate::binding::ENGINE_ALLOCATION as usize);
    }
}
