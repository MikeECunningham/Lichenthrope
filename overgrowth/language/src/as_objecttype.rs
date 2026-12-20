//! Altered Rust implementation of AngelScript 2.32 as_objecttype.cpp.
//! Copyright Andreas Jonsson. See ../LICENSE for the original notice.
#![allow(
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_imports,
    unused_parens,
    unused_variables,
    unused_assignments,
    unused_must_use,
    path_statements
)]
use super::*;
#[path = "objecttype/lifetime.rs"]
pub(super) mod lifetime;
const AS_C_OBJECT_TYPE_DERIVED_FROM: usize = 248;
const AS_C_OBJECT_TYPE_ACCEPT_VALUE_SUB_TYPE: usize = 480;
const AS_C_OBJECT_TYPE_ACCEPT_REF_SUB_TYPE: usize = 481;
const AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS: usize = 288;
const AS_C_TYPE_INFO_ENGINE: usize = 64;
const AS_C_TYPE_INFO_FLAGS: usize = 48;
const AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES: usize = 448;
const AS_C_FUNCDEF_TYPE_PARENT_CLASS: usize = 128;
const AS_C_TYPE_INFO_EXTERNAL_REF_COUNT: usize = 112;
const AS_C_TYPE_INFO_MODULE: usize = 72;
const AS_C_TYPE_INFO_TYPE_ID: usize = 44;
const AS_C_OBJECT_TYPE_INTERFACES: usize = 184;
const AS_C_TYPE_INFO_SIZE: usize = 40;
const AS_C_OBJECT_TYPE_BEH: usize = 320;
const AS_S_TYPE_BEHAVIOUR_FACTORIES: usize = 64;
const AS_C_OBJECT_TYPE_METHODS: usize = 152;
const AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS: usize = 1928;
const AS_C_SCRIPT_FUNCTION_FUNC_TYPE: usize = 272;
const AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE: usize = 256;
const AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX: usize = 332;
const AS_C_SCRIPT_FUNCTION_NAME: usize = 72;
const AS_C_SCRIPT_FUNCTION_MODULE: usize = 32;
const AS_C_OBJECT_TYPE_PROPERTIES: usize = 120;
const AS_C_OBJECT_PROPERTY_NAME: usize = 0;
const AS_C_OBJECT_PROPERTY_TYPE: usize = 24;
const AS_C_OBJECT_PROPERTY_IS_PRIVATE: usize = 61;
const AS_C_OBJECT_PROPERTY_IS_PROTECTED: usize = 62;
const AS_C_OBJECT_PROPERTY_BYTE_OFFSET: usize = 48;
const AS_C_OBJECT_PROPERTY_ACCESS_MASK: usize = 52;
const AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET: usize = 56;
const AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT: usize = 60;
const AS_C_THREAD_LOCAL_DATA_STRING: usize = 32;
const AS_C_TYPE_INFO_NAME_SPACE: usize = 32;
const AS_S_TYPE_BEHAVIOUR_DESTRUCT: usize = 20;
const AS_S_TYPE_BEHAVIOUR_ADDREF: usize = 28;
const AS_S_TYPE_BEHAVIOUR_RELEASE: usize = 32;
const AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT: usize = 40;
const AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG: usize = 44;
const AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG: usize = 48;
const AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES: usize = 52;
const AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES: usize = 56;
const AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK: usize = 36;
const AS_S_TYPE_BEHAVIOUR_LIST_FACTORY: usize = 4;
const AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG: usize = 60;
const AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS: usize = 96;
const AS_C_OBJECT_PROPERTY_IS_INHERITED: usize = 63;
const AS_S_TYPE_BEHAVIOUR_FACTORY: usize = 0;
const AS_S_TYPE_BEHAVIOUR_COPYFACTORY: usize = 8;
const AS_S_TYPE_BEHAVIOUR_CONSTRUCT: usize = 12;
const AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT: usize = 16;
const AS_S_TYPE_BEHAVIOUR_COPY: usize = 24;
const AS_OBJ_LIST_PATTERN: u32 = 33554432u32;
const AS_ERROR: i32 = -1i32;
const AS_INVALID_ARG: i32 = -5i32;
const AS_OBJ_SCRIPT_OBJECT: u32 = 2097152u32;
const AS_FUNC_VIRTUAL: i32 = 3i32;
const AS_BEHAVE_DESTRUCT: u32 = 2u32;
const AS_BEHAVE_ADDREF: u32 = 5u32;
const AS_BEHAVE_RELEASE: u32 = 6u32;
const AS_BEHAVE_GETREFCOUNT: u32 = 9u32;
const AS_BEHAVE_SETGCFLAG: u32 = 10u32;
const AS_BEHAVE_GETGCFLAG: u32 = 11u32;
const AS_BEHAVE_ENUMREFS: u32 = 12u32;
const AS_BEHAVE_RELEASEREFS: u32 = 13u32;
const AS_BEHAVE_TEMPLATE_CALLBACK: u32 = 8u32;
const AS_OBJ_VALUE: u32 = 2u32;
const AS_BEHAVE_LIST_CONSTRUCT: u32 = 1u32;
const AS_BEHAVE_LIST_FACTORY: u32 = 4u32;
const AS_BEHAVE_GET_WEAKREF_FLAG: u32 = 7u32;
const AS_BEHAVE_CONSTRUCT: u32 = 0u32;
const AS_OBJ_POD: u32 = 8u32;
// asCObjectType::asCObjectType
unsafe fn initialize_as_c_object_type_as_c_object_type(this: Ptr) {
    unsafe {
        *this.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>() = null_mut::<u8>();
        *this
            .add(AS_C_OBJECT_TYPE_ACCEPT_VALUE_SUB_TYPE)
            .cast::<bool>() = true;
        *this
            .add(AS_C_OBJECT_TYPE_ACCEPT_REF_SUB_TYPE)
            .cast::<bool>() = true;
    }
}

