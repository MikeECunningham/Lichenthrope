//! SDK type descriptors. Most query operations on the base type return an
//! empty result. Enums, aliases, function signatures and objects substitute
//! just the methods relevant to their representation.
use super::*;
unsafe extern "C" fn destroy_internal(_this: Ptr) {}
unsafe extern "C" fn get_sub_type(_this: Ptr, arg0: u32) -> Ptr {
    NULL
}
unsafe extern "C" fn implements(_this: Ptr, arg0: Ptr) -> bool {
    false
}
unsafe extern "C" fn derives_from(_this: Ptr, arg0: Ptr) -> bool {
    false
}
unsafe extern "C" fn get_base_type(_this: Ptr) -> Ptr {
    NULL
}
unsafe extern "C" fn get_interface(_this: Ptr, arg0: u32) -> Ptr {
    NULL
}
unsafe extern "C" fn get_sub_type_id(_this: Ptr, arg0: u32) -> i32 {
    -1
}
unsafe extern "C" fn get_parent_type(_this: Ptr) -> Ptr {
    NULL
}
unsafe extern "C" fn get_method_count(_this: Ptr) -> u32 {
    0
}
unsafe extern "C" fn get_child_funcdef(_this: Ptr, arg0: u32) -> Ptr {
    NULL
}
unsafe extern "C" fn get_factory_count(_this: Ptr) -> u32 {
    0
}
unsafe extern "C" fn get_method_by_decl(_this: Ptr, arg0: Ptr, arg1: bool) -> Ptr {
    NULL
}
unsafe extern "C" fn get_method_by_name(_this: Ptr, arg0: Ptr, arg1: bool) -> Ptr {
    NULL
}
unsafe extern "C" fn get_sub_type_count(_this: Ptr) -> u32 {
    0
}
unsafe extern "C" fn get_factory_by_decl(_this: Ptr, arg0: Ptr) -> Ptr {
    NULL
}
unsafe extern "C" fn get_method_by_index(_this: Ptr, arg0: u32, arg1: bool) -> Ptr {
    NULL
}
unsafe extern "C" fn get_property_count(_this: Ptr) -> u32 {
    0
}
unsafe extern "C" fn get_typedef_type_id(_this: Ptr) -> i32 {
    -1
}
unsafe extern "C" fn get_behaviour_count(_this: Ptr) -> u32 {
    0
}
unsafe extern "C" fn get_enum_value_count(_this: Ptr) -> u32 {
    0
}
unsafe extern "C" fn get_factory_by_index(_this: Ptr, arg0: u32) -> Ptr {
    NULL
}
unsafe extern "C" fn get_interface_count(_this: Ptr) -> u32 {
    0
}
unsafe extern "C" fn get_behaviour_by_index(_this: Ptr, arg0: u32, arg1: Ptr) -> Ptr {
    NULL
}
unsafe extern "C" fn get_enum_value_by_index(_this: Ptr, arg0: u32, arg1: Ptr) -> Ptr {
    if !arg1.is_null() {
        unsafe { arg1.cast::<i32>().write(0) }
    }
    NULL
}
unsafe extern "C" fn get_funcdef_signature(_this: Ptr) -> Ptr {
    NULL
}
unsafe extern "C" fn get_child_funcdef_count(_this: Ptr) -> u32 {
    0
}
unsafe extern "C" fn get_property_declaration(_this: Ptr, arg0: u32, arg1: bool) -> Ptr {
    NULL
}

pub(crate) const METHODS: [*const (); 45] = [
    as_c_type_info_get_engine as *const (),
    as_c_type_info_get_config_group as *const (),
    as_c_type_info_get_access_mask as *const (),
    as_c_type_info_get_module as *const (),
    as_c_type_info_add_ref as *const (),
    as_c_type_info_release as *const (),
    as_c_type_info_get_name as *const (),
    as_c_type_info_get_namespace as *const (),
    get_base_type as *const (),
    derives_from as *const (),
    as_c_type_info_get_flags as *const (),
    as_c_type_info_get_size as *const (),
    as_c_type_info_get_type_id as *const (),
    get_sub_type_id as *const (),
    get_sub_type as *const (),
    get_sub_type_count as *const (),
    get_interface_count as *const (),
    get_interface as *const (),
    implements as *const (),
    get_factory_count as *const (),
    get_factory_by_index as *const (),
    get_factory_by_decl as *const (),
    get_method_count as *const (),
    get_method_by_index as *const (),
    get_method_by_name as *const (),
    get_method_by_decl as *const (),
    get_property_count as *const (),
    as_c_type_info_get_property as *const (),
    get_property_declaration as *const (),
    get_behaviour_count as *const (),
    get_behaviour_by_index as *const (),
    get_child_funcdef_count as *const (),
    get_child_funcdef as *const (),
    get_parent_type as *const (),
    get_enum_value_count as *const (),
    get_enum_value_by_index as *const (),
    get_typedef_type_id as *const (),
    get_funcdef_signature as *const (),
    as_c_type_info_set_user_data as *const (),
    as_c_type_info_get_user_data as *const (),
    drop_members as *const (),
    delete as *const (),
    as_c_type_info_add_ref_internal as *const (),
    as_c_type_info_release_internal as *const (),
    destroy_internal as *const (),
];
crate::class::derived_class!("11asCTypeInfo", crate::interfaces::type_info::INFO; @table 45, METHODS);

