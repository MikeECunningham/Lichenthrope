//! Altered Rust implementation of AngelScript 2.32 as_parser.cpp.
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
const AS_C_PARSER_BUILDER: usize = 16;
const AS_C_BUILDER_ENGINE: usize = 16;
const AS_C_PARSER_ENGINE: usize = 8;
const AS_C_PARSER_SCRIPT: usize = 24;
const AS_C_PARSER_SCRIPT_NODE: usize = 32;
const AS_C_PARSER_CHECK_VALID_TYPES: usize = 2;
const AS_C_PARSER_IS_PARSING_APP_INTERFACE: usize = 3;
const AS_C_PARSER_ERROR_WHILE_PARSING: usize = 0;
const AS_C_PARSER_IS_SYNTAX_ERROR: usize = 1;
const AS_C_PARSER_SOURCE_POS: usize = 88;
const AS_C_PARSER_LAST_TOKEN: usize = 64;
const S_TOKEN_POS: usize = 8;
const S_TOKEN_TYPE: usize = 0;
const AS_C_SCRIPT_ENGINE_MEMORY_MGR: usize = 16;
const AS_C_PARSER_TEMP_STRING: usize = 40;
const AS_C_SCRIPT_CODE_CODE: usize = 24;
const S_TOKEN_LENGTH: usize = 16;
const AS_C_SCRIPT_NODE_LAST_CHILD: usize = 56;
const AS_C_SCRIPT_NODE_TOKEN_POS: usize = 8;
const AS_C_SCRIPT_NODE_TOKEN_LENGTH: usize = 16;
const AS_C_SCRIPT_CODE_CODE_LENGTH: usize = 32;
const AS_C_SCRIPT_ENGINE_TOK: usize = 2184;
const AS_C_SCRIPT_CODE_NAME: usize = 0;
const AS_C_SCRIPT_ENGINE_EP: usize = 5592;
const ALTER_SYNTAX_NAMED_ARGS: usize = 44;
const ALLOW_IMPLICIT_HANDLE_TYPES: usize = 10;
const TT_END: u32 = 1u32;
const SN_DATA_TYPE: u32 = 4u32;
const SN_UNDEFINED: u32 = 0u32;
const TT_LESS_THAN: u32 = 55u32;
const TT_CLASS: u32 = 100u32;
const TT_LIST_SEPARATOR: u32 = 39u32;
const TT_GREATER_THAN: u32 = 56u32;
const SN_DECLARATION: u32 = 8u32;
const TT_AMP: u32 = 46u32;
const SN_SCOPE: u32 = 44u32;
const TT_SCOPE: u32 = 36u32;
const TT_IDENTIFIER: u32 = 5u32;
const SN_FUNCTION: u32 = 2u32;
const TT_CONST: u32 = 90u32;
const TT_IN: u32 = 96u32;
const TT_OUT: u32 = 97u32;
const TT_IN_OUT: u32 = 98u32;
const TT_PLUS: u32 = 14u32;
const TT_OPEN_BRACKET: u32 = 44u32;
const TT_HANDLE: u32 = 20u32;
const TT_CLOSE_BRACKET: u32 = 45u32;
const TT_QUESTION: u32 = 59u32;
const TT_AUTO: u32 = 108u32;
const SN_IDENTIFIER: u32 = 5u32;
const SN_PARAMETER_LIST: u32 = 6u32;
const TT_OPEN_PARANTHESIS: u32 = 42u32;
const TT_CLOSE_PARANTHESIS: u32 = 43u32;
const TT_VOID: u32 = 80u32;
const TT_ASSIGNMENT: u32 = 37u32;
const SN_EXPRESSION: u32 = 14u32;
const TT_START_STATEMENT_BLOCK: u32 = 40u32;
const TT_END_STATEMENT_BLOCK: u32 = 41u32;
const TT_END_STATEMENT: u32 = 38u32;
const TT_NON_TERMINATED_STRING_CONSTANT: u32 = 12u32;
const TT_WHITE_SPACE: u32 = 2u32;
const TT_ONELINE_COMMENT: u32 = 3u32;
const TT_MULTILINE_COMMENT: u32 = 4u32;
const TT_INT: u32 = 68u32;
const TT_INT8: u32 = 69u32;
const TT_INT16: u32 = 70u32;
const TT_INT64: u32 = 71u32;
const TT_U_INT: u32 = 75u32;
const TT_U_INT8: u32 = 76u32;
const TT_U_INT16: u32 = 77u32;
const TT_U_INT64: u32 = 78u32;
const TT_FLOAT: u32 = 79u32;
const TT_BOOL: u32 = 65u32;
const TT_DOUBLE: u32 = 92u32;
const TT_IF: u32 = 61u32;
const SN_LIST_PATTERN: u32 = 42u32;
const SN_CAST: u32 = 36u32;
const TT_CAST: u32 = 103u32;
const SN_EXPR_VALUE: u32 = 22u32;
const SN_CONSTANT: u32 = 3u32;
const TT_STRING_CONSTANT: u32 = 9u32;
const TT_MULTILINE_STRING_CONSTANT: u32 = 10u32;
const TT_HEREDOC_STRING_CONSTANT: u32 = 11u32;
const SN_FUNCTION_CALL: u32 = 16u32;
const SN_VARIABLE_ACCESS: u32 = 37u32;
const SN_CONSTRUCT_CALL: u32 = 17u32;
const SN_ARG_LIST: u32 = 18u32;
const TT_COLON: u32 = 60u32;
const SN_NAMED_ARGUMENT: u32 = 43u32;
const SN_ASSIGNMENT: u32 = 26u32;
const SN_CONDITION: u32 = 27u32;
const SN_EXPR_TERM: u32 = 15u32;
const SN_EXPR_PRE_OP: u32 = 19u32;
const SN_EXPR_POST_OP: u32 = 20u32;
const TT_DOT: u32 = 35u32;
const SN_EXPR_OPERATOR: u32 = 21u32;
const TT_MINUS: u32 = 15u32;
const TT_STAR: u32 = 16u32;
const TT_SLASH: u32 = 17u32;
const TT_PERCENT: u32 = 18u32;
const TT_STAR_STAR: u32 = 19u32;
const TT_AND: u32 = 85u32;
const TT_OR: u32 = 86u32;
const TT_XOR: u32 = 87u32;
const TT_EQUAL: u32 = 53u32;
const TT_NOT_EQUAL: u32 = 54u32;
const TT_LESS_THAN_OR_EQUAL: u32 = 57u32;
const TT_GREATER_THAN_OR_EQUAL: u32 = 58u32;
const TT_BIT_OR: u32 = 47u32;
const TT_BIT_XOR: u32 = 49u32;
const TT_BIT_SHIFT_LEFT: u32 = 50u32;
const TT_BIT_SHIFT_RIGHT: u32 = 51u32;
const TT_BIT_SHIFT_RIGHT_ARITH: u32 = 52u32;
const TT_IS: u32 = 73u32;
const TT_NOT_IS: u32 = 74u32;
const TT_ADD_ASSIGN: u32 = 21u32;
const TT_SUB_ASSIGN: u32 = 22u32;
const TT_MUL_ASSIGN: u32 = 23u32;
const TT_DIV_ASSIGN: u32 = 24u32;
const TT_MOD_ASSIGN: u32 = 25u32;
const TT_POW_ASSIGN: u32 = 26u32;
const TT_AND_ASSIGN: u32 = 28u32;
const TT_OR_ASSIGN: u32 = 27u32;
const TT_XOR_ASSIGN: u32 = 29u32;
const TT_SHIFT_LEFT_ASSIGN: u32 = 30u32;
const TT_SHIFT_RIGHT_L_ASSIGN: u32 = 31u32;
const TT_SHIFT_RIGHT_A_ASSIGN: u32 = 32u32;
const TT_NOT: u32 = 84u32;
const TT_INC: u32 = 33u32;
const TT_DEC: u32 = 34u32;
const TT_BIT_NOT: u32 = 48u32;
const TT_INT_CONSTANT: u32 = 6u32;
const TT_FLOAT_CONSTANT: u32 = 7u32;
const TT_DOUBLE_CONSTANT: u32 = 8u32;
const TT_TRUE: u32 = 81u32;
const TT_FALSE: u32 = 82u32;
const TT_BITS_CONSTANT: u32 = 13u32;
const TT_NULL: u32 = 99u32;
const SN_IMPORT: u32 = 30u32;
const TT_IMPORT: u32 = 67u32;
const SN_SCRIPT: u32 = 1u32;
const TT_ENUM: u32 = 102u32;
const TT_TYPEDEF: u32 = 101u32;
const TT_MIXIN: u32 = 107u32;
const TT_INTERFACE: u32 = 72u32;
const TT_FUNC_DEF: u32 = 66u32;
const TT_NAMESPACE: u32 = 106u32;
const SN_NAMESPACE: u32 = 40u32;
const SN_ENUM: u32 = 34u32;
const TT_PRIVATE: u32 = 104u32;
const TT_PROTECTED: u32 = 105u32;
const SN_FUNC_DEF: u32 = 38u32;
const SN_VIRTUAL_PROPERTY: u32 = 39u32;
const SN_INTERFACE: u32 = 33u32;
const SN_MIXIN: u32 = 41u32;
const SN_CLASS: u32 = 31u32;
const SN_STATEMENT_BLOCK: u32 = 7u32;
const SN_INIT_LIST: u32 = 32u32;
const TT_FOR: u32 = 63u32;
const TT_WHILE: u32 = 64u32;
const TT_RETURN: u32 = 83u32;
const TT_BREAK: u32 = 88u32;
const TT_CONTINUE: u32 = 89u32;
const TT_DO: u32 = 91u32;
const TT_SWITCH: u32 = 93u32;
const SN_EXPRESSION_STATEMENT: u32 = 9u32;
const SN_SWITCH: u32 = 28u32;
const TT_CASE: u32 = 94u32;
const TT_DEFAULT: u32 = 95u32;
const SN_CASE: u32 = 29u32;
const SN_IF: u32 = 10u32;
const TT_ELSE: u32 = 62u32;
const SN_FOR: u32 = 11u32;
const SN_WHILE: u32 = 12u32;
const SN_DO_WHILE: u32 = 25u32;
const SN_RETURN: u32 = 13u32;
const SN_BREAK: u32 = 23u32;
const SN_CONTINUE: u32 = 24u32;
const SN_TYPEDEF: u32 = 35u32;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {
        #[link_name = "_ZN12asCTokenizer13GetDefinitionEi"]
        pub(super) fn as_c_tokenizer_get_definition(a0: i32) -> Ptr;
        #[link_name = "_ZN13asCScriptNodeC1E11eScriptNode"]
        pub(super) fn init_as_c_script_node(object: Ptr, a0: u32);
    }
}
// asCParser::asCParser
unsafe extern "C" fn initialize_as_c_parser_as_c_parser(this: Ptr, mut builder: Ptr) {
    unsafe {
        *this.add(AS_C_PARSER_BUILDER).cast::<Ptr>() = builder;
        *this.add(AS_C_PARSER_ENGINE).cast::<Ptr>() =
            *builder.add(AS_C_BUILDER_ENGINE).cast::<Ptr>();
        *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_PARSER_CHECK_VALID_TYPES).cast::<bool>() = false;
        *this
            .add(AS_C_PARSER_IS_PARSING_APP_INTERFACE)
            .cast::<bool>() = false;
    }
}

// asCParser::~asCParser
unsafe extern "C" fn destroy_as_c_parser_as_c_parser(this: Ptr) {
    unsafe {
        self::as_c_parser_reset(this);
    }
}

// asCParser::Reset
#[unsafe(export_name = "_ZN9asCParser5ResetEv")]
pub(crate) unsafe extern "C" fn as_c_parser_reset(this: Ptr) {
    unsafe {
        *this.add(AS_C_PARSER_ERROR_WHILE_PARSING).cast::<bool>() = false;
        *this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>() = false;
        *this.add(AS_C_PARSER_CHECK_VALID_TYPES).cast::<bool>() = false;
        *this
            .add(AS_C_PARSER_IS_PARSING_APP_INTERFACE)
            .cast::<bool>() = false;
        *this.add(AS_C_PARSER_SOURCE_POS).cast::<u64>() = (0i32 as u64);
        if (!(*this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>()).is_null()) {
            super::as_scriptnode::as_c_script_node_destroy(
                *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>(),
                *this.add(AS_C_PARSER_ENGINE).cast::<Ptr>(),
            );
        }
        *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>() = null_mut::<u8>();
        *this
            .add(AS_C_PARSER_LAST_TOKEN)
            .add(S_TOKEN_POS)
            .cast::<u64>() = (1i32.wrapping_neg() as u64);
    }
}

// asCParser::GetScriptNode
#[unsafe(export_name = "_ZN9asCParser13GetScriptNodeEv")]
pub(crate) unsafe extern "C" fn as_c_parser_get_script_node(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() }
}

// asCParser::ParseFunctionDefinition
#[unsafe(export_name = "_ZN9asCParser23ParseFunctionDefinitionEP13asCScriptCodeb")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_function_definition(
    this: Ptr,
    mut in_script: Ptr,
    mut in_expect_list_pattern: bool,
) -> i32 {
    unsafe {
        self::as_c_parser_reset(this);
        // Set flag that permits ? as datatype for parameters
        *this
            .add(AS_C_PARSER_IS_PARSING_APP_INTERFACE)
            .cast::<bool>() = true;
        *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>() = in_script;
        *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() =
            self::as_c_parser_parse_function_definition_2(this);
        if in_expect_list_pattern {
            super::as_scriptnode::as_c_script_node_add_child_last(
                *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>(),
                self::as_c_parser_parse_list_pattern(this),
            );
        }
        // The declaration should end after the definition
        if (!(*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>())) {
            let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
            let t = t_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            self::as_c_parser_get_token(this, t);
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END as i32)) {
                {
                    let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp.create(|dst| {
                            self::as_c_parser_expected_token(
                                dst,
                                this,
                                ffi::as_c_tokenizer_get_definition(TT_END as i32),
                            );
                        }),
                        t,
                    );
                }
                {
                    let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_2.create(|dst| {
                            self::as_c_parser_instead_found(dst, this, t);
                        }),
                        t,
                    );
                }
                return 1i32.wrapping_neg();
            }
        }
        if (*this.add(AS_C_PARSER_ERROR_WHILE_PARSING).cast::<bool>()) {
            return 1i32.wrapping_neg();
        }
        0i32
    }
}

// asCParser::CreateNode
#[unsafe(export_name = "_ZN9asCParser10CreateNodeE11eScriptNode")]
pub(crate) unsafe extern "C" fn as_c_parser_create_node(this: Ptr, mut type_value: u32) -> Ptr {
    unsafe {
        let mut ptr_2: Ptr = super::as_memory::alloc_node(
            (*this.add(AS_C_PARSER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_MEMORY_MGR),
        );
        if ptr_2.is_null() {
            // Out of memory
            *this.add(AS_C_PARSER_ERROR_WHILE_PARSING).cast::<bool>() = true;
            return null_mut::<u8>();
        }
        {
            let placement = ptr_2;
            ffi::init_as_c_script_node(placement, type_value);
            placement
        }
    }
}

// asCParser::ParseDataType
#[unsafe(export_name = "_ZN9asCParser13ParseDataTypeEP13asCScriptCodeb")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_data_type(
    this: Ptr,
    mut in_script: Ptr,
    mut in_is_return_type: bool,
) -> i32 {
    unsafe {
        self::as_c_parser_reset(this);
        *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>() = in_script;
        *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() =
            self::as_c_parser_create_node(this, SN_DATA_TYPE);
        if (*this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>()).is_null() {
            return 1i32.wrapping_neg();
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>(),
            self::as_c_parser_parse_type(this, true, false, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return 1i32.wrapping_neg();
        }
        if in_is_return_type {
            super::as_scriptnode::as_c_script_node_add_child_last(
                *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>(),
                self::as_c_parser_parse_type_mod(this, false),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return 1i32.wrapping_neg();
            }
        }
        // The declaration should end after the type
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(TT_END as i32),
                        );
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return 1i32.wrapping_neg();
        }
        if (*this.add(AS_C_PARSER_ERROR_WHILE_PARSING).cast::<bool>()) {
            return 1i32.wrapping_neg();
        }
        0i32
    }
}

// asCParser::ParseTemplateDecl

// Parse a template declaration: IDENTIFIER '<' 'class'? IDENTIFIER '>'
#[unsafe(export_name = "_ZN9asCParser17ParseTemplateDeclEP13asCScriptCode")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_template_decl(
    this: Ptr,
    mut in_script: Ptr,
) -> i32 {
    unsafe {
        self::as_c_parser_reset(this);
        *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>() = in_script;
        *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() =
            self::as_c_parser_create_node(this, SN_UNDEFINED);
        if (*this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>()).is_null() {
            return 1i32.wrapping_neg();
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>(),
            self::as_c_parser_parse_identifier(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return 1i32.wrapping_neg();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_LESS_THAN as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(TT_LESS_THAN as i32),
                        );
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return 1i32.wrapping_neg();
        }
        // The class token is optional
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLASS as i32)) {
            self::as_c_parser_rewind_to(this, t);
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>(),
            self::as_c_parser_parse_identifier(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return 1i32.wrapping_neg();
        }
        // There can be multiple sub types
        self::as_c_parser_get_token(this, t);
        // Parse template types by list separator
        while ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LIST_SEPARATOR as i32)) {
            self::as_c_parser_get_token(this, t);
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLASS as i32)) {
                self::as_c_parser_rewind_to(this, t);
            }
            super::as_scriptnode::as_c_script_node_add_child_last(
                *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>(),
                self::as_c_parser_parse_identifier(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return 1i32.wrapping_neg();
            }
            self::as_c_parser_get_token(this, t);
        }
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_GREATER_THAN as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(TT_GREATER_THAN as i32),
                        );
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return 1i32.wrapping_neg();
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END as i32)) {
            {
                let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_5.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(TT_END as i32),
                        );
                    }),
                    t,
                );
            }
            {
                let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_6.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return 1i32.wrapping_neg();
        }
        if (*this.add(AS_C_PARSER_ERROR_WHILE_PARSING).cast::<bool>()) {
            return 1i32.wrapping_neg();
        }
        0i32
    }
}

// asCParser::ParsePropertyDeclaration
#[unsafe(export_name = "_ZN9asCParser24ParsePropertyDeclarationEP13asCScriptCode")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_property_declaration(
    this: Ptr,
    mut in_script: Ptr,
) -> i32 {
    unsafe {
        self::as_c_parser_reset(this);
        *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>() = in_script;
        *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() =
            self::as_c_parser_create_node(this, SN_DECLARATION);
        if (*this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>()).is_null() {
            return 1i32.wrapping_neg();
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>(),
            self::as_c_parser_parse_type(this, true, false, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return 1i32.wrapping_neg();
        }
        // Allow optional '&' to indicate that the property is indirect, i.e. stored as reference
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_AMP as i32)) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>(),
                self::as_c_parser_parse_token(this, (TT_AMP as i32)),
            );
        }
        // Allow optional namespace to be defined before the identifier in case
        // the declaration is to be used for searching for an existing property
        self::as_c_parser_parse_optional_scope(
            this,
            *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>(),
        );
        super::as_scriptnode::as_c_script_node_add_child_last(
            *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>(),
            self::as_c_parser_parse_identifier(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return 1i32.wrapping_neg();
        }
        // The declaration should end after the identifier
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(TT_END as i32),
                        );
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return 1i32.wrapping_neg();
        }
        0i32
    }
}

// asCParser::ParseOptionalScope

// BNF: SCOPE ::= ['::'] {IDENTIFIER '::'} [IDENTIFIER ['<' TYPE {',' TYPE} '>'] '::']
#[unsafe(export_name = "_ZN9asCParser18ParseOptionalScopeEP13asCScriptNode")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_optional_scope(this: Ptr, mut node: Ptr) {
    unsafe {
        let mut scope: Ptr = self::as_c_parser_create_node(this, SN_SCOPE);
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
        let t2 = t2_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        self::as_c_parser_get_token(this, t2);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)) {
            self::as_c_parser_rewind_to(this, t1);
            super::as_scriptnode::as_c_script_node_add_child_last(
                scope,
                self::as_c_parser_parse_token(this, (TT_SCOPE as i32)),
            );
            self::as_c_parser_get_token(this, t1);
            self::as_c_parser_get_token(this, t2);
        }
        while (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32))
            && ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)))
        {
            self::as_c_parser_rewind_to(this, t1);
            super::as_scriptnode::as_c_script_node_add_child_last(
                scope,
                self::as_c_parser_parse_identifier(this),
            );
            super::as_scriptnode::as_c_script_node_add_child_last(
                scope,
                self::as_c_parser_parse_token(this, (TT_SCOPE as i32)),
            );
            self::as_c_parser_get_token(this, t1);
            self::as_c_parser_get_token(this, t2);
        }
        // The innermost scope may be a template type
        if (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32))
            && ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LESS_THAN as i32)))
        {
            super::as_string::assign(
                this.add(AS_C_PARSER_TEMP_STRING),
                array_element::<1>(
                    *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>()).add(AS_C_SCRIPT_CODE_CODE))
                        .cast::<Ptr>(),
                    *t1.add(S_TOKEN_POS).cast::<u64>() as isize,
                ),
                *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
            );
            if (super::as_scriptengine::as_c_script_engine_is_template_type(
                *this.add(AS_C_PARSER_ENGINE).cast::<Ptr>(),
                super::as_string::address(this.add(AS_C_PARSER_TEMP_STRING)),
            )) {
                self::as_c_parser_rewind_to(this, t1);
                let mut restore: Ptr = *scope.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>();
                super::as_scriptnode::as_c_script_node_add_child_last(
                    scope,
                    self::as_c_parser_parse_identifier(this),
                );
                if self::as_c_parser_parse_templ_type_list(this, scope, false) {
                    self::as_c_parser_get_token(this, t2);
                    if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)) {
                        // Template type is part of the scope
                        // Nothing more needs to be done
                        super::as_scriptnode::as_c_script_node_add_child_last(node, scope);
                        return;
                    } else {
                        // The template type is not part of the scope
                        // Rewind to the template type and end the scope
                        self::as_c_parser_rewind_to(this, t1);
                        // Restore the previously parsed node
                        while (*scope.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>() != restore) {
                            let mut last: Ptr =
                                *scope.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>();
                            super::as_scriptnode::as_c_script_node_disconnect_parent(last);
                            super::as_scriptnode::as_c_script_node_destroy(
                                last,
                                *this.add(AS_C_PARSER_ENGINE).cast::<Ptr>(),
                            );
                        }
                        if (!(*scope.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>()).is_null()) {
                            super::as_scriptnode::as_c_script_node_add_child_last(node, scope);
                        } else {
                            super::as_scriptnode::as_c_script_node_destroy(
                                scope,
                                *this.add(AS_C_PARSER_ENGINE).cast::<Ptr>(),
                            );
                        }
                        return;
                    }
                }
            }
        }
        // The identifier is not part of the scope
        self::as_c_parser_rewind_to(this, t1);
        if (!(*scope.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>()).is_null()) {
            super::as_scriptnode::as_c_script_node_add_child_last(node, scope);
        } else {
            super::as_scriptnode::as_c_script_node_destroy(
                scope,
                *this.add(AS_C_PARSER_ENGINE).cast::<Ptr>(),
            );
        }
    }
}