// asCObjectType::asCObjectType
unsafe fn initialize_as_c_object_type_as_c_object_type_2(this: Ptr, mut in_engine: Ptr) {
    unsafe {
        *this.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>() = null_mut::<u8>();
        *this
            .add(AS_C_OBJECT_TYPE_ACCEPT_VALUE_SUB_TYPE)
            .cast::<bool>() = true;
        *this
            .add(AS_C_OBJECT_TYPE_ACCEPT_REF_SUB_TYPE)
            .cast::<bool>() = true;
    }
}

// asCObjectType::GetChildFuncdefCount

// interface
#[unsafe(export_name = "_ZNK13asCObjectType20GetChildFuncdefCountEv")]
unsafe extern "C" fn as_c_object_type_get_child_funcdef_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS)) }
}

// asCObjectType::GetChildFuncdef

// interface
#[unsafe(export_name = "_ZNK13asCObjectType15GetChildFuncdefEj")]
unsafe extern "C" fn as_c_object_type_get_child_funcdef(this: Ptr, mut index: u32) -> Ptr {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS))) {
            return null_mut::<u8>();
        }
        *(array::Array::<Ptr>::at(this.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS), index)).cast::<Ptr>()
    }
}

// asCObjectType::DestroyInternal

// internal
#[unsafe(export_name = "_ZN13asCObjectType15DestroyInternalEv")]
unsafe extern "C" fn as_c_object_type_destroy_internal(this: Ptr) {
    unsafe {
        if (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>()).is_null() {
            return;
        }
        // Skip this for list patterns as they do not increase the references
        if ((*this.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_LIST_PATTERN) != 0u32) {
            // Clear the engine pointer to mark the object type as invalid
            *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>() = null_mut::<u8>();
            return;
        }
        // Release the object types held by the templateSubTypes
        let mut is_template_instance: bool =
            (array::get_length(this.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES)) > (0i32 as u32));
        {
            let mut subtype_index: u32 = (0i32 as u32);
            while (subtype_index < array::get_length(this.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES)))
            {
                {
                    if (!(super::as_datatype::info(array::Array::<array::DataType>::at(
                        this.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                        subtype_index,
                    )))
                    .is_null())
                    {
                        super::dispatch::c_type_info_release_internal(super::as_datatype::info(
                            array::Array::<array::DataType>::at(
                                this.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                subtype_index,
                            ),
                        ));
                    }
                }
                subtype_index = subtype_index.wrapping_add(1u32);
            }
        }
        array::Array::<array::DataType>::set_length(
            this.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
            (0i32 as u32),
        );
        // Clear the child types
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS))) {
                {
                    let mut func: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS), n))
                            .cast::<Ptr>();
                    if (!func.is_null()) {
                        *func.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>() = null_mut::<u8>();
                        if is_template_instance {
                            // Any child funcdefs that have been created as part of the template
                            // instantiation must be destroyed too
                            // TODO: Before destroying the funcdef, make sure no external references to it is held
                            if (super::as_atomic::get(func.add(AS_C_TYPE_INFO_EXTERNAL_REF_COUNT))
                                == (0i32 as u32))
                            {
                                super::dispatch::c_funcdef_type_destroy_internal(func);
                                super::as_scriptengine::as_c_script_engine_remove_funcdef(
                                    *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
                                    func,
                                );
                                *func.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() = null_mut::<u8>();
                                super::dispatch::c_type_info_release_internal(func);
                            }
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS), (0i32 as u32));
        if (!(*this.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>()).is_null()) {
            super::dispatch::c_type_info_release_internal(
                *this.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>(),
            );
        }
        *this.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>() = null_mut::<u8>();
        self::as_c_object_type_release_all_properties(this);
        self::as_c_object_type_release_all_functions(this);
        super::as_typeinfo::as_c_type_info_clean_user_data(this);
        // Remove the type from the engine
        if (*this.add(AS_C_TYPE_INFO_TYPE_ID).cast::<i32>() != 1i32.wrapping_neg()) {
            super::as_scriptengine::as_c_script_engine_remove_from_type_id_map(
                *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
                this,
            );
        }
        // Clear the engine pointer to mark the object type as invalid
        *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>() = null_mut::<u8>();
    }
}

// asCObjectType::~asCObjectType
unsafe fn destroy_as_c_object_type_as_c_object_type(this: Ptr) {
    unsafe {
        super::dispatch::c_object_type_destroy_internal(this);
    }
}

// asCObjectType::Implements

