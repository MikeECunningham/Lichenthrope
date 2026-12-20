//! Altered Rust implementation of AngelScript 2.32 as_datatype.cpp.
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
const AS_C_DATA_TYPE_TOKEN_TYPE: usize = 0;
const AS_C_DATA_TYPE_TYPE_INFO: usize = 8;
const AS_C_TYPE_INFO_NAME_SPACE: usize = 32;
const AS_S_NAME_SPACE_NAME: usize = 0;
const AS_C_FUNCDEF_TYPE_PARENT_CLASS: usize = 128;
const AS_C_TYPE_INFO_NAME: usize = 8;
const AS_C_TYPE_INFO_ENGINE: usize = 64;
const AS_C_SCRIPT_ENGINE_EP: usize = 5592;
const EXPAND_DEFAULT_ARRAY_TO_TEMPLATE: usize = 32;
const AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES: usize = 448;
const AS_C_TYPE_INFO_FLAGS: usize = 48;
const AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE: usize = 128;
const AS_C_OBJECT_TYPE_BEH: usize = 320;
const AS_S_TYPE_BEHAVIOUR_FACTORIES: usize = 64;
const AS_S_TYPE_BEHAVIOUR_CONSTRUCT: usize = 12;
const AS_S_TYPE_BEHAVIOUR_FACTORY: usize = 0;
const AS_S_TYPE_BEHAVIOUR_COPY: usize = 24;
const AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT: usize = 16;
const AS_S_TYPE_BEHAVIOUR_COPYFACTORY: usize = 8;
const AS_C_TYPE_INFO_SIZE: usize = 40;
const TT_UNRECOGNIZED_TOKEN: u32 = 0u32;
const TT_IDENTIFIER: u32 = 5u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_TEMPLATE_SUBTYPE: u32 = 134217728u32;
const AS_OBJ_ASHANDLE: u32 = 128u32;
const AS_OBJ_FUNCDEF: u32 = 16777216u32;
const AS_OBJ_NOHANDLE: u32 = 16u32;
const AS_OBJ_SCOPED: u32 = 32u32;
const AS_INVALID_TYPE: i32 = -12i32;
const AS_OBJ_ABSTRACT: u32 = 536870912u32;
const AS_OBJ_POD: u32 = 8u32;
const AS_OBJ_TEMPLATE: u32 = 64u32;
const AS_OBJ_SCRIPT_OBJECT: u32 = 2097152u32;
const TT_INT: u32 = 68u32;
const TT_INT8: u32 = 69u32;
const TT_INT16: u32 = 70u32;
const TT_INT64: u32 = 71u32;
const TT_U_INT: u32 = 75u32;
const TT_U_INT8: u32 = 76u32;
const TT_U_INT16: u32 = 77u32;
const TT_U_INT64: u32 = 78u32;
const TT_FLOAT: u32 = 79u32;
const TT_DOUBLE: u32 = 92u32;
const TT_BOOL: u32 = 65u32;
const TT_VOID: u32 = 80u32;
const TT_QUESTION: u32 = 59u32;
const AS_OBJ_ENUM: u32 = 67108864u32;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {
        #[link_name = "_ZN12asCTokenizer13GetDefinitionEi"]
        pub(super) fn as_c_tokenizer_get_definition(a0: i32) -> Ptr;
    }
}
// The token and pointer are separated by alignment padding. Transfer only
// initialized members and the seven declared flags, never the padding.
#[inline]
pub(crate) unsafe fn token(this: Ptr) -> u32 {
    unsafe { this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>().read() }
}
#[inline]
pub(crate) unsafe fn set_token(this: Ptr, value: u32) {
    unsafe {
        this.add(AS_C_DATA_TYPE_TOKEN_TYPE)
            .cast::<u32>()
            .write(value)
    }
}
#[inline]
pub(crate) unsafe fn info(this: Ptr) -> Ptr {
    unsafe { this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>().read() }
}
#[inline]
pub(crate) unsafe fn set_info(this: Ptr, value: Ptr) {
    unsafe {
        this.add(AS_C_DATA_TYPE_TYPE_INFO)
            .cast::<Ptr>()
            .write(value)
    }
}
#[inline]
pub(crate) unsafe fn reference(this: Ptr) -> bool {
    unsafe { bit(this, DATA_IS_REFERENCE) }
}
#[inline]
pub(crate) unsafe fn object_handle(this: Ptr) -> bool {
    unsafe { bit(this, DATA_IS_OBJECT_HANDLE) }
}
#[inline]
pub(crate) unsafe fn is_auto(this: Ptr) -> bool {
    unsafe { bit(this, DATA_IS_AUTO) }
}
pub(crate) unsafe fn handle_to_auto(this: Ptr) -> bool {
    unsafe { is_auto(this) && object_handle(this) }
}
pub(crate) unsafe fn handle_to_as_handle(this: Ptr) -> bool {
    unsafe { bit(this, DATA_IS_HANDLE_TO_AS_HANDLE_TYPE) }
}
pub(crate) unsafe fn if_const(this: Ptr) -> bool {
    unsafe { bit(this, DATA_IF_HANDLE_THEN_CONST) }
}
pub(crate) unsafe fn set_if_const(this: Ptr, value: bool) {
    unsafe {
        put_bit(this, DATA_IF_HANDLE_THEN_CONST, value);
    }
}
pub(crate) unsafe fn any_type(this: Ptr) -> bool {
    unsafe { token(this) == TT_QUESTION }
}