// asCParser::ParseFunctionDefinition
#[unsafe(export_name = "_ZN9asCParser23ParseFunctionDefinitionEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_function_definition_2(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_FUNCTION);
        if node.is_null() {
            return null_mut::<u8>();
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_type(this, true, false, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_type_mod(this, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_parse_optional_scope(this, node);
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_identifier(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_parameter_list(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        // Parse an optional const after the function definition (used for object methods)
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        self::as_c_parser_rewind_to(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CONST as i32)) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_CONST as i32)),
            );
        }
        node
    }
}

// asCParser::ParseTypeMod

// BNF: TYPEMOD ::= ['&' ['in' | 'out' | 'inout']]
#[unsafe(export_name = "_ZN9asCParser12ParseTypeModEb")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_type_mod(this: Ptr, mut is_param: bool) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_DATA_TYPE);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        // Parse possible & token
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_AMP as i32)) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_AMP as i32)),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
            if is_param {
                self::as_c_parser_get_token(this, t);
                self::as_c_parser_rewind_to(this, t);
                if ((((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IN as i32))
                    || ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OUT as i32)))
                    || ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IN_OUT as i32)))
                {
                    let mut tokens_storage = std::pin::pin!(Storage::<12>::new(None));
                    let tokens = tokens_storage.create(|dst| {
                        {
                            zero_bytes(dst, 12);
                            *dst.add(0).cast::<i32>() = (TT_IN as i32);
                            *dst.add(4).cast::<i32>() = (TT_OUT as i32);
                            *dst.add(8).cast::<i32>() = (TT_IN_OUT as i32);
                        };
                    });
                    super::as_scriptnode::as_c_script_node_add_child_last(
                        node,
                        self::as_c_parser_parse_one_of(this, tokens, 3i32),
                    );
                }
            }
        }
        // Parse possible + token
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_PLUS as i32)) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_PLUS as i32)),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
        }
        // Parse possible if_handle_then_const token
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        if (self::as_c_parser_identifier_is(this, t, c_text(c"if_handle_then_const"))) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_IDENTIFIER as i32)),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
        }
        node
    }
}

// asCParser::ParseType
#[unsafe(export_name = "_ZN9asCParser9ParseTypeEbbb")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_type(
    this: Ptr,
    mut allow_const: bool,
    mut allow_variable_type: bool,
    mut allow_auto: bool,
) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_DATA_TYPE);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        if allow_const {
            self::as_c_parser_get_token(this, t);
            self::as_c_parser_rewind_to(this, t);
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CONST as i32)) {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_token(this, (TT_CONST as i32)),
                );
                if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                    return node;
                }
            }
        }
        // Parse scope prefix
        self::as_c_parser_parse_optional_scope(this, node);
        // Parse the actual type
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_data_type_2(this, allow_variable_type, allow_auto),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        // If the datatype is a template type, then parse the subtype within the < >
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        let mut type_value: Ptr = *node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>();
        super::as_string::assign(
            this.add(AS_C_PARSER_TEMP_STRING),
            array_element::<1>(
                *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>()).add(AS_C_SCRIPT_CODE_CODE))
                    .cast::<Ptr>(),
                *type_value.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
            ),
            *type_value.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
        );
        if (super::as_scriptengine::as_c_script_engine_is_template_type(
            *this.add(AS_C_PARSER_ENGINE).cast::<Ptr>(),
            super::as_string::address(this.add(AS_C_PARSER_TEMP_STRING)),
        ) && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LESS_THAN as i32)))
        {
            self::as_c_parser_parse_templ_type_list(this, node, true);
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
        }
        // Parse [] and @
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        while (((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_BRACKET as i32))
            || ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_HANDLE as i32)))
        {
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_BRACKET as i32)) {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_token(this, (TT_OPEN_BRACKET as i32)),
                );
                if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                    return node;
                }
                self::as_c_parser_get_token(this, t);
                if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLOSE_BRACKET as i32)) {
                    {
                        let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp.create(|dst| {
                                self::as_c_parser_expected_token(dst, this, c_text(c"]"));
                            }),
                            t,
                        );
                    }
                    {
                        let mut tmp_2 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_2.create(|dst| {
                                self::as_c_parser_instead_found(dst, this, t);
                            }),
                            t,
                        );
                    }
                    return node;
                }
            } else {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_token(this, (TT_HANDLE as i32)),
                );
                if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                    return node;
                }
            }
            self::as_c_parser_get_token(this, t);
            self::as_c_parser_rewind_to(this, t);
        }
        node
    }
}

// asCParser::ParseTemplTypeList

// This parses a template type list, e.g. <type, type, type>
// If 'required' is false, and the template type list is not valid,
// then no change will be done and the function returns false. This
// can be used as do an optional parsing
#[unsafe(export_name = "_ZN9asCParser18ParseTemplTypeListEP13asCScriptNodeb")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_templ_type_list(
    this: Ptr,
    mut node: Ptr,
    mut required: bool,
) -> bool {
    unsafe {
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        let mut is_valid: bool = true;
        // Remember the last child, so we can restore the state if needed
        let mut last: Ptr = *node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>();
        // Starts with '<'
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_LESS_THAN as i32)) {
            if required {
                {
                    let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp.create(|dst| {
                            self::as_c_parser_expected_token(
                                dst,
                                this,
                                ffi::as_c_tokenizer_get_definition(TT_LESS_THAN as i32),
                            );
                        }),
                        t,
                    );
                }
                {
                    let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_2.create(|dst| {
                            self::as_c_parser_instead_found(dst, this, t);
                        }),
                        t,
                    );
                }
            }
            return false;
        }
        // At least one type
        // TODO: child funcdef: Make this work with !required
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_type(this, true, false, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return false;
        }
        self::as_c_parser_get_token(this, t);
        // Parse template types by list separator
        while ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LIST_SEPARATOR as i32)) {
            // TODO: child funcdef: Make this work with !required
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_type(this, true, false, false),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return false;
            }
            self::as_c_parser_get_token(this, t);
        }
        // End with '>'
        // Accept >> and >>> tokens too. But then force the tokenizer to move
        // only 1 character ahead (thus splitting the token in two).
        if ((*(array_element::<1>(
            *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>()).add(AS_C_SCRIPT_CODE_CODE))
                .cast::<Ptr>(),
            *t.add(S_TOKEN_POS).cast::<u64>() as isize,
        ))
        .cast::<i8>() as i32)
            != (62i8 as i32))
        {
            if required {
                {
                    let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_3.create(|dst| {
                            self::as_c_parser_expected_token(
                                dst,
                                this,
                                ffi::as_c_tokenizer_get_definition(TT_GREATER_THAN as i32),
                            );
                        }),
                        t,
                    );
                }
                {
                    let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_4.create(|dst| {
                            self::as_c_parser_instead_found(dst, this, t);
                        }),
                        t,
                    );
                }
            } else {
                is_valid = false;
            }
        } else {
            // Break the token so that only the first > is parsed
            self::as_c_parser_set_pos(
                this,
                (*t.add(S_TOKEN_POS).cast::<u64>()).wrapping_add(1i32 as u64),
            );
        }
        if (!required && !is_valid) {
            // Restore the original state before returning
            while (*node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>() != last) {
                let mut n: Ptr = *node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>();
                super::as_scriptnode::as_c_script_node_disconnect_parent(n);
                super::as_scriptnode::as_c_script_node_destroy(
                    n,
                    *this.add(AS_C_PARSER_ENGINE).cast::<Ptr>(),
                );
            }
            return false;
        }
        // The template type list was parsed OK
        true
    }
}

// asCParser::ParseToken
#[unsafe(export_name = "_ZN9asCParser10ParseTokenEi")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_token(this: Ptr, mut token: i32) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_UNDEFINED);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != token) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(token),
                        );
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t1);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseOneOf
#[unsafe(export_name = "_ZN9asCParser10ParseOneOfEPii")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_one_of(
    this: Ptr,
    mut tokens: Ptr,
    mut count: i32,
) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_UNDEFINED);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        let mut n: i32 = 0i32;
        {
            n = 0i32;
            'cycle_1: while (n < count) {
                {
                    if (*(array_element::<4>(tokens, n as isize)).cast::<i32>()
                        == (*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32))
                    {
                        break 'cycle_1;
                    }
                }
                n = n.wrapping_add(1i32);
            }
        }
        if (n == count) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_one_of(dst, this, tokens, count);
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t1);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseDataType

// BNF: DATATYPE ::= (IDENTIFIER | PRIMTYPE | '?' | 'auto')
#[unsafe(export_name = "_ZN9asCParser13ParseDataTypeEbb")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_data_type_2(
    this: Ptr,
    mut allow_variable_type: bool,
    mut allow_auto: bool,
) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_DATA_TYPE);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if ((!self::as_c_parser_is_data_type(this, t1)
            && !(allow_variable_type
                && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_QUESTION as i32))))
            && !(allow_auto && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_AUTO as i32))))
        {
            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32)) {
                let mut err_msg_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let err_msg = err_msg_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::assign(
                    this.add(AS_C_PARSER_TEMP_STRING),
                    array_element::<1>(
                        *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>()).add(AS_C_SCRIPT_CODE_CODE))
                            .cast::<Ptr>(),
                        *t1.add(S_TOKEN_POS).cast::<u64>() as isize,
                    ),
                    *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                );
                super::as_string::format_name(
                    err_msg,
                    c_text(c"Identifier '%s' is not a data type"),
                    super::as_string::address(this.add(AS_C_PARSER_TEMP_STRING)),
                );
                self::as_c_parser_error(this, err_msg, t1);
            } else {
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_AUTO as i32)) {
                    {
                        let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp.create(|dst| {
                                super::as_string::from_c(dst, c_text(c"Auto is not allowed here"));
                            }),
                            t1,
                        );
                    }
                } else {
                    {
                        let mut tmp_2 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_2.create(|dst| {
                                super::as_string::from_c(dst, c_text(c"Expected data type"));
                            }),
                            t1,
                        );
                    }
                    {
                        let mut tmp_3 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_3.create(|dst| {
                                self::as_c_parser_instead_found(dst, this, t1);
                            }),
                            t1,
                        );
                    }
                }
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t1);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseRealType

// BNF: PRIMTYPE ::= 'void' | 'int' | 'int8' | 'int16' | 'int32' | 'int64' | 'uint' | 'uint8' | 'uint16' | 'uint32' | 'uint64' | 'float' | 'double' | 'bool'
#[unsafe(export_name = "_ZN9asCParser13ParseRealTypeEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_real_type(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_DATA_TYPE);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if (!(self::as_c_parser_is_real_type(this, (*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)))) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(dst, c_text(c"Expected data type"));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t1);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseIdentifier

// BNF: IDENTIFIER ::= single token:  starts with letter or _, can include any letter and digit, same as in C++
#[unsafe(export_name = "_ZN9asCParser15ParseIdentifierEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_identifier(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_IDENTIFIER);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_IDENTIFIER as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(dst, c_text(c"Expected identifier"));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t1);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseParameterList

// BNF: PARAMLIST ::= '(' ['void' | (TYPE TYPEMOD [IDENTIFIER] ['=' EXPR] {',' TYPE TYPEMOD [IDENTIFIER] ['=' EXPR]})] ')'
#[unsafe(export_name = "_ZN9asCParser18ParseParameterListEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_parameter_list(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_PARAMETER_LIST);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_OPEN_PARANTHESIS as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"("));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CLOSE_PARANTHESIS as i32)) {
            super::as_scriptnode::as_c_script_node_update_source_pos(
                node,
                *t1.add(S_TOKEN_POS).cast::<u64>(),
                *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
            );
            // Statement block is finished
            node
        } else {
            // If the parameter list is just (void) then the void token should be ignored
            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_VOID as i32)) {
                let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
                let t2 = t2_storage.create(|dst| {
                    zero_bytes(dst, 24);
                });
                self::as_c_parser_get_token(this, t2);
                if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CLOSE_PARANTHESIS as i32)) {
                    super::as_scriptnode::as_c_script_node_update_source_pos(
                        node,
                        *t2.add(S_TOKEN_POS).cast::<u64>(),
                        *t2.add(S_TOKEN_LENGTH).cast::<u64>(),
                    );
                    return node;
                }
            }
            self::as_c_parser_rewind_to(this, t1);
            loop {
                'body_1: {
                    // Parse data type
                    super::as_scriptnode::as_c_script_node_add_child_last(
                        node,
                        self::as_c_parser_parse_type(
                            this,
                            true,
                            *this
                                .add(AS_C_PARSER_IS_PARSING_APP_INTERFACE)
                                .cast::<bool>(),
                            false,
                        ),
                    );
                    if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                        return node;
                    }
                    super::as_scriptnode::as_c_script_node_add_child_last(
                        node,
                        self::as_c_parser_parse_type_mod(this, true),
                    );
                    if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                        return node;
                    }
                    // Parse optional identifier
                    self::as_c_parser_get_token(this, t1);
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32)) {
                        self::as_c_parser_rewind_to(this, t1);
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_parse_identifier(this),
                        );
                        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                            return node;
                        }
                        self::as_c_parser_get_token(this, t1);
                    }
                    // Parse optional expression for the default arg
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_ASSIGNMENT as i32)) {
                        // Do a superficial parsing of the default argument
                        // The actual parsing will be done when the argument is compiled for a function call
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_superficially_parse_expression(this),
                        );
                        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                            return node;
                        }
                        self::as_c_parser_get_token(this, t1);
                    }
                    // Check if list continues
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                        == (TT_CLOSE_PARANTHESIS as i32))
                    {
                        super::as_scriptnode::as_c_script_node_update_source_pos(
                            node,
                            *t1.add(S_TOKEN_POS).cast::<u64>(),
                            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                        );
                        return node;
                    } else {
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_LIST_SEPARATOR as i32))
                        {
                            break 'body_1;
                        } else {
                            {
                                let mut tmp_3 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_error(
                                    this,
                                    tmp_3.create(|dst| {
                                        self::as_c_parser_expected_tokens(
                                            dst,
                                            this,
                                            c_text(c")"),
                                            c_text(c","),
                                        );
                                    }),
                                    t1,
                                );
                            }
                            {
                                let mut tmp_4 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_error(
                                    this,
                                    tmp_4.create(|dst| {
                                        self::as_c_parser_instead_found(dst, this, t1);
                                    }),
                                    t1,
                                );
                            }
                            return node;
                        }
                    }
                }
            }
        }
    }
}

// asCParser::SuperficiallyParseExpression
#[unsafe(export_name = "_ZN9asCParser28SuperficiallyParseExpressionEv")]
pub(crate) unsafe extern "C" fn as_c_parser_superficially_parse_expression(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_EXPRESSION);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut start_storage = std::pin::pin!(Storage::<24>::new(None));
        let start = start_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, start);
        self::as_c_parser_rewind_to(this, start);
        let mut stack_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let stack = stack_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        'cycle_1: loop {
            self::as_c_parser_get_token(this, t);
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32)) {
                super::as_string::append_c(stack, c_text(c"("));
            } else {
                if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CLOSE_PARANTHESIS as i32)) {
                    if (super::as_string::eq_c(stack, c_text(c""))) {
                        // Expression has ended. This token is not part of expression
                        self::as_c_parser_rewind_to(this, t);
                        break 'cycle_1;
                    } else {
                        if ((*(super::as_string::at(
                            stack,
                            super::as_string::length(stack).wrapping_sub(1i32 as u64),
                        ))
                        .cast::<i8>() as i32)
                            == (40i8 as i32))
                        {
                            // Group has ended
                            super::as_string::set_length(
                                stack,
                                super::as_string::length(stack).wrapping_sub(1i32 as u64),
                            );
                        } else {
                            // Wrong syntax
                            self::as_c_parser_rewind_to(this, t);
                            let mut str_value_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let str_value = str_value_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                str_value,
                                c_text(c"Unexpected token '%s'"),
                                c_text(c")"),
                            );
                            self::as_c_parser_error(this, str_value, t);
                            return node;
                        }
                    }
                } else {
                    if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LIST_SEPARATOR as i32)) {
                        if (super::as_string::eq_c(stack, c_text(c""))) {
                            // Expression has ended. This token is not part of expression
                            self::as_c_parser_rewind_to(this, t);
                            break 'cycle_1;
                        }
                    } else {
                        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_START_STATEMENT_BLOCK as i32))
                        {
                            super::as_string::append_c(stack, c_text(c"{"));
                        } else {
                            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_END_STATEMENT_BLOCK as i32))
                            {
                                if (super::as_string::eq_c(stack, c_text(c""))
                                    || ((*(super::as_string::at(
                                        stack,
                                        super::as_string::length(stack).wrapping_sub(1i32 as u64),
                                    ))
                                    .cast::<i8>() as i32)
                                        != (123i8 as i32)))
                                {
                                    // Wrong syntax
                                    self::as_c_parser_rewind_to(this, t);
                                    let mut str_value_2_storage = std::pin::pin!(
                                        Storage::<24>::new(Some(as_string::destroy))
                                    );
                                    let str_value_2 = str_value_2_storage.create(|dst| {
                                        super::as_string::init(dst);
                                    });
                                    super::as_string::format_name(
                                        str_value_2,
                                        c_text(c"Unexpected token '%s'"),
                                        c_text(c"}"),
                                    );
                                    self::as_c_parser_error(this, str_value_2, t);
                                    return node;
                                } else {
                                    // Group has ended
                                    super::as_string::set_length(
                                        stack,
                                        super::as_string::length(stack).wrapping_sub(1i32 as u64),
                                    );
                                }
                            } else {
                                if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                    == (TT_END_STATEMENT as i32))
                                {
                                    // Wrong syntax (since we're parsing a default arg expression)
                                    self::as_c_parser_rewind_to(this, t);
                                    let mut str_value_3_storage = std::pin::pin!(
                                        Storage::<24>::new(Some(as_string::destroy))
                                    );
                                    let str_value_3 = str_value_3_storage.create(|dst| {
                                        super::as_string::init(dst);
                                    });
                                    super::as_string::format_name(
                                        str_value_3,
                                        c_text(c"Unexpected token '%s'"),
                                        c_text(c";"),
                                    );
                                    self::as_c_parser_error(this, str_value_3, t);
                                    return node;
                                } else {
                                    if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                        == (TT_NON_TERMINATED_STRING_CONSTANT as i32))
                                    {
                                        self::as_c_parser_rewind_to(this, t);
                                        {
                                            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(
                                                as_string::destroy
                                            )));
                                            self::as_c_parser_error(
                                                this,
                                                tmp.create(|dst| {
                                                    super::as_string::from_c(
                                                        dst,
                                                        c_text(c"Non-terminated string literal"),
                                                    );
                                                }),
                                                t,
                                            );
                                        }
                                        return node;
                                    } else {
                                        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                            == (TT_END as i32))
                                        {
                                            // Wrong syntax
                                            self::as_c_parser_rewind_to(this, t);
                                            {
                                                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(
                                                    Some(as_string::destroy)
                                                ));
                                                self::as_c_parser_error(
                                                    this,
                                                    tmp_2.create(|dst| {
                                                        super::as_string::from_c(
                                                            dst,
                                                            c_text(c"Unexpected end of file"),
                                                        );
                                                    }),
                                                    t,
                                                );
                                            }
                                            {
                                                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(
                                                    Some(as_string::destroy)
                                                ));
                                                self::as_c_parser_info(
                                                    this,
                                                    tmp_3.create(|dst| {
                                                        super::as_string::from_c(
                                                            dst,
                                                            c_text(c"While parsing expression"),
                                                        );
                                                    }),
                                                    start,
                                                );
                                            }
                                            return node;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // Include the token in the node
            super::as_scriptnode::as_c_script_node_update_source_pos(
                node,
                *t.add(S_TOKEN_POS).cast::<u64>(),
                *t.add(S_TOKEN_LENGTH).cast::<u64>(),
            );
        }
        node
    }
}

// asCParser::GetToken
#[unsafe(export_name = "_ZN9asCParser8GetTokenEP6sToken")]
pub(crate) unsafe extern "C" fn as_c_parser_get_token(this: Ptr, mut token: Ptr) {
    unsafe {
        // Check if the token has already been parsed
        if (*this
            .add(AS_C_PARSER_LAST_TOKEN)
            .add(S_TOKEN_POS)
            .cast::<u64>()
            == *this.add(AS_C_PARSER_SOURCE_POS).cast::<u64>())
        {
            super::records::assign_token(token, this.add(AS_C_PARSER_LAST_TOKEN));
            {
                let place = this.add(AS_C_PARSER_SOURCE_POS);
                *place.cast::<u64>() =
                    (*place.cast::<u64>()).wrapping_add(*token.add(S_TOKEN_LENGTH).cast::<u64>());
            };
            if ((((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_WHITE_SPACE as i32))
                || ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_ONELINE_COMMENT as i32)))
                || ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_MULTILINE_COMMENT as i32)))
            {
                self::as_c_parser_get_token(this, token);
            }
            return;
        }
        // Parse new token
        let mut source_length: u64 = *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>())
            .add(AS_C_SCRIPT_CODE_CODE_LENGTH))
        .cast::<u64>();
        loop {
            {
                if (*this.add(AS_C_PARSER_SOURCE_POS).cast::<u64>() >= source_length) {
                    *token.add(S_TOKEN_TYPE).cast::<u32>() = TT_END;
                    *token.add(S_TOKEN_LENGTH).cast::<u64>() = (0i32 as u64);
                } else {
                    *token.add(S_TOKEN_TYPE).cast::<u32>() = as_tokenizer::read(
                        (*this.add(AS_C_PARSER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_TOK),
                        array_element::<1>(
                            *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>())
                                .add(AS_C_SCRIPT_CODE_CODE))
                            .cast::<Ptr>(),
                            *this.add(AS_C_PARSER_SOURCE_POS).cast::<u64>() as isize,
                        ),
                        source_length.wrapping_sub(*this.add(AS_C_PARSER_SOURCE_POS).cast::<u64>()),
                        token.add(S_TOKEN_LENGTH),
                    );
                }
                *token.add(S_TOKEN_POS).cast::<u64>() =
                    *this.add(AS_C_PARSER_SOURCE_POS).cast::<u64>();
                // Update state
                {
                    let place = this.add(AS_C_PARSER_SOURCE_POS);
                    *place.cast::<u64>() = (*place.cast::<u64>())
                        .wrapping_add(*token.add(S_TOKEN_LENGTH).cast::<u64>());
                };
            }
            if !((((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_WHITE_SPACE as i32))
                || ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_ONELINE_COMMENT as i32)))
                || ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_MULTILINE_COMMENT as i32)))
            {
                break;
            }
        }
    }
}