// interface
#[unsafe(export_name = "_ZNK13asCObjectType10ImplementsEPK11asITypeInfo")]
unsafe extern "C" fn as_c_object_type_implements(this: Ptr, mut obj_type: Ptr) -> bool {
    unsafe {
        if (this == obj_type) {
            return true;
        }
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_OBJECT_TYPE_INTERFACES))) {
                {
                    if (*(array::Array::<Ptr>::at(this.add(AS_C_OBJECT_TYPE_INTERFACES), n))
                        .cast::<Ptr>()
                        == obj_type)
                    {
                        return true;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        false
    }
}

// asCObjectType::DerivesFrom

// interface
#[unsafe(export_name = "_ZNK13asCObjectType11DerivesFromEPK11asITypeInfo")]
unsafe extern "C" fn as_c_object_type_derives_from(this: Ptr, mut obj_type: Ptr) -> bool {
    unsafe {
        if (this == obj_type) {
            return true;
        }
        let mut base: Ptr = *this.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>();
        while (!base.is_null()) {
            if (base == obj_type) {
                return true;
            }
            base = *base.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>();
        }
        false
    }
}

// asCObjectType::GetSubTypeId

// interface
#[unsafe(export_name = "_ZNK13asCObjectType12GetSubTypeIdEj")]
unsafe extern "C" fn as_c_object_type_get_sub_type_id(this: Ptr, mut subtype_index: u32) -> i32 {
    unsafe {
        // This method is only supported for templates and template specializations
        if (array::get_length(this.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES)) == (0i32 as u32)) {
            return AS_ERROR;
        }
        if (subtype_index >= array::get_length(this.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES))) {
            return AS_INVALID_ARG;
        }
        super::as_scriptengine::as_c_script_engine_get_type_id_from_data_type(
            *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
            array::Array::<array::DataType>::at(
                this.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                subtype_index,
            ),
        )
    }
}

// asCObjectType::GetSubType

// interface
#[unsafe(export_name = "_ZNK13asCObjectType10GetSubTypeEj")]
unsafe extern "C" fn as_c_object_type_get_sub_type(this: Ptr, mut subtype_index: u32) -> Ptr {
    unsafe {
        if (subtype_index >= array::get_length(this.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES))) {
            return null_mut::<u8>();
        }
        super::as_datatype::info(array::Array::<array::DataType>::at(
            this.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
            subtype_index,
        ))
    }
}

// asCObjectType::GetSubTypeCount
#[unsafe(export_name = "_ZNK13asCObjectType15GetSubTypeCountEv")]
unsafe extern "C" fn as_c_object_type_get_sub_type_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES)) }
}

// asCObjectType::GetInterfaceCount
#[unsafe(export_name = "_ZNK13asCObjectType17GetInterfaceCountEv")]
unsafe extern "C" fn as_c_object_type_get_interface_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_OBJECT_TYPE_INTERFACES)) }
}

// asCObjectType::GetInterface
#[unsafe(export_name = "_ZNK13asCObjectType12GetInterfaceEj")]
unsafe extern "C" fn as_c_object_type_get_interface(this: Ptr, mut index: u32) -> Ptr {
    unsafe {
        *(array::Array::<Ptr>::at(this.add(AS_C_OBJECT_TYPE_INTERFACES), index)).cast::<Ptr>()
    }
}

// asCObjectType::IsInterface

// internal
#[unsafe(export_name = "_ZNK13asCObjectType11IsInterfaceEv")]
pub(crate) unsafe extern "C" fn as_c_object_type_is_interface(this: Ptr) -> bool {
    unsafe {
        if (((*this.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SCRIPT_OBJECT) != 0u32)
            && (*this.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() == 0i32))
        {
            return true;
        }
        false
    }
}

// asCObjectType::GetFactoryCount

// interface
#[unsafe(export_name = "_ZNK13asCObjectType15GetFactoryCountEv")]
unsafe extern "C" fn as_c_object_type_get_factory_count(this: Ptr) -> u32 {
    unsafe {
        array::get_length(
            this.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
        )
    }
}

// asCObjectType::GetFactoryByIndex

// interface
#[unsafe(export_name = "_ZNK13asCObjectType17GetFactoryByIndexEj")]
unsafe extern "C" fn as_c_object_type_get_factory_by_index(this: Ptr, mut index: u32) -> Ptr {
    unsafe {
        if (index
            >= array::get_length(
                this.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
            ))
        {
            return null_mut::<u8>();
        }
        super::dispatch::c_script_engine_get_function_by_id(
            *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
            *(array::Array::<i32>::at(
                this.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                index,
            ))
            .cast::<i32>(),
        )
    }
}

// asCObjectType::GetFactoryByDecl

// interface
#[unsafe(export_name = "_ZNK13asCObjectType16GetFactoryByDeclEPKc")]
unsafe extern "C" fn as_c_object_type_get_factory_by_decl(this: Ptr, mut decl: Ptr) -> Ptr {
    unsafe {
        if (array::get_length(
            this.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
        ) == (0i32 as u32))
        {
            return null_mut::<u8>();
        }
        // Let the engine parse the string and find the appropriate factory function
        super::dispatch::c_script_engine_get_function_by_id(
            *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
            super::as_scriptengine::as_c_script_engine_get_factory_id_by_decl(
                *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
                this,
                decl,
            ),
        )
    }
}

// asCObjectType::GetMethodCount

// interface
#[unsafe(export_name = "_ZNK13asCObjectType14GetMethodCountEv")]
unsafe extern "C" fn as_c_object_type_get_method_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_OBJECT_TYPE_METHODS)) }
}

// asCObjectType::GetMethodByIndex

