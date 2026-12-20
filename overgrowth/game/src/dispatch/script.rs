//! Calls on AngelScript interfaces. Handle identity and virtual overrides
//! are supplied by the running VM. The small adapters below spell out the
//! optional arguments that are omitted at individual call sites.
// The arity is part of the VM ABI, including optional out parameters.
#![allow(clippy::too_many_arguments)]
use crate::Ptr;

// SetLineCallback takes an asSFuncPtr by value. Its union contains unused
// bytes and padding, which need not be initialized by the caller.
#[repr(C, align(8))]
pub(crate) struct Callback([std::mem::MaybeUninit<u8>; 40]);

dispatch! {
    "script";
    context_clear_line_callback[39]();
    context_execute[5]() -> i32;
    context_get_address_of_var[47](var_index: u32, stack_level: u32) -> Ptr;
    context_get_callstack_size[40]() -> u32;
    context_get_engine[2]() -> Ptr;
    context_get_exception_function[34]() -> Ptr;
    context_get_exception_line_number[33](column: Ptr, section_name: Ptr) -> i32;
    context_get_exception_string[35]() -> Ptr;
    context_get_function[41](stack_level: u32) -> Ptr;
    context_get_line_number[42](stack_level: u32, column: Ptr, section_name: Ptr) -> i32;
    context_get_return_address[29]() -> Ptr;
    context_get_return_byte[23]() -> u8;
    context_get_return_d_word[25]() -> u32;
    context_get_return_double[28]() -> f64;
    context_get_return_float[27]() -> f32;
    context_get_return_object[30]() -> Ptr;
    context_get_state[8]() -> u32;
    context_get_user_data[53](kind: u64) -> Ptr;
    context_get_var_count[43](stack_level: u32) -> i32;
    context_get_var_name[44](var_index: u32, stack_level: u32) -> Ptr;
    context_get_var_type_id[46](var_index: u32, stack_level: u32) -> i32;
    context_pop_state[10]() -> i32;
    context_prepare[3](func: Ptr) -> i32;
    context_push_state[9]() -> i32;
    context_release[1]() -> i32;
    context_set_arg_address[19](arg: u32, addr: Ptr) -> i32;
    context_set_arg_byte[13](arg: u32, value: u8) -> i32;
    context_set_arg_d_word[15](arg: u32, value: u32) -> i32;
    context_set_arg_double[18](arg: u32, value: f64) -> i32;
    context_set_arg_float[17](arg: u32, value: f32) -> i32;
    context_set_arg_object[20](arg: u32, obj: Ptr) -> i32;
    context_set_exception[32](string: Ptr) -> i32;
    context_set_line_callback_value[38](callback: Callback, obj: Ptr, call_conv: i32) -> i32;
    context_set_user_data[52](data: Ptr, kind: u64) -> Ptr;
    context_suspend[7]() -> i32;
    engine_add_ref_script_object[65](obj: Ptr, kind: Ptr);
    engine_assign_script_object[63](dst_obj: Ptr, src_obj: Ptr, kind: Ptr) -> i32;
    engine_create_context[58]() -> Ptr;
    engine_create_script_object[59](kind: Ptr) -> Ptr;
    engine_create_script_object_copy[60](obj: Ptr, kind: Ptr) -> Ptr;
    engine_create_uninitialized_script_object[61](kind: Ptr) -> Ptr;
    engine_gc_enum_callback[76](reference: Ptr);
    engine_get_global_property_by_index[16](index: u32, name: Ptr, name_space: Ptr, type_id: Ptr, is_const: Ptr, config_group: Ptr, pointer: Ptr, access_mask: Ptr) -> i32;
    engine_get_global_property_count[15]() -> u32;
    engine_get_global_property_index_by_name[17](name: Ptr) -> i32;
    engine_get_module[47](module: Ptr, flag: u32) -> Ptr;
    engine_get_size_of_primitive_type[54](type_id: i32) -> i32;
    engine_get_type_declaration[53](type_id: i32, include_namespace: bool) -> Ptr;
    engine_get_type_id_by_decl[52](decl: Ptr) -> i32;
    engine_get_type_info_by_decl[57](decl: Ptr) -> Ptr;
    engine_get_type_info_by_id[55](type_id: i32) -> Ptr;
    engine_get_type_info_by_name[56](name: Ptr) -> Ptr;
    engine_get_user_data[78](kind: u64) -> Ptr;
    engine_notify_garbage_collector_of_new_object[74](obj: Ptr, kind: Ptr) -> i32;
    engine_ref_cast_object[66](obj: Ptr, from_type: Ptr, to_type: Ptr, new_ptr: Ptr, use_only_implicit_cast: bool) -> i32;
    engine_register_enum[31](kind: Ptr) -> i32;
    engine_register_enum_value[32](kind: Ptr, name: Ptr, value: i32) -> i32;
    engine_register_funcdef[35](decl: Ptr) -> i32;
    engine_register_global_function[10](declaration: Ptr, func_pointer: Ptr, call_conv: u32, auxiliary: Ptr) -> i32;
    engine_register_global_property[14](declaration: Ptr, pointer: Ptr) -> i32;
    engine_register_interface[23](name: Ptr) -> i32;
    engine_register_object_behaviour[22](obj: Ptr, behaviour: u32, declaration: Ptr, func_pointer: Ptr, call_conv: u32, auxiliary: Ptr, composite_offset: i32, is_composite_indirect: bool) -> i32;
    engine_register_object_method[21](obj: Ptr, declaration: Ptr, func_pointer: Ptr, call_conv: u32, auxiliary: Ptr, composite_offset: i32, is_composite_indirect: bool) -> i32;
    engine_register_object_property[20](obj: Ptr, declaration: Ptr, byte_offset: i32, composite_offset: i32, is_composite_indirect: bool) -> i32;
    engine_register_object_type[19](obj: Ptr, byte_size: i32, flags: u32) -> i32;
    engine_release_script_object[64](obj: Ptr, kind: Ptr);
    engine_set_engine_property[3](property: u32, value: u64) -> i32;
    engine_set_engine_user_data_cleanup_callback[79](callback: Ptr, kind: u64);
    engine_set_message_callback[5](callback: Ptr, obj: Ptr, call_conv: u32) -> i32;
    engine_set_user_data[77](data: Ptr, kind: u64) -> Ptr;
    engine_shut_down_and_release[2]() -> i32;
    function_add_ref[1]() -> i32;
    function_get_declaration[15](include_object_name: bool, include_namespace: bool, include_param_names: bool) -> Ptr;
    function_get_engine[0]() -> Ptr;
    function_get_module[6]() -> Ptr;
    function_get_module_name[5]() -> Ptr;
    function_get_name[13]() -> Ptr;
    function_get_script_section_name[7]() -> Ptr;
    generic_get_address_of_arg[15](arg: u32) -> Ptr;
    generic_get_address_of_return_location[25]() -> Ptr;
    generic_get_arg_address[13](arg: u32) -> Ptr;
    generic_get_arg_byte[7](arg: u32) -> u8;
    generic_get_arg_double[12](arg: u32) -> f64;
    generic_get_arg_object[14](arg: u32) -> Ptr;
    generic_get_arg_q_word[10](arg: u32) -> u64;
    generic_get_arg_type_id[6](arg: u32, flags: Ptr) -> i32;
    generic_get_engine[0]() -> Ptr;
    generic_get_object[3]() -> Ptr;
    generic_set_return_address[23](addr: Ptr) -> i32;
    generic_set_return_object[24](obj: Ptr) -> i32;
    module_add_script_section[4](name: Ptr, code: Ptr, code_length: u64, line_offset: i32) -> i32;
    module_build[5]() -> i32;
    module_discard[3]();
    module_get_address_of_global_var[22](index: u32) -> Ptr;
    module_get_engine[0]() -> Ptr;
    module_get_function_by_decl[13](decl: Ptr) -> Ptr;
    module_get_global_var[21](index: u32, name: Ptr, name_space: Ptr, type_id: Ptr, is_const: Ptr) -> i32;
    module_get_global_var_count[17]() -> u32;
    module_get_global_var_index_by_name[18](name: Ptr) -> i32;
    module_get_type_id_by_decl[26](decl: Ptr) -> i32;
    module_get_type_info_by_name[27](name: Ptr) -> Ptr;
    module_load_byte_code[42](input: Ptr, was_debug_info_stripped: Ptr) -> i32;
    module_reset_global_vars[16](ctx: Ptr) -> i32;
    module_save_byte_code[41](out: Ptr, strip_debug_info: bool) -> i32;
    module_set_default_namespace[9](name_space: Ptr) -> i32;
    object_add_ref[0]() -> i32;
    object_copy_from[10](other: Ptr) -> i32;
    object_get_address_of_property[8](prop: u32) -> Ptr;
    object_get_object_type[4]() -> Ptr;
    object_get_property_count[5]() -> u32;
    object_get_property_name[7](prop: u32) -> Ptr;
    object_get_property_type_id[6](prop: u32) -> i32;
    object_get_type_id[3]() -> i32;
    object_release[1]() -> i32;
    type_info_derives_from[9](parent: Ptr) -> bool;
    type_info_get_engine[0]() -> Ptr;
    type_info_get_flags[10]() -> u32;
    type_info_implements[18](interface: Ptr) -> bool;
    type_info_get_name[6]() -> Ptr;
    type_info_get_namespace[7]() -> Ptr;
    type_info_get_property[27](index: u32, name: Ptr, type_id: Ptr, is_private: Ptr, is_protected: Ptr, offset: Ptr, is_reference: Ptr, access_mask: Ptr, composite_offset: Ptr, is_composite_indirect: Ptr) -> i32;
    type_info_get_property_count[26]() -> u32;
    type_info_get_size[11]() -> u32;
    type_info_get_sub_type_id[13](sub_type_index: u32) -> i32;
    type_info_get_type_id[12]() -> i32;
    context_abort[6]() -> i32;
    context_set_object[12](obj: Ptr) -> i32;
    context_get_address_of_return_value[31]() -> Ptr;
    engine_get_engine_property[4](property: u32) -> u64;
    engine_set_type_info_cleanup[83](callback: Ptr, key: u64);
    engine_request_context[68]() -> Ptr;
    engine_return_context[69](ctx: Ptr);
    engine_register_default_array_type[29](decl: Ptr) -> i32;
    engine_write_message[7](section: Ptr, row: i32, col: i32, kind: u32, message: Ptr) -> i32;
    generic_get_arg_d_word[9](arg: u32) -> u32;
    generic_set_return_byte[17](value: u8) -> i32;
    generic_set_return_d_word[19](value: u32) -> i32;
    function_get_return_type_id[24](flags: Ptr) -> i32;
    function_get_param[23](index: u32, id: Ptr, flags: Ptr, name: Ptr, default_arg: Ptr) -> i32;
    function_get_param_count[22]() -> u32;
    function_is_read_only[16]() -> bool;
    type_info_add_ref[4]() -> i32;
    type_info_release[5]() -> i32;
    type_info_get_sub_type[14](index: u32) -> Ptr;
    type_info_get_method_by_index[23](index: u32, get_virtual: bool) -> Ptr;
    type_info_get_method_count[22]() -> u32;
    type_info_get_factory_by_index[20](index: u32) -> Ptr;
    type_info_get_factory_count[19]() -> u32;
    type_info_get_behaviour_by_index[30](index: u32, behaviour: Ptr) -> Ptr;
    type_info_get_behaviour_count[29]() -> u32;
    type_info_get_user_data[39](key: u64) -> Ptr;
    type_info_set_user_data[38](data: Ptr, key: u64) -> Ptr;
    engine_register_string_factory[27](data_type: Ptr, factory: Ptr) -> i32;
    generic_get_arg_float[11](arg: u32) -> f32;
    generic_set_return_q_word[20](value: u64) -> i32;
    generic_set_return_double[22](value: f64) -> i32;
    function_release[2]() -> i32;
    function_get_func_type[4]() -> u32;
    function_get_access_mask[9]() -> u32;
    function_get_namespace[14]() -> Ptr;
    module_compile_function[6](section: Ptr, code: Ptr, offset: i32, flags: u32, out: Ptr) -> i32;
    engine_get_string_factory_return_type_id[28](flags: Ptr) -> i32;
    engine_get_default_array_type_id[30]() -> i32;
    engine_get_typedef_count[39]() -> u32;
    engine_get_typedef_by_index[40](index: u32) -> Ptr;
    engine_get_enum_count[33]() -> u32;
    engine_get_enum_by_index[34](index: u32) -> Ptr;
    engine_get_funcdef_count[36]() -> u32;
    engine_get_funcdef_by_index[37](index: u32) -> Ptr;
    engine_get_object_type_count[25]() -> u32;
    engine_get_object_type_by_index[26](index: u32) -> Ptr;
    engine_get_global_function_count[11]() -> u32;
    engine_get_global_function_by_index[12](index: u32) -> Ptr;
    engine_set_default_access_mask[44](mask: u32) -> u32;
    engine_set_default_namespace[45](ns: Ptr) -> i32;
    engine_parse_token[71](string: Ptr, length: u64, token: Ptr) -> u32;
    engine_register_typedef[38](ty: Ptr, decl: Ptr) -> i32;
    engine_register_interface_method[24](intf: Ptr, decl: Ptr) -> i32;
    type_info_get_funcdef_signature[37]() -> Ptr;
    type_info_get_access_mask[2]() -> u32;
    type_info_get_property_declaration[28](index: u32, namespace: bool) -> Ptr;
    type_info_get_typedef_type_id[36]() -> i32;
    type_info_get_enum_value_by_index[35](index: u32, value: Ptr) -> Ptr;
    type_info_get_enum_value_count[34]() -> u32;
    engine_add_ref[0]() -> i32;
    engine_release[1]() -> i32;
    engine_get_gc_statistics[73](size: Ptr, destroyed: Ptr, detected: Ptr, new_objects: Ptr, new_destroyed: Ptr);
    function_get_object_type[11]() -> Ptr;
    function_get_var_count[30]() -> u32;
    function_get_var_decl[32](index: u32, namespace: bool) -> Ptr;
    function_find_next_line_with_code[33](line: i32) -> i32;
    context_get_this_pointer[50](level: u32) -> Ptr;
    context_get_this_type_id[49](level: u32) -> i32;
    context_is_var_in_scope[48](index: u32, level: u32) -> bool;
    module_get_global_var_declaration[20](index: u32, namespace: bool) -> Ptr;
}