// asCParser::SetPos
#[unsafe(export_name = "_ZN9asCParser6SetPosEm")]
pub(crate) unsafe extern "C" fn as_c_parser_set_pos(this: Ptr, mut pos: u64) {
    unsafe {
        *this
            .add(AS_C_PARSER_LAST_TOKEN)
            .add(S_TOKEN_POS)
            .cast::<u64>() = (1i32.wrapping_neg() as u64);
        *this.add(AS_C_PARSER_SOURCE_POS).cast::<u64>() = pos;
    }
}

// asCParser::RewindTo
#[unsafe(export_name = "_ZN9asCParser8RewindToEPK6sToken")]
pub(crate) unsafe extern "C" fn as_c_parser_rewind_to(this: Ptr, mut token: Ptr) {
    unsafe {
        // Store the token so it doesn't have to be tokenized again
        super::records::assign_token(this.add(AS_C_PARSER_LAST_TOKEN), token);
        *this.add(AS_C_PARSER_SOURCE_POS).cast::<u64>() = *token.add(S_TOKEN_POS).cast::<u64>();
    }
}

// asCParser::Error
#[unsafe(export_name = "_ZN9asCParser5ErrorERK9asCStringP6sToken")]
pub(crate) unsafe extern "C" fn as_c_parser_error(this: Ptr, mut text: Ptr, mut token: Ptr) {
    unsafe {
        self::as_c_parser_rewind_to(this, token);
        *this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>() = true;
        *this.add(AS_C_PARSER_ERROR_WHILE_PARSING).cast::<bool>() = true;
        let mut row: i32 = 0i32;
        let mut col: i32 = 0i32;
        super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
            *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>(),
            *token.add(S_TOKEN_POS).cast::<u64>(),
            (&raw mut row).cast::<u8>(),
            (&raw mut col).cast::<u8>(),
        );
        if (!(*this.add(AS_C_PARSER_BUILDER).cast::<Ptr>()).is_null()) {
            super::as_builder::as_c_builder_write_error_2(
                *this.add(AS_C_PARSER_BUILDER).cast::<Ptr>(),
                (*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>()).add(AS_C_SCRIPT_CODE_NAME),
                text,
                row,
                col,
            );
        }
    }
}

// asCParser::Warning
#[unsafe(export_name = "_ZN9asCParser7WarningERK9asCStringP6sToken")]
pub(crate) unsafe extern "C" fn as_c_parser_warning(this: Ptr, mut text: Ptr, mut token: Ptr) {
    unsafe {
        let mut row: i32 = 0i32;
        let mut col: i32 = 0i32;
        super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
            *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>(),
            *token.add(S_TOKEN_POS).cast::<u64>(),
            (&raw mut row).cast::<u8>(),
            (&raw mut col).cast::<u8>(),
        );
        if (!(*this.add(AS_C_PARSER_BUILDER).cast::<Ptr>()).is_null()) {
            super::as_builder::as_c_builder_write_warning(
                *this.add(AS_C_PARSER_BUILDER).cast::<Ptr>(),
                (*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>()).add(AS_C_SCRIPT_CODE_NAME),
                text,
                row,
                col,
            );
        }
    }
}

// asCParser::Info
#[unsafe(export_name = "_ZN9asCParser4InfoERK9asCStringP6sToken")]
pub(crate) unsafe extern "C" fn as_c_parser_info(this: Ptr, mut text: Ptr, mut token: Ptr) {
    unsafe {
        self::as_c_parser_rewind_to(this, token);
        *this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>() = true;
        *this.add(AS_C_PARSER_ERROR_WHILE_PARSING).cast::<bool>() = true;
        let mut row: i32 = 0i32;
        let mut col: i32 = 0i32;
        super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
            *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>(),
            *token.add(S_TOKEN_POS).cast::<u64>(),
            (&raw mut row).cast::<u8>(),
            (&raw mut col).cast::<u8>(),
        );
        if (!(*this.add(AS_C_PARSER_BUILDER).cast::<Ptr>()).is_null()) {
            super::as_builder::as_c_builder_write_info(
                *this.add(AS_C_PARSER_BUILDER).cast::<Ptr>(),
                (*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>()).add(AS_C_SCRIPT_CODE_NAME),
                text,
                row,
                col,
                false,
            );
        }
    }
}

// asCParser::IsRealType
#[unsafe(export_name = "_ZN9asCParser10IsRealTypeEi")]
pub(crate) unsafe extern "C" fn as_c_parser_is_real_type(this: Ptr, mut token_type: i32) -> bool {
    unsafe {
        if ((((((((((((token_type == (TT_VOID as i32)) || (token_type == (TT_INT as i32)))
            || (token_type == (TT_INT8 as i32)))
            || (token_type == (TT_INT16 as i32)))
            || (token_type == (TT_INT64 as i32)))
            || (token_type == (TT_U_INT as i32)))
            || (token_type == (TT_U_INT8 as i32)))
            || (token_type == (TT_U_INT16 as i32)))
            || (token_type == (TT_U_INT64 as i32)))
            || (token_type == (TT_FLOAT as i32)))
            || (token_type == (TT_BOOL as i32)))
            || (token_type == (TT_DOUBLE as i32)))
        {
            return true;
        }
        false
    }
}

// asCParser::IsDataType
#[unsafe(export_name = "_ZN9asCParser10IsDataTypeERK6sToken")]
pub(crate) unsafe extern "C" fn as_c_parser_is_data_type(this: Ptr, mut token: Ptr) -> bool {
    unsafe {
        if ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32)) {
            if (*this.add(AS_C_PARSER_CHECK_VALID_TYPES).cast::<bool>()) {
                // Check if this is an existing type, regardless of namespace
                super::as_string::assign(
                    this.add(AS_C_PARSER_TEMP_STRING),
                    array_element::<1>(
                        *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>()).add(AS_C_SCRIPT_CODE_CODE))
                            .cast::<Ptr>(),
                        *token.add(S_TOKEN_POS).cast::<u64>() as isize,
                    ),
                    *token.add(S_TOKEN_LENGTH).cast::<u64>(),
                );
                if ({
                    let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    !(super::as_builder::as_c_builder_does_type_exist(
                        *this.add(AS_C_PARSER_BUILDER).cast::<Ptr>(),
                        tmp.create(|dst| {
                            super::as_string::from_c(
                                dst,
                                super::as_string::address(this.add(AS_C_PARSER_TEMP_STRING)),
                            );
                        }),
                    ))
                }) {
                    return false;
                }
            }
            return true;
        }
        if (self::as_c_parser_is_real_type(this, (*token.add(S_TOKEN_TYPE).cast::<u32>() as i32))) {
            return true;
        }
        false
    }
}

// asCParser::ExpectedToken
#[unsafe(export_name = "_ZN9asCParser13ExpectedTokenEPKc")]
unsafe extern "C" fn as_c_parser_expected_token(output: Ptr, this: Ptr, mut token: Ptr) -> Ptr {
    unsafe {
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::init(dst);
        });
        super::as_string::format_name(str_value, c_text(c"Expected '%s'"), token);
        super::as_string::take(output, str_value);
        output
    }
}

// asCParser::ExpectedTokens
#[unsafe(export_name = "_ZN9asCParser14ExpectedTokensEPKcS1_")]
unsafe extern "C" fn as_c_parser_expected_tokens(
    output: Ptr,
    this: Ptr,
    mut t1: Ptr,
    mut t2: Ptr,
) -> Ptr {
    unsafe {
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::init(dst);
        });
        super::as_string::format_names(str_value, c_text(c"Expected '%s' or '%s'"), t1, t2);
        super::as_string::take(output, str_value);
        output
    }
}

// asCParser::ExpectedOneOf
#[unsafe(export_name = "_ZN9asCParser13ExpectedOneOfEPii")]
unsafe extern "C" fn as_c_parser_expected_one_of(
    output: Ptr,
    this: Ptr,
    mut tokens: Ptr,
    mut count: i32,
) -> Ptr {
    unsafe {
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::init(dst);
        });
        super::as_string::assign_c(str_value, c_text(c"Expected one of: "));
        {
            let mut n: i32 = 0i32;
            while (n < count) {
                {
                    super::as_string::append_c(
                        str_value,
                        ffi::as_c_tokenizer_get_definition(
                            *(array_element::<4>(tokens, n as isize)).cast::<i32>(),
                        ),
                    );
                    if (n < count.wrapping_sub(1i32)) {
                        super::as_string::append_c(str_value, c_text(c", "));
                    }
                }
                n = n.wrapping_add(1i32);
            }
        }
        super::as_string::take(output, str_value);
        output
    }
}

// asCParser::ExpectedOneOf
#[unsafe(export_name = "_ZN9asCParser13ExpectedOneOfEPPKci")]
unsafe extern "C" fn as_c_parser_expected_one_of_2(
    output: Ptr,
    this: Ptr,
    mut tokens: Ptr,
    mut count: i32,
) -> Ptr {
    unsafe {
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::init(dst);
        });
        super::as_string::assign_c(str_value, c_text(c"Expected one of: "));
        {
            let mut n: i32 = 0i32;
            while (n < count) {
                {
                    super::as_string::append_c(
                        str_value,
                        *(array_element::<8>(tokens, n as isize)).cast::<Ptr>(),
                    );
                    if (n < count.wrapping_sub(1i32)) {
                        super::as_string::append_c(str_value, c_text(c", "));
                    }
                }
                n = n.wrapping_add(1i32);
            }
        }
        super::as_string::take(output, str_value);
        output
    }
}

// asCParser::InsteadFound
#[unsafe(export_name = "_ZN9asCParser12InsteadFoundER6sToken")]
unsafe extern "C" fn as_c_parser_instead_found(output: Ptr, this: Ptr, mut t: Ptr) -> Ptr {
    unsafe {
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::init(dst);
        });
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32)) {
            let mut id_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let id = id_storage.create(|dst| {
                super::as_string::from_bytes(
                    dst,
                    array_element::<1>(
                        *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>()).add(AS_C_SCRIPT_CODE_CODE))
                            .cast::<Ptr>(),
                        *t.add(S_TOKEN_POS).cast::<u64>() as isize,
                    ),
                    *t.add(S_TOKEN_LENGTH).cast::<u64>(),
                );
            });
            super::as_string::format_name(
                str_value,
                c_text(c"Instead found identifier '%s'"),
                super::as_string::address(id),
            );
        } else {
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) >= (TT_IF as i32)) {
                super::as_string::format_name(
                    str_value,
                    c_text(c"Instead found reserved keyword '%s'"),
                    ffi::as_c_tokenizer_get_definition(*t.add(S_TOKEN_TYPE).cast::<u32>() as i32),
                );
            } else {
                super::as_string::format_name(
                    str_value,
                    c_text(c"Instead found '%s'"),
                    ffi::as_c_tokenizer_get_definition(*t.add(S_TOKEN_TYPE).cast::<u32>() as i32),
                );
            }
        }
        super::as_string::take(output, str_value);
        output
    }
}

// asCParser::ParseListPattern
#[unsafe(export_name = "_ZN9asCParser16ParseListPatternEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_list_pattern(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_LIST_PATTERN);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_START_STATEMENT_BLOCK as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"{"));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        let mut start_storage = std::pin::pin!(Storage::<24>::new(None));
        let start = start_storage.create(|dst| {
            copy_bytes(t1, dst, 24);
        });
        let mut is_beginning: bool = true;
        let mut after_type: bool = false;
        'cycle_1: while (!(*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>())) {
            self::as_c_parser_get_token(this, t1);
            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT_BLOCK as i32)) {
                if (!after_type) {
                    {
                        let mut tmp_3 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_3.create(|dst| {
                                super::as_string::from_c(dst, c_text(c"Expected data type"));
                            }),
                            t1,
                        );
                    }
                    {
                        let mut tmp_4 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_4.create(|dst| {
                                self::as_c_parser_instead_found(dst, this, t1);
                            }),
                            t1,
                        );
                    }
                }
                break 'cycle_1;
            } else {
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_START_STATEMENT_BLOCK as i32))
                {
                    if after_type {
                        {
                            let mut tmp_5 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_parser_error(
                                this,
                                tmp_5.create(|dst| {
                                    self::as_c_parser_expected_tokens(
                                        dst,
                                        this,
                                        c_text(c","),
                                        c_text(c"}"),
                                    );
                                }),
                                t1,
                            );
                        }
                        {
                            let mut tmp_6 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_parser_error(
                                this,
                                tmp_6.create(|dst| {
                                    self::as_c_parser_instead_found(dst, this, t1);
                                }),
                                t1,
                            );
                        }
                    }
                    self::as_c_parser_rewind_to(this, t1);
                    super::as_scriptnode::as_c_script_node_add_child_last(
                        node,
                        self::as_c_parser_parse_list_pattern(this),
                    );
                    after_type = true;
                } else {
                    if (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32))
                        && (self::as_c_parser_identifier_is(this, t1, c_text(c"repeat"))
                            || self::as_c_parser_identifier_is(this, t1, c_text(c"repeat_same"))))
                    {
                        if (!is_beginning) {
                            let mut msg_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let msg = msg_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            let mut token_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let token = token_storage.create(|dst| {
                                super::as_string::from_bytes(
                                    dst,
                                    array_element::<1>(
                                        *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>())
                                            .add(AS_C_SCRIPT_CODE_CODE))
                                        .cast::<Ptr>(),
                                        *t1.add(S_TOKEN_POS).cast::<u64>() as isize,
                                    ),
                                    *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                                );
                            });
                            super::as_string::format_name(
                                msg,
                                c_text(c"Unexpected token '%s'"),
                                super::as_string::address(token),
                            );
                            {
                                let mut tmp_7 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_error(
                                    this,
                                    tmp_7.create(|dst| {
                                        super::as_string::from_c(
                                            dst,
                                            super::as_string::address(msg),
                                        );
                                    }),
                                    t1,
                                );
                            }
                        }
                        self::as_c_parser_rewind_to(this, t1);
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_parse_identifier(this),
                        );
                    } else {
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END as i32)) {
                            {
                                let mut tmp_8 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_error(
                                    this,
                                    tmp_8.create(|dst| {
                                        super::as_string::from_c(
                                            dst,
                                            c_text(c"Unexpected end of file"),
                                        );
                                    }),
                                    t1,
                                );
                            }
                            {
                                let mut tmp_9 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_info(
                                    this,
                                    tmp_9.create(|dst| {
                                        super::as_string::from_c(
                                            dst,
                                            c_text(c"While parsing statement block"),
                                        );
                                    }),
                                    start,
                                );
                            }
                            break 'cycle_1;
                        } else {
                            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_LIST_SEPARATOR as i32))
                            {
                                if (!after_type) {
                                    {
                                        let mut tmp_10 = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        self::as_c_parser_error(
                                            this,
                                            tmp_10.create(|dst| {
                                                super::as_string::from_c(
                                                    dst,
                                                    c_text(c"Expected data type"),
                                                );
                                            }),
                                            t1,
                                        );
                                    }
                                    {
                                        let mut tmp_11 = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        self::as_c_parser_error(
                                            this,
                                            tmp_11.create(|dst| {
                                                self::as_c_parser_instead_found(dst, this, t1);
                                            }),
                                            t1,
                                        );
                                    }
                                }
                                after_type = false;
                            } else {
                                if after_type {
                                    {
                                        let mut tmp_12 = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        self::as_c_parser_error(
                                            this,
                                            tmp_12.create(|dst| {
                                                self::as_c_parser_expected_tokens(
                                                    dst,
                                                    this,
                                                    c_text(c","),
                                                    c_text(c"}"),
                                                );
                                            }),
                                            t1,
                                        );
                                    }
                                    {
                                        let mut tmp_13 = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        self::as_c_parser_error(
                                            this,
                                            tmp_13.create(|dst| {
                                                self::as_c_parser_instead_found(dst, this, t1);
                                            }),
                                            t1,
                                        );
                                    }
                                }
                                self::as_c_parser_rewind_to(this, t1);
                                super::as_scriptnode::as_c_script_node_add_child_last(
                                    node,
                                    self::as_c_parser_parse_type(this, true, true, false),
                                );
                                after_type = true;
                            }
                        }
                    }
                }
            }
            is_beginning = false;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::IdentifierIs
#[unsafe(export_name = "_ZN9asCParser12IdentifierIsERK6sTokenPKc")]
pub(crate) unsafe extern "C" fn as_c_parser_identifier_is(
    this: Ptr,
    mut t: Ptr,
    mut str_value: Ptr,
) -> bool {
    unsafe {
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_IDENTIFIER as i32)) {
            return false;
        }
        super::as_scriptcode::as_c_script_code_token_equals(
            *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>(),
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
            str_value,
        )
    }
}

// asCParser::CheckTemplateType

// This function will return true if the current token is not a template, or if it is and
// the following has a valid syntax for a template type. The source position will be left
// at the first token after the type in case of success
#[unsafe(export_name = "_ZN9asCParser17CheckTemplateTypeERK6sToken")]
pub(crate) unsafe extern "C" fn as_c_parser_check_template_type(this: Ptr, mut t: Ptr) -> bool {
    unsafe {
        // Is this a template type?
        super::as_string::assign(
            this.add(AS_C_PARSER_TEMP_STRING),
            array_element::<1>(
                *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>()).add(AS_C_SCRIPT_CODE_CODE))
                    .cast::<Ptr>(),
                *t.add(S_TOKEN_POS).cast::<u64>() as isize,
            ),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        if (super::as_scriptengine::as_c_script_engine_is_template_type(
            *this.add(AS_C_PARSER_ENGINE).cast::<Ptr>(),
            super::as_string::address(this.add(AS_C_PARSER_TEMP_STRING)),
        )) {
            // If the next token is a < then parse the sub-type too
            let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
            let t1 = t1_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            self::as_c_parser_get_token(this, t1);
            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_LESS_THAN as i32)) {
                self::as_c_parser_rewind_to(this, t1);
                return true;
            }
            'cycle_1: loop {
                // There might optionally be a 'const'
                self::as_c_parser_get_token(this, t1);
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CONST as i32)) {
                    self::as_c_parser_get_token(this, t1);
                }
                // The type may be initiated with the scope operator
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)) {
                    self::as_c_parser_get_token(this, t1);
                }
                // There may be multiple levels of scope operators
                let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
                let t2 = t2_storage.create(|dst| {
                    zero_bytes(dst, 24);
                });
                self::as_c_parser_get_token(this, t2);
                while (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32))
                    && ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)))
                {
                    self::as_c_parser_get_token(this, t1);
                    self::as_c_parser_get_token(this, t2);
                }
                self::as_c_parser_rewind_to(this, t2);
                // Now there must be a data type
                if (!self::as_c_parser_is_data_type(this, t1)) {
                    return false;
                }
                if (!self::as_c_parser_check_template_type(this, t1)) {
                    return false;
                }
                self::as_c_parser_get_token(this, t1);
                // Is it a handle or array?
                while (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_HANDLE as i32))
                    || ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_BRACKET as i32)))
                {
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_BRACKET as i32)) {
                        self::as_c_parser_get_token(this, t1);
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            != (TT_CLOSE_BRACKET as i32))
                        {
                            return false;
                        }
                    }
                    self::as_c_parser_get_token(this, t1);
                }
                // Was this the last template subtype?
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_LIST_SEPARATOR as i32)) {
                    break 'cycle_1;
                }
            }
            // Accept >> and >>> tokens too. But then force the tokenizer to move
            // only 1 character ahead (thus splitting the token in two).
            if ((*(array_element::<1>(
                *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>()).add(AS_C_SCRIPT_CODE_CODE))
                    .cast::<Ptr>(),
                *t1.add(S_TOKEN_POS).cast::<u64>() as isize,
            ))
            .cast::<i8>() as i32)
                != (62i8 as i32))
            {
                return false;
            } else {
                if (*t1.add(S_TOKEN_LENGTH).cast::<u64>() != (1i32 as u64)) {
                    // We need to break the token, so that only the first character is parsed
                    self::as_c_parser_set_pos(
                        this,
                        (*t1.add(S_TOKEN_POS).cast::<u64>()).wrapping_add(1i32 as u64),
                    );
                }
            }
        }
        true
    }
}

// asCParser::ParseCast

// BNF: CAST ::= 'cast' '<' TYPE '>' '(' ASSIGN ')'
#[unsafe(export_name = "_ZN9asCParser9ParseCastEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_cast(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_CAST);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CAST as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"cast"));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_LESS_THAN as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"<"));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        // Parse the data type
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_type(this, true, false, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_GREATER_THAN as i32)) {
            {
                let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_5.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c">"));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_6.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_OPEN_PARANTHESIS as i32)) {
            {
                let mut tmp_7 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_7.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"("));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_8 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_8.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_assignment(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLOSE_PARANTHESIS as i32)) {
            {
                let mut tmp_9 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_9.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c")"));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_10 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_10.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseExprValue

// BNF: EXPRVALUE ::= 'void' | CONSTRUCTCALL | FUNCCALL | VARACCESS | CAST | LITERAL | '(' ASSIGN ')' | LAMBDA
#[unsafe(export_name = "_ZN9asCParser14ParseExprValueEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_expr_value(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_EXPR_VALUE);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
        let t2 = t2_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        self::as_c_parser_get_token(this, t2);
        self::as_c_parser_rewind_to(this, t1);
        // 'void' is a special expression that doesn't do anything (normally used for skipping output arguments)
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_VOID as i32)) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_VOID as i32)),
            );
        } else {
            if (self::as_c_parser_is_real_type(this, (*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)))
            {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_construct_call(this),
                );
            } else {
                if (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32))
                    || ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)))
                {
                    // Check if the expression is an anonymous function
                    if self::as_c_parser_is_lambda(this) {
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_parse_lambda(this),
                        );
                    } else {
                        // Determine the last identifier in order to check if it is a type
                        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
                        let t = t_storage.create(|dst| {
                            zero_bytes(dst, 24);
                        });
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)) {
                            super::records::assign_token(t, t2);
                        } else {
                            super::records::assign_token(t, t1);
                        }
                        self::as_c_parser_rewind_to(this, t);
                        self::as_c_parser_get_token(this, t2);
                        'cycle_1: while ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_IDENTIFIER as i32))
                        {
                            super::records::assign_token(t2, t);
                            self::as_c_parser_get_token(this, t);
                            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)) {
                                self::as_c_parser_get_token(this, t);
                            } else {
                                break 'cycle_1;
                            }
                        }
                        let mut is_data_type: bool = self::as_c_parser_is_data_type(this, t2);
                        let mut is_template_type: bool = false;
                        if is_data_type {
                            // Is this a template type?
                            super::as_string::assign(
                                this.add(AS_C_PARSER_TEMP_STRING),
                                array_element::<1>(
                                    *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_CODE_CODE))
                                    .cast::<Ptr>(),
                                    *t2.add(S_TOKEN_POS).cast::<u64>() as isize,
                                ),
                                *t2.add(S_TOKEN_LENGTH).cast::<u64>(),
                            );
                            if (super::as_scriptengine::as_c_script_engine_is_template_type(
                                *this.add(AS_C_PARSER_ENGINE).cast::<Ptr>(),
                                super::as_string::address(this.add(AS_C_PARSER_TEMP_STRING)),
                            )) {
                                is_template_type = true;
                            }
                        }
                        self::as_c_parser_get_token(this, t2);
                        // Rewind so the real parsing can be done, after deciding what to parse
                        self::as_c_parser_rewind_to(this, t1);
                        // Check if this is a construct call
                        // Just 'type()' isn't considered a construct call, because type may just be a function/method name.
                        // The compiler will have to sort this out, since the parser doesn't have enough information.
                        if (is_data_type
                            && (((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_OPEN_BRACKET as i32))
                                && ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                    == (TT_CLOSE_BRACKET as i32))))
                        {
                            super::as_scriptnode::as_c_script_node_add_child_last(
                                node,
                                self::as_c_parser_parse_construct_call(this),
                            );
                        } else {
                            if (is_template_type
                                && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                    == (TT_LESS_THAN as i32)))
                            {
                                super::as_scriptnode::as_c_script_node_add_child_last(
                                    node,
                                    self::as_c_parser_parse_construct_call(this),
                                );
                            } else {
                                if self::as_c_parser_is_function_call(this) {
                                    super::as_scriptnode::as_c_script_node_add_child_last(
                                        node,
                                        self::as_c_parser_parse_function_call(this),
                                    );
                                } else {
                                    super::as_scriptnode::as_c_script_node_add_child_last(
                                        node,
                                        self::as_c_parser_parse_variable_access(this),
                                    );
                                }
                            }
                        }
                    }
                } else {
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CAST as i32)) {
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_parse_cast(this),
                        );
                    } else {
                        if (self::as_c_parser_is_constant(
                            this,
                            (*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32),
                        )) {
                            super::as_scriptnode::as_c_script_node_add_child_last(
                                node,
                                self::as_c_parser_parse_constant(this),
                            );
                        } else {
                            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_OPEN_PARANTHESIS as i32))
                            {
                                self::as_c_parser_get_token(this, t1);
                                super::as_scriptnode::as_c_script_node_update_source_pos(
                                    node,
                                    *t1.add(S_TOKEN_POS).cast::<u64>(),
                                    *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                                );
                                super::as_scriptnode::as_c_script_node_add_child_last(
                                    node,
                                    self::as_c_parser_parse_assignment(this),
                                );
                                if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                                    return node;
                                }
                                self::as_c_parser_get_token(this, t1);
                                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                    != (TT_CLOSE_PARANTHESIS as i32))
                                {
                                    {
                                        let mut tmp = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        self::as_c_parser_error(
                                            this,
                                            tmp.create(|dst| {
                                                self::as_c_parser_expected_token(
                                                    dst,
                                                    this,
                                                    c_text(c")"),
                                                );
                                            }),
                                            t1,
                                        );
                                    }
                                    {
                                        let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        self::as_c_parser_error(
                                            this,
                                            tmp_2.create(|dst| {
                                                self::as_c_parser_instead_found(dst, this, t1);
                                            }),
                                            t1,
                                        );
                                    }
                                }
                                super::as_scriptnode::as_c_script_node_update_source_pos(
                                    node,
                                    *t1.add(S_TOKEN_POS).cast::<u64>(),
                                    *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                                );
                            } else {
                                {
                                    let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_parser_error(
                                        this,
                                        tmp_3.create(|dst| {
                                            super::as_string::from_c(
                                                dst,
                                                c_text(c"Expected expression value"),
                                            );
                                        }),
                                        t1,
                                    );
                                }
                                {
                                    let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_parser_error(
                                        this,
                                        tmp_4.create(|dst| {
                                            self::as_c_parser_instead_found(dst, this, t1);
                                        }),
                                        t1,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        node
    }
}

// asCParser::ParseConstant

// BNF: LITERAL ::= NUMBER | STRING | BITS | 'true' | 'false' | 'null'
// BNF: NUMBER ::= single token:  includes integers and real numbers, same as C++
// BNF: STRING ::= single token:  single quoted ', double quoted ", or heredoc multi-line string """
// BNF: BITS ::= single token:  binary 0b or 0B, octal 0o or 0O, decimal 0d or 0D, hexadecimal 0x or 0X
#[unsafe(export_name = "_ZN9asCParser13ParseConstantEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_constant(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_CONSTANT);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if (!(self::as_c_parser_is_constant(this, (*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)))) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(dst, c_text(c"Expected constant"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        // We want to gather a list of string constants to concatenate as children
        if ((((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_STRING_CONSTANT as i32))
            || ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_MULTILINE_STRING_CONSTANT as i32)))
            || ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_HEREDOC_STRING_CONSTANT as i32)))
        {
            self::as_c_parser_rewind_to(this, t);
        }
        while ((((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_STRING_CONSTANT as i32))
            || ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_MULTILINE_STRING_CONSTANT as i32)))
            || ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_HEREDOC_STRING_CONSTANT as i32)))
        {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_string_constant(this),
            );
            self::as_c_parser_get_token(this, t);
            self::as_c_parser_rewind_to(this, t);
        }
        node
    }
}

// asCParser::IsLambda
#[unsafe(export_name = "_ZN9asCParser8IsLambdaEv")]
pub(crate) unsafe extern "C" fn as_c_parser_is_lambda(this: Ptr) -> bool {
    unsafe {
        let mut is_lambda: bool = false;
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if (((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32))
            && self::as_c_parser_identifier_is(this, t, c_text(c"function")))
        {
            let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
            let t2 = t2_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            self::as_c_parser_get_token(this, t2);
            if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32)) {
                // Skip until )
                while (((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    != (TT_CLOSE_PARANTHESIS as i32))
                    && ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END as i32)))
                {
                    self::as_c_parser_get_token(this, t2);
                }
                self::as_c_parser_get_token(this, t2);
                if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_START_STATEMENT_BLOCK as i32))
                {
                    is_lambda = true;
                }
            }
        }
        self::as_c_parser_rewind_to(this, t);
        is_lambda
    }
}

// asCParser::ParseLambda

// BNF: LAMBDA ::= 'function' '(' [IDENTIFIER {',' IDENTIFIER}] ')' STATBLOCK
#[unsafe(export_name = "_ZN9asCParser11ParseLambdaEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_lambda(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_FUNCTION);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if (((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_IDENTIFIER as i32))
            || !(self::as_c_parser_identifier_is(this, t, c_text(c"function"))))
        {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"function"));
                    }),
                    t,
                );
            }
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_OPEN_PARANTHESIS as i32)) {
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"("));
                    }),
                    t,
                );
            }
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32)) {
            self::as_c_parser_rewind_to(this, t);
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_identifier(this),
            );
            self::as_c_parser_get_token(this, t);
            while ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LIST_SEPARATOR as i32)) {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_identifier(this),
                );
                if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                    return node;
                }
                self::as_c_parser_get_token(this, t);
            }
        }
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLOSE_PARANTHESIS as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c")"));
                    }),
                    t,
                );
            }
            return node;
        }
        // We should just find the end of the statement block here. The statements
        // will be parsed on request by the compiler once it starts the compilation.
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_superficially_parse_statement_block(this),
        );
        node
    }
}

// asCParser::ParseStringConstant
#[unsafe(export_name = "_ZN9asCParser19ParseStringConstantEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_string_constant(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_CONSTANT);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_STRING_CONSTANT as i32))
            && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                != (TT_MULTILINE_STRING_CONSTANT as i32)))
            && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_HEREDOC_STRING_CONSTANT as i32)))
        {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(dst, c_text(c"Expected string"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseFunctionCall

// BNF: FUNCCALL ::= SCOPE IDENTIFIER ARGLIST
#[unsafe(export_name = "_ZN9asCParser17ParseFunctionCallEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_function_call(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_FUNCTION_CALL);
        if node.is_null() {
            return null_mut::<u8>();
        }
        // Parse scope prefix
        self::as_c_parser_parse_optional_scope(this, node);
        // Parse the function name followed by the argument list
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_identifier(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_arg_list(this, true),
        );
        node
    }
}

// asCParser::ParseVariableAccess

// BNF: VARACCESS ::= SCOPE IDENTIFIER
#[unsafe(export_name = "_ZN9asCParser19ParseVariableAccessEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_variable_access(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_VARIABLE_ACCESS);
        if node.is_null() {
            return null_mut::<u8>();
        }
        // Parse scope prefix
        self::as_c_parser_parse_optional_scope(this, node);
        // Parse the variable name
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_identifier(this),
        );
        node
    }
}

// asCParser::ParseConstructCall

// BNF: CONSTRUCTCALL ::= TYPE ARGLIST
#[unsafe(export_name = "_ZN9asCParser18ParseConstructCallEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_construct_call(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_CONSTRUCT_CALL);
        if node.is_null() {
            return null_mut::<u8>();
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_type(this, false, false, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_arg_list(this, true),
        );
        node
    }
}

// asCParser::ParseArgList

// BNF: ARGLIST ::= '(' [IDENTIFIER ':'] ASSIGN {',' [IDENTIFIER ':'] ASSIGN} ')'
#[unsafe(export_name = "_ZN9asCParser12ParseArgListEb")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_arg_list(
    this: Ptr,
    mut with_parenthesis: bool,
) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_ARG_LIST);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        if with_parenthesis {
            self::as_c_parser_get_token(this, t1);
            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_OPEN_PARANTHESIS as i32)) {
                {
                    let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp.create(|dst| {
                            self::as_c_parser_expected_token(dst, this, c_text(c"("));
                        }),
                        t1,
                    );
                }
                {
                    let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_2.create(|dst| {
                            self::as_c_parser_instead_found(dst, this, t1);
                        }),
                        t1,
                    );
                }
                return node;
            }
            super::as_scriptnode::as_c_script_node_update_source_pos(
                node,
                *t1.add(S_TOKEN_POS).cast::<u64>(),
                *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
            );
        }
        self::as_c_parser_get_token(this, t1);
        if (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CLOSE_PARANTHESIS as i32))
            || ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CLOSE_BRACKET as i32)))
        {
            if with_parenthesis {
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CLOSE_PARANTHESIS as i32)) {
                    super::as_scriptnode::as_c_script_node_update_source_pos(
                        node,
                        *t1.add(S_TOKEN_POS).cast::<u64>(),
                        *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                    );
                } else {
                    let mut str_value_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let str_value = str_value_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    super::as_string::format_name(
                        str_value,
                        c_text(c"Unexpected token '%s'"),
                        ffi::as_c_tokenizer_get_definition(TT_CLOSE_BRACKET as i32),
                    );
                    {
                        let mut tmp_3 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_3.create(|dst| {
                                super::as_string::from_c(dst, super::as_string::address(str_value));
                            }),
                            t1,
                        );
                    }
                }
            } else {
                self::as_c_parser_rewind_to(this, t1);
            }
            // Argument list has ended
            node
        } else {
            self::as_c_parser_rewind_to(this, t1);
            loop {
                'body_1: {
                    // Determine if this is a named argument
                    let mut tl_storage = std::pin::pin!(Storage::<24>::new(None));
                    let tl = tl_storage.create(|dst| {
                        zero_bytes(dst, 24);
                    });
                    let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
                    let t2 = t2_storage.create(|dst| {
                        zero_bytes(dst, 24);
                    });
                    self::as_c_parser_get_token(this, tl);
                    self::as_c_parser_get_token(this, t2);
                    self::as_c_parser_rewind_to(this, tl);
                    // The alternate syntax: arg = expr, is supported to provide backwards compatibility with 2.29.0
                    // TODO: 3.0.0: Remove the alternate syntax
                    if (((*tl.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32))
                        && (((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_COLON as i32))
                            || ((*(((*this.add(AS_C_PARSER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_EP))
                            .add(ALTER_SYNTAX_NAMED_ARGS))
                            .cast::<i32>()
                                != 0i32)
                                && ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                    == (TT_ASSIGNMENT as i32)))))
                    {
                        let mut named: Ptr = self::as_c_parser_create_node(this, SN_NAMED_ARGUMENT);
                        if named.is_null() {
                            return null_mut::<u8>();
                        }
                        super::as_scriptnode::as_c_script_node_add_child_last(node, named);
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            named,
                            self::as_c_parser_parse_identifier(this),
                        );
                        self::as_c_parser_get_token(this, t2);
                        if ((*(((*this.add(AS_C_PARSER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_EP))
                        .add(ALTER_SYNTAX_NAMED_ARGS))
                        .cast::<i32>()
                            == 1i32)
                            && ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_ASSIGNMENT as i32)))
                        {
                            {
                                let mut tmp_4 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_warning(
                                    this,
                                    tmp_4.create(|dst| {
                                        super::as_string::from_c(
                                            dst,
                                            c_text(c"Detected named argument with old syntax"),
                                        );
                                    }),
                                    t2,
                                );
                            }
                        }
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            named,
                            self::as_c_parser_parse_assignment(this),
                        );
                    } else {
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_parse_assignment(this),
                        );
                    }
                    if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                        return node;
                    }
                    // Check if list continues
                    self::as_c_parser_get_token(this, t1);
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LIST_SEPARATOR as i32))
                    {
                        break 'body_1;
                    } else {
                        if with_parenthesis {
                            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_CLOSE_PARANTHESIS as i32))
                            {
                                super::as_scriptnode::as_c_script_node_update_source_pos(
                                    node,
                                    *t1.add(S_TOKEN_POS).cast::<u64>(),
                                    *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                                );
                            } else {
                                {
                                    let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_parser_error(
                                        this,
                                        tmp_5.create(|dst| {
                                            self::as_c_parser_expected_tokens(
                                                dst,
                                                this,
                                                c_text(c")"),
                                                c_text(c","),
                                            );
                                        }),
                                        t1,
                                    );
                                }
                                {
                                    let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_parser_error(
                                        this,
                                        tmp_6.create(|dst| {
                                            self::as_c_parser_instead_found(dst, this, t1);
                                        }),
                                        t1,
                                    );
                                }
                            }
                        } else {
                            self::as_c_parser_rewind_to(this, t1);
                        }
                        return node;
                    }
                }
            }
        }
    }
}

// asCParser::IsFunctionCall
#[unsafe(export_name = "_ZN9asCParser14IsFunctionCallEv")]
pub(crate) unsafe extern "C" fn as_c_parser_is_function_call(this: Ptr) -> bool {
    unsafe {
        let mut s_storage = std::pin::pin!(Storage::<24>::new(None));
        let s = s_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
        let t2 = t2_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, s);
        super::records::assign_token(t1, s);
        // A function call may be prefixed with scope resolution
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)) {
            self::as_c_parser_get_token(this, t1);
        }
        self::as_c_parser_get_token(this, t2);
        while (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32))
            && ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)))
        {
            self::as_c_parser_get_token(this, t1);
            self::as_c_parser_get_token(this, t2);
        }
        // A function call starts with an identifier followed by an argument list
        // The parser doesn't have enough information about scope to determine if the
        // identifier is a datatype, so even if it happens to be the parser will
        // identify the expression as a function call rather than a construct call.
        // The compiler will sort this out later
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_IDENTIFIER as i32)) {
            self::as_c_parser_rewind_to(this, s);
            return false;
        }
        if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32)) {
            self::as_c_parser_rewind_to(this, s);
            return true;
        }
        self::as_c_parser_rewind_to(this, s);
        false
    }
}

// asCParser::ParseAssignment

// BNF: ASSIGN ::= CONDITION [ ASSIGNOP ASSIGN ]
#[unsafe(export_name = "_ZN9asCParser15ParseAssignmentEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_assignment(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_ASSIGNMENT);
        if node.is_null() {
            return null_mut::<u8>();
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_condition(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        if (self::as_c_parser_is_assign_operator(this, (*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)))
        {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_assign_operator(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_assignment(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
        }
        node
    }
}

// asCParser::ParseCondition

// BNF: CONDITION ::= EXPR ['?' ASSIGN ':' ASSIGN]
#[unsafe(export_name = "_ZN9asCParser14ParseConditionEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_condition(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_CONDITION);
        if node.is_null() {
            return null_mut::<u8>();
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_expression(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_QUESTION as i32)) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_assignment(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
            self::as_c_parser_get_token(this, t);
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_COLON as i32)) {
                {
                    let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp.create(|dst| {
                            self::as_c_parser_expected_token(dst, this, c_text(c":"));
                        }),
                        t,
                    );
                }
                {
                    let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_2.create(|dst| {
                            self::as_c_parser_instead_found(dst, this, t);
                        }),
                        t,
                    );
                }
                return node;
            }
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_assignment(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
        } else {
            self::as_c_parser_rewind_to(this, t);
        }
        node
    }
}

// asCParser::ParseExpression
#[unsafe(export_name = "_ZN9asCParser15ParseExpressionEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_expression(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_EXPRESSION);
        if node.is_null() {
            return null_mut::<u8>();
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_expr_term(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        loop {
            let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
            let t = t_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            self::as_c_parser_get_token(this, t);
            self::as_c_parser_rewind_to(this, t);
            if (!(self::as_c_parser_is_operator(this, (*t.add(S_TOKEN_TYPE).cast::<u32>() as i32))))
            {
                return node;
            }
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_expr_operator(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_expr_term(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
        }
    }
}

// asCParser::ParseExprTerm

// BNF: EXPRTERM ::= ([TYPE '='] INITLIST) | ({EXPRPREOP} EXPRVALUE {EXPRPOSTOP})
#[unsafe(export_name = "_ZN9asCParser13ParseExprTermEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_expr_term(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_EXPR_TERM);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
        let t2 = t2_storage.create(|dst| {
            copy_bytes(t, dst, 24);
        });
        let mut t3_storage = std::pin::pin!(Storage::<24>::new(None));
        let t3 = t3_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        if (self::as_c_parser_is_data_type(this, t2)
            && self::as_c_parser_check_template_type(this, t2))
        {
            self::as_c_parser_get_token(this, t2);
            self::as_c_parser_get_token(this, t3);
            if (((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_ASSIGNMENT as i32))
                && ((*t3.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_START_STATEMENT_BLOCK as i32)))
            {
                // It is an initialization, now parse it for real
                self::as_c_parser_rewind_to(this, t);
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_type(this, false, false, false),
                );
                self::as_c_parser_get_token(this, t2);
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_init_list(this),
                );
                return node;
            }
        } else {
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_START_STATEMENT_BLOCK as i32)) {
                self::as_c_parser_rewind_to(this, t);
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_init_list(this),
                );
                return node;
            }
        }
        // It wasn't an initialization, so it must be an ordinary expression term
        self::as_c_parser_rewind_to(this, t);
        'cycle_1: loop {
            self::as_c_parser_get_token(this, t);
            self::as_c_parser_rewind_to(this, t);
            if (!(self::as_c_parser_is_pre_operator(
                this,
                (*t.add(S_TOKEN_TYPE).cast::<u32>() as i32),
            ))) {
                break 'cycle_1;
            }
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_expr_pre_op(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_expr_value(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        loop {
            self::as_c_parser_get_token(this, t);
            self::as_c_parser_rewind_to(this, t);
            if (!(self::as_c_parser_is_post_operator(
                this,
                (*t.add(S_TOKEN_TYPE).cast::<u32>() as i32),
            ))) {
                return node;
            }
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_expr_post_op(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
        }
    }
}

// asCParser::ParseExprPreOp

// BNF: EXPRPREOP ::= '-' | '+' | '!' | '++' | '--' | '~' | '@'
#[unsafe(export_name = "_ZN9asCParser14ParseExprPreOpEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_expr_pre_op(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_EXPR_PRE_OP);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if (!(self::as_c_parser_is_pre_operator(this, (*t.add(S_TOKEN_TYPE).cast::<u32>() as i32))))
        {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(dst, c_text(c"Expected pre operator"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseExprPostOp

// BNF: EXPRPOSTOP ::= ('.' (FUNCCALL | IDENTIFIER)) | ('[' [IDENTIFIER ':'] ASSIGN {',' [IDENTIFIER ':' ASSIGN} ']') | ARGLIST | '++' | '--'
#[unsafe(export_name = "_ZN9asCParser15ParseExprPostOpEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_expr_post_op(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_EXPR_POST_OP);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if (!(self::as_c_parser_is_post_operator(
            this,
            (*t.add(S_TOKEN_TYPE).cast::<u32>() as i32),
        ))) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(dst, c_text(c"Expected post operator"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_DOT as i32)) {
            let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
            let t1 = t1_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
            let t2 = t2_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            self::as_c_parser_get_token(this, t1);
            self::as_c_parser_get_token(this, t2);
            self::as_c_parser_rewind_to(this, t1);
            if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32)) {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_function_call(this),
                );
            } else {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_identifier(this),
                );
            }
        } else {
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_BRACKET as i32)) {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_arg_list(this, false),
                );
                self::as_c_parser_get_token(this, t);
                if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLOSE_BRACKET as i32)) {
                    {
                        let mut tmp_3 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_3.create(|dst| {
                                self::as_c_parser_expected_token(dst, this, c_text(c"]"));
                            }),
                            t,
                        );
                    }
                    {
                        let mut tmp_4 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_4.create(|dst| {
                                self::as_c_parser_instead_found(dst, this, t);
                            }),
                            t,
                        );
                    }
                    return node;
                }
                super::as_scriptnode::as_c_script_node_update_source_pos(
                    node,
                    *t.add(S_TOKEN_POS).cast::<u64>(),
                    *t.add(S_TOKEN_LENGTH).cast::<u64>(),
                );
            } else {
                if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32)) {
                    self::as_c_parser_rewind_to(this, t);
                    super::as_scriptnode::as_c_script_node_add_child_last(
                        node,
                        self::as_c_parser_parse_arg_list(this, true),
                    );
                }
            }
        }
        node
    }
}