pub(crate) unsafe extern "C" fn new(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        as_string::init(this.add(AS_C_TYPE_INFO_NAME));
        array::init(this.add(AS_C_TYPE_INFO_USER_DATA));
        initialize_as_c_type_info_as_c_type_info(this);
    }
}
pub(crate) unsafe extern "C" fn create(this: Ptr, engine: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        as_string::init(this.add(AS_C_TYPE_INFO_NAME));
        array::init(this.add(AS_C_TYPE_INFO_USER_DATA));
        initialize_as_c_type_info_as_c_type_info_2(this, engine);
    }
}
pub(crate) unsafe extern "C" fn drop_members(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        destroy_as_c_type_info_as_c_type_info(this);
        array::Array::<u64>::destroy(this.add(AS_C_TYPE_INFO_USER_DATA));
        as_string::destroy(this.add(AS_C_TYPE_INFO_NAME));
    }
}
unsafe extern "C" fn delete(this: Ptr) {
    unsafe {
        drop_members(this);
        crate::interfaces::delete(this, 120);
    }
}

pub(crate) mod enumeration {
    use super::*;
    crate::class::derived_class!("11asCEnumType", crate::as_typeinfo::lifetime::INFO; @table 45, {
        let mut slots = super::METHODS;
        slots[34]=as_c_enum_type_get_enum_value_count as *const ();
        slots[35]=as_c_enum_type_get_enum_value_by_index as *const ();
        slots[40]=drop_members as *const ();
        slots[41]=delete as *const ();
        slots
    });
    pub(crate) unsafe extern "C" fn new(this: Ptr, engine: Ptr) {
        unsafe {
            super::create(this, engine);
            this.cast::<*const ()>().write(VIRTUALS);
            array::init(this.add(AS_C_ENUM_TYPE_ENUM_VALUES));
        }
    }
    pub(crate) unsafe extern "C" fn drop_members(this: Ptr) {
        unsafe {
            this.cast::<*const ()>().write(VIRTUALS);
            destroy_as_c_enum_type_as_c_enum_type(this);
            array::Array::<Ptr>::destroy(this.add(AS_C_ENUM_TYPE_ENUM_VALUES));
            super::drop_members(this);
        }
    }
    unsafe extern "C" fn delete(this: Ptr) {
        unsafe {
            drop_members(this);
            crate::interfaces::delete(this, 152);
        }
    }
}

pub(crate) mod alias {
    use super::*;
    crate::class::derived_class!("14asCTypedefType", crate::as_typeinfo::lifetime::INFO; @table 45, {
        let mut slots = super::METHODS;
        slots[36]=as_c_typedef_type_get_typedef_type_id as *const ();
        slots[40]=drop_members as *const ();
        slots[41]=delete as *const ();
        slots[44]=as_c_typedef_type_destroy_internal as *const ();
        slots
    });
    pub(crate) unsafe extern "C" fn new(this: Ptr, engine: Ptr) {
        unsafe {
            super::create(this, engine);
            this.cast::<*const ()>().write(VIRTUALS);
            as_datatype::init(this.add(AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE));
        }
    }
    pub(crate) unsafe extern "C" fn drop_members(this: Ptr) {
        unsafe {
            this.cast::<*const ()>().write(VIRTUALS);
            destroy_as_c_typedef_type_as_c_typedef_type(this);

            super::drop_members(this);
        }
    }
    unsafe extern "C" fn delete(this: Ptr) {
        unsafe {
            drop_members(this);
            crate::interfaces::delete(this, 144);
        }
    }
}

pub(crate) mod function {
    use super::*;
    crate::class::derived_class!("14asCFuncdefType", crate::as_typeinfo::lifetime::INFO; @table 45, {
        let mut slots = super::METHODS;
        slots[33]=as_c_funcdef_type_get_parent_type as *const ();
        slots[37]=as_c_funcdef_type_get_funcdef_signature as *const ();
        slots[40]=drop_members as *const ();
        slots[41]=delete as *const ();
        slots[44]=as_c_funcdef_type_destroy_internal as *const ();
        slots
    });
    pub(crate) unsafe extern "C" fn new(this: Ptr, engine: Ptr, function: Ptr) {
        unsafe {
            super::create(this, engine);
            this.cast::<*const ()>().write(VIRTUALS);
            initialize_as_c_funcdef_type_as_c_funcdef_type(this, engine, function);
        }
    }
    pub(crate) unsafe extern "C" fn drop_members(this: Ptr) {
        unsafe {
            this.cast::<*const ()>().write(VIRTUALS);
            destroy_as_c_funcdef_type_as_c_funcdef_type(this);

            super::drop_members(this);
        }
    }
    unsafe extern "C" fn delete(this: Ptr) {
        unsafe {
            drop_members(this);
            crate::interfaces::delete(this, 136);
        }
    }
}