#[unsafe(export_name = "_ZN11asCDataTypeC1Ev")]
pub(crate) unsafe extern "C" fn init(this: Ptr) {
    unsafe {
        set_token(this, TT_UNRECOGNIZED_TOKEN);
        set_info(this, NULL);
        this.add(DATA_IS_REFERENCE / 8).write(0);
    }
}

#[unsafe(export_name = "_ZN11asCDataTypeC1ERKS_")]
pub(crate) unsafe extern "C" fn init_from(this: Ptr, source: Ptr) {
    unsafe {
        set_token(this, token(source));
        set_info(this, info(source));
        let flags = DATA_IS_REFERENCE / 8;
        this.add(flags).write(source.add(flags).read() & 0x7f);
    }
}

#[unsafe(export_name = "_ZN11asCDataTypeC2Ev")]
unsafe extern "C" fn base_init(this: Ptr) {
    unsafe { init(this) }
}
#[unsafe(export_name = "_ZN11asCDataTypeC2ERKS_")]
unsafe extern "C" fn base_init_from(this: Ptr, source: Ptr) {
    unsafe { init_from(this, source) }
}
#[unsafe(export_name = "_ZN11asCDataTypeD1Ev")]
pub(crate) unsafe extern "C" fn destroy(_: Ptr) {}
#[unsafe(export_name = "_ZN11asCDataTypeD2Ev")]
unsafe extern "C" fn base_destroy(_: Ptr) {}

// SDK value returns construct the caller’s output object. Internal callers
// already own the storage and need no second object or return pointer.
pub(crate) unsafe fn primitive(dst: Ptr, kind: u32, read_only: bool) {
    unsafe {
        as_c_data_type_create_primitive(dst, kind, read_only);
    }
}
pub(crate) unsafe fn named(dst: Ptr, ti: Ptr, read_only: bool) {
    unsafe {
        as_c_data_type_create_type(dst, ti, read_only);
    }
}
pub(crate) unsafe fn object(dst: Ptr, ti: Ptr, read_only: bool) {
    unsafe {
        as_c_data_type_create_object_handle(dst, ti, read_only);
    }
}
pub(crate) unsafe fn automatic(dst: Ptr, read_only: bool) {
    unsafe {
        as_c_data_type_create_auto(dst, read_only);
    }
}
pub(crate) unsafe fn null_handle(dst: Ptr) {
    unsafe {
        as_c_data_type_create_null_handle(dst);
    }
}
pub(crate) unsafe fn first_subtype(dst: Ptr, this: Ptr) {
    unsafe {
        as_c_data_type_get_sub_type(dst, this, 0);
    }
}
pub(crate) unsafe fn make_handle(this: Ptr, value: bool) -> i32 {
    unsafe { as_c_data_type_make_handle(this, value, false) }
}
pub(crate) unsafe fn format_local(dst: Ptr, this: Ptr, scope: Ptr) {
    unsafe {
        as_c_data_type_format(dst, this, scope, false);
    }
}
pub(crate) unsafe fn format_full(dst: Ptr, this: Ptr, scope: Ptr, qualified: bool) {
    unsafe {
        as_c_data_type_format(dst, this, scope, qualified);
    }
}

// asCDataType::IsValid
#[unsafe(export_name = "_ZNK11asCDataType7IsValidEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_valid(this: Ptr) -> bool {
    unsafe {
        if (((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
            == (TT_UNRECOGNIZED_TOKEN as i32))
            && !bit(this, DATA_IS_OBJECT_HANDLE))
        {
            return false;
        }
        true
    }
}

// asCDataType::CreateType
#[unsafe(export_name = "_ZN11asCDataType10CreateTypeEP11asCTypeInfob")]
unsafe extern "C" fn as_c_data_type_create_type(
    output: Ptr,
    mut ti: Ptr,
    mut is_const: bool,
) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(self::destroy)));
        let dt = dt_storage.create(|dst| {
            self::init(dst);
        });
        *dt.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() = TT_IDENTIFIER;
        *dt.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>() = ti;
        put_bit(dt, DATA_IS_READ_ONLY, is_const);
        self::init_from(output, dt);
        output
    }
}

// asCDataType::CreateAuto
#[unsafe(export_name = "_ZN11asCDataType10CreateAutoEb")]
unsafe extern "C" fn as_c_data_type_create_auto(output: Ptr, mut is_const: bool) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(self::destroy)));
        let dt = dt_storage.create(|dst| {
            self::init(dst);
        });
        *dt.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() = TT_IDENTIFIER;
        put_bit(dt, DATA_IS_READ_ONLY, is_const);
        put_bit(dt, DATA_IS_AUTO, true);
        self::init_from(output, dt);
        output
    }
}

// asCDataType::CreateObjectHandle
#[unsafe(export_name = "_ZN11asCDataType18CreateObjectHandleEP11asCTypeInfob")]
unsafe extern "C" fn as_c_data_type_create_object_handle(
    output: Ptr,
    mut ot: Ptr,
    mut is_const: bool,
) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(self::destroy)));
        let dt = dt_storage.create(|dst| {
            self::init(dst);
        });

        *dt.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() = TT_IDENTIFIER;
        *dt.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>() = ot;
        put_bit(dt, DATA_IS_OBJECT_HANDLE, true);
        put_bit(dt, DATA_IS_CONST_HANDLE, is_const);
        self::init_from(output, dt);
        output
    }
}

