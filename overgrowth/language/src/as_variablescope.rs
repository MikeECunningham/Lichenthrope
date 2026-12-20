//! Altered Rust implementation of AngelScript 2.32 as_variablescope.cpp.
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
const AS_C_VARIABLE_SCOPE_PARENT: usize = 0;
const AS_C_VARIABLE_SCOPE_IS_BREAK_SCOPE: usize = 8;
const AS_C_VARIABLE_SCOPE_IS_CONTINUE_SCOPE: usize = 9;
const AS_C_VARIABLE_SCOPE_VARIABLES: usize = 16;
const S_VARIABLE_NAME: usize = 0;
const S_VARIABLE_TYPE: usize = 24;
const S_VARIABLE_STACK_OFFSET: usize = 48;
const S_VARIABLE_IS_INITIALIZED: usize = 52;
const S_VARIABLE_IS_PURE_CONSTANT: usize = 53;
const S_VARIABLE_ON_HEAP: usize = 64;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {}
}
// asCVariableScope::asCVariableScope
unsafe extern "C" fn initialize_as_c_variable_scope_as_c_variable_scope(
    this: Ptr,
    mut parent: Ptr,
) {
    unsafe {
        *this.add(AS_C_VARIABLE_SCOPE_PARENT).cast::<Ptr>() = parent;
        self::as_c_variable_scope_reset(this);
    }
}

// asCVariableScope::~asCVariableScope
unsafe extern "C" fn destroy_as_c_variable_scope_as_c_variable_scope(this: Ptr) {
    unsafe {
        self::as_c_variable_scope_reset(this);
    }
}

// asCVariableScope::Reset
#[unsafe(export_name = "_ZN16asCVariableScope5ResetEv")]
pub(crate) unsafe extern "C" fn as_c_variable_scope_reset(this: Ptr) {
    unsafe {
        *this.add(AS_C_VARIABLE_SCOPE_IS_BREAK_SCOPE).cast::<bool>() = false;
        *this
            .add(AS_C_VARIABLE_SCOPE_IS_CONTINUE_SCOPE)
            .cast::<bool>() = false;
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_VARIABLE_SCOPE_VARIABLES))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_VARIABLE_SCOPE_VARIABLES), n))
                        .cast::<Ptr>())
                    .is_null())
                    {
                        {
                            let mut tmp: Ptr = *(array::Array::<Ptr>::at(
                                this.add(AS_C_VARIABLE_SCOPE_VARIABLES),
                                n,
                            ))
                            .cast::<Ptr>();
                            super::records::drop_typed::<0, 24>(
                                *(array::Array::<Ptr>::at(
                                    this.add(AS_C_VARIABLE_SCOPE_VARIABLES),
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
        array::Array::<Ptr>::set_length(this.add(AS_C_VARIABLE_SCOPE_VARIABLES), (0i32 as u32));
    }
}

// asCVariableScope::DeclareVariable
#[unsafe(export_name = "_ZN16asCVariableScope15DeclareVariableEPKcRK11asCDataTypeib")]
pub(crate) unsafe extern "C" fn as_c_variable_scope_declare_variable(
    this: Ptr,
    mut name: Ptr,
    mut type_value: Ptr,
    mut stack_offset: i32,
    mut on_heap: bool,
) -> i32 {
    unsafe {
        // TODO: optimize: Improve linear search
        // See if the variable is already declared
        if (super::records::compare(name, c_text(c"")) != 0i32) {
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(this.add(AS_C_VARIABLE_SCOPE_VARIABLES))) {
                    {
                        if (super::as_string::eq_c(
                            (*(array::Array::<Ptr>::at(
                                this.add(AS_C_VARIABLE_SCOPE_VARIABLES),
                                n,
                            ))
                            .cast::<Ptr>())
                            .add(S_VARIABLE_NAME),
                            name,
                        )) {
                            return 1i32.wrapping_neg();
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
        }
        let mut var: Ptr = {
            let placement = as_memory::allocate(72u64);
            super::records::typed::<72, 0, 24>(placement);
            placement
        };
        if var.is_null() {
            // Out of memory. Return without allocating the var
            return 2i32.wrapping_neg();
        }
        super::as_string::assign_c(var.add(S_VARIABLE_NAME), name);
        super::as_datatype::as_c_data_type_assign(var.add(S_VARIABLE_TYPE), type_value);
        *var.add(S_VARIABLE_STACK_OFFSET).cast::<i32>() = stack_offset;
        *var.add(S_VARIABLE_IS_INITIALIZED).cast::<bool>() = false;
        *var.add(S_VARIABLE_IS_PURE_CONSTANT).cast::<bool>() = false;
        *var.add(S_VARIABLE_ON_HEAP).cast::<bool>() = on_heap;
        // Parameters are initialized
        if (stack_offset <= 0i32) {
            *var.add(S_VARIABLE_IS_INITIALIZED).cast::<bool>() = true;
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_VARIABLE_SCOPE_VARIABLES),
            (&raw mut var).cast::<u8>(),
        );
        0i32
    }
}

// asCVariableScope::GetVariable
#[unsafe(export_name = "_ZN16asCVariableScope11GetVariableEPKc")]
pub(crate) unsafe extern "C" fn as_c_variable_scope_get_variable(this: Ptr, mut name: Ptr) -> Ptr {
    unsafe {
        // TODO: optimize: Improve linear search
        // Find the variable
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_VARIABLE_SCOPE_VARIABLES))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_VARIABLE_SCOPE_VARIABLES), n))
                            .cast::<Ptr>())
                        .add(S_VARIABLE_NAME),
                        name,
                    )) {
                        return *(array::Array::<Ptr>::at(
                            this.add(AS_C_VARIABLE_SCOPE_VARIABLES),
                            n,
                        ))
                        .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        if (!(*this.add(AS_C_VARIABLE_SCOPE_PARENT).cast::<Ptr>()).is_null()) {
            return self::as_c_variable_scope_get_variable(
                *this.add(AS_C_VARIABLE_SCOPE_PARENT).cast::<Ptr>(),
                name,
            );
        }
        null_mut::<u8>()
    }
}

