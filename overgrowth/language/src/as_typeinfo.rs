//! Altered Rust implementation of AngelScript 2.32 as_typeinfo.cpp.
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
#[path = "typeinfo/lifetime.rs"]
pub(super) mod lifetime;
const AS_C_TYPE_INFO_EXTERNAL_REF_COUNT: usize = 112;
const AS_C_TYPE_INFO_INTERNAL_REF_COUNT: usize = 116;
pub(super) const AS_C_TYPE_INFO_ENGINE: usize = 64;
const AS_C_TYPE_INFO_MODULE: usize = 72;
const AS_C_TYPE_INFO_SIZE: usize = 40;
const AS_C_TYPE_INFO_FLAGS: usize = 48;
const AS_C_TYPE_INFO_TYPE_ID: usize = 44;
const AS_C_TYPE_INFO_SCRIPT_SECTION_IDX: usize = 56;
const AS_C_TYPE_INFO_DECLARED_AT: usize = 60;
const AS_C_TYPE_INFO_ACCESS_MASK: usize = 52;
const AS_C_TYPE_INFO_NAME_SPACE: usize = 32;
const AS_C_SCRIPT_ENGINE_NAME_SPACES: usize = 5256;
const AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK: usize = 5536;
const AS_C_TYPE_INFO_USER_DATA: usize = 80;
pub(super) const AS_C_TYPE_INFO_NAME: usize = 8;
const AS_S_NAME_SPACE_NAME: usize = 0;
const AS_C_CONFIG_GROUP_GROUP_NAME: usize = 0;
const AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS: usize = 5472;
const S_TYPE_INFO_CLEAN_TYPE: usize = 0;
const S_TYPE_INFO_CLEAN_CLEAN_FUNC: usize = 8;
const AS_C_ENUM_TYPE_ENUM_VALUES: usize = 120;
const AS_S_ENUM_VALUE_VALUE: usize = 24;
const AS_S_ENUM_VALUE_NAME: usize = 0;
const AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE: usize = 120;
const AS_C_SCRIPT_FUNCTION_NAME: usize = 72;
const AS_C_SCRIPT_FUNCTION_NAME_SPACE: usize = 280;
const AS_C_SCRIPT_FUNCTION_MODULE: usize = 32;
const AS_C_SCRIPT_FUNCTION_ACCESS_MASK: usize = 276;
const AS_C_FUNCDEF_TYPE_FUNCDEF: usize = 120;
const AS_C_FUNCDEF_TYPE_PARENT_CLASS: usize = 128;
const AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE: usize = 288;
const AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS: usize = 288;
const AS_OBJ_VALUE: u32 = 2u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_LIST_PATTERN: u32 = 33554432u32;
const AS_OBJ_FUNCDEF: u32 = 16777216u32;
const AS_OBJ_ENUM: u32 = 67108864u32;
const AS_OBJ_TYPEDEF: u32 = 268435456u32;
const AS_OBJ_SCRIPT_OBJECT: u32 = 2097152u32;
const AS_OBJ_SHARED: u32 = 4194304u32;
const TT_VOID: u32 = 80u32;
// asCTypeInfo::asCTypeInfo
unsafe fn initialize_as_c_type_info_as_c_type_info(this: Ptr) {
    unsafe {
        super::as_atomic::set(this.add(AS_C_TYPE_INFO_EXTERNAL_REF_COUNT), (0i32 as u32));
        super::as_atomic::set(this.add(AS_C_TYPE_INFO_INTERNAL_REF_COUNT), (1i32 as u32));
        *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() = 0i32;
        *this.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() = (0i32 as u32);
        *this.add(AS_C_TYPE_INFO_TYPE_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(AS_C_TYPE_INFO_SCRIPT_SECTION_IDX).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(AS_C_TYPE_INFO_DECLARED_AT).cast::<i32>() = 0i32;
        *this.add(AS_C_TYPE_INFO_ACCESS_MASK).cast::<u32>() = 4294967295u32;
        *this.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() = null_mut::<u8>();
    }
}

// asCTypeInfo::asCTypeInfo
unsafe fn initialize_as_c_type_info_as_c_type_info_2(this: Ptr, mut in_engine: Ptr) {
    unsafe {
        super::as_atomic::set(this.add(AS_C_TYPE_INFO_EXTERNAL_REF_COUNT), (0i32 as u32));
        super::as_atomic::set(this.add(AS_C_TYPE_INFO_INTERNAL_REF_COUNT), (1i32 as u32));
        *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>() = in_engine;
        *this.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() = 0i32;
        *this.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() = (0i32 as u32);
        *this.add(AS_C_TYPE_INFO_TYPE_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(AS_C_TYPE_INFO_SCRIPT_SECTION_IDX).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(AS_C_TYPE_INFO_DECLARED_AT).cast::<i32>() = 0i32;
        *this.add(AS_C_TYPE_INFO_ACCESS_MASK).cast::<u32>() = 4294967295u32;
        *this.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() = *(array::Array::<Ptr>::at(
            (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
            (0i32 as u32),
        ))
        .cast::<Ptr>();
    }
}

// asCTypeInfo::~asCTypeInfo
unsafe fn destroy_as_c_type_info_as_c_type_info(this: Ptr) {
    unsafe {}
}

// asCTypeInfo::AddRef

// interface
#[unsafe(export_name = "_ZNK11asCTypeInfo6AddRefEv")]
unsafe extern "C" fn as_c_type_info_add_ref(this: Ptr) -> i32 {
    unsafe { (super::as_atomic::increment(this.add(AS_C_TYPE_INFO_EXTERNAL_REF_COUNT)) as i32) }
}

// asCTypeInfo::Release

// interface
#[unsafe(export_name = "_ZNK11asCTypeInfo7ReleaseEv")]
unsafe extern "C" fn as_c_type_info_release(this: Ptr) -> i32 {
    unsafe {
        let mut r: i32 =
            (super::as_atomic::decrement(this.add(AS_C_TYPE_INFO_EXTERNAL_REF_COUNT)) as i32);
        if (r == 0i32) {
            // There are no more external references, if there are also no
            // internal references then it is time to delete the object type
            if (super::as_atomic::get(this.add(AS_C_TYPE_INFO_INTERNAL_REF_COUNT)) == (0i32 as u32))
            {
                {
                    let mut tmp: Ptr = this;
                    super::dynamic::release_type_info(this);
                    as_memory::release(tmp);
                }
            }
        }
        r
    }
}

// asCTypeInfo::AddRefInternal
#[unsafe(export_name = "_ZN11asCTypeInfo14AddRefInternalEv")]
unsafe extern "C" fn as_c_type_info_add_ref_internal(this: Ptr) -> i32 {
    unsafe { (super::as_atomic::increment(this.add(AS_C_TYPE_INFO_INTERNAL_REF_COUNT)) as i32) }
}

// asCTypeInfo::ReleaseInternal
#[unsafe(export_name = "_ZN11asCTypeInfo15ReleaseInternalEv")]
unsafe extern "C" fn as_c_type_info_release_internal(this: Ptr) -> i32 {
    unsafe {
        let mut r: i32 =
            (super::as_atomic::decrement(this.add(AS_C_TYPE_INFO_INTERNAL_REF_COUNT)) as i32);
        if (r == 0i32) {
            // There are no more internal references, if there are also no
            // external references then it is time to delete the object type
            if (super::as_atomic::get(this.add(AS_C_TYPE_INFO_EXTERNAL_REF_COUNT)) == (0i32 as u32))
            {
                {
                    let mut tmp: Ptr = this;
                    super::dynamic::release_type_info(this);
                    as_memory::release(tmp);
                }
            }
        }
        r
    }
}

// asCTypeInfo::GetModule

// interface
#[unsafe(export_name = "_ZNK11asCTypeInfo9GetModuleEv")]
unsafe extern "C" fn as_c_type_info_get_module(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() }
}

// asCTypeInfo::SetUserData
#[unsafe(export_name = "_ZN11asCTypeInfo11SetUserDataEPvm")]
unsafe extern "C" fn as_c_type_info_set_user_data(
    this: Ptr,
    mut data: Ptr,
    mut type_value: u64,
) -> Ptr {
    unsafe {
        super::as_thread::exclusive(
            (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        // It is not intended to store a lot of different types of userdata,
        // so a more complex structure like a associative map would just have
        // more overhead than a simple array.
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_TYPE_INFO_USER_DATA))) {
                {
                    if (*(array::Array::<u64>::at(this.add(AS_C_TYPE_INFO_USER_DATA), n))
                        .cast::<u64>()
                        == type_value)
                    {
                        let mut old_data: Ptr = (*(array::Array::<u64>::at(
                            this.add(AS_C_TYPE_INFO_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>() as Ptr);
                        *(array::Array::<u64>::at(
                            this.add(AS_C_TYPE_INFO_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>() = (data as u64);
                        super::as_thread::release_write(
                            (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return old_data;
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        array::Array::<u64>::push_last(
            this.add(AS_C_TYPE_INFO_USER_DATA),
            (&raw mut type_value).cast::<u8>(),
        );
        {
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            array::Array::<u64>::push_last(
                this.add(AS_C_TYPE_INFO_USER_DATA),
                tmp.put(data as u64),
            );
        }
        super::as_thread::release_write(
            (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        null_mut::<u8>()
    }
}

// asCTypeInfo::GetUserData
#[unsafe(export_name = "_ZNK11asCTypeInfo11GetUserDataEm")]
unsafe extern "C" fn as_c_type_info_get_user_data(this: Ptr, mut type_value: u64) -> Ptr {
    unsafe {
        super::as_thread::shared(
            (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_TYPE_INFO_USER_DATA))) {
                {
                    if (*(array::Array::<u64>::at(this.add(AS_C_TYPE_INFO_USER_DATA), n))
                        .cast::<u64>()
                        == type_value)
                    {
                        super::as_thread::release_read(
                            (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return (*(array::Array::<u64>::at(
                            this.add(AS_C_TYPE_INFO_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>() as Ptr);
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        super::as_thread::release_read(
            (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
        );
        null_mut::<u8>()
    }
}

// asCTypeInfo::GetName

// interface
#[unsafe(export_name = "_ZNK11asCTypeInfo7GetNameEv")]
unsafe extern "C" fn as_c_type_info_get_name(this: Ptr) -> Ptr {
    unsafe { super::as_string::address_const(this.add(AS_C_TYPE_INFO_NAME)) }
}

// asCTypeInfo::GetNamespace

// interface
#[unsafe(export_name = "_ZNK11asCTypeInfo12GetNamespaceEv")]
unsafe extern "C" fn as_c_type_info_get_namespace(this: Ptr) -> Ptr {
    unsafe {
        if (!(*this.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()).is_null()) {
            return super::as_string::address(
                (*this.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()).add(AS_S_NAME_SPACE_NAME),
            );
        }
        null_mut::<u8>()
    }
}

// asCTypeInfo::GetFlags

// interface
#[unsafe(export_name = "_ZNK11asCTypeInfo8GetFlagsEv")]
unsafe extern "C" fn as_c_type_info_get_flags(this: Ptr) -> u32 {
    unsafe { *this.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() }
}

// asCTypeInfo::GetSize

// interface
#[unsafe(export_name = "_ZNK11asCTypeInfo7GetSizeEv")]
unsafe extern "C" fn as_c_type_info_get_size(this: Ptr) -> u32 {
    unsafe { (*this.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() as u32) }
}

// asCTypeInfo::GetTypeId

// interface
#[unsafe(export_name = "_ZNK11asCTypeInfo9GetTypeIdEv")]
unsafe extern "C" fn as_c_type_info_get_type_id(this: Ptr) -> i32 {
    unsafe {
        if (*this.add(AS_C_TYPE_INFO_TYPE_ID).cast::<i32>() == 1i32.wrapping_neg()) {
            // We need a non const pointer to create the asCDataType object.
            // We're not breaking anything here because this function is not
            // modifying the object, so this const cast is safe.
            let mut ot: Ptr = this;
            // The engine will define the typeId for this object type
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                super::as_scriptengine::as_c_script_engine_get_type_id_from_data_type(
                    *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
                    tmp.create(|dst| {
                        super::as_datatype::named(dst, ot, false);
                    }),
                );
            }
        }
        *this.add(AS_C_TYPE_INFO_TYPE_ID).cast::<i32>()
    }
}

// asCTypeInfo::GetEngine

// interface
#[unsafe(export_name = "_ZNK11asCTypeInfo9GetEngineEv")]
unsafe extern "C" fn as_c_type_info_get_engine(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>() }
}

// asCTypeInfo::GetConfigGroup

// interface
#[unsafe(export_name = "_ZNK11asCTypeInfo14GetConfigGroupEv")]
unsafe extern "C" fn as_c_type_info_get_config_group(this: Ptr) -> Ptr {
    unsafe {
        let mut group: Ptr =
            super::as_scriptengine::as_c_script_engine_find_config_group_for_type_info(
                *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
                this,
            );
        if group.is_null() {
            return null_mut::<u8>();
        }
        super::as_string::address(group.add(AS_C_CONFIG_GROUP_GROUP_NAME))
    }
}

// asCTypeInfo::GetAccessMask

// interface
#[unsafe(export_name = "_ZNK11asCTypeInfo13GetAccessMaskEv")]
unsafe extern "C" fn as_c_type_info_get_access_mask(this: Ptr) -> u32 {
    unsafe { *this.add(AS_C_TYPE_INFO_ACCESS_MASK).cast::<u32>() }
}

// asCTypeInfo::GetProperty

// interface
#[unsafe(export_name = "_ZNK11asCTypeInfo11GetPropertyEjPPKcPiPbS4_S3_S4_PjS3_S4_")]
unsafe extern "C" fn as_c_type_info_get_property(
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
        {
            index;
        };
        if (!out_name.is_null()) {
            *out_name.cast::<Ptr>() = null_mut::<u8>();
        }
        if (!out_type_id.is_null()) {
            *out_type_id.cast::<i32>() = 0i32;
        }
        if (!out_is_private.is_null()) {
            *out_is_private.cast::<bool>() = false;
        }
        if (!out_is_protected.is_null()) {
            *out_is_protected.cast::<bool>() = false;
        }
        if (!out_offset.is_null()) {
            *out_offset.cast::<i32>() = 0i32;
        }
        if (!out_is_reference.is_null()) {
            *out_is_reference.cast::<bool>() = false;
        }
        if (!out_access_mask.is_null()) {
            *out_access_mask.cast::<u32>() = (0i32 as u32);
        }
        if (!out_composite_offset.is_null()) {
            *out_composite_offset.cast::<i32>() = 0i32;
        }
        if (!out_is_composite_indirect.is_null()) {
            *out_is_composite_indirect.cast::<bool>() = false;
        }
        1i32.wrapping_neg()
    }
}

// CastToObjectType

// internal
#[unsafe(export_name = "_Z16CastToObjectTypeP11asCTypeInfo")]
pub(crate) unsafe extern "C" fn cast_to_object_type(mut ti: Ptr) -> Ptr {
    unsafe {
        // Allow call on null pointer
        if ti.is_null() {
            return null_mut::<u8>();
        }
        // TODO: type: Should List pattern have its own type class?
        if (((*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
            & ((((AS_OBJ_VALUE as i32) | (AS_OBJ_REF as i32)) | (AS_OBJ_LIST_PATTERN as i32))
                as u32))
            != 0u32)
            && !((*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_FUNCDEF) != 0u32))
        {
            return ti;
        }
        null_mut::<u8>()
    }
}

// CastToEnumType

// internal
#[unsafe(export_name = "_Z14CastToEnumTypeP11asCTypeInfo")]
pub(crate) unsafe extern "C" fn cast_to_enum_type(mut ti: Ptr) -> Ptr {
    unsafe {
        // Allow call on null pointer
        if ti.is_null() {
            return null_mut::<u8>();
        }
        if ((*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_ENUM) != 0u32) {
            return ti;
        }
        null_mut::<u8>()
    }
}

// CastToTypedefType

// internal
#[unsafe(export_name = "_Z17CastToTypedefTypeP11asCTypeInfo")]
pub(crate) unsafe extern "C" fn cast_to_typedef_type(mut ti: Ptr) -> Ptr {
    unsafe {
        // Allow call on null pointer
        if ti.is_null() {
            return null_mut::<u8>();
        }
        if ((*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TYPEDEF) != 0u32) {
            return ti;
        }
        null_mut::<u8>()
    }
}

// CastToFuncdefType

// internal
#[unsafe(export_name = "_Z17CastToFuncdefTypeP11asCTypeInfo")]
pub(crate) unsafe extern "C" fn cast_to_funcdef_type(mut ti: Ptr) -> Ptr {
    unsafe {
        // Allow call on null pointer
        if ti.is_null() {
            return null_mut::<u8>();
        }
        if ((*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_FUNCDEF) != 0u32) {
            return ti;
        }
        null_mut::<u8>()
    }
}

// asCTypeInfo::CleanUserData

// internal
#[unsafe(export_name = "_ZN11asCTypeInfo13CleanUserDataEv")]
pub(crate) unsafe extern "C" fn as_c_type_info_clean_user_data(this: Ptr) {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_TYPE_INFO_USER_DATA))) {
                {
                    if (*(array::Array::<u64>::at(
                        this.add(AS_C_TYPE_INFO_USER_DATA),
                        n.wrapping_add(1i32 as u32),
                    ))
                    .cast::<u64>()
                        != 0u64)
                    {
                        {
                            let mut c: u32 = (0i32 as u32);
                            while (c < array::get_length(
                                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS),
                            )) {
                                {
                                    if (*((super::array::raw_at::<16>(
                                        (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                                            .add(AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS),
                                        c,
                                    ))
                                    .add(S_TYPE_INFO_CLEAN_TYPE))
                                    .cast::<u64>()
                                        == *(array::Array::<u64>::at(
                                            this.add(AS_C_TYPE_INFO_USER_DATA),
                                            n,
                                        ))
                                        .cast::<u64>())
                                    {
                                        std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr) -> ()>(
                                            *((super::array::raw_at::<16>(
                                                (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>())
                                                    .add(AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS),
                                                c,
                                            ))
                                            .add(S_TYPE_INFO_CLEAN_CLEAN_FUNC))
                                            .cast::<Ptr>(),
                                        )(this);
                                    }
                                }
                                c = c.wrapping_add(1u32);
                            }
                        }
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        array::Array::<u64>::set_length(this.add(AS_C_TYPE_INFO_USER_DATA), (0i32 as u32));
    }
}

// asCTypeInfo::IsShared

// internal
#[unsafe(export_name = "_ZNK11asCTypeInfo8IsSharedEv")]
pub(crate) unsafe extern "C" fn as_c_type_info_is_shared(this: Ptr) -> bool {
    unsafe {
        // Types that can be declared by scripts need to have the explicit flag asOBJ_SHARED
        if ((*this.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
            & (((AS_OBJ_SCRIPT_OBJECT as i32) | (AS_OBJ_ENUM as i32)) as u32))
            != 0u32)
        {
            return (*this.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SHARED) != 0u32;
        }
        // Otherwise we assume the type to be shared
        true
    }
}

// asCEnumType::~asCEnumType
unsafe fn destroy_as_c_enum_type_as_c_enum_type(this: Ptr) {
    unsafe {
        let mut n: u32 = 0u32;
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_ENUM_TYPE_ENUM_VALUES))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_ENUM_TYPE_ENUM_VALUES), n))
                        .cast::<Ptr>())
                    .is_null())
                    {
                        let mut tmp: Ptr =
                            *(array::Array::<Ptr>::at(this.add(AS_C_ENUM_TYPE_ENUM_VALUES), n))
                                .cast::<Ptr>();
                        super::records::drop_name::<0>(
                            *(array::Array::<Ptr>::at(this.add(AS_C_ENUM_TYPE_ENUM_VALUES), n))
                                .cast::<Ptr>(),
                        );
                        as_memory::release(tmp);
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_ENUM_TYPE_ENUM_VALUES), (0i32 as u32));
    }
}

// asCEnumType::GetEnumValueCount

// interface
#[unsafe(export_name = "_ZNK11asCEnumType17GetEnumValueCountEv")]
unsafe extern "C" fn as_c_enum_type_get_enum_value_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_ENUM_TYPE_ENUM_VALUES)) }
}

// asCEnumType::GetEnumValueByIndex

// interface
#[unsafe(export_name = "_ZNK11asCEnumType19GetEnumValueByIndexEjPi")]
unsafe extern "C" fn as_c_enum_type_get_enum_value_by_index(
    this: Ptr,
    mut index: u32,
    mut out_value: Ptr,
) -> Ptr {
    unsafe {
        if (!out_value.is_null()) {
            *out_value.cast::<i32>() = 0i32;
        }
        if (index >= array::get_length(this.add(AS_C_ENUM_TYPE_ENUM_VALUES))) {
            return null_mut::<u8>();
        }
        if (!out_value.is_null()) {
            *out_value.cast::<i32>() =
                *((*(array::Array::<Ptr>::at(this.add(AS_C_ENUM_TYPE_ENUM_VALUES), index))
                    .cast::<Ptr>())
                .add(AS_S_ENUM_VALUE_VALUE))
                .cast::<i32>();
        }
        super::as_string::address(
            (*(array::Array::<Ptr>::at(this.add(AS_C_ENUM_TYPE_ENUM_VALUES), index)).cast::<Ptr>())
                .add(AS_S_ENUM_VALUE_NAME),
        )
    }
}

// asCTypedefType::~asCTypedefType
unsafe fn destroy_as_c_typedef_type_as_c_typedef_type(this: Ptr) {
    unsafe {
        super::dispatch::c_typedef_type_destroy_internal(this);
    }
}

// asCTypedefType::DestroyInternal
#[unsafe(export_name = "_ZN14asCTypedefType15DestroyInternalEv")]
unsafe extern "C" fn as_c_typedef_type_destroy_internal(this: Ptr) {
    unsafe {
        if (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>()).is_null() {
            return;
        }
        // Release the object types held by the alias
        if (!(super::as_datatype::info(this.add(AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE))).is_null()) {
            super::dispatch::c_type_info_release_internal(super::as_datatype::info(
                this.add(AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE),
            ));
        }
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                this.add(AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE),
                tmp.create(|dst| {
                    super::as_datatype::primitive(dst, TT_VOID, false);
                }),
            );
        }
        self::as_c_type_info_clean_user_data(this);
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

// asCTypedefType::GetTypedefTypeId

// interface
#[unsafe(export_name = "_ZNK14asCTypedefType16GetTypedefTypeIdEv")]
unsafe extern "C" fn as_c_typedef_type_get_typedef_type_id(this: Ptr) -> i32 {
    unsafe {
        super::as_scriptengine::as_c_script_engine_get_type_id_from_data_type(
            *this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>(),
            this.add(AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE),
        )
    }
}

// asCFuncdefType::asCFuncdefType
unsafe fn initialize_as_c_funcdef_type_as_c_funcdef_type(this: Ptr, mut en: Ptr, mut func: Ptr) {
    unsafe {
        // A function pointer is special kind of reference type
        *this.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() = ((((AS_OBJ_REF as i32)
            | (AS_OBJ_FUNCDEF as i32))
            | (if super::dispatch::c_script_function_is_shared(func) {
                (AS_OBJ_SHARED as i32)
            } else {
                0i32
            })) as u32);
        super::as_string::assign_copy(
            this.add(AS_C_TYPE_INFO_NAME),
            func.add(AS_C_SCRIPT_FUNCTION_NAME),
        );
        *this.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() =
            *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>();
        *this.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() =
            *func.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>();
        *this.add(AS_C_TYPE_INFO_ACCESS_MASK).cast::<u32>() =
            *func.add(AS_C_SCRIPT_FUNCTION_ACCESS_MASK).cast::<u32>();
        *this.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>() = func;
        *this.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>() = null_mut::<u8>();
        *func.add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE).cast::<Ptr>() = this;
    }
}

// asCFuncdefType::~asCFuncdefType
unsafe fn destroy_as_c_funcdef_type_as_c_funcdef_type(this: Ptr) {
    unsafe {
        super::dispatch::c_funcdef_type_destroy_internal(this);
    }
}

// asCFuncdefType::DestroyInternal
#[unsafe(export_name = "_ZN14asCFuncdefType15DestroyInternalEv")]
unsafe extern "C" fn as_c_funcdef_type_destroy_internal(this: Ptr) {
    unsafe {
        if (*this.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>()).is_null() {
            return;
        }
        // Release the funcdef
        if (!(*this.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>()).is_null()) {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *this.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>(),
            );
        }
        *this.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>() = null_mut::<u8>();
        // Detach from parent class
        if (!(*this.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>()).is_null()) {
            {
                let mut tmp = std::pin::pin!(Storage::<8>::new(None));
                array::Array::<Ptr>::remove_value(
                    (*this.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>())
                        .add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                    tmp.put(this),
                );
            }
            *this.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>() = null_mut::<u8>();
        }
        self::as_c_type_info_clean_user_data(this);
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

// asCFuncdefType::GetFuncdefSignature

// interface
#[unsafe(export_name = "_ZNK14asCFuncdefType19GetFuncdefSignatureEv")]
unsafe extern "C" fn as_c_funcdef_type_get_funcdef_signature(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>() }
}

// asCFuncdefType::GetParentType

// interface
#[unsafe(export_name = "_ZNK14asCFuncdefType13GetParentTypeEv")]
unsafe extern "C" fn as_c_funcdef_type_get_parent_type(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>() }
}