#[inline]
pub(crate) unsafe fn context_get_exception_line_number_default(object: Ptr) -> i32 {
    unsafe { context_get_exception_line_number(object, crate::NULL, crate::NULL) }
}

#[inline]
pub(crate) unsafe fn context_get_function_default(object: Ptr) -> Ptr {
    unsafe { context_get_function(object, 0) }
}

#[inline]
pub(crate) unsafe fn context_get_user_data_default(object: Ptr) -> Ptr {
    unsafe { context_get_user_data(object, 0) }
}

#[inline]
pub(crate) unsafe fn context_set_line_callback(object: Ptr, a0: Ptr, a1: Ptr, a2: i32) -> i32 {
    unsafe { context_set_line_callback_value(object, a0.cast::<Callback>().read(), a1, a2) }
}

#[inline]
pub(crate) unsafe fn engine_get_global_property_by_index_default(
    object: Ptr,
    a0: u32,
    a1: Ptr,
    a2: Ptr,
    a3: Ptr,
    a4: Ptr,
    a5: Ptr,
    a6: Ptr,
) -> i32 {
    unsafe { engine_get_global_property_by_index(object, a0, a1, a2, a3, a4, a5, a6, crate::NULL) }
}

#[inline]
pub(crate) unsafe fn engine_ref_cast_object_default(
    object: Ptr,
    a0: Ptr,
    a1: Ptr,
    a2: Ptr,
    a3: Ptr,
) -> i32 {
    unsafe { engine_ref_cast_object(object, a0, a1, a2, a3, false) }
}