// asCDataType::CreatePrimitive
#[unsafe(export_name = "_ZN11asCDataType15CreatePrimitiveE10eTokenTypeb")]
unsafe extern "C" fn as_c_data_type_create_primitive(
    output: Ptr,
    mut tt: u32,
    mut is_const: bool,
) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(self::destroy)));
        let dt = dt_storage.create(|dst| {
            self::init(dst);
        });
        *dt.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() = tt;
        put_bit(dt, DATA_IS_READ_ONLY, is_const);
        self::init_from(output, dt);
        output
    }
}

// asCDataType::CreateNullHandle
#[unsafe(export_name = "_ZN11asCDataType16CreateNullHandleEv")]
unsafe extern "C" fn as_c_data_type_create_null_handle(output: Ptr) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(self::destroy)));
        let dt = dt_storage.create(|dst| {
            self::init(dst);
        });
        *dt.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() = TT_UNRECOGNIZED_TOKEN;
        put_bit(dt, DATA_IS_READ_ONLY, true);
        put_bit(dt, DATA_IS_OBJECT_HANDLE, true);
        put_bit(dt, DATA_IS_CONST_HANDLE, true);
        self::init_from(output, dt);
        output
    }
}

// asCDataType::IsNullHandle
#[unsafe(export_name = "_ZNK11asCDataType12IsNullHandleEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_null_handle(this: Ptr) -> bool {
    unsafe {
        if ((((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
            == (TT_UNRECOGNIZED_TOKEN as i32))
            && (*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null())
            && bit(this, DATA_IS_OBJECT_HANDLE))
        {
            return true;
        }
        false
    }
}

// asCDataType::Format
#[unsafe(export_name = "_ZNK11asCDataType6FormatEP12asSNameSpaceb")]
unsafe extern "C" fn as_c_data_type_format(
    output: Ptr,
    this: Ptr,
    mut curr_ns: Ptr,
    mut include_namespace: bool,
) -> Ptr {
    unsafe {
        if self::as_c_data_type_is_null_handle(this) {
            super::as_string::from_c(output, c_text(c"<null handle>"));
            return output;
        }
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::init(dst);
        });
        if bit(this, DATA_IS_READ_ONLY) {
            super::as_string::assign_c(str_value, c_text(c"const "));
        }
        // If the type is not declared in the current namespace, then the namespace
        // must always be informed to guarantee that the correct type is informed
        if (include_namespace
            || (!(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()
                && (*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                .cast::<Ptr>()
                    != curr_ns)))
        {
            if ((!(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()
                && !(*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                .cast::<Ptr>())
                .is_null())
                && super::as_string::ne_c(
                    (*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME_SPACE))
                    .cast::<Ptr>())
                    .add(AS_S_NAME_SPACE_NAME),
                    c_text(c""),
                ))
            {
                {
                    let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    super::as_string::append_string(
                        str_value,
                        tmp.create(|dst| {
                            super::as_string::join_right(
                                dst,
                                (*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                                .cast::<Ptr>())
                                .add(AS_S_NAME_SPACE_NAME),
                                c_text(c"::"),
                            );
                        }),
                    );
                }
            }
        }
        if (!(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()
            && (*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                .add(AS_C_TYPE_INFO_NAME_SPACE))
            .cast::<Ptr>())
            .is_null())
        {
            // If funcDef->nameSpace is null it means the funcDef was declared as member of
            // another type, in which case the scope should be built with the name of that type
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                super::as_string::append_string(
                    str_value,
                    tmp_2.create(|dst| {
                        super::as_string::join_right(
                            dst,
                            (*((super::as_typeinfo::cast_to_funcdef_type(
                                *this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>(),
                            ))
                            .add(AS_C_FUNCDEF_TYPE_PARENT_CLASS))
                            .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_NAME),
                            c_text(c"::"),
                        );
                    }),
                );
            }
        }
        if ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) != (TT_IDENTIFIER as i32)) {
            super::as_string::append_c(
                str_value,
                ffi::as_c_tokenizer_get_definition(
                    (*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32),
                ),
            );
        } else {
            if ((self::as_c_data_type_is_array_type(this)
                && !(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null())
                && !(*(((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_ENGINE))
                .cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_EP))
                .add(EXPAND_DEFAULT_ARRAY_TO_TEMPLATE))
                .cast::<bool>()))
            {
                let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(
                    *this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>(),
                );

                {
                    let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    super::as_string::append_string(
                        str_value,
                        tmp_3.create(|dst| {
                            self::format_full(
                                dst,
                                array::Array::<array::DataType>::at(
                                    ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                    (0i32 as u32),
                                ),
                                curr_ns,
                                include_namespace,
                            );
                        }),
                    );
                }
                super::as_string::append_c(str_value, c_text(c"[]"));
            } else {
                if (!(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()) {
                    super::as_string::append_string(
                        str_value,
                        (*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_NAME),
                    );
                    let mut ot_2: Ptr = super::as_typeinfo::cast_to_object_type(
                        *this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>(),
                    );
                    if (!ot_2.is_null()
                        && (array::get_length(ot_2.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES))
                            > (0i32 as u32)))
                    {
                        super::as_string::append_c(str_value, c_text(c"<"));
                        {
                            let mut subtype_index: u32 = (0i32 as u32);
                            while (subtype_index
                                < array::get_length(ot_2.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES)))
                            {
                                {
                                    {
                                        let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        super::as_string::append_string(
                                            str_value,
                                            tmp_4.create(|dst| {
                                                self::format_full(
                                                    dst,
                                                    array::Array::<array::DataType>::at(
                                                        ot_2.add(
                                                            AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES,
                                                        ),
                                                        subtype_index,
                                                    ),
                                                    curr_ns,
                                                    include_namespace,
                                                );
                                            }),
                                        );
                                    }
                                    if (subtype_index
                                        != (array::get_length(
                                            ot_2.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                        ))
                                        .wrapping_sub(1i32 as u32))
                                    {
                                        super::as_string::append_c(str_value, c_text(c","));
                                    }
                                }
                                subtype_index = subtype_index.wrapping_add(1u32);
                            }
                        }
                        super::as_string::append_c(str_value, c_text(c">"));
                    }
                } else {
                    if bit(this, DATA_IS_AUTO) {
                        super::as_string::append_c(str_value, c_text(c"<auto>"));
                    } else {
                        super::as_string::assign_c(str_value, c_text(c"<unknown>"));
                    }
                }
            }
        }
        if bit(this, DATA_IS_OBJECT_HANDLE) {
            super::as_string::append_c(str_value, c_text(c"@"));
            if bit(this, DATA_IS_CONST_HANDLE) {
                super::as_string::append_c(str_value, c_text(c"const"));
            }
        }
        if bit(this, DATA_IS_REFERENCE) {
            super::as_string::append_c(str_value, c_text(c"&"));
        }
        super::as_string::take(output, str_value);
        output
    }
}

