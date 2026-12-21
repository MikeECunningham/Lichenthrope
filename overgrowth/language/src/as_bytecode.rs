//! Altered Rust implementation of AngelScript 2.32 as_bytecode.cpp.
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
const AS_C_BYTE_CODE_FIRST: usize = 72;
const AS_C_BYTE_CODE_LAST: usize = 80;
const AS_C_BYTE_CODE_LARGEST_STACK_USED: usize = 64;
const AS_C_BYTE_CODE_TEMPORARY_VARIABLES: usize = 88;
const AS_C_BYTE_CODE_ENGINE: usize = 96;

pub(crate) unsafe fn engine(this: Ptr) -> Ptr {
    unsafe { this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>().read() }
}
const AS_C_BYTE_INSTRUCTION_NEXT: usize = 0;
const AS_C_SCRIPT_ENGINE_MEMORY_MGR: usize = 16;
const AS_C_BYTE_CODE_LINE_NUMBERS: usize = 0;
const AS_C_BYTE_INSTRUCTION_OP: usize = 16;
const AS_C_BYTE_INSTRUCTION_W_ARG: usize = 32;
const AS_C_BYTE_INSTRUCTION_MARKED: usize = 48;
const AS_C_BYTE_INSTRUCTION_STACK_SIZE: usize = 52;
const AS_C_BYTE_INSTRUCTION_PREV: usize = 8;
const AS_C_BYTE_INSTRUCTION_SIZE: usize = 40;
const AS_C_BYTE_INSTRUCTION_ARG: usize = 24;
const AS_C_BYTE_INSTRUCTION_STACK_INC: usize = 44;
const AS_C_SCRIPT_ENGINE_EP: usize = 5592;
const OPTIMIZE_BYTE_CODE: usize = 1;
const INCLUDE_JIT_INSTRUCTIONS: usize = 20;
const AS_C_BYTE_CODE_SECTION_IDXS: usize = 32;
const BUILD_WITHOUT_LINE_CUES: usize = 11;
const AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS: usize = 0;
const AS_S_OBJECT_VARIABLE_INFO_VARIABLE_OFFSET: usize = 4;
const AS_S_OBJECT_VARIABLE_INFO_OPTION: usize = 8;
const AS_C_SCRIPT_FUNCTION_SCRIPT_DATA: usize = 320;
const SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO: usize = 112;
const SCRIPT_FUNCTION_DATA_VARIABLES: usize = 160;
const AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS: usize = 52;
const AS_BCTYPE_W_W_R_W_R_W_ARG: u32 = 8u32;
const AS_BCTYPE_R_W_ARG: u32 = 11u32;
const AS_BCTYPE_W_W_ARG: u32 = 3u32;
const AS_BCTYPE_W_W_W_ARG: u32 = 15u32;
const AS_BCTYPE_R_W_DW_ARG: u32 = 5u32;
const AS_BCTYPE_W_W_DW_ARG: u32 = 12u32;
const AS_BCTYPE_W_W_QW_ARG: u32 = 9u32;
const AS_BCTYPE_R_W_W_DW_ARG: u32 = 19u32;
const AS_BCTYPE_R_W_DW_DW_ARG: u32 = 20u32;
const AS_BCTYPE_W_W_R_W_ARG: u32 = 10u32;
const AS_BCTYPE_R_W_R_W_ARG: u32 = 14u32;
const AS_BCTYPE_W_W_R_W_DW_ARG: u32 = 13u32;
const AS_BC_LOAD_THIS_R: u32 = 178u32;
const AS_BC_PSH_NULL: u32 = 73u32;
const AS_BC_PSH_V_PTR: u32 = 48u32;
const AS_BC_PSF: u32 = 4u32;
const AS_BC_SET_V4: u32 = 77u32;
const AS_BC_SET_V8: u32 = 78u32;
const AS_BC_FREE: u32 = 65u32;
const AS_BC_LD_G_RD_R4: u32 = 8u32;
const AS_BC_LDG: u32 = 96u32;
const AS_BC_CM_PI: u32 = 53u32;
const AS_BC_CM_PF: u32 = 52u32;
const AS_BC_CM_PU: u32 = 51u32;
const AS_BC_CMP_II: u32 = 54u32;
const AS_BC_CMP_IF: u32 = 55u32;
const AS_BC_CMP_IU: u32 = 56u32;
const AS_BC_AD_DI: u32 = 115u32;
const AS_BC_SU_BI: u32 = 116u32;
const AS_BC_MU_LI: u32 = 117u32;
const AS_BC_AD_DF: u32 = 120u32;
const AS_BC_SU_BF: u32 = 121u32;
const AS_BC_MU_LF: u32 = 122u32;
const AS_BC_ADD_II: u32 = 130u32;
const AS_BC_SUB_II: u32 = 131u32;
const AS_BC_MUL_II: u32 = 132u32;
const AS_BC_ADD_IF: u32 = 133u32;
const AS_BC_SUB_IF: u32 = 134u32;
const AS_BC_MUL_IF: u32 = 135u32;
const AS_BC_CPY_VTO_V4: u32 = 80u32;
const AS_BC_PSH_V4: u32 = 3u32;
const AS_BC_PSH_C4: u32 = 2u32;
const AS_BC_CPY_VTO_G4: u32 = 84u32;
const AS_BC_SET_G4: u32 = 136u32;
const AS_BC_CPY_RTO_V4: u32 = 85u32;
const AS_BC_CPY_VTO_R4: u32 = 82u32;
const AS_BC_CPY_GTO_V4: u32 = 87u32;
const AS_BC_PSH_G4: u32 = 7u32;
const AS_BC_PSH_V8: u32 = 179u32;
const AS_BC_PSH_C8: u32 = 47u32;
const AS_BC_SWAP_PTR: u32 = 5u32;
const AS_BC_CLR_HI: u32 = 174u32;
const AS_BC_TZ: u32 = 18u32;
const AS_BC_TNZ: u32 = 19u32;
const AS_BC_TS: u32 = 20u32;
const AS_BC_TNS: u32 = 21u32;
const AS_BC_TP: u32 = 22u32;
const AS_BC_TNP: u32 = 23u32;
const AS_BC_JZ: u32 = 12u32;
const AS_BC_J_LOW_Z: u32 = 187u32;
const AS_BC_JNZ: u32 = 13u32;
const AS_BC_J_LOW_NZ: u32 = 188u32;
const AS_BC_LDV: u32 = 97u32;
const AS_BC_IN_CI: u32 = 31u32;
const AS_BC_INC_VI: u32 = 37u32;
const AS_BC_DE_CI: u32 = 32u32;
const AS_BC_DEC_VI: u32 = 38u32;
const AS_BC_WRTV4: u32 = 90u32;
const AS_BC_RDR4: u32 = 94u32;
const AS_BC_CHKREF: u32 = 70u32;
const AS_BC_ADD_SI: u32 = 79u32;
const AS_BC_RDS_PTR: u32 = 49u32;
const AS_BC_PGA: u32 = 98u32;
const AS_BC_CHK_REF_S: u32 = 137u32;
const AS_BC_POP_PTR: u32 = 0u32;
const AS_BC_REF_CPY_V: u32 = 186u32;
const AS_BC_PSH_R_PTR: u32 = 59u32;
const AS_BC_VAR: u32 = 100u32;
const AS_BC_CHK_NULL_V: u32 = 138u32;
const AS_BC_REFCPY: u32 = 69u32;
const AS_BC_STOREOBJ: u32 = 67u32;
const AS_BC_PSH_G_PTR: u32 = 1u32;
const AS_BC_POP_R_PTR: u32 = 58u32;
const AS_BC_LOAD_R_OBJ_R: u32 = 184u32;
const AS_BC_LOAD_V_OBJ_R: u32 = 185u32;
const AS_BC_JNP: u32 = 17u32;
const AS_BC_JNS: u32 = 15u32;
const AS_BC_JS: u32 = 14u32;
const AS_BC_JP: u32 = 16u32;
const AS_BC_GETOBJREF: u32 = 71u32;
const AS_BC_GETREF: u32 = 72u32;
const AS_BC_LOADOBJ: u32 = 66u32;
const AS_BC_BLOCK: u32 = 252u32;
const AS_BC_JIT_ENTRY: u32 = 175u32;
const AS_BC_RET: u32 = 10u32;
const AS_BC_SUSPEND: u32 = 63u32;
const AS_BC_LINE: u32 = 254u32;
const AS_BC_VAR_DECL: u32 = 251u32;
const AS_BC_JMP: u32 = 11u32;
const AS_BC_LABEL: u32 = 255u32;
const AS_BCTYPE_R_W_QW_ARG: u32 = 17u32;
const AS_BC_JMPP: u32 = 57u32;
const AS_BC_IN_CI16: u32 = 27u32;
const AS_BC_IN_CI8: u32 = 28u32;
const AS_BC_IN_CF: u32 = 33u32;
const AS_BC_IN_CD: u32 = 35u32;
const AS_BC_DE_CI16: u32 = 29u32;
const AS_BC_DE_CI8: u32 = 30u32;
const AS_BC_DE_CF: u32 = 34u32;
const AS_BC_DE_CD: u32 = 36u32;
const AS_BC_WRTV1: u32 = 88u32;
const AS_BC_WRTV2: u32 = 89u32;
const AS_BC_WRTV8: u32 = 91u32;
const AS_BC_RDR1: u32 = 92u32;
const AS_BC_RDR2: u32 = 93u32;
const AS_BC_RDR8: u32 = 95u32;
const AS_BC_CPY_RTO_V8: u32 = 86u32;
const AS_BC_CALL: u32 = 9u32;
const AS_BC_CALLSYS: u32 = 61u32;
const AS_BC_CALLBND: u32 = 62u32;
const AS_BC_THISCALL1: u32 = 200u32;
const AS_BC_ALLOC: u32 = 64u32;
const AS_BC_CM_PD: u32 = 50u32;
const AS_BC_CALL_PTR: u32 = 176u32;
const AS_BC_CALLINTF: u32 = 139u32;
const AS_BLOCK_BEGIN: u32 = 2u32;
const AS_BLOCK_END: u32 = 3u32;
const AS_BC_OBJ_INFO: u32 = 253u32;
const AS_BCTYPE_NO_ARG: u32 = 1u32;
const AS_BCTYPE_W_DW_ARG: u32 = 18u32;
const AS_BCTYPE_W_ARG: u32 = 2u32;
const AS_BCTYPE_QW_DW_ARG: u32 = 16u32;
const AS_BCTYPE_DW_DW_ARG: u32 = 7u32;
const AS_BCTYPE_QW_ARG: u32 = 6u32;
const AS_BCTYPE_DW_ARG: u32 = 4u32;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {}
}
// asCByteCode::asCByteCode
unsafe extern "C" fn initialize_as_c_byte_code_as_c_byte_code(this: Ptr, mut engine: Ptr) {
    unsafe {
        *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_BYTE_CODE_LARGEST_STACK_USED).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(AS_C_BYTE_CODE_TEMPORARY_VARIABLES).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>() = engine;
    }
}

// asCByteCode::~asCByteCode
unsafe extern "C" fn destroy_as_c_byte_code_as_c_byte_code(this: Ptr) {
    unsafe {
        self::as_c_byte_code_clear_all(this);
    }
}

// asCByteCode::Finalize
#[unsafe(export_name = "_ZN11asCByteCode8FinalizeERK8asCArrayIiE")]
pub(crate) unsafe extern "C" fn as_c_byte_code_finalize(this: Ptr, mut temp_variable_offsets: Ptr) {
    unsafe {
        *this.add(AS_C_BYTE_CODE_TEMPORARY_VARIABLES).cast::<Ptr>() = temp_variable_offsets;
        // verify the bytecode
        self::as_c_byte_code_post_process(this);
        // Optimize the code
        self::as_c_byte_code_optimize(this);
        // Resolve jumps
        self::as_c_byte_code_resolve_jump_addresses(this);
        // Build line numbers buffer
        self::as_c_byte_code_extract_line_numbers(this);
    }
}

// asCByteCode::ClearAll
#[unsafe(export_name = "_ZN11asCByteCode8ClearAllEv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_clear_all(this: Ptr) {
    unsafe {
        let mut del: Ptr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        while (!del.is_null()) {
            *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() =
                *del.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
            super::as_memory::free_instruction(
                (*this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_MEMORY_MGR),
                del,
            );
            del = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        }
        *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>() = null_mut::<u8>();
        array::Array::<i32>::set_length(this.add(AS_C_BYTE_CODE_LINE_NUMBERS), (0i32 as u32));
        *this.add(AS_C_BYTE_CODE_LARGEST_STACK_USED).cast::<i32>() = 1i32.wrapping_neg();
    }
}

// asCByteCode::InsertIfNotExists
#[unsafe(export_name = "_ZN11asCByteCode17InsertIfNotExistsER8asCArrayIiEi")]
pub(crate) unsafe extern "C" fn as_c_byte_code_insert_if_not_exists(
    this: Ptr,
    mut vars: Ptr,
    mut var: i32,
) {
    unsafe {
        if (!(array::Array::<i32>::exists(vars, (&raw mut var).cast::<u8>()))) {
            array::Array::<i32>::push_last(vars, (&raw mut var).cast::<u8>());
        }
    }
}

// asCByteCode::GetVarsUsed
#[unsafe(export_name = "_ZN11asCByteCode11GetVarsUsedER8asCArrayIiE")]
pub(crate) unsafe extern "C" fn as_c_byte_code_get_vars_used(this: Ptr, mut vars: Ptr) {
    unsafe {
        let mut curr: Ptr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        while (!curr.is_null()) {
            if ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                as i32)
                == (AS_BCTYPE_W_W_R_W_R_W_ARG as i32))
            {
                self::as_c_byte_code_insert_if_not_exists(
                    this,
                    vars,
                    (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                );
                self::as_c_byte_code_insert_if_not_exists(
                    this,
                    vars,
                    (*curr
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                        .wrapping_add(2)
                        .cast::<i16>() as i32),
                );
                self::as_c_byte_code_insert_if_not_exists(
                    this,
                    vars,
                    (*curr
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                        .wrapping_add(4)
                        .cast::<i16>() as i32),
                );
            } else {
                if (((((((((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                    == (AS_BCTYPE_R_W_ARG as i32))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_W_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_R_W_DW_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_DW_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_QW_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_R_W_W_DW_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_R_W_DW_DW_ARG as i32)))
                {
                    self::as_c_byte_code_insert_if_not_exists(
                        this,
                        vars,
                        (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                    );
                } else {
                    if ((((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_R_W_ARG as i32))
                        || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                            == (AS_BCTYPE_R_W_R_W_ARG as i32)))
                        || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                            == (AS_BCTYPE_W_W_R_W_DW_ARG as i32)))
                    {
                        self::as_c_byte_code_insert_if_not_exists(
                            this,
                            vars,
                            (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                        );
                        self::as_c_byte_code_insert_if_not_exists(
                            this,
                            vars,
                            (*curr
                                .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                                .wrapping_add(2)
                                .cast::<i16>() as i32),
                        );
                    } else {
                        if ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                            == (AS_BC_LOAD_THIS_R as i32))
                        {
                            self::as_c_byte_code_insert_if_not_exists(this, vars, 0i32);
                        }
                    }
                }
            }
            curr = *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
    }
}

// asCByteCode::IsVarUsed
#[unsafe(export_name = "_ZN11asCByteCode9IsVarUsedEi")]
pub(crate) unsafe extern "C" fn as_c_byte_code_is_var_used(this: Ptr, mut offset: i32) -> bool {
    unsafe {
        let mut curr: Ptr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        while (!curr.is_null()) {
            // Verify all ops that use variables
            if ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                as i32)
                == (AS_BCTYPE_W_W_R_W_R_W_ARG as i32))
            {
                if ((((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32) == offset)
                    || ((*curr
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                        .wrapping_add(2)
                        .cast::<i16>() as i32)
                        == offset))
                    || ((*curr
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                        .wrapping_add(4)
                        .cast::<i16>() as i32)
                        == offset))
                {
                    return true;
                }
            } else {
                if (((((((((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                    == (AS_BCTYPE_R_W_ARG as i32))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_W_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_R_W_DW_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_DW_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_QW_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_R_W_W_DW_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_R_W_DW_DW_ARG as i32)))
                {
                    if ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32) == offset) {
                        return true;
                    }
                } else {
                    if ((((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_R_W_ARG as i32))
                        || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                            == (AS_BCTYPE_R_W_R_W_ARG as i32)))
                        || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                            == (AS_BCTYPE_W_W_R_W_DW_ARG as i32)))
                    {
                        if (((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                            == offset)
                            || ((*curr
                                .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                                .wrapping_add(2)
                                .cast::<i16>() as i32)
                                == offset))
                        {
                            return true;
                        }
                    } else {
                        if ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                            == (AS_BC_LOAD_THIS_R as i32))
                        {
                            if (offset == 0i32) {
                                return true;
                            }
                        }
                    }
                }
            }
            curr = *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
        false
    }
}

// asCByteCode::ExchangeVar
#[unsafe(export_name = "_ZN11asCByteCode11ExchangeVarEii")]
pub(crate) unsafe extern "C" fn as_c_byte_code_exchange_var(
    this: Ptr,
    mut old_offset: i32,
    mut new_offset: i32,
) {
    unsafe {
        let mut curr: Ptr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        while (!curr.is_null()) {
            // Verify all ops that use variables
            if ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                as i32)
                == (AS_BCTYPE_W_W_R_W_R_W_ARG as i32))
            {
                if ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32) == old_offset) {
                    *curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() = (new_offset as i16);
                }
                if ((*curr
                    .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                    .wrapping_add(2)
                    .cast::<i16>() as i32)
                    == old_offset)
                {
                    *curr
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                        .wrapping_add(2)
                        .cast::<i16>() = (new_offset as i16);
                }
                if ((*curr
                    .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                    .wrapping_add(4)
                    .cast::<i16>() as i32)
                    == old_offset)
                {
                    *curr
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                        .wrapping_add(4)
                        .cast::<i16>() = (new_offset as i16);
                }
            } else {
                if (((((((((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                    == (AS_BCTYPE_R_W_ARG as i32))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_W_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_R_W_DW_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_DW_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_QW_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_R_W_W_DW_ARG as i32)))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_R_W_DW_DW_ARG as i32)))
                {
                    if ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32) == old_offset)
                    {
                        *curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() = (new_offset as i16);
                    }
                } else {
                    if (((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                        == (AS_BCTYPE_W_W_R_W_ARG as i32))
                        || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                            == (AS_BCTYPE_R_W_R_W_ARG as i32)))
                    {
                        if ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                            == old_offset)
                        {
                            *curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() =
                                (new_offset as i16);
                        }
                        if ((*curr
                            .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                            .wrapping_add(2)
                            .cast::<i16>() as i32)
                            == old_offset)
                        {
                            *curr
                                .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                                .wrapping_add(2)
                                .cast::<i16>() = (new_offset as i16);
                        }
                    }
                }
            }
            curr = *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
    }
}