// asCParser::ParseExprOperator

// BNF: EXPROP ::= MATHOP | COMPOP | LOGICOP | BITOP
// BNF: MATHOP ::= '+' | '-' | '*' | '/' | '%' | '**'
// BNF: COMPOP ::= '==' | '!=' | '<' | '<=' | '>' | '>=' | 'is' | '!is'
// BNF: LOGICOP ::= '&&' | '||' | '^^' | 'and' | 'or' | 'xor'
// BNF: BITOP ::= '&' | '|' | '^' | '<<' | '>>' | '>>>'
#[unsafe(export_name = "_ZN9asCParser17ParseExprOperatorEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_expr_operator(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_EXPR_OPERATOR);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if (!(self::as_c_parser_is_operator(this, (*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)))) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(dst, c_text(c"Expected operator"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseAssignOperator

// BNF: ASSIGNOP ::= '=' | '+=' | '-=' | '*=' | '/=' | '|=' | '&=' | '^=' | '%=' | '**=' | '<<=' | '>>=' | '>>>='
#[unsafe(export_name = "_ZN9asCParser19ParseAssignOperatorEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_assign_operator(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_EXPR_OPERATOR);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if (!(self::as_c_parser_is_assign_operator(
            this,
            (*t.add(S_TOKEN_TYPE).cast::<u32>() as i32),
        ))) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(dst, c_text(c"Expected operator"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::IsOperator
#[unsafe(export_name = "_ZN9asCParser10IsOperatorEi")]
pub(crate) unsafe extern "C" fn as_c_parser_is_operator(this: Ptr, mut token_type: i32) -> bool {
    unsafe {
        if (((((((((((((((((((((((token_type == (TT_PLUS as i32))
            || (token_type == (TT_MINUS as i32)))
            || (token_type == (TT_STAR as i32)))
            || (token_type == (TT_SLASH as i32)))
            || (token_type == (TT_PERCENT as i32)))
            || (token_type == (TT_STAR_STAR as i32)))
            || (token_type == (TT_AND as i32)))
            || (token_type == (TT_OR as i32)))
            || (token_type == (TT_XOR as i32)))
            || (token_type == (TT_EQUAL as i32)))
            || (token_type == (TT_NOT_EQUAL as i32)))
            || (token_type == (TT_LESS_THAN as i32)))
            || (token_type == (TT_LESS_THAN_OR_EQUAL as i32)))
            || (token_type == (TT_GREATER_THAN as i32)))
            || (token_type == (TT_GREATER_THAN_OR_EQUAL as i32)))
            || (token_type == (TT_AMP as i32)))
            || (token_type == (TT_BIT_OR as i32)))
            || (token_type == (TT_BIT_XOR as i32)))
            || (token_type == (TT_BIT_SHIFT_LEFT as i32)))
            || (token_type == (TT_BIT_SHIFT_RIGHT as i32)))
            || (token_type == (TT_BIT_SHIFT_RIGHT_ARITH as i32)))
            || (token_type == (TT_IS as i32)))
            || (token_type == (TT_NOT_IS as i32)))
        {
            return true;
        }
        false
    }
}

// asCParser::IsAssignOperator
#[unsafe(export_name = "_ZN9asCParser16IsAssignOperatorEi")]
pub(crate) unsafe extern "C" fn as_c_parser_is_assign_operator(
    this: Ptr,
    mut token_type: i32,
) -> bool {
    unsafe {
        if (((((((((((((token_type == (TT_ASSIGNMENT as i32))
            || (token_type == (TT_ADD_ASSIGN as i32)))
            || (token_type == (TT_SUB_ASSIGN as i32)))
            || (token_type == (TT_MUL_ASSIGN as i32)))
            || (token_type == (TT_DIV_ASSIGN as i32)))
            || (token_type == (TT_MOD_ASSIGN as i32)))
            || (token_type == (TT_POW_ASSIGN as i32)))
            || (token_type == (TT_AND_ASSIGN as i32)))
            || (token_type == (TT_OR_ASSIGN as i32)))
            || (token_type == (TT_XOR_ASSIGN as i32)))
            || (token_type == (TT_SHIFT_LEFT_ASSIGN as i32)))
            || (token_type == (TT_SHIFT_RIGHT_L_ASSIGN as i32)))
            || (token_type == (TT_SHIFT_RIGHT_A_ASSIGN as i32)))
        {
            return true;
        }
        false
    }
}

// asCParser::IsPreOperator
#[unsafe(export_name = "_ZN9asCParser13IsPreOperatorEi")]
pub(crate) unsafe extern "C" fn as_c_parser_is_pre_operator(
    this: Ptr,
    mut token_type: i32,
) -> bool {
    unsafe {
        if (((((((token_type == (TT_MINUS as i32)) || (token_type == (TT_PLUS as i32)))
            || (token_type == (TT_NOT as i32)))
            || (token_type == (TT_INC as i32)))
            || (token_type == (TT_DEC as i32)))
            || (token_type == (TT_BIT_NOT as i32)))
            || (token_type == (TT_HANDLE as i32)))
        {
            return true;
        }
        false
    }
}

// asCParser::IsPostOperator
#[unsafe(export_name = "_ZN9asCParser14IsPostOperatorEi")]
pub(crate) unsafe extern "C" fn as_c_parser_is_post_operator(
    this: Ptr,
    mut token_type: i32,
) -> bool {
    unsafe {
        if (((((token_type == (TT_INC as i32)) || (token_type == (TT_DEC as i32)))
            || (token_type == (TT_DOT as i32)))
            || (token_type == (TT_OPEN_BRACKET as i32)))
            || (token_type == (TT_OPEN_PARANTHESIS as i32)))
        {
            return true;
        }
        false
    }
}

// asCParser::IsConstant
#[unsafe(export_name = "_ZN9asCParser10IsConstantEi")]
pub(crate) unsafe extern "C" fn as_c_parser_is_constant(this: Ptr, mut token_type: i32) -> bool {
    unsafe {
        if ((((((((((token_type == (TT_INT_CONSTANT as i32))
            || (token_type == (TT_FLOAT_CONSTANT as i32)))
            || (token_type == (TT_DOUBLE_CONSTANT as i32)))
            || (token_type == (TT_STRING_CONSTANT as i32)))
            || (token_type == (TT_MULTILINE_STRING_CONSTANT as i32)))
            || (token_type == (TT_HEREDOC_STRING_CONSTANT as i32)))
            || (token_type == (TT_TRUE as i32)))
            || (token_type == (TT_FALSE as i32)))
            || (token_type == (TT_BITS_CONSTANT as i32)))
            || (token_type == (TT_NULL as i32)))
        {
            return true;
        }
        false
    }
}

// asCParser::ParseScript
#[unsafe(export_name = "_ZN9asCParser11ParseScriptEP13asCScriptCode")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_script(this: Ptr, mut in_script: Ptr) -> i32 {
    unsafe {
        self::as_c_parser_reset(this);
        *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>() = in_script;
        *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() =
            self::as_c_parser_parse_script_2(this, false);
        if (*this.add(AS_C_PARSER_ERROR_WHILE_PARSING).cast::<bool>()) {
            return 1i32.wrapping_neg();
        }
        0i32
    }
}

// asCParser::ParseExpression
#[unsafe(export_name = "_ZN9asCParser15ParseExpressionEP13asCScriptCode")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_expression_2(
    this: Ptr,
    mut in_script: Ptr,
) -> i32 {
    unsafe {
        self::as_c_parser_reset(this);
        *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>() = in_script;
        *this.add(AS_C_PARSER_CHECK_VALID_TYPES).cast::<bool>() = true;
        *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() = self::as_c_parser_parse_expression(this);
        if (*this.add(AS_C_PARSER_ERROR_WHILE_PARSING).cast::<bool>()) {
            return 1i32.wrapping_neg();
        }
        0i32
    }
}

// asCParser::ParseImport
#[unsafe(export_name = "_ZN9asCParser11ParseImportEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_import(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_IMPORT);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_IMPORT as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(TT_IMPORT as i32),
                        );
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_function_definition_2(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_IDENTIFIER as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"from"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_string::assign(
            this.add(AS_C_PARSER_TEMP_STRING),
            array_element::<1>(
                *((*this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>()).add(AS_C_SCRIPT_CODE_CODE))
                    .cast::<Ptr>(),
                *t.add(S_TOKEN_POS).cast::<u64>() as isize,
            ),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        if (super::as_string::ne_c(this.add(AS_C_PARSER_TEMP_STRING), c_text(c"from"))) {
            {
                let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_5.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"from"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_6.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_STRING_CONSTANT as i32)) {
            {
                let mut tmp_7 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_7.create(|dst| {
                        super::as_string::from_c(dst, c_text(c"Expected string"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_8 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_8.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        let mut mod_value: Ptr = self::as_c_parser_create_node(this, SN_CONSTANT);
        if mod_value.is_null() {
            return null_mut::<u8>();
        }
        super::as_scriptnode::as_c_script_node_add_child_last(node, mod_value);
        super::as_scriptnode::as_c_script_node_set_token(mod_value, t);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            mod_value,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT as i32)) {
            {
                let mut tmp_9 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_9.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(TT_END_STATEMENT as i32),
                        );
                    }),
                    t,
                );
            }
            {
                let mut tmp_10 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_10.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseScript
#[unsafe(export_name = "_ZN9asCParser11ParseScriptEb")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_script_2(this: Ptr, mut in_block: bool) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_SCRIPT);
        if node.is_null() {
            return null_mut::<u8>();
        }
        // Determine type of node
        loop {
            while (!(*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>())) {
                let mut t_start_storage = std::pin::pin!(Storage::<24>::new(None));
                let t_start = t_start_storage.create(|dst| {
                    zero_bytes(dst, 24);
                });
                self::as_c_parser_get_token(this, t_start);
                // Optimize by skipping tokens 'shared', 'external', 'final', 'abstract' so they don't have to be checked in every condition
                let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
                let t1 = t1_storage.create(|dst| {
                    copy_bytes(t_start, dst, 24);
                });
                while (((self::as_c_parser_identifier_is(this, t1, c_text(c"shared"))
                    || self::as_c_parser_identifier_is(this, t1, c_text(c"external")))
                    || self::as_c_parser_identifier_is(this, t1, c_text(c"final")))
                    || self::as_c_parser_identifier_is(this, t1, c_text(c"abstract")))
                {
                    self::as_c_parser_get_token(this, t1);
                }
                self::as_c_parser_rewind_to(this, t_start);
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IMPORT as i32)) {
                    super::as_scriptnode::as_c_script_node_add_child_last(
                        node,
                        self::as_c_parser_parse_import(this),
                    );
                } else {
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_ENUM as i32)) {
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_parse_enumeration(this),
                        );
                    } else {
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_TYPEDEF as i32)) {
                            super::as_scriptnode::as_c_script_node_add_child_last(
                                node,
                                self::as_c_parser_parse_typedef(this),
                            );
                        } else {
                            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CLASS as i32)) {
                                super::as_scriptnode::as_c_script_node_add_child_last(
                                    node,
                                    self::as_c_parser_parse_class(this),
                                );
                            } else {
                                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                    == (TT_MIXIN as i32))
                                {
                                    super::as_scriptnode::as_c_script_node_add_child_last(
                                        node,
                                        self::as_c_parser_parse_mixin(this),
                                    );
                                } else {
                                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                        == (TT_INTERFACE as i32))
                                    {
                                        super::as_scriptnode::as_c_script_node_add_child_last(
                                            node,
                                            self::as_c_parser_parse_interface(this),
                                        );
                                    } else {
                                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                            == (TT_FUNC_DEF as i32))
                                        {
                                            super::as_scriptnode::as_c_script_node_add_child_last(
                                                node,
                                                self::as_c_parser_parse_func_def(this),
                                            );
                                        } else {
                                            if (((((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                                == (TT_CONST as i32))
                                                || ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                                    == (TT_SCOPE as i32)))
                                                || ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                                    == (TT_AUTO as i32)))
                                                || self::as_c_parser_is_data_type(this, t1))
                                            {
                                                if self::as_c_parser_is_virtual_property_decl(this)
                                                {
                                                    super::as_scriptnode::as_c_script_node_add_child_last(node, self::as_c_parser_parse_virtual_property_decl(this, false, false));
                                                } else {
                                                    if self::as_c_parser_is_var_decl(this) {
                                                        super::as_scriptnode::as_c_script_node_add_child_last(
                                                            node,
                                                            self::as_c_parser_parse_declaration(
                                                                this, false, true,
                                                            ),
                                                        );
                                                    } else {
                                                        super::as_scriptnode::as_c_script_node_add_child_last(
                                                            node,
                                                            self::as_c_parser_parse_function(this, false),
                                                        );
                                                    }
                                                }
                                            } else {
                                                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                                    == (TT_END_STATEMENT as i32))
                                                {
                                                    // Ignore a semicolon by itself
                                                    self::as_c_parser_get_token(this, t1);
                                                } else {
                                                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>()
                                                        as i32)
                                                        == (TT_NAMESPACE as i32))
                                                    {
                                                        super::as_scriptnode::as_c_script_node_add_child_last(
                                                            node,
                                                            self::as_c_parser_parse_namespace(this),
                                                        );
                                                    } else {
                                                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>()
                                                            as i32)
                                                            == (TT_END as i32))
                                                        {
                                                            return node;
                                                        } else {
                                                            if (in_block
                                                                && ((*t1
                                                                    .add(S_TOKEN_TYPE)
                                                                    .cast::<u32>()
                                                                    as i32)
                                                                    == (TT_END_STATEMENT_BLOCK
                                                                        as i32)))
                                                            {
                                                                return node;
                                                            } else {
                                                                let mut str_value_storage = std::pin::pin!(
                                                                    Storage::<24>::new(Some(
                                                                        as_string::destroy
                                                                    ))
                                                                );
                                                                let str_value = str_value_storage
                                                                    .create(|dst| {
                                                                        super::as_string::init(dst);
                                                                    });
                                                                let mut t: Ptr = ffi::as_c_tokenizer_get_definition(*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32);
                                                                if t.is_null() {
                                                                    t = c_text(c"<unknown token>");
                                                                }
                                                                super::as_string::format_name(
                                                                    str_value,
                                                                    c_text(
                                                                        c"Unexpected token '%s'",
                                                                    ),
                                                                    t,
                                                                );
                                                                self::as_c_parser_error(
                                                                    this, str_value, t1,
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
                        }
                    }
                }
            }
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                // Search for either ';' or '{' or end
                let mut t1_2_storage = std::pin::pin!(Storage::<24>::new(None));
                let t1_2 = t1_2_storage.create(|dst| {
                    zero_bytes(dst, 24);
                });
                self::as_c_parser_get_token(this, t1_2);
                while ((((*t1_2.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    != (TT_END_STATEMENT as i32))
                    && ((*t1_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END as i32)))
                    && ((*t1_2.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                        != (TT_START_STATEMENT_BLOCK as i32)))
                {
                    self::as_c_parser_get_token(this, t1_2);
                }
                if ((*t1_2.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_START_STATEMENT_BLOCK as i32))
                {
                    // Find the end of the block and skip nested blocks
                    let mut level: i32 = 1i32;
                    'cycle_5: while (level > 0i32) {
                        self::as_c_parser_get_token(this, t1_2);
                        if ((*t1_2.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_START_STATEMENT_BLOCK as i32))
                        {
                            level = level.wrapping_add(1i32);
                        }
                        if ((*t1_2.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_END_STATEMENT_BLOCK as i32))
                        {
                            level = level.wrapping_sub(1i32);
                        }
                        if ((*t1_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END as i32)) {
                            break 'cycle_5;
                        }
                    }
                }
                *this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>() = false;
            }
        }
    }
}

// asCParser::ParseNamespace

// BNF: NAMESPACE ::= 'namespace' IDENTIFIER '{' SCRIPT '}'
#[unsafe(export_name = "_ZN9asCParser14ParseNamespaceEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_namespace(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_NAMESPACE);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_NAMESPACE as i32)) {
            super::as_scriptnode::as_c_script_node_update_source_pos(
                node,
                *t1.add(S_TOKEN_POS).cast::<u64>(),
                *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
            );
        } else {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(TT_NAMESPACE as i32),
                        );
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_identifier(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_START_STATEMENT_BLOCK as i32)) {
            super::as_scriptnode::as_c_script_node_update_source_pos(
                node,
                *t1.add(S_TOKEN_POS).cast::<u64>(),
                *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
            );
        } else {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(TT_START_STATEMENT_BLOCK as i32),
                        );
                    }),
                    t1,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        let mut start_storage = std::pin::pin!(Storage::<24>::new(None));
        let start = start_storage.create(|dst| {
            copy_bytes(t1, dst, 24);
        });
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_script_2(this, true),
        );
        if (!(*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>())) {
            self::as_c_parser_get_token(this, t1);
            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT_BLOCK as i32)) {
                super::as_scriptnode::as_c_script_node_update_source_pos(
                    node,
                    *t1.add(S_TOKEN_POS).cast::<u64>(),
                    *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                );
            } else {
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END as i32)) {
                    {
                        let mut tmp_5 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_5.create(|dst| {
                                super::as_string::from_c(dst, c_text(c"Unexpected end of file"));
                            }),
                            t1,
                        );
                    }
                } else {
                    {
                        let mut tmp_6 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_6.create(|dst| {
                                self::as_c_parser_expected_token(
                                    dst,
                                    this,
                                    ffi::as_c_tokenizer_get_definition(
                                        (TT_END_STATEMENT_BLOCK as i32),
                                    ),
                                );
                            }),
                            t1,
                        );
                    }
                    {
                        let mut tmp_7 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_7.create(|dst| {
                                self::as_c_parser_instead_found(dst, this, t1);
                            }),
                            t1,
                        );
                    }
                }
                {
                    let mut tmp_8 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_info(
                        this,
                        tmp_8.create(|dst| {
                            super::as_string::from_c(dst, c_text(c"While parsing namespace"));
                        }),
                        start,
                    );
                }
                return node;
            }
        }
        node
    }
}

// asCParser::ParseStatementBlock
#[unsafe(export_name = "_ZN9asCParser19ParseStatementBlockEP13asCScriptCodeP13asCScriptNode")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_statement_block(
    this: Ptr,
    mut in_script: Ptr,
    mut in_block: Ptr,
) -> i32 {
    unsafe {
        self::as_c_parser_reset(this);
        // Tell the parser to validate the identifiers as valid types
        *this.add(AS_C_PARSER_CHECK_VALID_TYPES).cast::<bool>() = true;
        *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>() = in_script;
        *this.add(AS_C_PARSER_SOURCE_POS).cast::<u64>() =
            *in_block.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>();
        *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() =
            self::as_c_parser_parse_statement_block_2(this);
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()
            || *this.add(AS_C_PARSER_ERROR_WHILE_PARSING).cast::<bool>())
        {
            return 1i32.wrapping_neg();
        }
        0i32
    }
}

// asCParser::ParseEnumeration
#[unsafe(export_name = "_ZN9asCParser16ParseEnumerationEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_enumeration(this: Ptr) -> Ptr {
    unsafe {
        let mut ident: Ptr = null_mut::<u8>();
        let mut data_type: Ptr = null_mut::<u8>();
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_ENUM);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut token_storage = std::pin::pin!(Storage::<24>::new(None));
        let token = token_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        // Optional 'shared' and 'external' token
        self::as_c_parser_get_token(this, token);
        while (self::as_c_parser_identifier_is(this, token, c_text(c"shared"))
            || self::as_c_parser_identifier_is(this, token, c_text(c"external")))
        {
            self::as_c_parser_rewind_to(this, token);
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_identifier(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
            self::as_c_parser_get_token(this, token);
        }
        // Check for enum
        if ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_ENUM as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(TT_ENUM as i32),
                        );
                    }),
                    token,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, token);
                    }),
                    token,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, token);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *token.add(S_TOKEN_POS).cast::<u64>(),
            *token.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        // Get the identifier
        self::as_c_parser_get_token(this, token);
        if ((TT_IDENTIFIER as i32) != (*token.add(S_TOKEN_TYPE).cast::<u32>() as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        super::as_string::from_c(dst, c_text(c"Expected identifier"));
                    }),
                    token,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, token);
                    }),
                    token,
                );
            }
            return node;
        }
        data_type = self::as_c_parser_create_node(this, SN_DATA_TYPE);
        if data_type.is_null() {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(node, data_type);
        ident = self::as_c_parser_create_node(this, SN_IDENTIFIER);
        if ident.is_null() {
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(ident, token);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            ident,
            *token.add(S_TOKEN_POS).cast::<u64>(),
            *token.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        super::as_scriptnode::as_c_script_node_add_child_last(data_type, ident);
        // External shared declarations are ended with ';'
        self::as_c_parser_get_token(this, token);
        if ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT as i32)) {
            self::as_c_parser_rewind_to(this, token);
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_END_STATEMENT as i32)),
            );
            return node;
        }
        // check for the start of the declaration block
        if ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_START_STATEMENT_BLOCK as i32)) {
            self::as_c_parser_rewind_to(this, token);
            let mut tokens_storage = std::pin::pin!(Storage::<8>::new(None));
            let tokens = tokens_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<i32>() = (TT_START_STATEMENT_BLOCK as i32);
                    *dst.add(4).cast::<i32>() = (TT_END_STATEMENT as i32);
                };
            });
            {
                let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_5.create(|dst| {
                        self::as_c_parser_expected_one_of(dst, this, tokens, 2i32);
                    }),
                    token,
                );
            }
            {
                let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_6.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, token);
                    }),
                    token,
                );
            }
            return node;
        }
        'cycle_2: while ((TT_END as i32) != (*token.add(S_TOKEN_TYPE).cast::<u32>() as i32)) {
            self::as_c_parser_get_token(this, token);
            if ((TT_END_STATEMENT_BLOCK as i32) == (*token.add(S_TOKEN_TYPE).cast::<u32>() as i32))
            {
                self::as_c_parser_rewind_to(this, token);
                break 'cycle_2;
            }
            if ((TT_IDENTIFIER as i32) != (*token.add(S_TOKEN_TYPE).cast::<u32>() as i32)) {
                {
                    let mut tmp_7 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_7.create(|dst| {
                            super::as_string::from_c(dst, c_text(c"Expected identifier"));
                        }),
                        token,
                    );
                }
                {
                    let mut tmp_8 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_8.create(|dst| {
                            self::as_c_parser_instead_found(dst, this, token);
                        }),
                        token,
                    );
                }
                return node;
            }
            // Add the enum element
            ident = self::as_c_parser_create_node(this, SN_IDENTIFIER);
            if ident.is_null() {
                return node;
            }
            super::as_scriptnode::as_c_script_node_set_token(ident, token);
            super::as_scriptnode::as_c_script_node_update_source_pos(
                ident,
                *token.add(S_TOKEN_POS).cast::<u64>(),
                *token.add(S_TOKEN_LENGTH).cast::<u64>(),
            );
            super::as_scriptnode::as_c_script_node_add_child_last(node, ident);
            self::as_c_parser_get_token(this, token);
            if ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_ASSIGNMENT as i32)) {
                let mut tmp_9: Ptr = null_mut::<u8>();
                self::as_c_parser_rewind_to(this, token);
                tmp_9 = self::as_c_parser_superficially_parse_var_init(this);
                super::as_scriptnode::as_c_script_node_add_child_last(node, tmp_9);
                if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                    return node;
                }
                self::as_c_parser_get_token(this, token);
            }
            if ((TT_LIST_SEPARATOR as i32) != (*token.add(S_TOKEN_TYPE).cast::<u32>() as i32)) {
                self::as_c_parser_rewind_to(this, token);
                break 'cycle_2;
            }
        }
        // check for the end of the declaration block
        self::as_c_parser_get_token(this, token);
        if ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT_BLOCK as i32)) {
            self::as_c_parser_rewind_to(this, token);
            {
                let mut tmp_10 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_10.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"}"));
                    }),
                    token,
                );
            }
            {
                let mut tmp_11 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_11.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, token);
                    }),
                    token,
                );
            }
            return node;
        }
        node
    }
}