// asCDataType::operator=
#[unsafe(export_name = "_ZN11asCDataTypeaSERKS_")]
pub(crate) unsafe extern "C" fn as_c_data_type_assign(this: Ptr, mut dt: Ptr) -> Ptr {
    unsafe {
        *this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() =
            *dt.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>();
        put_bit(this, DATA_IS_REFERENCE, bit(dt, DATA_IS_REFERENCE));
        *this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>() =
            *dt.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>();
        put_bit(this, DATA_IS_READ_ONLY, bit(dt, DATA_IS_READ_ONLY));
        put_bit(this, DATA_IS_OBJECT_HANDLE, bit(dt, DATA_IS_OBJECT_HANDLE));
        put_bit(this, DATA_IS_CONST_HANDLE, bit(dt, DATA_IS_CONST_HANDLE));
        put_bit(this, DATA_IS_AUTO, bit(dt, DATA_IS_AUTO));
        put_bit(
            this,
            DATA_IS_HANDLE_TO_AS_HANDLE_TYPE,
            bit(dt, DATA_IS_HANDLE_TO_AS_HANDLE_TYPE),
        );
        put_bit(
            this,
            DATA_IF_HANDLE_THEN_CONST,
            bit(dt, DATA_IF_HANDLE_THEN_CONST),
        );
        this
    }
}

// asCDataType::MakeHandle
#[unsafe(export_name = "_ZN11asCDataType10MakeHandleEbb")]
pub(crate) unsafe extern "C" fn as_c_data_type_make_handle(
    this: Ptr,
    mut b: bool,
    mut accept_handle_for_scope: bool,
) -> i32 {
    unsafe {
        if (!b) {
            put_bit(this, DATA_IS_OBJECT_HANDLE, false);
            put_bit(this, DATA_IS_CONST_HANDLE, false);
            put_bit(this, DATA_IS_HANDLE_TO_AS_HANDLE_TYPE, false);
        } else {
            if bit(this, DATA_IS_AUTO) {
                put_bit(this, DATA_IS_OBJECT_HANDLE, true);
            } else {
                if (!bit(this, DATA_IS_OBJECT_HANDLE)) {
                    // Only reference types are allowed to be handles,
                    // but not nohandle reference types, and not scoped references
                    // (except when returned from registered function)
                    // funcdefs are special reference types and support handles
                    // value types with asOBJ_ASHANDLE are treated as a handle
                    if ((((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()
                        || !(((((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_FLAGS))
                        .cast::<u32>()
                            & AS_OBJ_REF)
                            != 0u32)
                            || ((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_FLAGS))
                            .cast::<u32>()
                                & AS_OBJ_TEMPLATE_SUBTYPE)
                                != 0u32))
                            || ((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_FLAGS))
                            .cast::<u32>()
                                & AS_OBJ_ASHANDLE)
                                != 0u32))
                            || ((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_FLAGS))
                            .cast::<u32>()
                                & AS_OBJ_FUNCDEF)
                                != 0u32)))
                        || ((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_FLAGS))
                        .cast::<u32>()
                            & AS_OBJ_NOHANDLE)
                            != 0u32))
                        || (((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_FLAGS))
                        .cast::<u32>()
                            & AS_OBJ_SCOPED)
                            != 0u32)
                            && !accept_handle_for_scope))
                    {
                        return 1i32.wrapping_neg();
                    }
                    put_bit(this, DATA_IS_OBJECT_HANDLE, b);
                    put_bit(this, DATA_IS_CONST_HANDLE, false);
                    // ASHANDLE supports being handle, but as it really is a value type it will not be marked as a handle
                    if ((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_FLAGS))
                    .cast::<u32>()
                        & AS_OBJ_ASHANDLE)
                        != 0u32)
                    {
                        put_bit(this, DATA_IS_OBJECT_HANDLE, false);
                        put_bit(this, DATA_IS_HANDLE_TO_AS_HANDLE_TYPE, true);
                    }
                }
            }
        }
        0i32
    }
}

