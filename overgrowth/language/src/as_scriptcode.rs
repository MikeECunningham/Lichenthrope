//! Altered Rust implementation of AngelScript 2.32 as_scriptcode.cpp.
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
const AS_C_SCRIPT_CODE_LINE_OFFSET: usize = 48;
const AS_C_SCRIPT_CODE_CODE: usize = 24;
const AS_C_SCRIPT_CODE_CODE_LENGTH: usize = 32;
const AS_C_SCRIPT_CODE_SHARED_CODE: usize = 40;
const AS_C_SCRIPT_CODE_NAME: usize = 0;
const AS_C_SCRIPT_CODE_LINE_POSITIONS: usize = 56;
const AS_INVALID_ARG: i32 = -5i32;
const AS_OUT_OF_MEMORY: i32 = -27i32;
const AS_SUCCESS: i32 = 0i32;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {}
}
// asCScriptCode::asCScriptCode
unsafe extern "C" fn initialize_as_c_script_code_as_c_script_code(this: Ptr) {
    unsafe {
        *this.add(AS_C_SCRIPT_CODE_LINE_OFFSET).cast::<i32>() = 0i32;
        *this.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_CODE_CODE_LENGTH).cast::<u64>() = (0i32 as u64);
        *this.add(AS_C_SCRIPT_CODE_SHARED_CODE).cast::<bool>() = false;
    }
}

// asCScriptCode::~asCScriptCode
unsafe extern "C" fn destroy_as_c_script_code_as_c_script_code(this: Ptr) {
    unsafe {
        if (!(*this.add(AS_C_SCRIPT_CODE_SHARED_CODE).cast::<bool>())
            && !(*this.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>()).is_null())
        {
            as_memory::release(*this.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>());
        }
    }
}

// asCScriptCode::SetCode
#[unsafe(export_name = "_ZN13asCScriptCode7SetCodeEPKcS1_b")]
pub(crate) unsafe extern "C" fn as_c_script_code_set_code(
    this: Ptr,
    mut in_name: Ptr,
    mut in_code: Ptr,
    mut in_make_copy: bool,
) -> i32 {
    unsafe {
        self::as_c_script_code_set_code_2(this, in_name, in_code, (0i32 as u64), in_make_copy)
    }
}

// asCScriptCode::SetCode
#[unsafe(export_name = "_ZN13asCScriptCode7SetCodeEPKcS1_mb")]
pub(crate) unsafe extern "C" fn as_c_script_code_set_code_2(
    this: Ptr,
    mut in_name: Ptr,
    mut in_code: Ptr,
    mut in_length: u64,
    mut in_make_copy: bool,
) -> i32 {
    unsafe {
        if in_code.is_null() {
            return AS_INVALID_ARG;
        }
        super::as_string::assign_c(
            this.add(AS_C_SCRIPT_CODE_NAME),
            (if !in_name.is_null() {
                in_name
            } else {
                c_text(c"")
            }),
        );
        if (!(*this.add(AS_C_SCRIPT_CODE_SHARED_CODE).cast::<bool>())
            && !(*this.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>()).is_null())
        {
            as_memory::release(*this.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>());
        }
        if (in_length == (0i32 as u64)) {
            in_length = super::records::length(in_code);
        }
        if in_make_copy {
            *this.add(AS_C_SCRIPT_CODE_CODE_LENGTH).cast::<u64>() = in_length;
            *this.add(AS_C_SCRIPT_CODE_SHARED_CODE).cast::<bool>() = false;
            *this.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>() =
                as_memory::allocate(1u64.wrapping_mul(in_length));
            if (*this.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>()).is_null() {
                return AS_OUT_OF_MEMORY;
            }
            super::records::copy(
                *this.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                in_code,
                in_length,
            );
        } else {
            *this.add(AS_C_SCRIPT_CODE_CODE_LENGTH).cast::<u64>() = in_length;
            *this.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>() = in_code;
            *this.add(AS_C_SCRIPT_CODE_SHARED_CODE).cast::<bool>() = true;
        }
        // Find the positions of each line
        {
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            array::Array::<u64>::push_last(
                this.add(AS_C_SCRIPT_CODE_LINE_POSITIONS),
                tmp.put(0i32 as u64),
            );
        }
        {
            let mut n: u64 = (0i32 as u64);
            while (n < in_length) {
                {
                    if ((*(array_element::<1>(in_code, n as isize)).cast::<i8>() as i32)
                        == (10i8 as i32))
                    {
                        {
                            let mut tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            array::Array::<u64>::push_last(
                                this.add(AS_C_SCRIPT_CODE_LINE_POSITIONS),
                                tmp_2.put(n.wrapping_add(1i32 as u64)),
                            );
                        }
                    }
                }
                n = n.wrapping_add(1u64);
            }
        }
        array::Array::<u64>::push_last(
            this.add(AS_C_SCRIPT_CODE_LINE_POSITIONS),
            (&raw mut in_length).cast::<u8>(),
        );
        AS_SUCCESS
    }
}