#[inline]
pub(crate) unsafe fn engine_register_global_function_default(
    object: Ptr,
    a0: Ptr,
    a1: Ptr,
    a2: u32,
) -> i32 {
    unsafe { engine_register_global_function(object, a0, a1, a2, crate::NULL) }
}

#[inline]
pub(crate) unsafe fn engine_register_object_behaviour_default(
    object: Ptr,
    a0: Ptr,
    a1: u32,
    a2: Ptr,
    a3: Ptr,
    a4: u32,
) -> i32 {
    unsafe { engine_register_object_behaviour(object, a0, a1, a2, a3, a4, crate::NULL, 0, false) }
}

#[inline]
pub(crate) unsafe fn engine_register_object_method_default(
    object: Ptr,
    a0: Ptr,
    a1: Ptr,
    a2: Ptr,
    a3: u32,
) -> i32 {
    unsafe { engine_register_object_method(object, a0, a1, a2, a3, crate::NULL, 0, false) }
}

#[inline]
pub(crate) unsafe fn engine_register_object_property_default(
    object: Ptr,
    a0: Ptr,
    a1: Ptr,
    a2: i32,
) -> i32 {
    unsafe { engine_register_object_property(object, a0, a1, a2, 0, false) }
}

#[inline]
pub(crate) unsafe fn function_get_declaration_default(object: Ptr) -> Ptr {
    unsafe { function_get_declaration(object, true, false, false) }
}