// asCDataType::MakeArray
#[unsafe(export_name = "_ZN11asCDataType9MakeArrayEP15asCScriptEngineP9asCModule")]
pub(crate) unsafe extern "C" fn as_c_data_type_make_array(
    this: Ptr,
    mut engine: Ptr,
    mut module: Ptr,
) -> i32 {
    unsafe {
        if (*engine
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE)
            .cast::<Ptr>())
        .is_null()
        {
            return AS_INVALID_TYPE;
        }
        let mut tmp_is_read_only: bool = bit(this, DATA_IS_READ_ONLY);
        put_bit(this, DATA_IS_READ_ONLY, false);
        let mut sub_types_storage = std::pin::pin!(Storage::<32>::new(Some(
            array::Array::<array::DataType>::destroy
        )));
        let sub_types = sub_types_storage.create(|dst| {
            array::init(dst);
        });
        array::Array::<array::DataType>::push_last(sub_types, this);
        let mut at: Ptr = super::as_scriptengine::as_c_script_engine_get_template_instance_type(
            engine,
            *engine
                .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE)
                .cast::<Ptr>(),
            sub_types,
            module,
        );
        put_bit(this, DATA_IS_READ_ONLY, tmp_is_read_only);
        put_bit(this, DATA_IS_OBJECT_HANDLE, false);
        put_bit(this, DATA_IS_CONST_HANDLE, false);
        *this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>() = at;
        *this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() = TT_IDENTIFIER;
        0i32
    }
}

// asCDataType::MakeReference
#[unsafe(export_name = "_ZN11asCDataType13MakeReferenceEb")]
pub(crate) unsafe extern "C" fn as_c_data_type_make_reference(this: Ptr, mut b: bool) -> i32 {
    unsafe {
        put_bit(this, DATA_IS_REFERENCE, b);
        0i32
    }
}

// asCDataType::MakeReadOnly
#[unsafe(export_name = "_ZN11asCDataType12MakeReadOnlyEb")]
pub(crate) unsafe extern "C" fn as_c_data_type_make_read_only(this: Ptr, mut b: bool) -> i32 {
    unsafe {
        if bit(this, DATA_IS_OBJECT_HANDLE) {
            put_bit(this, DATA_IS_CONST_HANDLE, b);
            return 0i32;
        }
        put_bit(this, DATA_IS_READ_ONLY, b);
        0i32
    }
}

// asCDataType::MakeHandleToConst
#[unsafe(export_name = "_ZN11asCDataType17MakeHandleToConstEb")]
pub(crate) unsafe extern "C" fn as_c_data_type_make_handle_to_const(this: Ptr, mut b: bool) -> i32 {
    unsafe {
        if (!bit(this, DATA_IS_OBJECT_HANDLE)) {
            return 1i32.wrapping_neg();
        }
        put_bit(this, DATA_IS_READ_ONLY, b);
        0i32
    }
}

// asCDataType::SupportHandles
#[unsafe(export_name = "_ZNK11asCDataType14SupportHandlesEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_support_handles(this: Ptr) -> bool {
    unsafe {
        if (((!(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()
            && ((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                .add(AS_C_TYPE_INFO_FLAGS))
            .cast::<u32>()
                & ((((AS_OBJ_REF as i32) | (AS_OBJ_ASHANDLE as i32)) | (AS_OBJ_FUNCDEF as i32))
                    as u32))
                != 0u32))
            && !((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                .add(AS_C_TYPE_INFO_FLAGS))
            .cast::<u32>()
                & AS_OBJ_NOHANDLE)
                != 0u32))
            && !bit(this, DATA_IS_OBJECT_HANDLE))
        {
            return true;
        }
        false
    }
}

// asCDataType::CanBeInstantiated
#[unsafe(export_name = "_ZNK11asCDataType17CanBeInstantiatedEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_can_be_instantiated(this: Ptr) -> bool {
    unsafe {
        if (self::as_c_data_type_get_size_on_stack_d_words(this) == 0i32) {
            return false;
        }
        if (!self::as_c_data_type_is_object(this) && !self::as_c_data_type_is_funcdef(this)) {
            return true;
        }
        if self::as_c_data_type_is_null_handle(this) {
            return false;
        }
        if (self::object_handle(this)
            && !((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                .add(AS_C_TYPE_INFO_FLAGS))
            .cast::<u32>()
                & AS_OBJ_NOHANDLE)
                != 0u32))
        {
            return true;
        }
        // Funcdefs cannot be instantiated without being handles
        // The exception being delegates, but these can only be created as temporary objects
        if self::as_c_data_type_is_funcdef(this) {
            return false;
        }
        let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(
            *this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>(),
        );
        if ((!ot.is_null() && ((*ot.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_REF) != 0u32))
            && (array::get_length(
                ot.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
            ) == (0i32 as u32)))
        {
            return false;
        }
        if ((!ot.is_null()
            && ((*ot.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_ABSTRACT) != 0u32))
            && !self::object_handle(this))
        {
            return false;
        }
        true
    }
}