// asCScriptCode::ConvertPosToRowCol
#[unsafe(export_name = "_ZN13asCScriptCode18ConvertPosToRowColEmPiS0_")]
pub(crate) unsafe extern "C" fn as_c_script_code_convert_pos_to_row_col(
    this: Ptr,
    mut pos: u64,
    mut row: Ptr,
    mut col: Ptr,
) {
    unsafe {
        if (array::get_length(this.add(AS_C_SCRIPT_CODE_LINE_POSITIONS)) == (0i32 as u32)) {
            if (!row.is_null()) {
                *row.cast::<i32>() = *this.add(AS_C_SCRIPT_CODE_LINE_OFFSET).cast::<i32>();
            }
            if (!col.is_null()) {
                *col.cast::<i32>() = 1i32;
            }
            return;
        }
        // Do a binary search in the buffer
        let mut max: i32 = (array::get_length(this.add(AS_C_SCRIPT_CODE_LINE_POSITIONS)) as i32)
            .wrapping_sub(1i32);
        let mut min: i32 = 0i32;
        let mut i: i32 = max.wrapping_div(2i32);
        'cycle_1: loop {
            if (*(array::Array::<u64>::at(this.add(AS_C_SCRIPT_CODE_LINE_POSITIONS), (i as u32)))
                .cast::<u64>()
                < pos)
            {
                // Have we found the largest number < programPosition?
                if (min == i) {
                    break 'cycle_1;
                }
                min = i;
                i = max.wrapping_add(min).wrapping_div(2i32);
            } else {
                if (*(array::Array::<u64>::at(
                    this.add(AS_C_SCRIPT_CODE_LINE_POSITIONS),
                    (i as u32),
                ))
                .cast::<u64>()
                    > pos)
                {
                    // Have we found the smallest number > programPoisition?
                    if (max == i) {
                        break 'cycle_1;
                    }
                    max = i;
                    i = max.wrapping_add(min).wrapping_div(2i32);
                } else {
                    // We found the exact position
                    break 'cycle_1;
                }
            }
        }
        if (!row.is_null()) {
            *row.cast::<i32>() = i
                .wrapping_add(1i32)
                .wrapping_add(*this.add(AS_C_SCRIPT_CODE_LINE_OFFSET).cast::<i32>());
        }
        if (!col.is_null()) {
            *col.cast::<i32>() = (pos.wrapping_sub(
                *(array::Array::<u64>::at(this.add(AS_C_SCRIPT_CODE_LINE_POSITIONS), (i as u32)))
                    .cast::<u64>(),
            ) as i32)
                .wrapping_add(1i32);
        }
    }
}

// asCScriptCode::TokenEquals
#[unsafe(export_name = "_ZN13asCScriptCode11TokenEqualsEmmPKc")]
pub(crate) unsafe extern "C" fn as_c_script_code_token_equals(
    this: Ptr,
    mut pos: u64,
    mut len: u64,
    mut str_value: Ptr,
) -> bool {
    unsafe {
        if (pos.wrapping_add(len) > *this.add(AS_C_SCRIPT_CODE_CODE_LENGTH).cast::<u64>()) {
            return false;
        }
        if ((super::records::compare_n(
            (*this.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>()).wrapping_offset(pos as isize),
            str_value,
            len,
        ) == 0i32)
            && (super::records::length(str_value) == len))
        {
            return true;
        }
        false
    }
}

// asCScriptCode member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN13asCScriptCodeC1Ev")]
pub(super) unsafe extern "C" fn construct_as_c_script_code(this: Ptr) {
    unsafe {
        super::as_string::init(this);
        super::array::init(this.add(56));
        initialize_as_c_script_code_as_c_script_code(this);
    }
}
#[unsafe(export_name = "_ZN13asCScriptCodeC2Ev")]
unsafe extern "C" fn base_construct_as_c_script_code(this: Ptr) {
    unsafe { construct_as_c_script_code(this) }
}

// asCScriptCode member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN13asCScriptCodeD1Ev")]
pub(super) unsafe extern "C" fn dispose_as_c_script_code(this: Ptr) {
    unsafe {
        destroy_as_c_script_code_as_c_script_code(this);
        super::array::Array::<u64>::destroy(this.add(56));
        super::as_string::destroy(this);
    }
}
#[unsafe(export_name = "_ZN13asCScriptCodeD2Ev")]
unsafe extern "C" fn base_dispose_as_c_script_code(this: Ptr) {
    unsafe { dispose_as_c_script_code(this) }
}