#[inline]
pub(crate) unsafe fn generic_get_arg_type_id_default(object: Ptr, a0: u32) -> i32 {
    unsafe { generic_get_arg_type_id(object, a0, crate::NULL) }
}

#[inline]
pub(crate) unsafe fn module_add_script_section_default(
    object: Ptr,
    a0: Ptr,
    a1: Ptr,
    a2: u64,
) -> i32 {
    unsafe { module_add_script_section(object, a0, a1, a2, 0) }
}

#[inline]
pub(crate) unsafe fn module_get_global_var_default(
    object: Ptr,
    a0: u32,
    a1: Ptr,
    a2: Ptr,
    a3: Ptr,
) -> i32 {
    unsafe { module_get_global_var(object, a0, a1, a2, a3, crate::NULL) }
}

#[inline]
pub(crate) unsafe fn module_load_byte_code_default(object: Ptr, a0: Ptr) -> i32 {
    unsafe { module_load_byte_code(object, a0, crate::NULL) }
}

#[inline]
pub(crate) unsafe fn module_reset_global_vars_default(object: Ptr) -> i32 {
    unsafe { module_reset_global_vars(object, crate::NULL) }
}

#[inline]
pub(crate) unsafe fn module_save_byte_code_default(object: Ptr, a0: Ptr) -> i32 {
    unsafe { module_save_byte_code(object, a0, false) }
}

#[inline]
pub(crate) unsafe fn type_info_get_property_default(
    object: Ptr,
    a0: u32,
    a1: Ptr,
    a2: Ptr,
    a3: Ptr,
    a4: Ptr,
    a5: Ptr,
) -> i32 {
    unsafe {
        type_info_get_property(
            object,
            a0,
            a1,
            a2,
            a3,
            a4,
            a5,
            crate::NULL,
            crate::NULL,
            crate::NULL,
            crate::NULL,
        )
    }
}

#[inline]
pub(crate) unsafe fn type_info_get_sub_type_id_default(object: Ptr) -> i32 {
    unsafe { type_info_get_sub_type_id(object, 0) }
}