// asCDataType::IsAbstractClass
#[unsafe(export_name = "_ZNK11asCDataType15IsAbstractClassEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_abstract_class(this: Ptr) -> bool {
    unsafe {
        !(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()
            && ((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).add(AS_C_TYPE_INFO_FLAGS))
                .cast::<u32>()
                & AS_OBJ_ABSTRACT)
                != 0u32)
    }
}

// asCDataType::IsInterface
#[unsafe(export_name = "_ZNK11asCDataType11IsInterfaceEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_interface(this: Ptr) -> bool {
    unsafe {
        if (*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null() {
            return false;
        }
        let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(
            *this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>(),
        );
        (!ot.is_null() && super::as_objecttype::as_c_object_type_is_interface(ot))
    }
}

// asCDataType::CanBeCopied
#[unsafe(export_name = "_ZNK11asCDataType11CanBeCopiedEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_can_be_copied(this: Ptr) -> bool {
    unsafe {
        // All primitives can be copied
        if self::as_c_data_type_is_primitive(this) {
            return true;
        }
        // Plain-old-data structures can always be copied
        if ((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).add(AS_C_TYPE_INFO_FLAGS))
            .cast::<u32>()
            & AS_OBJ_POD)
            != 0u32)
        {
            return true;
        }
        // It must be possible to instantiate the type
        if (!self::as_c_data_type_can_be_instantiated(this)) {
            return false;
        }
        // It must have a default constructor or factory and the opAssign
        // Alternatively it must have the copy constructor
        let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(
            *this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>(),
        );
        if (!ot.is_null()
            && ((((*ot
                .add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                .cast::<i32>()
                != 0i32)
                || (*ot
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
                    .cast::<i32>()
                    != 0i32))
                && (*ot
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_COPY)
                    .cast::<i32>()
                    != 0i32))
                || ((*ot
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT)
                    .cast::<i32>()
                    != 0i32)
                    || (*ot
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_COPYFACTORY)
                        .cast::<i32>()
                        != 0i32))))
        {
            return true;
        }
        false
    }
}

// asCDataType::IsReadOnly
#[unsafe(export_name = "_ZNK11asCDataType10IsReadOnlyEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_read_only(this: Ptr) -> bool {
    unsafe {
        if bit(this, DATA_IS_OBJECT_HANDLE) {
            return bit(this, DATA_IS_CONST_HANDLE);
        }
        bit(this, DATA_IS_READ_ONLY)
    }
}

// asCDataType::IsHandleToConst
#[unsafe(export_name = "_ZNK11asCDataType15IsHandleToConstEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_handle_to_const(this: Ptr) -> bool {
    unsafe {
        if (!bit(this, DATA_IS_OBJECT_HANDLE)) {
            return false;
        }
        bit(this, DATA_IS_READ_ONLY)
    }
}

// asCDataType::IsObjectConst
#[unsafe(export_name = "_ZNK11asCDataType13IsObjectConstEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_object_const(this: Ptr) -> bool {
    unsafe {
        if self::object_handle(this) {
            return self::as_c_data_type_is_handle_to_const(this);
        }
        self::as_c_data_type_is_read_only(this)
    }
}

// asCDataType::IsArrayType

// TODO: 3.0.0: This should be removed
#[unsafe(export_name = "_ZNK11asCDataType11IsArrayTypeEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_array_type(this: Ptr) -> bool {
    unsafe {
        // This is only true if the type used is the default array type, i.e. the one used for the [] syntax form
        if (!(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()
            && !(*((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                .add(AS_C_TYPE_INFO_ENGINE))
            .cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE))
            .cast::<Ptr>())
            .is_null())
        {
            return super::as_string::eq(
                (*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).add(AS_C_TYPE_INFO_NAME),
                (*((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_ENGINE))
                .cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE))
                .cast::<Ptr>())
                .add(AS_C_TYPE_INFO_NAME),
            );
        }
        false
    }
}

// asCDataType::IsTemplate
#[unsafe(export_name = "_ZNK11asCDataType10IsTemplateEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_template(this: Ptr) -> bool {
    unsafe {
        if (!(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()
            && ((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).add(AS_C_TYPE_INFO_FLAGS))
                .cast::<u32>()
                & AS_OBJ_TEMPLATE)
                != 0u32))
        {
            return true;
        }
        false
    }
}

// asCDataType::IsScriptObject
#[unsafe(export_name = "_ZNK11asCDataType14IsScriptObjectEv")]
unsafe extern "C" fn as_c_data_type_is_script_object(this: Ptr) -> bool {
    unsafe {
        if (!(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()
            && ((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).add(AS_C_TYPE_INFO_FLAGS))
                .cast::<u32>()
                & AS_OBJ_SCRIPT_OBJECT)
                != 0u32))
        {
            return true;
        }
        false
    }
}

// asCDataType::GetSubType
#[unsafe(export_name = "_ZNK11asCDataType10GetSubTypeEj")]
unsafe extern "C" fn as_c_data_type_get_sub_type(
    output: Ptr,
    this: Ptr,
    mut subtype_index: u32,
) -> Ptr {
    unsafe {
        let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(
            *this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>(),
        );
        self::init_from(
            output,
            array::Array::<array::DataType>::at(
                ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                subtype_index,
            ),
        );
        output
    }
}

// asCDataType::operator!=
#[unsafe(export_name = "_ZNK11asCDataTypeneERKS_")]
pub(crate) unsafe extern "C" fn as_c_data_type_different(this: Ptr, mut dt: Ptr) -> bool {
    unsafe { !self::as_c_data_type_equal(this, dt) }
}