// interface
#[unsafe(export_name = "_ZNK13asCObjectType16GetMethodByIndexEjb")]
unsafe extern "C" fn as_c_object_type_get_method_by_index(
    this: Ptr,
    mut index: u32,
    mut get_virtual: bool,
) -> Ptr {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_OBJECT_TYPE_METHODS))) {
            return null_mut::<u8>();
        }
        let mut func: Ptr = *(array::Array::<Ptr>::at(
            (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*(array::Array::<i32>::at(this.add(AS_C_OBJECT_TYPE_METHODS), index)).cast::<i32>()
                as u32),
        ))
        .cast::<Ptr>();
        if (!get_virtual) {
            if (!func.is_null()
                && (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_VIRTUAL))
            {
                return *(array::Array::<Ptr>::at(
                    this.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                    (*func.add(AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX).cast::<i32>() as u32),
                ))
                .cast::<Ptr>();
            }
        }
        func
    }
}

// asCObjectType::GetMethodByName

// interface
#[unsafe(export_name = "_ZNK13asCObjectType15GetMethodByNameEPKcb")]
unsafe extern "C" fn as_c_object_type_get_method_by_name(
    this: Ptr,
    mut in_name: Ptr,
    mut in_get_virtual: bool,
) -> Ptr {
    unsafe {
        let mut id: i32 = 1i32.wrapping_neg();
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_OBJECT_TYPE_METHODS))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(
                            (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (*(array::Array::<i32>::at(this.add(AS_C_OBJECT_TYPE_METHODS), n))
                                .cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_SCRIPT_FUNCTION_NAME),
                        in_name,
                    )) {
                        if (id == 1i32.wrapping_neg()) {
                            id = *(array::Array::<i32>::at(this.add(AS_C_OBJECT_TYPE_METHODS), n))
                                .cast::<i32>();
                        } else {
                            return null_mut::<u8>();
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        if (id == 1i32.wrapping_neg()) {
            return null_mut::<u8>();
        }
        let mut func: Ptr = *(array::Array::<Ptr>::at(
            (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (id as u32),
        ))
        .cast::<Ptr>();
        if (!in_get_virtual) {
            if (!func.is_null()
                && (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_VIRTUAL))
            {
                return *(array::Array::<Ptr>::at(
                    this.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                    (*func.add(AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX).cast::<i32>() as u32),
                ))
                .cast::<Ptr>();
            }
        }
        func
    }
}

// asCObjectType::GetMethodByDecl

// interface
#[unsafe(export_name = "_ZNK13asCObjectType15GetMethodByDeclEPKcb")]
unsafe extern "C" fn as_c_object_type_get_method_by_decl(
    this: Ptr,
    mut decl: Ptr,
    mut get_virtual: bool,
) -> Ptr {
    unsafe {
        if (array::get_length(this.add(AS_C_OBJECT_TYPE_METHODS)) == (0i32 as u32)) {
            return null_mut::<u8>();
        }
        // Get the module from one of the methods, but it will only be
        // used to allow the parsing of types not already known by the object.
        // It is possible for object types to be orphaned, e.g. by discarding
        // the module that created it. In this case it is still possible to
        // find the methods, but any type not known by the object will result in
        // an invalid declaration.
        let mut mod_value: Ptr = *((*(array::Array::<Ptr>::at(
            (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*(array::Array::<i32>::at(this.add(AS_C_OBJECT_TYPE_METHODS), (0i32 as u32)))
                .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .add(AS_C_SCRIPT_FUNCTION_MODULE))
        .cast::<Ptr>();
        let mut id: i32 = super::as_scriptengine::as_c_script_engine_get_method_id_by_decl(
            *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
            this,
            decl,
            mod_value,
        );
        if (id <= 0i32) {
            return null_mut::<u8>();
        }
        if (!get_virtual) {
            let mut func: Ptr = *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (id as u32),
            ))
            .cast::<Ptr>();
            if (!func.is_null()
                && (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_VIRTUAL))
            {
                return *(array::Array::<Ptr>::at(
                    this.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                    (*func.add(AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX).cast::<i32>() as u32),
                ))
                .cast::<Ptr>();
            }
        }
        *(array::Array::<Ptr>::at(
            (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (id as u32),
        ))
        .cast::<Ptr>()
    }
}

// asCObjectType::GetPropertyCount

// interface
#[unsafe(export_name = "_ZNK13asCObjectType16GetPropertyCountEv")]
unsafe extern "C" fn as_c_object_type_get_property_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_OBJECT_TYPE_PROPERTIES)) }
}

// asCObjectType::GetProperty