// asCByteCode::AddPath
#[unsafe(export_name = "_ZN11asCByteCode7AddPathER8asCArrayIP18asCByteInstructionES2_i")]
pub(crate) unsafe extern "C" fn as_c_byte_code_add_path(
    this: Ptr,
    mut paths: Ptr,
    mut instr: Ptr,
    mut stack_size: i32,
) {
    unsafe {
        if (*instr.add(AS_C_BYTE_INSTRUCTION_MARKED).cast::<bool>()) {
        } else {
            // Add the destination to the code paths
            *instr.add(AS_C_BYTE_INSTRUCTION_MARKED).cast::<bool>() = true;
            *instr.add(AS_C_BYTE_INSTRUCTION_STACK_SIZE).cast::<i32>() = stack_size;
            array::Array::<Ptr>::push_last(paths, (&raw mut instr).cast::<u8>());
        }
    }
}

// asCByteCode::ChangeFirstDeleteNext
#[unsafe(export_name = "_ZN11asCByteCode21ChangeFirstDeleteNextEP18asCByteInstruction10asEBCInstr")]
pub(crate) unsafe extern "C" fn as_c_byte_code_change_first_delete_next(
    this: Ptr,
    mut curr: Ptr,
    mut bc: u32,
) -> Ptr {
    unsafe {
        *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() = bc;
        if (!(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()) {
            self::as_c_byte_code_delete_instruction(
                this,
                *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
            );
        }
        // Continue optimization with the instruction before the altered one
        if (!(*curr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()).is_null()) {
            *curr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()
        } else {
            curr
        }
    }
}

// asCByteCode::DeleteFirstChangeNext
#[unsafe(export_name = "_ZN11asCByteCode21DeleteFirstChangeNextEP18asCByteInstruction10asEBCInstr")]
pub(crate) unsafe extern "C" fn as_c_byte_code_delete_first_change_next(
    this: Ptr,
    mut curr: Ptr,
    mut bc: u32,
) -> Ptr {
    unsafe {
        let mut instr: Ptr = *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        *instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() = bc;
        self::as_c_byte_code_delete_instruction(this, curr);
        // Continue optimization with the instruction before the altered one
        if (!(*instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()).is_null()) {
            *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()
        } else {
            instr
        }
    }
}

// asCByteCode::InsertBefore
#[unsafe(export_name = "_ZN11asCByteCode12InsertBeforeEP18asCByteInstructionS1_")]
pub(crate) unsafe extern "C" fn as_c_byte_code_insert_before(
    this: Ptr,
    mut before: Ptr,
    mut instr: Ptr,
) {
    unsafe {
        if (!(*before.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()).is_null()) {
            *((*before.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_NEXT))
            .cast::<Ptr>() = instr;
        }
        *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>() =
            *before.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
        *before.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>() = instr;
        *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>() = before;
        if (*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() == before) {
            *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() = instr;
        }
    }
}

// asCByteCode::RemoveInstruction
#[unsafe(export_name = "_ZN11asCByteCode17RemoveInstructionEP18asCByteInstruction")]
pub(crate) unsafe extern "C" fn as_c_byte_code_remove_instruction(this: Ptr, mut instr: Ptr) {
    unsafe {
        if (instr == *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()) {
            *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() =
                *((*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_NEXT))
                    .cast::<Ptr>();
        }
        if (instr == *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()) {
            *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>() =
                *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_PREV))
                    .cast::<Ptr>();
        }
        if (!(*instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()).is_null()) {
            *((*instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_NEXT))
            .cast::<Ptr>() = *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
        if (!(*instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()) {
            *((*instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_PREV))
            .cast::<Ptr>() = *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
        }
        *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>() = null_mut::<u8>();
        *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>() = null_mut::<u8>();
    }
}

// asCByteCode::CanBeSwapped
#[unsafe(export_name = "_ZN11asCByteCode12CanBeSwappedEP18asCByteInstruction")]
pub(crate) unsafe extern "C" fn as_c_byte_code_can_be_swapped(this: Ptr, mut curr: Ptr) -> bool {
    unsafe {
        if ((*curr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()).is_null()
            || (*((*curr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_PREV))
            .cast::<Ptr>())
            .is_null())
        {
            return false;
        }
        let mut b: Ptr = *curr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
        let mut a: Ptr = *b.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
        if ((((*a.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) != (AS_BC_PSH_NULL as i32))
            && ((*a.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                != (AS_BC_PSH_V_PTR as i32)))
            && ((*a.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) != (AS_BC_PSF as i32)))
        {
            return false;
        }
        if ((((*b.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) != (AS_BC_PSH_NULL as i32))
            && ((*b.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                != (AS_BC_PSH_V_PTR as i32)))
            && ((*b.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) != (AS_BC_PSF as i32)))
        {
            return false;
        }
        true
    }
}

// asCByteCode::GoBack
#[unsafe(export_name = "_ZN11asCByteCode6GoBackEP18asCByteInstruction")]
pub(crate) unsafe extern "C" fn as_c_byte_code_go_back(this: Ptr, mut curr: Ptr) -> Ptr {
    unsafe {
        // Go back 2 instructions
        if curr.is_null() {
            return null_mut::<u8>();
        }
        if (!(*curr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()).is_null()) {
            curr = *curr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
        }
        if (!(*curr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()).is_null()) {
            curr = *curr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
        }
        curr
    }
}

// asCByteCode::GoForward
#[unsafe(export_name = "_ZN11asCByteCode9GoForwardEP18asCByteInstruction")]
pub(crate) unsafe extern "C" fn as_c_byte_code_go_forward(this: Ptr, mut curr: Ptr) -> Ptr {
    unsafe {
        // Go forward 2 instructions
        if curr.is_null() {
            return null_mut::<u8>();
        }
        if (!(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()) {
            curr = *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
        if (!(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()) {
            curr = *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
        curr
    }
}

// asCByteCode::PostponeInitOfTemp
#[unsafe(export_name = "_ZN11asCByteCode18PostponeInitOfTempEP18asCByteInstructionPS1_")]
pub(crate) unsafe extern "C" fn as_c_byte_code_postpone_init_of_temp(
    this: Ptr,
    mut curr: Ptr,
    mut next: Ptr,
) -> bool {
    unsafe {
        // This is not done for pointers
        if ((((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) != (AS_BC_SET_V4 as i32))
            && ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                != (AS_BC_SET_V8 as i32)))
            || !(self::as_c_byte_code_is_temporary(
                this,
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            )))
        {
            return false;
        }
        // Move the initialization to just before it's use.
        // Don't move it beyond any labels or jumps.
        let mut use_value: Ptr = *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        'cycle_1: while (!use_value.is_null()) {
            if (self::as_c_byte_code_is_temp_var_read_by_instr(
                this,
                use_value,
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            )) {
                break 'cycle_1;
            }
            if (self::as_c_byte_code_is_temp_var_overwritten_by_instr(
                this,
                use_value,
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            )) {
                return false;
            }
            if self::as_c_byte_code_is_instr_jmp_or_label(this, use_value) {
                return false;
            }
            use_value = *use_value.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
        if (!use_value.is_null()
            && (*use_value.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>() != curr))
        {
            let mut orig: Ptr = *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
            // Move the instruction
            self::as_c_byte_code_remove_instruction(this, curr);
            self::as_c_byte_code_insert_before(this, use_value, curr);
            // Try a RemoveUnusedValue to see if it can be combined with the other
            if (self::as_c_byte_code_remove_unused_value(this, curr, null_mut::<u8>())) {
                // Optimizations should continue from the instruction that uses the value
                *next.cast::<Ptr>() = orig;
                return true;
            }
            // Return the instructions to its original position as it wasn't useful
            self::as_c_byte_code_remove_instruction(this, curr);
            self::as_c_byte_code_insert_before(this, orig, curr);
        }
        false
    }
}

// asCByteCode::RemoveUnusedValue
#[unsafe(export_name = "_ZN11asCByteCode17RemoveUnusedValueEP18asCByteInstructionPS1_")]
pub(crate) unsafe extern "C" fn as_c_byte_code_remove_unused_value(
    this: Ptr,
    mut curr: Ptr,
    mut next: Ptr,
) -> bool {
    unsafe {
        let mut dummy: Ptr = null_mut::<u8>();
        if next.is_null() {
            next = (&raw mut dummy).cast::<u8>();
        }
        // The value isn't used for anything
        if (((((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) != (AS_BC_FREE as i32))
            && (((((((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                as i32)
                == (AS_BCTYPE_W_W_R_W_R_W_ARG as i32))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_W_W_R_W_ARG as i32)))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_W_W_R_W_DW_ARG as i32)))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_W_W_ARG as i32)))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_W_W_DW_ARG as i32)))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_W_W_QW_ARG as i32))))
            && self::as_c_byte_code_is_temporary(
                this,
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            ))
            && !(self::as_c_byte_code_is_temp_var_read(
                this,
                curr,
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            )))
        {
            if (((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_LD_G_RD_R4 as i32))
                && self::as_c_byte_code_is_temp_reg_used(this, curr))
            {
                *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() = AS_BC_LDG;
                *next.cast::<Ptr>() = self::as_c_byte_code_go_forward(this, curr);
                return true;
            }
            *next.cast::<Ptr>() = self::as_c_byte_code_go_forward(
                this,
                self::as_c_byte_code_delete_instruction(this, curr),
            );
            return true;
        }
        if (((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_SET_V4 as i32))
            && !(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null())
        {
            // The value is immediately used and then never again
            if (((((((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() as i32)
                == (AS_BC_CM_PI as i32))
                || ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_CM_PF as i32)))
                || ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_CM_PU as i32)))
                && ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                    == (*(((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                    .wrapping_add(2))
                    .cast::<i16>() as i32)))
                && self::as_c_byte_code_is_temporary(
                    this,
                    (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                ))
                && !(self::as_c_byte_code_is_temp_var_read(
                    this,
                    *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                    (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                )))
            {
                if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_CM_PI as i32))
                {
                    *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_OP))
                    .cast::<u32>() = AS_BC_CMP_II;
                } else {
                    if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_OP))
                    .cast::<u32>() as i32)
                        == (AS_BC_CM_PF as i32))
                    {
                        *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                            .add(AS_C_BYTE_INSTRUCTION_OP))
                        .cast::<u32>() = AS_BC_CMP_IF;
                    } else {
                        if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                            .add(AS_C_BYTE_INSTRUCTION_OP))
                        .cast::<u32>() as i32)
                            == (AS_BC_CM_PU as i32))
                        {
                            *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                .add(AS_C_BYTE_INSTRUCTION_OP))
                            .cast::<u32>() = AS_BC_CMP_IU;
                        }
                    }
                }
                *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_SIZE))
                .cast::<i32>() = forms::layout(AS_BC_CMP_II as usize).words;
                *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_ARG))
                .cast::<u64>() = *curr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<u64>();
                *next.cast::<Ptr>() = self::as_c_byte_code_go_forward(
                    this,
                    self::as_c_byte_code_delete_instruction(this, curr),
                );
                return true;
            }
            // The value is immediately used and then never again
            if (((((((((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() as i32)
                == (AS_BC_AD_DI as i32))
                || ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_SU_BI as i32)))
                || ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_MU_LI as i32)))
                || ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_AD_DF as i32)))
                || ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_SU_BF as i32)))
                || ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_MU_LF as i32)))
                && ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                    == (*(((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                    .wrapping_add(4))
                    .cast::<i16>() as i32)))
                && (((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                .cast::<i16>() as i32)
                    == (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32))
                    || (self::as_c_byte_code_is_temporary(
                        this,
                        (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                    ) && !(self::as_c_byte_code_is_temp_var_read(
                        this,
                        *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                        (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                    )))))
            {
                if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_AD_DI as i32))
                {
                    *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_OP))
                    .cast::<u32>() = AS_BC_ADD_II;
                } else {
                    if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_OP))
                    .cast::<u32>() as i32)
                        == (AS_BC_SU_BI as i32))
                    {
                        *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                            .add(AS_C_BYTE_INSTRUCTION_OP))
                        .cast::<u32>() = AS_BC_SUB_II;
                    } else {
                        if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                            .add(AS_C_BYTE_INSTRUCTION_OP))
                        .cast::<u32>() as i32)
                            == (AS_BC_MU_LI as i32))
                        {
                            *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                .add(AS_C_BYTE_INSTRUCTION_OP))
                            .cast::<u32>() = AS_BC_MUL_II;
                        } else {
                            if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                .add(AS_C_BYTE_INSTRUCTION_OP))
                            .cast::<u32>() as i32)
                                == (AS_BC_AD_DF as i32))
                            {
                                *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                    .add(AS_C_BYTE_INSTRUCTION_OP))
                                .cast::<u32>() = AS_BC_ADD_IF;
                            } else {
                                if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                    .add(AS_C_BYTE_INSTRUCTION_OP))
                                .cast::<u32>() as i32)
                                    == (AS_BC_SU_BF as i32))
                                {
                                    *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                        .add(AS_C_BYTE_INSTRUCTION_OP))
                                    .cast::<u32>() = AS_BC_SUB_IF;
                                } else {
                                    if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                        .add(AS_C_BYTE_INSTRUCTION_OP))
                                    .cast::<u32>() as i32)
                                        == (AS_BC_MU_LF as i32))
                                    {
                                        *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                            .add(AS_C_BYTE_INSTRUCTION_OP))
                                        .cast::<u32>() = AS_BC_MUL_IF;
                                    }
                                }
                            }
                        }
                    }
                }
                *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_SIZE))
                .cast::<i32>() = forms::layout(AS_BC_ADD_II as usize).words;
                *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_ARG))
                .cast::<u64>() = *curr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<u64>();
                *next.cast::<Ptr>() = self::as_c_byte_code_go_forward(
                    this,
                    self::as_c_byte_code_delete_instruction(this, curr),
                );
                return true;
            }
            if (((((((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() as i32)
                == (AS_BC_AD_DI as i32))
                || ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_MU_LI as i32)))
                || ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_AD_DF as i32)))
                || ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_MU_LF as i32)))
                && ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                    == (*(((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                    .wrapping_add(2))
                    .cast::<i16>() as i32)))
                && (((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                .cast::<i16>() as i32)
                    == (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32))
                    || (self::as_c_byte_code_is_temporary(
                        this,
                        (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                    ) && !(self::as_c_byte_code_is_temp_var_read(
                        this,
                        *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                        (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                    )))))
            {
                if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                    == (AS_BC_AD_DI as i32))
                {
                    *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_OP))
                    .cast::<u32>() = AS_BC_ADD_II;
                } else {
                    if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_OP))
                    .cast::<u32>() as i32)
                        == (AS_BC_MU_LI as i32))
                    {
                        *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                            .add(AS_C_BYTE_INSTRUCTION_OP))
                        .cast::<u32>() = AS_BC_MUL_II;
                    } else {
                        if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                            .add(AS_C_BYTE_INSTRUCTION_OP))
                        .cast::<u32>() as i32)
                            == (AS_BC_AD_DF as i32))
                        {
                            *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                .add(AS_C_BYTE_INSTRUCTION_OP))
                            .cast::<u32>() = AS_BC_ADD_IF;
                        } else {
                            if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                .add(AS_C_BYTE_INSTRUCTION_OP))
                            .cast::<u32>() as i32)
                                == (AS_BC_MU_LF as i32))
                            {
                                *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                    .add(AS_C_BYTE_INSTRUCTION_OP))
                                .cast::<u32>() = AS_BC_MUL_IF;
                            }
                        }
                    }
                }
                *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_SIZE))
                .cast::<i32>() = forms::layout(AS_BC_ADD_II as usize).words;
                *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_ARG))
                .cast::<u64>() = *curr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<u64>();
                // The order of the operands are changed
                *(((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                .wrapping_add(2))
                .cast::<i16>() = *(((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                .wrapping_add(4))
                .cast::<i16>();
                *next.cast::<Ptr>() = self::as_c_byte_code_go_forward(
                    this,
                    self::as_c_byte_code_delete_instruction(this, curr),
                );
                return true;
            }
            // The constant value is immediately moved to another variable and then not used again
            if (((((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() as i32)
                == (AS_BC_CPY_VTO_V4 as i32))
                && ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                    == (*(((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                    .wrapping_add(2))
                    .cast::<i16>() as i32)))
                && self::as_c_byte_code_is_temporary(
                    this,
                    (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                ))
                && !(self::as_c_byte_code_is_temp_var_read(
                    this,
                    *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                    (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                )))
            {
                *curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() =
                    *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                    .cast::<i16>();
                *next.cast::<Ptr>() = self::as_c_byte_code_go_forward(
                    this,
                    self::as_c_byte_code_delete_instruction(
                        this,
                        *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                    ),
                );
                return true;
            }
            // The constant is copied to a temp and then immediately pushed on the stack
            if (((((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() as i32)
                == (AS_BC_PSH_V4 as i32))
                && ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                    == (*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                    .cast::<i16>() as i32)))
                && self::as_c_byte_code_is_temporary(
                    this,
                    (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                ))
                && !(self::as_c_byte_code_is_temp_var_read(
                    this,
                    *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                    (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                )))
            {
                *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() = AS_BC_PSH_C4;
                *curr.add(AS_C_BYTE_INSTRUCTION_STACK_INC).cast::<i32>() =
                    forms::layout(AS_BC_PSH_C4 as usize).stack_delta;
                *next.cast::<Ptr>() = self::as_c_byte_code_go_forward(
                    this,
                    self::as_c_byte_code_delete_instruction(
                        this,
                        *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                    ),
                );
                return true;
            }
            // The constant is copied to a global variable and then never used again
            if (((((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() as i32)
                == (AS_BC_CPY_VTO_G4 as i32))
                && ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                    == (*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                    .cast::<i16>() as i32)))
                && self::as_c_byte_code_is_temporary(
                    this,
                    (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                ))
                && !(self::as_c_byte_code_is_temp_var_read(
                    this,
                    *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                    (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
                )))
            {
                *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() = AS_BC_SET_G4;
                *curr.add(AS_C_BYTE_INSTRUCTION_SIZE).cast::<i32>() =
                    forms::layout(AS_BC_SET_G4 as usize).words;
                *(curr
                    .add(AS_C_BYTE_INSTRUCTION_ARG)
                    .wrapping_offset((2i32 as isize) * 4))
                .cast::<u32>() = *curr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<u32>();
                *curr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<u64>() =
                    *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_ARG))
                    .cast::<u64>();
                *next.cast::<Ptr>() = self::as_c_byte_code_go_forward(
                    this,
                    self::as_c_byte_code_delete_instruction(
                        this,
                        *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                    ),
                );
                return true;
            }
        }
        // The value is immediately moved to another variable and then not used again
        if ((((((((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
            as i32)
            == (AS_BCTYPE_W_W_R_W_R_W_ARG as i32))
            || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                as i32)
                == (AS_BCTYPE_W_W_R_W_DW_ARG as i32)))
            && !(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null())
            && ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() as i32)
                == (AS_BC_CPY_VTO_V4 as i32)))
            && ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                == (*(((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                .wrapping_add(2))
                .cast::<i16>() as i32)))
            && self::as_c_byte_code_is_temporary(
                this,
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            ))
            && !(self::as_c_byte_code_is_temp_var_read(
                this,
                *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            )))
        {
            *curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() =
                *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                .cast::<i16>();
            *next.cast::<Ptr>() = self::as_c_byte_code_go_forward(
                this,
                self::as_c_byte_code_delete_instruction(
                    this,
                    *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                ),
            );
            return true;
        }
        // The register is copied to a temp variable and then back to the register again without being used afterwards
        if (((((((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
            == (AS_BC_CPY_RTO_V4 as i32))
            && !(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null())
            && ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() as i32)
                == (AS_BC_CPY_VTO_R4 as i32)))
            && ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                == (*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                .cast::<i16>() as i32)))
            && self::as_c_byte_code_is_temporary(
                this,
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            ))
            && !(self::as_c_byte_code_is_temp_var_read(
                this,
                *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            )))
        {
            // Delete both instructions
            self::as_c_byte_code_delete_instruction(
                this,
                *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
            );
            *next.cast::<Ptr>() = self::as_c_byte_code_go_forward(
                this,
                self::as_c_byte_code_delete_instruction(this, curr),
            );
            return true;
        }
        // The global value is copied to a temp and then immediately pushed on the stack
        if (((((((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
            == (AS_BC_CPY_GTO_V4 as i32))
            && !(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null())
            && ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() as i32)
                == (AS_BC_PSH_V4 as i32)))
            && ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                == (*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                .cast::<i16>() as i32)))
            && self::as_c_byte_code_is_temporary(
                this,
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            ))
            && !(self::as_c_byte_code_is_temp_var_read(
                this,
                *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            )))
        {
            *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() = AS_BC_PSH_G4;
            *curr.add(AS_C_BYTE_INSTRUCTION_SIZE).cast::<i32>() =
                forms::layout(AS_BC_PSH_G4 as usize).words;
            *curr.add(AS_C_BYTE_INSTRUCTION_STACK_INC).cast::<i32>() =
                forms::layout(AS_BC_PSH_G4 as usize).stack_delta;
            *next.cast::<Ptr>() = self::as_c_byte_code_go_forward(
                this,
                self::as_c_byte_code_delete_instruction(
                    this,
                    *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                ),
            );
            return true;
        }
        // The constant is assigned to a variable, then the value of the variable
        // pushed on the stack, and then the variable is never used again
        if (((((((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
            == (AS_BC_SET_V8 as i32))
            && !(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null())
            && ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() as i32)
                == (AS_BC_PSH_V8 as i32)))
            && ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                == (*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                .cast::<i16>() as i32)))
            && self::as_c_byte_code_is_temporary(
                this,
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            ))
            && !(self::as_c_byte_code_is_temp_var_read(
                this,
                *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                (*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32),
            )))
        {
            *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() = AS_BC_PSH_C8;
            *curr.add(AS_C_BYTE_INSTRUCTION_STACK_INC).cast::<i32>() =
                forms::layout(AS_BC_PSH_C8 as usize).stack_delta;
            *next.cast::<Ptr>() = self::as_c_byte_code_go_forward(
                this,
                self::as_c_byte_code_delete_instruction(
                    this,
                    *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                ),
            );
            return true;
        }
        false
    }
}