// asCDataType::operator==
#[unsafe(export_name = "_ZNK11asCDataTypeeqERKS_")]
pub(crate) unsafe extern "C" fn as_c_data_type_equal(this: Ptr, mut dt: Ptr) -> bool {
    unsafe {
        if (!self::as_c_data_type_is_equal_except_ref_and_const(this, dt)) {
            return false;
        }
        if ((bit(this, DATA_IS_REFERENCE) as i32) != (bit(dt, DATA_IS_REFERENCE) as i32)) {
            return false;
        }
        if ((bit(this, DATA_IS_READ_ONLY) as i32) != (bit(dt, DATA_IS_READ_ONLY) as i32)) {
            return false;
        }
        if ((bit(this, DATA_IS_CONST_HANDLE) as i32) != (bit(dt, DATA_IS_CONST_HANDLE) as i32)) {
            return false;
        }
        true
    }
}

// asCDataType::IsEqualExceptRef
#[unsafe(export_name = "_ZNK11asCDataType16IsEqualExceptRefERKS_")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_equal_except_ref(this: Ptr, mut dt: Ptr) -> bool {
    unsafe {
        if (!self::as_c_data_type_is_equal_except_ref_and_const(this, dt)) {
            return false;
        }
        if ((bit(this, DATA_IS_READ_ONLY) as i32) != (bit(dt, DATA_IS_READ_ONLY) as i32)) {
            return false;
        }
        if ((bit(this, DATA_IS_CONST_HANDLE) as i32) != (bit(dt, DATA_IS_CONST_HANDLE) as i32)) {
            return false;
        }
        true
    }
}

// asCDataType::IsEqualExceptRefAndConst
#[unsafe(export_name = "_ZNK11asCDataType24IsEqualExceptRefAndConstERKS_")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_equal_except_ref_and_const(
    this: Ptr,
    mut dt: Ptr,
) -> bool {
    unsafe {
        // Check base type
        if ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
            != (*dt.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32))
        {
            return false;
        }
        if (*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()
            != *dt.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>())
        {
            return false;
        }
        if ((bit(this, DATA_IS_OBJECT_HANDLE) as i32) != (bit(dt, DATA_IS_OBJECT_HANDLE) as i32)) {
            return false;
        }
        if bit(this, DATA_IS_OBJECT_HANDLE) {
            if ((bit(this, DATA_IS_READ_ONLY) as i32) != (bit(dt, DATA_IS_READ_ONLY) as i32)) {
                return false;
            }
        }
        true
    }
}

// asCDataType::IsEqualExceptConst
#[unsafe(export_name = "_ZNK11asCDataType18IsEqualExceptConstERKS_")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_equal_except_const(
    this: Ptr,
    mut dt: Ptr,
) -> bool {
    unsafe {
        if (!self::as_c_data_type_is_equal_except_ref_and_const(this, dt)) {
            return false;
        }
        if ((bit(this, DATA_IS_REFERENCE) as i32) != (bit(dt, DATA_IS_REFERENCE) as i32)) {
            return false;
        }
        true
    }
}

// asCDataType::IsPrimitive
#[unsafe(export_name = "_ZNK11asCDataType11IsPrimitiveEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_primitive(this: Ptr) -> bool {
    unsafe {
        // Enumerations are primitives
        if self::as_c_data_type_is_enum_type(this) {
            return true;
        }
        // A registered object is never a primitive neither is a pointer nor an array
        if (!(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()) {
            return false;
        }
        // Null handle doesn't have a typeInfo, but it is not a primitive
        if ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
            == (TT_UNRECOGNIZED_TOKEN as i32))
        {
            return false;
        }
        true
    }
}

// asCDataType::IsMathType
#[unsafe(export_name = "_ZNK11asCDataType10IsMathTypeEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_math_type(this: Ptr) -> bool {
    unsafe {
        if (((((((((((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
            == (TT_INT as i32))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_INT8 as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_INT16 as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_INT64 as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_U_INT as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_U_INT8 as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_U_INT16 as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_U_INT64 as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_FLOAT as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_DOUBLE as i32)))
        {
            return true;
        }
        false
    }
}

// asCDataType::IsIntegerType
#[unsafe(export_name = "_ZNK11asCDataType13IsIntegerTypeEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_integer_type(this: Ptr) -> bool {
    unsafe {
        if (((((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_INT as i32))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_INT8 as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_INT16 as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_INT64 as i32)))
        {
            return true;
        }
        // Enums are also integer types
        self::as_c_data_type_is_enum_type(this)
    }
}

// asCDataType::IsUnsignedType
#[unsafe(export_name = "_ZNK11asCDataType14IsUnsignedTypeEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_unsigned_type(this: Ptr) -> bool {
    unsafe {
        if (((((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_U_INT as i32))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_U_INT8 as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_U_INT16 as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_U_INT64 as i32)))
        {
            return true;
        }
        false
    }
}

// asCDataType::IsFloatType
#[unsafe(export_name = "_ZNK11asCDataType11IsFloatTypeEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_float_type(this: Ptr) -> bool {
    unsafe {
        if ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_FLOAT as i32)) {
            return true;
        }
        false
    }
}

// asCDataType::IsDoubleType
#[unsafe(export_name = "_ZNK11asCDataType12IsDoubleTypeEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_double_type(this: Ptr) -> bool {
    unsafe {
        if ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_DOUBLE as i32)) {
            return true;
        }
        false
    }
}