// asCParser::IsVarDecl
#[unsafe(export_name = "_ZN9asCParser9IsVarDeclEv")]
pub(crate) unsafe extern "C" fn as_c_parser_is_var_decl(this: Ptr) -> bool {
    unsafe {
        // Set start point so that we can rewind
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        // A class property decl can be preceded by 'private' or 'protected'
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_PRIVATE as i32))
            && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_PROTECTED as i32)))
        {
            self::as_c_parser_rewind_to(this, t1);
        }
        // A variable decl can start with a const
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CONST as i32)) {
            self::as_c_parser_get_token(this, t1);
        }
        let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
        let t2 = t2_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_AUTO as i32)) {
            // The type may be initiated with the scope operator
            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)) {
                self::as_c_parser_get_token(this, t1);
            }
            // The type may be preceeded with a multilevel scope
            self::as_c_parser_get_token(this, t2);
            'cycle_1: while ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32))
            {
                'body_1: {
                    if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)) {
                        self::as_c_parser_get_token(this, t1);
                        self::as_c_parser_get_token(this, t2);
                        break 'body_1;
                    } else {
                        if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LESS_THAN as i32)) {
                            // Template types can also be used as scope identifiers
                            self::as_c_parser_rewind_to(this, t2);
                            if self::as_c_parser_check_template_type(this, t1) {
                                let mut t3_storage = std::pin::pin!(Storage::<24>::new(None));
                                let t3 = t3_storage.create(|dst| {
                                    zero_bytes(dst, 24);
                                });
                                self::as_c_parser_get_token(this, t3);
                                if ((*t3.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                    == (TT_SCOPE as i32))
                                {
                                    self::as_c_parser_get_token(this, t1);
                                    self::as_c_parser_get_token(this, t2);
                                    break 'body_1;
                                }
                            }
                        }
                    }
                    break 'cycle_1;
                }
            }
            self::as_c_parser_rewind_to(this, t2);
        }
        // We don't validate if the identifier is an actual declared type at this moment
        // as it may wrongly identify the statement as a non-declaration if the user typed
        // the name incorrectly. The real type is validated in ParseDeclaration where a
        // proper error message can be given.
        if ((!(self::as_c_parser_is_real_type(this, (*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)))
            && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_IDENTIFIER as i32)))
            && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_AUTO as i32)))
        {
            self::as_c_parser_rewind_to(this, t);
            return false;
        }
        if (!self::as_c_parser_check_template_type(this, t1)) {
            self::as_c_parser_rewind_to(this, t);
            return false;
        }
        // Object handles can be interleaved with the array brackets
        // Even though declaring variables with & is invalid we'll accept
        // it here to give an appropriate error message later
        self::as_c_parser_get_token(this, t2);
        while ((((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_HANDLE as i32))
            || ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_AMP as i32)))
            || ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_BRACKET as i32)))
        {
            if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_BRACKET as i32)) {
                self::as_c_parser_get_token(this, t2);
                if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLOSE_BRACKET as i32)) {
                    self::as_c_parser_rewind_to(this, t);
                    return false;
                }
            }
            self::as_c_parser_get_token(this, t2);
        }
        if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_IDENTIFIER as i32)) {
            self::as_c_parser_rewind_to(this, t);
            return false;
        }
        self::as_c_parser_get_token(this, t2);
        if ((((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT as i32))
            || ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_ASSIGNMENT as i32)))
            || ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LIST_SEPARATOR as i32)))
        {
            self::as_c_parser_rewind_to(this, t);
            return true;
        }
        if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32)) {
            // If the closing paranthesis is followed by a statement
            // block or end-of-file, then treat it as a function. A
            // function decl may have nested paranthesis so we need to
            // check for this too.
            let mut nest: i32 = 0i32;
            'cycle_3: while ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END as i32)) {
                if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32)) {
                    nest = nest.wrapping_add(1i32);
                } else {
                    if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                        == (TT_CLOSE_PARANTHESIS as i32))
                    {
                        nest = nest.wrapping_sub(1i32);
                        if (nest == 0i32) {
                            break 'cycle_3;
                        }
                    }
                }
                self::as_c_parser_get_token(this, t2);
            }
            if ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END as i32)) {
                self::as_c_parser_rewind_to(this, t);
                return false;
            } else {
                self::as_c_parser_get_token(this, t1);
                self::as_c_parser_rewind_to(this, t);
                if (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_START_STATEMENT_BLOCK as i32))
                    || ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END as i32)))
                {
                    return false;
                }
            }
            self::as_c_parser_rewind_to(this, t);
            return true;
        }
        self::as_c_parser_rewind_to(this, t);
        false
    }
}

// asCParser::IsVirtualPropertyDecl
#[unsafe(export_name = "_ZN9asCParser21IsVirtualPropertyDeclEv")]
pub(crate) unsafe extern "C" fn as_c_parser_is_virtual_property_decl(this: Ptr) -> bool {
    unsafe {
        // Set start point so that we can rewind
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        // A class property decl can be preceded by 'private' or 'protected'
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_PRIVATE as i32))
            && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_PROTECTED as i32)))
        {
            self::as_c_parser_rewind_to(this, t1);
        }
        // A variable decl can start with a const
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CONST as i32)) {
            self::as_c_parser_get_token(this, t1);
        }
        // We don't validate if the identifier is an actual declared type at this moment
        // as it may wrongly identify the statement as a non-declaration if the user typed
        // the name incorrectly. The real type is validated in ParseDeclaration where a
        // proper error message can be given.
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)) {
            self::as_c_parser_get_token(this, t1);
        }
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32)) {
            let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
            let t2 = t2_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            self::as_c_parser_get_token(this, t2);
            while (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32))
                && ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)))
            {
                self::as_c_parser_get_token(this, t1);
                self::as_c_parser_get_token(this, t2);
            }
            self::as_c_parser_rewind_to(this, t2);
        } else {
            if (!(self::as_c_parser_is_real_type(
                this,
                (*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32),
            ))) {
                self::as_c_parser_rewind_to(this, t);
                return false;
            }
        }
        if (!self::as_c_parser_check_template_type(this, t1)) {
            self::as_c_parser_rewind_to(this, t);
            return false;
        }
        // Object handles can be interleaved with the array brackets
        let mut t2_2_storage = std::pin::pin!(Storage::<24>::new(None));
        let t2_2 = t2_2_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t2_2);
        while (((*t2_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_HANDLE as i32))
            || ((*t2_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_BRACKET as i32)))
        {
            if ((*t2_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_BRACKET as i32)) {
                self::as_c_parser_get_token(this, t2_2);
                if ((*t2_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLOSE_BRACKET as i32)) {
                    self::as_c_parser_rewind_to(this, t);
                    return false;
                }
            }
            self::as_c_parser_get_token(this, t2_2);
        }
        if ((*t2_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_IDENTIFIER as i32)) {
            self::as_c_parser_rewind_to(this, t);
            return false;
        }
        self::as_c_parser_get_token(this, t2_2);
        if ((*t2_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_START_STATEMENT_BLOCK as i32)) {
            self::as_c_parser_rewind_to(this, t);
            return true;
        }
        self::as_c_parser_rewind_to(this, t);
        false
    }
}

// asCParser::IsFuncDecl
#[unsafe(export_name = "_ZN9asCParser10IsFuncDeclEb")]
pub(crate) unsafe extern "C" fn as_c_parser_is_func_decl(this: Ptr, mut is_method: bool) -> bool {
    unsafe {
        // Set start point so that we can rewind
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        if is_method {
            // A class method decl can be preceded by 'private' or 'protected'
            let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
            let t1 = t1_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
            let t2 = t2_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            self::as_c_parser_get_token(this, t1);
            if (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_PRIVATE as i32))
                && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_PROTECTED as i32)))
            {
                self::as_c_parser_rewind_to(this, t1);
            }
            // A class constructor starts with identifier followed by parenthesis
            // A class destructor starts with the ~ token
            self::as_c_parser_get_token(this, t1);
            self::as_c_parser_get_token(this, t2);
            self::as_c_parser_rewind_to(this, t1);
            if ((((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32))
                && ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32)))
                || ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_BIT_NOT as i32)))
            {
                self::as_c_parser_rewind_to(this, t);
                return true;
            }
        }
        // A function decl can start with a const
        let mut t1_2_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1_2 = t1_2_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1_2);
        if ((*t1_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CONST as i32)) {
            self::as_c_parser_get_token(this, t1_2);
        }
        // The return type can be optionally preceeded by a scope
        if ((*t1_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)) {
            self::as_c_parser_get_token(this, t1_2);
        }
        'cycle_1: while ((*t1_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32)) {
            let mut t2_2_storage = std::pin::pin!(Storage::<24>::new(None));
            let t2_2 = t2_2_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            self::as_c_parser_get_token(this, t2_2);
            if ((*t2_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)) {
                self::as_c_parser_get_token(this, t1_2);
            } else {
                self::as_c_parser_rewind_to(this, t2_2);
                break 'cycle_1;
            }
        }
        if (!self::as_c_parser_is_data_type(this, t1_2)) {
            self::as_c_parser_rewind_to(this, t);
            return false;
        }
        // If the type is a template type, then skip the angle brackets holding the subtype
        if (!self::as_c_parser_check_template_type(this, t1_2)) {
            self::as_c_parser_rewind_to(this, t);
            return false;
        }
        // Object handles can be interleaved with the array brackets
        let mut t2_3_storage = std::pin::pin!(Storage::<24>::new(None));
        let t2_3 = t2_3_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t2_3);
        while (((*t2_3.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_HANDLE as i32))
            || ((*t2_3.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_BRACKET as i32)))
        {
            if ((*t2_3.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_BRACKET as i32)) {
                self::as_c_parser_get_token(this, t2_3);
                if ((*t2_3.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLOSE_BRACKET as i32)) {
                    self::as_c_parser_rewind_to(this, t);
                    return false;
                }
            }
            self::as_c_parser_get_token(this, t2_3);
        }
        // There can be an ampersand if the function returns a reference
        if ((*t2_3.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_AMP as i32)) {
            self::as_c_parser_rewind_to(this, t);
            return true;
        }
        if ((*t2_3.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_IDENTIFIER as i32)) {
            self::as_c_parser_rewind_to(this, t);
            return false;
        }
        self::as_c_parser_get_token(this, t2_3);
        if ((*t2_3.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32)) {
            // If the closing parenthesis is not followed by a
            // statement block then it is not a function.
            // It's possible that there are nested parenthesis due to default
            // arguments so this should be checked for.
            let mut nest: i32 = 0i32;
            self::as_c_parser_get_token(this, t2_3);
            while (((nest != 0i32)
                || ((*t2_3.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    != (TT_CLOSE_PARANTHESIS as i32)))
                && ((*t2_3.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END as i32)))
            {
                if ((*t2_3.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32))
                {
                    nest = nest.wrapping_add(1i32);
                }
                if ((*t2_3.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CLOSE_PARANTHESIS as i32))
                {
                    nest = nest.wrapping_sub(1i32);
                }
                self::as_c_parser_get_token(this, t2_3);
            }
            if ((*t2_3.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END as i32)) {
                return false;
            } else {
                if is_method {
                    // A class method can have a 'const' token after the parameter list
                    self::as_c_parser_get_token(this, t1_2);
                    if ((*t1_2.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CONST as i32)) {
                        self::as_c_parser_rewind_to(this, t1_2);
                    }
                    // A class method may also have any number of additional inheritance behavior specifiers
                    'cycle_4: loop {
                        self::as_c_parser_get_token(this, t2_3);
                        if (!(self::as_c_parser_identifier_is(this, t2_3, c_text(c"final")))
                            && !(self::as_c_parser_identifier_is(this, t2_3, c_text(c"override"))))
                        {
                            self::as_c_parser_rewind_to(this, t2_3);
                            break 'cycle_4;
                        }
                    }
                }
                self::as_c_parser_get_token(this, t1_2);
                self::as_c_parser_rewind_to(this, t);
                if ((*t1_2.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_START_STATEMENT_BLOCK as i32))
                {
                    return true;
                }
            }
            self::as_c_parser_rewind_to(this, t);
            return false;
        }
        self::as_c_parser_rewind_to(this, t);
        false
    }
}

// asCParser::ParseFuncDef
#[unsafe(export_name = "_ZN9asCParser12ParseFuncDefEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_func_def(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_FUNC_DEF);
        if node.is_null() {
            return null_mut::<u8>();
        }
        // Allow keywords 'external' and 'shared' before 'interface'
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        while (self::as_c_parser_identifier_is(this, t1, c_text(c"shared"))
            || self::as_c_parser_identifier_is(this, t1, c_text(c"external")))
        {
            self::as_c_parser_rewind_to(this, t1);
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_identifier(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
            self::as_c_parser_get_token(this, t1);
        }
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_FUNC_DEF as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(
                            dst,
                            ffi::as_c_tokenizer_get_definition(TT_FUNC_DEF as i32),
                        );
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t1);
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_type(this, true, false, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_type_mod(this, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_identifier(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_parameter_list(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT as i32)) {
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(TT_END_STATEMENT as i32),
                        );
                    }),
                    t1,
                );
            }
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseFunction
#[unsafe(export_name = "_ZN9asCParser13ParseFunctionEb")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_function(this: Ptr, mut is_method: bool) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_FUNCTION);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if (!is_method) {
            // A global function can be marked as shared and external
            'cycle_1: while ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32))
            {
                if (self::as_c_parser_identifier_is(this, t1, c_text(c"shared"))
                    || self::as_c_parser_identifier_is(this, t1, c_text(c"external")))
                {
                    self::as_c_parser_rewind_to(this, t1);
                    super::as_scriptnode::as_c_script_node_add_child_last(
                        node,
                        self::as_c_parser_parse_identifier(this),
                    );
                    if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                        return node;
                    }
                } else {
                    break 'cycle_1;
                }
                self::as_c_parser_get_token(this, t1);
            }
        }
        // A class method can start with 'private' or 'protected'
        if (is_method && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_PRIVATE as i32))) {
            self::as_c_parser_rewind_to(this, t1);
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_PRIVATE as i32)),
            );
            self::as_c_parser_get_token(this, t1);
        } else {
            if (is_method
                && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_PROTECTED as i32)))
            {
                self::as_c_parser_rewind_to(this, t1);
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_token(this, (TT_PROTECTED as i32)),
                );
                self::as_c_parser_get_token(this, t1);
            }
        }
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        // If it is a global function, or a method, except constructor and destructor, then the return type is parsed
        let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
        let t2 = t2_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t2);
        self::as_c_parser_rewind_to(this, t1);
        if (!is_method
            || (((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_BIT_NOT as i32))
                && ((*t2.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_OPEN_PARANTHESIS as i32))))
        {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_type(this, true, false, false),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_type_mod(this, false),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
        }
        // If this is a class destructor then it starts with ~, and no return type is declared
        if (is_method && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_BIT_NOT as i32))) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_BIT_NOT as i32)),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_identifier(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_parameter_list(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        if is_method {
            self::as_c_parser_get_token(this, t1);
            self::as_c_parser_rewind_to(this, t1);
            // Is the method a const?
            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CONST as i32)) {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_token(this, (TT_CONST as i32)),
                );
            }
            // TODO: Should support abstract methods, in which case no statement block should be provided
            self::as_c_parser_parse_method_override_behaviors(this, node);
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
        }
        // External shared functions must be ended with ';'
        self::as_c_parser_get_token(this, t1);
        self::as_c_parser_rewind_to(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT as i32)) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_END_STATEMENT as i32)),
            );
            return node;
        }
        // We should just find the end of the statement block here. The statements
        // will be parsed on request by the compiler once it starts the compilation.
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_superficially_parse_statement_block(this),
        );
        node
    }
}

// asCParser::ParseInterfaceMethod
#[unsafe(export_name = "_ZN9asCParser20ParseInterfaceMethodEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_interface_method(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_FUNCTION);
        if node.is_null() {
            return null_mut::<u8>();
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_type(this, true, false, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_type_mod(this, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_identifier(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_parameter_list(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        // Parse an optional const after the method definition
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        self::as_c_parser_rewind_to(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CONST as i32)) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_CONST as i32)),
            );
        }
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c";"));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseVirtualPropertyDecl
#[unsafe(export_name = "_ZN9asCParser24ParseVirtualPropertyDeclEbb")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_virtual_property_decl(
    this: Ptr,
    mut is_method: bool,
    mut is_interface: bool,
) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_VIRTUAL_PROPERTY);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        let mut t2_storage = std::pin::pin!(Storage::<24>::new(None));
        let t2 = t2_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        self::as_c_parser_get_token(this, t2);
        self::as_c_parser_rewind_to(this, t1);
        // A class method can start with 'private' or 'protected'
        if (is_method && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_PRIVATE as i32))) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_PRIVATE as i32)),
            );
        } else {
            if (is_method
                && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_PROTECTED as i32)))
            {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_token(this, (TT_PROTECTED as i32)),
                );
            }
        }
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_type(this, true, false, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_type_mod(this, false),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_identifier(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_START_STATEMENT_BLOCK as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"{"));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        'cycle_1: loop {
            self::as_c_parser_get_token(this, t1);
            let mut accessor_node: Ptr = null_mut::<u8>();
            if (self::as_c_parser_identifier_is(this, t1, c_text(c"get"))
                || self::as_c_parser_identifier_is(this, t1, c_text(c"set")))
            {
                accessor_node = self::as_c_parser_create_node(this, SN_VIRTUAL_PROPERTY);
                if accessor_node.is_null() {
                    return null_mut::<u8>();
                }
                super::as_scriptnode::as_c_script_node_add_child_last(node, accessor_node);
                self::as_c_parser_rewind_to(this, t1);
                super::as_scriptnode::as_c_script_node_add_child_last(
                    accessor_node,
                    self::as_c_parser_parse_identifier(this),
                );
                if is_method {
                    self::as_c_parser_get_token(this, t1);
                    self::as_c_parser_rewind_to(this, t1);
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CONST as i32)) {
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            accessor_node,
                            self::as_c_parser_parse_token(this, (TT_CONST as i32)),
                        );
                    }
                    if (!is_interface) {
                        self::as_c_parser_parse_method_override_behaviors(this, accessor_node);
                        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                            return node;
                        }
                    }
                }
                if (!is_interface) {
                    self::as_c_parser_get_token(this, t1);
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                        == (TT_START_STATEMENT_BLOCK as i32))
                    {
                        self::as_c_parser_rewind_to(this, t1);
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            accessor_node,
                            self::as_c_parser_superficially_parse_statement_block(this),
                        );
                        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                            return node;
                        }
                    } else {
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            != (TT_END_STATEMENT as i32))
                        {
                            {
                                let mut tmp_3 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_error(
                                    this,
                                    tmp_3.create(|dst| {
                                        self::as_c_parser_expected_tokens(
                                            dst,
                                            this,
                                            c_text(c";"),
                                            c_text(c"{"),
                                        );
                                    }),
                                    t1,
                                );
                            }
                            {
                                let mut tmp_4 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_error(
                                    this,
                                    tmp_4.create(|dst| {
                                        self::as_c_parser_instead_found(dst, this, t1);
                                    }),
                                    t1,
                                );
                            }
                            return node;
                        }
                    }
                } else {
                    self::as_c_parser_get_token(this, t1);
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT as i32)) {
                        {
                            let mut tmp_5 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_parser_error(
                                this,
                                tmp_5.create(|dst| {
                                    self::as_c_parser_expected_token(dst, this, c_text(c";"));
                                }),
                                t1,
                            );
                        }
                        {
                            let mut tmp_6 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_parser_error(
                                this,
                                tmp_6.create(|dst| {
                                    self::as_c_parser_instead_found(dst, this, t1);
                                }),
                                t1,
                            );
                        }
                        return node;
                    }
                }
            } else {
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT_BLOCK as i32))
                {
                    break 'cycle_1;
                } else {
                    let mut tokens_storage = std::pin::pin!(Storage::<24>::new(None));
                    let tokens = tokens_storage.create(|dst| {
                        {
                            zero_bytes(dst, 24);
                            *dst.add(0).cast::<Ptr>() = c_text(c"get");
                            *dst.add(8).cast::<Ptr>() = c_text(c"set");
                            *dst.add(16).cast::<Ptr>() =
                                ffi::as_c_tokenizer_get_definition(TT_END_STATEMENT_BLOCK as i32);
                        };
                    });
                    {
                        let mut tmp_7 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_7.create(|dst| {
                                self::as_c_parser_expected_one_of_2(dst, this, tokens, 3i32);
                            }),
                            t1,
                        );
                    }
                    {
                        let mut tmp_8 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_parser_error(
                            this,
                            tmp_8.create(|dst| {
                                self::as_c_parser_instead_found(dst, this, t1);
                            }),
                            t1,
                        );
                    }
                    return node;
                }
            }
        }
        node
    }
}