// interface
#[unsafe(export_name = "_ZNK13asCObjectType11GetPropertyEjPPKcPiPbS4_S3_S4_PjS3_S4_")]
unsafe extern "C" fn as_c_object_type_get_property(
    this: Ptr,
    mut index: u32,
    mut out_name: Ptr,
    mut out_type_id: Ptr,
    mut out_is_private: Ptr,
    mut out_is_protected: Ptr,
    mut out_offset: Ptr,
    mut out_is_reference: Ptr,
    mut out_access_mask: Ptr,
    mut out_composite_offset: Ptr,
    mut out_is_composite_indirect: Ptr,
) -> i32 {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_OBJECT_TYPE_PROPERTIES))) {
            return AS_INVALID_ARG;
        }
        let mut prop: Ptr =
            *(array::Array::<Ptr>::at(this.add(AS_C_OBJECT_TYPE_PROPERTIES), index)).cast::<Ptr>();
        if (!out_name.is_null()) {
            *out_name.cast::<Ptr>() =
                super::as_string::address(prop.add(AS_C_OBJECT_PROPERTY_NAME));
        }
        if (!out_type_id.is_null()) {
            *out_type_id.cast::<i32>() =
                super::as_scriptengine::as_c_script_engine_get_type_id_from_data_type(
                    *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
                    prop.add(AS_C_OBJECT_PROPERTY_TYPE),
                );
        }
        if (!out_is_private.is_null()) {
            *out_is_private.cast::<bool>() =
                *prop.add(AS_C_OBJECT_PROPERTY_IS_PRIVATE).cast::<bool>();
        }
        if (!out_is_protected.is_null()) {
            *out_is_protected.cast::<bool>() =
                *prop.add(AS_C_OBJECT_PROPERTY_IS_PROTECTED).cast::<bool>();
        }
        if (!out_offset.is_null()) {
            *out_offset.cast::<i32>() = *prop.add(AS_C_OBJECT_PROPERTY_BYTE_OFFSET).cast::<i32>();
        }
        if (!out_is_reference.is_null()) {
            *out_is_reference.cast::<bool>() =
                super::as_datatype::reference(prop.add(AS_C_OBJECT_PROPERTY_TYPE));
        }
        if (!out_access_mask.is_null()) {
            *out_access_mask.cast::<u32>() =
                *prop.add(AS_C_OBJECT_PROPERTY_ACCESS_MASK).cast::<u32>();
        }
        if (!out_composite_offset.is_null()) {
            *out_composite_offset.cast::<i32>() = *prop
                .add(AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET)
                .cast::<i32>();
        }
        if (!out_is_composite_indirect.is_null()) {
            *out_is_composite_indirect.cast::<bool>() = *prop
                .add(AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT)
                .cast::<bool>();
        }
        0i32
    }
}

// asCObjectType::GetPropertyDeclaration

// interface
#[unsafe(export_name = "_ZNK13asCObjectType22GetPropertyDeclarationEjb")]
unsafe extern "C" fn as_c_object_type_get_property_declaration(
    this: Ptr,
    mut index: u32,
    mut include_namespace: bool,
) -> Ptr {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_OBJECT_TYPE_PROPERTIES))) {
            return null_mut::<u8>();
        }
        let mut temp_string: Ptr = super::as_thread::get_local().add(AS_C_THREAD_LOCAL_DATA_STRING);
        if (*((*(array::Array::<Ptr>::at(this.add(AS_C_OBJECT_TYPE_PROPERTIES), index))
            .cast::<Ptr>())
        .add(AS_C_OBJECT_PROPERTY_IS_PRIVATE))
        .cast::<bool>())
        {
            super::as_string::assign_c(temp_string, c_text(c"private "));
        } else {
            if (*((*(array::Array::<Ptr>::at(this.add(AS_C_OBJECT_TYPE_PROPERTIES), index))
                .cast::<Ptr>())
            .add(AS_C_OBJECT_PROPERTY_IS_PROTECTED))
            .cast::<bool>())
            {
                super::as_string::assign_c(temp_string, c_text(c"protected "));
            } else {
                super::as_string::assign_c(temp_string, c_text(c""));
            }
        }
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            super::as_string::append_string(
                temp_string,
                tmp.create(|dst| {
                    super::as_datatype::format_full(
                        dst,
                        (*(array::Array::<Ptr>::at(this.add(AS_C_OBJECT_TYPE_PROPERTIES), index))
                            .cast::<Ptr>())
                        .add(AS_C_OBJECT_PROPERTY_TYPE),
                        *this.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                        include_namespace,
                    );
                }),
            );
        }
        super::as_string::append_c(temp_string, c_text(c" "));
        super::as_string::append_string(
            temp_string,
            (*(array::Array::<Ptr>::at(this.add(AS_C_OBJECT_TYPE_PROPERTIES), index))
                .cast::<Ptr>())
            .add(AS_C_OBJECT_PROPERTY_NAME),
        );
        super::as_string::address(temp_string)
    }
}

// asCObjectType::GetBaseType
#[unsafe(export_name = "_ZNK13asCObjectType11GetBaseTypeEv")]
unsafe extern "C" fn as_c_object_type_get_base_type(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>() }
}

// asCObjectType::GetBehaviourCount
#[unsafe(export_name = "_ZNK13asCObjectType17GetBehaviourCountEv")]
unsafe extern "C" fn as_c_object_type_get_behaviour_count(this: Ptr) -> u32 {
    unsafe {
        // Count the number of behaviours (except factory functions)
        let mut count: u32 = (0i32 as u32);
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
            .cast::<i32>()
            != 0i32)
        {
            count = count.wrapping_add(1u32);
        }
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
            .cast::<i32>()
            != 0i32)
        {
            count = count.wrapping_add(1u32);
        }
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
            .cast::<i32>()
            != 0i32)
        {
            count = count.wrapping_add(1u32);
        }
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
            .cast::<i32>()
            != 0i32)
        {
            count = count.wrapping_add(1u32);
        }
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
            .cast::<i32>()
            != 0i32)
        {
            count = count.wrapping_add(1u32);
        }
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
            .cast::<i32>()
            != 0i32)
        {
            count = count.wrapping_add(1u32);
        }
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
            .cast::<i32>()
            != 0i32)
        {
            count = count.wrapping_add(1u32);
        }
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
            .cast::<i32>()
            != 0i32)
        {
            count = count.wrapping_add(1u32);
        }
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
            .cast::<i32>()
            != 0i32)
        {
            count = count.wrapping_add(1u32);
        }
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY)
            .cast::<i32>()
            != 0i32)
        {
            count = count.wrapping_add(1u32);
        }
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
            .cast::<i32>()
            != 0i32)
        {
            count = count.wrapping_add(1u32);
        }
        // For reference types, the factories are also stored in the constructor
        // list, so it is sufficient to enumerate only those
        count = count.wrapping_add(array::get_length(
            this.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
        ));
        count
    }
}