// asCByteCode::IsTemporary
#[unsafe(export_name = "_ZN11asCByteCode11IsTemporaryEi")]
pub(crate) unsafe extern "C" fn as_c_byte_code_is_temporary(this: Ptr, mut offset: i32) -> bool {
    unsafe {
        array::Array::<i32>::exists(
            *this.add(AS_C_BYTE_CODE_TEMPORARY_VARIABLES).cast::<Ptr>(),
            (&raw mut offset).cast::<u8>(),
        )
    }
}

// asCByteCode::OptimizeLocally
#[unsafe(export_name = "_ZN11asCByteCode15OptimizeLocallyERK8asCArrayIiE")]
pub(crate) unsafe extern "C" fn as_c_byte_code_optimize_locally(
    this: Ptr,
    mut temp_variable_offsets: Ptr,
) {
    unsafe {
        if (!(*(((*this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
            .add(OPTIMIZE_BYTE_CODE))
        .cast::<bool>()))
        {
            return;
        }
        *this.add(AS_C_BYTE_CODE_TEMPORARY_VARIABLES).cast::<Ptr>() = temp_variable_offsets;
        // Iterate through the bytecode instructions in the reverse order.
        // An optimization in an instruction may mean that another instruction before that
        // can also be optimized, e.g. if an add instruction is removed because the result is not
        // used, then the instructions that created the operands may potentially also be removed.
        let mut instr: Ptr = *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>();
        while (!instr.is_null()) {
            'body_1: {
                let mut curr: Ptr = instr;
                instr = *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
                // Remove instructions when the result is not used anywhere
                // This will return true if the instruction is deleted, and
                // false if it is not deleted. Observe that the instruction
                // can be modified.
                if (self::as_c_byte_code_remove_unused_value(
                    this,
                    curr,
                    (&raw mut instr).cast::<u8>(),
                )) {
                    break 'body_1;
                }
                // Postpone initializations so that they may be combined in the second pass.
                // If the initialization is postponed, then the optimizations should continue
                // from where the value was used, so instr will be updated to point to that.
                if (self::as_c_byte_code_postpone_init_of_temp(
                    this,
                    curr,
                    (&raw mut instr).cast::<u8>(),
                )) {
                    break 'body_1;
                }
                // Look for sequences that can be replaced with shorter ones
                let mut curr_op: u32 = *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>();
                if ((curr_op as i32) == (AS_BC_SWAP_PTR as i32)) {
                    // XXX x, YYY y, SwapPtr -> YYY y, XXX x
                    if self::as_c_byte_code_can_be_swapped(this, curr) {
                        // Delete the SwapPtr
                        self::as_c_byte_code_delete_instruction(this, curr);
                        // Swap instructions
                        let mut a: Ptr = *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
                        self::as_c_byte_code_remove_instruction(this, instr);
                        self::as_c_byte_code_insert_before(this, a, instr);
                        // Continue the optimization from the second instruction
                        instr = self::as_c_byte_code_go_forward(this, a);
                        break 'body_1;
                    }
                } else {
                    if ((curr_op as i32) == (AS_BC_CLR_HI as i32)) {
                        // T??, ClrHi -> T??
                        if (!instr.is_null()
                            && (((((((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                                as i32)
                                == (AS_BC_TZ as i32))
                                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                                    as i32)
                                    == (AS_BC_TNZ as i32)))
                                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                                    as i32)
                                    == (AS_BC_TS as i32)))
                                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                                    == (AS_BC_TNS as i32)))
                                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                                    == (AS_BC_TP as i32)))
                                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                                    == (AS_BC_TNP as i32))))
                        {
                            // Remove the ClrHi instruction since the test
                            // instructions always clear the top bytes anyway
                            instr = self::as_c_byte_code_go_forward(
                                this,
                                self::as_c_byte_code_delete_instruction(this, curr),
                            );
                            break 'body_1;
                        }
                        // ClrHi, JZ -> JLowZ
                        if (!(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()
                            && ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                .add(AS_C_BYTE_INSTRUCTION_OP))
                            .cast::<u32>() as i32)
                                == (AS_BC_JZ as i32)))
                        {
                            *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                .add(AS_C_BYTE_INSTRUCTION_OP))
                            .cast::<u32>() = AS_BC_J_LOW_Z;
                            instr = self::as_c_byte_code_go_forward(
                                this,
                                self::as_c_byte_code_delete_instruction(this, curr),
                            );
                            break 'body_1;
                        }
                        // ClrHi, JNZ -> JLowNZ
                        if (!(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()
                            && ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                .add(AS_C_BYTE_INSTRUCTION_OP))
                            .cast::<u32>() as i32)
                                == (AS_BC_JNZ as i32)))
                        {
                            *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                .add(AS_C_BYTE_INSTRUCTION_OP))
                            .cast::<u32>() = AS_BC_J_LOW_NZ;
                            instr = self::as_c_byte_code_go_forward(
                                this,
                                self::as_c_byte_code_delete_instruction(this, curr),
                            );
                            break 'body_1;
                        }
                    } else {
                        if (((curr_op as i32) == (AS_BC_LDV as i32))
                            && !(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null())
                        {
                            // LDV x, INCi -> IncVi x
                            if (((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                .add(AS_C_BYTE_INSTRUCTION_OP))
                            .cast::<u32>() as i32)
                                == (AS_BC_IN_CI as i32))
                                && !(self::as_c_byte_code_is_temp_reg_used(
                                    this,
                                    *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                                )))
                            {
                                *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() = AS_BC_INC_VI;
                                self::as_c_byte_code_delete_instruction(
                                    this,
                                    *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                                );
                                instr = self::as_c_byte_code_go_forward(this, curr);
                            } else {
                                if (((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                    .add(AS_C_BYTE_INSTRUCTION_OP))
                                .cast::<u32>() as i32)
                                    == (AS_BC_DE_CI as i32))
                                    && !(self::as_c_byte_code_is_temp_reg_used(
                                        this,
                                        *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                                    )))
                                {
                                    *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() =
                                        AS_BC_DEC_VI;
                                    self::as_c_byte_code_delete_instruction(
                                        this,
                                        *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                                    );
                                    instr = self::as_c_byte_code_go_forward(this, curr);
                                }
                            }
                        } else {
                            if (((curr_op as i32) == (AS_BC_LDG as i32))
                                && !(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null())
                            {
                                // LDG x, WRTV4 y -> CpyVtoG4 y, x
                                if (((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                    .add(AS_C_BYTE_INSTRUCTION_OP))
                                .cast::<u32>() as i32)
                                    == (AS_BC_WRTV4 as i32))
                                    && !(self::as_c_byte_code_is_temp_reg_used(
                                        this,
                                        *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                                    )))
                                {
                                    *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() =
                                        AS_BC_CPY_VTO_G4;
                                    *curr.add(AS_C_BYTE_INSTRUCTION_SIZE).cast::<i32>() =
                                        forms::layout(AS_BC_CPY_VTO_G4 as usize).words;
                                    *curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() =
                                        *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                            .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                                        .cast::<i16>();
                                    self::as_c_byte_code_delete_instruction(
                                        this,
                                        *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                                    );
                                    instr = self::as_c_byte_code_go_forward(this, curr);
                                } else {
                                    if ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                        .add(AS_C_BYTE_INSTRUCTION_OP))
                                    .cast::<u32>() as i32)
                                        == (AS_BC_RDR4 as i32))
                                    {
                                        if (!(self::as_c_byte_code_is_temp_reg_used(
                                            this,
                                            *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                                        ))) {
                                            *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() =
                                                AS_BC_CPY_GTO_V4;
                                        } else {
                                            *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() =
                                                AS_BC_LD_G_RD_R4;
                                        }
                                        *curr.add(AS_C_BYTE_INSTRUCTION_SIZE).cast::<i32>() =
                                            forms::layout(AS_BC_CPY_GTO_V4 as usize).words;
                                        *curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() =
                                            *((*curr
                                                .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                                .cast::<Ptr>())
                                            .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                                            .cast::<i16>();
                                        self::as_c_byte_code_delete_instruction(
                                            this,
                                            *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                                        );
                                        instr = self::as_c_byte_code_go_forward(this, curr);
                                    }
                                }
                            } else {
                                if ((curr_op as i32) == (AS_BC_CHKREF as i32)) {
                                    // CHKREF, ADDSi -> ADDSi
                                    // CHKREF, RDSPtr -> RDSPtr
                                    if (!(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                        .is_null()
                                        && (((*((*curr
                                            .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                            .cast::<Ptr>())
                                        .add(AS_C_BYTE_INSTRUCTION_OP))
                                        .cast::<u32>()
                                            as i32)
                                            == (AS_BC_ADD_SI as i32))
                                            || ((*((*curr
                                                .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                                .cast::<Ptr>())
                                            .add(AS_C_BYTE_INSTRUCTION_OP))
                                            .cast::<u32>()
                                                as i32)
                                                == (AS_BC_RDS_PTR as i32))))
                                    {
                                        // As ADDSi & RDSPtr already checks the pointer the CHKREF instruction is unnecessary
                                        instr = self::as_c_byte_code_go_forward(
                                            this,
                                            self::as_c_byte_code_delete_instruction(this, curr),
                                        );
                                    } else {
                                        if (!instr.is_null()
                                            && ((((*instr
                                                .add(AS_C_BYTE_INSTRUCTION_OP)
                                                .cast::<u32>()
                                                as i32)
                                                == (AS_BC_ADD_SI as i32))
                                                || ((*instr
                                                    .add(AS_C_BYTE_INSTRUCTION_OP)
                                                    .cast::<u32>()
                                                    as i32)
                                                    == (AS_BC_PGA as i32)))
                                                || ((*instr
                                                    .add(AS_C_BYTE_INSTRUCTION_OP)
                                                    .cast::<u32>()
                                                    as i32)
                                                    == (AS_BC_PSF as i32))))
                                        {
                                            // ADDSi is guaranteed to work on valid pointers so CHKREF is not necessary.
                                            // PGA and PSF always pushes a valid address on the stack.
                                            instr = self::as_c_byte_code_go_forward(
                                                this,
                                                self::as_c_byte_code_delete_instruction(this, curr),
                                            );
                                        } else {
                                            if (((!instr.is_null()
                                                && ((*instr
                                                    .add(AS_C_BYTE_INSTRUCTION_OP)
                                                    .cast::<u32>()
                                                    as i32)
                                                    == (AS_BC_CHK_REF_S as i32)))
                                                && !(*instr
                                                    .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                    .cast::<Ptr>())
                                                .is_null())
                                                && ((*((*instr
                                                    .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                    .cast::<Ptr>())
                                                .add(AS_C_BYTE_INSTRUCTION_OP))
                                                .cast::<u32>()
                                                    as i32)
                                                    == (AS_BC_PGA as i32)))
                                            {
                                                // Delete CHKREF since PGA always pushes a valid address on the stack
                                                instr = self::as_c_byte_code_go_forward(
                                                    this,
                                                    self::as_c_byte_code_delete_instruction(
                                                        this, curr,
                                                    ),
                                                );
                                            }
                                        }
                                    }
                                } else {
                                    if ((curr_op as i32) == (AS_BC_POP_PTR as i32)) {
                                        // RDSPtr, PopPtr -> PopPtr
                                        if (!instr.is_null()
                                            && ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                                                as i32)
                                                == (AS_BC_RDS_PTR as i32)))
                                        {
                                            instr = self::as_c_byte_code_go_forward(
                                                this,
                                                self::as_c_byte_code_delete_instruction(
                                                    this, instr,
                                                ),
                                            );
                                        } else {
                                            if (((!instr.is_null()
                                                && ((*instr
                                                    .add(AS_C_BYTE_INSTRUCTION_OP)
                                                    .cast::<u32>()
                                                    as i32)
                                                    == (AS_BC_REF_CPY_V as i32)))
                                                && !(*instr
                                                    .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                    .cast::<Ptr>())
                                                .is_null())
                                                && ((*((*instr
                                                    .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                    .cast::<Ptr>())
                                                .add(AS_C_BYTE_INSTRUCTION_OP))
                                                .cast::<u32>()
                                                    as i32)
                                                    == (AS_BC_PSH_NULL as i32)))
                                            {
                                                self::as_c_byte_code_delete_instruction(this, curr);
                                                self::as_c_byte_code_delete_instruction(
                                                    this,
                                                    *instr
                                                        .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                        .cast::<Ptr>(),
                                                );
                                                *instr
                                                    .add(AS_C_BYTE_INSTRUCTION_OP)
                                                    .cast::<u32>() = AS_BC_FREE;
                                                instr =
                                                    self::as_c_byte_code_go_forward(this, instr);
                                            } else {
                                                if (!instr.is_null()
                                                    && ((((((*instr
                                                        .add(AS_C_BYTE_INSTRUCTION_OP)
                                                        .cast::<u32>()
                                                        as i32)
                                                        == (AS_BC_PSH_R_PTR as i32))
                                                        || ((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>()
                                                            as i32)
                                                            == (AS_BC_PSF as i32)))
                                                        || ((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>()
                                                            as i32)
                                                            == (AS_BC_VAR as i32)))
                                                        || ((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>()
                                                            as i32)
                                                            == (AS_BC_PSH_V_PTR as i32)))
                                                        || ((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>()
                                                            as i32)
                                                            == (AS_BC_PSH_NULL as i32))))
                                                {
                                                    // A pointer is pushed on the stack then immediately removed
                                                    // Remove both instructions as they cancel each other
                                                    self::as_c_byte_code_delete_instruction(
                                                        this, curr,
                                                    );
                                                    instr = self::as_c_byte_code_go_forward(
                                                        this,
                                                        self::as_c_byte_code_delete_instruction(
                                                            this, instr,
                                                        ),
                                                    );
                                                } else {
                                                    if (((!instr.is_null()
                                                        && ((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>()
                                                            as i32)
                                                            == (AS_BC_CHK_REF_S as i32)))
                                                        && !(*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                            .cast::<Ptr>())
                                                        .is_null())
                                                        && ((*((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                            .cast::<Ptr>())
                                                        .add(AS_C_BYTE_INSTRUCTION_OP))
                                                        .cast::<u32>()
                                                            as i32)
                                                            == (AS_BC_PSF as i32)))
                                                    {
                                                        instr = *instr
                                                            .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                            .cast::<Ptr>();
                                                        *instr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>() = AS_BC_CHK_NULL_V;
                                                        *instr
                                                            .add(AS_C_BYTE_INSTRUCTION_STACK_INC)
                                                            .cast::<i32>() = 0i32;
                                                        // Delete the PopPtr instruction
                                                        self::as_c_byte_code_delete_instruction(
                                                            this, curr,
                                                        );
                                                        // Delete the ChkRefS instruction
                                                        self::as_c_byte_code_delete_instruction(
                                                            this,
                                                            *instr
                                                                .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                                                .cast::<Ptr>(),
                                                        );
                                                        instr = self::as_c_byte_code_go_forward(
                                                            this, instr,
                                                        );
                                                    } else {
                                                        if (((!instr.is_null()
                                                            && ((*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                .cast::<u32>()
                                                                as i32)
                                                                == (AS_BC_CHKREF as i32)))
                                                            && !(*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                .cast::<Ptr>())
                                                            .is_null())
                                                            && ((*((*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                .cast::<Ptr>())
                                                            .add(AS_C_BYTE_INSTRUCTION_OP))
                                                            .cast::<u32>()
                                                                as i32)
                                                                == (AS_BC_PSH_V_PTR as i32)))
                                                        {
                                                            instr = *instr
                                                                .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                .cast::<Ptr>();
                                                            *instr
                                                                .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                .cast::<u32>() = AS_BC_CHK_NULL_V;
                                                            *instr
                                                                .add(
                                                                    AS_C_BYTE_INSTRUCTION_STACK_INC,
                                                                )
                                                                .cast::<i32>() = 0i32;
                                                            self::as_c_byte_code_delete_instruction(
                                                                this,
                                                                *curr
                                                                    .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                    .cast::<Ptr>(),
                                                            );
                                                            self::as_c_byte_code_delete_instruction(
                                                                this, curr,
                                                            );
                                                            instr = self::as_c_byte_code_go_forward(
                                                                this, instr,
                                                            );
                                                        } else {
                                                            if (!instr.is_null()
                                                                && ((*instr
                                                                    .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                    .cast::<u32>()
                                                                    as i32)
                                                                    == (AS_BC_FREE as i32)))
                                                            {
                                                                let mut i: Ptr = *instr
                                                                    .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                    .cast::<Ptr>();
                                                                if (i.is_null() || ((*i.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) != (AS_BC_REFCPY as i32))) {
                                                                    break 'body_1;
                                                                }
                                                                i = *i
                                                                    .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                    .cast::<Ptr>();
                                                                if (i.is_null() || ((*i.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) != (AS_BC_PSF as i32))) {
                                                                    break 'body_1;
                                                                }
                                                                let mut x: i16 = *i
                                                                    .add(
                                                                        AS_C_BYTE_INSTRUCTION_W_ARG,
                                                                    )
                                                                    .cast::<i16>();
                                                                i = *i
                                                                    .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                    .cast::<Ptr>();
                                                                if (i.is_null() || ((*i.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) != (AS_BC_RDS_PTR as i32))) {
                                                                    break 'body_1;
                                                                }
                                                                i = *i
                                                                    .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                    .cast::<Ptr>();
                                                                if (i.is_null() || ((*i.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) != (AS_BC_PSF as i32))) {
                                                                    break 'body_1;
                                                                }
                                                                let mut y: i16 = *i
                                                                    .add(
                                                                        AS_C_BYTE_INSTRUCTION_W_ARG,
                                                                    )
                                                                    .cast::<i16>();
                                                                i = *i
                                                                    .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                    .cast::<Ptr>();
                                                                if ((i.is_null() || ((*i.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) != (AS_BC_STOREOBJ as i32)))
                                                                    || ((*i.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32) != (y as i32)))
                                                                {
                                                                    break 'body_1;
                                                                }
                                                                // Don't do the substitution if the var y is not a temporary, or if it is used after PopPtr
                                                                if (!(self::as_c_byte_code_is_temporary(this, (y as i32)))
                                                                    || self::as_c_byte_code_is_temp_var_read(this, curr, (y as i32)))
                                                                {
                                                                    break 'body_1;
                                                                }
                                                                // Transform the PopPtr into STOREOBJ
                                                                *curr
                                                                    .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                    .cast::<u32>() = AS_BC_STOREOBJ;
                                                                *curr.add(AS_C_BYTE_INSTRUCTION_STACK_INC).cast::<i32>() = 0i32;
                                                                *curr
                                                                    .add(
                                                                        AS_C_BYTE_INSTRUCTION_W_ARG,
                                                                    )
                                                                    .cast::<i16>() = x;
                                                                *curr
                                                                    .add(AS_C_BYTE_INSTRUCTION_SIZE)
                                                                    .cast::<i32>() = *i
                                                                    .add(AS_C_BYTE_INSTRUCTION_SIZE)
                                                                    .cast::<i32>();
                                                                // Change arg of the FREE to x
                                                                // TODO: runtime optimize: The FREE instruction shouldn't be necessary. STOREOBJ should free the previous value by itself
                                                                *instr
                                                                    .add(
                                                                        AS_C_BYTE_INSTRUCTION_W_ARG,
                                                                    )
                                                                    .cast::<i16>() = x;
                                                                // Delete all other instructions
                                                                self::as_c_byte_code_delete_instruction(this, *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>());
                                                                self::as_c_byte_code_delete_instruction(this, *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>());
                                                                self::as_c_byte_code_delete_instruction(this, *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>());
                                                                self::as_c_byte_code_delete_instruction(this, *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>());
                                                                self::as_c_byte_code_delete_instruction(this, *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>());
                                                                instr =
                                                                    self::as_c_byte_code_go_forward(
                                                                        this, curr,
                                                                    );
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        if ((curr_op as i32) == (AS_BC_RDS_PTR as i32)) {
                                            // PGA, RDSPtr -> PshGPtr
                                            if (!instr.is_null()
                                                && ((*instr
                                                    .add(AS_C_BYTE_INSTRUCTION_OP)
                                                    .cast::<u32>()
                                                    as i32)
                                                    == (AS_BC_PGA as i32)))
                                            {
                                                *instr
                                                    .add(AS_C_BYTE_INSTRUCTION_OP)
                                                    .cast::<u32>() = AS_BC_PSH_G_PTR;
                                                self::as_c_byte_code_delete_instruction(this, curr);
                                                instr =
                                                    self::as_c_byte_code_go_forward(this, instr);
                                            } else {
                                                if (!instr.is_null()
                                                    && ((*instr
                                                        .add(AS_C_BYTE_INSTRUCTION_OP)
                                                        .cast::<u32>()
                                                        as i32)
                                                        == (AS_BC_CHK_REF_S as i32)))
                                                {
                                                    // This exchange removes one pointer dereference, and also
                                                    // makes it easier to completely remove the CHKREF instruction
                                                    *curr
                                                        .add(AS_C_BYTE_INSTRUCTION_OP)
                                                        .cast::<u32>() = AS_BC_CHKREF;
                                                    *instr
                                                        .add(AS_C_BYTE_INSTRUCTION_OP)
                                                        .cast::<u32>() = AS_BC_RDS_PTR;
                                                    instr =
                                                        self::as_c_byte_code_go_forward(this, curr);
                                                } else {
                                                    if (!instr.is_null()
                                                        && ((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>()
                                                            as i32)
                                                            == (AS_BC_PSF as i32)))
                                                    {
                                                        *instr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>() = AS_BC_PSH_V_PTR;
                                                        instr = self::as_c_byte_code_go_forward(
                                                            this,
                                                            self::as_c_byte_code_delete_instruction(
                                                                this, curr,
                                                            ),
                                                        );
                                                    } else {
                                                        if (((!instr.is_null()
                                                            && ((*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                .cast::<u32>()
                                                                as i32)
                                                                == (AS_BC_CHK_REF_S as i32)))
                                                            && !(*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                .cast::<Ptr>())
                                                            .is_null())
                                                            && ((*((*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                .cast::<Ptr>())
                                                            .add(AS_C_BYTE_INSTRUCTION_OP))
                                                            .cast::<u32>()
                                                                as i32)
                                                                == (AS_BC_PSF as i32)))
                                                        {
                                                            *((*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                .cast::<Ptr>())
                                                            .add(AS_C_BYTE_INSTRUCTION_OP))
                                                            .cast::<u32>() = AS_BC_PSH_V_PTR;
                                                            *instr
                                                                .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                .cast::<u32>() = AS_BC_CHKREF;
                                                            instr = self::as_c_byte_code_go_forward(this, self::as_c_byte_code_delete_instruction(this, curr));
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            if ((curr_op as i32) == (AS_BC_POP_R_PTR as i32)) {
                                                // PshVPtr 0, ADDSi, PopRPtr -> LoadThisR
                                                if ((((!instr.is_null()
                                                    && ((*instr
                                                        .add(AS_C_BYTE_INSTRUCTION_OP)
                                                        .cast::<u32>()
                                                        as i32)
                                                        == (AS_BC_ADD_SI as i32)))
                                                    && !(*instr
                                                        .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                        .cast::<Ptr>())
                                                    .is_null())
                                                    && ((*((*instr
                                                        .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                        .cast::<Ptr>())
                                                    .add(AS_C_BYTE_INSTRUCTION_OP))
                                                    .cast::<u32>()
                                                        as i32)
                                                        == (AS_BC_PSH_V_PTR as i32)))
                                                    && ((*((*instr
                                                        .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                        .cast::<Ptr>())
                                                    .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                                                    .cast::<i16>()
                                                        as i32)
                                                        == 0i32))
                                                {
                                                    self::as_c_byte_code_delete_instruction(
                                                        this,
                                                        *instr
                                                            .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                            .cast::<Ptr>(),
                                                    );
                                                    self::as_c_byte_code_change_first_delete_next(
                                                        this,
                                                        instr,
                                                        AS_BC_LOAD_THIS_R,
                                                    );
                                                    instr = self::as_c_byte_code_go_forward(
                                                        this, instr,
                                                    );
                                                } else {
                                                    if ((((!instr.is_null()
                                                        && ((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>()
                                                            as i32)
                                                            == (AS_BC_ADD_SI as i32)))
                                                        && !(*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                            .cast::<Ptr>())
                                                        .is_null())
                                                        && ((*((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                            .cast::<Ptr>())
                                                        .add(AS_C_BYTE_INSTRUCTION_OP))
                                                        .cast::<u32>()
                                                            as i32)
                                                            == (AS_BC_PSH_V_PTR as i32)))
                                                        && ((*((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                            .cast::<Ptr>())
                                                        .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                                                        .cast::<i16>()
                                                            as i32)
                                                            != 0i32))
                                                    {
                                                        instr = *instr
                                                            .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                            .cast::<Ptr>();
                                                        *instr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>() = AS_BC_LOAD_R_OBJ_R;
                                                        *instr
                                                            .add(AS_C_BYTE_INSTRUCTION_SIZE)
                                                            .cast::<i32>() = forms::layout(
                                                            AS_BC_LOAD_R_OBJ_R as usize,
                                                        )
                                                        .words;
                                                        *instr
                                                            .add(AS_C_BYTE_INSTRUCTION_STACK_INC)
                                                            .cast::<i32>() = forms::layout(
                                                            AS_BC_LOAD_R_OBJ_R as usize,
                                                        )
                                                        .stack_delta;
                                                        *instr
                                                            .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                                                            .wrapping_add(2)
                                                            .cast::<i16>() = *((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                                            .cast::<Ptr>())
                                                        .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                                                        .cast::<i16>();
                                                        *instr
                                                            .add(AS_C_BYTE_INSTRUCTION_ARG)
                                                            .cast::<u32>() = *((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                                            .cast::<Ptr>())
                                                        .add(AS_C_BYTE_INSTRUCTION_ARG))
                                                        .cast::<u32>();
                                                        self::as_c_byte_code_delete_instruction(
                                                            this,
                                                            *instr
                                                                .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                                                .cast::<Ptr>(),
                                                        );
                                                        self::as_c_byte_code_delete_instruction(
                                                            this, curr,
                                                        );
                                                        instr = self::as_c_byte_code_go_forward(
                                                            this, instr,
                                                        );
                                                    } else {
                                                        if (((!instr.is_null()
                                                            && ((*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                .cast::<u32>()
                                                                as i32)
                                                                == (AS_BC_ADD_SI as i32)))
                                                            && !(*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                .cast::<Ptr>())
                                                            .is_null())
                                                            && ((*((*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                .cast::<Ptr>())
                                                            .add(AS_C_BYTE_INSTRUCTION_OP))
                                                            .cast::<u32>()
                                                                as i32)
                                                                == (AS_BC_PSF as i32)))
                                                        {
                                                            instr = *instr
                                                                .add(AS_C_BYTE_INSTRUCTION_PREV)
                                                                .cast::<Ptr>();
                                                            *instr
                                                                .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                .cast::<u32>() = AS_BC_LOAD_V_OBJ_R;
                                                            *instr
                                                                .add(AS_C_BYTE_INSTRUCTION_SIZE)
                                                                .cast::<i32>() = forms::layout(
                                                                AS_BC_LOAD_V_OBJ_R as usize,
                                                            )
                                                            .words;
                                                            *instr
                                                                .add(
                                                                    AS_C_BYTE_INSTRUCTION_STACK_INC,
                                                                )
                                                                .cast::<i32>() = forms::layout(
                                                                AS_BC_LOAD_V_OBJ_R as usize,
                                                            )
                                                            .stack_delta;
                                                            *instr
                                                                .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                                                                .wrapping_add(2)
                                                                .cast::<i16>() = *((*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                                                .cast::<Ptr>())
                                                            .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                                                            .cast::<i16>();
                                                            *instr
                                                                .add(AS_C_BYTE_INSTRUCTION_ARG)
                                                                .cast::<u32>() = *((*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                                                .cast::<Ptr>())
                                                            .add(AS_C_BYTE_INSTRUCTION_ARG))
                                                            .cast::<u32>();
                                                            self::as_c_byte_code_delete_instruction(
                                                                this,
                                                                *instr
                                                                    .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                                                    .cast::<Ptr>(),
                                                            );
                                                            self::as_c_byte_code_delete_instruction(
                                                                this, curr,
                                                            );
                                                            instr = self::as_c_byte_code_go_forward(
                                                                this, instr,
                                                            );
                                                        }
                                                    }
                                                }
                                            } else {
                                                if ((curr_op as i32) == (AS_BC_REFCPY as i32)) {
                                                    // PSF x, REFCPY -> RefCpyV x
                                                    if (!instr.is_null()
                                                        && ((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>()
                                                            as i32)
                                                            == (AS_BC_PSF as i32)))
                                                    {
                                                        *curr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>() = AS_BC_REF_CPY_V;
                                                        *curr
                                                            .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                                                            .cast::<i16>() = *instr
                                                            .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                                                            .cast::<i16>();
                                                        *curr
                                                            .add(AS_C_BYTE_INSTRUCTION_STACK_INC)
                                                            .cast::<i32>() = forms::layout(
                                                            AS_BC_LOAD_V_OBJ_R as usize,
                                                        )
                                                        .stack_delta;
                                                        self::as_c_byte_code_delete_instruction(
                                                            this, instr,
                                                        );
                                                        instr = self::as_c_byte_code_go_forward(
                                                            this, curr,
                                                        );
                                                    }
                                                } else {
                                                    if ((((((curr_op as i32)
                                                        >= (AS_BC_JZ as i32))
                                                        && ((curr_op as i32)
                                                            <= (AS_BC_JNP as i32)))
                                                        || ((curr_op as i32)
                                                            == (AS_BC_J_LOW_Z as i32)))
                                                        || ((curr_op as i32)
                                                            == (AS_BC_J_LOW_NZ as i32)))
                                                        && !instr.is_null())
                                                    {
                                                        if ((((*instr
                                                            .add(AS_C_BYTE_INSTRUCTION_OP)
                                                            .cast::<u32>()
                                                            as i32)
                                                            == (AS_BC_TZ as i32))
                                                            && (((curr_op as i32)
                                                                == (AS_BC_JZ as i32))
                                                                || ((curr_op as i32)
                                                                    == (AS_BC_J_LOW_Z as i32))))
                                                            || (((*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                .cast::<u32>()
                                                                as i32)
                                                                == (AS_BC_TNZ as i32))
                                                                && (((curr_op as i32)
                                                                    == (AS_BC_JNZ as i32))
                                                                    || ((curr_op as i32)
                                                                        == (AS_BC_J_LOW_NZ
                                                                            as i32)))))
                                                        {
                                                            instr = self::as_c_byte_code_go_forward(this, self::as_c_byte_code_delete_first_change_next(this, instr, AS_BC_JNZ));
                                                        } else {
                                                            if ((((*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                .cast::<u32>()
                                                                as i32)
                                                                == (AS_BC_TNZ as i32))
                                                                && (((curr_op as i32)
                                                                    == (AS_BC_JZ as i32))
                                                                    || ((curr_op as i32)
                                                                        == (AS_BC_J_LOW_Z
                                                                            as i32))))
                                                                || (((*instr
                                                                    .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                    .cast::<u32>()
                                                                    as i32)
                                                                    == (AS_BC_TZ as i32))
                                                                    && (((curr_op as i32)
                                                                        == (AS_BC_JNZ as i32))
                                                                        || ((curr_op as i32)
                                                                            == (AS_BC_J_LOW_NZ
                                                                                as i32)))))
                                                            {
                                                                instr =
                                                                    self::as_c_byte_code_go_forward(this, self::as_c_byte_code_delete_first_change_next(this, instr, AS_BC_JZ));
                                                            } else {
                                                                if ((((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_TS as i32))
                                                                    && (((curr_op as i32) == (AS_BC_JZ as i32)) || ((curr_op as i32) == (AS_BC_J_LOW_Z as i32))))
                                                                    || (((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_TNS as i32))
                                                                        && (((curr_op as i32) == (AS_BC_JNZ as i32)) || ((curr_op as i32) == (AS_BC_J_LOW_NZ as i32)))))
                                                                {
                                                                    instr = self::as_c_byte_code_go_forward(
                                                                        this,
                                                                        self::as_c_byte_code_delete_first_change_next(this, instr, AS_BC_JNS),
                                                                    );
                                                                } else {
                                                                    if ((((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_TNS as i32))
                                                                        && (((curr_op as i32) == (AS_BC_JZ as i32)) || ((curr_op as i32) == (AS_BC_J_LOW_Z as i32))))
                                                                        || (((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_TS as i32))
                                                                            && (((curr_op as i32) == (AS_BC_JNZ as i32)) || ((curr_op as i32) == (AS_BC_J_LOW_NZ as i32)))))
                                                                    {
                                                                        instr = self::as_c_byte_code_go_forward(
                                                                            this,
                                                                            self::as_c_byte_code_delete_first_change_next(this, instr, AS_BC_JS),
                                                                        );
                                                                    } else {
                                                                        if ((((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_TP as i32))
                                                                            && (((curr_op as i32) == (AS_BC_JZ as i32)) || ((curr_op as i32) == (AS_BC_J_LOW_Z as i32))))
                                                                            || (((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_TNP as i32))
                                                                                && (((curr_op as i32) == (AS_BC_JNZ as i32))
                                                                                    || ((curr_op as i32) == (AS_BC_J_LOW_NZ as i32)))))
                                                                        {
                                                                            instr = self::as_c_byte_code_go_forward(
                                                                                this,
                                                                                self::as_c_byte_code_delete_first_change_next(this, instr, AS_BC_JNP),
                                                                            );
                                                                        } else {
                                                                            if ((((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_TNP as i32))
                                                                                && (((curr_op as i32) == (AS_BC_JZ as i32)) || ((curr_op as i32) == (AS_BC_J_LOW_Z as i32))))
                                                                                || (((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_TP as i32))
                                                                                    && (((curr_op as i32) == (AS_BC_JNZ as i32))
                                                                                        || ((curr_op as i32) == (AS_BC_J_LOW_NZ as i32)))))
                                                                            {
                                                                                instr = self::as_c_byte_code_go_forward(
                                                                                    this,
                                                                                    self::as_c_byte_code_delete_first_change_next(this, instr, AS_BC_JP),
                                                                                );
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        if (((curr_op as i32)
                                                            == (AS_BC_FREE as i32))
                                                            && !instr.is_null())
                                                        {
                                                            // PSF, FREE -> FREE, PSF
                                                            if ((*instr
                                                                .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                .cast::<u32>()
                                                                as i32)
                                                                == (AS_BC_PSF as i32))
                                                            {
                                                                // This pattern usually happens when a function returns an object, or handle
                                                                // and then releases a temporary variable, possibly used in one of the arguments.
                                                                // By swapping the order of these instructions, the code can be further optimized
                                                                // to combine the PSF with the following instructions
                                                                self::as_c_byte_code_remove_instruction(this, curr);
                                                                self::as_c_byte_code_insert_before(
                                                                    this, instr, curr,
                                                                );
                                                                instr =
                                                                    self::as_c_byte_code_go_forward(
                                                                        this, instr,
                                                                    );
                                                            } else {
                                                                if ((*instr
                                                                    .add(AS_C_BYTE_INSTRUCTION_OP)
                                                                    .cast::<u32>()
                                                                    as i32)
                                                                    == (AS_BC_VAR as i32))
                                                                {
                                                                    // Swap the two instructions, so that the VAR instruction
                                                                    // gets closer to its corresponding GET instruction and thus
                                                                    // has a greater chance of getting optimized
                                                                    self::as_c_byte_code_remove_instruction(this, curr);
                                                                    self::as_c_byte_code_insert_before(this, instr, curr);
                                                                    instr = self::as_c_byte_code_go_forward(this, instr);
                                                                }
                                                            }
                                                        } else {
                                                            if ((curr_op as i32)
                                                                == (AS_BC_VAR as i32))
                                                            {
                                                                // VAR, PSF, GETOBJREF {PTR_SIZE} -> PshVPtr, PSF
                                                                if ((((!(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()
                                                                    && ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP)).cast::<u32>()
                                                                        as i32)
                                                                        == (AS_BC_PSF as i32)))
                                                                    && !(*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_NEXT))
                                                                        .cast::<Ptr>())
                                                                    .is_null())
                                                                    && ((*((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_NEXT))
                                                                        .cast::<Ptr>())
                                                                    .add(AS_C_BYTE_INSTRUCTION_OP))
                                                                    .cast::<u32>() as i32)
                                                                        == (AS_BC_GETOBJREF as i32)))
                                                                    && ((*((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_NEXT))
                                                                        .cast::<Ptr>())
                                                                    .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                                                                    .cast::<i16>() as i32)
                                                                        == 2i32))
                                                                {
                                                                    *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() = AS_BC_PSH_V_PTR;
                                                                    self::as_c_byte_code_delete_instruction(
                                                                        this,
                                                                        *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_NEXT)).cast::<Ptr>(),
                                                                    );
                                                                    instr = self::as_c_byte_code_go_forward(this, curr);
                                                                } else {
                                                                    if ((!(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()
                                                                        && ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
                                                                            .cast::<u32>()
                                                                            as i32)
                                                                            == (AS_BC_GETREF as i32)))
                                                                        && ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
                                                                            .cast::<i16>()
                                                                            as i32)
                                                                            == 0i32))
                                                                    {
                                                                        self::as_c_byte_code_change_first_delete_next(this, curr, AS_BC_PSF);
                                                                        instr = self::as_c_byte_code_go_forward(this, curr);
                                                                    } else {
                                                                        if ((!(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()
                                                                            && ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
                                                                                .cast::<u32>()
                                                                                as i32)
                                                                                == (AS_BC_GETOBJREF as i32)))
                                                                            && ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
                                                                                .cast::<i16>()
                                                                                as i32)
                                                                                == 0i32))
                                                                        {
                                                                            self::as_c_byte_code_change_first_delete_next(this, curr, AS_BC_PSH_V_PTR);
                                                                            instr = self::as_c_byte_code_go_forward(this, curr);
                                                                        }
                                                                    }
                                                                }
                                                                // VAR, PSF, GETREF {PTR_SIZE} -> PSF, PSF
                                                                if ((((!(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()
                                                                    && ((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP)).cast::<u32>()
                                                                        as i32)
                                                                        == (AS_BC_PSF as i32)))
                                                                    && !(*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_NEXT))
                                                                        .cast::<Ptr>())
                                                                    .is_null())
                                                                    && ((*((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_NEXT))
                                                                        .cast::<Ptr>())
                                                                    .add(AS_C_BYTE_INSTRUCTION_OP))
                                                                    .cast::<u32>() as i32)
                                                                        == (AS_BC_GETREF as i32)))
                                                                    && ((*((*((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_NEXT))
                                                                        .cast::<Ptr>())
                                                                    .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                                                                    .cast::<i16>() as i32)
                                                                        == 2i32))
                                                                {
                                                                    *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() = AS_BC_PSF;
                                                                    self::as_c_byte_code_delete_instruction(
                                                                        this,
                                                                        *((*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_NEXT)).cast::<Ptr>(),
                                                                    );
                                                                    instr = self::as_c_byte_code_go_forward(this, curr);
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // Optimize unnecessary refcpy for return handle. This scenario only happens for return statements
        // and LOADOBJ can only be the last instruction before the RET, so doing this check after the rest of
        // the optimizations have taken place saves us time.
        if ((!(*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).is_null()
            && ((*((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
                .cast::<u32>() as i32)
                == (AS_BC_LOADOBJ as i32)))
            && self::as_c_byte_code_is_temporary(
                this,
                (*((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
                    .cast::<i16>() as i32),
            ))
        {
            // A temporary handle is being loaded into the object register.
            // Let's look for a trivial RefCpyV to that temporary variable, and a Free of the original
            // variable. If this is found, then we can simply load the original value into the register
            // and avoid both the RefCpy and the Free.
            let mut temp_var: i16 = *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>();
            let mut freed_vars_storage =
                std::pin::pin!(Storage::<32>::new(Some(array::Array::<i16>::destroy)));
            let freed_vars = freed_vars_storage.create(|dst| {
                array::init(dst);
            });
            instr = *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_PREV))
            .cast::<Ptr>();

            instr = *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
            while (!instr.is_null()
                && ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_FREE as i32)))
            {
                array::Array::<i16>::push_last(freed_vars, instr.add(AS_C_BYTE_INSTRUCTION_W_ARG));
                instr = *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
            }
            // If there is any non-trivial cleanups, e.g. call to destructors, then we skip this optimizations
            // TODO: runtime optimize: Do we need to skip it? Is there really a chance the local variable
            // will be invalidated while the destructor, or any other function for
            // that matter, is being called?
            if (!instr.is_null()
                && ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_BLOCK as i32)))
            {
                // We expect a sequence PshVPtr, RefCpyV, PopPtr just before the clean up block
                instr = *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
                if (!instr.is_null()
                    && ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                        == (AS_BC_POP_PTR as i32)))
                {
                    instr = *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
                }
                if ((!instr.is_null()
                    && ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                        == (AS_BC_REF_CPY_V as i32)))
                    && ((*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                        == (temp_var as i32)))
                {
                    instr = *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
                }
                if ((!instr.is_null()
                    && ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                        == (AS_BC_PSH_V_PTR as i32)))
                    && array::Array::<i16>::exists(
                        freed_vars,
                        instr.add(AS_C_BYTE_INSTRUCTION_W_ARG),
                    ))
                {
                    // Update the LOADOBJ to load the local variable directly
                    temp_var = *instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>();
                    *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG))
                    .cast::<i16>() = temp_var;
                    // Remove the copy of the local variable into the temp
                    self::as_c_byte_code_delete_instruction(
                        this,
                        *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                    );
                    self::as_c_byte_code_delete_instruction(
                        this,
                        *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                    );
                    self::as_c_byte_code_delete_instruction(this, instr);
                    // Find and remove the FREE instruction for the local variable too
                    instr = *((*((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>())
                        .add(AS_C_BYTE_INSTRUCTION_PREV))
                    .cast::<Ptr>())
                    .add(AS_C_BYTE_INSTRUCTION_PREV))
                    .cast::<Ptr>();
                    'cycle_3: while (!instr.is_null()) {
                        if ((*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                            == (temp_var as i32))
                        {
                            self::as_c_byte_code_delete_instruction(this, instr);
                            break 'cycle_3;
                        }
                        instr = *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
                    }
                }
            }
        }
    }
}

// asCByteCode::Optimize
#[unsafe(export_name = "_ZN11asCByteCode8OptimizeEv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_optimize(this: Ptr) {
    unsafe {
        if (!(*(((*this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
            .add(OPTIMIZE_BYTE_CODE))
        .cast::<bool>()))
        {
            return;
        }
        let mut instr: Ptr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        while (!instr.is_null()) {
            'body_1: {
                let mut curr: Ptr = instr;
                instr = *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
                let mut curr_op: u32 = *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>();
                // Delete JitEntry if the JIT instructions are not supposed to be included
                if (((curr_op as i32) == (AS_BC_JIT_ENTRY as i32))
                    && !(*(((*this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_EP))
                    .add(INCLUDE_JIT_INSTRUCTIONS))
                    .cast::<bool>()))
                {
                    instr = self::as_c_byte_code_go_back(
                        this,
                        self::as_c_byte_code_delete_instruction(this, curr),
                    );
                    break 'body_1;
                }
                if (!instr.is_null()) {
                    let mut instr_op: u32 = *instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>();
                    // PopPtr, RET b -> RET b
                    if (((curr_op as i32) == (AS_BC_POP_PTR as i32))
                        && ((instr_op as i32) == (AS_BC_RET as i32)))
                    {
                        // Delete PopPtr
                        instr = self::as_c_byte_code_go_back(
                            this,
                            self::as_c_byte_code_delete_instruction(this, curr),
                        );
                    } else {
                        if ((curr_op as i32) == (AS_BC_SUSPEND as i32)) {
                            // SUSPEND, JitEntry, SUSPEND -> SUSPEND
                            if ((((instr_op as i32) == (AS_BC_JIT_ENTRY as i32))
                                && !(*instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                    .is_null())
                                && ((*((*instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                    .add(AS_C_BYTE_INSTRUCTION_OP))
                                .cast::<u32>() as i32)
                                    == (AS_BC_SUSPEND as i32)))
                            {
                                // Delete the two first instructions
                                self::as_c_byte_code_delete_instruction(this, instr);
                                instr = self::as_c_byte_code_go_back(
                                    this,
                                    self::as_c_byte_code_delete_instruction(this, curr),
                                );
                            } else {
                                if ((instr_op as i32) == (AS_BC_SUSPEND as i32)) {
                                    // Delete the first instruction
                                    instr = self::as_c_byte_code_go_back(
                                        this,
                                        self::as_c_byte_code_delete_instruction(this, curr),
                                    );
                                } else {
                                    if ((((instr_op as i32) == (AS_BC_BLOCK as i32))
                                        && !(*instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                            .is_null())
                                        && ((*((*instr
                                            .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                            .cast::<Ptr>())
                                        .add(AS_C_BYTE_INSTRUCTION_OP))
                                        .cast::<u32>()
                                            as i32)
                                            == (AS_BC_SUSPEND as i32)))
                                    {
                                        // Delete the first instruction
                                        instr = self::as_c_byte_code_go_back(
                                            this,
                                            self::as_c_byte_code_delete_instruction(this, curr),
                                        );
                                    }
                                }
                            }
                        } else {
                            if ((curr_op as i32) == (AS_BC_LINE as i32)) {
                                // LINE, JitEntry, LINE -> LINE
                                if ((((instr_op as i32) == (AS_BC_JIT_ENTRY as i32))
                                    && !(*instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                        .is_null())
                                    && ((*((*instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                        .add(AS_C_BYTE_INSTRUCTION_OP))
                                    .cast::<u32>()
                                        as i32)
                                        == (AS_BC_LINE as i32)))
                                {
                                    // Delete the two first instructions
                                    self::as_c_byte_code_delete_instruction(this, instr);
                                    instr = self::as_c_byte_code_go_back(
                                        this,
                                        self::as_c_byte_code_delete_instruction(this, curr),
                                    );
                                } else {
                                    if ((((instr_op as i32) == (AS_BC_VAR_DECL as i32))
                                        && !(*instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                                            .is_null())
                                        && ((*((*instr
                                            .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                            .cast::<Ptr>())
                                        .add(AS_C_BYTE_INSTRUCTION_OP))
                                        .cast::<u32>()
                                            as i32)
                                            == (AS_BC_LINE as i32)))
                                    {
                                        // Delete the first instruction
                                        instr = self::as_c_byte_code_go_back(
                                            this,
                                            self::as_c_byte_code_delete_instruction(this, curr),
                                        );
                                    } else {
                                        if ((instr_op as i32) == (AS_BC_LINE as i32)) {
                                            // Delete the first instruction
                                            instr = self::as_c_byte_code_go_back(
                                                this,
                                                self::as_c_byte_code_delete_instruction(this, curr),
                                            );
                                        } else {
                                            if ((((instr_op as i32) == (AS_BC_BLOCK as i32))
                                                && !(*instr
                                                    .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                                    .cast::<Ptr>())
                                                .is_null())
                                                && ((*((*instr
                                                    .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                                    .cast::<Ptr>())
                                                .add(AS_C_BYTE_INSTRUCTION_OP))
                                                .cast::<u32>()
                                                    as i32)
                                                    == (AS_BC_LINE as i32)))
                                            {
                                                // Delete the first instruction
                                                instr = self::as_c_byte_code_go_back(
                                                    this,
                                                    self::as_c_byte_code_delete_instruction(
                                                        this, curr,
                                                    ),
                                                );
                                            }
                                        }
                                    }
                                }
                            } else {
                                if ((((curr_op as i32) == (AS_BC_JMP as i32))
                                    && ((instr_op as i32) == (AS_BC_LABEL as i32)))
                                    && (*curr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<i32>()
                                        == (*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>()
                                            as i32)))
                                {
                                    instr = self::as_c_byte_code_go_back(
                                        this,
                                        self::as_c_byte_code_delete_instruction(this, curr),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// asCByteCode::IsTempVarReadByInstr
#[unsafe(export_name = "_ZN11asCByteCode20IsTempVarReadByInstrEP18asCByteInstructioni")]
pub(crate) unsafe extern "C" fn as_c_byte_code_is_temp_var_read_by_instr(
    this: Ptr,
    mut curr: Ptr,
    mut offset: i32,
) -> bool {
    unsafe {
        // Which instructions read from variables?
        if (((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
            as i32)
            == (AS_BCTYPE_W_W_R_W_R_W_ARG as i32))
            && (((*curr
                .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                .wrapping_add(2)
                .cast::<i16>() as i32)
                == offset)
                || ((*curr
                    .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                    .wrapping_add(4)
                    .cast::<i16>() as i32)
                    == offset)))
        {
            return true;
        } else {
            if ((((((((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize)
                .form as i32)
                == (AS_BCTYPE_R_W_ARG as i32))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_R_W_DW_ARG as i32)))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_R_W_QW_ARG as i32)))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_R_W_W_DW_ARG as i32)))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_R_W_DW_DW_ARG as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_FREE as i32)))
                && ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32) == offset))
            {
                return true;
            } else {
                if ((((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize)
                    .form as i32)
                    == (AS_BCTYPE_W_W_R_W_ARG as i32))
                    || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize)
                        .form as i32)
                        == (AS_BCTYPE_W_W_R_W_DW_ARG as i32)))
                    && ((*curr
                        .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                        .wrapping_add(2)
                        .cast::<i16>() as i32)
                        == offset))
                {
                    return true;
                } else {
                    if (((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize)
                        .form as i32)
                        == (AS_BCTYPE_R_W_R_W_ARG as i32))
                        && (((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                            == offset)
                            || ((*curr
                                .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                                .wrapping_add(2)
                                .cast::<i16>() as i32)
                                == offset)))
                    {
                        return true;
                    } else {
                        if (((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                            == (AS_BC_LOAD_THIS_R as i32))
                            && (offset == 0i32))
                        {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
}

// asCByteCode::IsInstrJmpOrLabel
#[unsafe(export_name = "_ZN11asCByteCode17IsInstrJmpOrLabelEP18asCByteInstruction")]
pub(crate) unsafe extern "C" fn as_c_byte_code_is_instr_jmp_or_label(
    this: Ptr,
    mut curr: Ptr,
) -> bool {
    unsafe {
        if ((((((((((((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
            == (AS_BC_JS as i32))
            || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_JNS as i32)))
            || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_JP as i32)))
            || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_JNP as i32)))
            || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_JMPP as i32)))
            || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_JMP as i32)))
            || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_JZ as i32)))
            || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_JNZ as i32)))
            || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_J_LOW_Z as i32)))
            || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_J_LOW_NZ as i32)))
            || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_LABEL as i32)))
        {
            return true;
        }
        false
    }
}