// asCParser::ParseInterface
#[unsafe(export_name = "_ZN9asCParser14ParseInterfaceEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_interface(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_INTERFACE);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        // Allow keywords 'external' and 'shared' before 'interface'
        self::as_c_parser_get_token(this, t);
        while (self::as_c_parser_identifier_is(this, t, c_text(c"shared"))
            || self::as_c_parser_identifier_is(this, t, c_text(c"external")))
        {
            self::as_c_parser_rewind_to(this, t);
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_identifier(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
            self::as_c_parser_get_token(this, t);
        }
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_INTERFACE as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"interface"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t);
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_identifier(this),
        );
        // External shared declarations are ended with ';'
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT as i32)) {
            self::as_c_parser_rewind_to(this, t);
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_END_STATEMENT as i32)),
            );
            return node;
        }
        // Can optionally have a list of interfaces that are inherited
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_COLON as i32)) {
            let mut inherit: Ptr = self::as_c_parser_create_node(this, SN_IDENTIFIER);
            super::as_scriptnode::as_c_script_node_add_child_last(node, inherit);
            self::as_c_parser_parse_optional_scope(this, inherit);
            super::as_scriptnode::as_c_script_node_add_child_last(
                inherit,
                self::as_c_parser_parse_identifier(this),
            );
            self::as_c_parser_get_token(this, t);
            while ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LIST_SEPARATOR as i32)) {
                inherit = self::as_c_parser_create_node(this, SN_IDENTIFIER);
                super::as_scriptnode::as_c_script_node_add_child_last(node, inherit);
                self::as_c_parser_parse_optional_scope(this, inherit);
                super::as_scriptnode::as_c_script_node_add_child_last(
                    inherit,
                    self::as_c_parser_parse_identifier(this),
                );
                self::as_c_parser_get_token(this, t);
            }
        }
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_START_STATEMENT_BLOCK as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"{"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        // Parse interface methods
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        while (((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT_BLOCK as i32))
            && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END as i32)))
        {
            if self::as_c_parser_is_virtual_property_decl(this) {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_virtual_property_decl(this, true, true),
                );
            } else {
                if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT as i32)) {
                    self::as_c_parser_get_token(this, t);
                } else {
                    super::as_scriptnode::as_c_script_node_add_child_last(
                        node,
                        self::as_c_parser_parse_interface_method(this),
                    );
                }
            }
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
            self::as_c_parser_get_token(this, t);
            self::as_c_parser_rewind_to(this, t);
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT_BLOCK as i32)) {
            {
                let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_5.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"}"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_6.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseMixin

// BNF: MIXIN ::= 'mixin' CLASS
#[unsafe(export_name = "_ZN9asCParser10ParseMixinEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_mixin(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_MIXIN);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_MIXIN as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"mixin"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t);
        // A mixin token must be followed by a class declaration
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_class(this),
        );
        node
    }
}

// asCParser::ParseClass
#[unsafe(export_name = "_ZN9asCParser10ParseClassEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_class(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_CLASS);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        // Allow the keywords 'shared', 'abstract', 'final', and 'external' before 'class'
        while (((self::as_c_parser_identifier_is(this, t, c_text(c"shared"))
            || self::as_c_parser_identifier_is(this, t, c_text(c"abstract")))
            || self::as_c_parser_identifier_is(this, t, c_text(c"final")))
            || self::as_c_parser_identifier_is(this, t, c_text(c"external")))
        {
            self::as_c_parser_rewind_to(this, t);
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_identifier(this),
            );
            self::as_c_parser_get_token(this, t);
        }
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLASS as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"class"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, t);
        if (*(((*this.add(AS_C_PARSER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
            .add(ALLOW_IMPLICIT_HANDLE_TYPES))
        .cast::<bool>())
        {
            // Parse 'implicit handle class' construct
            self::as_c_parser_get_token(this, t);
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_HANDLE as i32)) {
                super::as_scriptnode::as_c_script_node_set_token(node, t);
            } else {
                self::as_c_parser_rewind_to(this, t);
            }
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_identifier(this),
        );
        // External shared declarations are ended with ';'
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT as i32)) {
            self::as_c_parser_rewind_to(this, t);
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_END_STATEMENT as i32)),
            );
            return node;
        }
        // Optional list of interfaces that are being implemented and classes that are being inherited
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_COLON as i32)) {
            let mut inherit: Ptr = self::as_c_parser_create_node(this, SN_IDENTIFIER);
            super::as_scriptnode::as_c_script_node_add_child_last(node, inherit);
            self::as_c_parser_parse_optional_scope(this, inherit);
            super::as_scriptnode::as_c_script_node_add_child_last(
                inherit,
                self::as_c_parser_parse_identifier(this),
            );
            self::as_c_parser_get_token(this, t);
            while ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LIST_SEPARATOR as i32)) {
                inherit = self::as_c_parser_create_node(this, SN_IDENTIFIER);
                super::as_scriptnode::as_c_script_node_add_child_last(node, inherit);
                self::as_c_parser_parse_optional_scope(this, inherit);
                super::as_scriptnode::as_c_script_node_add_child_last(
                    inherit,
                    self::as_c_parser_parse_identifier(this),
                );
                self::as_c_parser_get_token(this, t);
            }
        }
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_START_STATEMENT_BLOCK as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"{"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        // Parse properties
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        while (((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT_BLOCK as i32))
            && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END as i32)))
        {
            // Is it a property or a method?
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_FUNC_DEF as i32)) {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_func_def(this),
                );
            } else {
                if self::as_c_parser_is_func_decl(this, true) {
                    super::as_scriptnode::as_c_script_node_add_child_last(
                        node,
                        self::as_c_parser_parse_function(this, true),
                    );
                } else {
                    if self::as_c_parser_is_virtual_property_decl(this) {
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_parse_virtual_property_decl(this, true, false),
                        );
                    } else {
                        if self::as_c_parser_is_var_decl(this) {
                            super::as_scriptnode::as_c_script_node_add_child_last(
                                node,
                                self::as_c_parser_parse_declaration(this, true, false),
                            );
                        } else {
                            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_END_STATEMENT as i32))
                            {
                                self::as_c_parser_get_token(this, t);
                            } else {
                                {
                                    let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_parser_error(
                                        this,
                                        tmp_5.create(|dst| {
                                            super::as_string::from_c(
                                                dst,
                                                c_text(c"Expected method or property"),
                                            );
                                        }),
                                        t,
                                    );
                                }
                                {
                                    let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_parser_error(
                                        this,
                                        tmp_6.create(|dst| {
                                            self::as_c_parser_instead_found(dst, this, t);
                                        }),
                                        t,
                                    );
                                }
                                return node;
                            }
                        }
                    }
                }
            }
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
            self::as_c_parser_get_token(this, t);
            self::as_c_parser_rewind_to(this, t);
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT_BLOCK as i32)) {
            {
                let mut tmp_7 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_7.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"}"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_8 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_8.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseVarInit
#[unsafe(export_name = "_ZN9asCParser12ParseVarInitEP13asCScriptCodeP13asCScriptNode")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_var_init(
    this: Ptr,
    mut in_script: Ptr,
    mut in_init: Ptr,
) -> i32 {
    unsafe {
        self::as_c_parser_reset(this);
        // Tell the parser to validate the identifiers as valid types
        *this.add(AS_C_PARSER_CHECK_VALID_TYPES).cast::<bool>() = true;
        *this.add(AS_C_PARSER_SCRIPT).cast::<Ptr>() = in_script;
        *this.add(AS_C_PARSER_SOURCE_POS).cast::<u64>() =
            *in_init.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>();
        // If next token is assignment, parse expression
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_ASSIGNMENT as i32)) {
            self::as_c_parser_get_token(this, t);
            self::as_c_parser_rewind_to(this, t);
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_START_STATEMENT_BLOCK as i32)) {
                *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() =
                    self::as_c_parser_parse_init_list(this);
            } else {
                *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() =
                    self::as_c_parser_parse_assignment(this);
            }
        } else {
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32)) {
                self::as_c_parser_rewind_to(this, t);
                *this.add(AS_C_PARSER_SCRIPT_NODE).cast::<Ptr>() =
                    self::as_c_parser_parse_arg_list(this, true);
            } else {
                let mut tokens_storage = std::pin::pin!(Storage::<8>::new(None));
                let tokens = tokens_storage.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<i32>() = (TT_ASSIGNMENT as i32);
                        *dst.add(4).cast::<i32>() = (TT_OPEN_PARANTHESIS as i32);
                    };
                });
                {
                    let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp.create(|dst| {
                            self::as_c_parser_expected_one_of(dst, this, tokens, 2i32);
                        }),
                        t,
                    );
                }
                {
                    let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_2.create(|dst| {
                            self::as_c_parser_instead_found(dst, this, t);
                        }),
                        t,
                    );
                }
            }
        }
        // Don't allow any more tokens after the expression
        self::as_c_parser_get_token(this, t);
        if (((((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END as i32))
            && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT as i32)))
            && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_LIST_SEPARATOR as i32)))
            && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT_BLOCK as i32)))
        {
            let mut msg_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let msg = msg_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_name(
                msg,
                c_text(c"Unexpected token '%s'"),
                ffi::as_c_tokenizer_get_definition(*t.add(S_TOKEN_TYPE).cast::<u32>() as i32),
            );
            self::as_c_parser_error(this, msg, t);
        }
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()
            || *this.add(AS_C_PARSER_ERROR_WHILE_PARSING).cast::<bool>())
        {
            return 1i32.wrapping_neg();
        }
        0i32
    }
}

// asCParser::SuperficiallyParseVarInit
#[unsafe(export_name = "_ZN9asCParser25SuperficiallyParseVarInitEv")]
pub(crate) unsafe extern "C" fn as_c_parser_superficially_parse_var_init(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_ASSIGNMENT);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_ASSIGNMENT as i32)) {
            self::as_c_parser_get_token(this, t);
            let mut start_storage = std::pin::pin!(Storage::<24>::new(None));
            let start = start_storage.create(|dst| {
                copy_bytes(t, dst, 24);
            });
            // Find the end of the expression
            let mut indent_paran: i32 = 0i32;
            let mut indent_brace: i32 = 0i32;
            'cycle_1: while (((indent_paran != 0i32) || (indent_brace != 0i32))
                || ((((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_LIST_SEPARATOR as i32))
                    && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT as i32)))
                    && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                        != (TT_END_STATEMENT_BLOCK as i32))))
            {
                if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32)) {
                    indent_paran = indent_paran.wrapping_add(1i32);
                } else {
                    if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                        == (TT_CLOSE_PARANTHESIS as i32))
                    {
                        indent_paran = indent_paran.wrapping_sub(1i32);
                    } else {
                        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_START_STATEMENT_BLOCK as i32))
                        {
                            indent_brace = indent_brace.wrapping_add(1i32);
                        } else {
                            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_END_STATEMENT_BLOCK as i32))
                            {
                                indent_brace = indent_brace.wrapping_sub(1i32);
                            } else {
                                if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                    == (TT_NON_TERMINATED_STRING_CONSTANT as i32))
                                {
                                    {
                                        let mut tmp = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        self::as_c_parser_error(
                                            this,
                                            tmp.create(|dst| {
                                                super::as_string::from_c(
                                                    dst,
                                                    c_text(c"Non-terminated string literal"),
                                                );
                                            }),
                                            t,
                                        );
                                    }
                                    break 'cycle_1;
                                } else {
                                    if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                        == (TT_END as i32))
                                    {
                                        {
                                            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(
                                                Some(as_string::destroy)
                                            ));
                                            self::as_c_parser_error(
                                                this,
                                                tmp_2.create(|dst| {
                                                    super::as_string::from_c(
                                                        dst,
                                                        c_text(c"Unexpected end of file"),
                                                    );
                                                }),
                                                t,
                                            );
                                        }
                                        {
                                            let mut tmp_3 = std::pin::pin!(Storage::<24>::new(
                                                Some(as_string::destroy)
                                            ));
                                            self::as_c_parser_info(
                                                this,
                                                tmp_3.create(|dst| {
                                                    super::as_string::from_c(
                                                        dst,
                                                        c_text(c"While parsing expression"),
                                                    );
                                                }),
                                                start,
                                            );
                                        }
                                        break 'cycle_1;
                                    }
                                }
                            }
                        }
                    }
                }
                self::as_c_parser_get_token(this, t);
            }
            // Rewind so that the next token read is the list separator, end statement, or end statement block
            self::as_c_parser_rewind_to(this, t);
        } else {
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32)) {
                let mut start_2_storage = std::pin::pin!(Storage::<24>::new(None));
                let start_2 = start_2_storage.create(|dst| {
                    copy_bytes(t, dst, 24);
                });
                // Find the end of the argument list
                let mut indent: i32 = 1i32;
                'cycle_2: while (indent != 0i32) {
                    self::as_c_parser_get_token(this, t);
                    if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32))
                    {
                        indent = indent.wrapping_add(1i32);
                    } else {
                        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_CLOSE_PARANTHESIS as i32))
                        {
                            indent = indent.wrapping_sub(1i32);
                        } else {
                            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_NON_TERMINATED_STRING_CONSTANT as i32))
                            {
                                {
                                    let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_parser_error(
                                        this,
                                        tmp_4.create(|dst| {
                                            super::as_string::from_c(
                                                dst,
                                                c_text(c"Non-terminated string literal"),
                                            );
                                        }),
                                        t,
                                    );
                                }
                                break 'cycle_2;
                            } else {
                                if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END as i32))
                                {
                                    {
                                        let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        self::as_c_parser_error(
                                            this,
                                            tmp_5.create(|dst| {
                                                super::as_string::from_c(
                                                    dst,
                                                    c_text(c"Unexpected end of file"),
                                                );
                                            }),
                                            t,
                                        );
                                    }
                                    {
                                        let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        self::as_c_parser_info(
                                            this,
                                            tmp_6.create(|dst| {
                                                super::as_string::from_c(
                                                    dst,
                                                    c_text(c"While parsing argument list"),
                                                );
                                            }),
                                            start_2,
                                        );
                                    }
                                    break 'cycle_2;
                                }
                            }
                        }
                    }
                }
            } else {
                let mut tokens_storage = std::pin::pin!(Storage::<8>::new(None));
                let tokens = tokens_storage.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<i32>() = (TT_ASSIGNMENT as i32);
                        *dst.add(4).cast::<i32>() = (TT_OPEN_PARANTHESIS as i32);
                    };
                });
                {
                    let mut tmp_7 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_7.create(|dst| {
                            self::as_c_parser_expected_one_of(dst, this, tokens, 2i32);
                        }),
                        t,
                    );
                }
                {
                    let mut tmp_8 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_8.create(|dst| {
                            self::as_c_parser_instead_found(dst, this, t);
                        }),
                        t,
                    );
                }
            }
        }
        node
    }
}

// asCParser::SuperficiallyParseStatementBlock
#[unsafe(export_name = "_ZN9asCParser32SuperficiallyParseStatementBlockEv")]
pub(crate) unsafe extern "C" fn as_c_parser_superficially_parse_statement_block(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_STATEMENT_BLOCK);
        if node.is_null() {
            return null_mut::<u8>();
        }
        // This function will only superficially parse the statement block in order to find the end of it
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_START_STATEMENT_BLOCK as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"{"));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        let mut start_storage = std::pin::pin!(Storage::<24>::new(None));
        let start = start_storage.create(|dst| {
            copy_bytes(t1, dst, 24);
        });
        let mut level: i32 = 1i32;
        'cycle_1: while ((level > 0i32) && !(*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()))
        {
            self::as_c_parser_get_token(this, t1);
            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT_BLOCK as i32)) {
                level = level.wrapping_sub(1i32);
            } else {
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_START_STATEMENT_BLOCK as i32))
                {
                    level = level.wrapping_add(1i32);
                } else {
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                        == (TT_NON_TERMINATED_STRING_CONSTANT as i32))
                    {
                        {
                            let mut tmp_3 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_parser_error(
                                this,
                                tmp_3.create(|dst| {
                                    super::as_string::from_c(
                                        dst,
                                        c_text(c"Non-terminated string literal"),
                                    );
                                }),
                                t1,
                            );
                        }
                        break 'cycle_1;
                    } else {
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END as i32)) {
                            {
                                let mut tmp_4 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_error(
                                    this,
                                    tmp_4.create(|dst| {
                                        super::as_string::from_c(
                                            dst,
                                            c_text(c"Unexpected end of file"),
                                        );
                                    }),
                                    t1,
                                );
                            }
                            {
                                let mut tmp_5 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_info(
                                    this,
                                    tmp_5.create(|dst| {
                                        super::as_string::from_c(
                                            dst,
                                            c_text(c"While parsing statement block"),
                                        );
                                    }),
                                    start,
                                );
                            }
                            break 'cycle_1;
                        }
                    }
                }
            }
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseStatementBlock

// BNF: STATBLOCK ::= '{' {VAR | STATEMENT} '}'
#[unsafe(export_name = "_ZN9asCParser19ParseStatementBlockEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_statement_block_2(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_STATEMENT_BLOCK);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_START_STATEMENT_BLOCK as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"{"));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        let mut start_storage = std::pin::pin!(Storage::<24>::new(None));
        let start = start_storage.create(|dst| {
            copy_bytes(t1, dst, 24);
        });
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        loop {
            while (!(*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>())) {
                self::as_c_parser_get_token(this, t1);
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT_BLOCK as i32))
                {
                    super::as_scriptnode::as_c_script_node_update_source_pos(
                        node,
                        *t1.add(S_TOKEN_POS).cast::<u64>(),
                        *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                    );
                    // Statement block is finished
                    return node;
                } else {
                    self::as_c_parser_rewind_to(this, t1);
                    if self::as_c_parser_is_var_decl(this) {
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_parse_declaration(this, false, false),
                        );
                    } else {
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_parse_statement(this),
                        );
                    }
                }
            }
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                // Search for either ';', '{', '}', or end
                self::as_c_parser_get_token(this, t1);
                while (((((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    != (TT_END_STATEMENT as i32))
                    && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END as i32)))
                    && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                        != (TT_START_STATEMENT_BLOCK as i32)))
                    && ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                        != (TT_END_STATEMENT_BLOCK as i32)))
                {
                    self::as_c_parser_get_token(this, t1);
                }
                // Skip this statement block
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_START_STATEMENT_BLOCK as i32))
                {
                    // Find the end of the block and skip nested blocks
                    let mut level: i32 = 1i32;
                    'cycle_4: while (level > 0i32) {
                        self::as_c_parser_get_token(this, t1);
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_START_STATEMENT_BLOCK as i32))
                        {
                            level = level.wrapping_add(1i32);
                        }
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_END_STATEMENT_BLOCK as i32))
                        {
                            level = level.wrapping_sub(1i32);
                        }
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END as i32)) {
                            break 'cycle_4;
                        }
                    }
                } else {
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                        == (TT_END_STATEMENT_BLOCK as i32))
                    {
                        self::as_c_parser_rewind_to(this, t1);
                    } else {
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END as i32)) {
                            {
                                let mut tmp_3 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_error(
                                    this,
                                    tmp_3.create(|dst| {
                                        super::as_string::from_c(
                                            dst,
                                            c_text(c"Unexpected end of file"),
                                        );
                                    }),
                                    t1,
                                );
                            }
                            {
                                let mut tmp_4 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_info(
                                    this,
                                    tmp_4.create(|dst| {
                                        super::as_string::from_c(
                                            dst,
                                            c_text(c"While parsing statement block"),
                                        );
                                    }),
                                    start,
                                );
                            }
                            return node;
                        }
                    }
                }
                *this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>() = false;
            }
        }
    }
}

// asCParser::ParseInitList