// asCObjectType::GetBehaviourByIndex
#[unsafe(export_name = "_ZNK13asCObjectType19GetBehaviourByIndexEjP13asEBehaviours")]
unsafe extern "C" fn as_c_object_type_get_behaviour_by_index(
    this: Ptr,
    mut index: u32,
    mut out_behaviour: Ptr,
) -> Ptr {
    unsafe {
        // Find the correct behaviour
        let mut count: u32 = (0i32 as u32);
        if ((*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
            .cast::<i32>()
            != 0i32)
            && ({
                let previous = count;
                count = count.wrapping_add(1u32);
                previous
            } == index))
        {
            if (!out_behaviour.is_null()) {
                *out_behaviour.cast::<u32>() = AS_BEHAVE_DESTRUCT;
            }
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*this
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
        }
        if ((*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
            .cast::<i32>()
            != 0i32)
            && ({
                let previous = count;
                count = count.wrapping_add(1u32);
                previous
            } == index))
        {
            if (!out_behaviour.is_null()) {
                *out_behaviour.cast::<u32>() = AS_BEHAVE_ADDREF;
            }
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*this
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
        }
        if ((*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
            .cast::<i32>()
            != 0i32)
            && ({
                let previous = count;
                count = count.wrapping_add(1u32);
                previous
            } == index))
        {
            if (!out_behaviour.is_null()) {
                *out_behaviour.cast::<u32>() = AS_BEHAVE_RELEASE;
            }
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*this
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
        }
        if ((*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
            .cast::<i32>()
            != 0i32)
            && ({
                let previous = count;
                count = count.wrapping_add(1u32);
                previous
            } == index))
        {
            if (!out_behaviour.is_null()) {
                *out_behaviour.cast::<u32>() = AS_BEHAVE_GETREFCOUNT;
            }
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*this
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
        }
        if ((*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
            .cast::<i32>()
            != 0i32)
            && ({
                let previous = count;
                count = count.wrapping_add(1u32);
                previous
            } == index))
        {
            if (!out_behaviour.is_null()) {
                *out_behaviour.cast::<u32>() = AS_BEHAVE_SETGCFLAG;
            }
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*this
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
        }
        if ((*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
            .cast::<i32>()
            != 0i32)
            && ({
                let previous = count;
                count = count.wrapping_add(1u32);
                previous
            } == index))
        {
            if (!out_behaviour.is_null()) {
                *out_behaviour.cast::<u32>() = AS_BEHAVE_GETGCFLAG;
            }
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*this
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
        }
        if ((*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
            .cast::<i32>()
            != 0i32)
            && ({
                let previous = count;
                count = count.wrapping_add(1u32);
                previous
            } == index))
        {
            if (!out_behaviour.is_null()) {
                *out_behaviour.cast::<u32>() = AS_BEHAVE_ENUMREFS;
            }
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*this
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
        }
        if ((*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
            .cast::<i32>()
            != 0i32)
            && ({
                let previous = count;
                count = count.wrapping_add(1u32);
                previous
            } == index))
        {
            if (!out_behaviour.is_null()) {
                *out_behaviour.cast::<u32>() = AS_BEHAVE_RELEASEREFS;
            }
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*this
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
        }
        if ((*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
            .cast::<i32>()
            != 0i32)
            && ({
                let previous = count;
                count = count.wrapping_add(1u32);
                previous
            } == index))
        {
            if (!out_behaviour.is_null()) {
                *out_behaviour.cast::<u32>() = AS_BEHAVE_TEMPLATE_CALLBACK;
            }
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*this
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
        }
        if ((*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY)
            .cast::<i32>()
            != 0i32)
            && ({
                let previous = count;
                count = count.wrapping_add(1u32);
                previous
            } == index))
        {
            if (!out_behaviour.is_null()) {
                if ((*this.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_VALUE) != 0u32) {
                    *out_behaviour.cast::<u32>() = AS_BEHAVE_LIST_CONSTRUCT;
                } else {
                    *out_behaviour.cast::<u32>() = AS_BEHAVE_LIST_FACTORY;
                }
            }
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*this
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
        }
        if ((*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
            .cast::<i32>()
            != 0i32)
            && ({
                let previous = count;
                count = count.wrapping_add(1u32);
                previous
            } == index))
        {
            if (!out_behaviour.is_null()) {
                *out_behaviour.cast::<u32>() = AS_BEHAVE_GET_WEAKREF_FLAG;
            }
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*this
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
        }
        // For reference types, the factories are also stored in the constructor
        // list, so it is sufficient to enumerate only those
        if (index.wrapping_sub(count)
            < array::get_length(
                this.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
            ))
        {
            if (!out_behaviour.is_null()) {
                *out_behaviour.cast::<u32>() = AS_BEHAVE_CONSTRUCT;
            }
            return *(array::Array::<Ptr>::at(
                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*(array::Array::<i32>::at(
                    this.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                    index.wrapping_sub(count),
                ))
                .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
        } else {
            count = count.wrapping_add(array::get_length(
                this.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
            ));
        }
        null_mut::<u8>()
    }
}

// asCObjectType::AddPropertyToClass

// internal
#[unsafe(export_name = "_ZN13asCObjectType18AddPropertyToClassERK9asCStringRK11asCDataTypebbb")]
pub(crate) unsafe extern "C" fn as_c_object_type_add_property_to_class(
    this: Ptr,
    mut prop_name: Ptr,
    mut dt: Ptr,
    mut is_private: bool,
    mut is_protected: bool,
    mut is_inherited: bool,
) -> Ptr {
    unsafe {
        // Store the properties in the object type descriptor
        let mut prop: Ptr = {
            let placement = as_memory::allocate(64u64);
            super::records::init_object_property(placement);
            placement
        };
        if prop.is_null() {
            // Out of memory
            return null_mut::<u8>();
        }
        super::as_string::assign_copy(prop.add(AS_C_OBJECT_PROPERTY_NAME), prop_name);
        super::as_datatype::as_c_data_type_assign(prop.add(AS_C_OBJECT_PROPERTY_TYPE), dt);
        *prop.add(AS_C_OBJECT_PROPERTY_IS_PRIVATE).cast::<bool>() = is_private;
        *prop.add(AS_C_OBJECT_PROPERTY_IS_PROTECTED).cast::<bool>() = is_protected;
        *prop.add(AS_C_OBJECT_PROPERTY_IS_INHERITED).cast::<bool>() = is_inherited;
        let mut prop_size: i32 = 0i32;
        if super::as_datatype::as_c_data_type_is_object(dt) {
            // Non-POD value types can't be allocated inline,
            // because there is a risk that the script might
            // try to access the content without knowing that
            // it hasn't been initialized yet.
            if ((*super::as_datatype::info(dt)
                .add(AS_C_TYPE_INFO_FLAGS)
                .cast::<u32>()
                & AS_OBJ_POD)
                != 0u32)
            {
                prop_size = super::as_datatype::as_c_data_type_get_size_in_memory_bytes(dt);
            } else {
                prop_size = super::as_datatype::as_c_data_type_get_size_on_stack_d_words(dt)
                    .wrapping_mul(4i32);
                if (!super::as_datatype::object_handle(dt)) {
                    super::as_datatype::as_c_data_type_make_reference(
                        prop.add(AS_C_OBJECT_PROPERTY_TYPE),
                        true,
                    );
                }
            }
        } else {
            if super::as_datatype::as_c_data_type_is_funcdef(dt) {
                prop_size = 2i32.wrapping_mul(4i32);
            } else {
                prop_size = super::as_datatype::as_c_data_type_get_size_in_memory_bytes(dt);
            }
        }
        if ((prop_size == 2i32) && ((*this.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() & 1i32) != 0i32))
        {
            {
                let place = this.add(AS_C_TYPE_INFO_SIZE);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
        if ((prop_size > 2i32) && ((*this.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() & 3i32) != 0i32)) {
            {
                let place = this.add(AS_C_TYPE_INFO_SIZE);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(
                    4i32.wrapping_sub(*this.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() & 3i32),
                );
            };
        }
        *prop.add(AS_C_OBJECT_PROPERTY_BYTE_OFFSET).cast::<i32>() =
            *this.add(AS_C_TYPE_INFO_SIZE).cast::<i32>();
        {
            let place = this.add(AS_C_TYPE_INFO_SIZE);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(prop_size);
        };
        array::Array::<Ptr>::push_last(
            this.add(AS_C_OBJECT_TYPE_PROPERTIES),
            (&raw mut prop).cast::<u8>(),
        );
        // Make sure the struct holds a reference to the config group where the object is registered
        let mut group: Ptr =
            super::as_scriptengine::as_c_script_engine_find_config_group_for_type_info(
                *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
                super::as_datatype::info(prop.add(AS_C_OBJECT_PROPERTY_TYPE)),
            );
        if !group.is_null() {
            super::as_configgroup::as_c_config_group_add_ref(group);
        }
        // Add reference to object types
        let mut type_value: Ptr = super::as_datatype::info(prop.add(AS_C_OBJECT_PROPERTY_TYPE));
        if (!type_value.is_null()) {
            super::dispatch::c_type_info_add_ref_internal(type_value);
        }
        prop
    }
}

// asCObjectType::ReleaseAllProperties

// internal
#[unsafe(export_name = "_ZN13asCObjectType20ReleaseAllPropertiesEv")]
pub(crate) unsafe extern "C" fn as_c_object_type_release_all_properties(this: Ptr) {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_OBJECT_TYPE_PROPERTIES))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_OBJECT_TYPE_PROPERTIES), n))
                        .cast::<Ptr>())
                    .is_null())
                    {
                        if ((*this.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SCRIPT_OBJECT)
                            != 0u32)
                        {
                            // Release the config group for script classes that are being destroyed
                            let mut group: Ptr =
                                super::as_scriptengine::as_c_script_engine_find_config_group_for_type_info(
                                    *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
                                    super::as_datatype::info(
                                        (*(array::Array::<Ptr>::at(
                                            this.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                            n,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_OBJECT_PROPERTY_TYPE),
                                    ),
                                );
                            if !group.is_null() {
                                super::as_configgroup::as_c_config_group_release(group);
                            }
                            // Release references to objects types
                            let mut type_value: Ptr = super::as_datatype::info(
                                (*(array::Array::<Ptr>::at(
                                    this.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_OBJECT_PROPERTY_TYPE),
                            );
                            if (!type_value.is_null()) {
                                super::dispatch::c_type_info_release_internal(type_value);
                            }
                        } else {
                            // Release template instance types (ref increased by RegisterObjectProperty)
                            let mut type_value_2: Ptr = super::as_datatype::info(
                                (*(array::Array::<Ptr>::at(
                                    this.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_OBJECT_PROPERTY_TYPE),
                            );
                            if (!type_value_2.is_null()) {
                                super::dispatch::c_type_info_release_internal(type_value_2);
                            }
                        }
                        {
                            let mut tmp: Ptr = *(array::Array::<Ptr>::at(
                                this.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                n,
                            ))
                            .cast::<Ptr>();
                            super::records::drop_typed::<0, 24>(
                                *(array::Array::<Ptr>::at(
                                    this.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                    n,
                                ))
                                .cast::<Ptr>(),
                            );
                            as_memory::release(tmp);
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_OBJECT_TYPE_PROPERTIES), (0i32 as u32));
    }
}

// asCObjectType::ReleaseAllFunctions

// internal
#[unsafe(export_name = "_ZN13asCObjectType19ReleaseAllFunctionsEv")]
pub(crate) unsafe extern "C" fn as_c_object_type_release_all_functions(this: Ptr) {
    unsafe {
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
            .cast::<i32>() = 0i32;
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_COPYFACTORY)
            .cast::<i32>() = 0i32;
        {
            let mut a: u32 = (0i32 as u32);
            while (a < array::get_length(
                this.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
            )) {
                {
                    if (!(*(array::Array::<Ptr>::at(
                        (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*(array::Array::<i32>::at(
                            this.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                            a,
                        ))
                        .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        super::as_scriptfunction::as_c_script_function_release_internal(
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                (*(array::Array::<i32>::at(
                                    this.add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                                    a,
                                ))
                                .cast::<i32>() as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                    }
                }
                a = a.wrapping_add(1u32);
            }
        }
        array::Array::<i32>::set_length(
            this.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
            (0i32 as u32),
        );
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
            .cast::<i32>() = 0i32;
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT)
            .cast::<i32>() = 0i32;
        {
            let mut b: u32 = (0i32 as u32);
            while (b < array::get_length(
                this.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
            )) {
                {
                    if (!(*(array::Array::<Ptr>::at(
                        (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*(array::Array::<i32>::at(
                            this.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                            b,
                        ))
                        .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        super::as_scriptfunction::as_c_script_function_release_internal(
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                (*(array::Array::<i32>::at(
                                    this.add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                    b,
                                ))
                                .cast::<i32>() as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                    }
                }
                b = b.wrapping_add(1u32);
            }
        }
        array::Array::<i32>::set_length(
            this.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
            (0i32 as u32),
        );
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*this
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
            .cast::<i32>() = 0i32;
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*this
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY)
            .cast::<i32>() = 0i32;
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*this
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
            .cast::<i32>() = 0i32;
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_COPY)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*this
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_COPY)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_COPY)
            .cast::<i32>() = 0i32;
        {
            let mut c: u32 = (0i32 as u32);
            while (c < array::get_length(this.add(AS_C_OBJECT_TYPE_METHODS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(
                        (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*(array::Array::<i32>::at(this.add(AS_C_OBJECT_TYPE_METHODS), c))
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        super::as_scriptfunction::as_c_script_function_release_internal(
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                (*(array::Array::<i32>::at(this.add(AS_C_OBJECT_TYPE_METHODS), c))
                                    .cast::<i32>() as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                    }
                }
                c = c.wrapping_add(1u32);
            }
        }
        array::Array::<i32>::set_length(this.add(AS_C_OBJECT_TYPE_METHODS), (0i32 as u32));
        {
            let mut d: u32 = (0i32 as u32);
            while (d < array::get_length(this.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE))) {
                {
                    if (!(*(array::Array::<Ptr>::at(
                        this.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                        d,
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        super::as_scriptfunction::as_c_script_function_release_internal(
                            *(array::Array::<Ptr>::at(
                                this.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                                d,
                            ))
                            .cast::<Ptr>(),
                        );
                    }
                }
                d = d.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(
            this.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
            (0i32 as u32),
        );
        // GC behaviours
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*this
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
            .cast::<i32>() = 0i32;
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*this
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
            .cast::<i32>() = 0i32;
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*this
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
            .cast::<i32>() = 0i32;
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*this
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
            .cast::<i32>() = 0i32;
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*this
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
            .cast::<i32>() = 0i32;
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*this
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
            .cast::<i32>() = 0i32;
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*this
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
            .cast::<i32>() = 0i32;
        if (*this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*this
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *this
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
            .cast::<i32>() = 0i32;
    }
}