// asCByteCode::IsTempVarOverwrittenByInstr
#[unsafe(export_name = "_ZN11asCByteCode27IsTempVarOverwrittenByInstrEP18asCByteInstructioni")]
pub(crate) unsafe extern "C" fn as_c_byte_code_is_temp_var_overwritten_by_instr(
    this: Ptr,
    mut curr: Ptr,
    mut offset: i32,
) -> bool {
    unsafe {
        // Which instructions overwrite the variable or discard it?
        if (((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_RET as i32))
            || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_SUSPEND as i32)))
        {
            return true;
        } else {
            if (((((((((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize)
                .form as i32)
                == (AS_BCTYPE_W_W_R_W_R_W_ARG as i32))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_W_W_R_W_ARG as i32)))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_W_W_R_W_DW_ARG as i32)))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_W_W_ARG as i32)))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_W_W_W_ARG as i32)))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_W_W_DW_ARG as i32)))
                || ((forms::layout(*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form
                    as i32)
                    == (AS_BCTYPE_W_W_QW_ARG as i32)))
                && ((*curr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32) == offset))
            {
                return true;
            }
        }
        false
    }
}

// asCByteCode::IsTempVarRead
#[unsafe(export_name = "_ZN11asCByteCode13IsTempVarReadEP18asCByteInstructioni")]
pub(crate) unsafe extern "C" fn as_c_byte_code_is_temp_var_read(
    this: Ptr,
    mut curr: Ptr,
    mut offset: i32,
) -> bool {
    unsafe {
        let mut open_paths_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let open_paths = open_paths_storage.create(|dst| {
            array::init(dst);
        });
        let mut closed_paths_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let closed_paths = closed_paths_storage.create(|dst| {
            array::init(dst);
        });
        // We're not interested in the first instruction, since it is the one that sets the variable
        array::Array::<Ptr>::push_last(open_paths, curr.add(AS_C_BYTE_INSTRUCTION_NEXT));
        while (array::get_length(open_paths) != 0u32) {
            curr = array::Array::<Ptr>::pop_last(open_paths);
            // Add the instruction to the closed paths so that we don't verify it again
            array::Array::<Ptr>::push_last(closed_paths, (&raw mut curr).cast::<u8>());
            'cycle_2: while (!curr.is_null()) {
                if self::as_c_byte_code_is_temp_var_read_by_instr(this, curr, offset) {
                    return true;
                }
                if self::as_c_byte_code_is_temp_var_overwritten_by_instr(this, curr, offset) {
                    break 'cycle_2;
                }
                // In case of jumps, we must follow the each of the paths
                if ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JMP as i32))
                {
                    let mut label: i32 = *curr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<i32>();
                    let mut r: i32 = self::as_c_byte_code_find_label(
                        this,
                        label,
                        curr,
                        (&raw mut curr).cast::<u8>(),
                        null_mut::<u8>(),
                    );
                    if (((r >= 0i32)
                        && !(array::Array::<Ptr>::exists(
                            closed_paths,
                            (&raw mut curr).cast::<u8>(),
                        )))
                        && !(array::Array::<Ptr>::exists(open_paths, (&raw mut curr).cast::<u8>())))
                    {
                        array::Array::<Ptr>::push_last(open_paths, (&raw mut curr).cast::<u8>());
                    }
                    break 'cycle_2;
                } else {
                    if (((((((((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                        == (AS_BC_JZ as i32))
                        || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                            == (AS_BC_JNZ as i32)))
                        || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                            == (AS_BC_JS as i32)))
                        || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                            == (AS_BC_JNS as i32)))
                        || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                            == (AS_BC_JP as i32)))
                        || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                            == (AS_BC_JNP as i32)))
                        || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                            == (AS_BC_J_LOW_Z as i32)))
                        || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                            == (AS_BC_J_LOW_NZ as i32)))
                    {
                        let mut dest: Ptr = null_mut::<u8>();
                        let mut label_2: i32 = *curr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<i32>();
                        let mut r_2: i32 = self::as_c_byte_code_find_label(
                            this,
                            label_2,
                            curr,
                            (&raw mut dest).cast::<u8>(),
                            null_mut::<u8>(),
                        );
                        if (((r_2 >= 0i32)
                            && !(array::Array::<Ptr>::exists(
                                closed_paths,
                                (&raw mut dest).cast::<u8>(),
                            )))
                            && !(array::Array::<Ptr>::exists(
                                open_paths,
                                (&raw mut dest).cast::<u8>(),
                            )))
                        {
                            array::Array::<Ptr>::push_last(
                                open_paths,
                                (&raw mut dest).cast::<u8>(),
                            );
                        }
                    } else {
                        if ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                            == (AS_BC_JMPP as i32))
                        {
                            // A JMPP instruction is always followed by a series of JMP instructions
                            // that give the real destination (like a look-up table). We need add all
                            // of these as open paths.
                            curr = *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
                            while ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                                == (AS_BC_JMP as i32))
                            {
                                let mut dest_2: Ptr = null_mut::<u8>();
                                let mut label_3: i32 =
                                    *curr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<i32>();
                                let mut r_3: i32 = self::as_c_byte_code_find_label(
                                    this,
                                    label_3,
                                    curr,
                                    (&raw mut dest_2).cast::<u8>(),
                                    null_mut::<u8>(),
                                );
                                if (((r_3 >= 0i32)
                                    && !(array::Array::<Ptr>::exists(
                                        closed_paths,
                                        (&raw mut dest_2).cast::<u8>(),
                                    )))
                                    && !(array::Array::<Ptr>::exists(
                                        open_paths,
                                        (&raw mut dest_2).cast::<u8>(),
                                    )))
                                {
                                    array::Array::<Ptr>::push_last(
                                        open_paths,
                                        (&raw mut dest_2).cast::<u8>(),
                                    );
                                }
                                curr = *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
                            }

                            break 'cycle_2;
                        }
                    }
                }
                curr = *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
            }
        }
        false
    }
}