// asCVariableScope::GetVariableByOffset
#[unsafe(export_name = "_ZN16asCVariableScope19GetVariableByOffsetEi")]
pub(crate) unsafe extern "C" fn as_c_variable_scope_get_variable_by_offset(
    this: Ptr,
    mut offset: i32,
) -> Ptr {
    unsafe {
        // TODO: optimize: Improve linear search
        // Find the variable
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_VARIABLE_SCOPE_VARIABLES))) {
                {
                    if (*((*(array::Array::<Ptr>::at(this.add(AS_C_VARIABLE_SCOPE_VARIABLES), n))
                        .cast::<Ptr>())
                    .add(S_VARIABLE_STACK_OFFSET))
                    .cast::<i32>()
                        == offset)
                    {
                        return *(array::Array::<Ptr>::at(
                            this.add(AS_C_VARIABLE_SCOPE_VARIABLES),
                            n,
                        ))
                        .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        if (!(*this.add(AS_C_VARIABLE_SCOPE_PARENT).cast::<Ptr>()).is_null()) {
            return self::as_c_variable_scope_get_variable_by_offset(
                *this.add(AS_C_VARIABLE_SCOPE_PARENT).cast::<Ptr>(),
                offset,
            );
        }
        null_mut::<u8>()
    }
}

// asCVariableScope member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN16asCVariableScopeC1EPS_")]
pub(super) unsafe extern "C" fn construct_as_c_variable_scope(this: Ptr, source: Ptr) {
    unsafe {
        super::array::init(this.add(16));
        initialize_as_c_variable_scope_as_c_variable_scope(this, source);
    }
}
#[unsafe(export_name = "_ZN16asCVariableScopeC2EPS_")]
unsafe extern "C" fn base_construct_as_c_variable_scope(this: Ptr, source: Ptr) {
    unsafe { construct_as_c_variable_scope(this, source) }
}

// asCVariableScope member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN16asCVariableScopeD1Ev")]
pub(super) unsafe extern "C" fn dispose_as_c_variable_scope(this: Ptr) {
    unsafe {
        destroy_as_c_variable_scope_as_c_variable_scope(this);
        super::array::Array::<Ptr>::destroy(this.add(16));
    }
}
#[unsafe(export_name = "_ZN16asCVariableScopeD2Ev")]
unsafe extern "C" fn base_dispose_as_c_variable_scope(this: Ptr) {
    unsafe { dispose_as_c_variable_scope(this) }
}