// BNF: INITLIST ::= '{' [ASSIGN | INITLIST] {',' [ASSIGN | INITLIST]} '}'
#[unsafe(export_name = "_ZN9asCParser13ParseInitListEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_init_list(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_INIT_LIST);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_START_STATEMENT_BLOCK as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"{"));
                    }),
                    t1,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t1);
                    }),
                    t1,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t1.add(S_TOKEN_POS).cast::<u64>(),
            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_parser_get_token(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT_BLOCK as i32)) {
            super::as_scriptnode::as_c_script_node_update_source_pos(
                node,
                *t1.add(S_TOKEN_POS).cast::<u64>(),
                *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
            );
            // Statement block is finished
            node
        } else {
            self::as_c_parser_rewind_to(this, t1);
            loop {
                'body_1: {
                    self::as_c_parser_get_token(this, t1);
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LIST_SEPARATOR as i32))
                    {
                        // No expression
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_create_node(this, SN_UNDEFINED),
                        );
                        super::as_scriptnode::as_c_script_node_update_source_pos(
                            *node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>(),
                            *t1.add(S_TOKEN_POS).cast::<u64>(),
                            (1i32 as u64),
                        );
                        self::as_c_parser_get_token(this, t1);
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_END_STATEMENT_BLOCK as i32))
                        {
                            // No expression
                            super::as_scriptnode::as_c_script_node_add_child_last(
                                node,
                                self::as_c_parser_create_node(this, SN_UNDEFINED),
                            );
                            super::as_scriptnode::as_c_script_node_update_source_pos(
                                *node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>(),
                                *t1.add(S_TOKEN_POS).cast::<u64>(),
                                (1i32 as u64),
                            );
                            super::as_scriptnode::as_c_script_node_update_source_pos(
                                node,
                                *t1.add(S_TOKEN_POS).cast::<u64>(),
                                *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                            );
                            return node;
                        }
                        self::as_c_parser_rewind_to(this, t1);
                    } else {
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_END_STATEMENT_BLOCK as i32))
                        {
                            // No expression
                            super::as_scriptnode::as_c_script_node_add_child_last(
                                node,
                                self::as_c_parser_create_node(this, SN_UNDEFINED),
                            );
                            super::as_scriptnode::as_c_script_node_update_source_pos(
                                *node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>(),
                                *t1.add(S_TOKEN_POS).cast::<u64>(),
                                (1i32 as u64),
                            );
                            super::as_scriptnode::as_c_script_node_update_source_pos(
                                node,
                                *t1.add(S_TOKEN_POS).cast::<u64>(),
                                *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                            );
                            // Statement block is finished
                            return node;
                        } else {
                            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_START_STATEMENT_BLOCK as i32))
                            {
                                self::as_c_parser_rewind_to(this, t1);
                                super::as_scriptnode::as_c_script_node_add_child_last(
                                    node,
                                    self::as_c_parser_parse_init_list(this),
                                );
                                if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                                    return node;
                                }
                                self::as_c_parser_get_token(this, t1);
                                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                    == (TT_LIST_SEPARATOR as i32))
                                {
                                    break 'body_1;
                                } else {
                                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                        == (TT_END_STATEMENT_BLOCK as i32))
                                    {
                                        super::as_scriptnode::as_c_script_node_update_source_pos(
                                            node,
                                            *t1.add(S_TOKEN_POS).cast::<u64>(),
                                            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                                        );
                                        // Statement block is finished
                                        return node;
                                    } else {
                                        {
                                            let mut tmp_3 = std::pin::pin!(Storage::<24>::new(
                                                Some(as_string::destroy)
                                            ));
                                            self::as_c_parser_error(
                                                this,
                                                tmp_3.create(|dst| {
                                                    self::as_c_parser_expected_tokens(
                                                        dst,
                                                        this,
                                                        c_text(c"}"),
                                                        c_text(c","),
                                                    );
                                                }),
                                                t1,
                                            );
                                        }
                                        {
                                            let mut tmp_4 = std::pin::pin!(Storage::<24>::new(
                                                Some(as_string::destroy)
                                            ));
                                            self::as_c_parser_error(
                                                this,
                                                tmp_4.create(|dst| {
                                                    self::as_c_parser_instead_found(dst, this, t1);
                                                }),
                                                t1,
                                            );
                                        }
                                        return node;
                                    }
                                }
                            } else {
                                self::as_c_parser_rewind_to(this, t1);
                                super::as_scriptnode::as_c_script_node_add_child_last(
                                    node,
                                    self::as_c_parser_parse_assignment(this),
                                );
                                if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                                    return node;
                                }
                                self::as_c_parser_get_token(this, t1);
                                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                    == (TT_LIST_SEPARATOR as i32))
                                {
                                    break 'body_1;
                                } else {
                                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                        == (TT_END_STATEMENT_BLOCK as i32))
                                    {
                                        super::as_scriptnode::as_c_script_node_update_source_pos(
                                            node,
                                            *t1.add(S_TOKEN_POS).cast::<u64>(),
                                            *t1.add(S_TOKEN_LENGTH).cast::<u64>(),
                                        );
                                        // Statement block is finished
                                        return node;
                                    } else {
                                        {
                                            let mut tmp_5 = std::pin::pin!(Storage::<24>::new(
                                                Some(as_string::destroy)
                                            ));
                                            self::as_c_parser_error(
                                                this,
                                                tmp_5.create(|dst| {
                                                    self::as_c_parser_expected_tokens(
                                                        dst,
                                                        this,
                                                        c_text(c"}"),
                                                        c_text(c","),
                                                    );
                                                }),
                                                t1,
                                            );
                                        }
                                        {
                                            let mut tmp_6 = std::pin::pin!(Storage::<24>::new(
                                                Some(as_string::destroy)
                                            ));
                                            self::as_c_parser_error(
                                                this,
                                                tmp_6.create(|dst| {
                                                    self::as_c_parser_instead_found(dst, this, t1);
                                                }),
                                                t1,
                                            );
                                        }
                                        return node;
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

// asCParser::ParseDeclaration
#[unsafe(export_name = "_ZN9asCParser16ParseDeclarationEbb")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_declaration(
    this: Ptr,
    mut is_class_prop: bool,
    mut is_global_var: bool,
) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_DECLARATION);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        // A class property can be preceeded by private
        if (((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_PRIVATE as i32)) && is_class_prop) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_token(this, (TT_PRIVATE as i32)),
            );
        } else {
            if (((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_PROTECTED as i32))
                && is_class_prop)
            {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_token(this, (TT_PROTECTED as i32)),
                );
            }
        }
        // Parse data type
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_type(this, true, false, !is_class_prop),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        loop {
            'body_1: {
                // Parse identifier
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_identifier(this),
                );
                if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                    return node;
                }
                if (is_class_prop || is_global_var) {
                    // Only superficially parse the initialization info for the class property
                    self::as_c_parser_get_token(this, t);
                    self::as_c_parser_rewind_to(this, t);
                    if (((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_ASSIGNMENT as i32))
                        || ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_OPEN_PARANTHESIS as i32)))
                    {
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_superficially_parse_var_init(this),
                        );
                        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                            return node;
                        }
                    }
                } else {
                    // If next token is assignment, parse expression
                    self::as_c_parser_get_token(this, t);
                    if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_OPEN_PARANTHESIS as i32))
                    {
                        self::as_c_parser_rewind_to(this, t);
                        super::as_scriptnode::as_c_script_node_add_child_last(
                            node,
                            self::as_c_parser_parse_arg_list(this, true),
                        );
                        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                            return node;
                        }
                    } else {
                        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_ASSIGNMENT as i32)) {
                            self::as_c_parser_get_token(this, t);
                            self::as_c_parser_rewind_to(this, t);
                            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_START_STATEMENT_BLOCK as i32))
                            {
                                super::as_scriptnode::as_c_script_node_add_child_last(
                                    node,
                                    self::as_c_parser_parse_init_list(this),
                                );
                                if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                                    return node;
                                }
                            } else {
                                super::as_scriptnode::as_c_script_node_add_child_last(
                                    node,
                                    self::as_c_parser_parse_assignment(this),
                                );
                                if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                                    return node;
                                }
                            }
                        } else {
                            self::as_c_parser_rewind_to(this, t);
                        }
                    }
                }
                // continue if list separator, else terminate with end statement
                self::as_c_parser_get_token(this, t);
                if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LIST_SEPARATOR as i32)) {
                    break 'body_1;
                } else {
                    if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT as i32)) {
                        super::as_scriptnode::as_c_script_node_update_source_pos(
                            node,
                            *t.add(S_TOKEN_POS).cast::<u64>(),
                            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
                        );
                        return node;
                    } else {
                        {
                            let mut tmp =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_parser_error(
                                this,
                                tmp.create(|dst| {
                                    self::as_c_parser_expected_tokens(
                                        dst,
                                        this,
                                        c_text(c","),
                                        c_text(c";"),
                                    );
                                }),
                                t,
                            );
                        }
                        {
                            let mut tmp_2 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_parser_error(
                                this,
                                tmp_2.create(|dst| {
                                    self::as_c_parser_instead_found(dst, this, t);
                                }),
                                t,
                            );
                        }
                        return node;
                    }
                }
            }
        }
    }
}

// asCParser::ParseStatement

// BNF: STATEMENT ::= (IF | FOR | WHILE | RETURN | STATBLOCK | BREAK | CONTINUE | DOWHILE | SWITCH | EXPRSTAT)
#[unsafe(export_name = "_ZN9asCParser14ParseStatementEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_statement(this: Ptr) -> Ptr {
    unsafe {
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t1);
        self::as_c_parser_rewind_to(this, t1);
        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IF as i32)) {
            self::as_c_parser_parse_if(this)
        } else {
            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_FOR as i32)) {
                self::as_c_parser_parse_for(this)
            } else {
                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_WHILE as i32)) {
                    self::as_c_parser_parse_while(this)
                } else {
                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_RETURN as i32)) {
                        self::as_c_parser_parse_return(this)
                    } else {
                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_START_STATEMENT_BLOCK as i32))
                        {
                            self::as_c_parser_parse_statement_block_2(this)
                        } else {
                            if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_BREAK as i32)) {
                                self::as_c_parser_parse_break(this)
                            } else {
                                if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                    == (TT_CONTINUE as i32))
                                {
                                    self::as_c_parser_parse_continue(this)
                                } else {
                                    if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                        == (TT_DO as i32))
                                    {
                                        self::as_c_parser_parse_do_while(this)
                                    } else {
                                        if ((*t1.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                                            == (TT_SWITCH as i32))
                                        {
                                            self::as_c_parser_parse_switch(this)
                                        } else {
                                            if self::as_c_parser_is_var_decl(this) {
                                                {
                                                    let mut tmp =
                                                        std::pin::pin!(Storage::<24>::new(Some(
                                                            as_string::destroy
                                                        )));
                                                    self::as_c_parser_error(
                                                        this,
                                                        tmp.create(|dst| {
                                                            super::as_string::from_c(dst, c_text(c"Unexpected variable declaration"));
                                                        }),
                                                        t1,
                                                    );
                                                }
                                                return null_mut::<u8>();
                                            }
                                            self::as_c_parser_parse_expression_statement(this)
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

// asCParser::ParseExpressionStatement
#[unsafe(export_name = "_ZN9asCParser24ParseExpressionStatementEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_expression_statement(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_EXPRESSION_STATEMENT);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT as i32)) {
            super::as_scriptnode::as_c_script_node_update_source_pos(
                node,
                *t.add(S_TOKEN_POS).cast::<u64>(),
                *t.add(S_TOKEN_LENGTH).cast::<u64>(),
            );
            return node;
        }
        self::as_c_parser_rewind_to(this, t);
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_assignment(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c";"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseSwitch

// BNF: SWITCH ::= 'switch' '(' ASSIGN ')' '{' {CASE} '}'
#[unsafe(export_name = "_ZN9asCParser11ParseSwitchEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_switch(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_SWITCH);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_SWITCH as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"switch"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_OPEN_PARANTHESIS as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"("));
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_assignment(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLOSE_PARANTHESIS as i32)) {
            {
                let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_5.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c")"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_6.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_START_STATEMENT_BLOCK as i32)) {
            {
                let mut tmp_7 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_7.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"{"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_8 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_8.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        'cycle_1: while (!(*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>())) {
            self::as_c_parser_get_token(this, t);
            if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT_BLOCK as i32)) {
                break 'cycle_1;
            }
            self::as_c_parser_rewind_to(this, t);
            if (((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CASE as i32))
                && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_DEFAULT as i32)))
            {
                let mut tokens_storage = std::pin::pin!(Storage::<16>::new(None));
                let tokens = tokens_storage.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(0).cast::<Ptr>() = c_text(c"case");
                        *dst.add(8).cast::<Ptr>() = c_text(c"default");
                    };
                });
                {
                    let mut tmp_9 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_9.create(|dst| {
                            self::as_c_parser_expected_one_of_2(dst, this, tokens, 2i32);
                        }),
                        t,
                    );
                }
                {
                    let mut tmp_10 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_parser_error(
                        this,
                        tmp_10.create(|dst| {
                            self::as_c_parser_instead_found(dst, this, t);
                        }),
                        t,
                    );
                }
                return node;
            }
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_case(this),
            );
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
        }
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT_BLOCK as i32)) {
            {
                let mut tmp_11 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_11.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"}"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_12 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_12.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        node
    }
}

// asCParser::ParseCase
#[unsafe(export_name = "_ZN9asCParser9ParseCaseEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_case(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_CASE);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if (((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CASE as i32))
            && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_DEFAULT as i32)))
        {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_tokens(
                            dst,
                            this,
                            c_text(c"case"),
                            c_text(c"default"),
                        );
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CASE as i32)) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_expression(this),
            );
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_COLON as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c":"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        // Parse statements until we find either of }, case, default, and break
        self::as_c_parser_get_token(this, t);
        self::as_c_parser_rewind_to(this, t);
        while (((((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CASE as i32))
            && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_DEFAULT as i32)))
            && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT_BLOCK as i32)))
            && ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_BREAK as i32)))
        {
            if self::as_c_parser_is_var_decl(this) {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_declaration(this, false, false),
                );
            } else {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    node,
                    self::as_c_parser_parse_statement(this),
                );
            }
            if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                return node;
            }
            self::as_c_parser_get_token(this, t);
            self::as_c_parser_rewind_to(this, t);
        }
        // If the case was ended with a break statement, add it to the node
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_BREAK as i32)) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_break(this),
            );
        }
        node
    }
}

// asCParser::ParseIf

// BNF: IF ::= 'if' '(' ASSIGN ')' STATEMENT ['else' STATEMENT]
#[unsafe(export_name = "_ZN9asCParser7ParseIfEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_if(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_IF);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_IF as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"if"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_OPEN_PARANTHESIS as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"("));
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_assignment(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLOSE_PARANTHESIS as i32)) {
            {
                let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_5.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c")"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_6.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_statement(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_ELSE as i32)) {
            // No else statement return already
            self::as_c_parser_rewind_to(this, t);
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_statement(this),
        );
        node
    }
}

// asCParser::ParseFor

// BNF: FOR ::= 'for' '(' (VAR | EXPRSTAT) EXPRSTAT [ASSIGN {',' ASSIGN}] ')' STATEMENT
#[unsafe(export_name = "_ZN9asCParser8ParseForEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_for(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_FOR);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_FOR as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"for"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_OPEN_PARANTHESIS as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"("));
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        if self::as_c_parser_is_var_decl(this) {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_declaration(this, false, false),
            );
        } else {
            super::as_scriptnode::as_c_script_node_add_child_last(
                node,
                self::as_c_parser_parse_expression_statement(this),
            );
        }
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_expression_statement(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLOSE_PARANTHESIS as i32)) {
            self::as_c_parser_rewind_to(this, t);
            // Parse N increment statements separated by ,
            'cycle_1: loop {
                'body_1: {
                    let mut n: Ptr = self::as_c_parser_create_node(this, SN_EXPRESSION_STATEMENT);
                    if n.is_null() {
                        return null_mut::<u8>();
                    }
                    super::as_scriptnode::as_c_script_node_add_child_last(node, n);
                    super::as_scriptnode::as_c_script_node_add_child_last(
                        n,
                        self::as_c_parser_parse_assignment(this),
                    );
                    if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
                        return node;
                    }
                    self::as_c_parser_get_token(this, t);
                    if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_LIST_SEPARATOR as i32)) {
                        break 'body_1;
                    } else {
                        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_CLOSE_PARANTHESIS as i32))
                        {
                            break 'cycle_1;
                        } else {
                            let mut tokens_storage = std::pin::pin!(Storage::<16>::new(None));
                            let tokens = tokens_storage.create(|dst| {
                                {
                                    zero_bytes(dst, 16);
                                    *dst.add(0).cast::<Ptr>() = c_text(c",");
                                    *dst.add(8).cast::<Ptr>() = c_text(c")");
                                };
                            });
                            {
                                let mut tmp_5 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_error(
                                    this,
                                    tmp_5.create(|dst| {
                                        self::as_c_parser_expected_one_of_2(
                                            dst, this, tokens, 2i32,
                                        );
                                    }),
                                    t,
                                );
                            }
                            {
                                let mut tmp_6 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_parser_error(
                                    this,
                                    tmp_6.create(|dst| {
                                        self::as_c_parser_instead_found(dst, this, t);
                                    }),
                                    t,
                                );
                            }
                            return node;
                        }
                    }
                }
            }
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_statement(this),
        );
        node
    }
}

// asCParser::ParseWhile

// BNF: WHILE ::= 'while' '(' ASSIGN ')' STATEMENT
#[unsafe(export_name = "_ZN9asCParser10ParseWhileEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_while(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_WHILE);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_WHILE as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"while"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_OPEN_PARANTHESIS as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"("));
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_assignment(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLOSE_PARANTHESIS as i32)) {
            {
                let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_5.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c")"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_6.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_statement(this),
        );
        node
    }
}

// asCParser::ParseDoWhile
#[unsafe(export_name = "_ZN9asCParser12ParseDoWhileEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_do_while(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_DO_WHILE);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_DO as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"do"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_statement(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_WHILE as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"while"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_OPEN_PARANTHESIS as i32)) {
            {
                let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_5.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"("));
                    }),
                    t,
                );
            }
            {
                let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_6.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_assignment(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CLOSE_PARANTHESIS as i32)) {
            {
                let mut tmp_7 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_7.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c")"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_8 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_8.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT as i32)) {
            {
                let mut tmp_9 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_9.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c";"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_10 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_10.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseReturn
#[unsafe(export_name = "_ZN9asCParser11ParseReturnEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_return(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_RETURN);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_RETURN as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"return"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_END_STATEMENT as i32)) {
            super::as_scriptnode::as_c_script_node_update_source_pos(
                node,
                *t.add(S_TOKEN_POS).cast::<u64>(),
                *t.add(S_TOKEN_LENGTH).cast::<u64>(),
            );
            return node;
        }
        self::as_c_parser_rewind_to(this, t);
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_assignment(this),
        );
        if (*this.add(AS_C_PARSER_IS_SYNTAX_ERROR).cast::<bool>()) {
            return node;
        }
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c";"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseBreak
#[unsafe(export_name = "_ZN9asCParser10ParseBreakEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_break(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_BREAK);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_BREAK as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"break"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c";"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseContinue
#[unsafe(export_name = "_ZN9asCParser13ParseContinueEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_continue(this: Ptr) -> Ptr {
    unsafe {
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_CONTINUE);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut t_storage = std::pin::pin!(Storage::<24>::new(None));
        let t = t_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_CONTINUE as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c"continue"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_parser_get_token(this, t);
        if ((*t.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT as i32)) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(dst, this, c_text(c";"));
                    }),
                    t,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, t);
                    }),
                    t,
                );
            }
        }
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *t.add(S_TOKEN_POS).cast::<u64>(),
            *t.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        node
    }
}

// asCParser::ParseTypedef
#[unsafe(export_name = "_ZN9asCParser12ParseTypedefEv")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_typedef(this: Ptr) -> Ptr {
    unsafe {
        // Create the typedef node
        let mut node: Ptr = self::as_c_parser_create_node(this, SN_TYPEDEF);
        if node.is_null() {
            return null_mut::<u8>();
        }
        let mut token_storage = std::pin::pin!(Storage::<24>::new(None));
        let token = token_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        self::as_c_parser_get_token(this, token);
        if ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_TYPEDEF as i32)) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(TT_TYPEDEF as i32),
                        );
                    }),
                    token,
                );
            }
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_2.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, token);
                    }),
                    token,
                );
            }
            return node;
        }
        super::as_scriptnode::as_c_script_node_set_token(node, token);
        super::as_scriptnode::as_c_script_node_update_source_pos(
            node,
            *token.add(S_TOKEN_POS).cast::<u64>(),
            *token.add(S_TOKEN_LENGTH).cast::<u64>(),
        );
        // Parse the base type
        self::as_c_parser_get_token(this, token);
        self::as_c_parser_rewind_to(this, token);
        // Make sure it is a primitive type (except ttVoid)
        if (!(self::as_c_parser_is_real_type(
            this,
            (*token.add(S_TOKEN_TYPE).cast::<u32>() as i32),
        )) || ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32) == (TT_VOID as i32)))
        {
            let mut str_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value = str_value_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_name(
                str_value,
                c_text(c"Unexpected token '%s'"),
                ffi::as_c_tokenizer_get_definition(*token.add(S_TOKEN_TYPE).cast::<u32>() as i32),
            );
            self::as_c_parser_error(this, str_value, token);
            return node;
        }
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_real_type(this),
        );
        super::as_scriptnode::as_c_script_node_add_child_last(
            node,
            self::as_c_parser_parse_identifier(this),
        );
        // Check for the end of the typedef
        self::as_c_parser_get_token(this, token);
        if ((*token.add(S_TOKEN_TYPE).cast::<u32>() as i32) != (TT_END_STATEMENT as i32)) {
            self::as_c_parser_rewind_to(this, token);
            {
                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_3.create(|dst| {
                        self::as_c_parser_expected_token(
                            dst,
                            this,
                            ffi::as_c_tokenizer_get_definition(
                                (*token.add(S_TOKEN_TYPE).cast::<u32>() as i32),
                            ),
                        );
                    }),
                    token,
                );
            }
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_parser_error(
                    this,
                    tmp_4.create(|dst| {
                        self::as_c_parser_instead_found(dst, this, token);
                    }),
                    token,
                );
            }
        }
        node
    }
}

// asCParser::ParseMethodOverrideBehaviors
#[unsafe(export_name = "_ZN9asCParser28ParseMethodOverrideBehaviorsEP13asCScriptNode")]
pub(crate) unsafe extern "C" fn as_c_parser_parse_method_override_behaviors(
    this: Ptr,
    mut func_node: Ptr,
) {
    unsafe {
        let mut t1_storage = std::pin::pin!(Storage::<24>::new(None));
        let t1 = t1_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        'cycle_1: loop {
            self::as_c_parser_get_token(this, t1);
            self::as_c_parser_rewind_to(this, t1);
            if (self::as_c_parser_identifier_is(this, t1, c_text(c"final"))
                || self::as_c_parser_identifier_is(this, t1, c_text(c"override")))
            {
                super::as_scriptnode::as_c_script_node_add_child_last(
                    func_node,
                    self::as_c_parser_parse_identifier(this),
                );
            } else {
                break 'cycle_1;
            }
        }
    }
}

// asCParser member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN9asCParserC1EP10asCBuilder")]
pub(super) unsafe extern "C" fn construct_as_c_parser(this: Ptr, source: Ptr) {
    unsafe {
        super::as_string::init(this.add(40));
        initialize_as_c_parser_as_c_parser(this, source);
    }
}
#[unsafe(export_name = "_ZN9asCParserC2EP10asCBuilder")]
unsafe extern "C" fn base_construct_as_c_parser(this: Ptr, source: Ptr) {
    unsafe { construct_as_c_parser(this, source) }
}

// asCParser member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN9asCParserD1Ev")]
pub(super) unsafe extern "C" fn dispose_as_c_parser(this: Ptr) {
    unsafe {
        destroy_as_c_parser_as_c_parser(this);
        super::as_string::destroy(this.add(40));
    }
}
#[unsafe(export_name = "_ZN9asCParserD2Ev")]
unsafe extern "C" fn base_dispose_as_c_parser(this: Ptr) {
    unsafe { dispose_as_c_parser(this) }
}