// asCByteCode::IsTempRegUsed
#[unsafe(export_name = "_ZN11asCByteCode13IsTempRegUsedEP18asCByteInstruction")]
pub(crate) unsafe extern "C" fn as_c_byte_code_is_temp_reg_used(this: Ptr, mut curr: Ptr) -> bool {
    unsafe {
        // We're not interested in the first instruction, since it is the one that sets the register
        while (!(*curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()) {
            curr = *curr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
            // Which instructions read from the register?
            if ((((((((((((((((((((((((((((((((((((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                as i32)
                == (AS_BC_IN_CI as i32))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_IN_CI16 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_IN_CI8 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_IN_CF as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_IN_CD as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_DE_CI as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_DE_CI16 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_DE_CI8 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_DE_CF as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_DE_CD as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_WRTV1 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_WRTV2 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_WRTV4 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_WRTV8 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_RDR1 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_RDR2 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_RDR4 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_RDR8 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_PSH_R_PTR as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CPY_RTO_V4 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CPY_RTO_V8 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_TZ as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_TNZ as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_TS as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_TNS as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_TP as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_TNP as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JZ as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JNZ as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_J_LOW_Z as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_J_LOW_NZ as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JS as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JNS as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JP as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JNP as i32)))
            {
                return true;
            }
            // Which instructions overwrite the register or discard the value?
            if (((((((((((((((((((((((((((((((((((((((*curr
                .add(AS_C_BYTE_INSTRUCTION_OP)
                .cast::<u32>()
                as i32)
                == (AS_BC_CALL as i32))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_POP_R_PTR as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_CALLSYS as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_CALLBND as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_THISCALL1 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_SUSPEND as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_ALLOC as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_CPY_VTO_R4 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_LD_G_RD_R4 as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_LDG as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_LDV as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_TZ as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_TNZ as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_TS as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_TNS as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_TP as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                    as i32)
                    == (AS_BC_TNP as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JS as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JNS as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JP as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JNP as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JMPP as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JMP as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JZ as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JNZ as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_J_LOW_Z as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_J_LOW_NZ as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CM_PI as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CM_PU as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CM_PF as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CM_PD as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CMP_II as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CMP_IU as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CMP_IF as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_LABEL as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_LOAD_THIS_R as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_LOAD_R_OBJ_R as i32)))
                || ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_LOAD_V_OBJ_R as i32)))
            {
                return false;
            }
        }
        false
    }
}

// asCByteCode::IsSimpleExpression
#[unsafe(export_name = "_ZN11asCByteCode18IsSimpleExpressionEv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_is_simple_expression(this: Ptr) -> bool {
    unsafe {
        // A simple expression is one that cannot be suspended at any time, i.e.
        // it doesn't have any calls to other routines, and doesn't have any suspend instructions
        let mut instr: Ptr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        while (!instr.is_null()) {
            if (((((((((((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_ALLOC as i32))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CALL as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CALLSYS as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_SUSPEND as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_LINE as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_FREE as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CALL_PTR as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CALLINTF as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_CALLBND as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_THISCALL1 as i32)))
            {
                return false;
            }
            instr = *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
        true
    }
}

// asCByteCode::ExtractLineNumbers
#[unsafe(export_name = "_ZN11asCByteCode18ExtractLineNumbersEv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_extract_line_numbers(this: Ptr) {
    unsafe {
        let mut last_line_pos: i32 = 1i32.wrapping_neg();
        let mut pos: i32 = 0i32;
        let mut instr: Ptr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        while (!instr.is_null()) {
            let mut curr: Ptr = instr;
            instr = *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
            if ((*curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_LINE as i32)) {
                if (last_line_pos == pos) {
                    array::Array::<i32>::pop_last(this.add(AS_C_BYTE_CODE_LINE_NUMBERS));
                    array::Array::<i32>::pop_last(this.add(AS_C_BYTE_CODE_LINE_NUMBERS));
                    array::Array::<i32>::pop_last(this.add(AS_C_BYTE_CODE_SECTION_IDXS));
                }
                last_line_pos = pos;
                array::Array::<i32>::push_last(
                    this.add(AS_C_BYTE_CODE_LINE_NUMBERS),
                    (&raw mut pos).cast::<u8>(),
                );
                array::Array::<i32>::push_last(
                    this.add(AS_C_BYTE_CODE_LINE_NUMBERS),
                    curr.add(AS_C_BYTE_INSTRUCTION_ARG),
                );
                array::Array::<i32>::push_last(
                    this.add(AS_C_BYTE_CODE_SECTION_IDXS),
                    curr.add(AS_C_BYTE_INSTRUCTION_ARG)
                        .wrapping_offset((1i32 as isize) * 4),
                );
                if (!(*(((*this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_EP))
                .add(BUILD_WITHOUT_LINE_CUES))
                .cast::<bool>()))
                {
                    // Transform BC_LINE into BC_SUSPEND
                    *curr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() = AS_BC_SUSPEND;
                    *curr.add(AS_C_BYTE_INSTRUCTION_SIZE).cast::<i32>() =
                        forms::layout(AS_BC_SUSPEND as usize).words;
                    pos = pos.wrapping_add(*curr.add(AS_C_BYTE_INSTRUCTION_SIZE).cast::<i32>());
                } else {
                    // Delete the instruction
                    self::as_c_byte_code_delete_instruction(this, curr);
                }
            } else {
                pos = pos.wrapping_add(*curr.add(AS_C_BYTE_INSTRUCTION_SIZE).cast::<i32>());
            }
        }
    }
}

// asCByteCode::ExtractObjectVariableInfo
#[unsafe(export_name = "_ZN11asCByteCode25ExtractObjectVariableInfoEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_byte_code_extract_object_variable_info(
    this: Ptr,
    mut out_func: Ptr,
) {
    unsafe {
        let mut pos: u32 = (0i32 as u32);
        let mut instr: Ptr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        let mut block_level: i32 = 0i32;
        while (!instr.is_null()) {
            if ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32) == (AS_BC_BLOCK as i32))
            {
                let mut info_storage = std::pin::pin!(Storage::<12>::new(None));
                let info = info_storage.create(|dst| {
                    zero_bytes(dst, 12);
                });
                *info
                    .add(AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS)
                    .cast::<u32>() = pos;
                *info
                    .add(AS_S_OBJECT_VARIABLE_INFO_VARIABLE_OFFSET)
                    .cast::<i32>() = 0i32;
                *info.add(AS_S_OBJECT_VARIABLE_INFO_OPTION).cast::<u32>() =
                    (if (*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() != 0i16) {
                        AS_BLOCK_BEGIN
                    } else {
                        AS_BLOCK_END
                    });
                if ((*info.add(AS_S_OBJECT_VARIABLE_INFO_OPTION).cast::<u32>() as i32)
                    == (AS_BLOCK_BEGIN as i32))
                {
                    block_level = block_level.wrapping_add(1i32);
                    super::array::Array::<super::array::Record<12>>::push_last(
                        (*out_func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                        info,
                    );
                } else {
                    block_level = block_level.wrapping_sub(1i32);

                    if (((*((super::array::raw_at::<12>(
                        (*out_func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                        (array::get_length(
                            (*out_func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                        ))
                        .wrapping_sub(1i32 as u32),
                    ))
                    .add(AS_S_OBJECT_VARIABLE_INFO_OPTION))
                    .cast::<u32>() as i32)
                        == (AS_BLOCK_BEGIN as i32))
                        && (*((super::array::raw_at::<12>(
                            (*out_func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                            (array::get_length(
                                (*out_func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                    .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                            ))
                            .wrapping_sub(1i32 as u32),
                        ))
                        .add(AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS))
                        .cast::<u32>()
                            == pos))
                    {
                        {
                            let mut tmp = std::pin::pin!(Storage::<12>::new(None));
                            tmp.create(|dst| {
                                super::array::Array::<super::array::Record<12>>::pop_into(
                                    dst,
                                    (*out_func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                        .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                                );
                            });
                        }
                    } else {
                        super::array::Array::<super::array::Record<12>>::push_last(
                            (*out_func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                            info,
                        );
                    }
                }
            } else {
                if ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_OBJ_INFO as i32))
                {
                    let mut info_2_storage = std::pin::pin!(Storage::<12>::new(None));
                    let info_2 = info_2_storage.create(|dst| {
                        zero_bytes(dst, 12);
                    });
                    *info_2
                        .add(AS_S_OBJECT_VARIABLE_INFO_PROGRAM_POS)
                        .cast::<u32>() = pos;
                    *info_2
                        .add(AS_S_OBJECT_VARIABLE_INFO_VARIABLE_OFFSET)
                        .cast::<i32>() =
                        (*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32);
                    *info_2.add(AS_S_OBJECT_VARIABLE_INFO_OPTION).cast::<u32>() =
                        (*instr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<i32>() as u32);
                    super::array::Array::<super::array::Record<12>>::push_last(
                        (*out_func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLE_INFO),
                        info_2,
                    );
                } else {
                    if ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                        == (AS_BC_VAR_DECL as i32))
                    {
                        *((*(array::Array::<Ptr>::at(
                            (*out_func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_VARIABLES),
                            (*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as u32),
                        ))
                        .cast::<Ptr>())
                        .add(AS_S_SCRIPT_VARIABLE_DECLARED_AT_PROGRAM_POS))
                        .cast::<u32>() = pos;
                    } else {
                        pos = pos.wrapping_add(
                            (*instr.add(AS_C_BYTE_INSTRUCTION_SIZE).cast::<i32>() as u32),
                        );
                    }
                }
            }
            instr = *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
    }
}

// asCByteCode::GetSize
#[unsafe(export_name = "_ZN11asCByteCode7GetSizeEv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_get_size(this: Ptr) -> i32 {
    unsafe {
        let mut size: i32 = 0i32;
        let mut instr: Ptr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        while (!instr.is_null()) {
            size = size.wrapping_add(self::as_c_byte_instruction_get_size(instr));
            instr = *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
        size
    }
}

// asCByteCode::AddCode
#[unsafe(export_name = "_ZN11asCByteCode7AddCodeEPS_")]
pub(crate) unsafe extern "C" fn as_c_byte_code_add_code(this: Ptr, mut bc: Ptr) {
    unsafe {
        if (bc == this) {
            return;
        }
        if (!(*bc.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).is_null()) {
            if (*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).is_null() {
                *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() =
                    *bc.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
                *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>() =
                    *bc.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>();
                *bc.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() = null_mut::<u8>();
                *bc.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>() = null_mut::<u8>();
            } else {
                *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_NEXT))
                    .cast::<Ptr>() = *bc.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
                *((*bc.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_PREV))
                    .cast::<Ptr>() = *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>();
                *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>() =
                    *bc.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>();
                *bc.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() = null_mut::<u8>();
                *bc.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>() = null_mut::<u8>();
            }
        }
    }
}

// asCByteCode::AddInstruction
#[unsafe(export_name = "_ZN11asCByteCode14AddInstructionEv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_add_instruction(this: Ptr) -> i32 {
    unsafe {
        let mut ptr_2: Ptr = super::as_memory::alloc_instruction(
            (*this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_MEMORY_MGR),
        );
        if ptr_2.is_null() {
            // Out of memory
            return 0i32;
        }
        let mut instr: Ptr = {
            let placement = ptr_2;
            super::as_bytecode::construct_as_c_byte_instruction(placement);
            placement
        };
        if (*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).is_null() {
            *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() = {
                let place = this.add(AS_C_BYTE_CODE_LAST);
                *place.cast::<Ptr>() = instr;
                *place.cast::<Ptr>()
            };
        } else {
            self::as_c_byte_instruction_add_after(
                *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>(),
                instr,
            );
            *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>() = instr;
        }
        0i32
    }
}

// asCByteCode::AddInstructionFirst
#[unsafe(export_name = "_ZN11asCByteCode19AddInstructionFirstEv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_add_instruction_first(this: Ptr) -> i32 {
    unsafe {
        let mut ptr_2: Ptr = super::as_memory::alloc_instruction(
            (*this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_MEMORY_MGR),
        );
        if ptr_2.is_null() {
            // Out of memory
            return 0i32;
        }
        let mut instr: Ptr = {
            let placement = ptr_2;
            super::as_bytecode::construct_as_c_byte_instruction(placement);
            placement
        };
        if (*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).is_null() {
            *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() = {
                let place = this.add(AS_C_BYTE_CODE_LAST);
                *place.cast::<Ptr>() = instr;
                *place.cast::<Ptr>()
            };
        } else {
            self::as_c_byte_instruction_add_before(
                *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>(),
                instr,
            );
            *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() = instr;
        }
        0i32
    }
}

// asCByteCode::Call
#[unsafe(export_name = "_ZN11asCByteCode4CallE10asEBCInstrii")]
pub(crate) unsafe extern "C" fn as_c_byte_code_call(
    this: Ptr,
    mut instr: u32,
    mut func_id: i32,
    mut pop: i32,
) {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return;
        }

        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = instr;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(instr as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = pop.wrapping_neg();
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<i32>() = func_id;
        // Add a JitEntry instruction after function calls so that JIT's can resume execution
        self::as_c_byte_code_instr_ptr(this, AS_BC_JIT_ENTRY, null_mut::<u8>());
    }
}

// asCByteCode::CallPtr
#[unsafe(export_name = "_ZN11asCByteCode7CallPtrE10asEBCInstrii")]
pub(crate) unsafe extern "C" fn as_c_byte_code_call_ptr(
    this: Ptr,
    mut instr: u32,
    mut func_ptr_var: i32,
    mut pop: i32,
) {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return;
        }

        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = instr;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(instr as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = pop.wrapping_neg();
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = (func_ptr_var as i16);
        // Add a JitEntry instruction after function calls so that JIT's can resume execution
        self::as_c_byte_code_instr_ptr(this, AS_BC_JIT_ENTRY, null_mut::<u8>());
    }
}

// asCByteCode::Alloc
#[unsafe(export_name = "_ZN11asCByteCode5AllocE10asEBCInstrPvii")]
pub(crate) unsafe extern "C" fn as_c_byte_code_alloc(
    this: Ptr,
    mut instr: u32,
    mut obj_id: Ptr,
    mut func_id: i32,
    mut pop: i32,
) {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = instr;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(instr as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = pop.wrapping_neg();

        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<u64>() = (obj_id as u64);
        *(((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .wrapping_offset((2i32 as isize) * 4))
        .cast::<i32>() = func_id;
        // Add a JitEntry instruction after function calls so that JIT's can resume execution
        self::as_c_byte_code_instr_ptr(this, AS_BC_JIT_ENTRY, null_mut::<u8>());
    }
}

// asCByteCode::Ret
#[unsafe(export_name = "_ZN11asCByteCode3RetEi")]
pub(crate) unsafe extern "C" fn as_c_byte_code_ret(this: Ptr, mut pop: i32) {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return;
        }

        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = AS_BC_RET;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(AS_BC_RET as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = 0i32;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = (pop as i16);
    }
}

// asCByteCode::JmpP
#[unsafe(export_name = "_ZN11asCByteCode4JmpPEij")]
pub(crate) unsafe extern "C" fn as_c_byte_code_jmp_p(this: Ptr, mut var: i32, mut max: u32) {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return;
        }

        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = AS_BC_JMPP;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(AS_BC_JMPP as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(AS_BC_JMPP as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = (var as i16);
        // Store the largest jump that is made for PostProcess()
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<u32>() = max;
    }
}

// asCByteCode::Label
#[unsafe(export_name = "_ZN11asCByteCode5LabelEs")]
pub(crate) unsafe extern "C" fn as_c_byte_code_label(this: Ptr, mut label: i16) {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = AS_BC_LABEL;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = 0i32;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = 0i32;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = label;
    }
}

// asCByteCode::Line
#[unsafe(export_name = "_ZN11asCByteCode4LineEiii")]
pub(crate) unsafe extern "C" fn as_c_byte_code_line(
    this: Ptr,
    mut line: i32,
    mut column: i32,
    mut script_idx: i32,
) {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = AS_BC_LINE;
        // If the build is without line cues these instructions will be removed
        // otherwise they will be transformed into SUSPEND instructions.
        if (*(((*this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
            .add(BUILD_WITHOUT_LINE_CUES))
        .cast::<bool>())
        {
            *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
                .cast::<i32>() = 0i32;
        } else {
            *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
                .cast::<i32>() = forms::layout(AS_BC_SUSPEND as usize).words;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = 0i32;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<i32>() = ((line & 1048575i32) | (column & 4095i32).wrapping_shl(20i32 as u32));
        *(((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .wrapping_offset((1i32 as isize) * 4))
        .cast::<i32>() = script_idx;
        // Add a JitEntry after the line instruction to allow the JIT function to resume after a suspend
        self::as_c_byte_code_instr_ptr(this, AS_BC_JIT_ENTRY, null_mut::<u8>());
    }
}

// asCByteCode::ObjInfo
#[unsafe(export_name = "_ZN11asCByteCode7ObjInfoEii")]
pub(crate) unsafe extern "C" fn as_c_byte_code_obj_info(this: Ptr, mut offset: i32, mut info: i32) {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return;
        }
        // Add the special instruction that will be used to tell the exception
        // handler when an object is initialized and deinitialized.
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = AS_BC_OBJ_INFO;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = 0i32;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = 0i32;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = (offset as i16);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<i32>() = info;
    }
}

// asCByteCode::Block
#[unsafe(export_name = "_ZN11asCByteCode5BlockEb")]
pub(crate) unsafe extern "C" fn as_c_byte_code_block(this: Ptr, mut start: bool) {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = AS_BC_BLOCK;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = 0i32;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = 0i32;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = ((if start { 1i32 } else { 0i32 }) as i16);
    }
}

// asCByteCode::VarDecl
#[unsafe(export_name = "_ZN11asCByteCode7VarDeclEi")]
pub(crate) unsafe extern "C" fn as_c_byte_code_var_decl(this: Ptr, mut var_decl_idx: i32) {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = AS_BC_VAR_DECL;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = 0i32;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = 0i32;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = ((var_decl_idx as u16) as i16);
    }
}

// asCByteCode::FindLabel
#[unsafe(export_name = "_ZN11asCByteCode9FindLabelEiP18asCByteInstructionPS1_Pi")]
pub(crate) unsafe extern "C" fn as_c_byte_code_find_label(
    this: Ptr,
    mut label: i32,
    mut from: Ptr,
    mut dest: Ptr,
    mut position_delta: Ptr,
) -> i32 {
    unsafe {
        // Search forward
        let mut label_pos: i32 = self::as_c_byte_instruction_get_size(from).wrapping_neg();
        let mut label_instr: Ptr = from;
        'cycle_1: while (!label_instr.is_null()) {
            label_pos = label_pos.wrapping_add(self::as_c_byte_instruction_get_size(label_instr));
            label_instr = *label_instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
            if (!label_instr.is_null()
                && ((*label_instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_LABEL as i32)))
            {
                if ((*label_instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32) == label) {
                    break 'cycle_1;
                }
            }
        }
        if label_instr.is_null() {
            // Search backwards
            label_pos = self::as_c_byte_instruction_get_size(from).wrapping_neg();
            label_instr = from;
            'cycle_2: while (!label_instr.is_null()) {
                label_instr = *label_instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
                if (!label_instr.is_null()) {
                    label_pos =
                        label_pos.wrapping_sub(self::as_c_byte_instruction_get_size(label_instr));
                    if ((*label_instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                        == (AS_BC_LABEL as i32))
                    {
                        if ((*label_instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as i32)
                            == label)
                        {
                            break 'cycle_2;
                        }
                    }
                }
            }
        }
        if !label_instr.is_null() {
            if (!dest.is_null()) {
                *dest.cast::<Ptr>() = label_instr;
            }
            if (!position_delta.is_null()) {
                *position_delta.cast::<i32>() = label_pos;
            }
            return 0i32;
        }
        1i32.wrapping_neg()
    }
}

// asCByteCode::ResolveJumpAddresses
#[unsafe(export_name = "_ZN11asCByteCode20ResolveJumpAddressesEv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_resolve_jump_addresses(this: Ptr) -> i32 {
    unsafe {
        let mut instr: Ptr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        while (!instr.is_null()) {
            if ((((((((((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                == (AS_BC_JMP as i32))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JZ as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JNZ as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_J_LOW_Z as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_J_LOW_NZ as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JS as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JNS as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JP as i32)))
                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    == (AS_BC_JNP as i32)))
            {
                let mut label: i32 = *instr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<i32>();
                let mut label_pos_offset: i32 = 0i32;
                let mut r: i32 = self::as_c_byte_code_find_label(
                    this,
                    label,
                    instr,
                    null_mut::<u8>(),
                    (&raw mut label_pos_offset).cast::<u8>(),
                );
                if (r == 0i32) {
                    *instr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<i32>() = label_pos_offset;
                } else {
                    return 1i32.wrapping_neg();
                }
            }
            instr = *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
        0i32
    }
}

// asCByteCode::DeleteInstruction
#[unsafe(export_name = "_ZN11asCByteCode17DeleteInstructionEP18asCByteInstruction")]
pub(crate) unsafe extern "C" fn as_c_byte_code_delete_instruction(
    this: Ptr,
    mut instr: Ptr,
) -> Ptr {
    unsafe {
        if instr.is_null() {
            return null_mut::<u8>();
        }
        let mut ret: Ptr = (if !(*instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()).is_null() {
            *instr.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()
        } else {
            *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()
        });
        self::as_c_byte_code_remove_instruction(this, instr);
        super::as_memory::free_instruction(
            (*this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_MEMORY_MGR),
            instr,
        );
        ret
    }
}

// asCByteCode::Output
#[unsafe(export_name = "_ZN11asCByteCode6OutputEPj")]
pub(crate) unsafe extern "C" fn as_c_byte_code_output(this: Ptr, mut array: Ptr) {
    unsafe {
        let mut ap: Ptr = array;
        let mut instr: Ptr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        while (!instr.is_null()) {
            if (self::as_c_byte_instruction_get_size(instr) > 0i32) {
                *ap.cast::<u8>() = (*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as u8);
                *(ap.wrapping_offset(1i32 as isize)).cast::<u8>() = (0i32 as u8);
                'choice_2: {
                    match (forms::layout(*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as usize).form as i32)
                    {
                        key if key == (AS_BCTYPE_NO_ARG as i32) => {
                            *(ap.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() =
                                (0i32 as u16);
                        }
                        key if key == (AS_BCTYPE_W_W_R_W_R_W_ARG as i32) => {
                            *(ap.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() =
                                (*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as u16);
                            *(ap.wrapping_offset((2i32 as isize) * 2)).cast::<u16>() = (*instr
                                .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                                .wrapping_add(2)
                                .cast::<i16>()
                                as u16);
                            *(ap.wrapping_offset((3i32 as isize) * 2)).cast::<u16>() = (*instr
                                .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                                .wrapping_add(4)
                                .cast::<i16>()
                                as u16);
                        }
                        key if key == (AS_BCTYPE_W_W_DW_ARG as i32)
                            || key == (AS_BCTYPE_R_W_DW_ARG as i32)
                            || key == (AS_BCTYPE_W_DW_ARG as i32) =>
                        {
                            *(ap.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() =
                                (*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as u16);
                            *(ap.wrapping_offset((1i32 as isize) * 4)).cast::<u32>() =
                                *instr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<u32>();
                        }
                        key if key == (AS_BCTYPE_W_W_R_W_DW_ARG as i32)
                            || key == (AS_BCTYPE_R_W_W_DW_ARG as i32) =>
                        {
                            *(ap.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() =
                                (*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as u16);
                            *(ap.wrapping_offset((2i32 as isize) * 2)).cast::<u16>() = (*instr
                                .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                                .wrapping_add(2)
                                .cast::<i16>()
                                as u16);
                            *(ap.wrapping_offset((2i32 as isize) * 4)).cast::<u32>() =
                                *instr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<u32>();
                        }
                        key if key == (AS_BCTYPE_W_W_QW_ARG as i32)
                            || key == (AS_BCTYPE_R_W_QW_ARG as i32) =>
                        {
                            *(ap.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() =
                                (*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as u16);
                            ap.add(4).cast::<u64>().write_unaligned(
                                instr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<u64>().read(),
                            );
                        }
                        key if key == (AS_BCTYPE_W_ARG as i32)
                            || key == (AS_BCTYPE_R_W_ARG as i32)
                            || key == (AS_BCTYPE_W_W_ARG as i32) =>
                        {
                            *(ap.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() =
                                (*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as u16);
                        }
                        key if key == (AS_BCTYPE_W_W_R_W_ARG as i32)
                            || key == (AS_BCTYPE_R_W_R_W_ARG as i32)
                            || key == (AS_BCTYPE_W_W_W_ARG as i32) =>
                        {
                            *(ap.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() =
                                (*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as u16);
                            *(ap.wrapping_offset((2i32 as isize) * 2)).cast::<u16>() = (*instr
                                .add(AS_C_BYTE_INSTRUCTION_W_ARG)
                                .wrapping_add(2)
                                .cast::<i16>()
                                as u16);
                        }
                        key if key == (AS_BCTYPE_QW_DW_ARG as i32)
                            || key == (AS_BCTYPE_DW_DW_ARG as i32)
                            || key == (AS_BCTYPE_QW_ARG as i32)
                            || key == (AS_BCTYPE_DW_ARG as i32) =>
                        {
                            *(ap.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() =
                                (0i32 as u16);
                            super::records::copy(
                                ap.wrapping_offset((1i32 as isize) * 4),
                                instr.add(AS_C_BYTE_INSTRUCTION_ARG),
                                (self::as_c_byte_instruction_get_size(instr)
                                    .wrapping_mul(4i32)
                                    .wrapping_sub(4i32) as u64),
                            );
                        }
                        key if key == (AS_BCTYPE_R_W_DW_DW_ARG as i32) => {
                            *(ap.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() =
                                (*instr.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() as u16);
                            super::records::copy(
                                ap.wrapping_offset((1i32 as isize) * 4),
                                instr.add(AS_C_BYTE_INSTRUCTION_ARG),
                                (self::as_c_byte_instruction_get_size(instr)
                                    .wrapping_mul(4i32)
                                    .wrapping_sub(4i32) as u64),
                            );
                        }
                        _ => {}
                    }
                }
            }
            ap = ap.wrapping_offset((self::as_c_byte_instruction_get_size(instr) as isize) * 4);
            instr = *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
    }
}

// asCByteCode::PostProcess
#[unsafe(export_name = "_ZN11asCByteCode11PostProcessEv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_post_process(this: Ptr) {
    unsafe {
        if (*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).is_null() {
            return;
        }
        *this.add(AS_C_BYTE_CODE_LARGEST_STACK_USED).cast::<i32>() = 0i32;
        let mut instr: Ptr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        while (!instr.is_null()) {
            *instr.add(AS_C_BYTE_INSTRUCTION_MARKED).cast::<bool>() = false;
            *instr.add(AS_C_BYTE_INSTRUCTION_STACK_SIZE).cast::<i32>() = 1i32.wrapping_neg();
            instr = *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
        // Add the first instruction to the list of unchecked code paths
        let mut paths_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let paths = paths_storage.create(|dst| {
            array::init(dst);
        });
        self::as_c_byte_code_add_path(
            this,
            paths,
            *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>(),
            0i32,
        );
        // Go through each of the code paths
        {
            let mut p: u32 = (0i32 as u32);
            while (p < array::get_length(paths)) {
                {
                    instr = *array::Array::<Ptr>::at(paths, p).cast::<Ptr>();
                    let mut stack_size: i32 =
                        *instr.add(AS_C_BYTE_INSTRUCTION_STACK_SIZE).cast::<i32>();
                    'cycle_3: while (!instr.is_null()) {
                        *instr.add(AS_C_BYTE_INSTRUCTION_MARKED).cast::<bool>() = true;
                        *instr.add(AS_C_BYTE_INSTRUCTION_STACK_SIZE).cast::<i32>() = stack_size;
                        stack_size = stack_size.wrapping_add(
                            *instr.add(AS_C_BYTE_INSTRUCTION_STACK_INC).cast::<i32>(),
                        );
                        if (stack_size > *this.add(AS_C_BYTE_CODE_LARGEST_STACK_USED).cast::<i32>())
                        {
                            *this.add(AS_C_BYTE_CODE_LARGEST_STACK_USED).cast::<i32>() = stack_size;
                        }
                        if ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                            == (AS_BC_JMP as i32))
                        {
                            // Find the label that we should jump to
                            let mut label: i32 =
                                *instr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<i32>();
                            let mut dest: Ptr = null_mut::<u8>();
                            let mut r: i32 = self::as_c_byte_code_find_label(
                                this,
                                label,
                                instr,
                                (&raw mut dest).cast::<u8>(),
                                null_mut::<u8>(),
                            );

                            {
                                r;
                            };
                            self::as_c_byte_code_add_path(this, paths, dest, stack_size);
                            break 'cycle_3;
                        } else {
                            if (((((((((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                                as i32)
                                == (AS_BC_JZ as i32))
                                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                                    as i32)
                                    == (AS_BC_JNZ as i32)))
                                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                                    as i32)
                                    == (AS_BC_J_LOW_Z as i32)))
                                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>()
                                    as i32)
                                    == (AS_BC_J_LOW_NZ as i32)))
                                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                                    == (AS_BC_JS as i32)))
                                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                                    == (AS_BC_JNS as i32)))
                                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                                    == (AS_BC_JP as i32)))
                                || ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                                    == (AS_BC_JNP as i32)))
                            {
                                // Find the label that is being jumped to
                                let mut label_2: i32 =
                                    *instr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<i32>();
                                let mut dest_2: Ptr = null_mut::<u8>();
                                let mut r_2: i32 = self::as_c_byte_code_find_label(
                                    this,
                                    label_2,
                                    instr,
                                    (&raw mut dest_2).cast::<u8>(),
                                    null_mut::<u8>(),
                                );

                                {
                                    r_2;
                                };
                                self::as_c_byte_code_add_path(this, paths, dest_2, stack_size);
                                // Add both paths to the code paths
                                self::as_c_byte_code_add_path(
                                    this,
                                    paths,
                                    *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>(),
                                    stack_size,
                                );
                                break 'cycle_3;
                            } else {
                                if ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                                    == (AS_BC_JMPP as i32))
                                {
                                    // I need to know the largest value possible
                                    let mut max: u32 =
                                        *instr.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<u32>();
                                    // Add all destinations to the code paths
                                    let mut dest_3: Ptr =
                                        *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
                                    {
                                        let mut n: u32 = (0i32 as u32);
                                        while ((n <= max) && !dest_3.is_null()) {
                                            {
                                                self::as_c_byte_code_add_path(
                                                    this, paths, dest_3, stack_size,
                                                );
                                                dest_3 = *dest_3
                                                    .add(AS_C_BYTE_INSTRUCTION_NEXT)
                                                    .cast::<Ptr>();
                                            }
                                            n = n.wrapping_add(1u32);
                                        }
                                    }
                                    break 'cycle_3;
                                } else {
                                    instr = *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
                                    if (instr.is_null()
                                        || *instr.add(AS_C_BYTE_INSTRUCTION_MARKED).cast::<bool>())
                                    {
                                        break 'cycle_3;
                                    }
                                }
                            }
                        }
                    }
                }
                p = p.wrapping_add(1u32);
            }
        }
        // Are there any instructions that didn't get visited?
        instr = *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>();
        while (!instr.is_null()) {
            // Don't remove asBC_Block instructions as then the start and end of blocks may become mismatched
            if (((*instr.add(AS_C_BYTE_INSTRUCTION_MARKED).cast::<bool>() as i32)
                == (false as i32))
                && ((*instr.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() as i32)
                    != (AS_BC_BLOCK as i32)))
            {
                // Remove it
                let mut curr: Ptr = instr;
                instr = *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
                self::as_c_byte_code_delete_instruction(this, curr);
            } else {
                instr = *instr.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
            }
        }
    }
}

// asCByteCode::InsertFirstInstrDWORD
#[unsafe(export_name = "_ZN11asCByteCode21InsertFirstInstrDWORDE10asEBCInstrj")]
unsafe extern "C" fn as_c_byte_code_insert_first_instr_dword(
    this: Ptr,
    mut bc: u32,
    mut param: u32,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction_first(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<u32>() = param;
        *((*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InsertFirstInstrQWORD
#[unsafe(export_name = "_ZN11asCByteCode21InsertFirstInstrQWORDE10asEBCInstrm")]
unsafe extern "C" fn as_c_byte_code_insert_first_instr_qword(
    this: Ptr,
    mut bc: u32,
    mut param: u64,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction_first(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<u64>() = param;
        *((*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::Instr
#[unsafe(export_name = "_ZN11asCByteCode5InstrE10asEBCInstr")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr(this: Ptr, mut bc: u32) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrW_W_W
#[unsafe(export_name = "_ZN11asCByteCode10InstrW_W_WE10asEBCInstriii")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_w_w_w(
    this: Ptr,
    mut bc: u32,
    mut a: i32,
    mut b: i32,
    mut c: i32,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = (a as i16);
        *(((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .wrapping_add(2))
        .cast::<i16>() = (b as i16);
        *(((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .wrapping_add(4))
        .cast::<i16>() = (c as i16);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrW_W
#[unsafe(export_name = "_ZN11asCByteCode8InstrW_WE10asEBCInstrii")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_w_w(
    this: Ptr,
    mut bc: u32,
    mut a: i32,
    mut b: i32,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = (a as i16);
        *(((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .wrapping_add(2))
        .cast::<i16>() = (b as i16);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrW_PTR
#[unsafe(export_name = "_ZN11asCByteCode10InstrW_PTRE10asEBCInstrsPv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_w_ptr(
    this: Ptr,
    mut bc: u32,
    mut a: i16,
    mut param: Ptr,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = a;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<u64>() = (param as u64);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrW_DW
#[unsafe(export_name = "_ZN11asCByteCode9InstrW_DWE10asEBCInstrtj")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_w_dw(
    this: Ptr,
    mut bc: u32,
    mut a: u16,
    mut b: u32,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = (a as i16);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<i32>() = (b as i32);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrSHORT_DW_DW
#[unsafe(export_name = "_ZN11asCByteCode16InstrSHORT_DW_DWE10asEBCInstrsjj")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_short_dw_dw(
    this: Ptr,
    mut bc: u32,
    mut a: i16,
    mut b: u32,
    mut c: u32,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = a;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<i32>() = (b as i32);
        *(((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .wrapping_offset((1i32 as isize) * 4))
        .cast::<i32>() = (c as i32);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrSHORT_B
#[unsafe(export_name = "_ZN11asCByteCode12InstrSHORT_BE10asEBCInstrsh")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_short_b(
    this: Ptr,
    mut bc: u32,
    mut a: i16,
    mut b: u8,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = a;
        // We'll have to be careful to store the byte correctly, independent of endianess.
        // Some optimizing compilers may change the order of operations, so we make sure
        // the value is not overwritten even if that happens.
        let mut arg_ptr: Ptr =
            (*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG);
        *arg_ptr.cast::<u8>() = b;
        *arg_ptr.wrapping_add(1).cast::<u8>() = (0i32 as u8);
        *arg_ptr.wrapping_add(2).cast::<u8>() = (0i32 as u8);
        *arg_ptr.wrapping_add(3).cast::<u8>() = (0i32 as u8);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrSHORT_W
#[unsafe(export_name = "_ZN11asCByteCode12InstrSHORT_WE10asEBCInstrst")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_short_w(
    this: Ptr,
    mut bc: u32,
    mut a: i16,
    mut b: u16,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = a;
        // We'll have to be careful to store the word correctly, independent of endianess.
        // Some optimizing compilers may change the order of operations, so we make sure
        // the value is not overwritten even if that happens.
        let mut arg_ptr: Ptr =
            (*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG);
        *arg_ptr.cast::<u16>() = b;
        *arg_ptr.wrapping_add(2).cast::<u16>() = (0i32 as u16);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrSHORT_DW
#[unsafe(export_name = "_ZN11asCByteCode13InstrSHORT_DWE10asEBCInstrsj")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_short_dw(
    this: Ptr,
    mut bc: u32,
    mut a: i16,
    mut b: u32,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = a;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<i32>() = (b as i32);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrW_QW
#[unsafe(export_name = "_ZN11asCByteCode9InstrW_QWE10asEBCInstrtm")]
unsafe extern "C" fn as_c_byte_code_instr_w_qw(
    this: Ptr,
    mut bc: u32,
    mut a: u16,
    mut b: u64,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = (a as i16);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<u64>() = b;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrSHORT_QW
#[unsafe(export_name = "_ZN11asCByteCode13InstrSHORT_QWE10asEBCInstrsm")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_short_qw(
    this: Ptr,
    mut bc: u32,
    mut a: i16,
    mut b: u64,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = a;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<u64>() = b;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrW_FLOAT
#[unsafe(export_name = "_ZN11asCByteCode12InstrW_FLOATE10asEBCInstrtf")]
unsafe extern "C" fn as_c_byte_code_instr_w_float(
    this: Ptr,
    mut bc: u32,
    mut a: u16,
    mut b: f32,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = (a as i16);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<f32>() = b;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrSHORT
#[unsafe(export_name = "_ZN11asCByteCode10InstrSHORTE10asEBCInstrs")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_short(
    this: Ptr,
    mut bc: u32,
    mut param: i16,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = param;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrINT
#[unsafe(export_name = "_ZN11asCByteCode8InstrINTE10asEBCInstri")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_int(
    this: Ptr,
    mut bc: u32,
    mut param: i32,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<i32>() = param;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrDWORD
#[unsafe(export_name = "_ZN11asCByteCode10InstrDWORDE10asEBCInstrj")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_dword(
    this: Ptr,
    mut bc: u32,
    mut param: u32,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<u32>() = param;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrPTR
#[unsafe(export_name = "_ZN11asCByteCode8InstrPTRE10asEBCInstrPv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_ptr(
    this: Ptr,
    mut bc: u32,
    mut param: Ptr,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;

        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<u64>() = (param as u64);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrQWORD
#[unsafe(export_name = "_ZN11asCByteCode10InstrQWORDE10asEBCInstrm")]
unsafe extern "C" fn as_c_byte_code_instr_qword(this: Ptr, mut bc: u32, mut param: u64) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<u64>() = param;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrWORD
#[unsafe(export_name = "_ZN11asCByteCode9InstrWORDE10asEBCInstrt")]
pub(crate) unsafe extern "C" fn as_c_byte_code_instr_word(
    this: Ptr,
    mut bc: u32,
    mut param: u16,
) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_W_ARG))
            .cast::<i16>() = (param as i16);
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrFLOAT
#[unsafe(export_name = "_ZN11asCByteCode10InstrFLOATE10asEBCInstrf")]
unsafe extern "C" fn as_c_byte_code_instr_float(this: Ptr, mut bc: u32, mut param: f32) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<f32>() = param;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::InstrDOUBLE
#[unsafe(export_name = "_ZN11asCByteCode11InstrDOUBLEE10asEBCInstrd")]
unsafe extern "C" fn as_c_byte_code_instr_double(this: Ptr, mut bc: u32, mut param: f64) -> i32 {
    unsafe {
        if (self::as_c_byte_code_add_instruction(this) < 0i32) {
            return 0i32;
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() = bc;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<f64>() = param;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_SIZE))
            .cast::<i32>() = forms::layout(bc as usize).words;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>() = forms::layout(bc as usize).stack_delta;
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_STACK_INC))
            .cast::<i32>()
    }
}

// asCByteCode::GetLastInstr
#[unsafe(export_name = "_ZN11asCByteCode12GetLastInstrEv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_get_last_instr(this: Ptr) -> i32 {
    unsafe {
        if (*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).is_null() {
            return 1i32.wrapping_neg();
        }
        (*((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_OP))
            .cast::<u32>() as i32)
    }
}

// asCByteCode::RemoveLastInstr
#[unsafe(export_name = "_ZN11asCByteCode15RemoveLastInstrEv")]
pub(crate) unsafe extern "C" fn as_c_byte_code_remove_last_instr(this: Ptr) -> i32 {
    unsafe {
        if (*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).is_null() {
            return 1i32.wrapping_neg();
        }
        if (*this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>()
            == *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>())
        {
            super::as_memory::free_instruction(
                (*this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_MEMORY_MGR),
                *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>(),
            );
            *this.add(AS_C_BYTE_CODE_FIRST).cast::<Ptr>() = null_mut::<u8>();
            *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>() = null_mut::<u8>();
        } else {
            let mut bc: Ptr = *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>();
            *this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>() =
                *bc.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
            self::as_c_byte_instruction_remove(bc);
            super::as_memory::free_instruction(
                (*this.add(AS_C_BYTE_CODE_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_MEMORY_MGR),
                bc,
            );
        }
        0i32
    }
}

// asCByteCode::GetLastInstrValueDW
#[unsafe(export_name = "_ZN11asCByteCode19GetLastInstrValueDWEv")]
unsafe extern "C" fn as_c_byte_code_get_last_instr_value_dw(this: Ptr) -> u32 {
    unsafe {
        if (*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).is_null() {
            return (0i32 as u32);
        }
        *((*this.add(AS_C_BYTE_CODE_LAST).cast::<Ptr>()).add(AS_C_BYTE_INSTRUCTION_ARG))
            .cast::<u32>()
    }
}

// asCByteInstruction::asCByteInstruction
unsafe extern "C" fn initialize_as_c_byte_instruction_as_c_byte_instruction(this: Ptr) {
    unsafe {
        *this.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_BYTE_INSTRUCTION_OP).cast::<u32>() = AS_BC_LABEL;
        *this.add(AS_C_BYTE_INSTRUCTION_ARG).cast::<u64>() = (0i32 as u64);
        *this.add(AS_C_BYTE_INSTRUCTION_W_ARG).cast::<i16>() = (0i32 as i16);
        *this
            .add(AS_C_BYTE_INSTRUCTION_W_ARG)
            .wrapping_add(2)
            .cast::<i16>() = (0i32 as i16);
        *this
            .add(AS_C_BYTE_INSTRUCTION_W_ARG)
            .wrapping_add(4)
            .cast::<i16>() = (0i32 as i16);
        *this.add(AS_C_BYTE_INSTRUCTION_SIZE).cast::<i32>() = 0i32;
        *this.add(AS_C_BYTE_INSTRUCTION_STACK_INC).cast::<i32>() = 0i32;
        *this.add(AS_C_BYTE_INSTRUCTION_MARKED).cast::<bool>() = false;
        *this.add(AS_C_BYTE_INSTRUCTION_STACK_SIZE).cast::<i32>() = 0i32;
    }
}

// asCByteInstruction::AddAfter
#[unsafe(export_name = "_ZN18asCByteInstruction8AddAfterEPS_")]
pub(crate) unsafe extern "C" fn as_c_byte_instruction_add_after(this: Ptr, mut next_code: Ptr) {
    unsafe {
        if (!(*this.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()) {
            *((*this.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_PREV))
            .cast::<Ptr>() = next_code;
        }
        *next_code.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>() =
            *this.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        *next_code.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>() = this;
        *this.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>() = next_code;
    }
}

// asCByteInstruction::AddBefore
#[unsafe(export_name = "_ZN18asCByteInstruction9AddBeforeEPS_")]
pub(crate) unsafe extern "C" fn as_c_byte_instruction_add_before(this: Ptr, mut prev_code: Ptr) {
    unsafe {
        if (!(*this.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()).is_null()) {
            *((*this.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_NEXT))
            .cast::<Ptr>() = prev_code;
        }
        *prev_code.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>() =
            *this.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
        *prev_code.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>() = this;
        *this.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>() = prev_code;
    }
}

// asCByteInstruction::GetSize
#[unsafe(export_name = "_ZN18asCByteInstruction7GetSizeEv")]
pub(crate) unsafe extern "C" fn as_c_byte_instruction_get_size(this: Ptr) -> i32 {
    unsafe { *this.add(AS_C_BYTE_INSTRUCTION_SIZE).cast::<i32>() }
}

// asCByteInstruction::GetStackIncrease
#[unsafe(export_name = "_ZN18asCByteInstruction16GetStackIncreaseEv")]
unsafe extern "C" fn as_c_byte_instruction_get_stack_increase(this: Ptr) -> i32 {
    unsafe { *this.add(AS_C_BYTE_INSTRUCTION_STACK_INC).cast::<i32>() }
}

// asCByteInstruction::Remove
#[unsafe(export_name = "_ZN18asCByteInstruction6RemoveEv")]
pub(crate) unsafe extern "C" fn as_c_byte_instruction_remove(this: Ptr) {
    unsafe {
        if (!(*this.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>()).is_null()) {
            *((*this.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_NEXT))
            .cast::<Ptr>() = *this.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>();
        }
        if (!(*this.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>()).is_null()) {
            *((*this.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>())
                .add(AS_C_BYTE_INSTRUCTION_PREV))
            .cast::<Ptr>() = *this.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>();
        }
        *this.add(AS_C_BYTE_INSTRUCTION_PREV).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_BYTE_INSTRUCTION_NEXT).cast::<Ptr>() = null_mut::<u8>();
    }
}

// asCByteCode member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN11asCByteCodeC1EP15asCScriptEngine")]
pub(super) unsafe extern "C" fn construct_as_c_byte_code(this: Ptr, engine: Ptr) {
    unsafe {
        super::array::init(this);
        super::array::init(this.add(32));
        initialize_as_c_byte_code_as_c_byte_code(this, engine);
    }
}
#[unsafe(export_name = "_ZN11asCByteCodeC2EP15asCScriptEngine")]
unsafe extern "C" fn base_construct_as_c_byte_code(this: Ptr, engine: Ptr) {
    unsafe { construct_as_c_byte_code(this, engine) }
}

// asCByteCode member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN11asCByteCodeD1Ev")]
pub(super) unsafe extern "C" fn dispose_as_c_byte_code(this: Ptr) {
    unsafe {
        destroy_as_c_byte_code_as_c_byte_code(this);
        super::array::Array::<i32>::destroy(this.add(32));
        super::array::Array::<i32>::destroy(this);
    }
}
#[unsafe(export_name = "_ZN11asCByteCodeD2Ev")]
unsafe extern "C" fn base_dispose_as_c_byte_code(this: Ptr) {
    unsafe { dispose_as_c_byte_code(this) }
}

// asCByteInstruction member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN18asCByteInstructionC1Ev")]
pub(super) unsafe extern "C" fn construct_as_c_byte_instruction(this: Ptr) {
    unsafe {
        initialize_as_c_byte_instruction_as_c_byte_instruction(this);
    }
}
#[unsafe(export_name = "_ZN18asCByteInstructionC2Ev")]
unsafe extern "C" fn base_construct_as_c_byte_instruction(this: Ptr) {
    unsafe { construct_as_c_byte_instruction(this) }
}
