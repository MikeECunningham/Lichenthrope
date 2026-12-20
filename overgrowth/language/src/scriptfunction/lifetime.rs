//! Runtime ownership for the function descriptor. The separate script
//! data block is released by the function's cleanup routine before these
//! parameter arrays are destroyed.
use super::*;
use crate::array::{Array, DataType, Text};
pub(crate) const METHODS: [*const (); 39] = [
    as_c_script_function_get_engine as *const (),
    as_c_script_function_add_ref as *const (),
    as_c_script_function_release as *const (),
    as_c_script_function_get_id as *const (),
    as_c_script_function_get_func_type as *const (),
    as_c_script_function_get_module_name as *const (),
    as_c_script_function_get_module as *const (),
    as_c_script_function_get_script_section_name as *const (),
    as_c_script_function_get_config_group as *const (),
    as_c_script_function_get_access_mask as *const (),
    as_c_script_function_get_auxiliary as *const (),
    as_c_script_function_get_object_type as *const (),
    as_c_script_function_get_object_name as *const (),
    as_c_script_function_get_name as *const (),
    as_c_script_function_get_namespace as *const (),
    as_c_script_function_get_declaration as *const (),
    as_c_script_function_is_read_only as *const (),
    as_c_script_function_is_private as *const (),
    as_c_script_function_is_protected as *const (),
    as_c_script_function_is_final as *const (),
    as_c_script_function_is_override as *const (),
    as_c_script_function_is_shared as *const (),
    as_c_script_function_get_param_count as *const (),
    as_c_script_function_get_param as *const (),
    as_c_script_function_get_return_type_id as *const (),
    as_c_script_function_get_type_id as *const (),
    as_c_script_function_is_compatible_with_type_id as *const (),
    as_c_script_function_get_delegate_object as *const (),
    as_c_script_function_get_delegate_object_type as *const (),
    as_c_script_function_get_delegate_function as *const (),
    as_c_script_function_get_var_count as *const (),
    as_c_script_function_get_var as *const (),
    as_c_script_function_get_var_decl as *const (),
    as_c_script_function_find_next_line_with_code as *const (),
    as_c_script_function_get_byte_code as *const (),
    as_c_script_function_set_user_data as *const (),
    as_c_script_function_get_user_data as *const (),
    drop_members as *const (),
    delete as *const (),
];
crate::class::derived_class!("17asCScriptFunction","17asIScriptFunction"; @table 39, METHODS);
#[unsafe(export_name = "_ZN17asCScriptFunctionC1EP15asCScriptEngineP9asCModule11asEFuncType")]
pub(crate) unsafe extern "C" fn new(this: Ptr, engine: Ptr, module: Ptr, kind: i32) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        array::init(this.add(AS_C_SCRIPT_FUNCTION_USER_DATA));
        as_string::init(this.add(AS_C_SCRIPT_FUNCTION_NAME));
        as_datatype::init(this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE));
        array::init(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES));
        array::init(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES));
        array::init(this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS));
        array::init(this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS));
        this.add(AS_C_SCRIPT_FUNCTION_TRAITS).cast::<u32>().write(0);
        initialize_as_c_script_function_as_c_script_function(this, engine, module, kind);
    }
}
#[unsafe(export_name = "_ZN17asCScriptFunctionC2EP15asCScriptEngineP9asCModule11asEFuncType")]
unsafe extern "C" fn new_base(this: Ptr, engine: Ptr, module: Ptr, kind: i32) {
    unsafe { new(this, engine, module, kind) }
}
#[unsafe(export_name = "_ZN17asCScriptFunctionD1Ev")]
pub(crate) unsafe extern "C" fn drop_members(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        destroy_as_c_script_function_as_c_script_function(this);
        Array::<Ptr>::destroy(this.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS));
        Array::<u32>::destroy(this.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS));
        Array::<Text>::destroy(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES));
        Array::<DataType>::destroy(this.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES));
        as_datatype::destroy(this.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE));
        as_string::destroy(this.add(AS_C_SCRIPT_FUNCTION_NAME));
        Array::<u64>::destroy(this.add(AS_C_SCRIPT_FUNCTION_USER_DATA));
    }
}
#[unsafe(export_name = "_ZN17asCScriptFunctionD2Ev")]
unsafe extern "C" fn drop_base(this: Ptr) {
    unsafe { drop_members(this) }
}
#[unsafe(export_name = "_ZN17asCScriptFunctionD0Ev")]
unsafe extern "C" fn delete(this: Ptr) {
    unsafe {
        drop_members(this);
        crate::interfaces::delete(this, 344);
    }
}
