//! AngelScript interface calls through a live receiver. The SDK compiler
//! checks each member signature and slot index at build time.
use crate::Ptr;

dispatch! {
    "language";
    // asCFuncdefType
    c_funcdef_type_destroy_internal[44]();

    // asCModule
    c_module_bind_imported_function[37](arg0: u32, arg1: Ptr) -> i32;
    c_module_discard[3]();
    c_module_get_function_by_decl[13](arg0: Ptr) -> Ptr;
    c_module_get_global_var_count[17]() -> u32;
    c_module_get_imported_function_count[33]() -> u32;
    c_module_get_imported_function_source_module[36](arg0: u32) -> Ptr;
    c_module_remove_global_var[23](arg0: u32) -> i32;
    c_module_reset_global_vars[16](arg0: Ptr) -> i32;
    c_module_unbind_all_imported_functions[40]() -> i32;
    c_module_unbind_imported_function[38](arg0: u32) -> i32;

    // asCObjectType
    c_object_type_derives_from[9](arg0: Ptr) -> bool;
    c_object_type_destroy_internal[44]();
    c_object_type_get_method_by_index[23](arg0: u32, arg1: bool) -> Ptr;
    c_object_type_get_method_count[22]() -> u32;
    c_object_type_implements[18](arg0: Ptr) -> bool;

    // asCScriptEngine
    c_script_engine_create_script_object_copy[60](object_ptr: Ptr, type_ptr: Ptr) -> Ptr;
    c_script_engine_add_ref[0]() -> i32;
    c_script_engine_add_ref_script_object[65](arg0: Ptr, arg1: Ptr);
    c_script_engine_assign_script_object[63](arg0: Ptr, arg1: Ptr, arg2: Ptr) -> i32;
    c_script_engine_create_context[58]() -> Ptr;
    c_script_engine_garbage_collect_args[72](arg0: u32, arg1: u32) -> i32;
    c_script_engine_gc_enum_callback[76](arg0: Ptr);
    c_script_engine_get_function_by_id[51](arg0: i32) -> Ptr;
    c_script_engine_get_jit_compiler[9]() -> Ptr;
    c_script_engine_get_type_id_by_decl[52](arg0: Ptr) -> i32;
    c_script_engine_parse_token[71](arg0: Ptr, arg1: u64, arg2: Ptr) -> u32;
    c_script_engine_register_global_function_args[10](arg0: Ptr, arg1: Ptr, arg2: u32, arg3: Ptr) -> i32;
    c_script_engine_release[1]() -> i32;
    c_script_engine_release_script_object[64](arg0: Ptr, arg1: Ptr);
    c_script_engine_request_context[68]() -> Ptr;
    c_script_engine_return_context[69](arg0: Ptr);
    c_script_engine_set_context_callbacks[70](arg0: Ptr, arg1: Ptr, arg2: Ptr) -> i32;
    c_script_engine_set_message_callback[5](arg0: Ptr, arg1: Ptr, arg2: u32) -> i32;
    c_script_engine_shut_down_and_release[2]() -> i32;
    c_script_engine_write_message[7](arg0: Ptr, arg1: i32, arg2: i32, arg3: u32, arg4: Ptr) -> i32;

    // asCScriptFunction
    c_script_function_add_ref[1]() -> i32;
    c_script_function_get_byte_code[34](arg0: Ptr) -> Ptr;
    c_script_function_get_declaration_args[15](arg0: bool, arg1: bool, arg2: bool) -> Ptr;
    c_script_function_get_engine[0]() -> Ptr;
    c_script_function_get_func_type[4]() -> i32;
    c_script_function_get_id[3]() -> i32;
    c_script_function_get_name[13]() -> Ptr;
    c_script_function_get_object_type[11]() -> Ptr;
    c_script_function_get_param_count[22]() -> u32;
    c_script_function_is_final[19]() -> bool;
    c_script_function_is_override[20]() -> bool;
    c_script_function_is_private[17]() -> bool;
    c_script_function_is_protected[18]() -> bool;
    c_script_function_is_read_only[16]() -> bool;
    c_script_function_is_shared[21]() -> bool;
    c_script_function_release[2]() -> i32;

    // asCScriptObject
    c_script_object_release[1]() -> i32;
    c_script_object_add_ref[0]() -> i32;
    c_script_object_copy_from[10](arg0: Ptr) -> i32;
    c_script_object_get_object_type[4]() -> Ptr;

    // asCTypeInfo
    c_type_info_add_ref_internal[42]() -> i32;
    c_type_info_derives_from[9](arg0: Ptr) -> bool;
    c_type_info_destroy_internal[44]();
    c_type_info_get_flags[10]() -> u32;
    c_type_info_get_name[6]() -> Ptr;
    c_type_info_get_parent_type[33]() -> Ptr;
    c_type_info_get_size[11]() -> u32;
    c_type_info_get_sub_type[14](arg0: u32) -> Ptr;
    c_type_info_get_sub_type_count[15]() -> u32;
    c_type_info_implements[18](arg0: Ptr) -> bool;
    c_type_info_release_internal[43]() -> i32;

    // asCTypedefType
    c_typedef_type_destroy_internal[44]();

    // asIBinaryStream
    i_binary_stream_read[0](arg0: Ptr, arg1: u32) -> i32;
    i_binary_stream_write[1](arg0: Ptr, arg1: u32) -> i32;

    // asIJITCompiler
    ijit_compiler_compile_function[0](arg0: Ptr, arg1: Ptr) -> i32;
    ijit_compiler_release_jit_function[1](arg0: Ptr);

    // asIScriptContext
    i_script_context_abort[6]() -> i32;
    i_script_context_execute[5]() -> i32;
    i_script_context_get_engine[2]() -> Ptr;
    i_script_context_get_exception_function[34]() -> Ptr;
    i_script_context_get_exception_line_number_args[33](arg0: Ptr, arg1: Ptr) -> i32;
    i_script_context_get_exception_string[35]() -> Ptr;
    i_script_context_pop_state[10]() -> i32;
    i_script_context_prepare[3](arg0: Ptr) -> i32;
    i_script_context_push_state[9]() -> i32;
    i_script_context_release[1]() -> i32;
    i_script_context_set_arg_var_type[21](arg0: u32, arg1: Ptr, arg2: i32) -> i32;
    i_script_context_set_exception[32](arg0: Ptr) -> i32;
    i_script_context_set_object[12](arg0: Ptr) -> i32;

    // asIScriptEngine
    i_script_engine_add_ref_script_object[65](arg0: Ptr, arg1: Ptr);

    // asIScriptFunction
    i_script_function_release[2]() -> i32;
    i_script_function_add_ref[1]() -> i32;
    i_script_function_get_declaration_args[15](arg0: bool, arg1: bool, arg2: bool) -> Ptr;
    i_script_function_get_id[3]() -> i32;
    i_script_function_get_object_type[11]() -> Ptr;
    i_script_function_get_script_section_name[7]() -> Ptr;

    // asIStringFactory
    i_string_factory_get_raw_string_data[2](arg0: Ptr, arg1: Ptr, arg2: Ptr) -> i32;
    i_string_factory_get_string_constant[0](arg0: Ptr, arg1: u32) -> Ptr;
    i_string_factory_release_string_constant[1](arg0: Ptr) -> i32;

    // asITypeInfo
    i_type_info_derives_from[9](arg0: Ptr) -> bool;
    i_type_info_get_flags[10]() -> u32;
    i_type_info_get_type_id[12]() -> i32;
    i_type_info_implements[18](arg0: Ptr) -> bool;

    // asSListPatternNode
    s_list_pattern_node_duplicate[2]() -> Ptr;
}

// Spell out the defaults used by the compiler at abbreviated call sites.
#[inline]
pub(crate) unsafe fn c_script_function_get_declaration(this: Ptr) -> Ptr {
    unsafe { c_script_function_get_declaration_args(this, true, false, false) }
}

#[inline]
pub(crate) unsafe fn i_script_function_get_declaration(this: Ptr) -> Ptr {
    unsafe { i_script_function_get_declaration_args(this, true, false, false) }
}

#[inline]
pub(crate) unsafe fn c_script_engine_garbage_collect(this: Ptr) -> i32 {
    unsafe { c_script_engine_garbage_collect_args(this, 1, 1) }
}

#[inline]
pub(crate) unsafe fn i_script_context_get_exception_line_number(this: Ptr) -> i32 {
    unsafe { i_script_context_get_exception_line_number_args(this, crate::NULL, crate::NULL) }
}

#[inline]
pub(crate) unsafe fn c_script_engine_register_global_function(
    this: Ptr,
    arg0: Ptr,
    arg1: Ptr,
    arg2: u32,
) -> i32 {
    unsafe { c_script_engine_register_global_function_args(this, arg0, arg1, arg2, crate::NULL) }
}
