//! A module owns two symbol tables and the lists of declarations they
//! index. Keep the tables alive through InternalReset and through callbacks
//! that inspect a module while its engine is detaching it.
use super::*;
use crate::array::Array;
const EXTERNAL_TYPES: usize = 632;
const EXTERNAL_FUNCTIONS: usize = 664;
pub(crate) const METHODS: [*const (); 47] = [
    as_c_module_get_engine as *const (),
    as_c_module_set_name as *const (),
    as_c_module_get_name as *const (),
    as_c_module_discard as *const (),
    as_c_module_add_script_section as *const (),
    as_c_module_build as *const (),
    as_c_module_compile_function as *const (),
    as_c_module_compile_global_var as *const (),
    as_c_module_set_access_mask as *const (),
    as_c_module_set_default_namespace as *const (),
    as_c_module_get_default_namespace as *const (),
    as_c_module_get_function_count as *const (),
    as_c_module_get_function_by_index as *const (),
    as_c_module_get_function_by_decl as *const (),
    as_c_module_get_function_by_name as *const (),
    as_c_module_remove_function as *const (),
    as_c_module_reset_global_vars as *const (),
    as_c_module_get_global_var_count as *const (),
    as_c_module_get_global_var_index_by_name as *const (),
    as_c_module_get_global_var_index_by_decl as *const (),
    as_c_module_get_global_var_declaration as *const (),
    as_c_module_get_global_var as *const (),
    as_c_module_get_address_of_global_var as *const (),
    as_c_module_remove_global_var as *const (),
    as_c_module_get_object_type_count as *const (),
    as_c_module_get_object_type_by_index as *const (),
    as_c_module_get_type_id_by_decl as *const (),
    as_c_module_get_type_info_by_name as *const (),
    as_c_module_get_type_info_by_decl as *const (),
    as_c_module_get_enum_count as *const (),
    as_c_module_get_enum_by_index as *const (),
    as_c_module_get_typedef_count as *const (),
    as_c_module_get_typedef_by_index as *const (),
    as_c_module_get_imported_function_count as *const (),
    as_c_module_get_imported_function_index_by_decl as *const (),
    as_c_module_get_imported_function_declaration as *const (),
    as_c_module_get_imported_function_source_module as *const (),
    as_c_module_bind_imported_function as *const (),
    as_c_module_unbind_imported_function as *const (),
    as_c_module_bind_all_imported_functions as *const (),
    as_c_module_unbind_all_imported_functions as *const (),
    as_c_module_save_byte_code as *const (),
    as_c_module_load_byte_code as *const (),
    as_c_module_set_user_data as *const (),
    as_c_module_get_user_data as *const (),
    drop_members as *const (),
    delete as *const (),
];
crate::class::derived_class!("9asCModule","15asIScriptModule"; @table 47, METHODS);
#[unsafe(export_name = "_ZN9asCModuleC1EPKcP15asCScriptEngine")]
pub(crate) unsafe extern "C" fn new(this: Ptr, name: Ptr, engine: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        as_string::init(this.add(AS_C_MODULE_NAME));
        array::init(this.add(AS_C_MODULE_USER_DATA));
        array::init(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS));
        symbols::init(this.add(AS_C_MODULE_GLOBAL_FUNCTIONS));
        array::init(this.add(AS_C_MODULE_BIND_INFORMATIONS));
        array::init(this.add(AS_C_MODULE_TEMPLATE_INSTANCES));
        symbols::init(this.add(AS_C_MODULE_SCRIPT_GLOBALS));
        array::init(this.add(AS_C_MODULE_CLASS_TYPES));
        array::init(this.add(AS_C_MODULE_ENUM_TYPES));
        array::init(this.add(AS_C_MODULE_TYPE_DEFS));
        array::init(this.add(AS_C_MODULE_FUNC_DEFS));
        array::init(this.add(EXTERNAL_TYPES));
        array::init(this.add(EXTERNAL_FUNCTIONS));
        initialize_as_c_module_as_c_module(this, name, engine);
    }
}
#[unsafe(export_name = "_ZN9asCModuleC2EPKcP15asCScriptEngine")]
unsafe extern "C" fn new_base(this: Ptr, name: Ptr, engine: Ptr) {
    unsafe { new(this, name, engine) }
}
#[unsafe(export_name = "_ZN9asCModuleD1Ev")]
pub(crate) unsafe extern "C" fn drop_members(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        destroy_as_c_module_as_c_module(this);
        Array::<Ptr>::destroy(this.add(EXTERNAL_FUNCTIONS));
        Array::<Ptr>::destroy(this.add(EXTERNAL_TYPES));
        Array::<Ptr>::destroy(this.add(AS_C_MODULE_FUNC_DEFS));
        Array::<Ptr>::destroy(this.add(AS_C_MODULE_TYPE_DEFS));
        Array::<Ptr>::destroy(this.add(AS_C_MODULE_ENUM_TYPES));
        Array::<Ptr>::destroy(this.add(AS_C_MODULE_CLASS_TYPES));
        symbols::dispose(this.add(AS_C_MODULE_SCRIPT_GLOBALS));
        Array::<Ptr>::destroy(this.add(AS_C_MODULE_TEMPLATE_INSTANCES));
        Array::<Ptr>::destroy(this.add(AS_C_MODULE_BIND_INFORMATIONS));
        symbols::dispose(this.add(AS_C_MODULE_GLOBAL_FUNCTIONS));
        Array::<Ptr>::destroy(this.add(AS_C_MODULE_SCRIPT_FUNCTIONS));
        Array::<u64>::destroy(this.add(AS_C_MODULE_USER_DATA));
        as_string::destroy(this.add(AS_C_MODULE_NAME));
    }
}
#[unsafe(export_name = "_ZN9asCModuleD2Ev")]
unsafe extern "C" fn drop_base(this: Ptr) {
    unsafe { drop_members(this) }
}
#[unsafe(export_name = "_ZN9asCModuleD0Ev")]
unsafe extern "C" fn delete(this: Ptr) {
    unsafe {
        drop_members(this);
        crate::interfaces::delete(this, 696);
    }
}