// asCDataType::IsBooleanType
#[unsafe(export_name = "_ZNK11asCDataType13IsBooleanTypeEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_boolean_type(this: Ptr) -> bool {
    unsafe {
        if ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_BOOL as i32)) {
            return true;
        }
        false
    }
}

// asCDataType::IsObject
#[unsafe(export_name = "_ZNK11asCDataType8IsObjectEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_object(this: Ptr) -> bool {
    unsafe {
        if self::as_c_data_type_is_primitive(this) {
            return false;
        }
        // Null handle doesn't have an object type but should still be considered an object
        if (*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null() {
            return self::as_c_data_type_is_null_handle(this);
        }
        // Template subtypes shouldn't be considered objects
        !(super::as_typeinfo::cast_to_object_type(
            *this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>(),
        ))
        .is_null()
    }
}

// asCDataType::IsFuncdef
#[unsafe(export_name = "_ZNK11asCDataType9IsFuncdefEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_funcdef(this: Ptr) -> bool {
    unsafe {
        if (!(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()
            && ((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).add(AS_C_TYPE_INFO_FLAGS))
                .cast::<u32>()
                & AS_OBJ_FUNCDEF)
                != 0u32))
        {
            return true;
        }
        false
    }
}

// asCDataType::GetSizeInMemoryBytes
#[unsafe(export_name = "_ZNK11asCDataType20GetSizeInMemoryBytesEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_get_size_in_memory_bytes(this: Ptr) -> i32 {
    unsafe {
        if !(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null() {
            return *((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).add(AS_C_TYPE_INFO_SIZE))
                .cast::<i32>();
        }
        if ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_VOID as i32)) {
            return 0i32;
        }
        if (((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_INT8 as i32))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_U_INT8 as i32)))
        {
            return 1i32;
        }
        if (((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_INT16 as i32))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_U_INT16 as i32)))
        {
            return 2i32;
        }
        if ((((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_DOUBLE as i32))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_INT64 as i32)))
            || ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_U_INT64 as i32)))
        {
            return 8i32;
        }
        if ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_BOOL as i32)) {
            return 1i32;
        }
        // null handle
        if ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
            == (TT_UNRECOGNIZED_TOKEN as i32))
        {
            return 4i32.wrapping_mul(2i32);
        }
        4i32
    }
}

// asCDataType::GetSizeInMemoryDWords
#[unsafe(export_name = "_ZNK11asCDataType21GetSizeInMemoryDWordsEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_get_size_in_memory_d_words(this: Ptr) -> i32 {
    unsafe {
        let mut s: i32 = self::as_c_data_type_get_size_in_memory_bytes(this);
        if (s == 0i32) {
            return 0i32;
        }
        if (s <= 4i32) {
            return 1i32;
        }
        // Pad the size to 4 bytes
        if ((s & 3i32) != 0i32) {
            s = s.wrapping_add(4i32.wrapping_sub(s & 3i32));
        }
        s.wrapping_div(4i32)
    }
}

// asCDataType::GetSizeOnStackDWords
#[unsafe(export_name = "_ZNK11asCDataType20GetSizeOnStackDWordsEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_get_size_on_stack_d_words(this: Ptr) -> i32 {
    unsafe {
        // If the type is the variable type then the typeid is stored on the stack too
        let mut size: i32 = (if ((*this.add(AS_C_DATA_TYPE_TOKEN_TYPE).cast::<u32>() as i32)
            == (TT_QUESTION as i32))
        {
            1i32
        } else {
            0i32
        });
        if bit(this, DATA_IS_REFERENCE) {
            return 2i32.wrapping_add(size);
        }
        if (!(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()
            && !self::as_c_data_type_is_enum_type(this))
        {
            return 2i32.wrapping_add(size);
        }
        self::as_c_data_type_get_size_in_memory_d_words(this).wrapping_add(size)
    }
}

// asCDataType::GetBehaviour
#[unsafe(export_name = "_ZNK11asCDataType12GetBehaviourEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_get_behaviour(this: Ptr) -> Ptr {
    unsafe {
        if ((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()) {
            return null_mut::<u8>();
        }
        let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(
            *this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>(),
        );
        (if !ot.is_null() {
            ot.add(AS_C_OBJECT_TYPE_BEH)
        } else {
            null_mut::<u8>()
        })
    }
}

// asCDataType::IsEnumType
#[unsafe(export_name = "_ZNK11asCDataType10IsEnumTypeEv")]
pub(crate) unsafe extern "C" fn as_c_data_type_is_enum_type(this: Ptr) -> bool {
    unsafe {
        if (!(*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).is_null()
            && ((*((*this.add(AS_C_DATA_TYPE_TYPE_INFO).cast::<Ptr>()).add(AS_C_TYPE_INFO_FLAGS))
                .cast::<u32>()
                & AS_OBJ_ENUM)
                != 0u32))
        {
            return true;
        }
        false
    }
}

#[inline]
pub(crate) unsafe fn with_void<T>(f: impl FnOnce(Ptr) -> T) -> T {
    let mut value = std::mem::MaybeUninit::<[usize; 3]>::uninit();
    let address = value.as_mut_ptr().cast();
    unsafe { primitive(address, TT_VOID, false) }
    f(address)
}
