//! Altered Rust implementation of AngelScript 2.32 as_builder.cpp.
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
const S_GLOBAL_VARIABLE_DESCRIPTION_NS: usize = 80;
const S_GLOBAL_VARIABLE_DESCRIPTION_NAME: usize = 24;
const S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE: usize = 56;
const AS_C_BUILDER_ENGINE: usize = 16;
const AS_C_BUILDER_MODULE: usize = 24;
const AS_C_BUILDER_SILENT: usize = 8;
const AS_C_BUILDER_FUNCTIONS: usize = 64;
const S_FUNCTION_DESCRIPTION_NODE: usize = 8;
const AS_C_BUILDER_GLOB_VARIABLES: usize = 96;
const S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE: usize = 8;
const S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE: usize = 16;
const AS_C_BUILDER_SCRIPTS: usize = 32;
const AS_C_BUILDER_CLASS_DECLARATIONS: usize = 248;
const S_CLASS_DECLARATION_NODE: usize = 8;
const AS_C_BUILDER_INTERFACE_DECLARATIONS: usize = 280;
const AS_C_BUILDER_NAMED_TYPE_DECLARATIONS: usize = 312;
const AS_C_BUILDER_FUNC_DEFS: usize = 344;
const S_FUNC_DEF_NODE: usize = 8;
const AS_C_BUILDER_MIXIN_CLASSES: usize = 376;
const S_MIXIN_CLASS_NODE: usize = 8;
const AS_C_BUILDER_NUM_ERRORS: usize = 0;
const AS_C_BUILDER_NUM_WARNINGS: usize = 4;
const AS_C_SCRIPT_ENGINE_PRE_MESSAGE: usize = 5184;
const PRE_MESSAGE_T_IS_SET: usize = 0;
const AS_C_BUILDER_HAS_CACHED_KNOWN_TYPES: usize = 408;
const AS_C_BUILDER_KNOWN_TYPES: usize = 416;
const AS_C_SCRIPT_CODE_LINE_OFFSET: usize = 48;
const AS_C_SCRIPT_CODE_IDX: usize = 44;
const AS_C_SCRIPT_ENGINE_MSG_CALLBACK: usize = 5040;
const AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC: usize = 5048;
const AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ: usize = 5176;
const AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES: usize = 1736;
const AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS: usize = 1928;
const AS_C_OBJECT_TYPE_BEH: usize = 320;
const AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK: usize = 36;
const AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF: usize = 336;
const AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES: usize = 448;
const AS_C_SCRIPT_ENGINE_NAME_SPACES: usize = 5256;
const AS_C_TYPE_INFO_NAME: usize = 8;
const AS_C_TYPE_INFO_SCRIPT_SECTION_IDX: usize = 56;
const AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES: usize = 4336;
const AS_C_TYPE_INFO_DECLARED_AT: usize = 60;
const AS_C_TYPE_INFO_FLAGS: usize = 48;
const AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES: usize = 2176;
const AS_C_SCRIPT_ENGINE_EP: usize = 5592;
const COMPILER_WARNINGS: usize = 36;
const AS_C_SCRIPT_NODE_FIRST_CHILD: usize = 48;
const AS_C_SCRIPT_NODE_LAST_CHILD: usize = 56;
const AS_C_SCRIPT_NODE_NODE_TYPE: usize = 0;
const AS_C_MODULE_DEFAULT_NAMESPACE: usize = 88;
const S_FUNCTION_DESCRIPTION_FUNC_ID: usize = 80;
const S_FUNCTION_DESCRIPTION_SCRIPT: usize = 0;
const AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES: usize = 152;
const AS_C_MODULE_GLOBAL_FUNCTIONS: usize = 128;
const AS_C_MODULE_SCRIPT_FUNCTIONS: usize = 96;
const AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS: usize = 216;
const AS_C_SCRIPT_FUNCTION_OBJECT_TYPE: usize = 256;
const AS_C_SCRIPT_FUNCTION_NAME: usize = 72;
const AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES: usize = 120;
const AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS: usize = 184;
const AS_C_SCRIPT_FUNCTION_RETURN_TYPE: usize = 96;
const AS_C_SCRIPT_FUNCTION_ID: usize = 268;
const AS_C_SCRIPT_FUNCTION_SCRIPT_DATA: usize = 320;
const SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX: usize = 224;
const AS_C_SCRIPT_NODE_TOKEN_POS: usize = 8;
const SCRIPT_FUNCTION_DATA_DECLARED_AT: usize = 228;
const AS_C_SCRIPT_FUNCTION_NAME_SPACE: usize = 280;
const S_FUNCTION_DESCRIPTION_NAME: usize = 16;
const S_FUNCTION_DESCRIPTION_PARAM_NAMES: usize = 48;
const S_FUNCTION_DESCRIPTION_IS_EXISTING_SHARED: usize = 84;
const AS_C_SCRIPT_NODE_NEXT: usize = 32;
const S_CLASS_DECLARATION_SCRIPT: usize = 0;
const S_CLASS_DECLARATION_TYPE_INFO: usize = 48;
const S_CLASS_DECLARATION_IS_EXISTING_SHARED: usize = 56;
const AS_S_TYPE_BEHAVIOUR_CONSTRUCT: usize = 12;
const AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS: usize = 136;
const AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS: usize = 96;
const ALWAYS_IMPL_DEFAULT_CONSTRUCT: usize = 35;
const AS_S_TYPE_BEHAVIOUR_FACTORY: usize = 0;
const AS_S_TYPE_BEHAVIOUR_FACTORIES: usize = 64;
const AS_S_TYPE_BEHAVIOUR_COPY: usize = 24;
const AS_C_SCRIPT_CODE_CODE: usize = 24;
const AS_C_SCRIPT_NODE_TOKEN_LENGTH: usize = 16;
const AS_S_NAME_SPACE_NAME: usize = 0;
const AS_C_SCRIPT_CODE_NAME: usize = 0;
const S_FUNCTION_DESCRIPTION_OBJ_TYPE: usize = 40;
const AS_C_SCRIPT_NODE_TOKEN_TYPE: usize = 4;
const AS_C_TYPE_INFO_NAME_SPACE: usize = 32;
const AS_C_OBJECT_TYPE_PROPERTIES: usize = 120;
const AS_C_OBJECT_PROPERTY_NAME: usize = 0;
const AS_C_MODULE_ACCESS_MASK: usize = 80;
const AS_C_OBJECT_PROPERTY_ACCESS_MASK: usize = 52;
const AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS: usize = 1208;
const S_GLOBAL_VARIABLE_DESCRIPTION_IS_ENUM_VALUE: usize = 94;
const S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY: usize = 48;
const AS_C_MODULE_SCRIPT_GLOBALS: usize = 344;
const S_GLOBAL_VARIABLE_DESCRIPTION_IS_COMPILED: usize = 92;
const S_GLOBAL_VARIABLE_DESCRIPTION_IS_PURE_CONSTANT: usize = 93;
const S_GLOBAL_VARIABLE_DESCRIPTION_CONSTANT_VALUE: usize = 96;
const AS_C_GLOBAL_PROPERTY_ACCESS_MASK: usize = 104;
const AS_C_SCRIPT_FUNCTION_FUNC_TYPE: usize = 272;
const AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS: usize = 288;
const AS_C_OBJECT_TYPE_METHODS: usize = 152;
const S_CLASS_DECLARATION_NAME: usize = 16;
const S_FUNC_DEF_NAME: usize = 16;
const AS_C_MODULE_FUNC_DEFS: usize = 600;
const S_FUNC_DEF_IDX: usize = 40;
const S_MIXIN_CLASS_NAME: usize = 16;
const S_MIXIN_CLASS_NS: usize = 40;
const S_FUNC_DEF_SCRIPT: usize = 0;
const AS_C_FUNCDEF_TYPE_FUNCDEF: usize = 120;
const AS_C_FUNCDEF_TYPE_PARENT_CLASS: usize = 128;
const AS_C_SCRIPT_ENGINE_FUNC_DEFS: usize = 4304;
const AS_C_MODULE_EXTERNAL_TYPES: usize = 632;
const AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE: usize = 288;
const DISALLOW_GLOBAL_VARS: usize = 34;
const S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT: usize = 0;
const S_GLOBAL_VARIABLE_DESCRIPTION_INDEX: usize = 88;
const S_MIXIN_CLASS_SCRIPT: usize = 0;
const AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES: usize = 4240;
const AS_C_MODULE_CLASS_TYPES: usize = 504;
const AS_C_TYPE_INFO_SIZE: usize = 40;
const AS_C_TYPE_INFO_MODULE: usize = 72;
const AS_S_TYPE_BEHAVIOUR_ADDREF: usize = 28;
const AS_S_TYPE_BEHAVIOUR_RELEASE: usize = 32;
const AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES: usize = 52;
const AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG: usize = 48;
const AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT: usize = 40;
const AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES: usize = 56;
const AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG: usize = 44;
const AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG: usize = 60;
const SCRIPT_FUNCTION_DATA_BYTE_CODE: usize = 0;
const AS_S_ENUM_VALUE_NAME: usize = 0;
const AS_S_ENUM_VALUE_VALUE: usize = 24;
const AS_C_ENUM_TYPE_ENUM_VALUES: usize = 120;
const AS_C_SCRIPT_NODE_PREV: usize = 40;
const AS_C_OBJECT_TYPE_INTERFACES: usize = 184;
const AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX: usize = 332;
const AS_C_OBJECT_TYPE_DERIVED_FROM: usize = 248;
const S_CLASS_DECLARATION_VALID_STATE: usize = 40;
const AS_C_OBJECT_PROPERTY_TYPE: usize = 24;
const AS_C_OBJECT_PROPERTY_IS_PRIVATE: usize = 61;
const AS_C_OBJECT_PROPERTY_IS_PROTECTED: usize = 62;
const AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE: usize = 256;
const AS_C_OBJECT_TYPE_INTERFACE_VFT_OFFSETS: usize = 216;
const AS_C_SCRIPT_FUNCTION_SIGNATURE_ID: usize = 264;
const AS_C_SCRIPT_FUNCTION_TRAITS: usize = 248;
const S_CLASS_DECLARATION_PROP_INITS: usize = 64;
const AS_C_MODULE_ENUM_TYPES: usize = 536;
const AS_C_GLOBAL_PROPERTY_NAME: usize = 0;
const AS_C_GLOBAL_PROPERTY_NAME_SPACE: usize = 56;
const AS_C_GLOBAL_PROPERTY_TYPE: usize = 24;
const AS_C_GLOBAL_PROPERTY_ID: usize = 48;
const AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE: usize = 120;
const AS_C_MODULE_TYPE_DEFS: usize = 568;
const DISALLOW_VALUE_ASSIGN_FOR_REF_TYPE: usize = 40;
const AS_C_MODULE_EXTERNAL_FUNCTIONS: usize = 664;
const AS_S_TYPE_BEHAVIOUR_DESTRUCT: usize = 20;
const PROPERTY_ACCESSOR_MODE: usize = 28;
const AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS: usize = 2024;
const S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE: usize = 0;
const AS_C_MODULE_BIND_INFORMATIONS: usize = 280;
const AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS: usize = 1360;
const AS_C_SCRIPT_FUNCTION_ACCESS_MASK: usize = 276;
const PRE_MESSAGE_T_C: usize = 60;
const PRE_MESSAGE_T_R: usize = 56;
const PRE_MESSAGE_T_MESSAGE: usize = 8;
const PRE_MESSAGE_T_SCRIPTNAME: usize = 32;
const AS_C_TYPE_INFO_ACCESS_MASK: usize = 52;
const ALLOW_UNSAFE_REFERENCES: usize = 0;
const AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES: usize = 1616;
const AS_S_MAP_NODE_KEY: usize = 32;
const AS_S_NAME_SPACE_NAME_PAIR_NAME: usize = 8;
const AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS: usize = 1512;
const AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS: usize = 1176;
const AS_OUT_OF_MEMORY: i32 = -27i32;
const AS_CALL_THISCALL: u32 = 3u32;
const AS_OBJ_GC: u32 = 4u32;
const AS_ERROR: i32 = -1i32;
const AS_SUCCESS: i32 = 0i32;
const SN_DECLARATION: u32 = 8u32;
const AS_INVALID_DECLARATION: i32 = -10i32;
const SN_FUNCTION: u32 = 2u32;
const AS_COMP_ADD_TO_MODULE: u32 = 1u32;
const AS_FUNC_SCRIPT: i32 = 1i32;
const SN_IDENTIFIER: u32 = 5u32;
const SN_VIRTUAL_PROPERTY: u32 = 39u32;
const SN_NAMESPACE: u32 = 40u32;
const SN_CLASS: u32 = 31u32;
const SN_INTERFACE: u32 = 33u32;
const SN_ENUM: u32 = 34u32;
const SN_TYPEDEF: u32 = 35u32;
const SN_FUNC_DEF: u32 = 38u32;
const SN_MIXIN: u32 = 41u32;
const SN_IMPORT: u32 = 30u32;
const SN_STATEMENT_BLOCK: u32 = 7u32;
const AS_INVALID_TYPE: i32 = -12i32;
const AS_INVALID_OBJECT: i32 = -11i32;
const TT_AMP: u32 = 46u32;
const AS_NAME_TAKEN: i32 = -9i32;
const AS_FUNC_FUNCDEF: i32 = 4i32;
const AS_OBJ_REF: u32 = 1u32;
const SN_EXPRESSION: u32 = 14u32;
const TT_VOID: u32 = 80u32;
const TT_QUESTION: u32 = 59u32;
const SN_UNDEFINED: u32 = 0u32;
const TT_CONST: u32 = 90u32;
const SN_LIST_PATTERN: u32 = 42u32;
const AS_TRAIT_SHARED: u32 = 128u32;
const AS_TRAIT_EXTERNAL: u32 = 256u32;
const SN_ASSIGNMENT: u32 = 26u32;
const SN_ARG_LIST: u32 = 18u32;
const SN_INIT_LIST: u32 = 32u32;
const TT_IDENTIFIER: u32 = 5u32;
const TT_END_STATEMENT: u32 = 38u32;
const AS_OBJ_SCRIPT_OBJECT: u32 = 2097152u32;
const AS_OBJ_SHARED: u32 = 4194304u32;
const AS_OBJ_NOINHERIT: u32 = 8388608u32;
const AS_OBJ_ABSTRACT: u32 = 536870912u32;
const TT_HANDLE: u32 = 20u32;
const AS_OBJ_IMPLICIT_HANDLE: u32 = 1048576u32;
const TT_INT: u32 = 68u32;
const AS_FUNC_DUMMY: i32 = -1i32;
const AS_FUNC_VIRTUAL: i32 = 3i32;
const TT_PRIVATE: u32 = 104u32;
const TT_PROTECTED: u32 = 105u32;
const AS_OBJ_ENUM: u32 = 67108864u32;
const AS_OBJ_TYPEDEF: u32 = 268435456u32;
const AS_TRAIT_PRIVATE: u32 = 8u32;
const AS_TRAIT_PROTECTED: u32 = 16u32;
const AS_TRAIT_CONSTRUCTOR: u32 = 1u32;
const AS_TRAIT_DESTRUCTOR: u32 = 2u32;
const SN_DATA_TYPE: u32 = 4u32;
const TT_BIT_NOT: u32 = 48u32;
const AS_OBJ_SCOPED: u32 = 32u32;
const AS_TRAIT_CONST: u32 = 4u32;
const AS_TRAIT_FINAL: u32 = 32u32;
const AS_TRAIT_OVERRIDE: u32 = 64u32;
const AS_TC_COMMENT: u32 = 4u32;
const AS_TC_WHITESPACE: u32 = 5u32;
const AS_TM_INREF: u32 = 1u32;
const AS_TM_NONE: u32 = 0u32;
const AS_MSGTYPE_INFORMATION: u32 = 2u32;
const AS_MSGTYPE_ERROR: u32 = 0u32;
const AS_MSGTYPE_WARNING: u32 = 1u32;
const SN_SCOPE: u32 = 44u32;
const TT_SCOPE: u32 = 36u32;
const AS_OBJ_TEMPLATE: u32 = 64u32;
const TT_AUTO: u32 = 108u32;
const TT_OPEN_BRACKET: u32 = 44u32;
const TT_IN: u32 = 96u32;
const TT_OUT: u32 = 97u32;
const AS_TM_OUTREF: u32 = 2u32;
const TT_IN_OUT: u32 = 98u32;
const AS_TM_INOUTREF: u32 = 3u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const TT_PLUS: u32 = 14u32;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {
        #[link_name = "_ZN17asCScriptFunctionC1EP15asCScriptEngineP9asCModule11asEFuncType"]
        pub(super) fn init_as_c_script_function(object: Ptr, a0: Ptr, a1: Ptr, a2: i32);
        #[link_name = "_ZN13asCObjectTypeC1EP15asCScriptEngine"]
        pub(super) fn init_as_c_object_type(object: Ptr, a0: Ptr);
    }
}
// asCSymbolTable<sGlobalVariableDescription>::GetKey

// asCSymbolTable template specializations for sGlobalVariableDescription entries
#[unsafe(export_name = "_ZNK14asCSymbolTableI26sGlobalVariableDescriptionE6GetKeyEPKS0_R20asSNameSpaceNamePair")]
unsafe extern "C" fn as_c_symbol_table_get_key(this: Ptr, mut entry: Ptr, mut key_value: Ptr) {
    unsafe {
        let mut ns: Ptr = *entry.add(S_GLOBAL_VARIABLE_DESCRIPTION_NS).cast::<Ptr>();
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::copy(dst, entry.add(S_GLOBAL_VARIABLE_DESCRIPTION_NAME));
        });
        {
            let mut tmp = std::pin::pin!(Storage::<32>::new(Some(super::map::Qualified::destroy)));
            super::map::Qualified::assign(
                key_value,
                tmp.create(|dst| {
                    super::map::Qualified::init_pair(dst, ns, name);
                }),
            );
        }
    }
}

// asCBuilder::asCBuilder
unsafe extern "C" fn initialize_as_c_builder_as_c_builder(
    this: Ptr,
    mut engine: Ptr,
    mut module: Ptr,
) {
    unsafe {
        *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>() = engine;
        *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>() = module;
        *this.add(AS_C_BUILDER_SILENT).cast::<bool>() = false;
    }
}

// asCBuilder::~asCBuilder
unsafe extern "C" fn destroy_as_c_builder_as_c_builder(this: Ptr) {
    unsafe {
        let mut n: u32 = 0u32;
        // Free all functions
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_FUNCTIONS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n))
                        .cast::<Ptr>())
                    .is_null())
                    {
                        if (!(*((*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n))
                            .cast::<Ptr>())
                        .add(S_FUNCTION_DESCRIPTION_NODE))
                        .cast::<Ptr>())
                        .is_null())
                        {
                            super::as_scriptnode::as_c_script_node_destroy(
                                *((*(array::Array::<Ptr>::at(
                                    this.add(AS_C_BUILDER_FUNCTIONS),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(S_FUNCTION_DESCRIPTION_NODE))
                                .cast::<Ptr>(),
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            );
                        }
                        {
                            let mut tmp: Ptr =
                                *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n))
                                    .cast::<Ptr>();
                            super::records::drop_function(
                                *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n))
                                    .cast::<Ptr>(),
                            );
                            as_memory::release(tmp);
                        }
                    }
                    *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n)).cast::<Ptr>() =
                        null_mut::<u8>();
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Free all global variables
        let mut it_storage = std::pin::pin!(Storage::<16>::new(None));
        let it = it_storage.create(|dst| {
            super::symbols::list(dst, this.add(AS_C_BUILDER_GLOB_VARIABLES));
        });
        while super::symbols::valid(it) {
            if (!(*super::symbols::current(it)
                .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                .cast::<Ptr>())
            .is_null())
            {
                super::as_scriptnode::as_c_script_node_destroy(
                    *super::symbols::current(it)
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                        .cast::<Ptr>(),
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                );
            }
            if (!(*super::symbols::current(it)
                .add(S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE)
                .cast::<Ptr>())
            .is_null())
            {
                super::as_scriptnode::as_c_script_node_destroy(
                    *super::symbols::current(it)
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE)
                        .cast::<Ptr>(),
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                );
            }
            {
                let mut tmp_2: Ptr = super::symbols::current(it);
                super::records::drop_typed::<24, 56>(super::symbols::current(it));
                as_memory::release(tmp_2);
            }
            super::symbols::next(it, 0i32);
        }
        super::symbols::clear(this.add(AS_C_BUILDER_GLOB_VARIABLES));
        // Free all the loaded files
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_SCRIPTS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), n))
                        .cast::<Ptr>())
                    .is_null())
                    {
                        let mut tmp_3: Ptr =
                            *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), n))
                                .cast::<Ptr>();
                        super::as_scriptcode::dispose_as_c_script_code(
                            *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), n))
                                .cast::<Ptr>(),
                        );
                        as_memory::release(tmp_3);
                    }
                    *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), n)).cast::<Ptr>() =
                        null_mut::<u8>();
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Free all class declarations
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_CLASS_DECLARATIONS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_CLASS_DECLARATIONS), n))
                        .cast::<Ptr>())
                    .is_null())
                    {
                        if (!(*((*(array::Array::<Ptr>::at(
                            this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(S_CLASS_DECLARATION_NODE))
                        .cast::<Ptr>())
                        .is_null())
                        {
                            super::as_scriptnode::as_c_script_node_destroy(
                                *((*(array::Array::<Ptr>::at(
                                    this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(S_CLASS_DECLARATION_NODE))
                                .cast::<Ptr>(),
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            );
                        }
                        {
                            let mut tmp_4: Ptr = *(array::Array::<Ptr>::at(
                                this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                                n,
                            ))
                            .cast::<Ptr>();
                            super::records::drop_class(
                                *(array::Array::<Ptr>::at(
                                    this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                                    n,
                                ))
                                .cast::<Ptr>(),
                            );
                            as_memory::release(tmp_4);
                        }
                        *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_CLASS_DECLARATIONS), n))
                            .cast::<Ptr>() = null_mut::<u8>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(
                        this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                        n,
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        if (!(*((*(array::Array::<Ptr>::at(
                            this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(S_CLASS_DECLARATION_NODE))
                        .cast::<Ptr>())
                        .is_null())
                        {
                            super::as_scriptnode::as_c_script_node_destroy(
                                *((*(array::Array::<Ptr>::at(
                                    this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(S_CLASS_DECLARATION_NODE))
                                .cast::<Ptr>(),
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            );
                        }
                        {
                            let mut tmp_5: Ptr = *(array::Array::<Ptr>::at(
                                this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                                n,
                            ))
                            .cast::<Ptr>();
                            super::records::drop_class(
                                *(array::Array::<Ptr>::at(
                                    this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                                    n,
                                ))
                                .cast::<Ptr>(),
                            );
                            as_memory::release(tmp_5);
                        }
                        *(array::Array::<Ptr>::at(
                            this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                            n,
                        ))
                        .cast::<Ptr>() = null_mut::<u8>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_NAMED_TYPE_DECLARATIONS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(
                        this.add(AS_C_BUILDER_NAMED_TYPE_DECLARATIONS),
                        n,
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        if (!(*((*(array::Array::<Ptr>::at(
                            this.add(AS_C_BUILDER_NAMED_TYPE_DECLARATIONS),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(S_CLASS_DECLARATION_NODE))
                        .cast::<Ptr>())
                        .is_null())
                        {
                            super::as_scriptnode::as_c_script_node_destroy(
                                *((*(array::Array::<Ptr>::at(
                                    this.add(AS_C_BUILDER_NAMED_TYPE_DECLARATIONS),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(S_CLASS_DECLARATION_NODE))
                                .cast::<Ptr>(),
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            );
                        }
                        {
                            let mut tmp_6: Ptr = *(array::Array::<Ptr>::at(
                                this.add(AS_C_BUILDER_NAMED_TYPE_DECLARATIONS),
                                n,
                            ))
                            .cast::<Ptr>();
                            super::records::drop_class(
                                *(array::Array::<Ptr>::at(
                                    this.add(AS_C_BUILDER_NAMED_TYPE_DECLARATIONS),
                                    n,
                                ))
                                .cast::<Ptr>(),
                            );
                            as_memory::release(tmp_6);
                        }
                        *(array::Array::<Ptr>::at(
                            this.add(AS_C_BUILDER_NAMED_TYPE_DECLARATIONS),
                            n,
                        ))
                        .cast::<Ptr>() = null_mut::<u8>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_FUNC_DEFS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNC_DEFS), n))
                        .cast::<Ptr>())
                    .is_null())
                    {
                        if (!(*((*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNC_DEFS), n))
                            .cast::<Ptr>())
                        .add(S_FUNC_DEF_NODE))
                        .cast::<Ptr>())
                        .is_null())
                        {
                            super::as_scriptnode::as_c_script_node_destroy(
                                *((*(array::Array::<Ptr>::at(
                                    this.add(AS_C_BUILDER_FUNC_DEFS),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(S_FUNC_DEF_NODE))
                                .cast::<Ptr>(),
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            );
                        }
                        {
                            let mut tmp_7: Ptr =
                                *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNC_DEFS), n))
                                    .cast::<Ptr>();
                            super::records::drop_name::<16>(
                                *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNC_DEFS), n))
                                    .cast::<Ptr>(),
                            );
                            as_memory::release(tmp_7);
                        }
                        *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNC_DEFS), n))
                            .cast::<Ptr>() = null_mut::<u8>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_MIXIN_CLASSES))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_MIXIN_CLASSES), n))
                        .cast::<Ptr>())
                    .is_null())
                    {
                        if (!(*((*(array::Array::<Ptr>::at(
                            this.add(AS_C_BUILDER_MIXIN_CLASSES),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(S_MIXIN_CLASS_NODE))
                        .cast::<Ptr>())
                        .is_null())
                        {
                            super::as_scriptnode::as_c_script_node_destroy(
                                *((*(array::Array::<Ptr>::at(
                                    this.add(AS_C_BUILDER_MIXIN_CLASSES),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(S_MIXIN_CLASS_NODE))
                                .cast::<Ptr>(),
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            );
                        }
                        {
                            let mut tmp_8: Ptr =
                                *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_MIXIN_CLASSES), n))
                                    .cast::<Ptr>();
                            super::records::drop_name::<16>(
                                *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_MIXIN_CLASSES), n))
                                    .cast::<Ptr>(),
                            );
                            as_memory::release(tmp_8);
                        }
                        *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_MIXIN_CLASSES), n))
                            .cast::<Ptr>() = null_mut::<u8>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// asCBuilder::Reset
#[unsafe(export_name = "_ZN10asCBuilder5ResetEv")]
pub(crate) unsafe extern "C" fn as_c_builder_reset(this: Ptr) {
    unsafe {
        *this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() = 0i32;
        *this.add(AS_C_BUILDER_NUM_WARNINGS).cast::<i32>() = 0i32;
        *(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE))
            .add(PRE_MESSAGE_T_IS_SET))
        .cast::<bool>() = false;
        // Clear the cache of known types
        *this.add(AS_C_BUILDER_HAS_CACHED_KNOWN_TYPES).cast::<bool>() = false;
        super::map::Map::<super::map::Text, bool>::clear(this.add(AS_C_BUILDER_KNOWN_TYPES));
    }
}

// asCBuilder::AddCode
#[unsafe(export_name = "_ZN10asCBuilder7AddCodeEPKcS1_iiib")]
pub(crate) unsafe extern "C" fn as_c_builder_add_code(
    this: Ptr,
    mut name: Ptr,
    mut code: Ptr,
    mut code_length: i32,
    mut line_offset: i32,
    mut section_idx: i32,
    mut make_copy: bool,
) -> i32 {
    unsafe {
        let mut script: Ptr = {
            let placement = as_memory::allocate(88u64);
            super::as_scriptcode::construct_as_c_script_code(placement);
            placement
        };
        if script.is_null() {
            return AS_OUT_OF_MEMORY;
        }
        let mut r: i32 = super::as_scriptcode::as_c_script_code_set_code_2(
            script,
            name,
            code,
            (code_length as u64),
            make_copy,
        );
        if (r < 0i32) {
            {
                let mut tmp: Ptr = script;
                super::as_scriptcode::dispose_as_c_script_code(script);
                as_memory::release(tmp);
            }
            return r;
        }
        *script.add(AS_C_SCRIPT_CODE_LINE_OFFSET).cast::<i32>() = line_offset;
        *script.add(AS_C_SCRIPT_CODE_IDX).cast::<i32>() = section_idx;
        array::Array::<Ptr>::push_last(
            this.add(AS_C_BUILDER_SCRIPTS),
            (&raw mut script).cast::<u8>(),
        );
        0i32
    }
}

// asCBuilder::EvaluateTemplateInstances
#[unsafe(export_name = "_ZN10asCBuilder25EvaluateTemplateInstancesEjb")]
pub(crate) unsafe extern "C" fn as_c_builder_evaluate_template_instances(
    this: Ptr,
    mut start_idx: u32,
    mut keep_silent: bool,
) {
    unsafe {
        // Backup the original message stream
        let mut msg_callback: bool = *((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK))
        .cast::<bool>();
        let mut msg_callback_func_storage =
            std::pin::pin!(Storage::<128>::new(Some(super::callable::dispose)));
        let msg_callback_func = msg_callback_func_storage.create(|dst| {
            super::callable::copy(
                dst,
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC),
            );
        });
        let mut msg_callback_obj: Ptr = *((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ))
        .cast::<Ptr>();
        // Set the new temporary message stream
        let mut out_buffer_storage = std::pin::pin!(Storage::<32>::new(Some(
            super::as_outputbuffer::dispose_as_c_output_buffer
        )));
        let out_buffer = out_buffer_storage.create(|dst| {
            super::array::init_messages(dst);
        });
        if keep_silent {
            {
                let mut tmp = std::pin::pin!(Storage::<40>::new(None));
                super::dispatch::c_script_engine_set_message_callback(
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    tmp.create(|dst| {
                        super::callable::direct_method(
                            dst,
                            super::as_outputbuffer::as_c_output_buffer_callback as Ptr,
                        );
                    }),
                    out_buffer,
                    AS_CALL_THISCALL,
                );
            }
        }
        // Evaluate each of the template instances that have been created since the start of the build
        // TODO: This is not exactly correct, since another thread may have created template instances in parallel
        {
            let mut n: u32 = start_idx;
            while (n < array::get_length(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
            )) {
                {
                    let mut dont_garbage_collect: bool = false;
                    let mut tmpl: Ptr = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                        n,
                    ))
                    .cast::<Ptr>();
                    let mut callback: Ptr = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*tmpl
                            .add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>();
                    if (!callback.is_null()
                        && !(super::as_scriptengine::as_c_script_engine_call_global_function_ret_bool(
                            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            tmpl,
                            (&raw mut dont_garbage_collect).cast::<u8>(),
                            *callback
                                .add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF)
                                .cast::<Ptr>(),
                            callback,
                        )))
                    {
                        let mut sub_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let sub = sub_storage.create(|dst| {
                            super::as_datatype::format_local(
                                dst,
                                array::Array::<array::DataType>::at(
                                    tmpl.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                    (0i32 as u32),
                                ),
                                *(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                                    (0i32 as u32),
                                ))
                                .cast::<Ptr>(),
                            );
                        });
                        {
                            let mut m: u32 = (1i32 as u32);
                            while (m < array::get_length(
                                tmpl.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                            )) {
                                {
                                    super::as_string::append_c(sub, c_text(c","));
                                    {
                                        let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        super::as_string::append_string(
                                            sub,
                                            tmp_2.create(|dst| {
                                                super::as_datatype::format_local(
                                                    dst,
                                                    array::Array::<array::DataType>::at(
                                                        tmpl.add(
                                                            AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES,
                                                        ),
                                                        m,
                                                    ),
                                                    *(array::Array::<Ptr>::at(
                                                        (*this
                                                            .add(AS_C_BUILDER_ENGINE)
                                                            .cast::<Ptr>())
                                                        .add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                                                        (0i32 as u32),
                                                    ))
                                                    .cast::<Ptr>(),
                                                );
                                            }),
                                        );
                                    }
                                }
                                m = m.wrapping_add(1u32);
                            }
                        }
                        let mut str_value_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let str_value = str_value_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        super::as_string::format_names(
                            str_value,
                            c_text(c"Attempting to instantiate invalid template type '%s<%s>'"),
                            super::as_string::address(tmpl.add(AS_C_TYPE_INFO_NAME)),
                            super::as_string::address(sub),
                        );
                        {
                            let mut tmp_3 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_builder_write_error_2(
                                this,
                                tmp_3.create(|dst| {
                                    super::as_string::from_c(
                                        dst,
                                        (if (*tmpl
                                            .add(AS_C_TYPE_INFO_SCRIPT_SECTION_IDX)
                                            .cast::<i32>()
                                            >= 0i32)
                                        {
                                            super::as_string::address(
                                                *(array::Array::<Ptr>::at(
                                                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                                        .add(
                                                            AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES,
                                                        ),
                                                    (*tmpl
                                                        .add(AS_C_TYPE_INFO_SCRIPT_SECTION_IDX)
                                                        .cast::<i32>()
                                                        as u32),
                                                ))
                                                .cast::<Ptr>(),
                                            )
                                        } else {
                                            c_text(c"")
                                        }),
                                    );
                                }),
                                str_value,
                                (*tmpl.add(AS_C_TYPE_INFO_DECLARED_AT).cast::<i32>() & 1048575i32),
                                ((*tmpl.add(AS_C_TYPE_INFO_DECLARED_AT).cast::<i32>())
                                    .wrapping_shr(20i32 as u32)
                                    & 4095i32),
                            );
                        }
                    } else {
                        // If the callback said this template instance won't be garbage collected then remove the flag
                        if dont_garbage_collect {
                            {
                                let place = tmpl.add(AS_C_TYPE_INFO_FLAGS);
                                *place.cast::<u32>() =
                                    (*place.cast::<u32>() & (!(AS_OBJ_GC as i32) as u32));
                            };
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Restore message callback
        if keep_silent {
            *((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK))
            .cast::<bool>() = msg_callback;
            super::callable::assign(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC),
                msg_callback_func,
            );
            *((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ))
            .cast::<Ptr>() = msg_callback_obj;
        }
    }
}

// asCBuilder::Build
#[unsafe(export_name = "_ZN10asCBuilder5BuildEv")]
pub(crate) unsafe extern "C" fn as_c_builder_build(this: Ptr) -> i32 {
    unsafe {
        self::as_c_builder_reset(this);
        // The template callbacks must only be called after the subtypes have a known structure,
        // otherwise the callback may think it is not possible to create the template instance,
        // even though it is.
        // TODO: This flag shouldn't be set globally in the engine, as it would mean that another
        // thread requesting a template instance in parallel to the compilation wouldn't
        // evaluate the template instance.
        *((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES))
        .cast::<bool>() = true;
        let mut num_templ: u32 = array::get_length(
            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
        );
        self::as_c_builder_parse_scripts(this);
        // Compile the types first
        self::as_c_builder_compile_interfaces(this);
        self::as_c_builder_compile_classes(this, num_templ);
        // Evaluate the template instances one last time, this time with error messages, as we know
        // all classes have been fully built and it is known which ones will need garbage collection.
        self::as_c_builder_evaluate_template_instances(this, num_templ, false);
        *((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES))
        .cast::<bool>() = false;
        // Then the global variables. Here the variables declared with auto
        // will be resolved, so they can be accessed properly in the functions
        self::as_c_builder_compile_global_variables(this);
        // Finally the global functions and class methods
        self::as_c_builder_compile_functions(this);
        if ((*this.add(AS_C_BUILDER_NUM_WARNINGS).cast::<i32>() > 0i32)
            && (*(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
                .add(COMPILER_WARNINGS))
            .cast::<i32>()
                == 2i32))
        {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_builder_write_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(
                            dst,
                            c_text(c"Warnings are treated as errors by the application"),
                        );
                    }),
                    null_mut::<u8>(),
                    null_mut::<u8>(),
                );
            }
        }
        if (*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() > 0i32) {
            return AS_ERROR;
        }
        // Make sure something was compiled, otherwise return an error
        if (super::as_module::as_c_module_is_empty(*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())) {
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_builder_write_error(
                    this,
                    tmp_2.create(|dst| {
                        super::as_string::from_c(dst, c_text(c"Nothing was built in the module"));
                    }),
                    null_mut::<u8>(),
                    null_mut::<u8>(),
                );
            }
            return AS_ERROR;
        }
        AS_SUCCESS
    }
}

// asCBuilder::CompileGlobalVar
#[unsafe(export_name = "_ZN10asCBuilder16CompileGlobalVarEPKcS1_i")]
pub(crate) unsafe extern "C" fn as_c_builder_compile_global_var(
    this: Ptr,
    mut section_name: Ptr,
    mut code: Ptr,
    mut line_offset: i32,
) -> i32 {
    unsafe {
        self::as_c_builder_reset(this);
        // Add the string to the script code
        let mut script: Ptr = {
            let placement = as_memory::allocate(88u64);
            super::as_scriptcode::construct_as_c_script_code(placement);
            placement
        };
        if script.is_null() {
            return AS_OUT_OF_MEMORY;
        }
        super::as_scriptcode::as_c_script_code_set_code(script, section_name, code, true);
        *script.add(AS_C_SCRIPT_CODE_LINE_OFFSET).cast::<i32>() = line_offset;
        *script.add(AS_C_SCRIPT_CODE_IDX).cast::<i32>() =
            super::as_scriptengine::as_c_script_engine_get_script_section_name_index(
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                (if !section_name.is_null() {
                    section_name
                } else {
                    c_text(c"")
                }),
            );
        array::Array::<Ptr>::push_last(
            this.add(AS_C_BUILDER_SCRIPTS),
            (&raw mut script).cast::<u8>(),
        );
        // Parse the string
        let mut parser_storage = std::pin::pin!(Storage::<96>::new(Some(
            super::as_parser::dispose_as_c_parser
        )));
        let parser = parser_storage.create(|dst| {
            super::as_parser::construct_as_c_parser(dst, this);
        });
        if (super::as_parser::as_c_parser_parse_script(
            parser,
            *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), (0i32 as u32))).cast::<Ptr>(),
        ) < 0i32)
        {
            return AS_ERROR;
        }
        let mut node: Ptr = super::as_parser::as_c_parser_get_script_node(parser);
        // Make sure there is nothing else than the global variable in the script code
        if (((node.is_null() || (*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>()).is_null())
            || (*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>()
                != *node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>()))
            || ((*((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                .add(AS_C_SCRIPT_NODE_NODE_TYPE))
            .cast::<u32>() as i32)
                != (SN_DECLARATION as i32)))
        {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_builder_write_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(
                            dst,
                            c_text(c"The code must contain one and only one global variable"),
                        );
                    }),
                    script,
                    null_mut::<u8>(),
                );
            }
            return AS_ERROR;
        }
        node = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        super::as_scriptnode::as_c_script_node_disconnect_parent(node);
        self::as_c_builder_register_global_var(
            this,
            node,
            script,
            *((*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_DEFAULT_NAMESPACE))
                .cast::<Ptr>(),
        );
        self::as_c_builder_compile_global_variables(this);
        // It is possible that the global variable initialization included anonymous functions that must be compiled too
        {
            let mut n: u32 = (0i32 as u32);
            'cycle_1: while (n < array::get_length(this.add(AS_C_BUILDER_FUNCTIONS))) {
                {
                    let mut compiler_storage = std::pin::pin!(Storage::<512>::new(Some(
                        super::as_compiler::dispose_as_c_compiler
                    )));
                    let compiler = compiler_storage.create(|dst| {
                        super::as_compiler::initialize_as_c_compiler_as_c_compiler(
                            dst,
                            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                        );
                    });
                    let mut func: Ptr = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*((*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n))
                            .cast::<Ptr>())
                        .add(S_FUNCTION_DESCRIPTION_FUNC_ID))
                        .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>();
                    let mut r: i32 = super::as_compiler::as_c_compiler_compile_function(
                        compiler,
                        this,
                        *((*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n))
                            .cast::<Ptr>())
                        .add(S_FUNCTION_DESCRIPTION_SCRIPT))
                        .cast::<Ptr>(),
                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                        *((*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n))
                            .cast::<Ptr>())
                        .add(S_FUNCTION_DESCRIPTION_NODE))
                        .cast::<Ptr>(),
                        func,
                        null_mut::<u8>(),
                    );
                    if (r < 0i32) {
                        break 'cycle_1;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        if ((*this.add(AS_C_BUILDER_NUM_WARNINGS).cast::<i32>() > 0i32)
            && (*(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
                .add(COMPILER_WARNINGS))
            .cast::<i32>()
                == 2i32))
        {
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_builder_write_error(
                    this,
                    tmp_2.create(|dst| {
                        super::as_string::from_c(
                            dst,
                            c_text(c"Warnings are treated as errors by the application"),
                        );
                    }),
                    null_mut::<u8>(),
                    null_mut::<u8>(),
                );
            }
        }
        // None of the functions should be added to the module if any error occurred,
        // or it was requested that the functions wouldn't be added to the scope
        if (*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() > 0i32) {
            {
                let mut n_2: u32 = (0i32 as u32);
                while (n_2 < array::get_length(this.add(AS_C_BUILDER_FUNCTIONS))) {
                    {
                        let mut func_2: Ptr = *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (*((*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n_2))
                                .cast::<Ptr>())
                            .add(S_FUNCTION_DESCRIPTION_FUNC_ID))
                            .cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>();
                        if (super::symbols::index(
                            (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                            func_2,
                        ) >= 0i32)
                        {
                            super::symbols::erase::<280, 72>(
                                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                                (super::symbols::index(
                                    (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                                    func_2,
                                ) as u32),
                            );
                            array::Array::<Ptr>::remove_value(
                                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                (&raw mut func_2).cast::<u8>(),
                            );
                            super::as_scriptfunction::as_c_script_function_release_internal(func_2);
                        }
                    }
                    n_2 = n_2.wrapping_add(1u32);
                }
            }
        }
        if (*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() > 0i32) {
            // Remove the variable from the module, if it was registered
            if (super::symbols::size(this.add(AS_C_BUILDER_GLOB_VARIABLES)) > (0i32 as u32)) {
                super::dispatch::c_module_remove_global_var(
                    *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                    (super::dispatch::c_module_get_global_var_count(
                        *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                    ))
                    .wrapping_sub(1i32 as u32),
                );
            }
            return AS_ERROR;
        }
        0i32
    }
}

// asCBuilder::ValidateDefaultArgs
#[unsafe(export_name = "_ZN10asCBuilder19ValidateDefaultArgsEP13asCScriptCodeP13asCScriptNodeP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_builder_validate_default_args(
    this: Ptr,
    mut script: Ptr,
    mut node: Ptr,
    mut func: Ptr,
) -> i32 {
    unsafe {
        let mut first_arg_with_default_value: i32 = 1i32.wrapping_neg();
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(
                        func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                        n,
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        first_arg_with_default_value = (n as i32);
                    } else {
                        if (first_arg_with_default_value >= 0i32) {
                            let mut str_value_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let str_value = str_value_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                str_value,
                                c_text(c"All subsequent parameters after the first default value must have default values in function '%s'"),
                                super::dispatch::c_script_function_get_declaration(func),
                            );
                            self::as_c_builder_write_error(this, str_value, script, node);
                            return AS_INVALID_DECLARATION;
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        0i32
    }
}

// asCBuilder::CheckForConflictsDueToDefaultArgs

// This function will verify if the newly created function will conflict another overload due to having
// identical function arguments that are not default args, e.g: foo(int) and foo(int, int=0)
#[unsafe(export_name = "_ZN10asCBuilder33CheckForConflictsDueToDefaultArgsEP13asCScriptCodeP13asCScriptNodeP17asCScriptFunctionP13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_builder_check_for_conflicts_due_to_default_args(
    this: Ptr,
    mut script: Ptr,
    mut node: Ptr,
    mut func: Ptr,
    mut obj_type: Ptr,
) -> i32 {
    unsafe {
        // TODO: Implement for global functions too
        if ((*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null()
            || obj_type.is_null())
        {
            return 0i32;
        }
        let mut funcs_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<i32>::destroy)));
        let funcs = funcs_storage.create(|dst| {
            array::init(dst);
        });
        super::as_string::with_empty(|default_scope| {
            self::as_c_builder_get_object_method_descriptions(
                this,
                super::as_string::address(func.add(AS_C_SCRIPT_FUNCTION_NAME)),
                obj_type,
                funcs,
                false,
                default_scope,
                NULL,
                NULL,
            )
        });
        {
            let mut n: u32 = (0i32 as u32);
            'cycle_1: while (n < array::get_length(funcs)) {
                'body_1: {
                    let mut func2: Ptr = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*array::Array::<i32>::at(funcs, n).cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>();
                    if (func == func2) {
                        break 'body_1;
                    }
                    if ((super::dispatch::c_script_function_is_read_only(func) as i32)
                        != (super::dispatch::c_script_function_is_read_only(func2) as i32))
                    {
                        break 'body_1;
                    }
                    let mut match_value: bool = true;
                    let mut p: u32 = (0i32 as u32);
                    'cycle_2: while ((p < array::get_length(
                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                    )) && (p < array::get_length(
                        func2.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                    ))) {
                        {
                            // Only verify until the first argument with default args
                            if (((array::get_length(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS))
                                > p)
                                && !(*(array::Array::<Ptr>::at(
                                    func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                    p,
                                ))
                                .cast::<Ptr>())
                                .is_null())
                                || ((array::get_length(
                                    func2.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                ) > p)
                                    && !(*(array::Array::<Ptr>::at(
                                        func2.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                        p,
                                    ))
                                    .cast::<Ptr>())
                                    .is_null()))
                            {
                                break 'cycle_2;
                            }
                            if (super::as_datatype::as_c_data_type_different(
                                array::Array::<array::DataType>::at(
                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                    p,
                                ),
                                array::Array::<array::DataType>::at(
                                    func2.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                    p,
                                ),
                            ) || ((*(array::Array::<u32>::at(
                                func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                                p,
                            ))
                            .cast::<u32>() as i32)
                                != (*(array::Array::<u32>::at(
                                    func2.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                                    p,
                                ))
                                .cast::<u32>() as i32)))
                            {
                                match_value = false;
                                break 'cycle_2;
                            }
                        }
                        p = p.wrapping_add(1u32);
                    }
                    if match_value {
                        if (!((((p
                            >= array::get_length(
                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            ))
                            && (p < array::get_length(
                                func2.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                            )))
                            && !(*(array::Array::<Ptr>::at(
                                func2.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                p,
                            ))
                            .cast::<Ptr>())
                            .is_null())
                            || (((p
                                >= array::get_length(
                                    func2.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                ))
                                && (p < array::get_length(
                                    func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                )))
                                && !(*(array::Array::<Ptr>::at(
                                    func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                    p,
                                ))
                                .cast::<Ptr>())
                                .is_null())))
                        {
                            // The argument lists match for the full length of the shorter, but the next
                            // argument on the longer does not have a default arg so there is no conflict
                            match_value = false;
                        }
                    }
                    if match_value {
                        {
                            let mut tmp =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_builder_write_warning_2(
                                this,
                                tmp.create(|dst| {
                                    super::as_string::from_c(dst, c_text(c"The overloaded functions are identical on initial parameters without default arguments"));
                                }),
                                script,
                                node,
                            );
                        }
                        {
                            let mut tmp_2 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_builder_write_info_2(
                                this,
                                tmp_2.create(|dst| {
                                    super::as_string::from_c(
                                        dst,
                                        super::dispatch::c_script_function_get_declaration(func),
                                    );
                                }),
                                script,
                                node,
                            );
                        }
                        {
                            let mut tmp_3 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_builder_write_info_2(
                                this,
                                tmp_3.create(|dst| {
                                    super::as_string::from_c(
                                        dst,
                                        super::dispatch::c_script_function_get_declaration(func2),
                                    );
                                }),
                                script,
                                node,
                            );
                        }
                        break 'cycle_1;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        0i32
    }
}

// asCBuilder::CompileFunction
#[unsafe(export_name = "_ZN10asCBuilder15CompileFunctionEPKcS1_ijPP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_builder_compile_function(
    this: Ptr,
    mut section_name: Ptr,
    mut code: Ptr,
    mut line_offset: i32,
    mut compile_flags: u32,
    mut out_func: Ptr,
) -> i32 {
    unsafe {
        self::as_c_builder_reset(this);
        // Add the string to the script code
        let mut script: Ptr = {
            let placement = as_memory::allocate(88u64);
            super::as_scriptcode::construct_as_c_script_code(placement);
            placement
        };
        if script.is_null() {
            return AS_OUT_OF_MEMORY;
        }
        super::as_scriptcode::as_c_script_code_set_code(script, section_name, code, true);
        *script.add(AS_C_SCRIPT_CODE_LINE_OFFSET).cast::<i32>() = line_offset;
        *script.add(AS_C_SCRIPT_CODE_IDX).cast::<i32>() =
            super::as_scriptengine::as_c_script_engine_get_script_section_name_index(
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                (if !section_name.is_null() {
                    section_name
                } else {
                    c_text(c"")
                }),
            );
        array::Array::<Ptr>::push_last(
            this.add(AS_C_BUILDER_SCRIPTS),
            (&raw mut script).cast::<u8>(),
        );
        // Parse the string
        let mut parser_storage = std::pin::pin!(Storage::<96>::new(Some(
            super::as_parser::dispose_as_c_parser
        )));
        let parser = parser_storage.create(|dst| {
            super::as_parser::construct_as_c_parser(dst, this);
        });
        if (super::as_parser::as_c_parser_parse_script(
            parser,
            *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), (0i32 as u32))).cast::<Ptr>(),
        ) < 0i32)
        {
            return AS_ERROR;
        }
        let mut node: Ptr = super::as_parser::as_c_parser_get_script_node(parser);
        // Make sure there is nothing else than the function in the script code
        if (((node.is_null() || (*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>()).is_null())
            || (*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>()
                != *node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>()))
            || ((*((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                .add(AS_C_SCRIPT_NODE_NODE_TYPE))
            .cast::<u32>() as i32)
                != (SN_FUNCTION as i32)))
        {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_builder_write_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(
                            dst,
                            c_text(c"The code must contain one and only one function"),
                        );
                    }),
                    script,
                    null_mut::<u8>(),
                );
            }
            return AS_ERROR;
        }
        // Find the function node
        node = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        // Create the function
        let mut func_traits_storage = std::pin::pin!(Storage::<4>::new(None));
        let func_traits = func_traits_storage.create(|dst| {
            super::candidate::init_traits(dst);
        });
        let mut func: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(
                placement,
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                (if ((compile_flags & AS_COMP_ADD_TO_MODULE) != 0u32) {
                    *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()
                } else {
                    null_mut::<u8>()
                }),
                AS_FUNC_SCRIPT,
            );
            placement
        };
        if func.is_null() {
            return AS_OUT_OF_MEMORY;
        }
        self::as_c_builder_get_parsed_function_details(
            this,
            node,
            *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), (0i32 as u32))).cast::<Ptr>(),
            null_mut::<u8>(),
            func.add(AS_C_SCRIPT_FUNCTION_NAME),
            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
            func_traits,
            *((*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_DEFAULT_NAMESPACE))
                .cast::<Ptr>(),
        );
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
            super::as_scriptengine::as_c_script_engine_get_next_script_function_id(
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
        *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
            .add(SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX))
        .cast::<i32>() = super::as_scriptengine::as_c_script_engine_get_script_section_name_index(
            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            (if !section_name.is_null() {
                section_name
            } else {
                c_text(c"")
            }),
        );
        let mut row: i32 = 0i32;
        let mut col: i32 = 0i32;
        super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
            *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), (0i32 as u32))).cast::<Ptr>(),
            *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
            (&raw mut row).cast::<u8>(),
            (&raw mut col).cast::<u8>(),
        );
        *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
            .add(SCRIPT_FUNCTION_DATA_DECLARED_AT))
        .cast::<i32>() = ((row & 1048575i32) | (col & 4095i32).wrapping_shl(20i32 as u32));
        *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() =
            *((*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_DEFAULT_NAMESPACE))
                .cast::<Ptr>();
        // Make sure the default args are declared correctly
        let mut r: i32 = self::as_c_builder_validate_default_args(this, script, node, func);
        if (r < 0i32) {
            super::as_scriptfunction::as_c_script_function_release_internal(func);
            return AS_ERROR;
        }
        // Tell the engine that the function exists already so the compiler can access it
        if ((compile_flags & AS_COMP_ADD_TO_MODULE) != 0u32) {
            r = self::as_c_builder_check_name_conflict(
                this,
                super::as_string::address(func.add(AS_C_SCRIPT_FUNCTION_NAME)),
                node,
                *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), (0i32 as u32)))
                    .cast::<Ptr>(),
                *((*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                    .add(AS_C_MODULE_DEFAULT_NAMESPACE))
                .cast::<Ptr>(),
            );
            if (r < 0i32) {
                super::as_scriptfunction::as_c_script_function_release_internal(func);
                return AS_ERROR;
            }
            super::symbols::put::<280, 72>(
                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                func,
            );
            super::as_module::as_c_module_add_script_function_2(
                *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                func,
            );
        } else {
            super::as_scriptengine::as_c_script_engine_add_script_function(
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                func,
            );
        }
        // Fill in the function info for the builder too
        super::as_scriptnode::as_c_script_node_disconnect_parent(node);
        let mut func_desc: Ptr = {
            let placement = as_memory::allocate(88u64);
            super::records::named::<88, 16>(placement);
            placement
        };
        if func_desc.is_null() {
            super::as_scriptfunction::as_c_script_function_release_internal(func);
            return AS_OUT_OF_MEMORY;
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_BUILDER_FUNCTIONS),
            (&raw mut func_desc).cast::<u8>(),
        );
        *func_desc.add(S_FUNCTION_DESCRIPTION_SCRIPT).cast::<Ptr>() =
            *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), (0i32 as u32))).cast::<Ptr>();
        *func_desc.add(S_FUNCTION_DESCRIPTION_NODE).cast::<Ptr>() = node;
        super::as_string::assign_copy(
            func_desc.add(S_FUNCTION_DESCRIPTION_NAME),
            func.add(AS_C_SCRIPT_FUNCTION_NAME),
        );
        *func_desc.add(S_FUNCTION_DESCRIPTION_FUNC_ID).cast::<i32>() =
            *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
        array::Array::<array::Text>::assign(
            func_desc.add(S_FUNCTION_DESCRIPTION_PARAM_NAMES),
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
        );
        *func_desc
            .add(S_FUNCTION_DESCRIPTION_IS_EXISTING_SHARED)
            .cast::<bool>() = false;
        // This must be done in a loop, as it is possible that additional functions get declared as lambda's in the code
        {
            let mut n: u32 = (0i32 as u32);
            'cycle_1: while (n < array::get_length(this.add(AS_C_BUILDER_FUNCTIONS))) {
                {
                    let mut compiler_storage = std::pin::pin!(Storage::<512>::new(Some(
                        super::as_compiler::dispose_as_c_compiler
                    )));
                    let compiler = compiler_storage.create(|dst| {
                        super::as_compiler::initialize_as_c_compiler_as_c_compiler(
                            dst,
                            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                        );
                    });
                    let mut f: Ptr = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*((*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n))
                            .cast::<Ptr>())
                        .add(S_FUNCTION_DESCRIPTION_FUNC_ID))
                        .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>();
                    r = super::as_compiler::as_c_compiler_compile_function(
                        compiler,
                        this,
                        *((*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n))
                            .cast::<Ptr>())
                        .add(S_FUNCTION_DESCRIPTION_SCRIPT))
                        .cast::<Ptr>(),
                        f.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                        *((*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n))
                            .cast::<Ptr>())
                        .add(S_FUNCTION_DESCRIPTION_NODE))
                        .cast::<Ptr>(),
                        f,
                        null_mut::<u8>(),
                    );
                    if (r < 0i32) {
                        break 'cycle_1;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        if ((*this.add(AS_C_BUILDER_NUM_WARNINGS).cast::<i32>() > 0i32)
            && (*(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
                .add(COMPILER_WARNINGS))
            .cast::<i32>()
                == 2i32))
        {
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_builder_write_error(
                    this,
                    tmp_2.create(|dst| {
                        super::as_string::from_c(
                            dst,
                            c_text(c"Warnings are treated as errors by the application"),
                        );
                    }),
                    null_mut::<u8>(),
                    null_mut::<u8>(),
                );
            }
        }
        // None of the functions should be added to the module if any error occurred,
        // or it was requested that the functions wouldn't be added to the scope
        if (!((compile_flags & AS_COMP_ADD_TO_MODULE) != 0u32)
            || (*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() > 0i32))
        {
            {
                let mut n_2: u32 = (0i32 as u32);
                while (n_2 < array::get_length(this.add(AS_C_BUILDER_FUNCTIONS))) {
                    {
                        let mut f_2: Ptr = *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (*((*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n_2))
                                .cast::<Ptr>())
                            .add(S_FUNCTION_DESCRIPTION_FUNC_ID))
                            .cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>();
                        if (super::symbols::index(
                            (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                            f_2,
                        ) >= 0i32)
                        {
                            super::symbols::erase::<280, 72>(
                                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                                (super::symbols::index(
                                    (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                                    f_2,
                                ) as u32),
                            );
                            array::Array::<Ptr>::remove_value(
                                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                                (&raw mut f_2).cast::<u8>(),
                            );
                            super::as_scriptfunction::as_c_script_function_release_internal(f_2);
                        }
                    }
                    n_2 = n_2.wrapping_add(1u32);
                }
            }
        }
        if (*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() > 0i32) {
            // Release the function pointer that would otherwise be returned if no errors occured
            super::as_scriptfunction::as_c_script_function_release_internal(func);
            return AS_ERROR;
        }
        // Return the function
        *out_func.cast::<Ptr>() = func;
        AS_SUCCESS
    }
}

// asCBuilder::ParseScripts
#[unsafe(export_name = "_ZN10asCBuilder12ParseScriptsEv")]
pub(crate) unsafe extern "C" fn as_c_builder_parse_scripts(this: Ptr) {
    unsafe {
        let mut parsers_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let parsers = parsers_storage.create(|dst| {
            array::Array::<Ptr>::reserve(
                dst,
                ((array::get_length(this.add(AS_C_BUILDER_SCRIPTS)) as i32) as u32),
            );
        });
        // Parse all the files as if they were one
        let mut n: u32 = (0i32 as u32);
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_SCRIPTS))) {
                {
                    let mut parser: Ptr = {
                        let placement = as_memory::allocate(96u64);
                        super::as_parser::construct_as_c_parser(placement, this);
                        placement
                    };
                    if !parser.is_null() {
                        array::Array::<Ptr>::push_last(parsers, (&raw mut parser).cast::<u8>());
                        // Parse the script file
                        super::as_parser::as_c_parser_parse_script(
                            parser,
                            *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), n))
                                .cast::<Ptr>(),
                        );
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        if (*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() == 0i32) {
            // Find all type declarations
            {
                n = (0i32 as u32);
                while (n < array::get_length(this.add(AS_C_BUILDER_SCRIPTS))) {
                    {
                        let mut node: Ptr = super::as_parser::as_c_parser_get_script_node(
                            *array::Array::<Ptr>::at(parsers, n).cast::<Ptr>(),
                        );
                        self::as_c_builder_register_types_from_script(
                            this,
                            node,
                            *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), n))
                                .cast::<Ptr>(),
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                                (0i32 as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                    }
                    n = n.wrapping_add(1u32);
                }
            }
            // Before moving forward the builder must establish the relationship between types
            // so that a derived type can see the child types of the parent type.
            self::as_c_builder_determine_type_relations(this);
            // Complete function definitions (defining returntype and parameters)
            {
                n = (0i32 as u32);
                while (n < array::get_length(this.add(AS_C_BUILDER_FUNC_DEFS))) {
                    {
                        self::as_c_builder_complete_func_def(
                            this,
                            *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNC_DEFS), n))
                                .cast::<Ptr>(),
                        );
                    }
                    n = n.wrapping_add(1u32);
                }
            }
            // Register script methods found in the interfaces
            {
                n = (0i32 as u32);
                while (n < array::get_length(this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS))) {
                    {
                        let mut decl: Ptr = *(array::Array::<Ptr>::at(
                            this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                            n,
                        ))
                        .cast::<Ptr>();
                        let mut node_2: Ptr =
                            *((*((*decl.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_NODE_FIRST_CHILD))
                            .cast::<Ptr>())
                            .add(AS_C_SCRIPT_NODE_NEXT))
                            .cast::<Ptr>();
                        // Skip list of inherited interfaces
                        while (!node_2.is_null()
                            && ((*node_2.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                                == (SN_IDENTIFIER as i32)))
                        {
                            node_2 = *node_2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                        }
                        while (!node_2.is_null()) {
                            let mut next: Ptr = *node_2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                            if ((*node_2.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                                == (SN_FUNCTION as i32))
                            {
                                super::as_scriptnode::as_c_script_node_disconnect_parent(node_2);
                                self::as_c_builder_register_script_function_from_node(
                                    this,
                                    node_2,
                                    *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                    super::as_typeinfo::cast_to_object_type(
                                        *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                                    ),
                                    true,
                                    false,
                                    null_mut::<u8>(),
                                    *decl
                                        .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                                        .cast::<bool>(),
                                    false,
                                );
                            } else {
                                if ((*node_2.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                                    == (SN_VIRTUAL_PROPERTY as i32))
                                {
                                    super::as_scriptnode::as_c_script_node_disconnect_parent(
                                        node_2,
                                    );
                                    self::as_c_builder_register_virtual_property(
                                        this,
                                        node_2,
                                        *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                        super::as_typeinfo::cast_to_object_type(
                                            *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                                        ),
                                        true,
                                        false,
                                        null_mut::<u8>(),
                                        *decl
                                            .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                                            .cast::<bool>(),
                                    );
                                }
                            }
                            node_2 = next;
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
            // Register script methods found in the classes
            {
                n = (0i32 as u32);
                while (n < array::get_length(this.add(AS_C_BUILDER_CLASS_DECLARATIONS))) {
                    {
                        let mut decl_2: Ptr = *(array::Array::<Ptr>::at(
                            this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                            n,
                        ))
                        .cast::<Ptr>();
                        let mut node_3: Ptr =
                            *((*((*decl_2.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_NODE_FIRST_CHILD))
                            .cast::<Ptr>())
                            .add(AS_C_SCRIPT_NODE_NEXT))
                            .cast::<Ptr>();
                        // Skip list of classes and interfaces
                        while (!node_3.is_null()
                            && ((*node_3.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                                == (SN_IDENTIFIER as i32)))
                        {
                            node_3 = *node_3.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                        }
                        while (!node_3.is_null()) {
                            let mut next_2: Ptr = *node_3.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                            if ((*node_3.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                                == (SN_FUNCTION as i32))
                            {
                                super::as_scriptnode::as_c_script_node_disconnect_parent(node_3);
                                self::as_c_builder_register_script_function_from_node(
                                    this,
                                    node_3,
                                    *decl_2.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                    super::as_typeinfo::cast_to_object_type(
                                        *decl_2.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                                    ),
                                    false,
                                    false,
                                    null_mut::<u8>(),
                                    *decl_2
                                        .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                                        .cast::<bool>(),
                                    false,
                                );
                            } else {
                                if ((*node_3.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                                    == (SN_VIRTUAL_PROPERTY as i32))
                                {
                                    super::as_scriptnode::as_c_script_node_disconnect_parent(
                                        node_3,
                                    );
                                    self::as_c_builder_register_virtual_property(
                                        this,
                                        node_3,
                                        *decl_2.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                        super::as_typeinfo::cast_to_object_type(
                                            *decl_2
                                                .add(S_CLASS_DECLARATION_TYPE_INFO)
                                                .cast::<Ptr>(),
                                        ),
                                        false,
                                        false,
                                        null_mut::<u8>(),
                                        *decl_2
                                            .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                                            .cast::<bool>(),
                                    );
                                }
                            }
                            node_3 = next_2;
                        }
                        // Make sure the default factory & constructor exists for classes
                        let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(
                            *decl_2.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                        );
                        if (*ot
                            .add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                            .cast::<i32>()
                            == *((((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS))
                            .add(AS_C_OBJECT_TYPE_BEH))
                            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT))
                            .cast::<i32>())
                        {
                            if ((array::get_length(
                                ot.add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                            ) == (1i32 as u32))
                                || *(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_EP))
                                .add(ALWAYS_IMPL_DEFAULT_CONSTRUCT))
                                .cast::<bool>())
                            {
                                self::as_c_builder_add_default_constructor(
                                    this,
                                    ot,
                                    *decl_2.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                );
                            } else {
                                // As the class has another constructor we shouldn't provide the default constructor
                                if (*ot
                                    .add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                                    .cast::<i32>()
                                    != 0i32)
                                {
                                    super::as_scriptfunction::as_c_script_function_release_internal(
                                        *(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                                                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                                                .cast::<i32>()
                                                as u32),
                                        ))
                                        .cast::<Ptr>(),
                                    );
                                    *ot.add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                                        .cast::<i32>() = 0i32;
                                    array::Array::<i32>::remove_index(
                                        ot.add(AS_C_OBJECT_TYPE_BEH)
                                            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                        (0i32 as u32),
                                    );
                                }
                                if (*ot
                                    .add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
                                    .cast::<i32>()
                                    != 0i32)
                                {
                                    super::as_scriptfunction::as_c_script_function_release_internal(
                                        *(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                                                .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
                                                .cast::<i32>()
                                                as u32),
                                        ))
                                        .cast::<Ptr>(),
                                    );
                                    *ot.add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
                                        .cast::<i32>() = 0i32;
                                    array::Array::<i32>::remove_index(
                                        ot.add(AS_C_OBJECT_TYPE_BEH)
                                            .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                                        (0i32 as u32),
                                    );
                                }
                                // Only remove the opAssign method if the script hasn't provided one
                                if (*ot
                                    .add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_COPY)
                                    .cast::<i32>()
                                    == *((((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS))
                                    .add(AS_C_OBJECT_TYPE_BEH))
                                    .add(AS_S_TYPE_BEHAVIOUR_COPY))
                                    .cast::<i32>())
                                {
                                    super::as_scriptfunction::as_c_script_function_release_internal(
                                        *(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                                                .add(AS_S_TYPE_BEHAVIOUR_COPY)
                                                .cast::<i32>()
                                                as u32),
                                        ))
                                        .cast::<Ptr>(),
                                    );
                                    *ot.add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_COPY)
                                        .cast::<i32>() = 0i32;
                                }
                            }
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
            // Find other global nodes
            {
                n = (0i32 as u32);
                while (n < array::get_length(this.add(AS_C_BUILDER_SCRIPTS))) {
                    {
                        // Find other global nodes
                        let mut node_4: Ptr = super::as_parser::as_c_parser_get_script_node(
                            *array::Array::<Ptr>::at(parsers, n).cast::<Ptr>(),
                        );
                        self::as_c_builder_register_non_types_from_script(
                            this,
                            node_4,
                            *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_SCRIPTS), n))
                                .cast::<Ptr>(),
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                                (0i32 as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                    }
                    n = n.wrapping_add(1u32);
                }
            }
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(parsers)) {
                {
                    {
                        let mut tmp: Ptr = *array::Array::<Ptr>::at(parsers, n).cast::<Ptr>();
                        super::as_parser::dispose_as_c_parser(
                            *array::Array::<Ptr>::at(parsers, n).cast::<Ptr>(),
                        );
                        as_memory::release(tmp);
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// asCBuilder::RegisterTypesFromScript
#[unsafe(export_name = "_ZN10asCBuilder23RegisterTypesFromScriptEP13asCScriptNodeP13asCScriptCodeP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_register_types_from_script(
    this: Ptr,
    mut node: Ptr,
    mut script: Ptr,
    mut ns: Ptr,
) {
    unsafe {
        // Find structure definitions first
        node = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        while (!node.is_null()) {
            let mut next: Ptr = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                == (SN_NAMESPACE as i32))
            {
                // Recursively register the entities defined in the namespace
                let mut ns_name_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let ns_name = ns_name_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::assign(
                    ns_name,
                    array_element::<1>(
                        *script.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                        *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                            .add(AS_C_SCRIPT_NODE_TOKEN_POS))
                        .cast::<u64>() as isize,
                    ),
                    *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                        .add(AS_C_SCRIPT_NODE_TOKEN_LENGTH))
                    .cast::<u64>(),
                );
                if (super::as_string::ne_c(ns.add(AS_S_NAME_SPACE_NAME), c_text(c""))) {
                    {
                        let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let mut tmp_2 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        super::as_string::assign_move(
                            ns_name,
                            tmp_2.create(|dst| {
                                super::as_string::join(
                                    dst,
                                    tmp.create(|dst| {
                                        super::as_string::join_right(
                                            dst,
                                            ns.add(AS_S_NAME_SPACE_NAME),
                                            c_text(c"::"),
                                        );
                                    }),
                                    ns_name,
                                );
                            }),
                        );
                    }
                }
                let mut ns_child: Ptr = super::as_scriptengine::as_c_script_engine_add_name_space(
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    super::as_string::address(ns_name),
                );
                self::as_c_builder_register_types_from_script(
                    this,
                    *node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>(),
                    script,
                    ns_child,
                );
            } else {
                if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_CLASS as i32))
                {
                    super::as_scriptnode::as_c_script_node_disconnect_parent(node);
                    self::as_c_builder_register_class(this, node, script, ns);
                } else {
                    if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                        == (SN_INTERFACE as i32))
                    {
                        super::as_scriptnode::as_c_script_node_disconnect_parent(node);
                        self::as_c_builder_register_interface(this, node, script, ns);
                    } else {
                        if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                            == (SN_ENUM as i32))
                        {
                            super::as_scriptnode::as_c_script_node_disconnect_parent(node);
                            self::as_c_builder_register_enum(this, node, script, ns);
                        } else {
                            if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                                == (SN_TYPEDEF as i32))
                            {
                                super::as_scriptnode::as_c_script_node_disconnect_parent(node);
                                self::as_c_builder_register_typedef(this, node, script, ns);
                            } else {
                                if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                                    == (SN_FUNC_DEF as i32))
                                {
                                    super::as_scriptnode::as_c_script_node_disconnect_parent(node);
                                    self::as_c_builder_register_func_def(
                                        this,
                                        node,
                                        script,
                                        ns,
                                        null_mut::<u8>(),
                                    );
                                } else {
                                    if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>()
                                        as i32)
                                        == (SN_MIXIN as i32))
                                    {
                                        super::as_scriptnode::as_c_script_node_disconnect_parent(
                                            node,
                                        );
                                        self::as_c_builder_register_mixin_class(
                                            this, node, script, ns,
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
            node = next;
        }
    }
}

// asCBuilder::RegisterNonTypesFromScript
#[unsafe(export_name = "_ZN10asCBuilder26RegisterNonTypesFromScriptEP13asCScriptNodeP13asCScriptCodeP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_register_non_types_from_script(
    this: Ptr,
    mut node: Ptr,
    mut script: Ptr,
    mut ns: Ptr,
) {
    unsafe {
        node = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        while (!node.is_null()) {
            let mut next: Ptr = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                == (SN_NAMESPACE as i32))
            {
                // Determine the name of the namespace
                let mut ns_name_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let ns_name = ns_name_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::assign(
                    ns_name,
                    array_element::<1>(
                        *script.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                        *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                            .add(AS_C_SCRIPT_NODE_TOKEN_POS))
                        .cast::<u64>() as isize,
                    ),
                    *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                        .add(AS_C_SCRIPT_NODE_TOKEN_LENGTH))
                    .cast::<u64>(),
                );
                if (super::as_string::ne_c(ns.add(AS_S_NAME_SPACE_NAME), c_text(c""))) {
                    {
                        let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let mut tmp_2 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        super::as_string::assign_move(
                            ns_name,
                            tmp_2.create(|dst| {
                                super::as_string::join(
                                    dst,
                                    tmp.create(|dst| {
                                        super::as_string::join_right(
                                            dst,
                                            ns.add(AS_S_NAME_SPACE_NAME),
                                            c_text(c"::"),
                                        );
                                    }),
                                    ns_name,
                                );
                            }),
                        );
                    }
                }
                // Declare the namespace, then add the entities
                let mut ns_child: Ptr = super::as_scriptengine::as_c_script_engine_add_name_space(
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    super::as_string::address(ns_name),
                );
                self::as_c_builder_register_non_types_from_script(
                    this,
                    *node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>(),
                    script,
                    ns_child,
                );
            } else {
                super::as_scriptnode::as_c_script_node_disconnect_parent(node);
                if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_FUNCTION as i32))
                {
                    self::as_c_builder_register_script_function_from_node(
                        this,
                        node,
                        script,
                        null_mut::<u8>(),
                        false,
                        true,
                        ns,
                        false,
                        false,
                    );
                } else {
                    if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                        == (SN_DECLARATION as i32))
                    {
                        self::as_c_builder_register_global_var(this, node, script, ns);
                    } else {
                        if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                            == (SN_VIRTUAL_PROPERTY as i32))
                        {
                            self::as_c_builder_register_virtual_property(
                                this,
                                node,
                                script,
                                null_mut::<u8>(),
                                false,
                                true,
                                ns,
                                false,
                            );
                        } else {
                            if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                                == (SN_IMPORT as i32))
                            {
                                self::as_c_builder_register_imported_function(
                                    this,
                                    super::as_module::as_c_module_get_next_imported_function_id(
                                        *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                                    ),
                                    node,
                                    script,
                                    ns,
                                );
                            } else {
                                // Unused script node
                                let mut r: i32 = 0i32;
                                let mut c: i32 = 0i32;
                                super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
                                    script,
                                    *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                                    (&raw mut r).cast::<u8>(),
                                    (&raw mut c).cast::<u8>(),
                                );
                                {
                                    let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_builder_write_warning(
                                        this,
                                        script.add(AS_C_SCRIPT_CODE_NAME),
                                        tmp_3.create(|dst| {
                                            super::as_string::from_c(
                                                dst,
                                                c_text(c"Unused script node"),
                                            );
                                        }),
                                        r,
                                        c,
                                    );
                                }
                                super::as_scriptnode::as_c_script_node_destroy(
                                    node,
                                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                );
                            }
                        }
                    }
                }
            }
            node = next;
        }
    }
}

// asCBuilder::CompileFunctions
#[unsafe(export_name = "_ZN10asCBuilder16CompileFunctionsEv")]
pub(crate) unsafe extern "C" fn as_c_builder_compile_functions(this: Ptr) {
    unsafe {
        // Compile each function
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_FUNCTIONS))) {
                'body_1: {
                    let mut current: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNCTIONS), n))
                            .cast::<Ptr>();
                    if current.is_null() {
                        break 'body_1;
                    }
                    // Don't compile the function again if it was an existing shared function
                    if (*current
                        .add(S_FUNCTION_DESCRIPTION_IS_EXISTING_SHARED)
                        .cast::<bool>())
                    {
                        break 'body_1;
                    }
                    // Don't compile if there is no statement block
                    if (!(*current.add(S_FUNCTION_DESCRIPTION_NODE).cast::<Ptr>()).is_null()
                        && !(((*((*current.add(S_FUNCTION_DESCRIPTION_NODE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_NODE_NODE_TYPE))
                        .cast::<u32>() as i32)
                            == (SN_STATEMENT_BLOCK as i32))
                            || ((*((*((*current.add(S_FUNCTION_DESCRIPTION_NODE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_NODE_LAST_CHILD))
                            .cast::<Ptr>())
                            .add(AS_C_SCRIPT_NODE_NODE_TYPE))
                            .cast::<u32>() as i32)
                                == (SN_STATEMENT_BLOCK as i32))))
                    {
                        break 'body_1;
                    }
                    let mut compiler_storage = std::pin::pin!(Storage::<512>::new(Some(
                        super::as_compiler::dispose_as_c_compiler
                    )));
                    let compiler = compiler_storage.create(|dst| {
                        super::as_compiler::initialize_as_c_compiler_as_c_compiler(
                            dst,
                            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                        );
                    });
                    let mut func: Ptr = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*current.add(S_FUNCTION_DESCRIPTION_FUNC_ID).cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>();
                    // Find the class declaration for constructors
                    let mut class_decl: Ptr = null_mut::<u8>();
                    if (!(*current.add(S_FUNCTION_DESCRIPTION_OBJ_TYPE).cast::<Ptr>()).is_null()
                        && super::as_string::eq(
                            current.add(S_FUNCTION_DESCRIPTION_NAME),
                            (*current.add(S_FUNCTION_DESCRIPTION_OBJ_TYPE).cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_NAME),
                        ))
                    {
                        {
                            let mut c: u32 = (0i32 as u32);
                            'cycle_2: while (c < array::get_length(
                                this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                            )) {
                                {
                                    if (*((*(array::Array::<Ptr>::at(
                                        this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                                        c,
                                    ))
                                    .cast::<Ptr>())
                                    .add(S_CLASS_DECLARATION_TYPE_INFO))
                                    .cast::<Ptr>()
                                        == *current
                                            .add(S_FUNCTION_DESCRIPTION_OBJ_TYPE)
                                            .cast::<Ptr>())
                                    {
                                        class_decl = *(array::Array::<Ptr>::at(
                                            this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                                            c,
                                        ))
                                        .cast::<Ptr>();
                                        break 'cycle_2;
                                    }
                                }
                                c = c.wrapping_add(1u32);
                            }
                        }
                    }
                    if (!(*current.add(S_FUNCTION_DESCRIPTION_NODE).cast::<Ptr>()).is_null()) {
                        let mut r: i32 = 0i32;
                        let mut c_2: i32 = 0i32;
                        super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
                            *current.add(S_FUNCTION_DESCRIPTION_SCRIPT).cast::<Ptr>(),
                            *((*current.add(S_FUNCTION_DESCRIPTION_NODE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_NODE_TOKEN_POS))
                            .cast::<u64>(),
                            (&raw mut r).cast::<u8>(),
                            (&raw mut c_2).cast::<u8>(),
                        );
                        let mut str_value_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let str_value = str_value_storage.create(|dst| {
                            super::as_scriptfunction::as_c_script_function_get_declaration_str(
                                dst, func, true, false, false,
                            );
                        });
                        super::as_string::format_name(
                            str_value,
                            c_text(c"Compiling %s"),
                            super::as_string::address(str_value),
                        );
                        self::as_c_builder_write_info(
                            this,
                            (*current.add(S_FUNCTION_DESCRIPTION_SCRIPT).cast::<Ptr>())
                                .add(AS_C_SCRIPT_CODE_NAME),
                            str_value,
                            r,
                            c_2,
                            true,
                        );
                        // When compiling a constructor need to pass the class declaration for member initializations
                        super::as_compiler::as_c_compiler_compile_function(
                            compiler,
                            this,
                            *current.add(S_FUNCTION_DESCRIPTION_SCRIPT).cast::<Ptr>(),
                            current.add(S_FUNCTION_DESCRIPTION_PARAM_NAMES),
                            *current.add(S_FUNCTION_DESCRIPTION_NODE).cast::<Ptr>(),
                            func,
                            class_decl,
                        );
                        *(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE))
                        .add(PRE_MESSAGE_T_IS_SET))
                        .cast::<bool>() = false;
                    } else {
                        if (!(*current.add(S_FUNCTION_DESCRIPTION_OBJ_TYPE).cast::<Ptr>())
                            .is_null()
                            && super::as_string::eq(
                                current.add(S_FUNCTION_DESCRIPTION_NAME),
                                (*current.add(S_FUNCTION_DESCRIPTION_OBJ_TYPE).cast::<Ptr>())
                                    .add(AS_C_TYPE_INFO_NAME),
                            ))
                        {
                            let mut node: Ptr =
                                *class_decl.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>();
                            let mut r_2: i32 = 0i32;
                            let mut c_3: i32 = 0i32;
                            if (!node.is_null()) {
                                super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
                                    *current.add(S_FUNCTION_DESCRIPTION_SCRIPT).cast::<Ptr>(),
                                    *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                                    (&raw mut r_2).cast::<u8>(),
                                    (&raw mut c_3).cast::<u8>(),
                                );
                            }
                            let mut str_value_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let str_value_2 = str_value_2_storage.create(|dst| {
                                super::as_scriptfunction::as_c_script_function_get_declaration_str(
                                    dst, func, true, false, false,
                                );
                            });
                            super::as_string::format_name(
                                str_value_2,
                                c_text(c"Compiling %s"),
                                super::as_string::address(str_value_2),
                            );
                            self::as_c_builder_write_info(
                                this,
                                (*current.add(S_FUNCTION_DESCRIPTION_SCRIPT).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_CODE_NAME),
                                str_value_2,
                                r_2,
                                c_3,
                                true,
                            );
                            // This is the default constructor that is generated
                            // automatically if not implemented by the user.
                            super::as_compiler::as_c_compiler_compile_default_constructor(
                                compiler,
                                this,
                                *current.add(S_FUNCTION_DESCRIPTION_SCRIPT).cast::<Ptr>(),
                                node,
                                func,
                                class_decl,
                            );
                            *(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE))
                            .add(PRE_MESSAGE_T_IS_SET))
                            .cast::<bool>() = false;
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// asCBuilder::ParseDataType

// Called from module and engine
#[unsafe(export_name = "_ZN10asCBuilder13ParseDataTypeEPKcP11asCDataTypeP12asSNameSpaceb")]
pub(crate) unsafe extern "C" fn as_c_builder_parse_data_type(
    this: Ptr,
    mut datatype: Ptr,
    mut result_2: Ptr,
    mut implicit_namespace: Ptr,
    mut is_return_type: bool,
) -> i32 {
    unsafe {
        self::as_c_builder_reset(this);
        let mut source_storage = std::pin::pin!(Storage::<88>::new(Some(
            super::as_scriptcode::dispose_as_c_script_code
        )));
        let source = source_storage.create(|dst| {
            super::as_scriptcode::construct_as_c_script_code(dst);
        });
        super::as_scriptcode::as_c_script_code_set_code(source, c_text(c""), datatype, true);
        let mut parser_storage = std::pin::pin!(Storage::<96>::new(Some(
            super::as_parser::dispose_as_c_parser
        )));
        let parser = parser_storage.create(|dst| {
            super::as_parser::construct_as_c_parser(dst, this);
        });
        let mut r: i32 =
            super::as_parser::as_c_parser_parse_data_type(parser, source, is_return_type);
        if (r < 0i32) {
            return AS_INVALID_TYPE;
        }
        // Get data type and property name
        let mut data_type: Ptr = *super::as_parser::as_c_parser_get_script_node(parser)
            .add(AS_C_SCRIPT_NODE_FIRST_CHILD)
            .cast::<Ptr>();
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                result_2,
                tmp.create(|dst| {
                    self::as_c_builder_create_data_type_from_node(
                        dst,
                        this,
                        data_type,
                        source,
                        implicit_namespace,
                        true,
                        NULL,
                        true,
                        NULL,
                    );
                }),
            );
        }
        if is_return_type {
            {
                let mut tmp_2 =
                    std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                super::as_datatype::as_c_data_type_assign(
                    result_2,
                    tmp_2.create(|dst| {
                        self::as_c_builder_modify_data_type_from_node(
                            dst,
                            this,
                            result_2,
                            *data_type.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>(),
                            source,
                            null_mut::<u8>(),
                            null_mut::<u8>(),
                        );
                    }),
                );
            }
        }
        if (*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() > 0i32) {
            return AS_INVALID_TYPE;
        }
        AS_SUCCESS
    }
}

// asCBuilder::ParseTemplateDecl
#[unsafe(export_name = "_ZN10asCBuilder17ParseTemplateDeclEPKcP9asCStringR8asCArrayIS2_E")]
pub(crate) unsafe extern "C" fn as_c_builder_parse_template_decl(
    this: Ptr,
    mut decl: Ptr,
    mut name: Ptr,
    mut subtype_names: Ptr,
) -> i32 {
    unsafe {
        self::as_c_builder_reset(this);
        let mut source_storage = std::pin::pin!(Storage::<88>::new(Some(
            super::as_scriptcode::dispose_as_c_script_code
        )));
        let source = source_storage.create(|dst| {
            super::as_scriptcode::construct_as_c_script_code(dst);
        });
        super::as_scriptcode::as_c_script_code_set_code(source, c_text(c""), decl, true);
        let mut parser_storage = std::pin::pin!(Storage::<96>::new(Some(
            super::as_parser::dispose_as_c_parser
        )));
        let parser = parser_storage.create(|dst| {
            super::as_parser::construct_as_c_parser(dst, this);
        });
        let mut r: i32 = super::as_parser::as_c_parser_parse_template_decl(parser, source);
        if (r < 0i32) {
            return AS_INVALID_TYPE;
        }
        // Get the template name and subtype names
        let mut node: Ptr = *super::as_parser::as_c_parser_get_script_node(parser)
            .add(AS_C_SCRIPT_NODE_FIRST_CHILD)
            .cast::<Ptr>();
        super::as_string::assign(
            name,
            array_element::<1>(
                decl,
                *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
            ),
            *node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
        );
        while !{
            node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            node
        }
        .is_null()
        {
            let mut subtype_name_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let subtype_name = subtype_name_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::assign(
                subtype_name,
                array_element::<1>(
                    decl,
                    *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                ),
                *node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
            );
            array::Array::<array::Text>::push_last(subtype_names, subtype_name);
        }
        if (*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() > 0i32) {
            return AS_INVALID_DECLARATION;
        }
        AS_SUCCESS
    }
}

// asCBuilder::VerifyProperty
#[unsafe(export_name = "_ZN10asCBuilder14VerifyPropertyEP11asCDataTypePKcR9asCStringRS0_P12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_verify_property(
    this: Ptr,
    mut dt: Ptr,
    mut decl: Ptr,
    mut name: Ptr,
    mut type_value: Ptr,
    mut ns: Ptr,
) -> i32 {
    unsafe {
        self::as_c_builder_reset(this);
        if (!dt.is_null()) {
            // Verify that the object type exist
            if super::as_typeinfo::cast_to_object_type(super::as_datatype::info(dt)).is_null() {
                return AS_INVALID_OBJECT;
            }
        }
        // Check property declaration and type
        let mut source_storage = std::pin::pin!(Storage::<88>::new(Some(
            super::as_scriptcode::dispose_as_c_script_code
        )));
        let source = source_storage.create(|dst| {
            super::as_scriptcode::construct_as_c_script_code(dst);
        });
        super::as_scriptcode::as_c_script_code_set_code(source, c_text(c"Property"), decl, true);
        let mut parser_storage = std::pin::pin!(Storage::<96>::new(Some(
            super::as_parser::dispose_as_c_parser
        )));
        let parser = parser_storage.create(|dst| {
            super::as_parser::construct_as_c_parser(dst, this);
        });
        let mut r: i32 = super::as_parser::as_c_parser_parse_property_declaration(parser, source);
        if (r < 0i32) {
            return AS_INVALID_DECLARATION;
        }
        // Get data type
        let mut data_type: Ptr = *super::as_parser::as_c_parser_get_script_node(parser)
            .add(AS_C_SCRIPT_NODE_FIRST_CHILD)
            .cast::<Ptr>();
        // Check if the property is declared 'by reference'
        let mut is_reference: bool = ((*((*data_type.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
            .add(AS_C_SCRIPT_NODE_TOKEN_TYPE))
        .cast::<u32>() as i32)
            == (TT_AMP as i32));
        // Get the name of the property
        let mut name_node: Ptr = (if is_reference {
            *((*data_type.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
                .cast::<Ptr>()
        } else {
            *data_type.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()
        });
        // If an object property is registered, then use the
        // object's namespace, otherwise use the specified namespace
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                type_value,
                tmp.create(|dst| {
                    self::as_c_builder_create_data_type_from_node(
                        dst,
                        this,
                        data_type,
                        source,
                        (if !dt.is_null() {
                            *super::as_datatype::info(dt)
                                .add(AS_C_TYPE_INFO_NAME_SPACE)
                                .cast::<Ptr>()
                        } else {
                            ns
                        }),
                        false,
                        NULL,
                        true,
                        NULL,
                    );
                }),
            );
        }
        super::as_string::assign(
            name,
            array_element::<1>(
                decl,
                *name_node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
            ),
            *name_node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
        );
        super::as_datatype::as_c_data_type_make_reference(type_value, is_reference);
        // Validate that the type really can be a registered property
        // We cannot use CanBeInstantiated, as it is allowed to register
        // properties of type that cannot otherwise be instantiated
        if (super::as_datatype::as_c_data_type_is_funcdef(type_value)
            && !super::as_datatype::object_handle(type_value))
        {
            // Function definitions must always be handles
            return AS_INVALID_DECLARATION;
        }
        // Verify property name
        if (!dt.is_null()) {
            if (self::as_c_builder_check_name_conflict_member(
                this,
                super::as_datatype::info(dt),
                super::as_string::address(name),
                name_node,
                source,
                true,
            ) < 0i32)
            {
                return AS_NAME_TAKEN;
            }
        } else {
            if (self::as_c_builder_check_name_conflict(
                this,
                super::as_string::address(name),
                name_node,
                source,
                ns,
            ) < 0i32)
            {
                return AS_NAME_TAKEN;
            }
        }
        if (*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() > 0i32) {
            return AS_INVALID_DECLARATION;
        }
        AS_SUCCESS
    }
}

// asCBuilder::GetObjectProperty
#[unsafe(export_name = "_ZN10asCBuilder17GetObjectPropertyER11asCDataTypePKc")]
pub(crate) unsafe extern "C" fn as_c_builder_get_object_property(
    this: Ptr,
    mut obj: Ptr,
    mut prop: Ptr,
) -> Ptr {
    unsafe {
        // TODO: optimize: Improve linear search
        let mut props: Ptr =
            (super::as_typeinfo::cast_to_object_type(super::as_datatype::info(obj)))
                .add(AS_C_OBJECT_TYPE_PROPERTIES);
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(props)) {
                {
                    if (super::as_string::eq_c(
                        (*array::Array::<Ptr>::at(props, n).cast::<Ptr>())
                            .add(AS_C_OBJECT_PROPERTY_NAME),
                        prop,
                    )) {
                        if ((*((*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_ACCESS_MASK))
                        .cast::<u32>()
                            & *((*array::Array::<Ptr>::at(props, n).cast::<Ptr>())
                                .add(AS_C_OBJECT_PROPERTY_ACCESS_MASK))
                            .cast::<u32>())
                            != 0u32)
                        {
                            return *array::Array::<Ptr>::at(props, n).cast::<Ptr>();
                        } else {
                            return null_mut::<u8>();
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        null_mut::<u8>()
    }
}

// asCBuilder::DoesGlobalPropertyExist
#[unsafe(export_name = "_ZN10asCBuilder23DoesGlobalPropertyExistEPKcP12asSNameSpacePP17asCGlobalPropertyPP26sGlobalVariableDescriptionPb")]
pub(crate) unsafe extern "C" fn as_c_builder_does_global_property_exist(
    this: Ptr,
    mut prop: Ptr,
    mut ns: Ptr,
    mut out_prop: Ptr,
    mut out_desc: Ptr,
    mut is_app_prop: Ptr,
) -> bool {
    unsafe {
        if (!out_prop.is_null()) {
            *out_prop.cast::<Ptr>() = null_mut::<u8>();
        }
        if (!out_desc.is_null()) {
            *out_desc.cast::<Ptr>() = null_mut::<u8>();
        }
        if (!is_app_prop.is_null()) {
            *is_app_prop.cast::<bool>() = false;
        }
        // Check application registered properties
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::from_c(dst, prop);
        });
        let mut glob_prop: Ptr = super::symbols::first(
            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS),
            ns,
            name,
        );
        if (!glob_prop.is_null()) {
            if (!is_app_prop.is_null()) {
                *is_app_prop.cast::<bool>() = true;
            }
            if (!out_prop.is_null()) {
                *out_prop.cast::<Ptr>() = glob_prop;
            }
            return true;
        }
        // Check properties being compiled now
        let mut desc: Ptr = {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            super::symbols::first(
                this.add(AS_C_BUILDER_GLOB_VARIABLES),
                ns,
                tmp.create(|dst| {
                    super::as_string::from_c(dst, prop);
                }),
            )
        };
        if (!desc.is_null()
            && !(*desc
                .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_ENUM_VALUE)
                .cast::<bool>()))
        {
            if (!out_prop.is_null()) {
                *out_prop.cast::<Ptr>() = *desc
                    .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                    .cast::<Ptr>();
            }
            if (!out_desc.is_null()) {
                *out_desc.cast::<Ptr>() = desc;
            }
            return true;
        }
        // Check previously compiled global variables
        if (!(*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).is_null()) {
            {
                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                glob_prop = super::symbols::first(
                    (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_GLOBALS),
                    ns,
                    tmp_2.create(|dst| {
                        super::as_string::from_c(dst, prop);
                    }),
                );
            }
            if (!glob_prop.is_null()) {
                if (!out_prop.is_null()) {
                    *out_prop.cast::<Ptr>() = glob_prop;
                }
                return true;
            }
        }
        false
    }
}

// asCBuilder::GetGlobalProperty
#[unsafe(export_name = "_ZN10asCBuilder17GetGlobalPropertyEPKcP12asSNameSpacePbS4_PmS4_")]
pub(crate) unsafe extern "C" fn as_c_builder_get_global_property(
    this: Ptr,
    mut prop: Ptr,
    mut ns: Ptr,
    mut is_compiled: Ptr,
    mut is_pure_constant: Ptr,
    mut constant_value: Ptr,
    mut is_app_prop: Ptr,
) -> Ptr {
    unsafe {
        if (!is_compiled.is_null()) {
            *is_compiled.cast::<bool>() = true;
        }
        if (!is_pure_constant.is_null()) {
            *is_pure_constant.cast::<bool>() = false;
        }
        if (!is_app_prop.is_null()) {
            *is_app_prop.cast::<bool>() = false;
        }
        if (!constant_value.is_null()) {
            *constant_value.cast::<u64>() = (0i32 as u64);
        }
        let mut glob_prop: Ptr = null_mut::<u8>();
        let mut glob_desc: Ptr = null_mut::<u8>();
        if (self::as_c_builder_does_global_property_exist(
            this,
            prop,
            ns,
            (&raw mut glob_prop).cast::<u8>(),
            (&raw mut glob_desc).cast::<u8>(),
            is_app_prop,
        )) {
            if (!glob_desc.is_null()) {
                // The property was declared in this build call, check if it has been compiled successfully already
                if (!is_compiled.is_null()) {
                    *is_compiled.cast::<bool>() = *glob_desc
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_COMPILED)
                        .cast::<bool>();
                }
                if (!is_pure_constant.is_null()) {
                    *is_pure_constant.cast::<bool>() = *glob_desc
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_PURE_CONSTANT)
                        .cast::<bool>();
                }
                if (!constant_value.is_null()) {
                    *constant_value.cast::<u64>() = *glob_desc
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_CONSTANT_VALUE)
                        .cast::<u64>();
                }
            } else {
                if (!is_app_prop.is_null()) {
                    // Don't return the property if the module doesn't have access to it
                    if (!((*((*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                        .add(AS_C_MODULE_ACCESS_MASK))
                    .cast::<u32>()
                        & *glob_prop
                            .add(AS_C_GLOBAL_PROPERTY_ACCESS_MASK)
                            .cast::<u32>())
                        != 0u32))
                    {
                        glob_prop = null_mut::<u8>();
                    }
                }
            }
            return glob_prop;
        }
        null_mut::<u8>()
    }
}

// asCBuilder::ParseFunctionDeclaration
#[unsafe(export_name = "_ZN10asCBuilder24ParseFunctionDeclarationEP13asCObjectTypePKcP17asCScriptFunctionbP8asCArrayIbEPbP12asSNameSpacePP13asCScriptNodePS1_")]
pub(crate) unsafe extern "C" fn as_c_builder_parse_function_declaration(
    this: Ptr,
    mut obj_type: Ptr,
    mut decl: Ptr,
    mut func: Ptr,
    mut is_system_function: bool,
    mut param_auto_handles: Ptr,
    mut return_auto_handle: Ptr,
    mut ns: Ptr,
    mut list_pattern: Ptr,
    mut out_parent_class: Ptr,
) -> i32 {
    unsafe {
        if (!list_pattern.is_null()) {
            *list_pattern.cast::<Ptr>() = null_mut::<u8>();
        }
        if (!out_parent_class.is_null()) {
            *out_parent_class.cast::<Ptr>() = null_mut::<u8>();
        }
        self::as_c_builder_reset(this);
        let mut source_storage = std::pin::pin!(Storage::<88>::new(Some(
            super::as_scriptcode::dispose_as_c_script_code
        )));
        let source = source_storage.create(|dst| {
            super::as_scriptcode::construct_as_c_script_code(dst);
        });
        super::as_scriptcode::as_c_script_code_set_code(
            source,
            c_text(c"System function"),
            decl,
            true,
        );
        let mut parser_storage = std::pin::pin!(Storage::<96>::new(Some(
            super::as_parser::dispose_as_c_parser
        )));
        let parser = parser_storage.create(|dst| {
            super::as_parser::construct_as_c_parser(dst, this);
        });
        let mut r: i32 = super::as_parser::as_c_parser_parse_function_definition(
            parser,
            source,
            !list_pattern.is_null(),
        );
        if (r < 0i32) {
            return AS_INVALID_DECLARATION;
        }
        let mut node: Ptr = super::as_parser::as_c_parser_get_script_node(parser);
        // Determine scope
        let mut n: Ptr = *((*((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
            .add(AS_C_SCRIPT_NODE_NEXT))
        .cast::<Ptr>())
        .add(AS_C_SCRIPT_NODE_NEXT))
        .cast::<Ptr>();
        let mut parent_class: Ptr = null_mut::<u8>();
        *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() =
            self::as_c_builder_get_name_space_from_node(
                this,
                n,
                source,
                ns,
                (&raw mut n).cast::<u8>(),
                (&raw mut parent_class).cast::<u8>(),
            );
        if ((*func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>()).is_null()
            && parent_class.is_null())
        {
            return AS_INVALID_DECLARATION;
        }
        if (!parent_class.is_null()
            && (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() != AS_FUNC_FUNCDEF))
        {
            return AS_INVALID_DECLARATION;
        }
        if (!out_parent_class.is_null()) {
            *out_parent_class.cast::<Ptr>() = parent_class;
        }
        // Find name
        super::as_string::assign(
            func.add(AS_C_SCRIPT_FUNCTION_NAME),
            array_element::<1>(
                *source.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
            ),
            *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
        );
        // Initialize a script function object for registration
        let mut auto_handle: bool = false;
        // Scoped reference types are allowed to use handle when returned from application functions
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                tmp.create(|dst| {
                    self::as_c_builder_create_data_type_from_node(
                        dst,
                        this,
                        *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>(),
                        source,
                        (if !obj_type.is_null() {
                            *obj_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()
                        } else {
                            ns
                        }),
                        true,
                        (if !parent_class.is_null() {
                            parent_class
                        } else {
                            obj_type
                        }),
                        true,
                        NULL,
                    );
                }),
            );
        }
        {
            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                tmp_2.create(|dst| {
                    self::as_c_builder_modify_data_type_from_node(
                        dst,
                        this,
                        func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                        *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                            .add(AS_C_SCRIPT_NODE_NEXT))
                        .cast::<Ptr>(),
                        source,
                        null_mut::<u8>(),
                        (&raw mut auto_handle).cast::<u8>(),
                    );
                }),
            );
        }
        if (auto_handle
            && (!(super::as_datatype::object_handle(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE)))
                || super::as_datatype::reference(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE))))
        {
            return AS_INVALID_DECLARATION;
        }
        if (!return_auto_handle.is_null()) {
            *return_auto_handle.cast::<bool>() = auto_handle;
        }
        // Reference types cannot be returned by value from system functions
        if ((is_system_function
            && (!(super::as_datatype::info(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE))).is_null()
                && ((*((super::as_datatype::info(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE)))
                    .add(AS_C_TYPE_INFO_FLAGS))
                .cast::<u32>()
                    & AS_OBJ_REF)
                    != 0u32)))
            && !(super::as_datatype::reference(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE))
                || super::as_datatype::object_handle(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE))))
        {
            return AS_INVALID_DECLARATION;
        }
        // Count number of parameters
        let mut param_count: i32 = 0i32;
        let mut param_list: Ptr = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        n = *param_list.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        while (!n.is_null()) {
            param_count = param_count.wrapping_add(1i32);
            n = *((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
                .cast::<Ptr>();
            if (!n.is_null()
                && ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_IDENTIFIER as i32)))
            {
                n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
            if (!n.is_null()
                && ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_EXPRESSION as i32)))
            {
                n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
        }
        // Preallocate memory
        array::Array::<array::DataType>::allocate(
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            (param_count as u32),
            false,
        );
        array::Array::<array::Text>::set_length(
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
            (param_count as u32),
        );
        array::Array::<u32>::allocate(
            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            (param_count as u32),
            false,
        );
        array::Array::<Ptr>::allocate(
            func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
            (param_count as u32),
            false,
        );
        if (!param_auto_handles.is_null()) {
            array::Array::<u8>::allocate(param_auto_handles, (param_count as u32), false);
        }
        n = *param_list.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        let mut index: u32 = (0i32 as u32);
        while (!n.is_null()) {
            let mut in_out_flags: u32 = 0u32;
            let mut type_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            let type_value = type_value_storage.create(|dst| {
                self::as_c_builder_create_data_type_from_node(
                    dst,
                    this,
                    n,
                    source,
                    (if !obj_type.is_null() {
                        *obj_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()
                    } else {
                        ns
                    }),
                    false,
                    (if !parent_class.is_null() {
                        parent_class
                    } else {
                        obj_type
                    }),
                    true,
                    NULL,
                );
            });
            {
                let mut tmp_3 =
                    std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                super::as_datatype::as_c_data_type_assign(
                    type_value,
                    tmp_3.create(|dst| {
                        self::as_c_builder_modify_data_type_from_node(
                            dst,
                            this,
                            type_value,
                            *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>(),
                            source,
                            (&raw mut in_out_flags).cast::<u8>(),
                            (&raw mut auto_handle).cast::<u8>(),
                        );
                    }),
                );
            }
            // Reference types cannot be passed by value to system functions
            if ((is_system_function
                && (!super::as_datatype::info(type_value).is_null()
                    && ((*super::as_datatype::info(type_value)
                        .add(AS_C_TYPE_INFO_FLAGS)
                        .cast::<u32>()
                        & AS_OBJ_REF)
                        != 0u32)))
                && !(super::as_datatype::reference(type_value)
                    || super::as_datatype::object_handle(type_value)))
            {
                return AS_INVALID_DECLARATION;
            }
            // Store the parameter type
            array::Array::<array::DataType>::push_last(
                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                type_value,
            );
            array::Array::<u32>::push_last(
                func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                (&raw mut in_out_flags).cast::<u8>(),
            );
            // Don't permit void parameters
            if ((super::as_datatype::token(type_value) as i32) == (TT_VOID as i32)) {
                return AS_INVALID_DECLARATION;
            }
            if (auto_handle
                && (!super::as_datatype::object_handle(type_value)
                    || super::as_datatype::reference(type_value)))
            {
                return AS_INVALID_DECLARATION;
            }
            if (!param_auto_handles.is_null()) {
                array::Array::<u8>::push_last(
                    param_auto_handles,
                    (&raw mut auto_handle).cast::<u8>(),
                );
            }
            // Make sure that var type parameters are references
            if (((super::as_datatype::token(type_value) as i32) == (TT_QUESTION as i32))
                && !super::as_datatype::reference(type_value))
            {
                return AS_INVALID_DECLARATION;
            }
            // Move to next parameter
            n = *((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
                .cast::<Ptr>();
            if (!n.is_null()
                && ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_IDENTIFIER as i32)))
            {
                {
                    let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    super::as_string::assign_move(
                        array::Array::<array::Text>::at(
                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                            index,
                        ),
                        tmp_4.create(|dst| {
                            super::as_string::from_bytes(
                                dst,
                                array_element::<1>(
                                    *source.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                                    *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                                ),
                                *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                            );
                        }),
                    );
                }
                n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
            index = index.wrapping_add(1u32);
            if (!n.is_null()
                && ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_EXPRESSION as i32)))
            {
                // Strip out white space and comments to better share the string
                let mut default_arg_str: Ptr = {
                    let placement = as_memory::allocate(24u64);
                    super::as_string::init(placement);
                    placement
                };
                if (!default_arg_str.is_null()) {
                    {
                        let mut tmp_5 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        super::as_string::assign_move(
                            default_arg_str,
                            tmp_5.create(|dst| {
                                self::as_c_builder_get_clean_expression_string(
                                    dst, this, n, source,
                                );
                            }),
                        );
                    }
                    array::Array::<Ptr>::push_last(
                        func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                        (&raw mut default_arg_str).cast::<u8>(),
                    );
                }
                n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            } else {
                {
                    let mut tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                    array::Array::<Ptr>::push_last(
                        func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                        tmp_6.put(null_mut::<u8>()),
                    );
                }
            }
        }
        // Set the read-only flag if const is declared after parameter list
        n = *param_list.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        if ((!n.is_null()
            && ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                == (SN_UNDEFINED as i32)))
            && ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CONST as i32)))
        {
            if obj_type.is_null() {
                return AS_INVALID_DECLARATION;
            }
            super::as_scriptfunction::set_trait::<4>(func, true);
            n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        } else {
            super::as_scriptfunction::set_trait::<4>(func, false);
        }
        // If the caller expects a list pattern, check for the existence, else report an error if not
        if (!list_pattern.is_null()) {
            if (n.is_null()
                || ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    != (SN_LIST_PATTERN as i32)))
            {
                return AS_INVALID_DECLARATION;
            } else {
                *list_pattern.cast::<Ptr>() = n;
                super::as_scriptnode::as_c_script_node_disconnect_parent(n);
            }
        } else {
            if (!n.is_null()) {
                return AS_INVALID_DECLARATION;
            }
        }
        // Make sure the default args are declared correctly
        self::as_c_builder_validate_default_args(this, source, node, func);
        if ((*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() > 0i32)
            || (*this.add(AS_C_BUILDER_NUM_WARNINGS).cast::<i32>() > 0i32))
        {
            return AS_INVALID_DECLARATION;
        }
        0i32
    }
}

// asCBuilder::ParseVariableDeclaration
#[unsafe(export_name = "_ZN10asCBuilder24ParseVariableDeclarationEPKcP12asSNameSpaceR9asCStringRS3_R11asCDataType")]
pub(crate) unsafe extern "C" fn as_c_builder_parse_variable_declaration(
    this: Ptr,
    mut decl: Ptr,
    mut implicit_namespace: Ptr,
    mut out_name: Ptr,
    mut out_namespace: Ptr,
    mut out_dt: Ptr,
) -> i32 {
    unsafe {
        self::as_c_builder_reset(this);
        let mut source_storage = std::pin::pin!(Storage::<88>::new(Some(
            super::as_scriptcode::dispose_as_c_script_code
        )));
        let source = source_storage.create(|dst| {
            super::as_scriptcode::construct_as_c_script_code(dst);
        });
        super::as_scriptcode::as_c_script_code_set_code(
            source,
            c_text(c"Variable declaration"),
            decl,
            true,
        );
        let mut parser_storage = std::pin::pin!(Storage::<96>::new(Some(
            super::as_parser::dispose_as_c_parser
        )));
        let parser = parser_storage.create(|dst| {
            super::as_parser::construct_as_c_parser(dst, this);
        });
        let mut r: i32 = super::as_parser::as_c_parser_parse_property_declaration(parser, source);
        if (r < 0i32) {
            return AS_INVALID_DECLARATION;
        }
        let mut node: Ptr = super::as_parser::as_c_parser_get_script_node(parser);
        // Determine the scope from declaration
        let mut n: Ptr = *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
            .add(AS_C_SCRIPT_NODE_NEXT))
        .cast::<Ptr>();
        // TODO: child funcdef: The parentType will be set if the scope is actually a type rather than a namespace
        *out_namespace.cast::<Ptr>() = self::as_c_builder_get_name_space_from_node(
            this,
            n,
            source,
            implicit_namespace,
            (&raw mut n).cast::<u8>(),
            NULL,
        );
        if (*out_namespace.cast::<Ptr>()).is_null() {
            return AS_INVALID_DECLARATION;
        }
        // Find name
        super::as_string::assign(
            out_name,
            array_element::<1>(
                *source.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
            ),
            *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
        );
        // Initialize a script variable object for registration
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                out_dt,
                tmp.create(|dst| {
                    self::as_c_builder_create_data_type_from_node(
                        dst,
                        this,
                        *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>(),
                        source,
                        implicit_namespace,
                        false,
                        NULL,
                        true,
                        NULL,
                    );
                }),
            );
        }
        if ((*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() > 0i32)
            || (*this.add(AS_C_BUILDER_NUM_WARNINGS).cast::<i32>() > 0i32))
        {
            return AS_INVALID_DECLARATION;
        }
        0i32
    }
}

// asCBuilder::CheckNameConflictMember
#[unsafe(export_name = "_ZN10asCBuilder23CheckNameConflictMemberEP11asCTypeInfoPKcP13asCScriptNodeP13asCScriptCodeb")]
pub(crate) unsafe extern "C" fn as_c_builder_check_name_conflict_member(
    this: Ptr,
    mut t: Ptr,
    mut name: Ptr,
    mut node: Ptr,
    mut code: Ptr,
    mut is_property: bool,
) -> i32 {
    unsafe {
        let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(t);
        if ot.is_null() {
            return 0i32;
        }
        // TODO: optimize: Improve linear search
        let mut props: Ptr = ot.add(AS_C_OBJECT_TYPE_PROPERTIES);
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(props)) {
                {
                    if (super::as_string::eq_c(
                        (*array::Array::<Ptr>::at(props, n).cast::<Ptr>())
                            .add(AS_C_OBJECT_PROPERTY_NAME),
                        name,
                    )) {
                        if (!code.is_null()) {
                            let mut str_value_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let str_value = str_value_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                str_value,
                                c_text(c"Name conflict. '%s' is an object property."),
                                name,
                            );
                            self::as_c_builder_write_error(this, str_value, code, node);
                        }
                        return 1i32.wrapping_neg();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        let mut funcdefs: Ptr = ot.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS);
        {
            let mut n_2: u32 = (0i32 as u32);
            while (n_2 < array::get_length(funcdefs)) {
                {
                    if (super::as_string::eq_c(
                        (*array::Array::<Ptr>::at(funcdefs, n_2).cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_NAME),
                        name,
                    )) {
                        if (!code.is_null()) {
                            let mut str_value_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let str_value_2 = str_value_2_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                str_value_2,
                                c_text(c"Name conflict. '%s' is a funcdef."),
                                name,
                            );
                            self::as_c_builder_write_error(this, str_value_2, code, node);
                        }
                        return 1i32.wrapping_neg();
                    }
                }
                n_2 = n_2.wrapping_add(1u32);
            }
        }
        // Property names must be checked against method names
        if is_property {
            let mut methods_storage =
                std::pin::pin!(Storage::<32>::new(Some(array::Array::<i32>::destroy)));
            let methods = methods_storage.create(|dst| {
                array::Array::<i32>::copy(dst, ot.add(AS_C_OBJECT_TYPE_METHODS));
            });
            {
                let mut n_3: u32 = (0i32 as u32);
                while (n_3 < array::get_length(methods)) {
                    {
                        if (super::as_string::eq_c(
                            (*(array::Array::<Ptr>::at(
                                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                (*array::Array::<i32>::at(methods, n_3).cast::<i32>() as u32),
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_SCRIPT_FUNCTION_NAME),
                            name,
                        )) {
                            if (!code.is_null()) {
                                let mut str_value_3_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                let str_value_3 = str_value_3_storage.create(|dst| {
                                    super::as_string::init(dst);
                                });
                                super::as_string::format_name(
                                    str_value_3,
                                    c_text(c"Name conflict. '%s' is a class method."),
                                    name,
                                );
                                self::as_c_builder_write_error(this, str_value_3, code, node);
                            }
                            return 1i32.wrapping_neg();
                        }
                    }
                    n_3 = n_3.wrapping_add(1u32);
                }
            }
        }
        0i32
    }
}

// asCBuilder::CheckNameConflict
#[unsafe(export_name = "_ZN10asCBuilder17CheckNameConflictEPKcP13asCScriptNodeP13asCScriptCodeP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_check_name_conflict(
    this: Ptr,
    mut name: Ptr,
    mut node: Ptr,
    mut code: Ptr,
    mut ns: Ptr,
) -> i32 {
    unsafe {
        // Check against registered object types
        // TODO: Must check against registered funcdefs too
        if ({
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            !super::as_scriptengine::as_c_script_engine_get_registered_type(
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                tmp.create(|dst| {
                    super::as_string::from_c(dst, name);
                }),
                ns,
            )
            .is_null()
        }) {
            if (!code.is_null()) {
                let mut str_value_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value = str_value_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    str_value,
                    c_text(c"Name conflict. '%s' is an extended data type."),
                    name,
                );
                self::as_c_builder_write_error(this, str_value, code, node);
            }
            return 1i32.wrapping_neg();
        }
        // Check against global properties
        if self::as_c_builder_does_global_property_exist(this, name, ns, NULL, NULL, NULL) {
            if (!code.is_null()) {
                let mut str_value_2_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value_2 = str_value_2_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    str_value_2,
                    c_text(c"Name conflict. '%s' is a global property."),
                    name,
                );
                self::as_c_builder_write_error(this, str_value_2, code, node);
            }
            return 1i32.wrapping_neg();
        }
        // Check against class types
        let mut n: u32 = 0u32;
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_CLASS_DECLARATIONS))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_CLASS_DECLARATIONS), n))
                            .cast::<Ptr>())
                        .add(S_CLASS_DECLARATION_NAME),
                        name,
                    ) && (*((*((*(array::Array::<Ptr>::at(
                        this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                        n,
                    ))
                    .cast::<Ptr>())
                    .add(S_CLASS_DECLARATION_TYPE_INFO))
                    .cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                    .cast::<Ptr>()
                        == ns))
                    {
                        if (!code.is_null()) {
                            let mut str_value_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let str_value_3 = str_value_3_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                str_value_3,
                                c_text(c"Name conflict. '%s' is a class."),
                                name,
                            );
                            self::as_c_builder_write_error(this, str_value_3, code, node);
                        }
                        return 1i32.wrapping_neg();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Check against named types
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_NAMED_TYPE_DECLARATIONS))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(
                            this.add(AS_C_BUILDER_NAMED_TYPE_DECLARATIONS),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(S_CLASS_DECLARATION_NAME),
                        name,
                    ) && (*((*((*(array::Array::<Ptr>::at(
                        this.add(AS_C_BUILDER_NAMED_TYPE_DECLARATIONS),
                        n,
                    ))
                    .cast::<Ptr>())
                    .add(S_CLASS_DECLARATION_TYPE_INFO))
                    .cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                    .cast::<Ptr>()
                        == ns))
                    {
                        if (!code.is_null()) {
                            let mut str_value_4_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let str_value_4 = str_value_4_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                str_value_4,
                                c_text(c"Name conflict. '%s' is a named type."),
                                name,
                            );
                            self::as_c_builder_write_error(this, str_value_4, code, node);
                        }
                        return 1i32.wrapping_neg();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Must check for name conflicts with funcdefs
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_FUNC_DEFS))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNC_DEFS), n))
                            .cast::<Ptr>())
                        .add(S_FUNC_DEF_NAME),
                        name,
                    ) && (*((*(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_FUNC_DEFS),
                        (*((*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_FUNC_DEFS), n))
                            .cast::<Ptr>())
                        .add(S_FUNC_DEF_IDX))
                        .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                    .cast::<Ptr>()
                        == ns))
                    {
                        if (!code.is_null()) {
                            let mut str_value_5_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let str_value_5 = str_value_5_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                str_value_5,
                                c_text(c"Name conflict. '%s' is a funcdef."),
                                name,
                            );
                            self::as_c_builder_write_error(this, str_value_5, code, node);
                        }
                        return 1i32.wrapping_neg();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Check against mixin classes
        if (!self::as_c_builder_get_mixin_class(this, name, ns).is_null()) {
            if (!code.is_null()) {
                let mut str_value_6_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value_6 = str_value_6_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    str_value_6,
                    c_text(c"Name conflict. '%s' is a mixin class."),
                    name,
                );
                self::as_c_builder_write_error(this, str_value_6, code, node);
            }
            return 1i32.wrapping_neg();
        }
        0i32
    }
}

// asCBuilder::GetMixinClass
#[unsafe(export_name = "_ZN10asCBuilder13GetMixinClassEPKcP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_get_mixin_class(
    this: Ptr,
    mut name: Ptr,
    mut ns: Ptr,
) -> Ptr {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_MIXIN_CLASSES))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_MIXIN_CLASSES), n))
                            .cast::<Ptr>())
                        .add(S_MIXIN_CLASS_NAME),
                        name,
                    ) && (*((*(array::Array::<Ptr>::at(
                        this.add(AS_C_BUILDER_MIXIN_CLASSES),
                        n,
                    ))
                    .cast::<Ptr>())
                    .add(S_MIXIN_CLASS_NS))
                    .cast::<Ptr>()
                        == ns))
                    {
                        return *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_MIXIN_CLASSES), n))
                            .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        null_mut::<u8>()
    }
}

// asCBuilder::RegisterFuncDef
#[unsafe(export_name = "_ZN10asCBuilder15RegisterFuncDefEP13asCScriptNodeP13asCScriptCodeP12asSNameSpaceP13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_builder_register_func_def(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut ns: Ptr,
    mut parent: Ptr,
) -> i32 {
    unsafe {
        // Skip leading 'shared' and 'external' keywords
        let mut n: Ptr = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        while ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32) == (SN_IDENTIFIER as i32))
        {
            n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }

        n = *((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
            .cast::<Ptr>();
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        super::as_string::assign(
            name,
            array_element::<1>(
                *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
            ),
            *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
        );
        // Check for name conflict with other types
        if (!ns.is_null()) {
            let mut r: i32 = self::as_c_builder_check_name_conflict(
                this,
                super::as_string::address(name),
                node,
                file,
                ns,
            );
            if (AS_SUCCESS != r) {
                super::as_scriptnode::as_c_script_node_destroy(
                    node,
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                );
                return r;
            }
        } else {
            let mut r_2: i32 = self::as_c_builder_check_name_conflict_member(
                this,
                parent,
                super::as_string::address(name),
                node,
                file,
                false,
            );
            if (AS_SUCCESS != r_2) {
                super::as_scriptnode::as_c_script_node_destroy(
                    node,
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                );
                return r_2;
            }
        }
        let mut fd: Ptr = {
            let placement = as_memory::allocate(48u64);
            super::records::named::<48, 16>(placement);
            placement
        };
        if fd.is_null() {
            super::as_scriptnode::as_c_script_node_destroy(
                node,
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
            return AS_OUT_OF_MEMORY;
        }
        super::as_string::assign_copy(fd.add(S_FUNC_DEF_NAME), name);
        *fd.add(S_FUNC_DEF_NODE).cast::<Ptr>() = node;
        *fd.add(S_FUNC_DEF_SCRIPT).cast::<Ptr>() = file;
        *fd.add(S_FUNC_DEF_IDX).cast::<i32>() = super::as_module::as_c_module_add_func_def(
            *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
            name,
            ns,
            parent,
        );
        array::Array::<Ptr>::push_last(
            this.add(AS_C_BUILDER_FUNC_DEFS),
            (&raw mut fd).cast::<u8>(),
        );
        0i32
    }
}

// asCBuilder::CompleteFuncDef
#[unsafe(export_name = "_ZN10asCBuilder15CompleteFuncDefEP8sFuncDef")]
pub(crate) unsafe extern "C" fn as_c_builder_complete_func_def(this: Ptr, mut func_def: Ptr) {
    unsafe {
        let mut default_args_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let default_args = default_args_storage.create(|dst| {
            array::init(dst);
        });
        let mut func_traits_storage = std::pin::pin!(Storage::<4>::new(None));
        let func_traits = func_traits_storage.create(|dst| {
            super::candidate::init_traits(dst);
        });
        let mut fdt: Ptr = *(array::Array::<Ptr>::at(
            (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_FUNC_DEFS),
            (*func_def.add(S_FUNC_DEF_IDX).cast::<i32>() as u32),
        ))
        .cast::<Ptr>();

        let mut func: Ptr = *fdt.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>();
        let mut implicit_ns: Ptr =
            (if !(*func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>()).is_null() {
                *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>()
            } else {
                *((*fdt.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                .cast::<Ptr>()
            });
        self::as_c_builder_get_parsed_function_details(
            this,
            *func_def.add(S_FUNC_DEF_NODE).cast::<Ptr>(),
            *func_def.add(S_FUNC_DEF_SCRIPT).cast::<Ptr>(),
            *fdt.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>(),
            func_def.add(S_FUNC_DEF_NAME),
            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            default_args,
            func_traits,
            implicit_ns,
        );
        // There should not be any defaultArgs, but if there are any we need to delete them to avoid leaks
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(default_args)) {
                {
                    if (!(*array::Array::<Ptr>::at(default_args, n).cast::<Ptr>()).is_null()) {
                        let mut tmp: Ptr = *array::Array::<Ptr>::at(default_args, n).cast::<Ptr>();
                        super::as_string::destroy(
                            *array::Array::<Ptr>::at(default_args, n).cast::<Ptr>(),
                        );
                        as_memory::release(tmp);
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // All funcdefs are shared, unless one of the parameter types or return type is not shared
        let mut declared_shared: bool = super::candidate::test(func_traits, AS_TRAIT_SHARED);
        super::candidate::set(func_traits, AS_TRAIT_SHARED, true);
        if (!(super::as_datatype::info(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE))).is_null()
            && !(super::as_typeinfo::as_c_type_info_is_shared(super::as_datatype::info(
                func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            ))))
        {
            if declared_shared {
                let mut s_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let s = s_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    s,
                    c_text(c"Shared code cannot use non-shared type '%s'"),
                    super::as_string::address(
                        (super::as_datatype::info(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE)))
                            .add(AS_C_TYPE_INFO_NAME),
                    ),
                );
                {
                    let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_builder_write_error(
                        this,
                        tmp_2.create(|dst| {
                            super::as_string::from_c(dst, super::as_string::address(s));
                        }),
                        *func_def.add(S_FUNC_DEF_SCRIPT).cast::<Ptr>(),
                        *func_def.add(S_FUNC_DEF_NODE).cast::<Ptr>(),
                    );
                }
            }
            super::candidate::set(func_traits, AS_TRAIT_SHARED, false);
        }
        {
            let mut n_2: u32 = (0i32 as u32);
            while (super::candidate::test(func_traits, AS_TRAIT_SHARED)
                && (n_2 < array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))))
            {
                {
                    if (!(super::as_datatype::info(array::Array::<array::DataType>::at(
                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        n_2,
                    )))
                    .is_null()
                        && !(super::as_typeinfo::as_c_type_info_is_shared(
                            super::as_datatype::info(array::Array::<array::DataType>::at(
                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                n_2,
                            )),
                        )))
                    {
                        if declared_shared {
                            let mut s_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let s_2 = s_2_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                s_2,
                                c_text(c"Shared code cannot use non-shared type '%s'"),
                                super::as_string::address(
                                    (super::as_datatype::info(
                                        array::Array::<array::DataType>::at(
                                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                            n_2,
                                        ),
                                    ))
                                    .add(AS_C_TYPE_INFO_NAME),
                                ),
                            );
                            {
                                let mut tmp_3 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_builder_write_error(
                                    this,
                                    tmp_3.create(|dst| {
                                        super::as_string::from_c(
                                            dst,
                                            super::as_string::address(s_2),
                                        );
                                    }),
                                    *func_def.add(S_FUNC_DEF_SCRIPT).cast::<Ptr>(),
                                    *func_def.add(S_FUNC_DEF_NODE).cast::<Ptr>(),
                                );
                            }
                        }
                        super::candidate::set(func_traits, AS_TRAIT_SHARED, false);
                    }
                }
                n_2 = n_2.wrapping_add(1u32);
            }
        }
        super::as_scriptfunction::set_trait::<128>(
            func,
            super::candidate::test(func_traits, AS_TRAIT_SHARED),
        );
        // Check if there is another identical funcdef from another module and if so reuse that instead
        let mut found: bool = false;
        if super::dispatch::c_script_function_is_shared(func) {
            {
                let mut n_3: u32 = (0i32 as u32);
                'cycle_3: while (n_3
                    < array::get_length(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
                    ))
                {
                    'body_3: {
                        let mut fdt2: Ptr = *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
                            n_3,
                        ))
                        .cast::<Ptr>();
                        if (fdt2.is_null() || (fdt == fdt2)) {
                            break 'body_3;
                        }
                        if (!(super::dispatch::c_script_function_is_shared(
                            *fdt2.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>(),
                        ))) {
                            break 'body_3;
                        }
                        if ((super::as_string::eq(
                            fdt2.add(AS_C_TYPE_INFO_NAME),
                            fdt.add(AS_C_TYPE_INFO_NAME),
                        ) && (*fdt2.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()
                            == *fdt.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()))
                            && super::as_scriptfunction::as_c_script_function_is_signature_except_name_equal(
                                *fdt2.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>(),
                                func,
                            ))
                        {
                            // Replace our funcdef for the existing one
                            *func_def.add(S_FUNC_DEF_IDX).cast::<i32>() =
                                *((*fdt2.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_FUNCTION_ID))
                                .cast::<i32>();
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_FUNC_DEFS),
                                (array::Array::<Ptr>::index_of(
                                    (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_FUNC_DEFS),
                                    (&raw mut fdt).cast::<u8>(),
                                ) as u32),
                            ))
                            .cast::<Ptr>() = fdt2;
                            super::dispatch::c_type_info_add_ref_internal(fdt2);
                            array::Array::<Ptr>::remove_value(
                                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
                                (&raw mut fdt).cast::<u8>(),
                            );
                            super::dispatch::c_type_info_release_internal(fdt);
                            found = true;
                            break 'cycle_3;
                        }
                    }
                    n_3 = n_3.wrapping_add(1u32);
                }
            }
        }
        // If the funcdef was declared as external then the existing shared declaration must have been found
        if (super::candidate::test(func_traits, AS_TRAIT_EXTERNAL) && !found) {
            let mut str_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value = str_value_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_name(
                str_value,
                c_text(c"External shared entity '%s' not found"),
                super::as_string::address(func_def.add(S_FUNC_DEF_NAME)),
            );
            self::as_c_builder_write_error(
                this,
                str_value,
                *func_def.add(S_FUNC_DEF_SCRIPT).cast::<Ptr>(),
                *func_def.add(S_FUNC_DEF_NODE).cast::<Ptr>(),
            );
        }
        // Remember if the type was declared as external so the saved bytecode can be flagged accordingly
        if (super::candidate::test(func_traits, AS_TRAIT_EXTERNAL) && found) {
            array::Array::<Ptr>::push_last(
                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_EXTERNAL_TYPES),
                (*(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*func_def.add(S_FUNC_DEF_IDX).cast::<i32>() as u32),
                ))
                .cast::<Ptr>())
                .add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE),
            );
        }
    }
}

// asCBuilder::RegisterGlobalVar
#[unsafe(export_name = "_ZN10asCBuilder17RegisterGlobalVarEP13asCScriptNodeP13asCScriptCodeP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_register_global_var(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut ns: Ptr,
) -> i32 {
    unsafe {
        // Has the application disabled global vars?
        if (*(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
            .add(DISALLOW_GLOBAL_VARS))
        .cast::<bool>())
        {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_builder_write_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(
                            dst,
                            c_text(c"Global variables have been disabled by the application"),
                        );
                    }),
                    file,
                    node,
                );
            }
        }
        // What data type is it?
        let mut type_value_storage =
            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let type_value = type_value_storage.create(|dst| {
            self::as_c_builder_create_data_type_from_node(
                dst,
                this,
                *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>(),
                file,
                ns,
                false,
                NULL,
                true,
                NULL,
            );
        });
        if (!super::as_datatype::as_c_data_type_can_be_instantiated(type_value)) {
            let mut str_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value = str_value_storage.create(|dst| {
                super::as_string::init(dst);
            });
            if super::as_datatype::as_c_data_type_is_abstract_class(type_value) {
                {
                    let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    super::as_string::format_name(
                        str_value,
                        c_text(c"Abstract class '%s' cannot be instantiated"),
                        super::as_string::address(tmp_2.create(|dst| {
                            super::as_datatype::format_local(dst, type_value, ns);
                        })),
                    );
                }
            } else {
                if super::as_datatype::as_c_data_type_is_interface(type_value) {
                    {
                        let mut tmp_3 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        super::as_string::format_name(
                            str_value,
                            c_text(c"Interface '%s' cannot be instantiated"),
                            super::as_string::address(tmp_3.create(|dst| {
                                super::as_datatype::format_local(dst, type_value, ns);
                            })),
                        );
                    }
                } else {
                    {
                        let mut tmp_4 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        super::as_string::format_name(
                            str_value,
                            c_text(c"Data type can't be '%s'"),
                            super::as_string::address(tmp_4.create(|dst| {
                                super::as_datatype::format_local(dst, type_value, ns);
                            })),
                        );
                    }
                }
            }
            self::as_c_builder_write_error(this, str_value, file, node);
        }
        let mut n: Ptr = *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
            .add(AS_C_SCRIPT_NODE_NEXT))
        .cast::<Ptr>();
        while (!n.is_null()) {
            // Verify that the name isn't taken
            let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let name = name_storage.create(|dst| {
                super::as_string::from_bytes(
                    dst,
                    array_element::<1>(
                        *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                        *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                    ),
                    *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                );
            });
            self::as_c_builder_check_name_conflict(
                this,
                super::as_string::address(name),
                n,
                file,
                ns,
            );
            // Register the global variable
            let mut gvar: Ptr = {
                let placement = as_memory::allocate(104u64);
                super::records::typed::<104, 24, 56>(placement);
                placement
            };
            if gvar.is_null() {
                super::as_scriptnode::as_c_script_node_destroy(
                    node,
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                );
                return AS_OUT_OF_MEMORY;
            }
            *gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT).cast::<Ptr>() = file;
            super::as_string::assign_copy(gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_NAME), name);
            *gvar
                .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_COMPILED)
                .cast::<bool>() = false;
            super::as_datatype::as_c_data_type_assign(
                gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                type_value,
            );
            *gvar
                .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_ENUM_VALUE)
                .cast::<bool>() = false;
            *gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_NS).cast::<Ptr>() = ns;

            // Allocation is done when the variable is compiled, to allow for autos
            *gvar
                .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                .cast::<Ptr>() = null_mut::<u8>();
            *gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_INDEX).cast::<i32>() = 0i32;
            super::symbols::put::<80, 24>(this.add(AS_C_BUILDER_GLOB_VARIABLES), gvar);
            *gvar
                .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                .cast::<Ptr>() = n;
            n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            super::as_scriptnode::as_c_script_node_disconnect_parent(
                *gvar
                    .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                    .cast::<Ptr>(),
            );
            *gvar
                .add(S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE)
                .cast::<Ptr>() = null_mut::<u8>();
            if (!n.is_null()
                && ((((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_ASSIGNMENT as i32))
                    || ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                        == (SN_ARG_LIST as i32)))
                    || ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                        == (SN_INIT_LIST as i32))))
            {
                *gvar
                    .add(S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE)
                    .cast::<Ptr>() = n;
                n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                super::as_scriptnode::as_c_script_node_disconnect_parent(
                    *gvar
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE)
                        .cast::<Ptr>(),
                );
            }
        }
        super::as_scriptnode::as_c_script_node_destroy(
            node,
            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
        );
        0i32
    }
}

// asCBuilder::RegisterMixinClass
#[unsafe(export_name = "_ZN10asCBuilder18RegisterMixinClassEP13asCScriptNodeP13asCScriptCodeP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_register_mixin_class(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut ns: Ptr,
) -> i32 {
    unsafe {
        let mut cl: Ptr = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();

        let mut n: Ptr = *cl.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        // Skip potential 'final' and 'shared' tokens
        while (((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
            == (TT_IDENTIFIER as i32))
            && (super::as_scriptcode::as_c_script_code_token_equals(
                file,
                *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                c_text(c"final"),
            ) || super::as_scriptcode::as_c_script_code_token_equals(
                file,
                *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                c_text(c"shared"),
            )))
        {
            // Report error, because mixin class cannot be final or shared
            let mut msg_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let msg = msg_storage.create(|dst| {
                super::as_string::init(dst);
            });
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                super::as_string::format_name(
                    msg,
                    c_text(c"Mixin class cannot be declared as '%s'"),
                    super::as_string::address(tmp.create(|dst| {
                        super::as_string::from_bytes(
                            dst,
                            array_element::<1>(
                                *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                                *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                            ),
                            *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                        );
                    })),
                );
            }
            self::as_c_builder_write_error(this, msg, file, n);
            let mut tmp_2: Ptr = n;
            n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            // Remove the invalid node, so compilation can continue as if it wasn't there
            super::as_scriptnode::as_c_script_node_disconnect_parent(tmp_2);
            super::as_scriptnode::as_c_script_node_destroy(
                tmp_2,
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
        }
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::from_bytes(
                dst,
                array_element::<1>(
                    *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                    *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                ),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
            );
        });
        let mut r: i32 = 0i32;
        let mut c: i32 = 0i32;
        super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
            file,
            *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
            (&raw mut r).cast::<u8>(),
            (&raw mut c).cast::<u8>(),
        );
        self::as_c_builder_check_name_conflict(this, super::as_string::address(name), n, file, ns);
        let mut decl: Ptr = {
            let placement = as_memory::allocate(48u64);
            super::records::named::<48, 16>(placement);
            placement
        };
        if decl.is_null() {
            super::as_scriptnode::as_c_script_node_destroy(
                node,
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
            return AS_OUT_OF_MEMORY;
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_BUILDER_MIXIN_CLASSES),
            (&raw mut decl).cast::<u8>(),
        );
        super::as_string::assign_copy(decl.add(S_MIXIN_CLASS_NAME), name);
        *decl.add(S_MIXIN_CLASS_NS).cast::<Ptr>() = ns;
        *decl.add(S_MIXIN_CLASS_NODE).cast::<Ptr>() = cl;
        *decl.add(S_MIXIN_CLASS_SCRIPT).cast::<Ptr>() = file;
        // Clean up memory
        super::as_scriptnode::as_c_script_node_disconnect_parent(cl);
        super::as_scriptnode::as_c_script_node_destroy(
            node,
            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
        );
        // Check that the mixin class doesn't contain any child types
        // TODO: Add support for child types in mixin classes
        n = *cl.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        'cycle_2: while (!n.is_null()) {
            if ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32) == (SN_FUNC_DEF as i32)) {
                {
                    let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_builder_write_error(
                        this,
                        tmp_3.create(|dst| {
                            super::as_string::from_c(
                                dst,
                                c_text(c"Mixin classes cannot have child types"),
                            );
                        }),
                        file,
                        n,
                    );
                }
                break 'cycle_2;
            }
            n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        0i32
    }
}

// asCBuilder::RegisterClass
#[unsafe(export_name = "_ZN10asCBuilder13RegisterClassEP13asCScriptNodeP13asCScriptCodeP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_register_class(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut ns: Ptr,
) -> i32 {
    unsafe {
        let mut n: Ptr = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        let mut is_final: bool = false;
        let mut is_shared: bool = false;
        let mut is_abstract: bool = false;
        let mut is_external: bool = false;
        // Check the class modifiers
        'cycle_1: while ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
            == (TT_IDENTIFIER as i32))
        {
            if (super::as_scriptcode::as_c_script_code_token_equals(
                file,
                *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                c_text(c"final"),
            )) {
                if is_abstract {
                    {
                        let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_builder_write_error(
                            this,
                            tmp.create(|dst| {
                                super::as_string::from_c(
                                    dst,
                                    c_text(c"A class cannot be both abstract and final"),
                                );
                            }),
                            file,
                            n,
                        );
                    }
                } else {
                    if is_final {
                        let mut msg_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let msg = msg_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        {
                            let mut tmp_2 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            super::as_string::format_name(
                                msg,
                                c_text(c"Attribute '%s' informed multiple times"),
                                super::as_string::address(tmp_2.create(|dst| {
                                    super::as_string::from_bytes(
                                        dst,
                                        array_element::<1>(
                                            *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                                            *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>()
                                                as isize,
                                        ),
                                        *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                                    );
                                })),
                            );
                        }
                        self::as_c_builder_write_warning_2(this, msg, file, n);
                    }
                    is_final = true;
                }
            } else {
                if (super::as_scriptcode::as_c_script_code_token_equals(
                    file,
                    *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                    *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                    c_text(c"shared"),
                )) {
                    if is_shared {
                        let mut msg_2_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let msg_2 = msg_2_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        {
                            let mut tmp_3 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            super::as_string::format_name(
                                msg_2,
                                c_text(c"Attribute '%s' informed multiple times"),
                                super::as_string::address(tmp_3.create(|dst| {
                                    super::as_string::from_bytes(
                                        dst,
                                        array_element::<1>(
                                            *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                                            *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>()
                                                as isize,
                                        ),
                                        *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                                    );
                                })),
                            );
                        }
                        self::as_c_builder_write_warning_2(this, msg_2, file, n);
                    }
                    is_shared = true;
                } else {
                    if (super::as_scriptcode::as_c_script_code_token_equals(
                        file,
                        *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                        *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                        c_text(c"external"),
                    )) {
                        if is_external {
                            let mut msg_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let msg_3 = msg_3_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            {
                                let mut tmp_4 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                super::as_string::format_name(
                                    msg_3,
                                    c_text(c"Attribute '%s' informed multiple times"),
                                    super::as_string::address(tmp_4.create(|dst| {
                                        super::as_string::from_bytes(
                                            dst,
                                            array_element::<1>(
                                                *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                                                *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>()
                                                    as isize,
                                            ),
                                            *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                                        );
                                    })),
                                );
                            }
                            self::as_c_builder_write_warning_2(this, msg_3, file, n);
                        }
                        is_external = true;
                    } else {
                        if (super::as_scriptcode::as_c_script_code_token_equals(
                            file,
                            *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                            *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                            c_text(c"abstract"),
                        )) {
                            if is_final {
                                {
                                    let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_builder_write_error(
                                        this,
                                        tmp_5.create(|dst| {
                                            super::as_string::from_c(
                                                dst,
                                                c_text(
                                                    c"A class cannot be both abstract and final",
                                                ),
                                            );
                                        }),
                                        file,
                                        n,
                                    );
                                }
                            } else {
                                if is_abstract {
                                    let mut msg_4_storage = std::pin::pin!(Storage::<24>::new(
                                        Some(as_string::destroy)
                                    ));
                                    let msg_4 = msg_4_storage.create(|dst| {
                                        super::as_string::init(dst);
                                    });
                                    {
                                        let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(
                                            as_string::destroy
                                        )));
                                        super::as_string::format_name(
                                            msg_4,
                                            c_text(c"Attribute '%s' informed multiple times"),
                                            super::as_string::address(tmp_6.create(|dst| {
                                                super::as_string::from_bytes(
                                                    dst,
                                                    array_element::<1>(
                                                        *file
                                                            .add(AS_C_SCRIPT_CODE_CODE)
                                                            .cast::<Ptr>(),
                                                        *n.add(AS_C_SCRIPT_NODE_TOKEN_POS)
                                                            .cast::<u64>()
                                                            as isize,
                                                    ),
                                                    *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH)
                                                        .cast::<u64>(),
                                                );
                                            })),
                                        );
                                    }
                                    self::as_c_builder_write_warning_2(this, msg_4, file, n);
                                }
                                is_abstract = true;
                            }
                        } else {
                            // This is the name of the class
                            break 'cycle_1;
                        }
                    }
                }
            }
            n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::from_bytes(
                dst,
                array_element::<1>(
                    *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                    *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                ),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
            );
        });
        let mut r: i32 = 0i32;
        let mut c: i32 = 0i32;
        super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
            file,
            *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
            (&raw mut r).cast::<u8>(),
            (&raw mut c).cast::<u8>(),
        );
        self::as_c_builder_check_name_conflict(this, super::as_string::address(name), n, file, ns);
        let mut decl: Ptr = {
            let placement = as_memory::allocate(96u64);
            super::records::named::<96, 16>(placement);
            placement
        };
        if decl.is_null() {
            super::as_scriptnode::as_c_script_node_destroy(
                node,
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
            return AS_OUT_OF_MEMORY;
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
            (&raw mut decl).cast::<u8>(),
        );
        super::as_string::assign_copy(decl.add(S_CLASS_DECLARATION_NAME), name);
        *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>() = file;
        *decl.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>() = node;
        // External shared interfaces must not try to redefine the interface
        if (is_external
            && ((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null()
                || ((*((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
                    .add(AS_C_SCRIPT_NODE_TOKEN_TYPE))
                .cast::<u32>() as i32)
                    != (TT_END_STATEMENT as i32))))
        {
            let mut str_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value = str_value_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_name(
                str_value,
                c_text(c"External shared entity '%s' cannot redefine the original entity"),
                super::as_string::address(name),
            );
            self::as_c_builder_write_error(this, str_value, file, n);
        } else {
            if ((!is_external && !(*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null())
                && ((*((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
                    .add(AS_C_SCRIPT_NODE_TOKEN_TYPE))
                .cast::<u32>() as i32)
                    == (TT_END_STATEMENT as i32)))
            {
                let mut str_value_2_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value_2 = str_value_2_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    str_value_2,
                    c_text(c"Missing definition of '%s'"),
                    super::as_string::address(name),
                );
                self::as_c_builder_write_error(this, str_value_2, file, n);
            }
        }
        // If this type is shared and there already exist another shared
        // type of the same name, then that one should be used instead of
        // creating a new one.
        let mut st: Ptr = null_mut::<u8>();
        if is_shared {
            {
                let mut i: u32 = (0i32 as u32);
                'cycle_2: while (i < array::get_length(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                )) {
                    {
                        st = super::as_typeinfo::cast_to_object_type(
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                                i,
                            ))
                            .cast::<Ptr>(),
                        );
                        if ((((!st.is_null() && super::as_typeinfo::as_c_type_info_is_shared(st))
                            && super::as_string::eq(st.add(AS_C_TYPE_INFO_NAME), name))
                            && (*st.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() == ns))
                            && !super::as_objecttype::as_c_object_type_is_interface(st))
                        {
                            // We'll use the existing type
                            *decl
                                .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                                .cast::<bool>() = true;
                            *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>() = st;
                            array::Array::<Ptr>::push_last(
                                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_CLASS_TYPES),
                                (&raw mut st).cast::<u8>(),
                            );
                            super::dispatch::c_type_info_add_ref_internal(st);
                            break 'cycle_2;
                        }
                    }
                    i = i.wrapping_add(1u32);
                }
            }
        }
        // If the class was declared as external then it must have been compiled in a different module first
        if (is_external && (*decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>()).is_null()) {
            let mut str_value_3_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value_3 = str_value_3_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_name(
                str_value_3,
                c_text(c"External shared entity '%s' not found"),
                super::as_string::address(name),
            );
            self::as_c_builder_write_error(this, str_value_3, file, n);
        }
        // Remember if the class was declared as external so the saved bytecode can be flagged accordingly
        if is_external {
            array::Array::<Ptr>::push_last(
                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_EXTERNAL_TYPES),
                (&raw mut st).cast::<u8>(),
            );
        }
        if (!(*decl
            .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
            .cast::<bool>()))
        {
            // Create a new object type for this class
            st = {
                let placement = as_memory::allocate(488u64);
                ffi::init_as_c_object_type(placement, *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>());
                placement
            };
            if st.is_null() {
                return AS_OUT_OF_MEMORY;
            }
            // By default all script classes are marked as garbage collected.
            // Only after the complete structure and relationship between classes
            // is known, can the flag be cleared for those objects that truly cannot
            // form circular references. This is important because a template
            // callback may be called with a script class before the compilation
            // completes, and until it is known, the callback must assume the class
            // is garbage collected.
            *st.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() =
                ((((AS_OBJ_REF as i32) | (AS_OBJ_SCRIPT_OBJECT as i32)) | (AS_OBJ_GC as i32))
                    as u32);
            if is_shared {
                {
                    let place = st.add(AS_C_TYPE_INFO_FLAGS);
                    *place.cast::<u32>() = (*place.cast::<u32>() | AS_OBJ_SHARED);
                };
            }
            if is_final {
                {
                    let place = st.add(AS_C_TYPE_INFO_FLAGS);
                    *place.cast::<u32>() = (*place.cast::<u32>() | AS_OBJ_NOINHERIT);
                };
            }
            if is_abstract {
                {
                    let place = st.add(AS_C_TYPE_INFO_FLAGS);
                    *place.cast::<u32>() = (*place.cast::<u32>() | AS_OBJ_ABSTRACT);
                };
            }
            if ((*node.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_HANDLE as i32))
            {
                {
                    let place = st.add(AS_C_TYPE_INFO_FLAGS);
                    *place.cast::<u32>() = (*place.cast::<u32>() | AS_OBJ_IMPLICIT_HANDLE);
                };
            }
            *st.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() = (32u64 as i32);
            super::as_string::assign_copy(st.add(AS_C_TYPE_INFO_NAME), name);
            *st.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() = ns;
            *st.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() =
                *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>();
            array::Array::<Ptr>::push_last(
                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_CLASS_TYPES),
                (&raw mut st).cast::<u8>(),
            );
            if is_shared {
                array::Array::<Ptr>::push_last(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                    (&raw mut st).cast::<u8>(),
                );
                super::dispatch::c_type_info_add_ref_internal(st);
            }
            *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>() = st;
            // Use the default script class behaviours
            super::records::assign_behaviour(
                st.add(AS_C_OBJECT_TYPE_BEH),
                ((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS))
                .add(AS_C_OBJECT_TYPE_BEH),
            );
            // TODO: Move this to asCObjectType so that the asCRestore can reuse it
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*st.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*st.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*st.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*st.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*st.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*st.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*st.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*st.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_COPY)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*st.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*st.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
            // TODO: weak: Should not do this if the class has been declared with noweak
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*st.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
            // Skip to the content of the class
            while (!n.is_null()
                && ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_IDENTIFIER as i32)))
            {
                n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
        }
        // Register possible child types
        while (!n.is_null()) {
            node = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            if ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32) == (SN_FUNC_DEF as i32)) {
                super::as_scriptnode::as_c_script_node_disconnect_parent(n);
                if (!(*decl
                    .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                    .cast::<bool>()))
                {
                    self::as_c_builder_register_func_def(this, n, file, null_mut::<u8>(), st);
                } else {
                    // Destroy the node, since it won't be used
                    // TODO: Should verify that the funcdef is identical to the one in the existing shared class
                    super::as_scriptnode::as_c_script_node_destroy(
                        n,
                        *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    );
                }
            }
            n = node;
        }
        0i32
    }
}

// asCBuilder::RegisterInterface
#[unsafe(export_name = "_ZN10asCBuilder17RegisterInterfaceEP13asCScriptNodeP13asCScriptCodeP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_register_interface(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut ns: Ptr,
) -> i32 {
    unsafe {
        let mut n: Ptr = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        let mut is_shared: bool = false;
        let mut is_external: bool = false;
        'cycle_1: while ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
            == (SN_IDENTIFIER as i32))
        {
            if (super::as_scriptcode::as_c_script_code_token_equals(
                file,
                *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                c_text(c"shared"),
            )) {
                is_shared = true;
            } else {
                if (super::as_scriptcode::as_c_script_code_token_equals(
                    file,
                    *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                    *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                    c_text(c"external"),
                )) {
                    is_external = true;
                } else {
                    break 'cycle_1;
                }
            }
            n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        let mut r: i32 = 0i32;
        let mut c: i32 = 0i32;
        super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
            file,
            *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
            (&raw mut r).cast::<u8>(),
            (&raw mut c).cast::<u8>(),
        );
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        super::as_string::assign(
            name,
            array_element::<1>(
                *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
            ),
            *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
        );
        self::as_c_builder_check_name_conflict(this, super::as_string::address(name), n, file, ns);
        let mut decl: Ptr = {
            let placement = as_memory::allocate(96u64);
            super::records::named::<96, 16>(placement);
            placement
        };
        if decl.is_null() {
            super::as_scriptnode::as_c_script_node_destroy(
                node,
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
            return AS_OUT_OF_MEMORY;
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
            (&raw mut decl).cast::<u8>(),
        );
        super::as_string::assign_copy(decl.add(S_CLASS_DECLARATION_NAME), name);
        *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>() = file;
        *decl.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>() = node;
        // External shared interfaces must not try to redefine the interface
        if (is_external
            && ((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null()
                || ((*((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
                    .add(AS_C_SCRIPT_NODE_TOKEN_TYPE))
                .cast::<u32>() as i32)
                    != (TT_END_STATEMENT as i32))))
        {
            let mut str_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value = str_value_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_name(
                str_value,
                c_text(c"External shared entity '%s' cannot redefine the original entity"),
                super::as_string::address(name),
            );
            self::as_c_builder_write_error(this, str_value, file, n);
        } else {
            if ((!is_external && !(*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null())
                && ((*((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
                    .add(AS_C_SCRIPT_NODE_TOKEN_TYPE))
                .cast::<u32>() as i32)
                    == (TT_END_STATEMENT as i32)))
            {
                let mut str_value_2_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value_2 = str_value_2_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    str_value_2,
                    c_text(c"Missing definition of '%s'"),
                    super::as_string::address(name),
                );
                self::as_c_builder_write_error(this, str_value_2, file, n);
            }
        }
        // If this type is shared and there already exist another shared
        // type of the same name, then that one should be used instead of
        // creating a new one.
        if is_shared {
            {
                let mut i: u32 = (0i32 as u32);
                while (i < array::get_length(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                )) {
                    {
                        let mut st: Ptr = super::as_typeinfo::cast_to_object_type(
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                                i,
                            ))
                            .cast::<Ptr>(),
                        );
                        if ((((!st.is_null() && super::as_typeinfo::as_c_type_info_is_shared(st))
                            && super::as_string::eq(st.add(AS_C_TYPE_INFO_NAME), name))
                            && (*st.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() == ns))
                            && super::as_objecttype::as_c_object_type_is_interface(st))
                        {
                            // We'll use the existing type
                            *decl
                                .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                                .cast::<bool>() = true;
                            *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>() = st;
                            array::Array::<Ptr>::push_last(
                                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_CLASS_TYPES),
                                (&raw mut st).cast::<u8>(),
                            );
                            super::dispatch::c_type_info_add_ref_internal(st);
                            // Remember if the interface was declared as external so the saved bytecode can be flagged accordingly
                            if is_external {
                                array::Array::<Ptr>::push_last(
                                    (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_EXTERNAL_TYPES),
                                    (&raw mut st).cast::<u8>(),
                                );
                            }
                            return 0i32;
                        }
                    }
                    i = i.wrapping_add(1u32);
                }
            }
        }
        // If the interface was declared as external then it must have been compiled in a different module first
        if is_external {
            let mut str_value_3_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value_3 = str_value_3_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_name(
                str_value_3,
                c_text(c"External shared entity '%s' not found"),
                super::as_string::address(name),
            );
            self::as_c_builder_write_error(this, str_value_3, file, n);
        }
        // Register the object type for the interface
        let mut st_2: Ptr = {
            let placement = as_memory::allocate(488u64);
            ffi::init_as_c_object_type(placement, *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>());
            placement
        };
        if st_2.is_null() {
            return AS_OUT_OF_MEMORY;
        }
        *st_2.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() =
            (((AS_OBJ_REF as i32) | (AS_OBJ_SCRIPT_OBJECT as i32)) as u32);
        if is_shared {
            {
                let place = st_2.add(AS_C_TYPE_INFO_FLAGS);
                *place.cast::<u32>() = (*place.cast::<u32>() | AS_OBJ_SHARED);
            };
        }
        *st_2.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() = 0i32;
        super::as_string::assign_copy(st_2.add(AS_C_TYPE_INFO_NAME), name);
        *st_2.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() = ns;
        *st_2.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() =
            *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>();
        array::Array::<Ptr>::push_last(
            (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_CLASS_TYPES),
            (&raw mut st_2).cast::<u8>(),
        );
        if is_shared {
            array::Array::<Ptr>::push_last(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                (&raw mut st_2).cast::<u8>(),
            );
            super::dispatch::c_type_info_add_ref_internal(st_2);
        }
        *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>() = st_2;
        // Use the default script class behaviours
        *st_2
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
            .cast::<i32>() = 0i32;
        *st_2
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
            .cast::<i32>() = *((((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS))
        .add(AS_C_OBJECT_TYPE_BEH))
        .add(AS_S_TYPE_BEHAVIOUR_ADDREF))
        .cast::<i32>();
        super::as_scriptfunction::as_c_script_function_add_ref_internal(
            *(array::Array::<Ptr>::at(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*st_2
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>(),
        );
        *st_2
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
            .cast::<i32>() = *((((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS))
        .add(AS_C_OBJECT_TYPE_BEH))
        .add(AS_S_TYPE_BEHAVIOUR_RELEASE))
        .cast::<i32>();
        super::as_scriptfunction::as_c_script_function_add_ref_internal(
            *(array::Array::<Ptr>::at(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*st_2
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>(),
        );
        *st_2
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_COPY)
            .cast::<i32>() = 0i32;
        0i32
    }
}

// asCBuilder::CompileGlobalVariables
#[unsafe(export_name = "_ZN10asCBuilder22CompileGlobalVariablesEv")]
pub(crate) unsafe extern "C" fn as_c_builder_compile_global_variables(this: Ptr) {
    unsafe {
        let mut compile_succeeded: bool = true;
        // Store state of compilation (errors, warning, output)
        let mut curr_num_errors: i32 = *this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>();
        let mut curr_num_warnings: i32 = *this.add(AS_C_BUILDER_NUM_WARNINGS).cast::<i32>();
        // Backup the original message stream
        let mut msg_callback: bool = *((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK))
        .cast::<bool>();
        let mut msg_callback_func_storage =
            std::pin::pin!(Storage::<128>::new(Some(super::callable::dispose)));
        let msg_callback_func = msg_callback_func_storage.create(|dst| {
            super::callable::copy(
                dst,
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC),
            );
        });
        let mut msg_callback_obj: Ptr = *((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ))
        .cast::<Ptr>();
        // Set the new temporary message stream
        let mut out_buffer_storage = std::pin::pin!(Storage::<32>::new(Some(
            super::as_outputbuffer::dispose_as_c_output_buffer
        )));
        let out_buffer = out_buffer_storage.create(|dst| {
            super::array::init_messages(dst);
        });
        {
            let mut tmp = std::pin::pin!(Storage::<40>::new(None));
            super::dispatch::c_script_engine_set_message_callback(
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                tmp.create(|dst| {
                    super::callable::direct_method(
                        dst,
                        super::as_outputbuffer::as_c_output_buffer_callback as Ptr,
                    );
                }),
                out_buffer,
                AS_CALL_THISCALL,
            );
        }
        let mut final_output_storage = std::pin::pin!(Storage::<32>::new(Some(
            super::as_outputbuffer::dispose_as_c_output_buffer
        )));
        let final_output = final_output_storage.create(|dst| {
            super::array::init_messages(dst);
        });
        let mut init_func: Ptr = null_mut::<u8>();
        let mut init_order_storage =
            std::pin::pin!(Storage::<152>::new(Some(super::symbols::dispose)));
        let init_order = init_order_storage.create(|dst| {
            super::symbols::init(dst);
        });
        // We first try to compile all the primitive global variables, and only after that
        // compile the non-primitive global variables. This permits the constructors
        // for the complex types to use the already initialized variables of primitive
        // type. Note, we currently don't know which global variables are used in the
        // constructors, so we cannot guarantee that variables of complex types are
        // initialized in the correct order, so we won't reorder those.
        let mut compiling_primitives: bool = true;
        // Compile each global variable
        while compile_succeeded {
            compile_succeeded = false;
            let mut accum_errors: i32 = 0i32;
            let mut accum_warnings: i32 = 0i32;
            // Restore state of compilation
            super::as_outputbuffer::as_c_output_buffer_clear(final_output);
            let mut it_storage = std::pin::pin!(Storage::<16>::new(None));
            let it = it_storage.create(|dst| {
                super::symbols::list(dst, this.add(AS_C_BUILDER_GLOB_VARIABLES));
            });
            while super::symbols::valid(it) {
                'body_2: {
                    let mut gvar: Ptr = super::symbols::current(it);
                    if (*gvar
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_COMPILED)
                        .cast::<bool>())
                    {
                        break 'body_2;
                    }
                    let mut init_storage = std::pin::pin!(Storage::<104>::new(Some(
                        super::as_bytecode::dispose_as_c_byte_code
                    )));
                    let init = init_storage.create(|dst| {
                        super::as_bytecode::construct_as_c_byte_code(
                            dst,
                            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                        );
                    });
                    *this.add(AS_C_BUILDER_NUM_WARNINGS).cast::<i32>() = 0i32;
                    *this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() = 0i32;
                    super::as_outputbuffer::as_c_output_buffer_clear(out_buffer);
                    // Skip this for now if we're not compiling complex types yet
                    if (compiling_primitives
                        && !(super::as_datatype::as_c_data_type_is_primitive(
                            gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                        )))
                    {
                        break 'body_2;
                    }
                    if (!(*gvar
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                        .cast::<Ptr>())
                    .is_null())
                    {
                        let mut r: i32 = 0i32;
                        let mut c: i32 = 0i32;
                        super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
                            *gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT).cast::<Ptr>(),
                            *((*gvar
                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                                .cast::<Ptr>())
                            .add(AS_C_SCRIPT_NODE_TOKEN_POS))
                            .cast::<u64>(),
                            (&raw mut r).cast::<u8>(),
                            (&raw mut c).cast::<u8>(),
                        );
                        let mut str_value_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let str_value = str_value_storage.create(|dst| {
                            super::as_datatype::format_local(
                                dst,
                                gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                                *gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_NS).cast::<Ptr>(),
                            );
                        });
                        {
                            let mut tmp_2 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            super::as_string::append_string(
                                str_value,
                                tmp_2.create(|dst| {
                                    super::as_string::join_left(
                                        dst,
                                        c_text(c" "),
                                        gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_NAME),
                                    );
                                }),
                            );
                        }
                        super::as_string::format_name(
                            str_value,
                            c_text(c"Compiling %s"),
                            super::as_string::address(str_value),
                        );
                        self::as_c_builder_write_info(
                            this,
                            (*gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT).cast::<Ptr>())
                                .add(AS_C_SCRIPT_CODE_NAME),
                            str_value,
                            r,
                            c,
                            true,
                        );
                    }
                    if (*gvar
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_ENUM_VALUE)
                        .cast::<bool>())
                    {
                        let mut r_2: i32 = 0i32;
                        if (!(*gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE)
                            .cast::<Ptr>())
                        .is_null())
                        {
                            let mut comp_storage = std::pin::pin!(Storage::<512>::new(Some(
                                super::as_compiler::dispose_as_c_compiler
                            )));
                            let comp = comp_storage.create(|dst| {
                                super::as_compiler::initialize_as_c_compiler_as_c_compiler(
                                    dst,
                                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                );
                            });
                            let mut func_storage = std::pin::pin!(Storage::<344>::new(Some(
                                super::dynamic::release_function
                            )));
                            let func = func_storage.create(|dst| {
                                ffi::init_as_c_script_function(
                                    dst,
                                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                    *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                                    AS_FUNC_SCRIPT,
                                );
                            });
                            // Set the namespace that should be used during the compilation
                            *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() =
                                *((super::as_datatype::info(
                                    gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                                ))
                                .add(AS_C_TYPE_INFO_NAME_SPACE))
                                .cast::<Ptr>();
                            // Temporarily switch the type of the variable to int so it can be compiled properly
                            let mut save_type_storage = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            let save_type = save_type_storage.create(|dst| {
                                super::as_datatype::init(dst);
                            });
                            super::as_datatype::as_c_data_type_assign(
                                save_type,
                                gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                            );
                            {
                                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(
                                    super::as_datatype::destroy
                                )));
                                super::as_datatype::as_c_data_type_assign(
                                    gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                                    tmp_3.create(|dst| {
                                        super::as_datatype::primitive(dst, TT_INT, true);
                                    }),
                                );
                            }
                            r_2 = super::as_compiler::as_c_compiler_compile_global_variable(
                                comp,
                                this,
                                *gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT).cast::<Ptr>(),
                                *gvar
                                    .add(S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE)
                                    .cast::<Ptr>(),
                                gvar,
                                func,
                            );
                            super::as_datatype::as_c_data_type_assign(
                                gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                                save_type,
                            );
                            // Make the function a dummy so it doesn't try to release objects while destroying the function
                            *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
                        } else {
                            r_2 = 0i32;
                            // When there is no assignment the value is the last + 1
                            let mut enum_val: i32 = 0i32;
                            let mut prev_it_storage = std::pin::pin!(Storage::<16>::new(None));
                            let prev_it = prev_it_storage.create(|dst| {
                                copy_bytes(it, dst, 16);
                            });
                            super::symbols::prev(prev_it, 0i32);
                            if super::symbols::valid(prev_it) {
                                let mut gvar2: Ptr = super::symbols::current(prev_it);
                                if (super::as_datatype::as_c_data_type_equal(
                                    gvar2.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                                    gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                                )) {
                                    enum_val = (*gvar2
                                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_CONSTANT_VALUE)
                                        .cast::<u64>()
                                        as i32)
                                        .wrapping_add(1i32);
                                    if (!(*gvar2
                                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_COMPILED)
                                        .cast::<bool>()))
                                    {
                                        let mut row: i32 = 0i32;
                                        let mut col: i32 = 0i32;
                                        super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
                                            *gvar
                                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT)
                                                .cast::<Ptr>(),
                                            *((*gvar
                                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                                                .cast::<Ptr>())
                                            .add(AS_C_SCRIPT_NODE_TOKEN_POS))
                                            .cast::<u64>(),
                                            (&raw mut row).cast::<u8>(),
                                            (&raw mut col).cast::<u8>(),
                                        );
                                        let mut str_value_2_storage = std::pin::pin!(
                                            Storage::<24>::new(Some(as_string::destroy))
                                        );
                                        let str_value_2 = str_value_2_storage.create(|dst| {
                                            super::as_datatype::format_local(
                                                dst,
                                                gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                                                *gvar
                                                    .add(S_GLOBAL_VARIABLE_DESCRIPTION_NS)
                                                    .cast::<Ptr>(),
                                            );
                                        });
                                        {
                                            let mut tmp_4 = std::pin::pin!(Storage::<24>::new(
                                                Some(as_string::destroy)
                                            ));
                                            super::as_string::append_string(
                                                str_value_2,
                                                tmp_4.create(|dst| {
                                                    super::as_string::join_left(
                                                        dst,
                                                        c_text(c" "),
                                                        gvar.add(
                                                            S_GLOBAL_VARIABLE_DESCRIPTION_NAME,
                                                        ),
                                                    );
                                                }),
                                            );
                                        }
                                        super::as_string::format_name(
                                            str_value_2,
                                            c_text(c"Compiling %s"),
                                            super::as_string::address(str_value_2),
                                        );
                                        self::as_c_builder_write_info(
                                            this,
                                            (*gvar
                                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT)
                                                .cast::<Ptr>())
                                            .add(AS_C_SCRIPT_CODE_NAME),
                                            str_value_2,
                                            row,
                                            col,
                                            true,
                                        );
                                        super::as_string::format_name(
                                            str_value_2,
                                            c_text(c"Use of uninitialized global variable '%s'."),
                                            super::as_string::address(
                                                gvar2.add(S_GLOBAL_VARIABLE_DESCRIPTION_NAME),
                                            ),
                                        );
                                        self::as_c_builder_write_error_2(
                                            this,
                                            (*gvar
                                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT)
                                                .cast::<Ptr>())
                                            .add(AS_C_SCRIPT_CODE_NAME),
                                            str_value_2,
                                            row,
                                            col,
                                        );
                                        r_2 = 1i32.wrapping_neg();
                                    }
                                }
                            }
                            *gvar
                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_CONSTANT_VALUE)
                                .cast::<u64>() = (enum_val as u64);
                        }
                        if (r_2 >= 0i32) {
                            // Set the value as compiled
                            *gvar
                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_COMPILED)
                                .cast::<bool>() = true;
                            compile_succeeded = true;
                        }
                    } else {
                        // Compile the global variable
                        init_func = {
                            let placement = as_memory::allocate(344u64);
                            ffi::init_as_c_script_function(
                                placement,
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                                AS_FUNC_SCRIPT,
                            );
                            placement
                        };
                        if init_func.is_null() {
                            // Out of memory
                            return;
                        }
                        // Set the namespace that should be used for this function
                        *init_func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() =
                            *gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_NS).cast::<Ptr>();
                        let mut comp_2_storage = std::pin::pin!(Storage::<512>::new(Some(
                            super::as_compiler::dispose_as_c_compiler
                        )));
                        let comp_2 = comp_2_storage.create(|dst| {
                            super::as_compiler::initialize_as_c_compiler_as_c_compiler(
                                dst,
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            );
                        });
                        let mut r_3: i32 =
                            super::as_compiler::as_c_compiler_compile_global_variable(
                                comp_2,
                                this,
                                *gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT).cast::<Ptr>(),
                                *gvar
                                    .add(S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE)
                                    .cast::<Ptr>(),
                                gvar,
                                init_func,
                            );
                        if (r_3 >= 0i32) {
                            // Compilation succeeded
                            *gvar
                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_COMPILED)
                                .cast::<bool>() = true;
                            compile_succeeded = true;
                        } else {
                            // Compilation failed
                            *init_func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() =
                                AS_FUNC_DUMMY;
                            {
                                let mut tmp_5: Ptr = init_func;
                                super::dynamic::release_function(init_func);
                                as_memory::release(tmp_5);
                            }
                            init_func = null_mut::<u8>();
                        }
                    }
                    if (*gvar
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_COMPILED)
                        .cast::<bool>())
                    {
                        // Add warnings for this constant to the total build
                        if (*this.add(AS_C_BUILDER_NUM_WARNINGS).cast::<i32>() != 0i32) {
                            curr_num_warnings = curr_num_warnings
                                .wrapping_add(*this.add(AS_C_BUILDER_NUM_WARNINGS).cast::<i32>());
                            if msg_callback {
                                super::as_outputbuffer::as_c_output_buffer_send_to_callback(
                                    out_buffer,
                                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                    msg_callback_func,
                                    msg_callback_obj,
                                );
                            }
                        }
                        // Determine order of variable initializations
                        if (!(*gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                            .cast::<Ptr>())
                        .is_null()
                            && !(*gvar
                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_ENUM_VALUE)
                                .cast::<bool>()))
                        {
                            super::symbols::put::<56, 0>(
                                init_order,
                                *gvar
                                    .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                                    .cast::<Ptr>(),
                            );
                        }
                        // Does the function contain more than just a SUSPEND followed by a RET instruction?
                        if (!init_func.is_null()
                            && (array::get_length(
                                (*init_func
                                    .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                    .cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
                            ) > (2i32 as u32)))
                        {
                            // Create the init function for this variable
                            *init_func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
                                super::as_scriptengine::as_c_script_engine_get_next_script_function_id(
                                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                );
                            super::as_scriptengine::as_c_script_engine_add_script_function(
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                init_func,
                            );
                            // Finalize the init function for this variable
                            {
                                let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(
                                    super::as_datatype::destroy
                                )));
                                super::as_datatype::as_c_data_type_assign(
                                    init_func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                    tmp_6.create(|dst| {
                                        super::as_datatype::primitive(dst, TT_VOID, false);
                                    }),
                                );
                            }
                            *((*init_func
                                .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                .cast::<Ptr>())
                            .add(SCRIPT_FUNCTION_DATA_SCRIPT_SECTION_IDX))
                            .cast::<i32>() = super::as_scriptengine::as_c_script_engine_get_script_section_name_index(
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                super::as_string::address(
                                    (*gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_CODE_NAME),
                                ),
                            );
                            if (!(*gvar
                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                                .cast::<Ptr>())
                            .is_null())
                            {
                                let mut row_2: i32 = 0i32;
                                let mut col_2: i32 = 0i32;
                                super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
                                    *gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT).cast::<Ptr>(),
                                    *((*gvar
                                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                                        .cast::<Ptr>())
                                    .add(AS_C_SCRIPT_NODE_TOKEN_POS))
                                    .cast::<u64>(),
                                    (&raw mut row_2).cast::<u8>(),
                                    (&raw mut col_2).cast::<u8>(),
                                );
                                *((*init_func
                                    .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA)
                                    .cast::<Ptr>())
                                .add(SCRIPT_FUNCTION_DATA_DECLARED_AT))
                                .cast::<i32>() = ((row_2 & 1048575i32)
                                    | (col_2 & 4095i32).wrapping_shl(20i32 as u32));
                            }
                            super::as_globalproperty::as_c_global_property_set_init_func(
                                *gvar
                                    .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                                    .cast::<Ptr>(),
                                init_func,
                            );
                            super::as_scriptfunction::as_c_script_function_release_internal(
                                init_func,
                            );
                            init_func = null_mut::<u8>();
                        } else {
                            if (!init_func.is_null()) {
                                // Destroy the function as it won't be used
                                *init_func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() =
                                    AS_FUNC_DUMMY;
                                {
                                    let mut tmp_7: Ptr = init_func;
                                    super::dynamic::release_function(init_func);
                                    as_memory::release(tmp_7);
                                }
                                init_func = null_mut::<u8>();
                            }
                        }
                        // Convert enums to true enum values, so subsequent compilations can access it as an enum
                        if (*gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_ENUM_VALUE)
                            .cast::<bool>())
                        {
                            let mut enum_type: Ptr =
                                super::as_typeinfo::cast_to_enum_type(super::as_datatype::info(
                                    gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                                ));

                            let mut e: Ptr = {
                                let placement = as_memory::allocate(32u64);
                                super::records::named::<32, 0>(placement);
                                placement
                            };
                            if e.is_null() {
                                // Out of memory
                                {
                                    let place = this.add(AS_C_BUILDER_NUM_ERRORS);
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(1i32);
                                };
                                return;
                            }
                            super::as_string::assign_copy(
                                e.add(AS_S_ENUM_VALUE_NAME),
                                gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_NAME),
                            );
                            *e.add(AS_S_ENUM_VALUE_VALUE).cast::<i32>() = (*gvar
                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_CONSTANT_VALUE)
                                .cast::<u64>()
                                as i32);
                            array::Array::<Ptr>::push_last(
                                enum_type.add(AS_C_ENUM_TYPE_ENUM_VALUES),
                                (&raw mut e).cast::<u8>(),
                            );
                        }
                    } else {
                        // Add output to final output
                        super::as_outputbuffer::as_c_output_buffer_append(final_output, out_buffer);
                        accum_errors = accum_errors
                            .wrapping_add(*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>());
                        accum_warnings = accum_warnings
                            .wrapping_add(*this.add(AS_C_BUILDER_NUM_WARNINGS).cast::<i32>());
                    }
                    *(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE))
                    .add(PRE_MESSAGE_T_IS_SET))
                    .cast::<bool>() = false;
                }
                super::symbols::next(it, 0i32);
            }
            if (!compile_succeeded) {
                if compiling_primitives {
                    // No more primitives could be compiled, so
                    // switch to compiling the complex variables
                    compiling_primitives = false;
                    compile_succeeded = true;
                } else {
                    // No more variables can be compiled
                    // Add errors and warnings to total build
                    curr_num_warnings = curr_num_warnings.wrapping_add(accum_warnings);
                    curr_num_errors = curr_num_errors.wrapping_add(accum_errors);
                    if msg_callback {
                        super::as_outputbuffer::as_c_output_buffer_send_to_callback(
                            final_output,
                            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            msg_callback_func,
                            msg_callback_obj,
                        );
                    }
                }
            }
        }
        // Restore states
        *((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK))
            .cast::<bool>() = msg_callback;
        super::callable::assign(
            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC),
            msg_callback_func,
        );
        *((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
            .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ))
        .cast::<Ptr>() = msg_callback_obj;
        *this.add(AS_C_BUILDER_NUM_WARNINGS).cast::<i32>() = curr_num_warnings;
        *this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() = curr_num_errors;
        // Set the correct order of initialization
        if (*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() == 0i32) {
            // If the length of the arrays are not the same, then this is the compilation
            // of a single variable, in which case the initialization order of the previous
            // variables must be preserved.
            if (super::symbols::size(
                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_GLOBALS),
            ) == super::symbols::size(init_order))
            {
                super::symbols::swap(
                    (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_SCRIPT_GLOBALS),
                    init_order,
                );
            }
        }
        // Delete the enum expressions
        let mut it_2_storage = std::pin::pin!(Storage::<16>::new(None));
        let it_2 = it_2_storage.create(|dst| {
            super::symbols::list(dst, this.add(AS_C_BUILDER_GLOB_VARIABLES));
        });
        while super::symbols::valid(it_2) {
            let mut gvar_2: Ptr = super::symbols::current(it_2);
            if (*gvar_2
                .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_ENUM_VALUE)
                .cast::<bool>())
            {
                // Remove from symboltable. This has to be done prior to freeing the memeory
                super::symbols::erase::<80, 24>(
                    this.add(AS_C_BUILDER_GLOB_VARIABLES),
                    (super::symbols::current_index(it_2) as u32),
                );
                // Destroy the gvar property
                if (!(*gvar_2
                    .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                    .cast::<Ptr>())
                .is_null())
                {
                    super::as_scriptnode::as_c_script_node_destroy(
                        *gvar_2
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                            .cast::<Ptr>(),
                        *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    );
                    *gvar_2
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                        .cast::<Ptr>() = null_mut::<u8>();
                }
                if (!(*gvar_2
                    .add(S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE)
                    .cast::<Ptr>())
                .is_null())
                {
                    super::as_scriptnode::as_c_script_node_destroy(
                        *gvar_2
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE)
                            .cast::<Ptr>(),
                        *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    );
                    *gvar_2
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE)
                        .cast::<Ptr>() = null_mut::<u8>();
                }
                if (!(*gvar_2
                    .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                    .cast::<Ptr>())
                .is_null())
                {
                    {
                        let mut tmp_8: Ptr = *gvar_2
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                            .cast::<Ptr>();
                        super::as_globalproperty::dispose_as_c_global_property(
                            *gvar_2
                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                                .cast::<Ptr>(),
                        );
                        as_memory::release(tmp_8);
                    }
                    *gvar_2
                        .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                        .cast::<Ptr>() = null_mut::<u8>();
                }
                {
                    let mut tmp_9: Ptr = gvar_2;
                    super::records::drop_typed::<24, 56>(gvar_2);
                    as_memory::release(tmp_9);
                }
            } else {
                super::symbols::next(it_2, 0i32);
            }
        }
    }
}

// asCBuilder::GetNamespaceAndNameFromNode
#[unsafe(export_name = "_ZN10asCBuilder27GetNamespaceAndNameFromNodeEP13asCScriptNodeP13asCScriptCodeP12asSNameSpaceRS5_R9asCString")]
pub(crate) unsafe extern "C" fn as_c_builder_get_namespace_and_name_from_node(
    this: Ptr,
    mut n: Ptr,
    mut script: Ptr,
    mut implicit_ns: Ptr,
    mut out_ns: Ptr,
    mut out_name: Ptr,
) -> i32 {
    unsafe {
        // Get the optional scope from the node
        // TODO: child funcdef: The parentType will be set if the scope is actually a type rather than a namespace
        let mut ns: Ptr = self::as_c_builder_get_name_space_from_node(
            this,
            *n.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>(),
            script,
            implicit_ns,
            null_mut::<u8>(),
            NULL,
        );
        if ns.is_null() {
            return 1i32.wrapping_neg();
        }
        // Get the name
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::from_bytes(
                dst,
                array_element::<1>(
                    *script.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                    *((*n.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>())
                        .add(AS_C_SCRIPT_NODE_TOKEN_POS))
                    .cast::<u64>() as isize,
                ),
                *((*n.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>())
                    .add(AS_C_SCRIPT_NODE_TOKEN_LENGTH))
                .cast::<u64>(),
            );
        });
        *out_ns.cast::<Ptr>() = ns;
        super::as_string::assign_copy(out_name, name);
        0i32
    }
}

// asCBuilder::AddInterfaceFromMixinToClass
#[unsafe(export_name = "_ZN10asCBuilder28AddInterfaceFromMixinToClassEP17sClassDeclarationP13asCScriptNodeP11sMixinClass")]
pub(crate) unsafe extern "C" fn as_c_builder_add_interface_from_mixin_to_class(
    this: Ptr,
    mut decl: Ptr,
    mut err_node: Ptr,
    mut mixin: Ptr,
) {
    unsafe {
        // Determine what interfaces that the mixin implements
        let mut node: Ptr = *mixin.add(S_MIXIN_CLASS_NODE).cast::<Ptr>();

        // Skip the name of the mixin
        node = *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
            .add(AS_C_SCRIPT_NODE_NEXT))
        .cast::<Ptr>();
        while (!node.is_null()
            && ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                == (SN_IDENTIFIER as i32)))
        {
            let mut ok: bool = true;
            let mut ns: Ptr = null_mut::<u8>();
            let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let name = name_storage.create(|dst| {
                super::as_string::init(dst);
            });
            if (self::as_c_builder_get_namespace_and_name_from_node(
                this,
                node,
                *mixin.add(S_MIXIN_CLASS_SCRIPT).cast::<Ptr>(),
                *mixin.add(S_MIXIN_CLASS_NS).cast::<Ptr>(),
                (&raw mut ns).cast::<u8>(),
                name,
            ) < 0i32)
            {
                ok = false;
            } else {
                // Find the object type for the interface
                let mut obj_type: Ptr =
                    self::as_c_builder_get_object_type(this, super::as_string::address(name), ns);
                // Check that the object type is an interface
                if (!obj_type.is_null()
                    && super::as_objecttype::as_c_object_type_is_interface(obj_type))
                {
                    // Only add the interface if the class doesn't already implement it
                    if (!(super::dispatch::c_type_info_implements(
                        *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                        obj_type,
                    ))) {
                        self::as_c_builder_add_interface_to_class(this, decl, err_node, obj_type);
                    }
                } else {
                    {
                        let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_builder_write_error(
                            this,
                            tmp.create(|dst| {
                                super::as_string::from_c(
                                    dst,
                                    c_text(c"Mixin class cannot inherit from classes"),
                                );
                            }),
                            *mixin.add(S_MIXIN_CLASS_SCRIPT).cast::<Ptr>(),
                            node,
                        );
                    }
                    ok = false;
                }
            }
            if (!ok) {
                // Remove this node so the error isn't reported again
                let mut del_node: Ptr = node;
                node = *node.add(AS_C_SCRIPT_NODE_PREV).cast::<Ptr>();
                super::as_scriptnode::as_c_script_node_disconnect_parent(del_node);
                super::as_scriptnode::as_c_script_node_destroy(
                    del_node,
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                );
            }
            node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
    }
}

// asCBuilder::AddInterfaceToClass
#[unsafe(export_name = "_ZN10asCBuilder19AddInterfaceToClassEP17sClassDeclarationP13asCScriptNodeP13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_builder_add_interface_to_class(
    this: Ptr,
    mut decl: Ptr,
    mut err_node: Ptr,
    mut intf_type: Ptr,
) {
    unsafe {
        // A shared type may only implement from shared interfaces
        if (super::as_typeinfo::as_c_type_info_is_shared(
            *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
        ) && !super::as_typeinfo::as_c_type_info_is_shared(intf_type))
        {
            let mut msg_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let msg = msg_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_name(
                msg,
                c_text(c"Shared type cannot implement non-shared interface '%s'"),
                super::as_string::address(intf_type.add(AS_C_TYPE_INFO_NAME)),
            );
            self::as_c_builder_write_error(
                this,
                msg,
                *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                err_node,
            );
            return;
        }
        if (*decl
            .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
            .cast::<bool>())
        {
            // If the class is an existing shared class, then just check if the
            // interface exists in the original declaration too
            if (!(super::dispatch::c_type_info_implements(
                *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                intf_type,
            ))) {
                let mut str_value_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value = str_value_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    str_value,
                    c_text(
                        c"Shared type '%s' doesn't match the original declaration in other module",
                    ),
                    super::dispatch::c_type_info_get_name(
                        *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                    ),
                );
                self::as_c_builder_write_error(
                    this,
                    str_value,
                    *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                    err_node,
                );
            }
        } else {
            // If the interface is already in the class then don't add it again
            if (super::dispatch::c_type_info_implements(
                *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                intf_type,
            )) {
                return;
            }
            // Add the interface to the class
            array::Array::<Ptr>::push_last(
                (super::as_typeinfo::cast_to_object_type(
                    *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                ))
                .add(AS_C_OBJECT_TYPE_INTERFACES),
                (&raw mut intf_type).cast::<u8>(),
            );
            // Add the inherited interfaces too
            // For interfaces this will be done outside to handle out-of-order declarations
            if (!(super::as_objecttype::as_c_object_type_is_interface(
                super::as_typeinfo::cast_to_object_type(
                    *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                ),
            ))) {
                {
                    let mut n: u32 = (0i32 as u32);
                    while (n < array::get_length(intf_type.add(AS_C_OBJECT_TYPE_INTERFACES))) {
                        {
                            self::as_c_builder_add_interface_to_class(
                                this,
                                decl,
                                err_node,
                                *(array::Array::<Ptr>::at(
                                    intf_type.add(AS_C_OBJECT_TYPE_INTERFACES),
                                    n,
                                ))
                                .cast::<Ptr>(),
                            );
                        }
                        n = n.wrapping_add(1u32);
                    }
                }
            }
        }
    }
}

// asCBuilder::CompileInterfaces
#[unsafe(export_name = "_ZN10asCBuilder17CompileInterfacesEv")]
pub(crate) unsafe extern "C" fn as_c_builder_compile_interfaces(this: Ptr) {
    unsafe {
        let mut n: u32 = 0u32;
        // Order the interfaces with inheritances so that the inherited
        // of inherited interfaces can be added properly
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS))) {
                'body_1: {
                    let mut intf_decl: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                        n,
                    ))
                    .cast::<Ptr>();
                    let mut intf_type: Ptr = super::as_typeinfo::cast_to_object_type(
                        *intf_decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                    );
                    if (array::get_length(intf_type.add(AS_C_OBJECT_TYPE_INTERFACES))
                        == (0i32 as u32))
                    {
                        break 'body_1;
                    }
                    // If any of the derived interfaces are found after this interface, then move this to the end of the list
                    {
                        let mut m: u32 = n.wrapping_add(1i32 as u32);
                        'cycle_2: while (m < array::get_length(
                            this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                        )) {
                            {
                                if (super::dispatch::c_object_type_implements(
                                    intf_type,
                                    *((*(array::Array::<Ptr>::at(
                                        this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                                        m,
                                    ))
                                    .cast::<Ptr>())
                                    .add(S_CLASS_DECLARATION_TYPE_INFO))
                                    .cast::<Ptr>(),
                                )) {
                                    array::Array::<Ptr>::remove_index(
                                        this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                                        n,
                                    );
                                    array::Array::<Ptr>::push_last(
                                        this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                                        (&raw mut intf_decl).cast::<u8>(),
                                    );
                                    // Decrease index so that we don't skip an entry
                                    n = n.wrapping_sub(1u32);
                                    break 'cycle_2;
                                }
                            }
                            m = m.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Now recursively add the additional inherited interfaces
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS))) {
                {
                    let mut intf_decl_2: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                        n,
                    ))
                    .cast::<Ptr>();
                    let mut intf_type_2: Ptr = super::as_typeinfo::cast_to_object_type(
                        *intf_decl_2.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                    );
                    // TODO: Is this really at the correct place? Hasn't the vfTableIdx already been set here?
                    // Co-opt the vfTableIdx value in our own methods to indicate the
                    // index the function should have in the table chunk for this interface.
                    {
                        let mut d: u32 = (0i32 as u32);
                        while (d < array::get_length(intf_type_2.add(AS_C_OBJECT_TYPE_METHODS))) {
                            {
                                let mut func: Ptr = self::as_c_builder_get_function_description(
                                    this,
                                    *(array::Array::<i32>::at(
                                        intf_type_2.add(AS_C_OBJECT_TYPE_METHODS),
                                        d,
                                    ))
                                    .cast::<i32>(),
                                );
                                *func.add(AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX).cast::<i32>() =
                                    (d as i32);
                            }
                            d = d.wrapping_add(1u32);
                        }
                    }
                    // As new interfaces will be added to the end of the list, all
                    // interfaces will be traversed the same as recursively
                    {
                        let mut m_2: u32 = (0i32 as u32);
                        while (m_2
                            < array::get_length(intf_type_2.add(AS_C_OBJECT_TYPE_INTERFACES)))
                        {
                            {
                                let mut base: Ptr = *(array::Array::<Ptr>::at(
                                    intf_type_2.add(AS_C_OBJECT_TYPE_INTERFACES),
                                    m_2,
                                ))
                                .cast::<Ptr>();
                                // Add any interfaces not already implemented
                                {
                                    let mut l: u32 = (0i32 as u32);
                                    while (l < array::get_length(
                                        base.add(AS_C_OBJECT_TYPE_INTERFACES),
                                    )) {
                                        {
                                            self::as_c_builder_add_interface_to_class(
                                                this,
                                                intf_decl_2,
                                                *intf_decl_2
                                                    .add(S_CLASS_DECLARATION_NODE)
                                                    .cast::<Ptr>(),
                                                *(array::Array::<Ptr>::at(
                                                    base.add(AS_C_OBJECT_TYPE_INTERFACES),
                                                    l,
                                                ))
                                                .cast::<Ptr>(),
                                            );
                                        }
                                        l = l.wrapping_add(1u32);
                                    }
                                }
                                // Add the methods from the implemented interface
                                {
                                    let mut l_2: u32 = (0i32 as u32);
                                    while (l_2
                                        < array::get_length(base.add(AS_C_OBJECT_TYPE_METHODS)))
                                    {
                                        {
                                            // If the derived interface implements the same method, then don't add the base interface' method
                                            let mut base_func: Ptr =
                                                self::as_c_builder_get_function_description(
                                                    this,
                                                    *(array::Array::<i32>::at(
                                                        base.add(AS_C_OBJECT_TYPE_METHODS),
                                                        l_2,
                                                    ))
                                                    .cast::<i32>(),
                                                );
                                            let mut derived_func: Ptr = null_mut::<u8>();
                                            let mut found: bool = false;
                                            {
                                                let mut d_2: u32 = (0i32 as u32);
                                                'cycle_8: while (d_2
                                                    < array::get_length(
                                                        intf_type_2.add(AS_C_OBJECT_TYPE_METHODS),
                                                    ))
                                                {
                                                    {
                                                        derived_func = self::as_c_builder_get_function_description(
                                                            this,
                                                            *(array::Array::<i32>::at(intf_type_2.add(AS_C_OBJECT_TYPE_METHODS), d_2)).cast::<i32>(),
                                                        );
                                                        if super::as_scriptfunction::as_c_script_function_is_signature_equal(derived_func, base_func) {
                                                            found = true;
                                                            break 'cycle_8;
                                                        }
                                                    }
                                                    d_2 = d_2.wrapping_add(1u32);
                                                }
                                            }
                                            if (!found) {
                                                // Add the method
                                                array::Array::<i32>::push_last(
                                                    intf_type_2.add(AS_C_OBJECT_TYPE_METHODS),
                                                    base_func.add(AS_C_SCRIPT_FUNCTION_ID),
                                                );
                                                super::as_scriptfunction::as_c_script_function_add_ref_internal(
                                                    base_func,
                                                );
                                            }
                                        }
                                        l_2 = l_2.wrapping_add(1u32);
                                    }
                                }
                            }
                            m_2 = m_2.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// asCBuilder::DetermineTypeRelations
#[unsafe(export_name = "_ZN10asCBuilder22DetermineTypeRelationsEv")]
pub(crate) unsafe extern "C" fn as_c_builder_determine_type_relations(this: Ptr) {
    unsafe {
        // Determine inheritance between interfaces
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS))) {
                {
                    let mut intf_decl: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_BUILDER_INTERFACE_DECLARATIONS),
                        n,
                    ))
                    .cast::<Ptr>();
                    let mut intf_type: Ptr = super::as_typeinfo::cast_to_object_type(
                        *intf_decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                    );
                    let mut node: Ptr = *intf_decl.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>();

                    node = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
                    // Skip the 'shared' & 'external' keywords
                    while (((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                        == (SN_IDENTIFIER as i32))
                        && (super::as_scriptcode::as_c_script_code_token_equals(
                            *intf_decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                            *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                            *node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                            c_text(c"shared"),
                        ) || super::as_scriptcode::as_c_script_code_token_equals(
                            *intf_decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                            *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                            *node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                            c_text(c"external"),
                        )))
                    {
                        node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                    }
                    // Skip the name
                    node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                    // Verify the inherited interfaces
                    while (!node.is_null()
                        && ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                            == (SN_IDENTIFIER as i32)))
                    {
                        'body_3: {
                            let mut ns: Ptr = null_mut::<u8>();
                            let mut name_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let name = name_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            if (self::as_c_builder_get_namespace_and_name_from_node(
                                this,
                                node,
                                *intf_decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                *intf_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                                (&raw mut ns).cast::<u8>(),
                                name,
                            ) < 0i32)
                            {
                                node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                                break 'body_3;
                            }
                            // Find the object type for the interface
                            let mut obj_type: Ptr = null_mut::<u8>();
                            'cycle_4: while (!ns.is_null()) {
                                obj_type = self::as_c_builder_get_object_type(
                                    this,
                                    super::as_string::address(name),
                                    ns,
                                );
                                if (!obj_type.is_null()) {
                                    break 'cycle_4;
                                }
                                ns = super::as_scriptengine::as_c_script_engine_get_parent_name_space(
                                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                    ns,
                                );
                            }
                            // Check that the object type is an interface
                            let mut ok: bool = true;
                            if (!obj_type.is_null()
                                && super::as_objecttype::as_c_object_type_is_interface(obj_type))
                            {
                                // Check that the implemented interface is shared if the base interface is shared
                                if (super::as_typeinfo::as_c_type_info_is_shared(intf_type)
                                    && !super::as_typeinfo::as_c_type_info_is_shared(obj_type))
                                {
                                    let mut str_value_storage = std::pin::pin!(Storage::<24>::new(
                                        Some(as_string::destroy)
                                    ));
                                    let str_value = str_value_storage.create(|dst| {
                                        super::as_string::init(dst);
                                    });
                                    super::as_string::format_name(
                                        str_value,
                                        c_text(c"Shared type cannot implement non-shared interface '%s'"),
                                        super::dispatch::c_type_info_get_name(obj_type),
                                    );
                                    self::as_c_builder_write_error(
                                        this,
                                        str_value,
                                        *intf_decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                        node,
                                    );
                                    ok = false;
                                }
                            } else {
                                {
                                    let mut tmp = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_builder_write_error(
                                        this,
                                        tmp.create(|dst| {
                                            super::as_string::from_c(dst, c_text(c"Interfaces can only implement other interfaces"));
                                        }),
                                        *intf_decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                        node,
                                    );
                                }
                                ok = false;
                            }
                            if ok {
                                // Make sure none of the implemented interfaces implement from this one
                                let mut base: Ptr = obj_type;
                                'cycle_5: while !base.is_null() {
                                    if (base == intf_type) {
                                        {
                                            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(
                                                Some(as_string::destroy)
                                            ));
                                            self::as_c_builder_write_error(
                                                this,
                                                tmp_2.create(|dst| {
                                                    super::as_string::from_c(dst, c_text(c"Can't implement itself, or another interface that implements this interface"));
                                                }),
                                                *intf_decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                                node,
                                            );
                                        }
                                        ok = false;
                                        break 'cycle_5;
                                    }
                                    // At this point there is at most one implemented interface
                                    if (array::get_length(base.add(AS_C_OBJECT_TYPE_INTERFACES))
                                        != 0u32)
                                    {
                                        base = *(array::Array::<Ptr>::at(
                                            base.add(AS_C_OBJECT_TYPE_INTERFACES),
                                            (0i32 as u32),
                                        ))
                                        .cast::<Ptr>();
                                    } else {
                                        break 'cycle_5;
                                    }
                                }
                            }
                            if ok {
                                self::as_c_builder_add_interface_to_class(
                                    this, intf_decl, node, obj_type,
                                );
                            }
                            // Remove the nodes so they aren't parsed again
                            let mut del_node: Ptr = node;
                            node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                            super::as_scriptnode::as_c_script_node_disconnect_parent(del_node);
                            super::as_scriptnode::as_c_script_node_destroy(
                                del_node,
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            );
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Determine class inheritances and interfaces
        {
            let mut n_2: u32 = (0i32 as u32);
            while (n_2 < array::get_length(this.add(AS_C_BUILDER_CLASS_DECLARATIONS))) {
                {
                    let mut decl: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_CLASS_DECLARATIONS), n_2))
                            .cast::<Ptr>();
                    let mut file: Ptr = *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>();
                    // Find the base class that this class inherits from
                    let mut multiple_inheritance: bool = false;
                    let mut node_2: Ptr = *((*decl.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_NODE_FIRST_CHILD))
                    .cast::<Ptr>();
                    while (((super::as_scriptcode::as_c_script_code_token_equals(
                        file,
                        *node_2.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                        *node_2.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                        c_text(c"final"),
                    ) || super::as_scriptcode::as_c_script_code_token_equals(
                        file,
                        *node_2.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                        *node_2.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                        c_text(c"shared"),
                    )) || super::as_scriptcode::as_c_script_code_token_equals(
                        file,
                        *node_2.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                        *node_2.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                        c_text(c"abstract"),
                    )) || super::as_scriptcode::as_c_script_code_token_equals(
                        file,
                        *node_2.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                        *node_2.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                        c_text(c"external"),
                    )) {
                        node_2 = *node_2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                    }

                    node_2 = *node_2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                    while (!node_2.is_null()
                        && ((*node_2.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                            == (SN_IDENTIFIER as i32)))
                    {
                        'body_8: {
                            let mut ns_2: Ptr = null_mut::<u8>();
                            let mut name_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let name_2 = name_2_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            if (self::as_c_builder_get_namespace_and_name_from_node(
                                this,
                                node_2,
                                file,
                                *((*decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>())
                                    .add(AS_C_TYPE_INFO_NAME_SPACE))
                                .cast::<Ptr>(),
                                (&raw mut ns_2).cast::<u8>(),
                                name_2,
                            ) < 0i32)
                            {
                                node_2 = *node_2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                                break 'body_8;
                            }
                            // Find the object type for the interface
                            let mut obj_type_2: Ptr = null_mut::<u8>();
                            let mut mixin: Ptr = null_mut::<u8>();
                            let mut orig_ns: Ptr = ns_2;
                            'cycle_9: while (!ns_2.is_null()) {
                                obj_type_2 = self::as_c_builder_get_object_type(
                                    this,
                                    super::as_string::address(name_2),
                                    ns_2,
                                );
                                if obj_type_2.is_null() {
                                    mixin = self::as_c_builder_get_mixin_class(
                                        this,
                                        super::as_string::address(name_2),
                                        ns_2,
                                    );
                                }
                                if (!obj_type_2.is_null() || !mixin.is_null()) {
                                    break 'cycle_9;
                                }
                                ns_2 = super::as_scriptengine::as_c_script_engine_get_parent_name_space(
                                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                    ns_2,
                                );
                            }
                            if (obj_type_2.is_null() && mixin.is_null()) {
                                let mut str_value_2_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                let str_value_2 = str_value_2_storage.create(|dst| {
                                    super::as_string::init(dst);
                                });
                                if (super::as_string::eq_c(
                                    orig_ns.add(AS_S_NAME_SPACE_NAME),
                                    c_text(c""),
                                )) {
                                    super::as_string::format_name(
                                        str_value_2,
                                        c_text(c"Identifier '%s' is not a data type in global namespace"),
                                        super::as_string::address(name_2),
                                    );
                                } else {
                                    super::as_string::format_names(
                                        str_value_2,
                                        c_text(c"Identifier '%s' is not a data type in namespace '%s' or parent"),
                                        super::as_string::address(name_2),
                                        super::as_string::address(orig_ns.add(AS_S_NAME_SPACE_NAME)),
                                    );
                                }
                                self::as_c_builder_write_error(this, str_value_2, file, node_2);
                            } else {
                                if (!mixin.is_null()) {
                                    self::as_c_builder_add_interface_from_mixin_to_class(
                                        this, decl, node_2, mixin,
                                    );
                                } else {
                                    if (!((*obj_type_2.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                        & AS_OBJ_SCRIPT_OBJECT)
                                        != 0u32)
                                        || ((*obj_type_2.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                            & AS_OBJ_NOINHERIT)
                                            != 0u32))
                                    {
                                        // Either the class is not a script class or interface
                                        // or the class has been declared as 'final'
                                        let mut str_value_3_storage = std::pin::pin!(
                                            Storage::<24>::new(Some(as_string::destroy))
                                        );
                                        let str_value_3 = str_value_3_storage.create(|dst| {
                                            super::as_string::init(dst);
                                        });
                                        super::as_string::format_name(
                                            str_value_3,
                                            c_text(
                                                c"Can't inherit from class '%s' marked as final",
                                            ),
                                            super::as_string::address(
                                                obj_type_2.add(AS_C_TYPE_INFO_NAME),
                                            ),
                                        );
                                        self::as_c_builder_write_error(
                                            this,
                                            str_value_3,
                                            file,
                                            node_2,
                                        );
                                    } else {
                                        if (*obj_type_2.add(AS_C_TYPE_INFO_SIZE).cast::<i32>()
                                            != 0i32)
                                        {
                                            // The class inherits from another script class
                                            if (!(*decl
                                                .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                                                .cast::<bool>())
                                                && !(*((super::as_typeinfo::cast_to_object_type(
                                                    *decl
                                                        .add(S_CLASS_DECLARATION_TYPE_INFO)
                                                        .cast::<Ptr>(),
                                                ))
                                                .add(AS_C_OBJECT_TYPE_DERIVED_FROM))
                                                .cast::<Ptr>())
                                                .is_null())
                                            {
                                                if (!multiple_inheritance) {
                                                    {
                                                        let mut tmp_3 =
                                                            std::pin::pin!(Storage::<24>::new(
                                                                Some(as_string::destroy)
                                                            ));
                                                        self::as_c_builder_write_error(
                                                            this,
                                                            tmp_3.create(|dst| {
                                                                super::as_string::from_c(dst, c_text(c"Can't inherit from multiple classes"));
                                                            }),
                                                            file,
                                                            node_2,
                                                        );
                                                    }
                                                    multiple_inheritance = true;
                                                }
                                            } else {
                                                // Make sure none of the base classes inherit from this one
                                                let mut base_2: Ptr = obj_type_2;
                                                let mut error: bool = false;
                                                'cycle_10: while !base_2.is_null() {
                                                    if (base_2
                                                        == *decl
                                                            .add(S_CLASS_DECLARATION_TYPE_INFO)
                                                            .cast::<Ptr>())
                                                    {
                                                        {
                                                            let mut tmp_4 =
                                                                std::pin::pin!(Storage::<24>::new(
                                                                    Some(as_string::destroy)
                                                                ));
                                                            self::as_c_builder_write_error(
                                                                this,
                                                                tmp_4.create(|dst| {
                                                                    super::as_string::from_c(
                                                                        dst,
                                                                        c_text(c"Can't inherit from itself, or another class that inherits from this class"),
                                                                    );
                                                                }),
                                                                file,
                                                                node_2,
                                                            );
                                                        }
                                                        error = true;
                                                        break 'cycle_10;
                                                    }
                                                    base_2 = *base_2
                                                        .add(AS_C_OBJECT_TYPE_DERIVED_FROM)
                                                        .cast::<Ptr>();
                                                }
                                                if (!error) {
                                                    // A shared type may only inherit from other shared types
                                                    if (super::as_typeinfo::as_c_type_info_is_shared(
                                                        *decl
                                                            .add(S_CLASS_DECLARATION_TYPE_INFO)
                                                            .cast::<Ptr>(),
                                                    ) && !super::as_typeinfo::as_c_type_info_is_shared(
                                                        obj_type_2,
                                                    )) {
                                                        let mut msg_storage =
                                                            std::pin::pin!(Storage::<24>::new(
                                                                Some(as_string::destroy)
                                                            ));
                                                        let msg = msg_storage.create(|dst| {
                                                            super::as_string::init(dst);
                                                        });
                                                        super::as_string::format_name(
                                                            msg,
                                                            c_text(c"Shared class cannot inherit from non-shared class '%s'"),
                                                            super::as_string::address(obj_type_2.add(AS_C_TYPE_INFO_NAME)),
                                                        );
                                                        self::as_c_builder_write_error(
                                                            this, msg, file, node_2,
                                                        );
                                                        error = true;
                                                    }
                                                }
                                                if (!error) {
                                                    if (*decl
                                                        .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                                                        .cast::<bool>())
                                                    {
                                                        // Verify that the base class is the same as the original shared type
                                                        if (*((super::as_typeinfo::cast_to_object_type(
                                                            *decl
                                                                .add(S_CLASS_DECLARATION_TYPE_INFO)
                                                                .cast::<Ptr>(),
                                                        ))
                                                        .add(AS_C_OBJECT_TYPE_DERIVED_FROM))
                                                        .cast::<Ptr>()
                                                            != obj_type_2)
                                                        {
                                                            let mut str_value_4_storage =
                                                                std::pin::pin!(Storage::<24>::new(
                                                                    Some(as_string::destroy)
                                                                ));
                                                            let str_value_4 = str_value_4_storage
                                                                .create(|dst| {
                                                                    super::as_string::init(dst);
                                                                });
                                                            super::as_string::format_name(
                                                                str_value_4,
                                                                c_text(c"Shared type '%s' doesn't match the original declaration in other module"),
                                                                super::dispatch::c_type_info_get_name(*decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>()),
                                                            );
                                                            self::as_c_builder_write_error(
                                                                this,
                                                                str_value_4,
                                                                file,
                                                                node_2,
                                                            );
                                                        }
                                                    } else {
                                                        // Set the base class
                                                        *((super::as_typeinfo::cast_to_object_type(
                                                            *decl
                                                                .add(S_CLASS_DECLARATION_TYPE_INFO)
                                                                .cast::<Ptr>(),
                                                        ))
                                                        .add(AS_C_OBJECT_TYPE_DERIVED_FROM))
                                                        .cast::<Ptr>() = obj_type_2;
                                                        super::dispatch::c_type_info_add_ref_internal(
                                                            obj_type_2,
                                                        );
                                                    }
                                                }
                                            }
                                        } else {
                                            // The class implements an interface
                                            self::as_c_builder_add_interface_to_class(
                                                this, decl, node_2, obj_type_2,
                                            );
                                        }
                                    }
                                }
                            }
                            node_2 = *node_2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                        }
                    }
                }
                n_2 = n_2.wrapping_add(1u32);
            }
        }
    }
}

// asCBuilder::CompileClasses

// numTempl is the number of template instances that existed in the engine before the build begun
#[unsafe(export_name = "_ZN10asCBuilder14CompileClassesEj")]
pub(crate) unsafe extern "C" fn as_c_builder_compile_classes(this: Ptr, mut num_templ: u32) {
    unsafe {
        let mut n: u32 = 0u32;
        let mut to_validate_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let to_validate = to_validate_storage.create(|dst| {
            array::Array::<Ptr>::reserve(
                dst,
                ((array::get_length(this.add(AS_C_BUILDER_CLASS_DECLARATIONS)) as i32) as u32),
            );
        });
        // Order class declarations so that base classes are compiled before derived classes.
        // This will allow the derived classes to copy properties and methods in the next step.
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_CLASS_DECLARATIONS))) {
                'body_1: {
                    let mut decl: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_CLASS_DECLARATIONS), n))
                            .cast::<Ptr>();
                    let mut derived: Ptr = super::as_typeinfo::cast_to_object_type(
                        *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                    );
                    let mut base: Ptr = *derived.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>();
                    if base.is_null() {
                        break 'body_1;
                    }
                    // If the base class is found after the derived class, then move the derived class to the end of the list
                    {
                        let mut m: u32 = n.wrapping_add(1i32 as u32);
                        'cycle_2: while (m < array::get_length(
                            this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                        )) {
                            {
                                let mut decl_base: Ptr = *(array::Array::<Ptr>::at(
                                    this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                                    m,
                                ))
                                .cast::<Ptr>();
                                if (base
                                    == *decl_base.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>())
                                {
                                    array::Array::<Ptr>::remove_index(
                                        this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                                        n,
                                    );
                                    array::Array::<Ptr>::push_last(
                                        this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                                        (&raw mut decl).cast::<u8>(),
                                    );
                                    // Decrease index so that we don't skip an entry
                                    n = n.wrapping_sub(1u32);
                                    break 'cycle_2;
                                }
                            }
                            m = m.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Go through each of the classes and register the object type descriptions
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_CLASS_DECLARATIONS))) {
                {
                    let mut decl_2: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_CLASS_DECLARATIONS), n))
                            .cast::<Ptr>();
                    let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(
                        *decl_2.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                    );
                    if (*decl_2
                        .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                        .cast::<bool>())
                    {
                        // Set the declaration as validated already, so that other
                        // types that contain this will accept this type
                        *decl_2.add(S_CLASS_DECLARATION_VALID_STATE).cast::<i32>() = 1i32;
                    }
                    // Methods included from mixin classes should take precedence over inherited methods
                    self::as_c_builder_include_methods_from_mixins(this, decl_2);
                    // Add all properties and methods from the base class
                    if (!(*decl_2
                        .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                        .cast::<bool>())
                        && !(*ot.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>()).is_null())
                    {
                        let mut base_type: Ptr =
                            *ot.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>();
                        // The derived class inherits all interfaces from the base class
                        {
                            let mut m_2: u32 = (0i32 as u32);
                            while (m_2
                                < array::get_length(base_type.add(AS_C_OBJECT_TYPE_INTERFACES)))
                            {
                                {
                                    if (!(super::dispatch::c_object_type_implements(
                                        ot,
                                        *(array::Array::<Ptr>::at(
                                            base_type.add(AS_C_OBJECT_TYPE_INTERFACES),
                                            m_2,
                                        ))
                                        .cast::<Ptr>(),
                                    ))) {
                                        array::Array::<Ptr>::push_last(
                                            ot.add(AS_C_OBJECT_TYPE_INTERFACES),
                                            array::Array::<Ptr>::at(
                                                base_type.add(AS_C_OBJECT_TYPE_INTERFACES),
                                                m_2,
                                            ),
                                        );
                                    }
                                }
                                m_2 = m_2.wrapping_add(1u32);
                            }
                        }
                        // Copy properties from base class to derived class
                        {
                            let mut p: u32 = (0i32 as u32);
                            while (p < array::get_length(
                                base_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                            )) {
                                {
                                    let mut prop: Ptr = self::as_c_builder_add_property_to_class(
                                        this,
                                        decl_2,
                                        (*(array::Array::<Ptr>::at(
                                            base_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                            p,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_OBJECT_PROPERTY_NAME),
                                        (*(array::Array::<Ptr>::at(
                                            base_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                            p,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_OBJECT_PROPERTY_TYPE),
                                        *((*(array::Array::<Ptr>::at(
                                            base_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                            p,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_OBJECT_PROPERTY_IS_PRIVATE))
                                        .cast::<bool>(),
                                        *((*(array::Array::<Ptr>::at(
                                            base_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                            p,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_OBJECT_PROPERTY_IS_PROTECTED))
                                        .cast::<bool>(),
                                        true,
                                        NULL,
                                        NULL,
                                    );

                                    {
                                        prop;
                                    };
                                }
                                p = p.wrapping_add(1u32);
                            }
                        }
                        // Copy methods from base class to derived class
                        {
                            let mut m_3: u32 = (0i32 as u32);
                            while (m_3 < array::get_length(base_type.add(AS_C_OBJECT_TYPE_METHODS)))
                            {
                                {
                                    // If the derived class implements the same method, then don't add the base class' method
                                    let mut base_func: Ptr =
                                        self::as_c_builder_get_function_description(
                                            this,
                                            *(array::Array::<i32>::at(
                                                base_type.add(AS_C_OBJECT_TYPE_METHODS),
                                                m_3,
                                            ))
                                            .cast::<i32>(),
                                        );
                                    let mut derived_func: Ptr = null_mut::<u8>();
                                    let mut found: bool = false;
                                    {
                                        let mut d: u32 = (0i32 as u32);
                                        'cycle_7: while (d < array::get_length(
                                            ot.add(AS_C_OBJECT_TYPE_METHODS),
                                        )) {
                                            {
                                                derived_func =
                                                    self::as_c_builder_get_function_description(
                                                        this,
                                                        *(array::Array::<i32>::at(
                                                            ot.add(AS_C_OBJECT_TYPE_METHODS),
                                                            d,
                                                        ))
                                                        .cast::<i32>(),
                                                    );
                                                if (((super::as_string::eq_c(
                                                    base_func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                                    c_text(c"opConv"),
                                                ) || super::as_string::eq_c(
                                                    base_func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                                    c_text(c"opImplConv"),
                                                )) || super::as_string::eq_c(
                                                    base_func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                                    c_text(c"opCast"),
                                                )) || super::as_string::eq_c(
                                                    base_func.add(AS_C_SCRIPT_FUNCTION_NAME),
                                                    c_text(c"opImplCast"),
                                                )) {
                                                    // For the opConv and opCast methods, the return type can differ if they are different methods
                                                    if (super::as_string::eq(derived_func.add(AS_C_SCRIPT_FUNCTION_NAME), base_func.add(AS_C_SCRIPT_FUNCTION_NAME))
                                                        && super::as_scriptfunction::as_c_script_function_is_signature_except_name_equal(derived_func, base_func))
                                                    {
                                                        if super::dispatch::c_script_function_is_final(base_func) {
                                                            let mut msg_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                                            let msg = msg_storage.create(|dst| {
                                                                super::as_string::init(dst);
                                                            });
                                                            super::as_string::format_name(
                                                                msg,
                                                                c_text(c"Method '%s' declared as final and cannot be overridden"),
                                                                super::dispatch::c_script_function_get_declaration(base_func),
                                                            );
                                                            self::as_c_builder_write_error(
                                                                this,
                                                                msg,
                                                                *decl_2.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                                                *decl_2.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>(),
                                                            );
                                                        }
                                                        // Move the function from the methods array to the virtualFunctionTable
                                                        array::Array::<i32>::remove_index(ot.add(AS_C_OBJECT_TYPE_METHODS), d);
                                                        array::Array::<Ptr>::push_last(ot.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE), (&raw mut derived_func).cast::<u8>());
                                                        found = true;
                                                        break 'cycle_7;
                                                    }
                                                } else {
                                                    if (super::as_string::eq(derived_func.add(AS_C_SCRIPT_FUNCTION_NAME), base_func.add(AS_C_SCRIPT_FUNCTION_NAME))
                                                        && super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_return_type_equal(derived_func, base_func))
                                                    {
                                                        if (super::as_datatype::as_c_data_type_different(
                                                            base_func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                                            derived_func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                                        )) {
                                                            let mut msg_2_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                                            let msg_2 = msg_2_storage.create(|dst| {
                                                                super::as_string::init(dst);
                                                            });
                                                            super::as_string::format_name(
                                                                msg_2,
                                                                c_text(c"The method in the derived class must have the same return type as in the base class: '%s'"),
                                                                super::dispatch::c_script_function_get_declaration(base_func),
                                                            );
                                                            self::as_c_builder_write_error(
                                                                this,
                                                                msg_2,
                                                                *decl_2.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                                                *decl_2.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>(),
                                                            );
                                                        }
                                                        if super::dispatch::c_script_function_is_final(base_func) {
                                                            let mut msg_3_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                                            let msg_3 = msg_3_storage.create(|dst| {
                                                                super::as_string::init(dst);
                                                            });
                                                            super::as_string::format_name(
                                                                msg_3,
                                                                c_text(c"Method '%s' declared as final and cannot be overridden"),
                                                                super::dispatch::c_script_function_get_declaration(base_func),
                                                            );
                                                            self::as_c_builder_write_error(
                                                                this,
                                                                msg_3,
                                                                *decl_2.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                                                *decl_2.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>(),
                                                            );
                                                        }
                                                        // Move the function from the methods array to the virtualFunctionTable
                                                        array::Array::<i32>::remove_index(ot.add(AS_C_OBJECT_TYPE_METHODS), d);
                                                        array::Array::<Ptr>::push_last(ot.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE), (&raw mut derived_func).cast::<u8>());
                                                        found = true;
                                                        break 'cycle_7;
                                                    }
                                                }
                                            }
                                            d = d.wrapping_add(1u32);
                                        }
                                    }
                                    if (!found) {
                                        // Push the base class function on the virtual function table
                                        array::Array::<Ptr>::push_last(
                                            ot.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                                            array::Array::<Ptr>::at(
                                                base_type
                                                    .add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                                                m_3,
                                            ),
                                        );
                                        super::as_scriptfunction::as_c_script_function_add_ref_internal(
                                            *(array::Array::<Ptr>::at(
                                                base_type
                                                    .add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                                                m_3,
                                            ))
                                            .cast::<Ptr>(),
                                        );
                                        self::as_c_builder_check_for_conflicts_due_to_default_args(
                                            this,
                                            *decl_2.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                            *decl_2.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>(),
                                            *(array::Array::<Ptr>::at(
                                                base_type
                                                    .add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                                                m_3,
                                            ))
                                            .cast::<Ptr>(),
                                            ot,
                                        );
                                    }
                                    array::Array::<i32>::push_last(
                                        ot.add(AS_C_OBJECT_TYPE_METHODS),
                                        array::Array::<i32>::at(
                                            base_type.add(AS_C_OBJECT_TYPE_METHODS),
                                            m_3,
                                        ),
                                    );
                                    super::as_scriptfunction::as_c_script_function_add_ref_internal(
                                        *(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                            (*(array::Array::<i32>::at(
                                                base_type.add(AS_C_OBJECT_TYPE_METHODS),
                                                m_3,
                                            ))
                                            .cast::<i32>()
                                                as u32),
                                        ))
                                        .cast::<Ptr>(),
                                    );
                                }
                                m_3 = m_3.wrapping_add(1u32);
                            }
                        }
                    }
                    if (!(*decl_2
                        .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                        .cast::<bool>()))
                    {
                        // Move this class' methods into the virtual function table
                        {
                            let mut m_4: u32 = (0i32 as u32);
                            while (m_4 < array::get_length(ot.add(AS_C_OBJECT_TYPE_METHODS))) {
                                {
                                    let mut func: Ptr = self::as_c_builder_get_function_description(
                                        this,
                                        *(array::Array::<i32>::at(
                                            ot.add(AS_C_OBJECT_TYPE_METHODS),
                                            m_4,
                                        ))
                                        .cast::<i32>(),
                                    );
                                    if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>()
                                        != AS_FUNC_VIRTUAL)
                                    {
                                        // Move the reference from the method list to the virtual function list
                                        array::Array::<i32>::remove_index(
                                            ot.add(AS_C_OBJECT_TYPE_METHODS),
                                            m_4,
                                        );
                                        array::Array::<Ptr>::push_last(
                                            ot.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                                            (&raw mut func).cast::<u8>(),
                                        );
                                        // Substitute the function description in the method list for a virtual method
                                        // Make sure the methods are in the same order as the virtual function table
                                        {
                                            let mut tmp = std::pin::pin!(Storage::<4>::new(None));
                                            array::Array::<i32>::push_last(
                                                ot.add(AS_C_OBJECT_TYPE_METHODS),
                                                tmp.put(
                                                    self::as_c_builder_create_virtual_function(
                                                        this,
                                                        func,
                                                        (array::get_length(ot.add(
                                                            AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE,
                                                        ))
                                                            as i32)
                                                            .wrapping_sub(1i32),
                                                    ),
                                                ),
                                            );
                                        }
                                        m_4 = m_4.wrapping_sub(1u32);
                                    }
                                }
                                m_4 = m_4.wrapping_add(1u32);
                            }
                        }
                        // Make virtual function table chunks for each implemented interface
                        {
                            let mut m_5: u32 = (0i32 as u32);
                            while (m_5 < array::get_length(ot.add(AS_C_OBJECT_TYPE_INTERFACES))) {
                                {
                                    let mut intf: Ptr = *(array::Array::<Ptr>::at(
                                        ot.add(AS_C_OBJECT_TYPE_INTERFACES),
                                        m_5,
                                    ))
                                    .cast::<Ptr>();
                                    // Add all the interface's functions to the virtual function table
                                    let mut offset: u32 = array::get_length(
                                        ot.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                                    );
                                    array::Array::<u32>::push_last(
                                        ot.add(AS_C_OBJECT_TYPE_INTERFACE_VFT_OFFSETS),
                                        (&raw mut offset).cast::<u8>(),
                                    );
                                    {
                                        let mut j: u32 = (0i32 as u32);
                                        while (j < array::get_length(
                                            intf.add(AS_C_OBJECT_TYPE_METHODS),
                                        )) {
                                            'body_10: {
                                                let mut intf_func: Ptr =
                                                    self::as_c_builder_get_function_description(
                                                        this,
                                                        *(array::Array::<i32>::at(
                                                            intf.add(AS_C_OBJECT_TYPE_METHODS),
                                                            j,
                                                        ))
                                                        .cast::<i32>(),
                                                    );
                                                // Only create the table for functions that are explicitly from this interface,
                                                // inherited interface methods will be put in that interface's table.
                                                if (*intf_func
                                                    .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                    .cast::<Ptr>()
                                                    != intf)
                                                {
                                                    break 'body_10;
                                                }

                                                // Find the interface function in the list of methods
                                                let mut real_func: Ptr = null_mut::<u8>();
                                                {
                                                    let mut p_2: u32 = (0i32 as u32);
                                                    'cycle_11: while (p_2
                                                        < array::get_length(
                                                            ot.add(AS_C_OBJECT_TYPE_METHODS),
                                                        ))
                                                    {
                                                        {
                                                            let mut func_2: Ptr = self::as_c_builder_get_function_description(
                                                                this,
                                                                *(array::Array::<i32>::at(ot.add(AS_C_OBJECT_TYPE_METHODS), p_2)).cast::<i32>(),
                                                            );
                                                            if (*func_2.add(AS_C_SCRIPT_FUNCTION_SIGNATURE_ID).cast::<i32>()
                                                                == *intf_func.add(AS_C_SCRIPT_FUNCTION_SIGNATURE_ID).cast::<i32>())
                                                            {
                                                                if (*func_2.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_VIRTUAL) {
                                                                    real_func = *(array::Array::<Ptr>::at(
                                                                        ot.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                                                                        (*func_2.add(AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX).cast::<i32>() as u32),
                                                                    ))
                                                                    .cast::<Ptr>();
                                                                }
                                                                break 'cycle_11;
                                                            }
                                                        }
                                                        p_2 = p_2.wrapping_add(1u32);
                                                    }
                                                }
                                                // If realFunc is still null, the interface was not
                                                // implemented and we error out later in the checks.
                                                array::Array::<Ptr>::push_last(
                                                    ot.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                                                    (&raw mut real_func).cast::<u8>(),
                                                );
                                                if (!real_func.is_null()) {
                                                    super::as_scriptfunction::as_c_script_function_add_ref_internal(
                                                        real_func,
                                                    );
                                                }
                                            }
                                            j = j.wrapping_add(1u32);
                                        }
                                    }
                                }
                                m_5 = m_5.wrapping_add(1u32);
                            }
                        }
                    }
                    // Enumerate each of the declared properties
                    let mut node: Ptr =
                        *((*((*decl_2.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_NODE_FIRST_CHILD))
                        .cast::<Ptr>())
                        .add(AS_C_SCRIPT_NODE_NEXT))
                        .cast::<Ptr>();
                    // Skip list of classes and interfaces
                    while (!node.is_null()
                        && ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                            == (SN_IDENTIFIER as i32)))
                    {
                        node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                    }
                    while (!node.is_null()
                        && ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                            == (SN_DECLARATION as i32)))
                    {
                        let mut nd: Ptr = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
                        // Is the property declared as private or protected?
                        let mut is_private: bool = false;
                        let mut is_protected: bool = false;
                        if (!nd.is_null()
                            && ((*nd.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_PRIVATE as i32)))
                        {
                            is_private = true;
                            nd = *nd.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                        } else {
                            if (!nd.is_null()
                                && ((*nd.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                                    == (TT_PROTECTED as i32)))
                            {
                                is_protected = true;
                                nd = *nd.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                            }
                        }
                        // Determine the type of the property
                        let mut file: Ptr = *decl_2.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>();
                        let mut dt_storage =
                            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                        let dt = dt_storage.create(|dst| {
                            self::as_c_builder_create_data_type_from_node(
                                dst,
                                this,
                                nd,
                                file,
                                *ot.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                                false,
                                ot,
                                true,
                                NULL,
                            );
                        });
                        if ((super::as_typeinfo::as_c_type_info_is_shared(ot)
                            && !super::as_datatype::info(dt).is_null())
                            && !(super::as_typeinfo::as_c_type_info_is_shared(
                                super::as_datatype::info(dt),
                            )))
                        {
                            let mut msg_4_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let msg_4 = msg_4_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                msg_4,
                                c_text(c"Shared code cannot use non-shared type '%s'"),
                                super::as_string::address(
                                    super::as_datatype::info(dt).add(AS_C_TYPE_INFO_NAME),
                                ),
                            );
                            self::as_c_builder_write_error(this, msg_4, file, node);
                        }
                        if super::as_datatype::as_c_data_type_is_read_only(dt) {
                            {
                                let mut tmp_2 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_builder_write_error(
                                    this,
                                    tmp_2.create(|dst| {
                                        super::as_string::from_c(
                                            dst,
                                            c_text(c"Class properties cannot be declared as const"),
                                        );
                                    }),
                                    file,
                                    node,
                                );
                            }
                        }
                        // Multiple properties can be declared separated by ,
                        nd = *nd.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                        while (!nd.is_null()) {
                            let mut name_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let name = name_storage.create(|dst| {
                                super::as_string::from_bytes(
                                    dst,
                                    array_element::<1>(
                                        *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                                        *nd.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                                    ),
                                    *nd.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                                );
                            });
                            if (!(*decl_2
                                .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                                .cast::<bool>()))
                            {
                                self::as_c_builder_check_name_conflict_member(
                                    this,
                                    ot,
                                    super::as_string::address(name),
                                    nd,
                                    file,
                                    true,
                                );
                                self::as_c_builder_add_property_to_class(
                                    this,
                                    decl_2,
                                    name,
                                    dt,
                                    is_private,
                                    is_protected,
                                    false,
                                    file,
                                    nd,
                                );
                            } else {
                                // Verify that the property exists in the original declaration
                                let mut found_2: bool = false;
                                {
                                    let mut p_3: u32 = (0i32 as u32);
                                    'cycle_15: while (p_3
                                        < array::get_length(ot.add(AS_C_OBJECT_TYPE_PROPERTIES)))
                                    {
                                        {
                                            let mut prop_2: Ptr = *(array::Array::<Ptr>::at(
                                                ot.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                                p_3,
                                            ))
                                            .cast::<Ptr>();
                                            if (((((*prop_2
                                                .add(AS_C_OBJECT_PROPERTY_IS_PRIVATE)
                                                .cast::<bool>()
                                                as i32)
                                                == (is_private as i32))
                                                && ((*prop_2
                                                    .add(AS_C_OBJECT_PROPERTY_IS_PROTECTED)
                                                    .cast::<bool>()
                                                    as i32)
                                                    == (is_protected as i32)))
                                                && super::as_string::eq(
                                                    prop_2.add(AS_C_OBJECT_PROPERTY_NAME),
                                                    name,
                                                ))
                                                && super::as_datatype::as_c_data_type_is_equal_except_ref(
                                                    prop_2.add(AS_C_OBJECT_PROPERTY_TYPE),
                                                    dt,
                                                ))
                                            {
                                                found_2 = true;
                                                break 'cycle_15;
                                            }
                                        }
                                        p_3 = p_3.wrapping_add(1u32);
                                    }
                                }
                                if (!found_2) {
                                    let mut str_value_storage = std::pin::pin!(Storage::<24>::new(
                                        Some(as_string::destroy)
                                    ));
                                    let str_value = str_value_storage.create(|dst| {
                                        super::as_string::init(dst);
                                    });
                                    super::as_string::format_name(
                                        str_value,
                                        c_text(c"Shared type '%s' doesn't match the original declaration in other module"),
                                        super::dispatch::c_type_info_get_name(ot),
                                    );
                                    self::as_c_builder_write_error(this, str_value, file, nd);
                                }
                            }
                            // Skip the initialization node
                            if (!(*nd.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null()
                                && ((*((*nd.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_NODE_NODE_TYPE))
                                .cast::<u32>() as i32)
                                    != (SN_IDENTIFIER as i32)))
                            {
                                nd = *nd.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                            }
                            nd = *nd.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                        }
                        node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                    }
                    // Add properties from included mixin classes that don't conflict with existing properties
                    self::as_c_builder_include_properties_from_mixins(this, decl_2);
                    if (!(*decl_2
                        .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                        .cast::<bool>()))
                    {
                        array::Array::<Ptr>::push_last(to_validate, (&raw mut decl_2).cast::<u8>());
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Verify that all interface methods are implemented in the classes
        // We do this here so the base class' methods have already been inherited
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_CLASS_DECLARATIONS))) {
                'body_16: {
                    let mut decl_3: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_CLASS_DECLARATIONS), n))
                            .cast::<Ptr>();
                    if (*decl_3
                        .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                        .cast::<bool>())
                    {
                        break 'body_16;
                    }
                    let mut ot_2: Ptr = super::as_typeinfo::cast_to_object_type(
                        *decl_3.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                    );
                    let mut override_validations_storage =
                        std::pin::pin!(Storage::<32>::new(Some(array::Array::<u8>::destroy)));
                    let override_validations = override_validations_storage.create(|dst| {
                        array::Array::<u8>::reserve(
                            dst,
                            super::dispatch::c_object_type_get_method_count(ot_2),
                        );
                    });
                    {
                        let mut k: u32 = (0i32 as u32);
                        while (k < array::get_length(ot_2.add(AS_C_OBJECT_TYPE_METHODS))) {
                            {
                                {
                                    let mut tmp_3 = std::pin::pin!(Storage::<1>::new(None));
                                    array::Array::<u8>::push_last(
                                        override_validations,
                                        tmp_3.put(
                                            !(super::dispatch::c_script_function_is_override(
                                                super::dispatch::c_object_type_get_method_by_index(
                                                    ot_2, k, false,
                                                ),
                                            )),
                                        ),
                                    );
                                }
                            }
                            k = k.wrapping_add(1u32);
                        }
                    }
                    {
                        let mut m_6: u32 = (0i32 as u32);
                        while (m_6 < array::get_length(ot_2.add(AS_C_OBJECT_TYPE_INTERFACES))) {
                            {
                                let mut obj_type: Ptr = *(array::Array::<Ptr>::at(
                                    ot_2.add(AS_C_OBJECT_TYPE_INTERFACES),
                                    m_6,
                                ))
                                .cast::<Ptr>();
                                {
                                    let mut i: u32 = (0i32 as u32);
                                    while (i < array::get_length(
                                        obj_type.add(AS_C_OBJECT_TYPE_METHODS),
                                    )) {
                                        'body_19: {
                                            // Only check the interface methods that was explicitly declared in this interface
                                            // Methods that was inherited from other interfaces will be checked in those interfaces
                                            if (obj_type
                                                != *((*(array::Array::<Ptr>::at(
                                                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                    (*(array::Array::<i32>::at(
                                                        obj_type.add(AS_C_OBJECT_TYPE_METHODS),
                                                        i,
                                                    ))
                                                    .cast::<i32>()
                                                        as u32),
                                                ))
                                                .cast::<Ptr>())
                                                .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE))
                                                .cast::<Ptr>())
                                            {
                                                break 'body_19;
                                            }
                                            let mut override_index: u32 = 0u32;
                                            if (!(self::as_c_builder_does_method_exist(
                                                this,
                                                ot_2,
                                                *(array::Array::<i32>::at(
                                                    obj_type.add(AS_C_OBJECT_TYPE_METHODS),
                                                    i,
                                                ))
                                                .cast::<i32>(),
                                                (&raw mut override_index).cast::<u8>(),
                                            ))) {
                                                let mut str_value_2_storage = std::pin::pin!(
                                                    Storage::<24>::new(Some(as_string::destroy))
                                                );
                                                let str_value_2 =
                                                    str_value_2_storage.create(|dst| {
                                                        super::as_string::init(dst);
                                                    });
                                                {
                                                    let mut tmp_4 =
                                                        std::pin::pin!(Storage::<24>::new(Some(
                                                            as_string::destroy
                                                        )));
                                                    super::as_string::format_name(
                                                        str_value_2,
                                                        c_text(c"Missing implementation of '%s'"),
                                                        super::as_string::address(tmp_4.create(|dst| {
                                                            super::as_scriptengine::as_c_script_engine_get_function_declaration(
                                                                dst,
                                                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                                                *(array::Array::<i32>::at(obj_type.add(AS_C_OBJECT_TYPE_METHODS), i)).cast::<i32>(),);
                                                        })),
                                                    );
                                                }
                                                self::as_c_builder_write_error(
                                                    this,
                                                    str_value_2,
                                                    *decl_3
                                                        .add(S_CLASS_DECLARATION_SCRIPT)
                                                        .cast::<Ptr>(),
                                                    *decl_3
                                                        .add(S_CLASS_DECLARATION_NODE)
                                                        .cast::<Ptr>(),
                                                );
                                            } else {
                                                *array::Array::<u8>::at(
                                                    override_validations,
                                                    override_index,
                                                )
                                                .cast::<bool>() = true;
                                            }
                                        }
                                        i = i.wrapping_add(1u32);
                                    }
                                }
                            }
                            m_6 = m_6.wrapping_add(1u32);
                        }
                    }
                    let mut has_base_class: bool =
                        !(*ot_2.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>()).is_null();
                    {
                        let mut j_2: u32 = (0i32 as u32);
                        while (j_2 < array::get_length(override_validations)) {
                            {
                                if (!(*array::Array::<u8>::at(override_validations, j_2)
                                    .cast::<bool>())
                                    && (!has_base_class
                                        || !(self::as_c_builder_does_method_exist(
                                            this,
                                            *ot_2.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>(),
                                            *(array::Array::<i32>::at(
                                                ot_2.add(AS_C_OBJECT_TYPE_METHODS),
                                                j_2,
                                            ))
                                            .cast::<i32>(),
                                            NULL,
                                        ))))
                                {
                                    let mut msg_5_storage = std::pin::pin!(Storage::<24>::new(
                                        Some(as_string::destroy)
                                    ));
                                    let msg_5 = msg_5_storage.create(|dst| {
                                        super::as_string::init(dst);
                                    });
                                    super::as_string::format_name(
                                        msg_5,
                                        c_text(c"Method '%s' marked as override but does not replace any base class or interface method"),
                                        super::dispatch::i_script_function_get_declaration(super::dispatch::c_object_type_get_method_by_index(ot_2, j_2, false)),
                                    );
                                    self::as_c_builder_write_error(
                                        this,
                                        msg_5,
                                        *decl_3.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                        *decl_3.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>(),
                                    );
                                }
                            }
                            j_2 = j_2.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Verify that the declared structures are valid, e.g. that the structure
        // doesn't contain a member of its own type directly or indirectly
        'cycle_21: while (array::get_length(to_validate) > (0i32 as u32)) {
            let mut num_classes: u32 = array::get_length(to_validate);
            let mut to_validate_next_storage =
                std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
            let to_validate_next = to_validate_next_storage.create(|dst| {
                array::Array::<Ptr>::reserve(dst, ((array::get_length(to_validate) as i32) as u32));
            });
            while (array::get_length(to_validate) > (0i32 as u32)) {
                let mut decl_4: Ptr = *(array::Array::<Ptr>::at(
                    to_validate,
                    array::get_length(to_validate).wrapping_sub(1i32 as u32),
                ))
                .cast::<Ptr>();
                let mut ot_3: Ptr = super::as_typeinfo::cast_to_object_type(
                    *decl_4.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                );
                let mut valid_state: i32 = 1i32;
                {
                    n = (0i32 as u32);
                    'cycle_23: while (n < array::get_length(ot_3.add(AS_C_OBJECT_TYPE_PROPERTIES)))
                    {
                        {
                            // A valid structure is one that uses only primitives or other valid objects
                            let mut prop_3: Ptr = *(array::Array::<Ptr>::at(
                                ot_3.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                n,
                            ))
                            .cast::<Ptr>();
                            let mut dt_2_storage = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            let dt_2 = dt_2_storage.create(|dst| {
                                super::as_datatype::init_from(
                                    dst,
                                    prop_3.add(AS_C_OBJECT_PROPERTY_TYPE),
                                );
                            });
                            if (super::as_datatype::as_c_data_type_is_object(dt_2)
                                && !super::as_datatype::object_handle(dt_2))
                            {
                                // Find the class declaration
                                let mut pdecl: Ptr = null_mut::<u8>();
                                {
                                    let mut p_4: u32 = (0i32 as u32);
                                    'cycle_24: while (p_4
                                        < array::get_length(
                                            this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                                        ))
                                    {
                                        {
                                            if (*((*(array::Array::<Ptr>::at(
                                                this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                                                p_4,
                                            ))
                                            .cast::<Ptr>())
                                            .add(S_CLASS_DECLARATION_TYPE_INFO))
                                            .cast::<Ptr>()
                                                == super::as_datatype::info(dt_2))
                                            {
                                                pdecl = *(array::Array::<Ptr>::at(
                                                    this.add(AS_C_BUILDER_CLASS_DECLARATIONS),
                                                    p_4,
                                                ))
                                                .cast::<Ptr>();
                                                break 'cycle_24;
                                            }
                                        }
                                        p_4 = p_4.wrapping_add(1u32);
                                    }
                                }
                                if (!pdecl.is_null()) {
                                    if (*pdecl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>()
                                        == *decl_4.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>())
                                    {
                                        {
                                            let mut tmp_5 = std::pin::pin!(Storage::<24>::new(
                                                Some(as_string::destroy)
                                            ));
                                            self::as_c_builder_write_error(
                                                this,
                                                tmp_5.create(|dst| {
                                                    super::as_string::from_c(
                                                        dst,
                                                        c_text(c"Illegal member type"),
                                                    );
                                                }),
                                                *decl_4
                                                    .add(S_CLASS_DECLARATION_SCRIPT)
                                                    .cast::<Ptr>(),
                                                *decl_4.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>(),
                                            );
                                        }
                                        valid_state = 2i32;
                                        break 'cycle_23;
                                    } else {
                                        if (*pdecl
                                            .add(S_CLASS_DECLARATION_VALID_STATE)
                                            .cast::<i32>()
                                            != 1i32)
                                        {
                                            valid_state = *pdecl
                                                .add(S_CLASS_DECLARATION_VALID_STATE)
                                                .cast::<i32>();
                                            break 'cycle_23;
                                        }
                                    }
                                }
                            }
                        }
                        n = n.wrapping_add(1u32);
                    }
                }
                if (valid_state == 1i32) {
                    *decl_4.add(S_CLASS_DECLARATION_VALID_STATE).cast::<i32>() = 1i32;
                    array::Array::<Ptr>::pop_last(to_validate);
                } else {
                    if (valid_state == 2i32) {
                        *decl_4.add(S_CLASS_DECLARATION_VALID_STATE).cast::<i32>() = 2i32;
                        array::Array::<Ptr>::pop_last(to_validate);
                    } else {
                        {
                            let mut tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            array::Array::<Ptr>::push_last(
                                to_validate_next,
                                tmp_6.put(array::Array::<Ptr>::pop_last(to_validate)),
                            );
                        }
                    }
                }
            }
            array::Array::<Ptr>::assign(to_validate, to_validate_next);
            array::Array::<Ptr>::set_length(to_validate_next, (0i32 as u32));
            if (num_classes == array::get_length(to_validate)) {
                {
                    let mut tmp_7 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_builder_write_error(
                        this,
                        tmp_7.create(|dst| {
                            super::as_string::from_c(dst, c_text(c"Illegal member type"));
                        }),
                        *((*(array::Array::<Ptr>::at(to_validate, (0i32 as u32))).cast::<Ptr>())
                            .add(S_CLASS_DECLARATION_SCRIPT))
                        .cast::<Ptr>(),
                        *((*(array::Array::<Ptr>::at(to_validate, (0i32 as u32))).cast::<Ptr>())
                            .add(S_CLASS_DECLARATION_NODE))
                        .cast::<Ptr>(),
                    );
                }
                break 'cycle_21;
            }
        }
        if (*this.add(AS_C_BUILDER_NUM_ERRORS).cast::<i32>() > 0i32) {
            return;
        }
        let mut types_to_validate_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let types_to_validate = types_to_validate_storage.create(|dst| {
            array::init(dst);
        });
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_BUILDER_CLASS_DECLARATIONS))) {
                'body_25: {
                    // Existing shared classes won't need evaluating, nor interfaces
                    let mut decl_5: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_BUILDER_CLASS_DECLARATIONS), n))
                            .cast::<Ptr>();
                    if (*decl_5
                        .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                        .cast::<bool>())
                    {
                        break 'body_25;
                    }
                    let mut ot_4: Ptr = super::as_typeinfo::cast_to_object_type(
                        *decl_5.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                    );
                    if super::as_objecttype::as_c_object_type_is_interface(ot_4) {
                        break 'body_25;
                    }
                    array::Array::<Ptr>::push_last(types_to_validate, (&raw mut ot_4).cast::<u8>());
                }
                n = n.wrapping_add(1u32);
            }
        }
        let mut num_reevaluations: u32 = (0i32 as u32);
        'cycle_26: while (array::get_length(types_to_validate) != 0u32) {
            'body_26: {
                if (num_reevaluations > array::get_length(types_to_validate)) {
                    // No types could be completely evaluated in the last iteration so
                    // we consider the remaining types in the array as garbage collected
                    break 'cycle_26;
                }
                let mut type_value: Ptr =
                    *(array::Array::<Ptr>::at(types_to_validate, (0i32 as u32))).cast::<Ptr>();
                array::Array::<Ptr>::remove_index(types_to_validate, (0i32 as u32));
                // If the type inherits from another type that is yet to be validated, then reinsert it at the end
                if (!(*type_value.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>()).is_null()
                    && array::Array::<Ptr>::exists(
                        types_to_validate,
                        type_value.add(AS_C_OBJECT_TYPE_DERIVED_FROM),
                    ))
                {
                    array::Array::<Ptr>::push_last(
                        types_to_validate,
                        (&raw mut type_value).cast::<u8>(),
                    );
                    num_reevaluations = num_reevaluations.wrapping_add(1u32);
                    break 'body_26;
                }
                // If the type inherits from a known garbage collected type, then this type must also be garbage collected
                if (!(*type_value.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>()).is_null()
                    && ((*((*type_value.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_FLAGS))
                    .cast::<u32>()
                        & AS_OBJ_GC)
                        != 0u32))
                {
                    {
                        let place = type_value.add(AS_C_TYPE_INFO_FLAGS);
                        *place.cast::<u32>() = (*place.cast::<u32>() | AS_OBJ_GC);
                    };
                    break 'body_26;
                }
                // Evaluate template instances (silently) before verifying each of the classes, since it is possible that
                // a class will be marked as non-garbage collected, which in turn will mark the template instance that uses
                // it as non-garbage collected, which in turn means the class that contains the array also do not have to be
                // garbage collected
                self::as_c_builder_evaluate_template_instances(this, num_templ, true);
                // Is there some path in which this structure is involved in circular references?
                // If the type contains a member of a type that is yet to be validated, then reinsert it at the end
                let mut must_reevaluate: bool = false;
                let mut gc: bool = false;
                {
                    let mut p_5: u32 = (0i32 as u32);
                    'cycle_27: while (p_5
                        < array::get_length(type_value.add(AS_C_OBJECT_TYPE_PROPERTIES)))
                    {
                        'body_27: {
                            let mut dt_3_storage = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            let dt_3 = dt_3_storage.create(|dst| {
                                super::as_datatype::init_from(
                                    dst,
                                    (*(array::Array::<Ptr>::at(
                                        type_value.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                        p_5,
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_C_OBJECT_PROPERTY_TYPE),
                                );
                            });
                            if super::as_datatype::as_c_data_type_is_funcdef(dt_3) {
                                gc = true;
                                break 'cycle_27;
                            }
                            if (!super::as_datatype::as_c_data_type_is_object(dt_3)) {
                                break 'body_27;
                            }
                            if ({
                                let mut tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                                array::Array::<Ptr>::exists(
                                    types_to_validate,
                                    tmp_8.put(super::as_typeinfo::cast_to_object_type(
                                        super::as_datatype::info(dt_3),
                                    )),
                                )
                            }) {
                                must_reevaluate = true;
                            } else {
                                if super::as_datatype::as_c_data_type_is_template(dt_3) {
                                    // Check if any of the subtypes are yet to be evaluated
                                    let mut skip: bool = false;
                                    {
                                        let mut s: u32 = (0i32 as u32);
                                        'cycle_28: while (s
                                            < super::dispatch::c_type_info_get_sub_type_count(
                                                super::as_datatype::info(dt_3),
                                            ))
                                        {
                                            {
                                                let mut t: Ptr =
                                                    super::dispatch::c_type_info_get_sub_type(
                                                        super::as_datatype::info(dt_3),
                                                        s,
                                                    );
                                                if (array::Array::<Ptr>::exists(
                                                    types_to_validate,
                                                    (&raw mut t).cast::<u8>(),
                                                )) {
                                                    must_reevaluate = true;
                                                    skip = true;
                                                    break 'cycle_28;
                                                }
                                            }
                                            s = s.wrapping_add(1u32);
                                        }
                                    }
                                    if skip {
                                        break 'body_27;
                                    }
                                }
                                if super::as_datatype::object_handle(dt_3) {
                                    // If it is known that the handle can't be involved in a circular reference
                                    // then this object doesn't need to be marked as garbage collected.
                                    let mut prop_4: Ptr = super::as_typeinfo::cast_to_object_type(
                                        super::as_datatype::info(dt_3),
                                    );
                                    if ((*prop_4.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                        & AS_OBJ_SCRIPT_OBJECT)
                                        != 0u32)
                                    {
                                        if ((*prop_4.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                            & AS_OBJ_NOINHERIT)
                                            != 0u32)
                                        {
                                            {
                                                let mut sp: u32 = (0i32 as u32);
                                                'cycle_29: while (sp
                                                    < array::get_length(
                                                        prop_4.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                                    ))
                                                {
                                                    {
                                                        let mut sdt_storage =
                                                            std::pin::pin!(Storage::<24>::new(
                                                                Some(super::as_datatype::destroy)
                                                            ));
                                                        let sdt = sdt_storage.create(|dst| {
                                                            super::as_datatype::init_from(
                                                                dst,
                                                                (*(array::Array::<Ptr>::at(
                                                                    prop_4.add(
                                                                        AS_C_OBJECT_TYPE_PROPERTIES,
                                                                    ),
                                                                    sp,
                                                                ))
                                                                .cast::<Ptr>())
                                                                .add(AS_C_OBJECT_PROPERTY_TYPE),
                                                            );
                                                        });
                                                        if super::as_datatype::as_c_data_type_is_object(sdt) {
                                                            if super::as_datatype::object_handle(
                                                                sdt,
                                                            ) {
                                                                // TODO: runtime optimize: If the handle is again to a final class, then we can recursively check if the circular reference can occur
                                                                if ((*super::as_datatype::info(sdt).add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                                                    & (((AS_OBJ_SCRIPT_OBJECT as i32) | (AS_OBJ_GC as i32)) as u32))
                                                                    != 0u32)
                                                                {
                                                                    gc = true;
                                                                    break 'cycle_29;
                                                                }
                                                            } else {
                                                                if ((*super::as_datatype::info(sdt).add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_GC) != 0u32) {
                                                                    // TODO: runtime optimize: Just because the member type is a potential circle doesn't mean that this one is.
                                                                    // Only if the object is of a type that can reference this type, either directly or indirectly
                                                                    gc = true;
                                                                    break 'cycle_29;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    sp = sp.wrapping_add(1u32);
                                                }
                                            }
                                            if gc {
                                                break 'cycle_27;
                                            }
                                        } else {
                                            // Assume it is garbage collected as it is not known at compile time what might inherit from this type
                                            gc = true;
                                            break 'cycle_27;
                                        }
                                    } else {
                                        if ((*prop_4.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                            & AS_OBJ_GC)
                                            != 0u32)
                                        {
                                            // If a type is not a script object, adopt its GC flag
                                            // TODO: runtime optimize: Just because an application registered class is garbage collected, doesn't mean it
                                            // can form a circular reference with this script class. Perhaps need a flag to tell
                                            // if the script classes that contains the type should be garbage collected or not.
                                            gc = true;
                                            break 'cycle_27;
                                        }
                                    }
                                } else {
                                    if ((*super::as_datatype::info(dt_3)
                                        .add(AS_C_TYPE_INFO_FLAGS)
                                        .cast::<u32>()
                                        & AS_OBJ_GC)
                                        != 0u32)
                                    {
                                        // TODO: runtime optimize: Just because the member type is a potential circle doesn't mean that this one is.
                                        // Only if the object is of a type that can reference this type, either directly or indirectly
                                        gc = true;
                                        break 'cycle_27;
                                    }
                                }
                            }
                        }
                        p_5 = p_5.wrapping_add(1u32);
                    }
                }
                // If the class wasn't found to require garbage collection, but it
                // contains another type that has yet to be evaluated then it must be
                // re-evaluated.
                if (!gc && must_reevaluate) {
                    array::Array::<Ptr>::push_last(
                        types_to_validate,
                        (&raw mut type_value).cast::<u8>(),
                    );
                    num_reevaluations = num_reevaluations.wrapping_add(1u32);
                    break 'body_26;
                }
                // Update the flag in the object type
                if gc {
                    {
                        let place = type_value.add(AS_C_TYPE_INFO_FLAGS);
                        *place.cast::<u32>() = (*place.cast::<u32>() | AS_OBJ_GC);
                    };
                } else {
                    {
                        let place = type_value.add(AS_C_TYPE_INFO_FLAGS);
                        *place.cast::<u32>() =
                            (*place.cast::<u32>() & (!(AS_OBJ_GC as i32) as u32));
                    };
                }
                // Reset the counter
                num_reevaluations = (0i32 as u32);
            }
        }
    }
}

// asCBuilder::IncludeMethodsFromMixins
#[unsafe(export_name = "_ZN10asCBuilder24IncludeMethodsFromMixinsEP17sClassDeclaration")]
pub(crate) unsafe extern "C" fn as_c_builder_include_methods_from_mixins(this: Ptr, mut decl: Ptr) {
    unsafe {
        let mut node: Ptr = *((*decl.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>())
            .add(AS_C_SCRIPT_NODE_FIRST_CHILD))
        .cast::<Ptr>();
        // Skip the class attributes
        while (((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
            == (SN_IDENTIFIER as i32))
            && !(super::as_scriptcode::as_c_script_code_token_equals(
                *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                *node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                super::as_string::address(decl.add(S_CLASS_DECLARATION_NAME)),
            )))
        {
            node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        // Skip the name of the class
        node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        // Find the included mixin classes
        while (!node.is_null()
            && ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                == (SN_IDENTIFIER as i32)))
        {
            'body_2: {
                let mut ns: Ptr = null_mut::<u8>();
                let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let name = name_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                if (self::as_c_builder_get_namespace_and_name_from_node(
                    this,
                    node,
                    *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                    *((*decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME_SPACE))
                    .cast::<Ptr>(),
                    (&raw mut ns).cast::<u8>(),
                    name,
                ) < 0i32)
                {
                    node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                    break 'body_2;
                }
                let mut mixin: Ptr = null_mut::<u8>();
                'cycle_3: while (!ns.is_null()) {
                    // Need to make sure the name is not an object type
                    let mut obj_type: Ptr = self::as_c_builder_get_object_type(
                        this,
                        super::as_string::address(name),
                        ns,
                    );
                    if obj_type.is_null() {
                        mixin = self::as_c_builder_get_mixin_class(
                            this,
                            super::as_string::address(name),
                            ns,
                        );
                    }
                    if (!obj_type.is_null() || !mixin.is_null()) {
                        break 'cycle_3;
                    }
                    ns = super::as_scriptengine::as_c_script_engine_get_parent_name_space(
                        *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                        ns,
                    );
                }
                if (!mixin.is_null()) {
                    // Find methods from mixin declaration
                    let mut n: Ptr = *((*mixin.add(S_MIXIN_CLASS_NODE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_NODE_FIRST_CHILD))
                    .cast::<Ptr>();
                    // Skip to the member declarations
                    // Possible keywords 'final' and 'shared' are removed in RegisterMixinClass so we don't need to worry about those here
                    while (!n.is_null()
                        && ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                            == (SN_IDENTIFIER as i32)))
                    {
                        n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                    }
                    // Add methods from the mixin that are not already existing in the class
                    while (!n.is_null()) {
                        if ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                            == (SN_FUNCTION as i32))
                        {
                            // Instead of disconnecting the node, we need to clone it, otherwise other
                            // classes that include the same mixin will not see the methods
                            let mut copy: Ptr = super::as_scriptnode::as_c_script_node_create_copy(
                                n,
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            );
                            // Register the method, but only if it doesn't already exist in the class
                            self::as_c_builder_register_script_function_from_node(
                                this,
                                copy,
                                *mixin.add(S_MIXIN_CLASS_SCRIPT).cast::<Ptr>(),
                                super::as_typeinfo::cast_to_object_type(
                                    *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                                ),
                                false,
                                false,
                                *mixin.add(S_MIXIN_CLASS_NS).cast::<Ptr>(),
                                false,
                                true,
                            );
                        } else {
                            if ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                                == (SN_VIRTUAL_PROPERTY as i32))
                            {
                                // TODO: mixin: Support virtual properties too
                                {
                                    let mut tmp = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_builder_write_error(
                                        this,
                                        tmp.create(|dst| {
                                            super::as_string::from_c(dst, c_text(c"The virtual property syntax is currently not supported for mixin classes"));
                                        }),
                                        *mixin.add(S_MIXIN_CLASS_SCRIPT).cast::<Ptr>(),
                                        n,
                                    );
                                }
                            }
                        }
                        n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                    }
                }
                node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
        }
    }
}

// asCBuilder::IncludePropertiesFromMixins
#[unsafe(export_name = "_ZN10asCBuilder27IncludePropertiesFromMixinsEP17sClassDeclaration")]
pub(crate) unsafe extern "C" fn as_c_builder_include_properties_from_mixins(
    this: Ptr,
    mut decl: Ptr,
) {
    unsafe {
        let mut node: Ptr = *((*decl.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>())
            .add(AS_C_SCRIPT_NODE_FIRST_CHILD))
        .cast::<Ptr>();
        // Skip the class attributes
        while (((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
            == (SN_IDENTIFIER as i32))
            && !(super::as_scriptcode::as_c_script_code_token_equals(
                *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                *node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                super::as_string::address(decl.add(S_CLASS_DECLARATION_NAME)),
            )))
        {
            node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        // Skip the name of the class
        node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        // Find the included mixin classes
        while (!node.is_null()
            && ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                == (SN_IDENTIFIER as i32)))
        {
            'body_2: {
                let mut ns: Ptr = null_mut::<u8>();
                let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let name = name_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                if (self::as_c_builder_get_namespace_and_name_from_node(
                    this,
                    node,
                    *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                    *((*decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME_SPACE))
                    .cast::<Ptr>(),
                    (&raw mut ns).cast::<u8>(),
                    name,
                ) < 0i32)
                {
                    node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                    break 'body_2;
                }
                let mut mixin: Ptr = null_mut::<u8>();
                'cycle_3: while (!ns.is_null()) {
                    // Need to make sure the name is not an object type
                    let mut obj_type: Ptr = self::as_c_builder_get_object_type(
                        this,
                        super::as_string::address(name),
                        ns,
                    );
                    if obj_type.is_null() {
                        mixin = self::as_c_builder_get_mixin_class(
                            this,
                            super::as_string::address(name),
                            ns,
                        );
                    }
                    if (!obj_type.is_null() || !mixin.is_null()) {
                        break 'cycle_3;
                    }
                    ns = super::as_scriptengine::as_c_script_engine_get_parent_name_space(
                        *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                        ns,
                    );
                }
                if (!mixin.is_null()) {
                    // Find properties from mixin declaration
                    let mut n: Ptr = *((*mixin.add(S_MIXIN_CLASS_NODE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_NODE_FIRST_CHILD))
                    .cast::<Ptr>();
                    // Skip to the member declarations
                    // Possible keywords 'final' and 'shared' are removed in RegisterMixinClass so we don't need to worry about those here
                    while (!n.is_null()
                        && ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                            == (SN_IDENTIFIER as i32)))
                    {
                        n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                    }
                    // Add properties from the mixin that are not already existing in the class
                    while (!n.is_null()) {
                        if ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                            == (SN_DECLARATION as i32))
                        {
                            let mut n2: Ptr = *n.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
                            let mut is_private: bool = false;
                            let mut is_protected: bool = false;
                            if (!n2.is_null()
                                && ((*n2.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                                    == (TT_PRIVATE as i32)))
                            {
                                is_private = true;
                                n2 = *n2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                            } else {
                                if (!n2.is_null()
                                    && ((*n2.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>()
                                        as i32)
                                        == (TT_PROTECTED as i32)))
                                {
                                    is_protected = true;
                                    n2 = *n2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                                }
                            }
                            let mut file: Ptr = *mixin.add(S_MIXIN_CLASS_SCRIPT).cast::<Ptr>();
                            let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            let dt = dt_storage.create(|dst| {
                                self::as_c_builder_create_data_type_from_node(
                                    dst,
                                    this,
                                    n2,
                                    file,
                                    *mixin.add(S_MIXIN_CLASS_NS).cast::<Ptr>(),
                                    false,
                                    NULL,
                                    true,
                                    NULL,
                                );
                            });
                            if ((super::as_typeinfo::as_c_type_info_is_shared(
                                *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                            ) && !super::as_datatype::info(dt).is_null())
                                && !(super::as_typeinfo::as_c_type_info_is_shared(
                                    super::as_datatype::info(dt),
                                )))
                            {
                                let mut msg_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                let msg = msg_storage.create(|dst| {
                                    super::as_string::init(dst);
                                });
                                super::as_string::format_name(
                                    msg,
                                    c_text(c"Shared code cannot use non-shared type '%s'"),
                                    super::as_string::address(
                                        super::as_datatype::info(dt).add(AS_C_TYPE_INFO_NAME),
                                    ),
                                );
                                self::as_c_builder_write_error(this, msg, file, n);
                                {
                                    let mut tmp = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_builder_write_info_2(
                                        this,
                                        tmp.create(|dst| {
                                            super::as_string::from_c(dst, c_text(c"Previous error occurred while including mixin"));
                                        }),
                                        *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                        node,
                                    );
                                }
                            }
                            if super::as_datatype::as_c_data_type_is_read_only(dt) {
                                {
                                    let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    self::as_c_builder_write_error(
                                        this,
                                        tmp_2.create(|dst| {
                                            super::as_string::from_c(
                                                dst,
                                                c_text(
                                                    c"Class properties cannot be declared as const",
                                                ),
                                            );
                                        }),
                                        file,
                                        n,
                                    );
                                }
                            }
                            n2 = *n2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                            while (!n2.is_null()) {
                                super::as_string::assign(
                                    name,
                                    array_element::<1>(
                                        *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                                        *n2.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                                    ),
                                    *n2.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                                );
                                // Add the property only if it doesn't already exist in the class
                                let mut exists: bool = false;
                                let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(
                                    *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
                                );
                                {
                                    let mut p: u32 = (0i32 as u32);
                                    'cycle_7: while (p < array::get_length(
                                        ot.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                    )) {
                                        {
                                            if (super::as_string::eq(
                                                (*(array::Array::<Ptr>::at(
                                                    ot.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                                    p,
                                                ))
                                                .cast::<Ptr>())
                                                .add(AS_C_OBJECT_PROPERTY_NAME),
                                                name,
                                            )) {
                                                exists = true;
                                                break 'cycle_7;
                                            }
                                        }
                                        p = p.wrapping_add(1u32);
                                    }
                                }
                                if (!exists) {
                                    if (!(*decl
                                        .add(S_CLASS_DECLARATION_IS_EXISTING_SHARED)
                                        .cast::<bool>()))
                                    {
                                        // It must not conflict with the name of methods
                                        let mut r: i32 =
                                            self::as_c_builder_check_name_conflict_member(
                                                this,
                                                ot,
                                                super::as_string::address(name),
                                                n2,
                                                file,
                                                true,
                                            );
                                        if (r < 0i32) {
                                            {
                                                let mut tmp_3 = std::pin::pin!(Storage::<24>::new(
                                                    Some(as_string::destroy)
                                                ));
                                                self::as_c_builder_write_info_2(
                                                    this,
                                                    tmp_3.create(|dst| {
                                                        super::as_string::from_c(dst, c_text(c"Previous error occurred while including mixin"));
                                                    }),
                                                    *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                                    node,
                                                );
                                            }
                                        }
                                        self::as_c_builder_add_property_to_class(
                                            this,
                                            decl,
                                            name,
                                            dt,
                                            is_private,
                                            is_protected,
                                            false,
                                            file,
                                            n2,
                                        );
                                    } else {
                                        // Verify that the property exists in the original declaration
                                        let mut found: bool = false;
                                        {
                                            let mut p_2: u32 = (0i32 as u32);
                                            'cycle_8: while (p_2
                                                < array::get_length(
                                                    ot.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                                ))
                                            {
                                                {
                                                    let mut prop: Ptr = *(array::Array::<Ptr>::at(
                                                        ot.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                                        p_2,
                                                    ))
                                                    .cast::<Ptr>();
                                                    if (((((*prop
                                                        .add(AS_C_OBJECT_PROPERTY_IS_PRIVATE)
                                                        .cast::<bool>()
                                                        as i32)
                                                        == (is_private as i32))
                                                        && ((*prop
                                                            .add(AS_C_OBJECT_PROPERTY_IS_PROTECTED)
                                                            .cast::<bool>()
                                                            as i32)
                                                            == (is_protected as i32)))
                                                        && super::as_string::eq(
                                                            prop.add(AS_C_OBJECT_PROPERTY_NAME),
                                                            name,
                                                        ))
                                                        && super::as_datatype::as_c_data_type_equal(
                                                            prop.add(AS_C_OBJECT_PROPERTY_TYPE),
                                                            dt,
                                                        ))
                                                    {
                                                        found = true;
                                                        break 'cycle_8;
                                                    }
                                                }
                                                p_2 = p_2.wrapping_add(1u32);
                                            }
                                        }
                                        if (!found) {
                                            let mut str_value_storage = std::pin::pin!(
                                                Storage::<24>::new(Some(as_string::destroy))
                                            );
                                            let str_value = str_value_storage.create(|dst| {
                                                super::as_string::init(dst);
                                            });
                                            super::as_string::format_name(
                                                str_value,
                                                c_text(c"Shared type '%s' doesn't match the original declaration in other module"),
                                                super::dispatch::c_type_info_get_name(ot),
                                            );
                                            self::as_c_builder_write_error(
                                                this,
                                                str_value,
                                                *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                                *decl.add(S_CLASS_DECLARATION_NODE).cast::<Ptr>(),
                                            );
                                            {
                                                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(
                                                    Some(as_string::destroy)
                                                ));
                                                self::as_c_builder_write_info_2(
                                                    this,
                                                    tmp_4.create(|dst| {
                                                        super::as_string::from_c(dst, c_text(c"Previous error occurred while including mixin"));
                                                    }),
                                                    *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>(),
                                                    node,
                                                );
                                            }
                                        }
                                    }
                                }
                                // Skip the initialization expression
                                if (!(*n2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null()
                                    && ((*((*n2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_NODE_NODE_TYPE))
                                    .cast::<u32>()
                                        as i32)
                                        != (SN_IDENTIFIER as i32)))
                                {
                                    n2 = *n2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                                }
                                n2 = *n2.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                            }
                        }
                        n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                    }
                }
                node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
        }
    }
}

// asCBuilder::CreateVirtualFunction
#[unsafe(export_name = "_ZN10asCBuilder21CreateVirtualFunctionEP17asCScriptFunctioni")]
pub(crate) unsafe extern "C" fn as_c_builder_create_virtual_function(
    this: Ptr,
    mut func: Ptr,
    mut idx: i32,
) -> i32 {
    unsafe {
        let mut vf: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(
                placement,
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                AS_FUNC_VIRTUAL,
            );
            placement
        };
        if vf.is_null() {
            return AS_OUT_OF_MEMORY;
        }
        super::as_string::assign_copy(
            vf.add(AS_C_SCRIPT_FUNCTION_NAME),
            func.add(AS_C_SCRIPT_FUNCTION_NAME),
        );
        super::as_datatype::as_c_data_type_assign(
            vf.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
        );
        array::Array::<array::DataType>::assign(
            vf.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
        );
        array::Array::<u32>::assign(
            vf.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
        );
        *vf.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
            super::as_scriptengine::as_c_script_engine_get_next_script_function_id(
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
        *vf.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() =
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>();
        super::dispatch::c_type_info_add_ref_internal(
            *vf.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
        );
        *vf.add(AS_C_SCRIPT_FUNCTION_SIGNATURE_ID).cast::<i32>() =
            *func.add(AS_C_SCRIPT_FUNCTION_SIGNATURE_ID).cast::<i32>();
        *vf.add(AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX).cast::<i32>() = idx;
        super::candidate::copy_traits(
            vf.add(AS_C_SCRIPT_FUNCTION_TRAITS),
            func.add(AS_C_SCRIPT_FUNCTION_TRAITS),
        );
        // Clear the shared trait since the virtual function should not have that
        super::as_scriptfunction::set_trait::<128>(vf, false);
        super::as_module::as_c_module_add_script_function_2(
            *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
            vf,
        );
        // Add a dummy to the builder so that it doesn't mix up function ids
        {
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            array::Array::<Ptr>::push_last(
                this.add(AS_C_BUILDER_FUNCTIONS),
                tmp.put(null_mut::<u8>()),
            );
        }
        *vf.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>()
    }
}

// asCBuilder::AddPropertyToClass
#[unsafe(export_name = "_ZN10asCBuilder18AddPropertyToClassEP17sClassDeclarationRK9asCStringRK11asCDataTypebbbP13asCScriptCodeP13asCScriptNode")]
pub(crate) unsafe extern "C" fn as_c_builder_add_property_to_class(
    this: Ptr,
    mut decl: Ptr,
    mut name: Ptr,
    mut dt: Ptr,
    mut is_private: bool,
    mut is_protected: bool,
    mut is_inherited: bool,
    mut file: Ptr,
    mut node: Ptr,
) -> Ptr {
    unsafe {
        if (!node.is_null()) {
            // Check if the property is allowed
            if (!super::as_datatype::as_c_data_type_can_be_instantiated(dt)) {
                if (!file.is_null() && !node.is_null()) {
                    let mut str_value_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let str_value = str_value_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    if super::as_datatype::as_c_data_type_is_abstract_class(dt) {
                        {
                            let mut tmp =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            super::as_string::format_name(
                                str_value,
                                c_text(c"Abstract class '%s' cannot be instantiated"),
                                super::as_string::address(tmp.create(|dst| {
                                    super::as_datatype::format_local(
                                        dst,
                                        dt,
                                        *((*decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>())
                                            .add(AS_C_TYPE_INFO_NAME_SPACE))
                                        .cast::<Ptr>(),
                                    );
                                })),
                            );
                        }
                    } else {
                        if super::as_datatype::as_c_data_type_is_interface(dt) {
                            {
                                let mut tmp_2 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                super::as_string::format_name(
                                    str_value,
                                    c_text(c"Interface '%s' cannot be instantiated"),
                                    super::as_string::address(tmp_2.create(|dst| {
                                        super::as_datatype::format_local(
                                            dst,
                                            dt,
                                            *((*decl
                                                .add(S_CLASS_DECLARATION_TYPE_INFO)
                                                .cast::<Ptr>())
                                            .add(AS_C_TYPE_INFO_NAME_SPACE))
                                            .cast::<Ptr>(),
                                        );
                                    })),
                                );
                            }
                        } else {
                            {
                                let mut tmp_3 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                super::as_string::format_name(
                                    str_value,
                                    c_text(c"Data type can't be '%s'"),
                                    super::as_string::address(tmp_3.create(|dst| {
                                        super::as_datatype::format_local(
                                            dst,
                                            dt,
                                            *((*decl
                                                .add(S_CLASS_DECLARATION_TYPE_INFO)
                                                .cast::<Ptr>())
                                            .add(AS_C_TYPE_INFO_NAME_SPACE))
                                            .cast::<Ptr>(),
                                        );
                                    })),
                                );
                            }
                        }
                    }
                    self::as_c_builder_write_error(this, str_value, file, node);
                }
                return null_mut::<u8>();
            }
            // Register the initialization expression (if any) to be compiled later
            let mut decl_node: Ptr = node;
            let mut init_node: Ptr = null_mut::<u8>();
            if (!(*node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null()
                && ((*((*node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
                    .add(AS_C_SCRIPT_NODE_NODE_TYPE))
                .cast::<u32>() as i32)
                    != (SN_IDENTIFIER as i32)))
            {
                init_node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
            let mut p_storage =
                std::pin::pin!(Storage::<48>::new(Some(super::records::drop_name::<0>)));
            let p = p_storage.create(|dst| {
                super::records::init_property(dst, name, decl_node, init_node, file);
            });
            super::array::Array::<super::records::Property>::push_last(
                decl.add(S_CLASS_DECLARATION_PROP_INITS),
                p,
            );
        }
        // Add the property to the object type
        super::as_objecttype::as_c_object_type_add_property_to_class(
            super::as_typeinfo::cast_to_object_type(
                *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>(),
            ),
            name,
            dt,
            is_private,
            is_protected,
            is_inherited,
        )
    }
}

// asCBuilder::DoesMethodExist
#[unsafe(export_name = "_ZN10asCBuilder15DoesMethodExistEP13asCObjectTypeiPj")]
pub(crate) unsafe extern "C" fn as_c_builder_does_method_exist(
    this: Ptr,
    mut obj_type: Ptr,
    mut method_id: i32,
    mut method_index: Ptr,
) -> bool {
    unsafe {
        let mut method: Ptr = self::as_c_builder_get_function_description(this, method_id);
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(obj_type.add(AS_C_OBJECT_TYPE_METHODS))) {
                'body_1: {
                    let mut m: Ptr = self::as_c_builder_get_function_description(
                        this,
                        *(array::Array::<i32>::at(obj_type.add(AS_C_OBJECT_TYPE_METHODS), n))
                            .cast::<i32>(),
                    );
                    if (super::as_string::ne(
                        m.add(AS_C_SCRIPT_FUNCTION_NAME),
                        method.add(AS_C_SCRIPT_FUNCTION_NAME),
                    )) {
                        break 'body_1;
                    }
                    if (super::as_datatype::as_c_data_type_different(
                        m.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                        method.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                    )) {
                        break 'body_1;
                    }
                    if ((super::dispatch::c_script_function_is_read_only(m) as i32)
                        != (super::dispatch::c_script_function_is_read_only(method) as i32))
                    {
                        break 'body_1;
                    }
                    if (array::Array::<array::DataType>::different(
                        m.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        method.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                    )) {
                        break 'body_1;
                    }
                    if (array::Array::<u32>::different(
                        m.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                        method.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                    )) {
                        break 'body_1;
                    }
                    if (!method_index.is_null()) {
                        *method_index.cast::<u32>() = n;
                    }
                    return true;
                }
                n = n.wrapping_add(1u32);
            }
        }
        false
    }
}

// asCBuilder::AddDefaultConstructor
#[unsafe(export_name = "_ZN10asCBuilder21AddDefaultConstructorEP13asCObjectTypeP13asCScriptCode")]
pub(crate) unsafe extern "C" fn as_c_builder_add_default_constructor(
    this: Ptr,
    mut obj_type: Ptr,
    mut file: Ptr,
) {
    unsafe {
        let mut func_id: i32 =
            super::as_scriptengine::as_c_script_engine_get_next_script_function_id(
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
        let mut return_type_storage =
            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let return_type = return_type_storage.create(|dst| {
            super::as_datatype::primitive(dst, TT_VOID, false);
        });
        let mut parameter_types_storage = std::pin::pin!(Storage::<32>::new(Some(
            array::Array::<array::DataType>::destroy
        )));
        let parameter_types = parameter_types_storage.create(|dst| {
            array::init(dst);
        });
        let mut in_out_flags_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<u32>::destroy)));
        let in_out_flags = in_out_flags_storage.create(|dst| {
            array::init(dst);
        });
        let mut default_args_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let default_args = default_args_storage.create(|dst| {
            array::init(dst);
        });
        let mut parameter_names_storage = std::pin::pin!(Storage::<32>::new(Some(
            array::Array::<array::Text>::destroy
        )));
        let parameter_names = parameter_names_storage.create(|dst| {
            array::init(dst);
        });
        // Add the script function
        // TODO: declaredAt should be set to where the class has been declared
        {
            let mut tmp = std::pin::pin!(Storage::<4>::new(None));
            super::as_module::as_c_module_add_script_function(
                *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                *file.add(AS_C_SCRIPT_CODE_IDX).cast::<i32>(),
                0i32,
                func_id,
                obj_type.add(AS_C_TYPE_INFO_NAME),
                return_type,
                parameter_types,
                parameter_names,
                in_out_flags,
                default_args,
                false,
                obj_type,
                false,
                tmp.create(|dst| {
                    super::candidate::init_traits(dst);
                }),
                *obj_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
            );
        }
        // Set it as default constructor
        if (*obj_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*obj_type
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *obj_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
            .cast::<i32>() = func_id;
        *(array::Array::<i32>::at(
            obj_type
                .add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
            (0i32 as u32),
        ))
        .cast::<i32>() = func_id;
        super::as_scriptfunction::as_c_script_function_add_ref_internal(
            *(array::Array::<Ptr>::at(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (func_id as u32),
            ))
            .cast::<Ptr>(),
        );
        // The bytecode for the default constructor will be generated
        // only after the potential inheritance has been established
        let mut func: Ptr = {
            let placement = as_memory::allocate(88u64);
            super::records::named::<88, 16>(placement);
            placement
        };
        if func.is_null() {
            // Out of memory
            return;
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_BUILDER_FUNCTIONS),
            (&raw mut func).cast::<u8>(),
        );
        *func.add(S_FUNCTION_DESCRIPTION_SCRIPT).cast::<Ptr>() = file;
        *func.add(S_FUNCTION_DESCRIPTION_NODE).cast::<Ptr>() = null_mut::<u8>();
        super::as_string::assign_copy(
            func.add(S_FUNCTION_DESCRIPTION_NAME),
            obj_type.add(AS_C_TYPE_INFO_NAME),
        );
        *func.add(S_FUNCTION_DESCRIPTION_OBJ_TYPE).cast::<Ptr>() = obj_type;
        *func.add(S_FUNCTION_DESCRIPTION_FUNC_ID).cast::<i32>() = func_id;
        *func
            .add(S_FUNCTION_DESCRIPTION_IS_EXISTING_SHARED)
            .cast::<bool>() = false;
        // Add a default factory as well
        func_id = super::as_scriptengine::as_c_script_engine_get_next_script_function_id(
            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
        );
        if (*obj_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
            .cast::<i32>()
            != 0i32)
        {
            super::as_scriptfunction::as_c_script_function_release_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*obj_type
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *obj_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
            .cast::<i32>() = func_id;
        *(array::Array::<i32>::at(
            obj_type
                .add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
            (0i32 as u32),
        ))
        .cast::<i32>() = func_id;
        {
            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                return_type,
                tmp_2.create(|dst| {
                    super::as_datatype::object(dst, obj_type, false);
                }),
            );
        }
        // TODO: should be the same as the constructor
        super::as_module::add_top_function(
            *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
            *file.add(AS_C_SCRIPT_CODE_IDX).cast::<i32>(),
            0i32,
            func_id,
            obj_type.add(AS_C_TYPE_INFO_NAME),
            return_type,
            parameter_types,
            parameter_names,
            in_out_flags,
            default_args,
            false,
        );
        {
            let mut tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            array::Array::<Ptr>::push_last(
                this.add(AS_C_BUILDER_FUNCTIONS),
                tmp_3.put(null_mut::<u8>()),
            );
        }
        let mut compiler_storage = std::pin::pin!(Storage::<512>::new(Some(
            super::as_compiler::dispose_as_c_compiler
        )));
        let compiler = compiler_storage.create(|dst| {
            super::as_compiler::initialize_as_c_compiler_as_c_compiler(
                dst,
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
        });
        super::as_compiler::as_c_compiler_compile_factory(
            compiler,
            this,
            file,
            *(array::Array::<Ptr>::at(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (func_id as u32),
            ))
            .cast::<Ptr>(),
        );
        super::as_scriptfunction::as_c_script_function_add_ref_internal(
            *(array::Array::<Ptr>::at(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (func_id as u32),
            ))
            .cast::<Ptr>(),
        );
        // If the object is shared, then the factory must also be marked as shared
        if ((*obj_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SHARED) != 0u32) {
            super::as_scriptfunction::set_trait::<128>(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (func_id as u32),
                ))
                .cast::<Ptr>(),
                true,
            );
        }
    }
}

// asCBuilder::RegisterEnum
#[unsafe(export_name = "_ZN10asCBuilder12RegisterEnumEP13asCScriptNodeP13asCScriptCodeP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_register_enum(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut ns: Ptr,
) -> i32 {
    unsafe {
        // Is it a shared enum?
        let mut is_shared: bool = false;
        let mut is_external: bool = false;
        let mut existing_shared_type: Ptr = null_mut::<u8>();
        let mut tmp: Ptr = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        'cycle_1: while ((*tmp.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
            == (SN_IDENTIFIER as i32))
        {
            if (super::as_scriptcode::as_c_script_code_token_equals(
                file,
                *tmp.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                *tmp.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                c_text(c"shared"),
            )) {
                is_shared = true;
            } else {
                if (super::as_scriptcode::as_c_script_code_token_equals(
                    file,
                    *tmp.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                    *tmp.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                    c_text(c"external"),
                )) {
                    is_external = true;
                } else {
                    break 'cycle_1;
                }
            }
            tmp = *tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        // Grab the name of the enumeration
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::init(dst);
        });

        super::as_string::assign(
            name,
            array_element::<1>(
                *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                *((*tmp.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                    .add(AS_C_SCRIPT_NODE_TOKEN_POS))
                .cast::<u64>() as isize,
            ),
            *((*tmp.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                .add(AS_C_SCRIPT_NODE_TOKEN_LENGTH))
            .cast::<u64>(),
        );
        if is_shared {
            // Look for a pre-existing shared enum with the same signature
            {
                let mut n: u32 = (0i32 as u32);
                'cycle_2: while (n < array::get_length(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                )) {
                    {
                        let mut o: Ptr = *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                            n,
                        ))
                        .cast::<Ptr>();
                        if ((((!o.is_null() && super::as_typeinfo::as_c_type_info_is_shared(o))
                            && ((*o.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_ENUM)
                                != 0u32))
                            && super::as_string::eq(o.add(AS_C_TYPE_INFO_NAME), name))
                            && (*o.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() == ns))
                        {
                            existing_shared_type = super::as_typeinfo::cast_to_enum_type(o);
                            break 'cycle_2;
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
        }
        // If the enum was declared as external then it must have been compiled in a different module first
        if (is_external && existing_shared_type.is_null()) {
            let mut str_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value = str_value_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_name(
                str_value,
                c_text(c"External shared entity '%s' not found"),
                super::as_string::address(name),
            );
            self::as_c_builder_write_error(this, str_value, file, tmp);
        }
        // Remember if the type was declared as external so the saved bytecode can be flagged accordingly
        if (is_external && !existing_shared_type.is_null()) {
            array::Array::<Ptr>::push_last(
                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_EXTERNAL_TYPES),
                (&raw mut existing_shared_type).cast::<u8>(),
            );
        }
        // Check the name and add the enum
        let mut r: i32 = self::as_c_builder_check_name_conflict(
            this,
            super::as_string::address(name),
            *tmp.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>(),
            file,
            ns,
        );
        if (AS_SUCCESS == r) {
            let mut st: Ptr = null_mut::<u8>();
            if (!existing_shared_type.is_null()) {
                st = existing_shared_type;
                super::dispatch::c_type_info_add_ref_internal(st);
            } else {
                st = {
                    let placement = as_memory::allocate(152u64);
                    super::dynamic::make_enum(
                        placement,
                        *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    );
                    placement
                };
                if st.is_null() {
                    return AS_OUT_OF_MEMORY;
                }
                *st.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() = AS_OBJ_ENUM;
                if is_shared {
                    {
                        let place = st.add(AS_C_TYPE_INFO_FLAGS);
                        *place.cast::<u32>() = (*place.cast::<u32>() | AS_OBJ_SHARED);
                    };
                }
                *st.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() = 4i32;
                super::as_string::assign_copy(st.add(AS_C_TYPE_INFO_NAME), name);
                *st.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() = ns;
                *st.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() =
                    *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>();
            }
            array::Array::<Ptr>::push_last(
                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_ENUM_TYPES),
                (&raw mut st).cast::<u8>(),
            );
            if (existing_shared_type.is_null() && is_shared) {
                array::Array::<Ptr>::push_last(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SHARED_SCRIPT_TYPES),
                    (&raw mut st).cast::<u8>(),
                );
                super::dispatch::c_type_info_add_ref_internal(st);
            }
            // Store the location of this declaration for reference in name collisions
            let mut decl: Ptr = {
                let placement = as_memory::allocate(96u64);
                super::records::named::<96, 16>(placement);
                placement
            };
            if decl.is_null() {
                return AS_OUT_OF_MEMORY;
            }
            super::as_string::assign_copy(decl.add(S_CLASS_DECLARATION_NAME), name);
            *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>() = file;
            *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>() = st;
            array::Array::<Ptr>::push_last(
                this.add(AS_C_BUILDER_NAMED_TYPE_DECLARATIONS),
                (&raw mut decl).cast::<u8>(),
            );
            let mut type_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            let type_value = type_value_storage.create(|dst| {
                self::as_c_builder_create_data_type_from_node(
                    dst, this, tmp, file, ns, false, NULL, true, NULL,
                );
            });

            // External shared enums must not redeclare the enum values
            if (is_external
                && ((*tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null()
                    || ((*((*tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
                        .add(AS_C_SCRIPT_NODE_TOKEN_TYPE))
                    .cast::<u32>() as i32)
                        != (TT_END_STATEMENT as i32))))
            {
                let mut str_value_2_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value_2 = str_value_2_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    str_value_2,
                    c_text(c"External shared entity '%s' cannot redefine the original entity"),
                    super::as_string::address(name),
                );
                self::as_c_builder_write_error(this, str_value_2, file, tmp);
            } else {
                if ((!is_external && !(*tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null())
                    && ((*((*tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
                        .add(AS_C_SCRIPT_NODE_TOKEN_TYPE))
                    .cast::<u32>() as i32)
                        == (TT_END_STATEMENT as i32)))
                {
                    let mut str_value_3_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let str_value_3 = str_value_3_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    super::as_string::format_name(
                        str_value_3,
                        c_text(c"Missing definition of '%s'"),
                        super::as_string::address(name),
                    );
                    self::as_c_builder_write_error(this, str_value_3, file, tmp);
                }
            }
            // Register the enum values
            tmp = *tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            'cycle_3: while (!tmp.is_null()
                && ((*tmp.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_IDENTIFIER as i32)))
            {
                'body_3: {
                    super::as_string::assign(
                        name,
                        array_element::<1>(
                            *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                            *tmp.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                        ),
                        *tmp.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                    );
                    if (!existing_shared_type.is_null()) {
                        // If this is a pre-existent shared enum, then just double check
                        // that the value is already defined in the original declaration
                        let mut found: bool = false;
                        {
                            let mut n_2: u32 = (0i32 as u32);
                            'cycle_4: while (n_2
                                < array::get_length(st.add(AS_C_ENUM_TYPE_ENUM_VALUES)))
                            {
                                {
                                    if (super::as_string::eq(
                                        (*(array::Array::<Ptr>::at(
                                            st.add(AS_C_ENUM_TYPE_ENUM_VALUES),
                                            n_2,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_S_ENUM_VALUE_NAME),
                                        name,
                                    )) {
                                        found = true;
                                        break 'cycle_4;
                                    }
                                }
                                n_2 = n_2.wrapping_add(1u32);
                            }
                        }
                        if (!found) {
                            let mut str_value_4_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let str_value_4 = str_value_4_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                str_value_4,
                                c_text(c"Shared type '%s' doesn't match the original declaration in other module"),
                                super::dispatch::c_type_info_get_name(st),
                            );
                            self::as_c_builder_write_error(this, str_value_4, file, tmp);
                            break 'cycle_3;
                        }
                        tmp = *tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                        if (!tmp.is_null()
                            && ((*tmp.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                                == (SN_ASSIGNMENT as i32)))
                        {
                            tmp = *tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                        }
                        break 'body_3;
                    } else {
                        // Check for name conflict errors with other values in the enum
                        if ({
                            !(super::symbols::filtered(
                                this.add(AS_C_BUILDER_GLOB_VARIABLES),
                                ns,
                                name,
                                type_value,
                            ))
                            .is_null()
                        }) {
                            let mut str_value_5_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let str_value_5 = str_value_5_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                str_value_5,
                                c_text(c"Name conflict. '%s' is already used."),
                                super::as_string::address(name),
                            );
                            self::as_c_builder_write_error(this, str_value_5, file, tmp);
                            tmp = *tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                            if (!tmp.is_null()
                                && ((*tmp.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                                    == (SN_ASSIGNMENT as i32)))
                            {
                                tmp = *tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                            }
                            break 'body_3;
                        }
                        // Check for assignment
                        let mut asn_node: Ptr = *tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                        if (!asn_node.is_null()
                            && ((SN_ASSIGNMENT as i32)
                                == (*asn_node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>()
                                    as i32)))
                        {
                            super::as_scriptnode::as_c_script_node_disconnect_parent(asn_node);
                        } else {
                            asn_node = null_mut::<u8>();
                        }
                        // Create the global variable description so the enum value can be evaluated
                        let mut gvar: Ptr = {
                            let placement = as_memory::allocate(104u64);
                            super::records::typed::<104, 24, 56>(placement);
                            placement
                        };
                        if gvar.is_null() {
                            return AS_OUT_OF_MEMORY;
                        }
                        *gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_SCRIPT).cast::<Ptr>() = file;
                        *gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                            .cast::<Ptr>() = tmp;
                        tmp = *tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                        super::as_scriptnode::as_c_script_node_disconnect_parent(
                            *gvar
                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_DECLARED_AT_NODE)
                                .cast::<Ptr>(),
                        );
                        *gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_INITIALIZATION_NODE)
                            .cast::<Ptr>() = asn_node;
                        super::as_string::assign_copy(
                            gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_NAME),
                            name,
                        );
                        super::as_datatype::as_c_data_type_assign(
                            gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                            type_value,
                        );
                        *gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_NS).cast::<Ptr>() = ns;
                        // No need to allocate space on the global memory stack since the values are stored in the asCObjectType
                        // Set the index to a negative to allow compiler to diferentiate from ordinary global var when compiling the initialization
                        *gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_INDEX).cast::<i32>() =
                            1i32.wrapping_neg();
                        *gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_COMPILED)
                            .cast::<bool>() = false;
                        *gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_PURE_CONSTANT)
                            .cast::<bool>() = true;
                        *gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_IS_ENUM_VALUE)
                            .cast::<bool>() = true;
                        *gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_CONSTANT_VALUE)
                            .cast::<u64>() = (3735928559u32 as u64);
                        // Allocate dummy property so we can compile the value.
                        // This will be removed later on so we don't add it to the engine.
                        *gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                            .cast::<Ptr>() = {
                            let placement = as_memory::allocate(112u64);
                            super::as_globalproperty::construct_as_c_global_property(placement);
                            placement
                        };
                        if (*gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                            .cast::<Ptr>())
                        .is_null()
                        {
                            return AS_OUT_OF_MEMORY;
                        }
                        super::as_string::assign_copy(
                            (*gvar
                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                                .cast::<Ptr>())
                            .add(AS_C_GLOBAL_PROPERTY_NAME),
                            name,
                        );
                        *((*gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                            .cast::<Ptr>())
                        .add(AS_C_GLOBAL_PROPERTY_NAME_SPACE))
                        .cast::<Ptr>() = ns;
                        super::as_datatype::as_c_data_type_assign(
                            (*gvar
                                .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                                .cast::<Ptr>())
                            .add(AS_C_GLOBAL_PROPERTY_TYPE),
                            gvar.add(S_GLOBAL_VARIABLE_DESCRIPTION_DATATYPE),
                        );
                        *((*gvar
                            .add(S_GLOBAL_VARIABLE_DESCRIPTION_PROPERTY)
                            .cast::<Ptr>())
                        .add(AS_C_GLOBAL_PROPERTY_ID))
                        .cast::<u32>() = (0i32 as u32);
                        super::symbols::put::<80, 24>(this.add(AS_C_BUILDER_GLOB_VARIABLES), gvar);
                    }
                }
            }
        }
        super::as_scriptnode::as_c_script_node_destroy(
            node,
            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
        );
        r
    }
}

// asCBuilder::RegisterTypedef
#[unsafe(export_name = "_ZN10asCBuilder15RegisterTypedefEP13asCScriptNodeP13asCScriptCodeP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_register_typedef(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut ns: Ptr,
) -> i32 {
    unsafe {
        // Get the native data type
        let mut tmp: Ptr = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();

        let mut data_type_storage =
            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let data_type = data_type_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        {
            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            tmp_2.create(|dst| {
                super::as_datatype::primitive(
                    dst,
                    *tmp.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>(),
                    false,
                );
            });
        }
        super::as_datatype::set_token(
            data_type,
            *tmp.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>(),
        );
        tmp = *tmp.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();

        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        super::as_string::assign(
            name,
            array_element::<1>(
                *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                *tmp.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
            ),
            *tmp.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
        );
        // If the name is not already in use add it
        let mut r: i32 = self::as_c_builder_check_name_conflict(
            this,
            super::as_string::address(name),
            tmp,
            file,
            ns,
        );
        let mut st: Ptr = null_mut::<u8>();
        if (AS_SUCCESS == r) {
            // Create the new type
            st = {
                let placement = as_memory::allocate(144u64);
                super::dynamic::make_typedef(
                    placement,
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                );
                placement
            };
            if st.is_null() {
                r = AS_OUT_OF_MEMORY;
            }
        }
        if (AS_SUCCESS == r) {
            *st.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() = AS_OBJ_TYPEDEF;
            *st.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() =
                super::as_datatype::as_c_data_type_get_size_in_memory_bytes(data_type);
            super::as_string::assign_copy(st.add(AS_C_TYPE_INFO_NAME), name);
            *st.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() = ns;
            super::as_datatype::as_c_data_type_assign(
                st.add(AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE),
                data_type,
            );
            *st.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() =
                *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>();
            array::Array::<Ptr>::push_last(
                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_TYPE_DEFS),
                (&raw mut st).cast::<u8>(),
            );
            // Store the location of this declaration for reference in name collisions
            let mut decl: Ptr = {
                let placement = as_memory::allocate(96u64);
                super::records::named::<96, 16>(placement);
                placement
            };
            if decl.is_null() {
                r = AS_OUT_OF_MEMORY;
            } else {
                super::as_string::assign_copy(decl.add(S_CLASS_DECLARATION_NAME), name);
                *decl.add(S_CLASS_DECLARATION_SCRIPT).cast::<Ptr>() = file;
                *decl.add(S_CLASS_DECLARATION_TYPE_INFO).cast::<Ptr>() = st;
                array::Array::<Ptr>::push_last(
                    this.add(AS_C_BUILDER_NAMED_TYPE_DECLARATIONS),
                    (&raw mut decl).cast::<u8>(),
                );
            }
        }
        super::as_scriptnode::as_c_script_node_destroy(
            node,
            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
        );
        r
    }
}

// asCBuilder::GetParsedFunctionDetails
#[unsafe(export_name = "_ZN10asCBuilder24GetParsedFunctionDetailsEP13asCScriptNodeP13asCScriptCodeP13asCObjectTypeR9asCStringR11asCDataTypeR8asCArrayIS6_ERSA_IS8_ERSA_I16asETypeModifiersERSA_IPS6_ER17asSFunctionTraitsP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_get_parsed_function_details(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut obj_type: Ptr,
    mut name: Ptr,
    mut return_type: Ptr,
    mut parameter_names: Ptr,
    mut parameter_types: Ptr,
    mut in_out_flags: Ptr,
    mut default_args: Ptr,
    mut func_traits: Ptr,
    mut implicit_namespace: Ptr,
) {
    unsafe {
        node = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        // Is the function shared?
        super::candidate::set(func_traits, AS_TRAIT_SHARED, false);
        super::candidate::set(func_traits, AS_TRAIT_EXTERNAL, false);
        'cycle_1: while ((*node.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
            == (TT_IDENTIFIER as i32))
        {
            if (super::as_scriptcode::as_c_script_code_token_equals(
                file,
                *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                *node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                c_text(c"shared"),
            )) {
                super::candidate::set(func_traits, AS_TRAIT_SHARED, true);
            } else {
                if (super::as_scriptcode::as_c_script_code_token_equals(
                    file,
                    *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                    *node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                    c_text(c"external"),
                )) {
                    super::candidate::set(func_traits, AS_TRAIT_EXTERNAL, true);
                } else {
                    break 'cycle_1;
                }
            }
            node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        // Is the function a private or protected class method?
        super::candidate::set(func_traits, AS_TRAIT_PRIVATE, false);
        super::candidate::set(func_traits, AS_TRAIT_PROTECTED, false);
        if ((*node.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_PRIVATE as i32)) {
            super::candidate::set(func_traits, AS_TRAIT_PRIVATE, true);
            node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        } else {
            if ((*node.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_PROTECTED as i32))
            {
                super::candidate::set(func_traits, AS_TRAIT_PROTECTED, true);
                node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
        }
        // Find the name
        super::candidate::set(func_traits, AS_TRAIT_CONSTRUCTOR, false);
        super::candidate::set(func_traits, AS_TRAIT_DESTRUCTOR, false);
        let mut n: Ptr = null_mut::<u8>();
        if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32) == (SN_DATA_TYPE as i32)) {
            n = *((*node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
                .cast::<Ptr>();
        } else {
            // If the first node is a ~ token, then we know it is a destructor
            if ((*node.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_BIT_NOT as i32))
            {
                n = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                super::candidate::set(func_traits, AS_TRAIT_DESTRUCTOR, true);
            } else {
                n = node;
                super::candidate::set(func_traits, AS_TRAIT_CONSTRUCTOR, true);
            }
        }
        super::as_string::assign(
            name,
            array_element::<1>(
                *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
            ),
            *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
        );
        if (!super::candidate::test(func_traits, AS_TRAIT_CONSTRUCTOR)
            && !super::candidate::test(func_traits, AS_TRAIT_DESTRUCTOR))
        {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                super::as_datatype::as_c_data_type_assign(
                    return_type,
                    tmp.create(|dst| {
                        self::as_c_builder_create_data_type_from_node(
                            dst,
                            this,
                            node,
                            file,
                            implicit_namespace,
                            false,
                            obj_type,
                            true,
                            NULL,
                        );
                    }),
                );
            }
            {
                let mut tmp_2 =
                    std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                super::as_datatype::as_c_data_type_assign(
                    return_type,
                    tmp_2.create(|dst| {
                        self::as_c_builder_modify_data_type_from_node(
                            dst,
                            this,
                            return_type,
                            *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>(),
                            file,
                            null_mut::<u8>(),
                            null_mut::<u8>(),
                        );
                    }),
                );
            }
            if (((((*(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_EP))
            .add(DISALLOW_VALUE_ASSIGN_FOR_REF_TYPE))
            .cast::<bool>()
                && !super::as_datatype::info(return_type).is_null())
                && ((*super::as_datatype::info(return_type)
                    .add(AS_C_TYPE_INFO_FLAGS)
                    .cast::<u32>()
                    & AS_OBJ_REF)
                    != 0u32))
                && !((*super::as_datatype::info(return_type)
                    .add(AS_C_TYPE_INFO_FLAGS)
                    .cast::<u32>()
                    & AS_OBJ_SCOPED)
                    != 0u32))
                && !super::as_datatype::reference(return_type))
                && !super::as_datatype::object_handle(return_type))
            {
                {
                    let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_builder_write_error(
                        this,
                        tmp_3.create(|dst| {
                            super::as_string::from_c(
                                dst,
                                c_text(
                                    c"Reference types cannot be returned by value from functions",
                                ),
                            );
                        }),
                        file,
                        node,
                    );
                }
            }
        } else {
            {
                let mut tmp_4 =
                    std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                super::as_datatype::as_c_data_type_assign(
                    return_type,
                    tmp_4.create(|dst| {
                        super::as_datatype::primitive(dst, TT_VOID, false);
                    }),
                );
            }
        }
        super::candidate::set(func_traits, AS_TRAIT_CONST, false);
        super::candidate::set(func_traits, AS_TRAIT_FINAL, false);
        super::candidate::set(func_traits, AS_TRAIT_OVERRIDE, false);
        if (!obj_type.is_null()
            && !(*((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
                .cast::<Ptr>())
            .is_null())
        {
            let mut decorator: Ptr = *((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
                .add(AS_C_SCRIPT_NODE_NEXT))
            .cast::<Ptr>();
            // Is this a const method?
            if ((*decorator.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_CONST as i32))
            {
                super::candidate::set(func_traits, AS_TRAIT_CONST, true);
                decorator = *decorator.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
            while (!decorator.is_null()) {
                if (((*decorator.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_IDENTIFIER as i32))
                    && super::as_scriptcode::as_c_script_code_token_equals(
                        file,
                        *decorator.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                        *decorator.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                        c_text(c"final"),
                    ))
                {
                    super::candidate::set(func_traits, AS_TRAIT_FINAL, true);
                } else {
                    if (((*decorator.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                        == (TT_IDENTIFIER as i32))
                        && super::as_scriptcode::as_c_script_code_token_equals(
                            file,
                            *decorator.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                            *decorator.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                            c_text(c"override"),
                        ))
                    {
                        super::candidate::set(func_traits, AS_TRAIT_OVERRIDE, true);
                    }
                }
                decorator = *decorator.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
        }
        // Count the number of parameters
        let mut count: i32 = 0i32;
        let mut c: Ptr = *((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
            .add(AS_C_SCRIPT_NODE_FIRST_CHILD))
        .cast::<Ptr>();
        while (!c.is_null()) {
            count = count.wrapping_add(1i32);
            c = *((*c.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
                .cast::<Ptr>();
            if (!c.is_null()
                && ((*c.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_IDENTIFIER as i32)))
            {
                c = *c.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
            if (!c.is_null()
                && ((*c.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_EXPRESSION as i32)))
            {
                c = *c.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
        }
        // Get the parameter types
        array::Array::<array::Text>::allocate(parameter_names, (count as u32), false);
        array::Array::<array::DataType>::allocate(parameter_types, (count as u32), false);
        array::Array::<u32>::allocate(in_out_flags, (count as u32), false);
        array::Array::<Ptr>::allocate(default_args, (count as u32), false);
        n = *((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_FIRST_CHILD))
            .cast::<Ptr>();
        while (!n.is_null()) {
            let mut in_out_flag: u32 = 0u32;
            let mut type_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            let type_value = type_value_storage.create(|dst| {
                self::as_c_builder_create_data_type_from_node(
                    dst,
                    this,
                    n,
                    file,
                    implicit_namespace,
                    false,
                    obj_type,
                    true,
                    NULL,
                );
            });
            {
                let mut tmp_5 =
                    std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                super::as_datatype::as_c_data_type_assign(
                    type_value,
                    tmp_5.create(|dst| {
                        self::as_c_builder_modify_data_type_from_node(
                            dst,
                            this,
                            type_value,
                            *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>(),
                            file,
                            (&raw mut in_out_flag).cast::<u8>(),
                            null_mut::<u8>(),
                        );
                    }),
                );
            }
            if (((((*(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_EP))
            .add(DISALLOW_VALUE_ASSIGN_FOR_REF_TYPE))
            .cast::<bool>()
                && !super::as_datatype::info(type_value).is_null())
                && ((*super::as_datatype::info(type_value)
                    .add(AS_C_TYPE_INFO_FLAGS)
                    .cast::<u32>()
                    & AS_OBJ_REF)
                    != 0u32))
                && !((*super::as_datatype::info(type_value)
                    .add(AS_C_TYPE_INFO_FLAGS)
                    .cast::<u32>()
                    & AS_OBJ_SCOPED)
                    != 0u32))
                && !super::as_datatype::reference(type_value))
                && !super::as_datatype::object_handle(type_value))
            {
                {
                    let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_builder_write_error(
                        this,
                        tmp_6.create(|dst| {
                            super::as_string::from_c(dst, c_text(c"Reference types cannot be passed by value in function parameters"));
                        }),
                        file,
                        node,
                    );
                }
            }
            // Store the parameter type
            array::Array::<array::DataType>::push_last(parameter_types, type_value);
            array::Array::<u32>::push_last(in_out_flags, (&raw mut in_out_flag).cast::<u8>());
            // Move to next parameter
            n = *((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
                .cast::<Ptr>();
            if (!n.is_null()
                && ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_IDENTIFIER as i32)))
            {
                let mut param_name_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let param_name = param_name_storage.create(|dst| {
                    super::as_string::from_bytes(
                        dst,
                        array_element::<1>(
                            *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                            *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                        ),
                        *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                    );
                });
                array::Array::<array::Text>::push_last(parameter_names, param_name);
                n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            } else {
                // No name was given for the parameter
                {
                    let mut tmp_7 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    array::Array::<array::Text>::push_last(
                        parameter_names,
                        tmp_7.create(|dst| {
                            super::as_string::init(dst);
                        }),
                    );
                }
            }
            if (!n.is_null()
                && ((*n.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                    == (SN_EXPRESSION as i32)))
            {
                // Strip out white space and comments to better share the string
                let mut default_arg_str: Ptr = {
                    let placement = as_memory::allocate(24u64);
                    super::as_string::init(placement);
                    placement
                };
                if (!default_arg_str.is_null()) {
                    {
                        let mut tmp_8 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        super::as_string::assign_move(
                            default_arg_str,
                            tmp_8.create(|dst| {
                                self::as_c_builder_get_clean_expression_string(dst, this, n, file);
                            }),
                        );
                    }
                }
                array::Array::<Ptr>::push_last(
                    default_args,
                    (&raw mut default_arg_str).cast::<u8>(),
                );
                n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            } else {
                {
                    let mut tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                    array::Array::<Ptr>::push_last(default_args, tmp_9.put(null_mut::<u8>()));
                }
            }
        }
    }
}

// asCBuilder::GetCleanExpressionString
#[unsafe(export_name = "_ZN10asCBuilder24GetCleanExpressionStringEP13asCScriptNodeP13asCScriptCode")]
unsafe extern "C" fn as_c_builder_get_clean_expression_string(
    output: Ptr,
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
) -> Ptr {
    unsafe {
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::init(dst);
        });
        super::as_string::assign(
            str_value,
            (*file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>())
                .wrapping_offset(*node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize),
            *node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
        );
        let mut clean_str_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let clean_str = clean_str_storage.create(|dst| {
            super::as_string::init(dst);
        });
        {
            let mut n: u32 = (0i32 as u32);
            while ((n as u64) < super::as_string::length(str_value)) {
                let mut len: u32 = (0i32 as u32);
                let mut tok: u32 = super::dispatch::c_script_engine_parse_token(
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    super::as_string::address(str_value).wrapping_offset(n as isize),
                    super::as_string::length(str_value).wrapping_sub(n as u64),
                    (&raw mut len).cast::<u8>(),
                );
                if (((tok as i32) != (AS_TC_COMMENT as i32))
                    && ((tok as i32) != (AS_TC_WHITESPACE as i32)))
                {
                    if (super::as_string::length(clean_str) != 0u64) {
                        super::as_string::append_c(clean_str, c_text(c" "));
                    }
                    super::as_string::append(
                        clean_str,
                        super::as_string::address(str_value).wrapping_offset(n as isize),
                        (len as u64),
                    );
                }
                n = n.wrapping_add(len);
            }
        }
        super::as_string::take(output, clean_str);
        output
    }
}

// asCBuilder::RegisterScriptFunctionFromNode
#[unsafe(export_name = "_ZN10asCBuilder30RegisterScriptFunctionFromNodeEP13asCScriptNodeP13asCScriptCodeP13asCObjectTypebbP12asSNameSpacebb")]
pub(crate) unsafe extern "C" fn as_c_builder_register_script_function_from_node(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut obj_type: Ptr,
    mut is_interface: bool,
    mut is_global_function: bool,
    mut ns: Ptr,
    mut is_existing_shared: bool,
    mut is_mixin: bool,
) -> i32 {
    unsafe {
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut return_type_storage =
            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let return_type = return_type_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut parameter_names_storage = std::pin::pin!(Storage::<32>::new(Some(
            array::Array::<array::Text>::destroy
        )));
        let parameter_names = parameter_names_storage.create(|dst| {
            array::init(dst);
        });
        let mut parameter_types_storage = std::pin::pin!(Storage::<32>::new(Some(
            array::Array::<array::DataType>::destroy
        )));
        let parameter_types = parameter_types_storage.create(|dst| {
            array::init(dst);
        });
        let mut in_out_flags_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<u32>::destroy)));
        let in_out_flags = in_out_flags_storage.create(|dst| {
            array::init(dst);
        });
        let mut default_args_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let default_args = default_args_storage.create(|dst| {
            array::init(dst);
        });
        let mut func_traits_storage = std::pin::pin!(Storage::<4>::new(None));
        let func_traits = func_traits_storage.create(|dst| {
            super::candidate::init_traits(dst);
        });

        // Set the default namespace
        if ns.is_null() {
            if (!obj_type.is_null()) {
                ns = *obj_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>();
            } else {
                ns = *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                    (0i32 as u32),
                ))
                .cast::<Ptr>();
            }
        }
        self::as_c_builder_get_parsed_function_details(
            this,
            node,
            file,
            obj_type,
            name,
            return_type,
            parameter_names,
            parameter_types,
            in_out_flags,
            default_args,
            func_traits,
            ns,
        );
        {
            let mut tmp = std::pin::pin!(Storage::<4>::new(None));
            super::as_builder::as_c_builder_register_script_function(
                this,
                node,
                file,
                obj_type,
                is_interface,
                is_global_function,
                ns,
                is_existing_shared,
                is_mixin,
                name,
                return_type,
                parameter_names,
                parameter_types,
                in_out_flags,
                default_args,
                tmp.create(|dst| {
                    copy_bytes(func_traits, dst, 4);
                }),
            )
        }
    }
}

// asCBuilder::RegisterLambda
#[unsafe(export_name = "_ZN10asCBuilder14RegisterLambdaEP13asCScriptNodeP13asCScriptCodeP17asCScriptFunctionRK9asCStringP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_register_lambda(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut func_def: Ptr,
    mut name: Ptr,
    mut ns: Ptr,
) -> Ptr {
    unsafe {
        // Get the parameter names from the node
        let mut parameter_names_storage = std::pin::pin!(Storage::<32>::new(Some(
            array::Array::<array::Text>::destroy
        )));
        let parameter_names = parameter_names_storage.create(|dst| {
            array::init(dst);
        });
        let mut default_args_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let default_args = default_args_storage.create(|dst| {
            array::init(dst);
        });
        let mut args: Ptr = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        while (!args.is_null()
            && ((*args.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                == (SN_IDENTIFIER as i32)))
        {
            let mut arg_name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let arg_name = arg_name_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::assign(
                arg_name,
                array_element::<1>(
                    *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                    *args.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                ),
                *args.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
            );
            array::Array::<array::Text>::push_last(parameter_names, arg_name);
            {
                let mut tmp = std::pin::pin!(Storage::<8>::new(None));
                array::Array::<Ptr>::push_last(default_args, tmp.put(null_mut::<u8>()));
            }
            args = *args.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        // The statement block for the function must be disconnected, as the builder is going to be the owner of it
        super::as_scriptnode::as_c_script_node_disconnect_parent(args);
        // Get the return and parameter types from the funcDef
        let mut func_name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let func_name = func_name_storage.create(|dst| {
            super::as_string::copy(dst, name);
        });
        let mut r: i32 = {
            let mut tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            super::as_builder::as_c_builder_register_script_function(
                this,
                args,
                file,
                null_mut::<u8>(),
                false,
                true,
                ns,
                false,
                false,
                func_name,
                func_def.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                parameter_names,
                func_def.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                func_def.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                default_args,
                tmp_2.create(|dst| {
                    super::candidate::init_traits(dst);
                }),
            )
        };
        if (r < 0i32) {
            return null_mut::<u8>();
        }
        // Return the function that was just created (but that will be compiled later)
        *(array::Array::<Ptr>::at(
            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*((*(array::Array::<Ptr>::at(
                this.add(AS_C_BUILDER_FUNCTIONS),
                (array::get_length(this.add(AS_C_BUILDER_FUNCTIONS))).wrapping_sub(1i32 as u32),
            ))
            .cast::<Ptr>())
            .add(S_FUNCTION_DESCRIPTION_FUNC_ID))
            .cast::<i32>() as u32),
        ))
        .cast::<Ptr>()
    }
}

// asCBuilder::RegisterScriptFunction
#[allow(clippy::too_many_arguments)] // Mirrors the ordered arguments at the SDK entry point.
unsafe fn as_c_builder_register_script_function(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut obj_type: Ptr,
    mut is_interface: bool,
    mut is_global_function: bool,
    mut ns: Ptr,
    mut is_existing_shared: bool,
    mut is_mixin: bool,
    mut name: Ptr,
    mut return_type: Ptr,
    mut parameter_names: Ptr,
    mut parameter_types: Ptr,
    mut in_out_flags: Ptr,
    mut default_args: Ptr,
    mut func_traits: Ptr,
) -> i32 {
    unsafe {
        // Determine default namespace if not specified
        if ns.is_null() {
            if (!obj_type.is_null()) {
                ns = *obj_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>();
            } else {
                ns = *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                    (0i32 as u32),
                ))
                .cast::<Ptr>();
            }
        }
        if is_existing_shared {
            // Should validate that the function really exists in the class/interface
            let mut found: bool = false;
            if (super::candidate::test(func_traits, AS_TRAIT_CONSTRUCTOR)
                || super::candidate::test(func_traits, AS_TRAIT_DESTRUCTOR))
            {
                // TODO: shared: Should check the existance of these too
                found = true;
            } else {
                {
                    let mut n: u32 = (0i32 as u32);
                    'cycle_1: while (n < array::get_length(obj_type.add(AS_C_OBJECT_TYPE_METHODS)))
                    {
                        {
                            let mut func: Ptr = *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                (*(array::Array::<i32>::at(
                                    obj_type.add(AS_C_OBJECT_TYPE_METHODS),
                                    n,
                                ))
                                .cast::<i32>() as u32),
                            ))
                            .cast::<Ptr>();
                            if (super::as_string::eq(func.add(AS_C_SCRIPT_FUNCTION_NAME), name)
                                && super::as_scriptfunction::as_c_script_function_is_signature_except_name_equal_2(
                                    func,
                                    return_type,
                                    parameter_types,
                                    in_out_flags,
                                    obj_type,
                                    super::candidate::test(
                                        func_traits,
                                        AS_TRAIT_CONST,
                                    ),
                                ))
                            {
                                // Add the shared function in this module too
                                super::as_module::as_c_module_add_script_function_2(
                                    *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                                    func,
                                );
                                found = true;
                                break 'cycle_1;
                            }
                        }
                        n = n.wrapping_add(1u32);
                    }
                }
            }
            if (!found) {
                let mut str_value_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value = str_value_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    str_value,
                    c_text(
                        c"Shared type '%s' doesn't match the original declaration in other module",
                    ),
                    super::dispatch::c_type_info_get_name(obj_type),
                );
                self::as_c_builder_write_error(this, str_value, file, node);
            }
            // Free the default args
            {
                let mut n_2: u32 = (0i32 as u32);
                while (n_2 < array::get_length(default_args)) {
                    {
                        if (!(*array::Array::<Ptr>::at(default_args, n_2).cast::<Ptr>()).is_null())
                        {
                            let mut tmp: Ptr =
                                *array::Array::<Ptr>::at(default_args, n_2).cast::<Ptr>();
                            super::as_string::destroy(
                                *array::Array::<Ptr>::at(default_args, n_2).cast::<Ptr>(),
                            );
                            as_memory::release(tmp);
                        }
                    }
                    n_2 = n_2.wrapping_add(1u32);
                }
            }
            super::as_scriptnode::as_c_script_node_destroy(
                node,
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
            return 0i32;
        }
        // Check for name conflicts
        if (!super::candidate::test(func_traits, AS_TRAIT_CONSTRUCTOR)
            && !super::candidate::test(func_traits, AS_TRAIT_DESTRUCTOR))
        {
            if (!obj_type.is_null()) {
                self::as_c_builder_check_name_conflict_member(
                    this,
                    obj_type,
                    super::as_string::address(name),
                    node,
                    file,
                    false,
                );
                if (super::as_string::eq(name, obj_type.add(AS_C_TYPE_INFO_NAME))) {
                    {
                        let mut tmp_2 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_builder_write_error(
                            this,
                            tmp_2.create(|dst| {
                                super::as_string::from_c(
                                    dst,
                                    c_text(c"The method cannot be named with the class name"),
                                );
                            }),
                            file,
                            node,
                        );
                    }
                }
            } else {
                self::as_c_builder_check_name_conflict(
                    this,
                    super::as_string::address(name),
                    node,
                    file,
                    ns,
                );
            }
        } else {
            if is_mixin {
                // Mixins cannot implement constructors/destructors
                {
                    let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_builder_write_error(
                        this,
                        tmp_3.create(|dst| {
                            super::as_string::from_c(
                                dst,
                                c_text(c"Mixin classes cannot have constructors or destructors"),
                            );
                        }),
                        file,
                        node,
                    );
                }
                // Free the default args
                {
                    let mut n_3: u32 = (0i32 as u32);
                    while (n_3 < array::get_length(default_args)) {
                        {
                            if (!(*array::Array::<Ptr>::at(default_args, n_3).cast::<Ptr>())
                                .is_null())
                            {
                                let mut tmp_4: Ptr =
                                    *array::Array::<Ptr>::at(default_args, n_3).cast::<Ptr>();
                                super::as_string::destroy(
                                    *array::Array::<Ptr>::at(default_args, n_3).cast::<Ptr>(),
                                );
                                as_memory::release(tmp_4);
                            }
                        }
                        n_3 = n_3.wrapping_add(1u32);
                    }
                }
                super::as_scriptnode::as_c_script_node_destroy(
                    node,
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                );
                return 0i32;
            }
            // Verify that the name of the constructor/destructor is the same as the class
            if (super::as_string::ne(name, obj_type.add(AS_C_TYPE_INFO_NAME))) {
                let mut str_value_2_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value_2 = str_value_2_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                if super::candidate::test(func_traits, AS_TRAIT_DESTRUCTOR) {
                    super::as_string::format_names(
                        str_value_2,
                        c_text(
                            c"The name of the destructor '%s::~%s' must be the same as the class",
                        ),
                        super::as_string::address(obj_type.add(AS_C_TYPE_INFO_NAME)),
                        super::as_string::address(name),
                    );
                } else {
                    super::as_string::format_names(
                        str_value_2,
                        c_text(c"Method '%s::%s' is missing the return type, nor is it the same name as object to be a constructor"),
                        super::as_string::address(obj_type.add(AS_C_TYPE_INFO_NAME)),
                        super::as_string::address(name),
                    );
                }
                self::as_c_builder_write_error(this, str_value_2, file, node);
            }
            if super::candidate::test(func_traits, AS_TRAIT_DESTRUCTOR) {
                {
                    let mut tmp_5 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    super::as_string::assign_move(
                        name,
                        tmp_5.create(|dst| {
                            super::as_string::join_left(dst, c_text(c"~"), name);
                        }),
                    );
                }
            }
        }
        is_existing_shared = false;
        let mut func_id: i32 =
            super::as_scriptengine::as_c_script_engine_get_next_script_function_id(
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
        if (!is_interface) {
            let mut func_2: Ptr = {
                let placement = as_memory::allocate(88u64);
                super::records::named::<88, 16>(placement);
                placement
            };
            if func_2.is_null() {
                // Free the default args
                {
                    let mut n_4: u32 = (0i32 as u32);
                    while (n_4 < array::get_length(default_args)) {
                        {
                            if (!(*array::Array::<Ptr>::at(default_args, n_4).cast::<Ptr>())
                                .is_null())
                            {
                                let mut tmp_6: Ptr =
                                    *array::Array::<Ptr>::at(default_args, n_4).cast::<Ptr>();
                                super::as_string::destroy(
                                    *array::Array::<Ptr>::at(default_args, n_4).cast::<Ptr>(),
                                );
                                as_memory::release(tmp_6);
                            }
                        }
                        n_4 = n_4.wrapping_add(1u32);
                    }
                }
                return AS_OUT_OF_MEMORY;
            }
            array::Array::<Ptr>::push_last(
                this.add(AS_C_BUILDER_FUNCTIONS),
                (&raw mut func_2).cast::<u8>(),
            );
            *func_2.add(S_FUNCTION_DESCRIPTION_SCRIPT).cast::<Ptr>() = file;
            *func_2.add(S_FUNCTION_DESCRIPTION_NODE).cast::<Ptr>() = node;
            super::as_string::assign_copy(func_2.add(S_FUNCTION_DESCRIPTION_NAME), name);
            *func_2.add(S_FUNCTION_DESCRIPTION_OBJ_TYPE).cast::<Ptr>() = obj_type;
            *func_2.add(S_FUNCTION_DESCRIPTION_FUNC_ID).cast::<i32>() = func_id;
            *func_2
                .add(S_FUNCTION_DESCRIPTION_IS_EXISTING_SHARED)
                .cast::<bool>() = false;
            array::Array::<array::Text>::assign(
                func_2.add(S_FUNCTION_DESCRIPTION_PARAM_NAMES),
                parameter_names,
            );
            if super::candidate::test(func_traits, AS_TRAIT_SHARED) {
                // Look for a pre-existing shared function with the same signature
                {
                    let mut n_5: u32 = (0i32 as u32);
                    'cycle_5: while (n_5
                        < array::get_length(
                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        ))
                    {
                        {
                            let mut f: Ptr = *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                n_5,
                            ))
                            .cast::<Ptr>();
                            if (((((!f.is_null() && super::dispatch::c_script_function_is_shared(f))
                                && super::as_string::eq(f.add(AS_C_SCRIPT_FUNCTION_NAME), name))
                                && (*f.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() == ns))
                                && (*f.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()
                                    == obj_type))
                                && super::as_scriptfunction::as_c_script_function_is_signature_except_name_equal_2(
                                    f,
                                    return_type,
                                    parameter_types,
                                    in_out_flags,
                                    null_mut::<u8>(),
                                    false,
                                ))
                            {
                                func_id = {
                                    let place = func_2.add(S_FUNCTION_DESCRIPTION_FUNC_ID);
                                    *place.cast::<i32>() =
                                        *f.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                                    *place.cast::<i32>()
                                };
                                is_existing_shared = {
                                    let place =
                                        func_2.add(S_FUNCTION_DESCRIPTION_IS_EXISTING_SHARED);
                                    *place.cast::<bool>() = true;
                                    *place.cast::<bool>()
                                };
                                break 'cycle_5;
                            }
                        }
                        n_5 = n_5.wrapping_add(1u32);
                    }
                }
            }
            // Remember if the function was declared as external so the saved bytecode can be flagged accordingly
            if (super::candidate::test(func_traits, AS_TRAIT_EXTERNAL)
                && *func_2
                    .add(S_FUNCTION_DESCRIPTION_IS_EXISTING_SHARED)
                    .cast::<bool>())
            {
                array::Array::<Ptr>::push_last(
                    (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                        .add(AS_C_MODULE_EXTERNAL_FUNCTIONS),
                    array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*func_2.add(S_FUNCTION_DESCRIPTION_FUNC_ID).cast::<i32>() as u32),
                    ),
                );
            }
            if (super::candidate::test(func_traits, AS_TRAIT_EXTERNAL)
                && !(*func_2
                    .add(S_FUNCTION_DESCRIPTION_IS_EXISTING_SHARED)
                    .cast::<bool>()))
            {
                // Mark it as existing shared to avoid compiling it
                *func_2
                    .add(S_FUNCTION_DESCRIPTION_IS_EXISTING_SHARED)
                    .cast::<bool>() = true;
                let mut str_value_3_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value_3 = str_value_3_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    str_value_3,
                    c_text(c"External shared entity '%s' not found"),
                    super::as_string::address(name),
                );
                self::as_c_builder_write_error(this, str_value_3, file, node);
            }
            // External shared function must not try to redefine the interface
            if (super::candidate::test(func_traits, AS_TRAIT_EXTERNAL)
                && !(((*node.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_END_STATEMENT as i32))
                    || ((*((*node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>())
                        .add(AS_C_SCRIPT_NODE_TOKEN_TYPE))
                    .cast::<u32>() as i32)
                        == (TT_END_STATEMENT as i32))))
            {
                let mut str_value_4_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let str_value_4 = str_value_4_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    str_value_4,
                    c_text(c"External shared entity '%s' cannot redefine the original entity"),
                    super::as_string::address(name),
                );
                self::as_c_builder_write_error(this, str_value_4, file, node);
            } else {
                if (!super::candidate::test(func_traits, AS_TRAIT_EXTERNAL)
                    && !(((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                        == (SN_STATEMENT_BLOCK as i32))
                        || ((*((*node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>())
                            .add(AS_C_SCRIPT_NODE_NODE_TYPE))
                        .cast::<u32>() as i32)
                            == (SN_STATEMENT_BLOCK as i32))))
                {
                    let mut str_value_5_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let str_value_5 = str_value_5_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    super::as_string::format_name(
                        str_value_5,
                        c_text(c"Missing definition of '%s'"),
                        super::as_string::address(name),
                    );
                    self::as_c_builder_write_error(this, str_value_5, file, node);
                }
            }
        }
        // Destructors may not have any parameters
        if (super::candidate::test(func_traits, AS_TRAIT_DESTRUCTOR)
            && (array::get_length(parameter_types) > (0i32 as u32)))
        {
            {
                let mut tmp_7 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_builder_write_error(
                    this,
                    tmp_7.create(|dst| {
                        super::as_string::from_c(
                            dst,
                            c_text(c"The destructor must not have any parameters"),
                        );
                    }),
                    file,
                    node,
                );
            }
        }
        // If a function, class, or interface is shared then only shared types may be used in the signature
        if ((!obj_type.is_null() && super::as_typeinfo::as_c_type_info_is_shared(obj_type))
            || super::candidate::test(func_traits, AS_TRAIT_SHARED))
        {
            let mut ti: Ptr = super::as_datatype::info(return_type);
            if (!ti.is_null() && !super::as_typeinfo::as_c_type_info_is_shared(ti)) {
                let mut msg_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let msg = msg_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    msg,
                    c_text(c"Shared code cannot use non-shared type '%s'"),
                    super::as_string::address(ti.add(AS_C_TYPE_INFO_NAME)),
                );
                self::as_c_builder_write_error(this, msg, file, node);
            }
            {
                let mut p: u32 = (0i32 as u32);
                while (p < array::get_length(parameter_types)) {
                    {
                        ti = super::as_datatype::info(array::Array::<array::DataType>::at(
                            parameter_types,
                            p,
                        ));
                        if (!ti.is_null() && !super::as_typeinfo::as_c_type_info_is_shared(ti)) {
                            let mut msg_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let msg_2 = msg_2_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                msg_2,
                                c_text(c"Shared code cannot use non-shared type '%s'"),
                                super::as_string::address(ti.add(AS_C_TYPE_INFO_NAME)),
                            );
                            self::as_c_builder_write_error(this, msg_2, file, node);
                        }
                    }
                    p = p.wrapping_add(1u32);
                }
            }
        }
        // Check that the same function hasn't been registered already in the namespace
        let mut funcs_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<i32>::destroy)));
        let funcs = funcs_storage.create(|dst| {
            array::init(dst);
        });
        if (!obj_type.is_null()) {
            super::as_string::with_empty(|default_scope| {
                self::as_c_builder_get_object_method_descriptions(
                    this,
                    super::as_string::address(name),
                    obj_type,
                    funcs,
                    false,
                    default_scope,
                    NULL,
                    NULL,
                )
            });
        } else {
            self::as_c_builder_get_function_descriptions(
                this,
                super::as_string::address(name),
                funcs,
                ns,
            );
        }
        if ((!obj_type.is_null()
            && (((super::as_string::eq_c(name, c_text(c"opConv"))
                || super::as_string::eq_c(name, c_text(c"opImplConv")))
                || super::as_string::eq_c(name, c_text(c"opCast")))
                || super::as_string::eq_c(name, c_text(c"opImplCast"))))
            && (array::get_length(parameter_types) == (0i32 as u32)))
        {
            // opConv and opCast are special methods used for type casts
            {
                let mut n_6: u32 = (0i32 as u32);
                'cycle_7: while (n_6 < array::get_length(funcs)) {
                    {
                        let mut func_3: Ptr = self::as_c_builder_get_function_description(
                            this,
                            *array::Array::<i32>::at(funcs, n_6).cast::<i32>(),
                        );
                        if (super::as_scriptfunction::as_c_script_function_is_signature_except_name_equal_2(
                            func_3,
                            return_type,
                            parameter_types,
                            in_out_flags,
                            obj_type,
                            super::candidate::test(func_traits, AS_TRAIT_CONST),
                        )) {
                            // TODO: clean up: Reuse the same error handling for both opConv and normal methods
                            if is_mixin {
                                // Clean up the memory, as the function will not be registered
                                if (!node.is_null()) {
                                    super::as_scriptnode::as_c_script_node_destroy(
                                        node,
                                        *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                    );
                                }
                                let mut func_desc: Ptr =
                                    array::Array::<Ptr>::pop_last(this.add(AS_C_BUILDER_FUNCTIONS));
                                {
                                    let mut tmp_8: Ptr = func_desc;
                                    super::records::drop_function(func_desc);
                                    as_memory::release(tmp_8);
                                }
                                // Free the default args
                                {
                                    n_6 = (0i32 as u32);
                                    while (n_6 < array::get_length(default_args)) {
                                        {
                                            if (!(*array::Array::<Ptr>::at(default_args, n_6)
                                                .cast::<Ptr>())
                                            .is_null())
                                            {
                                                let mut tmp_9: Ptr =
                                                    *array::Array::<Ptr>::at(default_args, n_6)
                                                        .cast::<Ptr>();
                                                super::as_string::destroy(
                                                    *array::Array::<Ptr>::at(default_args, n_6)
                                                        .cast::<Ptr>(),
                                                );
                                                as_memory::release(tmp_9);
                                            }
                                        }
                                        n_6 = n_6.wrapping_add(1u32);
                                    }
                                }
                                return 0i32;
                            }
                            {
                                let mut tmp_10 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_builder_write_error(
                                    this,
                                    tmp_10.create(|dst| {
                                        super::as_string::from_c(dst, c_text(c"A function with the same name and parameters already exists"));
                                    }),
                                    file,
                                    node,
                                );
                            }
                            break 'cycle_7;
                        }
                    }
                    n_6 = n_6.wrapping_add(1u32);
                }
            }
        } else {
            {
                let mut n_7: u32 = (0i32 as u32);
                'cycle_9: while (n_7 < array::get_length(funcs)) {
                    {
                        let mut func_4: Ptr = self::as_c_builder_get_function_description(
                            this,
                            *array::Array::<i32>::at(funcs, n_7).cast::<i32>(),
                        );
                        if (super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_return_type_equal_2(
                            func_4,
                            parameter_types,
                            in_out_flags,
                            obj_type,
                            super::candidate::test(func_traits, AS_TRAIT_CONST),
                        )) {
                            if is_mixin {
                                // Clean up the memory, as the function will not be registered
                                if (!node.is_null()) {
                                    super::as_scriptnode::as_c_script_node_destroy(node, *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>());
                                }
                                let mut func_desc_2: Ptr = array::Array::<Ptr>::pop_last(this.add(AS_C_BUILDER_FUNCTIONS));
                                {
                                    let mut tmp_11: Ptr = func_desc_2;
                                    super::records::drop_function(func_desc_2);
                                    as_memory::release(tmp_11);
                                }
                                // Free the default args
                                {
                                    n_7 = (0i32 as u32);
                                    while (n_7 < array::get_length(default_args)) {
                                        {
                                            if (!(*array::Array::<Ptr>::at(default_args, n_7).cast::<Ptr>()).is_null()) {
                                                let mut tmp_12: Ptr = *array::Array::<Ptr>::at(default_args, n_7).cast::<Ptr>();
                                                super::as_string::destroy(*array::Array::<Ptr>::at(default_args, n_7).cast::<Ptr>());
                                                as_memory::release(tmp_12);
                                            }
                                        }
                                        n_7 = n_7.wrapping_add(1u32);
                                    }
                                }
                                return 0i32;
                            }
                            {
                                let mut tmp_13 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_builder_write_error(
                                    this,
                                    tmp_13.create(|dst| {
                                        super::as_string::from_c(dst, c_text(c"A function with the same name and parameters already exists"));
                                    }),
                                    file,
                                    node,
                                );
                            }
                            break 'cycle_9;
                        }
                    }
                    n_7 = n_7.wrapping_add(1u32);
                }
            }
        }
        // Register the function
        if is_existing_shared {
            // Delete the default args as they won't be used anymore
            {
                let mut n_8: u32 = (0i32 as u32);
                while (n_8 < array::get_length(default_args)) {
                    {
                        if (!(*array::Array::<Ptr>::at(default_args, n_8).cast::<Ptr>()).is_null())
                        {
                            let mut tmp_14: Ptr =
                                *array::Array::<Ptr>::at(default_args, n_8).cast::<Ptr>();
                            super::as_string::destroy(
                                *array::Array::<Ptr>::at(default_args, n_8).cast::<Ptr>(),
                            );
                            as_memory::release(tmp_14);
                        }
                    }
                    n_8 = n_8.wrapping_add(1u32);
                }
            }
            let mut f_2: Ptr = *(array::Array::<Ptr>::at(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (func_id as u32),
            ))
            .cast::<Ptr>();
            super::as_module::as_c_module_add_script_function_2(
                *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                f_2,
            );
            // TODO: clean up: This should be done by AddScriptFunction() itself
            super::symbols::put::<280, 72>(
                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                f_2,
            );
        } else {
            let mut row: i32 = 0i32;
            let mut col: i32 = 0i32;
            if (!node.is_null()) {
                super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
                    file,
                    *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                    (&raw mut row).cast::<u8>(),
                    (&raw mut col).cast::<u8>(),
                );
            }
            {
                let mut tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                super::as_module::as_c_module_add_script_function(
                    *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                    *file.add(AS_C_SCRIPT_CODE_IDX).cast::<i32>(),
                    ((row & 1048575i32) | (col & 4095i32).wrapping_shl(20i32 as u32)),
                    func_id,
                    name,
                    return_type,
                    parameter_types,
                    parameter_names,
                    in_out_flags,
                    default_args,
                    is_interface,
                    obj_type,
                    is_global_function,
                    tmp_15.create(|dst| {
                        copy_bytes(func_traits, dst, 4);
                    }),
                    ns,
                );
            }
        }
        // Make sure the default args are declared correctly
        self::as_c_builder_validate_default_args(
            this,
            file,
            node,
            *(array::Array::<Ptr>::at(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (func_id as u32),
            ))
            .cast::<Ptr>(),
        );
        self::as_c_builder_check_for_conflicts_due_to_default_args(
            this,
            file,
            node,
            *(array::Array::<Ptr>::at(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (func_id as u32),
            ))
            .cast::<Ptr>(),
            obj_type,
        );
        if (!obj_type.is_null()) {
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (func_id as u32),
                ))
                .cast::<Ptr>(),
            );
            if super::candidate::test(func_traits, AS_TRAIT_CONSTRUCTOR) {
                let mut factory_id: i32 =
                    super::as_scriptengine::as_c_script_engine_get_next_script_function_id(
                        *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    );
                if (array::get_length(parameter_types) == (0i32 as u32)) {
                    // Overload the default constructor
                    super::as_scriptfunction::as_c_script_function_release_internal(
                        *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (*obj_type
                                .add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                                .cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>(),
                    );
                    *obj_type
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                        .cast::<i32>() = func_id;
                    *(array::Array::<i32>::at(
                        obj_type
                            .add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                        (0i32 as u32),
                    ))
                    .cast::<i32>() = func_id;
                    // Register the default factory as well
                    super::as_scriptfunction::as_c_script_function_release_internal(
                        *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (*obj_type
                                .add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
                                .cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>(),
                    );
                    *obj_type
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
                        .cast::<i32>() = factory_id;
                    *(array::Array::<i32>::at(
                        obj_type
                            .add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                        (0i32 as u32),
                    ))
                    .cast::<i32>() = factory_id;
                } else {
                    array::Array::<i32>::push_last(
                        obj_type
                            .add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                        (&raw mut func_id).cast::<u8>(),
                    );
                    // Register the factory as well
                    array::Array::<i32>::push_last(
                        obj_type
                            .add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                        (&raw mut factory_id).cast::<u8>(),
                    );
                }
                // We must copy the default arg strings to avoid deleting the same object multiple times
                {
                    let mut n_9: u32 = (0i32 as u32);
                    while (n_9 < array::get_length(default_args)) {
                        {
                            if (!(*array::Array::<Ptr>::at(default_args, n_9).cast::<Ptr>())
                                .is_null())
                            {
                                *array::Array::<Ptr>::at(default_args, n_9).cast::<Ptr>() = {
                                    let placement = as_memory::allocate(24u64);
                                    super::as_string::copy(
                                        placement,
                                        *array::Array::<Ptr>::at(default_args, n_9).cast::<Ptr>(),
                                    );
                                    placement
                                };
                            }
                        }
                        n_9 = n_9.wrapping_add(1u32);
                    }
                }
                let mut dt_storage =
                    std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                let dt = dt_storage.create(|dst| {
                    super::as_datatype::object(dst, obj_type, false);
                });
                super::as_module::add_top_function(
                    *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                    *file.add(AS_C_SCRIPT_CODE_IDX).cast::<i32>(),
                    *((*((*(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (func_id as u32),
                    ))
                    .cast::<Ptr>())
                    .add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA))
                    .cast::<Ptr>())
                    .add(SCRIPT_FUNCTION_DATA_DECLARED_AT))
                    .cast::<i32>(),
                    factory_id,
                    name,
                    dt,
                    parameter_types,
                    parameter_names,
                    in_out_flags,
                    default_args,
                    false,
                );
                // If the object is shared, then the factory must also be marked as shared
                if ((*obj_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SHARED) != 0u32) {
                    super::as_scriptfunction::set_trait::<128>(
                        *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (factory_id as u32),
                        ))
                        .cast::<Ptr>(),
                        true,
                    );
                }
                // Add a dummy function to the builder so that it doesn't mix up the fund Ids
                {
                    let mut tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                    array::Array::<Ptr>::push_last(
                        this.add(AS_C_BUILDER_FUNCTIONS),
                        tmp_16.put(null_mut::<u8>()),
                    );
                }
                // Compile the factory immediately
                let mut compiler_storage = std::pin::pin!(Storage::<512>::new(Some(
                    super::as_compiler::dispose_as_c_compiler
                )));
                let compiler = compiler_storage.create(|dst| {
                    super::as_compiler::initialize_as_c_compiler_as_c_compiler(
                        dst,
                        *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    );
                });
                super::as_compiler::as_c_compiler_compile_factory(
                    compiler,
                    this,
                    file,
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (factory_id as u32),
                    ))
                    .cast::<Ptr>(),
                );
                super::as_scriptfunction::as_c_script_function_add_ref_internal(
                    *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (factory_id as u32),
                    ))
                    .cast::<Ptr>(),
                );
            } else {
                if super::candidate::test(func_traits, AS_TRAIT_DESTRUCTOR) {
                    *obj_type
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                        .cast::<i32>() = func_id;
                } else {
                    // If the method is the assignment operator we need to replace the default implementation
                    let mut f_3: Ptr = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (func_id as u32),
                    ))
                    .cast::<Ptr>();
                    if (((super::as_string::eq_c(
                        f_3.add(AS_C_SCRIPT_FUNCTION_NAME),
                        c_text(c"opAssign"),
                    ) && (array::get_length(f_3.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                        == (1i32 as u32)))
                        && (super::as_datatype::info(array::Array::<array::DataType>::at(
                            f_3.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            (0i32 as u32),
                        )) == *f_3.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()))
                        && (((*(array::Array::<u32>::at(
                            f_3.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                            (0i32 as u32),
                        ))
                        .cast::<u32>() as i32)
                            & (AS_TM_INREF as i32))
                            != 0i32))
                    {
                        super::as_scriptfunction::as_c_script_function_release_internal(
                            *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                (*obj_type
                                    .add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_COPY)
                                    .cast::<i32>() as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                        *obj_type
                            .add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_COPY)
                            .cast::<i32>() = func_id;
                        super::as_scriptfunction::as_c_script_function_add_ref_internal(f_3);
                    }
                    array::Array::<i32>::push_last(
                        obj_type.add(AS_C_OBJECT_TYPE_METHODS),
                        (&raw mut func_id).cast::<u8>(),
                    );
                }
            }
        }
        // We need to delete the node already if this is an interface method
        if (is_interface && !node.is_null()) {
            super::as_scriptnode::as_c_script_node_destroy(
                node,
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
        }
        0i32
    }
}

// asCBuilder::RegisterVirtualProperty
#[unsafe(export_name = "_ZN10asCBuilder23RegisterVirtualPropertyEP13asCScriptNodeP13asCScriptCodeP13asCObjectTypebbP12asSNameSpaceb")]
pub(crate) unsafe extern "C" fn as_c_builder_register_virtual_property(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut obj_type: Ptr,
    mut is_interface: bool,
    mut is_global_function: bool,
    mut ns: Ptr,
    mut is_existing_shared: bool,
) -> i32 {
    unsafe {
        if (*(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
            .add(PROPERTY_ACCESSOR_MODE))
        .cast::<i32>()
            != 2i32)
        {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_builder_write_error(
                    this,
                    tmp.create(|dst| {
                        super::as_string::from_c(
                            dst,
                            c_text(c"Property accessors have been disabled by the application"),
                        );
                    }),
                    file,
                    node,
                );
            }
            super::as_scriptnode::as_c_script_node_destroy(
                node,
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
            );
            return 0i32;
        }

        if ns.is_null() {
            if (!obj_type.is_null()) {
                ns = *obj_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>();
            } else {
                ns = *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                    (0i32 as u32),
                ))
                .cast::<Ptr>();
            }
        }
        let mut is_private: bool = false;
        let mut is_protected: bool = false;
        let mut emulated_name_storage =
            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let emulated_name = emulated_name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut emulated_type_storage =
            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let emulated_type = emulated_type_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut main_node: Ptr = node;
        node = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        if (!is_global_function
            && ((*node.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_PRIVATE as i32)))
        {
            is_private = true;
            node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        } else {
            if (!is_global_function
                && ((*node.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_PROTECTED as i32)))
            {
                is_protected = true;
                node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
        }
        {
            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                emulated_type,
                tmp_2.create(|dst| {
                    self::as_c_builder_create_data_type_from_node(
                        dst, this, node, file, ns, false, NULL, true, NULL,
                    );
                }),
            );
        }
        {
            let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                emulated_type,
                tmp_3.create(|dst| {
                    self::as_c_builder_modify_data_type_from_node(
                        dst,
                        this,
                        emulated_type,
                        *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>(),
                        file,
                        null_mut::<u8>(),
                        null_mut::<u8>(),
                    );
                }),
            );
        }
        node = *((*node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
            .cast::<Ptr>();
        super::as_string::assign(
            emulated_name,
            array_element::<1>(
                *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
            ),
            *node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
        );
        if (*node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null() {
            {
                let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                self::as_c_builder_write_error(
                    this,
                    tmp_4.create(|dst| {
                        super::as_string::from_c(
                            dst,
                            c_text(c"Virtual property must have at least one get or set accessor"),
                        );
                    }),
                    file,
                    node,
                );
            }
        }
        node = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        while (!node.is_null()) {
            let mut next: Ptr = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            let mut func_node: Ptr = null_mut::<u8>();
            let mut success: bool = false;
            let mut func_traits_storage = std::pin::pin!(Storage::<4>::new(None));
            let func_traits = func_traits_storage.create(|dst| {
                super::candidate::init_traits(dst);
            });
            let mut return_type_storage =
                std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            let return_type = return_type_storage.create(|dst| {
                super::as_datatype::init(dst);
            });
            let mut param_names_storage = std::pin::pin!(Storage::<32>::new(Some(
                array::Array::<array::Text>::destroy
            )));
            let param_names = param_names_storage.create(|dst| {
                array::init(dst);
            });
            let mut param_types_storage = std::pin::pin!(Storage::<32>::new(Some(
                array::Array::<array::DataType>::destroy
            )));
            let param_types = param_types_storage.create(|dst| {
                array::init(dst);
            });
            let mut param_modifiers_storage =
                std::pin::pin!(Storage::<32>::new(Some(array::Array::<u32>::destroy)));
            let param_modifiers = param_modifiers_storage.create(|dst| {
                array::init(dst);
            });
            let mut default_args_storage =
                std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
            let default_args = default_args_storage.create(|dst| {
                array::init(dst);
            });
            let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let name = name_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::candidate::set(func_traits, AS_TRAIT_PRIVATE, is_private);
            super::candidate::set(func_traits, AS_TRAIT_PROTECTED, is_protected);
            if (((*((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                .add(AS_C_SCRIPT_NODE_NODE_TYPE))
            .cast::<u32>() as i32)
                == (SN_IDENTIFIER as i32))
                && super::as_scriptcode::as_c_script_code_token_equals(
                    file,
                    *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                        .add(AS_C_SCRIPT_NODE_TOKEN_POS))
                    .cast::<u64>(),
                    *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                        .add(AS_C_SCRIPT_NODE_TOKEN_LENGTH))
                    .cast::<u64>(),
                    c_text(c"get"),
                ))
            {
                super::as_string::assign_c(name, c_text(c"get_"));
            } else {
                if (((*((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                    .add(AS_C_SCRIPT_NODE_NODE_TYPE))
                .cast::<u32>() as i32)
                    == (SN_IDENTIFIER as i32))
                    && super::as_scriptcode::as_c_script_code_token_equals(
                        file,
                        *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                            .add(AS_C_SCRIPT_NODE_TOKEN_POS))
                        .cast::<u64>(),
                        *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                            .add(AS_C_SCRIPT_NODE_TOKEN_LENGTH))
                        .cast::<u64>(),
                        c_text(c"set"),
                    ))
                {
                    super::as_string::assign_c(name, c_text(c"set_"));
                } else {
                    {
                        let mut tmp_5 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_builder_write_error(
                            this,
                            tmp_5.create(|dst| {
                                super::as_string::from_c(
                                    dst,
                                    c_text(c"Virtual property contains unrecognized aspect"),
                                );
                            }),
                            file,
                            node,
                        );
                    }
                }
            }
            if (super::as_string::ne_c(name, c_text(c""))) {
                success = true;
                func_node = *((*node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>())
                    .add(AS_C_SCRIPT_NODE_NEXT))
                .cast::<Ptr>();
                if (!func_node.is_null()
                    && ((*func_node.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                        == (TT_CONST as i32)))
                {
                    super::candidate::set(func_traits, AS_TRAIT_CONST, true);
                    func_node = *func_node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                }
                while (!func_node.is_null()
                    && ((*func_node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32)
                        != (SN_STATEMENT_BLOCK as i32)))
                {
                    if (((*func_node.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                        == (TT_IDENTIFIER as i32))
                        && super::as_scriptcode::as_c_script_code_token_equals(
                            file,
                            *func_node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                            *func_node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                            c_text(c"final"),
                        ))
                    {
                        super::candidate::set(func_traits, AS_TRAIT_FINAL, true);
                    } else {
                        if (((*func_node.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_IDENTIFIER as i32))
                            && super::as_scriptcode::as_c_script_code_token_equals(
                                file,
                                *func_node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                                *func_node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                                c_text(c"override"),
                            ))
                        {
                            super::candidate::set(func_traits, AS_TRAIT_OVERRIDE, true);
                        }
                    }
                    func_node = *func_node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
                }
                if (!func_node.is_null()) {
                    super::as_scriptnode::as_c_script_node_disconnect_parent(func_node);
                }
                if (func_node.is_null()
                    && (obj_type.is_null()
                        || !super::as_objecttype::as_c_object_type_is_interface(obj_type)))
                {
                    // TODO: getset: If no implementation is supplied the builder should provide an automatically generated implementation
                    // The compiler needs to be able to handle the different types, primitive, value type, and handle
                    // The code is also different for global property accessors
                    {
                        let mut tmp_6 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_builder_write_error(
                            this,
                            tmp_6.create(|dst| {
                                super::as_string::from_c(
                                    dst,
                                    c_text(c"Property accessor must be implemented"),
                                );
                            }),
                            file,
                            node,
                        );
                    }
                }
                if (super::as_string::eq_c(name, c_text(c"get_"))) {
                    // Setup the signature for the get accessor method
                    super::as_datatype::as_c_data_type_assign(return_type, emulated_type);
                    {
                        let mut tmp_7 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        super::as_string::assign_move(
                            name,
                            tmp_7.create(|dst| {
                                super::as_string::join_left(dst, c_text(c"get_"), emulated_name);
                            }),
                        );
                    }
                } else {
                    if (super::as_string::eq_c(name, c_text(c"set_"))) {
                        // Setup the signature for the set accessor method
                        {
                            let mut tmp_8 = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            super::as_datatype::as_c_data_type_assign(
                                return_type,
                                tmp_8.create(|dst| {
                                    super::as_datatype::primitive(dst, TT_VOID, false);
                                }),
                            );
                        }
                        {
                            let mut tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                            array::Array::<u32>::push_last(param_modifiers, tmp_9.put(AS_TM_NONE));
                        }
                        {
                            let mut tmp_10 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            array::Array::<array::Text>::push_last(
                                param_names,
                                tmp_10.create(|dst| {
                                    super::as_string::from_c(dst, c_text(c"value"));
                                }),
                            );
                        }
                        array::Array::<array::DataType>::push_last(param_types, emulated_type);
                        {
                            let mut tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                            array::Array::<Ptr>::push_last(
                                default_args,
                                tmp_11.put(null_mut::<u8>()),
                            );
                        }
                        {
                            let mut tmp_12 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            super::as_string::assign_move(
                                name,
                                tmp_12.create(|dst| {
                                    super::as_string::join_left(
                                        dst,
                                        c_text(c"set_"),
                                        emulated_name,
                                    );
                                }),
                            );
                        }
                    }
                }
            }
            if success {
                if (!is_existing_shared) {
                    {
                        let mut tmp_13 = std::pin::pin!(Storage::<4>::new(None));
                        super::as_builder::as_c_builder_register_script_function(
                            this,
                            func_node,
                            file,
                            obj_type,
                            is_interface,
                            is_global_function,
                            ns,
                            false,
                            false,
                            name,
                            return_type,
                            param_names,
                            param_types,
                            param_modifiers,
                            default_args,
                            tmp_13.create(|dst| {
                                copy_bytes(func_traits, dst, 4);
                            }),
                        );
                    }
                } else {
                    // Free the funcNode as it won't be used
                    if (!func_node.is_null()) {
                        super::as_scriptnode::as_c_script_node_destroy(
                            func_node,
                            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                        );
                    }
                    // Should validate that the function really exists in the class/interface
                    let mut found: bool = false;
                    {
                        let mut n: u32 = (0i32 as u32);
                        'cycle_3: while (n < array::get_length(
                            obj_type.add(AS_C_OBJECT_TYPE_METHODS),
                        )) {
                            {
                                let mut func: Ptr = *(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                    (*(array::Array::<i32>::at(
                                        obj_type.add(AS_C_OBJECT_TYPE_METHODS),
                                        n,
                                    ))
                                    .cast::<i32>() as u32),
                                ))
                                .cast::<Ptr>();
                                if (super::as_string::eq(func.add(AS_C_SCRIPT_FUNCTION_NAME), name)
                                    && super::as_scriptfunction::as_c_script_function_is_signature_except_name_equal_2(
                                        func,
                                        return_type,
                                        param_types,
                                        param_modifiers,
                                        obj_type,
                                        super::candidate::test(
                                            func_traits,
                                            AS_TRAIT_CONST,
                                        ),
                                    ))
                                {
                                    found = true;
                                    break 'cycle_3;
                                }
                            }
                            n = n.wrapping_add(1u32);
                        }
                    }
                    if (!found) {
                        let mut str_value_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let str_value = str_value_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        super::as_string::format_name(
                            str_value,
                            c_text(c"Shared type '%s' doesn't match the original declaration in other module"),
                            super::dispatch::c_type_info_get_name(obj_type),
                        );
                        self::as_c_builder_write_error(this, str_value, file, node);
                    }
                }
            }
            node = next;
        }
        super::as_scriptnode::as_c_script_node_destroy(
            main_node,
            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
        );
        0i32
    }
}

// asCBuilder::RegisterImportedFunction
#[unsafe(export_name = "_ZN10asCBuilder24RegisterImportedFunctionEiP13asCScriptNodeP13asCScriptCodeP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_register_imported_function(
    this: Ptr,
    mut import_id: i32,
    mut node: Ptr,
    mut file: Ptr,
    mut ns: Ptr,
) -> i32 {
    unsafe {
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut return_type_storage =
            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let return_type = return_type_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut parameter_names_storage = std::pin::pin!(Storage::<32>::new(Some(
            array::Array::<array::Text>::destroy
        )));
        let parameter_names = parameter_names_storage.create(|dst| {
            array::init(dst);
        });
        let mut parameter_types_storage = std::pin::pin!(Storage::<32>::new(Some(
            array::Array::<array::DataType>::destroy
        )));
        let parameter_types = parameter_types_storage.create(|dst| {
            array::init(dst);
        });
        let mut in_out_flags_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<u32>::destroy)));
        let in_out_flags = in_out_flags_storage.create(|dst| {
            array::init(dst);
        });
        let mut default_args_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<Ptr>::destroy)));
        let default_args = default_args_storage.create(|dst| {
            array::init(dst);
        });
        let mut func_traits_storage = std::pin::pin!(Storage::<4>::new(None));
        let func_traits = func_traits_storage.create(|dst| {
            super::candidate::init_traits(dst);
        });
        if ns.is_null() {
            ns = *(array::Array::<Ptr>::at(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                (0i32 as u32),
            ))
            .cast::<Ptr>();
        }
        self::as_c_builder_get_parsed_function_details(
            this,
            *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>(),
            file,
            null_mut::<u8>(),
            name,
            return_type,
            parameter_names,
            parameter_types,
            in_out_flags,
            default_args,
            func_traits,
            ns,
        );
        self::as_c_builder_check_name_conflict(
            this,
            super::as_string::address(name),
            node,
            file,
            ns,
        );
        // Check that the same function hasn't been registered already in the namespace
        let mut funcs_storage =
            std::pin::pin!(Storage::<32>::new(Some(array::Array::<i32>::destroy)));
        let funcs = funcs_storage.create(|dst| {
            array::init(dst);
        });
        self::as_c_builder_get_function_descriptions(
            this,
            super::as_string::address(name),
            funcs,
            ns,
        );
        {
            let mut n: u32 = (0i32 as u32);
            'cycle_1: while (n < array::get_length(funcs)) {
                {
                    let mut func: Ptr = self::as_c_builder_get_function_description(
                        this,
                        *array::Array::<i32>::at(funcs, n).cast::<i32>(),
                    );
                    if (super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_return_type_equal_2(
                        func,
                        parameter_types,
                        in_out_flags,
                        null_mut::<u8>(),
                        false,
                    )) {
                        {
                            let mut tmp =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_builder_write_error(
                                this,
                                tmp.create(|dst| {
                                    super::as_string::from_c(dst, c_text(c"A function with the same name and parameters already exists"));
                                }),
                                file,
                                node,
                            );
                        }
                        break 'cycle_1;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Read the module name as well
        let mut nd: Ptr = *node.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>();

        let mut module_name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let module_name = module_name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        super::as_string::assign(
            module_name,
            array_element::<1>(
                *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                (*nd.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>()).wrapping_add(1i32 as u64)
                    as isize,
            ),
            (*nd.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>()).wrapping_sub(2i32 as u64),
        );
        super::as_scriptnode::as_c_script_node_destroy(
            node,
            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
        );
        // Register the function
        super::as_module::as_c_module_add_imported_function(
            *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
            import_id,
            name,
            return_type,
            parameter_types,
            in_out_flags,
            default_args,
            ns,
            module_name,
        );
        0i32
    }
}

// asCBuilder::GetFunctionDescription
#[unsafe(export_name = "_ZN10asCBuilder22GetFunctionDescriptionEi")]
pub(crate) unsafe extern "C" fn as_c_builder_get_function_description(
    this: Ptr,
    mut id: i32,
) -> Ptr {
    unsafe {
        // TODO: import: This should be improved when the imported functions are removed
        // Get the description from the engine
        if ((id & 1073741824i32) == 0i32) {
            *(array::Array::<Ptr>::at(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (id as u32),
            ))
            .cast::<Ptr>()
        } else {
            *((*(array::Array::<Ptr>::at(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS),
                ((id & !1073741824i32) as u32),
            ))
            .cast::<Ptr>())
            .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
            .cast::<Ptr>()
        }
    }
}

// asCBuilder::GetFunctionDescriptions
#[unsafe(export_name = "_ZN10asCBuilder23GetFunctionDescriptionsEPKcR8asCArrayIiEP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_get_function_descriptions(
    this: Ptr,
    mut name: Ptr,
    mut funcs: Ptr,
    mut ns: Ptr,
) {
    unsafe {
        let mut n: u32 = 0u32;
        // Get the script declared global functions
        let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let mut idxs: Ptr = super::symbols::indexes(
            (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_GLOBAL_FUNCTIONS),
            ns,
            tmp.create(|dst| {
                super::as_string::from_c(dst, name);
            }),
        );
        {
            n = (0i32 as u32);
            while (n < array::get_length(idxs)) {
                {
                    let mut f: Ptr = super::symbols::get(
                        (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_GLOBAL_FUNCTIONS),
                        *array::Array::<u32>::at(idxs, n).cast::<u32>(),
                    );

                    array::Array::<i32>::push_last(funcs, f.add(AS_C_SCRIPT_FUNCTION_ID));
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Add the imported functions
        // TODO: optimize: Linear search: This is probably not that critial. Also bindInformation will probably be removed in near future
        {
            n = (0i32 as u32);
            while (n < array::get_length(
                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_BIND_INFORMATIONS),
            )) {
                {
                    if (super::as_string::eq_c(
                        (*((*(array::Array::<Ptr>::at(
                            (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_BIND_INFORMATIONS),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                        .cast::<Ptr>())
                        .add(AS_C_SCRIPT_FUNCTION_NAME),
                        name,
                    ) && (*((*((*(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_BIND_INFORMATIONS),
                        n,
                    ))
                    .cast::<Ptr>())
                    .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                    .cast::<Ptr>())
                    .add(AS_C_SCRIPT_FUNCTION_NAME_SPACE))
                    .cast::<Ptr>()
                        == ns))
                    {
                        array::Array::<i32>::push_last(
                            funcs,
                            (*((*(array::Array::<Ptr>::at(
                                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_BIND_INFORMATIONS),
                                n,
                            ))
                            .cast::<Ptr>())
                            .add(S_BIND_INFO_IMPORTED_FUNCTION_SIGNATURE))
                            .cast::<Ptr>())
                            .add(AS_C_SCRIPT_FUNCTION_ID),
                        );
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Add the registered global functions
        let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let mut idxs2: Ptr = super::symbols::indexes(
            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
            ns,
            tmp_2.create(|dst| {
                super::as_string::from_c(dst, name);
            }),
        );
        {
            n = (0i32 as u32);
            while (n < array::get_length(idxs2)) {
                {
                    let mut f_2: Ptr = super::symbols::get(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
                        *array::Array::<u32>::at(idxs2, n).cast::<u32>(),
                    );
                    // Verify if the module has access to the function
                    if ((*((*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                        .add(AS_C_MODULE_ACCESS_MASK))
                    .cast::<u32>()
                        & *f_2.add(AS_C_SCRIPT_FUNCTION_ACCESS_MASK).cast::<u32>())
                        != 0u32)
                    {
                        array::Array::<i32>::push_last(funcs, f_2.add(AS_C_SCRIPT_FUNCTION_ID));
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// asCBuilder::GetObjectMethodDescriptions

// scope is only informed when looking for a base class' method
#[unsafe(export_name = "_ZN10asCBuilder27GetObjectMethodDescriptionsEPKcP13asCObjectTypeR8asCArrayIiEbRK9asCStringP13asCScriptNodeP13asCScriptCode")]
pub(crate) unsafe extern "C" fn as_c_builder_get_object_method_descriptions(
    this: Ptr,
    mut name: Ptr,
    mut object_type: Ptr,
    mut methods: Ptr,
    mut obj_is_const: bool,
    mut scope: Ptr,
    mut err_node: Ptr,
    mut script: Ptr,
) {
    unsafe {
        if (super::as_string::ne_c(scope, c_text(c""))) {
            // If the scope contains ::identifier, then use the last identifier as the class name and the rest of it as the namespace
            // TODO: child funcdef: A scope can include a template type, e.g. array<ns::type>
            let mut n: i32 = super::as_string::find_last_match(scope, c_text(c"::"));
            let mut class_name_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let class_name = class_name_storage.create(|dst| {
                (if (n >= 0i32) {
                    super::as_string::suffix(dst, scope, (n.wrapping_add(2i32) as u64))
                } else {
                    super::as_string::copy(dst, scope)
                });
            });
            let mut ns_name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let ns_name = ns_name_storage.create(|dst| {
                (if (n >= 0i32) {
                    super::as_string::slice(dst, scope, (0i32 as u64), (n as u64))
                } else {
                    super::as_string::from_c(dst, c_text(c""))
                });
            });
            // If a namespace was specifically defined, then this must be used
            let mut ns: Ptr = null_mut::<u8>();
            if (n >= 0i32) {
                if (super::as_string::eq_c(ns_name, c_text(c""))) {
                    ns = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                        (0i32 as u32),
                    ))
                    .cast::<Ptr>();
                } else {
                    ns = self::as_c_builder_get_name_space_by_string(
                        this,
                        ns_name,
                        *object_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                        err_node,
                        script,
                        null_mut::<u8>(),
                        false,
                    );
                }
                // If the namespace isn't found return silently and let the calling
                // function report the error if it cannot resolve the symbol
                if ns.is_null() {
                    return;
                }
            }
            // Find the base class with the specified scope
            'cycle_1: while (!object_type.is_null()) {
                // If the name and namespace matches it is the correct class. If no
                // specific namespace was given, then don't compare the namespace
                if (super::as_string::eq(object_type.add(AS_C_TYPE_INFO_NAME), class_name)
                    && (ns.is_null()
                        || (*object_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() == ns)))
                {
                    break 'cycle_1;
                }
                object_type = *object_type.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>();
            }
            // If the scope is not any of the base classes, then return no methods
            if object_type.is_null() {
                return;
            }
        }
        // Find the methods in the object that match the name
        // TODO: optimize: Improve linear search
        {
            let mut n_2: u32 = (0i32 as u32);
            while (n_2 < array::get_length(object_type.add(AS_C_OBJECT_TYPE_METHODS))) {
                {
                    let mut func: Ptr = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*(array::Array::<i32>::at(object_type.add(AS_C_OBJECT_TYPE_METHODS), n_2))
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>();
                    if ((super::as_string::eq_c(func.add(AS_C_SCRIPT_FUNCTION_NAME), name)
                        && (!obj_is_const
                            || super::dispatch::c_script_function_is_read_only(func)))
                        && ((*func.add(AS_C_SCRIPT_FUNCTION_ACCESS_MASK).cast::<u32>()
                            & *((*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_ACCESS_MASK))
                            .cast::<u32>())
                            != 0u32))
                    {
                        // When the scope is defined the returned methods should be the true methods, not the virtual method stubs
                        if (super::as_string::eq_c(scope, c_text(c""))) {
                            array::Array::<i32>::push_last(
                                methods,
                                (*(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                    (*(array::Array::<i32>::at(
                                        object_type.add(AS_C_OBJECT_TYPE_METHODS),
                                        n_2,
                                    ))
                                    .cast::<i32>() as u32),
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_SCRIPT_FUNCTION_ID),
                            );
                        } else {
                            let mut virt_func: Ptr = *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                    .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                (*(array::Array::<i32>::at(
                                    object_type.add(AS_C_OBJECT_TYPE_METHODS),
                                    n_2,
                                ))
                                .cast::<i32>() as u32),
                            ))
                            .cast::<Ptr>();
                            let mut real_func: Ptr = *(array::Array::<Ptr>::at(
                                object_type.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE),
                                (*virt_func
                                    .add(AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX)
                                    .cast::<i32>() as u32),
                            ))
                            .cast::<Ptr>();
                            array::Array::<i32>::push_last(
                                methods,
                                real_func.add(AS_C_SCRIPT_FUNCTION_ID),
                            );
                        }
                    }
                }
                n_2 = n_2.wrapping_add(1u32);
            }
        }
    }
}

// asCBuilder::WriteInfo
#[unsafe(export_name = "_ZN10asCBuilder9WriteInfoERK9asCStringS2_iib")]
pub(crate) unsafe extern "C" fn as_c_builder_write_info(
    this: Ptr,
    mut scriptname: Ptr,
    mut message: Ptr,
    mut r: i32,
    mut c: i32,
    mut pre: bool,
) {
    unsafe {
        // Need to store the pre message in a structure
        if pre {
            *(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE))
            .add(PRE_MESSAGE_T_IS_SET))
            .cast::<bool>() = true;
            *(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE))
            .add(PRE_MESSAGE_T_C))
            .cast::<i32>() = c;
            *(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE))
            .add(PRE_MESSAGE_T_R))
            .cast::<i32>() = r;
            super::as_string::assign_copy(
                ((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE))
                .add(PRE_MESSAGE_T_MESSAGE),
                message,
            );
            super::as_string::assign_copy(
                ((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE))
                .add(PRE_MESSAGE_T_SCRIPTNAME),
                scriptname,
            );
        } else {
            *(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE))
            .add(PRE_MESSAGE_T_IS_SET))
            .cast::<bool>() = false;
            if (!(*this.add(AS_C_BUILDER_SILENT).cast::<bool>())) {
                super::dispatch::c_script_engine_write_message(
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    super::as_string::address_const(scriptname),
                    r,
                    c,
                    AS_MSGTYPE_INFORMATION,
                    super::as_string::address_const(message),
                );
            }
        }
    }
}

// asCBuilder::WriteInfo
#[unsafe(export_name = "_ZN10asCBuilder9WriteInfoERK9asCStringP13asCScriptCodeP13asCScriptNode")]
pub(crate) unsafe extern "C" fn as_c_builder_write_info_2(
    this: Ptr,
    mut message: Ptr,
    mut file: Ptr,
    mut node: Ptr,
) {
    unsafe {
        let mut r: i32 = 0i32;
        let mut c: i32 = 0i32;
        if (!node.is_null()) {
            super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
                file,
                *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                (&raw mut r).cast::<u8>(),
                (&raw mut c).cast::<u8>(),
            );
        }
        self::as_c_builder_write_info(this, file.add(AS_C_SCRIPT_CODE_NAME), message, r, c, false);
    }
}

// asCBuilder::WriteError
#[unsafe(export_name = "_ZN10asCBuilder10WriteErrorERK9asCStringP13asCScriptCodeP13asCScriptNode")]
pub(crate) unsafe extern "C" fn as_c_builder_write_error(
    this: Ptr,
    mut message: Ptr,
    mut file: Ptr,
    mut node: Ptr,
) {
    unsafe {
        let mut r: i32 = 0i32;
        let mut c: i32 = 0i32;
        if (!node.is_null() && !file.is_null()) {
            super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
                file,
                *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                (&raw mut r).cast::<u8>(),
                (&raw mut c).cast::<u8>(),
            );
        }
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            self::as_c_builder_write_error_2(
                this,
                (if !file.is_null() {
                    tmp.create(|dst| {
                        super::as_string::copy(dst, file.add(AS_C_SCRIPT_CODE_NAME));
                    })
                } else {
                    tmp_2.create(|dst| {
                        super::as_string::from_c(dst, c_text(c""));
                    })
                }),
                message,
                r,
                c,
            );
        }
    }
}

// asCBuilder::WriteError
#[unsafe(export_name = "_ZN10asCBuilder10WriteErrorERK9asCStringS2_ii")]
pub(crate) unsafe extern "C" fn as_c_builder_write_error_2(
    this: Ptr,
    mut scriptname: Ptr,
    mut message: Ptr,
    mut r: i32,
    mut c: i32,
) {
    unsafe {
        {
            let place = this.add(AS_C_BUILDER_NUM_ERRORS);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        if (!(*this.add(AS_C_BUILDER_SILENT).cast::<bool>())) {
            super::dispatch::c_script_engine_write_message(
                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                super::as_string::address_const(scriptname),
                r,
                c,
                AS_MSGTYPE_ERROR,
                super::as_string::address_const(message),
            );
        }
    }
}

// asCBuilder::WriteWarning
#[unsafe(export_name = "_ZN10asCBuilder12WriteWarningERK9asCStringS2_ii")]
pub(crate) unsafe extern "C" fn as_c_builder_write_warning(
    this: Ptr,
    mut scriptname: Ptr,
    mut message: Ptr,
    mut r: i32,
    mut c: i32,
) {
    unsafe {
        if (*(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
            .add(COMPILER_WARNINGS))
        .cast::<i32>()
            != 0i32)
        {
            {
                let place = this.add(AS_C_BUILDER_NUM_WARNINGS);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
            if (!(*this.add(AS_C_BUILDER_SILENT).cast::<bool>())) {
                super::dispatch::c_script_engine_write_message(
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    super::as_string::address_const(scriptname),
                    r,
                    c,
                    AS_MSGTYPE_WARNING,
                    super::as_string::address_const(message),
                );
            }
        }
    }
}

// asCBuilder::WriteWarning
#[unsafe(export_name = "_ZN10asCBuilder12WriteWarningERK9asCStringP13asCScriptCodeP13asCScriptNode")]
pub(crate) unsafe extern "C" fn as_c_builder_write_warning_2(
    this: Ptr,
    mut message: Ptr,
    mut file: Ptr,
    mut node: Ptr,
) {
    unsafe {
        let mut r: i32 = 0i32;
        let mut c: i32 = 0i32;
        if (!node.is_null() && !file.is_null()) {
            super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
                file,
                *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                (&raw mut r).cast::<u8>(),
                (&raw mut c).cast::<u8>(),
            );
        }
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            self::as_c_builder_write_warning(
                this,
                (if !file.is_null() {
                    tmp.create(|dst| {
                        super::as_string::copy(dst, file.add(AS_C_SCRIPT_CODE_NAME));
                    })
                } else {
                    tmp_2.create(|dst| {
                        super::as_string::from_c(dst, c_text(c""));
                    })
                }),
                message,
                r,
                c,
            );
        }
    }
}

// asCBuilder::GetScopeFromNode

// TODO: child funcdef: Should try to eliminate this function. GetNameSpaceFromNode is more complete
#[unsafe(export_name = "_ZN10asCBuilder16GetScopeFromNodeEP13asCScriptNodeP13asCScriptCodePS1_")]
pub(crate) unsafe extern "C" fn as_c_builder_get_scope_from_node(
    output: Ptr,
    this: Ptr,
    mut node: Ptr,
    mut script: Ptr,
    mut next: Ptr,
) -> Ptr {
    unsafe {
        if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32) != (SN_SCOPE as i32)) {
            if (!next.is_null()) {
                *next.cast::<Ptr>() = node;
            }
            super::as_string::from_c(output, c_text(c""));
            return output;
        }
        let mut scope_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let scope = scope_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut sn: Ptr = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        if ((*sn.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)) {
            super::as_string::assign_c(scope, c_text(c"::"));
            sn = *sn.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        // TODO: child funcdef: A scope can have a template type as the innermost
        while ((!sn.is_null() && !(*sn.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null())
            && ((*((*sn.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_TOKEN_TYPE))
                .cast::<u32>() as i32)
                == (TT_SCOPE as i32)))
        {
            let mut tmp_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let tmp = tmp_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::assign(
                tmp,
                array_element::<1>(
                    *script.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                    *sn.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                ),
                *sn.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
            );
            if (super::as_string::ne_c(scope, c_text(c""))
                && super::as_string::ne_c(scope, c_text(c"::")))
            {
                super::as_string::append_c(scope, c_text(c"::"));
            }
            super::as_string::append_string(scope, tmp);
            sn = *((*sn.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
                .cast::<Ptr>();
        }
        if (!next.is_null()) {
            *next.cast::<Ptr>() = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        super::as_string::take(output, scope);
        output
    }
}

// asCBuilder::GetNameSpaceFromNode
#[unsafe(export_name = "_ZN10asCBuilder20GetNameSpaceFromNodeEP13asCScriptNodeP13asCScriptCodeP12asSNameSpacePS1_PP13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_builder_get_name_space_from_node(
    this: Ptr,
    mut node: Ptr,
    mut script: Ptr,
    mut implicit_ns: Ptr,
    mut next: Ptr,
    mut obj_type: Ptr,
) -> Ptr {
    unsafe {
        if (!obj_type.is_null()) {
            *obj_type.cast::<Ptr>() = null_mut::<u8>();
        }
        // If no scope has been informed, then return the implicit namespace
        if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32) != (SN_SCOPE as i32)) {
            if (!next.is_null()) {
                *next.cast::<Ptr>() = node;
            }
            return (if !implicit_ns.is_null() {
                implicit_ns
            } else {
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                    (0i32 as u32),
                ))
                .cast::<Ptr>()
            });
        }
        if (!next.is_null()) {
            *next.cast::<Ptr>() = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        let mut scope_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let scope = scope_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut sn: Ptr = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        if (!sn.is_null()
            && ((*sn.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_SCOPE as i32)))
        {
            super::as_string::assign_c(scope, c_text(c"::"));
            sn = *sn.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        while (!sn.is_null()) {
            if ((*((*sn.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_TOKEN_TYPE))
                .cast::<u32>() as i32)
                == (TT_SCOPE as i32))
            {
                let mut tmp_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let tmp = tmp_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::assign(
                    tmp,
                    array_element::<1>(
                        *script.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                        *sn.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                    ),
                    *sn.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                );
                if (super::as_string::ne_c(scope, c_text(c""))
                    && super::as_string::ne_c(scope, c_text(c"::")))
                {
                    super::as_string::append_c(scope, c_text(c"::"));
                }
                super::as_string::append_string(scope, tmp);
                sn = *((*sn.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
                    .cast::<Ptr>();
            } else {
                let mut ns: Ptr = implicit_ns;
                if (super::as_string::ne_c(scope, c_text(c""))) {
                    ns = super::as_scriptengine::as_c_script_engine_find_name_space(
                        *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                        super::as_string::address(scope),
                    );
                }
                let mut template_name_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let template_name = template_name_storage.create(|dst| {
                    super::as_string::from_bytes(
                        dst,
                        array_element::<1>(
                            *script.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                            *sn.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                        ),
                        *sn.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
                    );
                });
                let mut template_type: Ptr = self::as_c_builder_get_object_type(
                    this,
                    super::as_string::address(template_name),
                    ns,
                );
                if (template_type.is_null()
                    || ((*template_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE)
                        == (0i32 as u32)))
                {
                    // TODO: child funcdef: Report error
                    return ns;
                }
                if (!obj_type.is_null()) {
                    *obj_type.cast::<Ptr>() = self::as_c_builder_get_template_instance_from_node(
                        this,
                        sn,
                        script,
                        template_type,
                        implicit_ns,
                        null_mut::<u8>(),
                        NULL,
                    );
                }
                // Return no namespace, since this is an object type
                return null_mut::<u8>();
            }
        }
        let mut ti: Ptr = null_mut::<u8>();
        let mut ns_2: Ptr = self::as_c_builder_get_name_space_by_string(
            this,
            scope,
            (if !implicit_ns.is_null() {
                implicit_ns
            } else {
                *(array::Array::<Ptr>::at(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                    (0i32 as u32),
                ))
                .cast::<Ptr>()
            }),
            node,
            script,
            (&raw mut ti).cast::<u8>(),
            true,
        );
        if (!ti.is_null() && !obj_type.is_null()) {
            *obj_type.cast::<Ptr>() = super::as_typeinfo::cast_to_object_type(ti);
        }
        ns_2
    }
}

// asCBuilder::GetNameSpaceByString
#[unsafe(export_name = "_ZN10asCBuilder20GetNameSpaceByStringERK9asCStringP12asSNameSpaceP13asCScriptNodeP13asCScriptCodePP11asCTypeInfob")]
pub(crate) unsafe extern "C" fn as_c_builder_get_name_space_by_string(
    this: Ptr,
    mut ns_name: Ptr,
    mut implicit_ns: Ptr,
    mut err_node: Ptr,
    mut script: Ptr,
    mut scope_type: Ptr,
    mut is_required: bool,
) -> Ptr {
    unsafe {
        if (!scope_type.is_null()) {
            *scope_type.cast::<Ptr>() = null_mut::<u8>();
        }
        let mut ns: Ptr = implicit_ns;
        if (super::as_string::eq_c(ns_name, c_text(c"::"))) {
            ns = *(array::Array::<Ptr>::at(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                (0i32 as u32),
            ))
            .cast::<Ptr>();
        } else {
            if (super::as_string::ne_c(ns_name, c_text(c""))) {
                ns = super::as_scriptengine::as_c_script_engine_find_name_space(
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    super::as_string::address_const(ns_name),
                );
                if (ns.is_null() && !scope_type.is_null()) {
                    let mut type_name_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let type_name = type_name_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    let mut search_ns_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let search_ns = search_ns_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    // Split the scope with at the inner most ::
                    let mut pos: i32 = super::as_string::find_last_match(ns_name, c_text(c"::"));
                    let mut recursive: bool = false;
                    if (pos >= 0i32) {
                        // Fully qualified namespace
                        {
                            let mut tmp =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            super::as_string::assign_move(
                                type_name,
                                tmp.create(|dst| {
                                    super::as_string::suffix(
                                        dst,
                                        ns_name,
                                        (pos.wrapping_add(2i32) as u64),
                                    );
                                }),
                            );
                        }
                        {
                            let mut tmp_2 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            super::as_string::assign_move(
                                search_ns,
                                tmp_2.create(|dst| {
                                    super::as_string::slice(
                                        dst,
                                        ns_name,
                                        (0i32 as u64),
                                        (pos as u64),
                                    );
                                }),
                            );
                        }
                    } else {
                        // Partially qualified, use the implicit namespace and then search recursively for the type
                        super::as_string::assign_copy(type_name, ns_name);
                        super::as_string::assign_copy(
                            search_ns,
                            implicit_ns.add(AS_S_NAME_SPACE_NAME),
                        );
                        recursive = true;
                    }
                    let mut ns_tmp: Ptr = (if super::as_string::eq_c(search_ns, c_text(c"::")) {
                        *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                            (0i32 as u32),
                        ))
                        .cast::<Ptr>()
                    } else {
                        super::as_scriptengine::as_c_script_engine_find_name_space(
                            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            super::as_string::address(search_ns),
                        )
                    });
                    let mut ti: Ptr = null_mut::<u8>();
                    while (ti.is_null() && !ns_tmp.is_null()) {
                        // Check if the typeName is an existing type in the namespace
                        ti = self::as_c_builder_get_type(
                            this,
                            super::as_string::address(type_name),
                            ns_tmp,
                            null_mut::<u8>(),
                        );
                        if (!ti.is_null()) {
                            // The informed scope is not a namespace, but it does match a type
                            *scope_type.cast::<Ptr>() = ti;
                            return null_mut::<u8>();
                        }
                        ns_tmp = (if recursive {
                            super::as_scriptengine::as_c_script_engine_get_parent_name_space(
                                *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                                ns_tmp,
                            )
                        } else {
                            null_mut::<u8>()
                        });
                    }
                }
                if (ns.is_null() && is_required) {
                    let mut msg_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let msg = msg_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    super::as_string::format_name(
                        msg,
                        c_text(c"Namespace '%s' doesn't exist."),
                        super::as_string::address_const(ns_name),
                    );
                    self::as_c_builder_write_error(this, msg, script, err_node);
                }
            }
        }
        ns
    }
}

// asCBuilder::CreateDataTypeFromNode
#[unsafe(export_name = "_ZN10asCBuilder22CreateDataTypeFromNodeEP13asCScriptNodeP13asCScriptCodeP12asSNameSpacebP13asCObjectTypebPb")]
pub(crate) unsafe extern "C" fn as_c_builder_create_data_type_from_node(
    output: Ptr,
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut implicit_namespace: Ptr,
    mut accept_handle_for_scope: bool,
    mut current_type: Ptr,
    mut report_error: bool,
    mut is_valid: Ptr,
) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut n: Ptr = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        if (!is_valid.is_null()) {
            *is_valid.cast::<bool>() = true;
        }
        // If the informed node is an identifier or scope, then the
        // datatype should be identified directly from that
        if ((*node.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() as i32) != (SN_DATA_TYPE as i32)) {
            n = node;
        }
        let mut is_const: bool = false;
        let mut is_implicit_handle: bool = false;
        if ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_CONST as i32)) {
            is_const = true;
            n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        // Determine namespace (or parent type) to search for the data type in
        let mut parent_type: Ptr = null_mut::<u8>();
        let mut ns: Ptr = self::as_c_builder_get_name_space_from_node(
            this,
            n,
            file,
            implicit_namespace,
            (&raw mut n).cast::<u8>(),
            (&raw mut parent_type).cast::<u8>(),
        );
        if (ns.is_null() && parent_type.is_null()) {
            // The namespace and parent type doesn't exist. Return a dummy type instead.
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                super::as_datatype::as_c_data_type_assign(
                    dt,
                    tmp.create(|dst| {
                        super::as_datatype::primitive(dst, TT_INT, false);
                    }),
                );
            }
            if (!is_valid.is_null()) {
                *is_valid.cast::<bool>() = false;
            }
            super::as_datatype::init_from(output, dt);
            return output;
        }
        if ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_IDENTIFIER as i32)) {
            let mut found: bool = false;
            let mut str_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value = str_value_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::assign(
                str_value,
                array_element::<1>(
                    *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                    *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                ),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
            );
            // Recursively search parent namespaces for matching type
            let mut orig_ns: Ptr = ns;
            let mut orig_parent_type: Ptr = parent_type;
            while ((!ns.is_null() || !parent_type.is_null()) && !found) {
                let mut ti: Ptr = null_mut::<u8>();
                if (!current_type.is_null()) {
                    // If this is for a template type, then we must first determine if the
                    // identifier matches any of the template subtypes
                    if ((*current_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE)
                        != 0u32)
                    {
                        {
                            let mut subtype_index: u32 = (0i32 as u32);
                            'cycle_2: while (subtype_index
                                < array::get_length(
                                    current_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                ))
                            {
                                {
                                    let mut type_value: Ptr = super::as_datatype::info(
                                        array::Array::<array::DataType>::at(
                                            current_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                            subtype_index,
                                        ),
                                    );
                                    if (!type_value.is_null()
                                        && super::as_string::eq(
                                            str_value,
                                            type_value.add(AS_C_TYPE_INFO_NAME),
                                        ))
                                    {
                                        ti = type_value;
                                        break 'cycle_2;
                                    }
                                }
                                subtype_index = subtype_index.wrapping_add(1u32);
                            }
                        }
                    }
                    if ti.is_null() {
                        // Check if the type is a child type of the current type
                        ti = self::as_c_builder_get_func_def(
                            this,
                            super::as_string::address(str_value),
                            null_mut::<u8>(),
                            current_type,
                        );
                        if (!ti.is_null()) {
                            {
                                let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(
                                    super::as_datatype::destroy
                                )));
                                super::as_datatype::as_c_data_type_assign(
                                    dt,
                                    tmp_2.create(|dst| {
                                        super::as_datatype::named(dst, ti, false);
                                    }),
                                );
                            }
                            found = true;
                        }
                    }
                }
                if ti.is_null() {
                    ti = self::as_c_builder_get_type(
                        this,
                        super::as_string::address(str_value),
                        ns,
                        parent_type,
                    );
                }
                if ((ti.is_null() && (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).is_null())
                    && !current_type.is_null())
                {
                    ti = self::as_c_builder_get_type_from_types_known_by_object(
                        this,
                        super::as_string::address(str_value),
                        current_type,
                    );
                }
                if (!ti.is_null() && !found) {
                    found = true;
                    if ((*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_IMPLICIT_HANDLE)
                        != 0u32)
                    {
                        is_implicit_handle = true;
                    }
                    // Make sure the module has access to the object type
                    if ((*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).is_null()
                        || ((*((*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_ACCESS_MASK))
                        .cast::<u32>()
                            & *ti.add(AS_C_TYPE_INFO_ACCESS_MASK).cast::<u32>())
                            != 0u32))
                    {
                        if (AS_OBJ_TYPEDEF
                            == (*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TYPEDEF))
                        {
                            // TODO: typedef: A typedef should be considered different from the original type (though with implicit conversions between the two)
                            // Create primitive data type based on object flags
                            super::as_datatype::as_c_data_type_assign(
                                dt,
                                super::as_typeinfo::cast_to_typedef_type(ti)
                                    .add(AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE),
                            );
                            super::as_datatype::as_c_data_type_make_read_only(dt, is_const);
                        } else {
                            if ((*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE)
                                != 0u32)
                            {
                                ti = self::as_c_builder_get_template_instance_from_node(
                                    this,
                                    n,
                                    file,
                                    super::as_typeinfo::cast_to_object_type(ti),
                                    implicit_namespace,
                                    current_type,
                                    (&raw mut n).cast::<u8>(),
                                );
                                if ti.is_null() {
                                    if (!is_valid.is_null()) {
                                        *is_valid.cast::<bool>() = false;
                                    }
                                    // Return a dummy
                                    super::as_datatype::primitive(output, TT_INT, false);
                                    return output;
                                }
                            } else {
                                if ((!n.is_null()
                                    && !(*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null())
                                    && ((*((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>())
                                        .add(AS_C_SCRIPT_NODE_NODE_TYPE))
                                    .cast::<u32>()
                                        as i32)
                                        == (SN_DATA_TYPE as i32)))
                                {
                                    if report_error {
                                        let mut msg_storage = std::pin::pin!(Storage::<24>::new(
                                            Some(as_string::destroy)
                                        ));
                                        let msg = msg_storage.create(|dst| {
                                            super::as_string::init(dst);
                                        });
                                        super::as_string::format_name(
                                            msg,
                                            c_text(c"Type '%s' is not a template type"),
                                            super::as_string::address(ti.add(AS_C_TYPE_INFO_NAME)),
                                        );
                                        self::as_c_builder_write_error(this, msg, file, n);
                                    }
                                    if (!is_valid.is_null()) {
                                        *is_valid.cast::<bool>() = false;
                                    }
                                }
                            }
                            // Create object data type
                            if (!ti.is_null()) {
                                {
                                    let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(
                                        super::as_datatype::destroy
                                    )));
                                    super::as_datatype::as_c_data_type_assign(
                                        dt,
                                        tmp_3.create(|dst| {
                                            super::as_datatype::named(dst, ti, is_const);
                                        }),
                                    );
                                }
                            } else {
                                {
                                    let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(
                                        super::as_datatype::destroy
                                    )));
                                    super::as_datatype::as_c_data_type_assign(
                                        dt,
                                        tmp_4.create(|dst| {
                                            super::as_datatype::primitive(dst, TT_INT, is_const);
                                        }),
                                    );
                                }
                            }
                        }
                    } else {
                        if report_error {
                            let mut msg_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let msg_2 = msg_2_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                msg_2,
                                c_text(c"Type '%s' is not available for this module"),
                                super::as_string::address(str_value),
                            );
                            self::as_c_builder_write_error(this, msg_2, file, n);
                        }
                        super::as_datatype::set_token(dt, TT_INT);
                        if (!is_valid.is_null()) {
                            *is_valid.cast::<bool>() = false;
                        }
                    }
                }
                if (!found) {
                    // Try to find it in the parent namespace
                    if (!ns.is_null()) {
                        ns = super::as_scriptengine::as_c_script_engine_get_parent_name_space(
                            *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                            ns,
                        );
                    }
                    if (!parent_type.is_null()) {
                        parent_type = null_mut::<u8>();
                    }
                }
            }
            if (!found) {
                if report_error {
                    let mut msg_3_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let msg_3 = msg_3_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    if (!orig_ns.is_null()
                        && super::as_string::eq_c(orig_ns.add(AS_S_NAME_SPACE_NAME), c_text(c"")))
                    {
                        super::as_string::format_name(
                            msg_3,
                            c_text(c"Identifier '%s' is not a data type in global namespace"),
                            super::as_string::address(str_value),
                        );
                    } else {
                        if (!orig_ns.is_null()) {
                            super::as_string::format_names(
                                msg_3,
                                c_text(c"Identifier '%s' is not a data type in namespace '%s' or parent"),
                                super::as_string::address(str_value),
                                super::as_string::address(orig_ns.add(AS_S_NAME_SPACE_NAME)),
                            );
                        } else {
                            // TODO: child funcdef: Message should explain that the identifier is not a type of the parent type
                            let mut pt_storage = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            let pt = pt_storage.create(|dst| {
                                super::as_datatype::named(dst, orig_parent_type, false);
                            });
                            {
                                let mut tmp_5 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                super::as_string::format_names(
                                    msg_3,
                                    c_text(c"Identifier '%s' is not a data type in namespace '%s' or parent"),
                                    super::as_string::address(str_value),
                                    super::as_string::address(tmp_5.create(|dst| {
                                        super::as_datatype::format_full(dst, pt, *orig_parent_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(), false);
                                    })),
                                );
                            }
                        }
                    }
                    self::as_c_builder_write_error(this, msg_3, file, n);
                }
                {
                    let mut tmp_6 =
                        std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                    super::as_datatype::as_c_data_type_assign(
                        dt,
                        tmp_6.create(|dst| {
                            super::as_datatype::primitive(dst, TT_INT, is_const);
                        }),
                    );
                }
                if (!is_valid.is_null()) {
                    *is_valid.cast::<bool>() = false;
                }
                super::as_datatype::init_from(output, dt);
                return output;
            }
        } else {
            if ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_AUTO as i32)) {
                {
                    let mut tmp_7 =
                        std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                    super::as_datatype::as_c_data_type_assign(
                        dt,
                        tmp_7.create(|dst| {
                            super::as_datatype::automatic(dst, is_const);
                        }),
                    );
                }
            } else {
                // Create primitive data type
                {
                    let mut tmp_8 =
                        std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                    super::as_datatype::as_c_data_type_assign(
                        dt,
                        tmp_8.create(|dst| {
                            super::as_datatype::primitive(
                                dst,
                                *n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>(),
                                is_const,
                            );
                        }),
                    );
                }
            }
        }
        // Determine array dimensions and object handles
        n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        'cycle_3: while (!n.is_null()
            && (((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_OPEN_BRACKET as i32))
                || ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                    == (TT_HANDLE as i32))))
        {
            if ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_OPEN_BRACKET as i32))
            {
                // Make sure the sub type can be instantiated
                if (!super::as_datatype::as_c_data_type_can_be_instantiated(dt)) {
                    if report_error {
                        let mut str_value_2_storage =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        let str_value_2 = str_value_2_storage.create(|dst| {
                            super::as_string::init(dst);
                        });
                        if super::as_datatype::as_c_data_type_is_abstract_class(dt) {
                            {
                                let mut tmp_9 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                super::as_string::format_name(
                                    str_value_2,
                                    c_text(c"Abstract class '%s' cannot be instantiated"),
                                    super::as_string::address(tmp_9.create(|dst| {
                                        super::as_datatype::format_local(dst, dt, ns);
                                    })),
                                );
                            }
                        } else {
                            if super::as_datatype::as_c_data_type_is_interface(dt) {
                                {
                                    let mut tmp_10 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    super::as_string::format_name(
                                        str_value_2,
                                        c_text(c"Interface '%s' cannot be instantiated"),
                                        super::as_string::address(tmp_10.create(|dst| {
                                            super::as_datatype::format_local(dst, dt, ns);
                                        })),
                                    );
                                }
                            } else {
                                {
                                    let mut tmp_11 = std::pin::pin!(Storage::<24>::new(Some(
                                        as_string::destroy
                                    )));
                                    super::as_string::format_name(
                                        str_value_2,
                                        c_text(c"Data type can't be '%s'"),
                                        super::as_string::address(tmp_11.create(|dst| {
                                            super::as_datatype::format_local(dst, dt, ns);
                                        })),
                                    );
                                }
                            }
                        }
                        self::as_c_builder_write_error(this, str_value_2, file, n);
                    }
                    if (!is_valid.is_null()) {
                        *is_valid.cast::<bool>() = false;
                    }
                }
                // Make the type an array (or multidimensional array)
                if (super::as_datatype::as_c_data_type_make_array(
                    dt,
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                ) < 0i32)
                {
                    if report_error {
                        {
                            let mut tmp_12 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_builder_write_error(
                                this,
                                tmp_12.create(|dst| {
                                    super::as_string::from_c(dst, c_text(c"The application doesn't support the default array type."));
                                }),
                                file,
                                n,
                            );
                        }
                    }
                    if (!is_valid.is_null()) {
                        *is_valid.cast::<bool>() = false;
                    }
                    break 'cycle_3;
                }
            } else {
                // Make the type a handle
                if super::as_datatype::object_handle(dt) {
                    if report_error {
                        {
                            let mut tmp_13 =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_builder_write_error(
                                this,
                                tmp_13.create(|dst| {
                                    super::as_string::from_c(
                                        dst,
                                        c_text(c"Handle to handle is not allowed"),
                                    );
                                }),
                                file,
                                n,
                            );
                        }
                    }
                    if (!is_valid.is_null()) {
                        *is_valid.cast::<bool>() = false;
                    }
                    break 'cycle_3;
                } else {
                    if (super::as_datatype::as_c_data_type_make_handle(
                        dt,
                        true,
                        accept_handle_for_scope,
                    ) < 0i32)
                    {
                        if report_error {
                            {
                                let mut tmp_14 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                self::as_c_builder_write_error(
                                    this,
                                    tmp_14.create(|dst| {
                                        super::as_string::from_c(
                                            dst,
                                            c_text(c"Object handle is not supported for this type"),
                                        );
                                    }),
                                    file,
                                    n,
                                );
                            }
                        }
                        if (!is_valid.is_null()) {
                            *is_valid.cast::<bool>() = false;
                        }
                        break 'cycle_3;
                    }
                }
            }
            n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        if is_implicit_handle {
            // Make the type a handle
            if (super::as_datatype::as_c_data_type_make_handle(dt, true, accept_handle_for_scope)
                < 0i32)
            {
                if report_error {
                    {
                        let mut tmp_15 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_builder_write_error(
                            this,
                            tmp_15.create(|dst| {
                                super::as_string::from_c(
                                    dst,
                                    c_text(c"Object handle is not supported for this type"),
                                );
                            }),
                            file,
                            n,
                        );
                    }
                }
                if (!is_valid.is_null()) {
                    *is_valid.cast::<bool>() = false;
                }
            }
        }
        super::as_datatype::init_from(output, dt);
        output
    }
}

// asCBuilder::GetTemplateInstanceFromNode
#[unsafe(export_name = "_ZN10asCBuilder27GetTemplateInstanceFromNodeEP13asCScriptNodeP13asCScriptCodeP13asCObjectTypeP12asSNameSpaceS5_PS1_")]
pub(crate) unsafe extern "C" fn as_c_builder_get_template_instance_from_node(
    this: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut template_type: Ptr,
    mut implicit_namespace: Ptr,
    mut current_type: Ptr,
    mut next: Ptr,
) -> Ptr {
    unsafe {
        // Check if the subtype is a type or the template's subtype
        // if it is the template's subtype then this is the actual template type,
        // orderwise it is a template instance.
        // Only do this for application registered interface, as the
        // scripts cannot implement templates.
        let mut sub_types_storage = std::pin::pin!(Storage::<32>::new(Some(
            array::Array::<array::DataType>::destroy
        )));
        let sub_types = sub_types_storage.create(|dst| {
            array::init(dst);
        });
        let mut subtype_index: u32 = 0u32;
        let mut n: Ptr = node;
        while ((!n.is_null() && !(*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null())
            && ((*((*n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NODE_TYPE))
                .cast::<u32>() as i32)
                == (SN_DATA_TYPE as i32)))
        {
            n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            // When parsing function definitions for template registrations (currentType != 0) it is necessary
            // to pass in the current template type to the recursive call since it is this ones sub-template types
            // that should be allowed.
            let mut sub_type_storage =
                std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            let sub_type = sub_type_storage.create(|dst| {
                self::as_c_builder_create_data_type_from_node(
                    dst,
                    this,
                    n,
                    file,
                    implicit_namespace,
                    false,
                    (if !(*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).is_null() {
                        null_mut::<u8>()
                    } else {
                        (if !current_type.is_null() {
                            current_type
                        } else {
                            template_type
                        })
                    }),
                    true,
                    NULL,
                );
            });
            array::Array::<array::DataType>::push_last(sub_types, sub_type);
            if super::as_datatype::as_c_data_type_is_read_only(sub_type) {
                let mut msg_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let msg = msg_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_text(
                    msg,
                    c_text(c"Template subtype must not be read-only"),
                );
                self::as_c_builder_write_error(this, msg, file, n);
                // Return a dummy
                return null_mut::<u8>();
            }
        }
        if (!next.is_null()) {
            *next.cast::<Ptr>() = n;
        }
        if (array::get_length(sub_types)
            != array::get_length(template_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES)))
        {
            let mut msg_2_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let msg_2 = msg_2_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::format_name_number(
                msg_2,
                c_text(c"Template '%s' expects %d sub type(s)"),
                super::as_string::address(template_type.add(AS_C_TYPE_INFO_NAME)),
                (array::get_length(template_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES)) as i32),
            );
            self::as_c_builder_write_error(this, msg_2, file, node);
            // Return a dummy
            return null_mut::<u8>();
        }
        // Check if any of the given subtypes are different from the template's declared subtypes
        let mut is_different: bool = false;
        {
            subtype_index = (0i32 as u32);
            'cycle_2: while (subtype_index < array::get_length(sub_types)) {
                {
                    if (super::as_datatype::info(array::Array::<array::DataType>::at(
                        sub_types,
                        subtype_index,
                    )) != super::as_datatype::info(array::Array::<array::DataType>::at(
                        template_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                        subtype_index,
                    ))) {
                        is_different = true;
                        break 'cycle_2;
                    }
                }
                subtype_index = subtype_index.wrapping_add(1u32);
            }
        }
        if is_different {
            // This is a template instance
            // Need to find the correct object type
            let mut ot_instance: Ptr =
                super::as_scriptengine::as_c_script_engine_get_template_instance_type(
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    template_type,
                    sub_types,
                    *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                );
            if (!ot_instance.is_null()
                && (*ot_instance
                    .add(AS_C_TYPE_INFO_SCRIPT_SECTION_IDX)
                    .cast::<i32>()
                    < 0i32))
            {
                // If this is the first time the template instance is used, store where it was declared from
                *ot_instance
                    .add(AS_C_TYPE_INFO_SCRIPT_SECTION_IDX)
                    .cast::<i32>() =
                    super::as_scriptengine::as_c_script_engine_get_script_section_name_index(
                        *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                        super::as_string::address(file.add(AS_C_SCRIPT_CODE_NAME)),
                    );
                let mut row: i32 = 0i32;
                let mut column: i32 = 0i32;
                super::as_scriptcode::as_c_script_code_convert_pos_to_row_col(
                    file,
                    *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
                    (&raw mut row).cast::<u8>(),
                    (&raw mut column).cast::<u8>(),
                );
                *ot_instance.add(AS_C_TYPE_INFO_DECLARED_AT).cast::<i32>() =
                    ((row & 1048575i32) | column.wrapping_shl(20i32 as u32));
            }
            if ot_instance.is_null() {
                let mut sub_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let sub = sub_storage.create(|dst| {
                    super::as_datatype::format_local(
                        dst,
                        array::Array::<array::DataType>::at(sub_types, (0i32 as u32)),
                        *template_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                    );
                });
                {
                    let mut s: u32 = (1i32 as u32);
                    while (s < array::get_length(sub_types)) {
                        {
                            super::as_string::append_c(sub, c_text(c","));
                            {
                                let mut tmp =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                super::as_string::append_string(
                                    sub,
                                    tmp.create(|dst| {
                                        super::as_datatype::format_local(
                                            dst,
                                            array::Array::<array::DataType>::at(sub_types, s),
                                            *template_type
                                                .add(AS_C_TYPE_INFO_NAME_SPACE)
                                                .cast::<Ptr>(),
                                        );
                                    }),
                                );
                            }
                        }
                        s = s.wrapping_add(1u32);
                    }
                }
                let mut msg_3_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let msg_3 = msg_3_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_names(
                    msg_3,
                    c_text(c"Attempting to instantiate invalid template type '%s<%s>'"),
                    super::as_string::address(template_type.add(AS_C_TYPE_INFO_NAME)),
                    super::as_string::address(sub),
                );
                self::as_c_builder_write_error(this, msg_3, file, n);
            }
            return ot_instance;
        }
        template_type
    }
}

// asCBuilder::ModifyDataTypeFromNode
#[unsafe(export_name = "_ZN10asCBuilder22ModifyDataTypeFromNodeERK11asCDataTypeP13asCScriptNodeP13asCScriptCodeP16asETypeModifiersPb")]
unsafe extern "C" fn as_c_builder_modify_data_type_from_node(
    output: Ptr,
    this: Ptr,
    mut type_value: Ptr,
    mut node: Ptr,
    mut file: Ptr,
    mut in_out_flags: Ptr,
    mut auto_handle: Ptr,
) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init_from(dst, type_value);
        });
        if (!in_out_flags.is_null()) {
            *in_out_flags.cast::<u32>() = AS_TM_NONE;
        }
        // Is the argument sent by reference?
        let mut n: Ptr = *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        if (!n.is_null()
            && ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_AMP as i32)))
        {
            if ((super::as_datatype::token(dt) as i32) == (TT_VOID as i32)) {
                let mut msg_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let msg = msg_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                {
                    let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    super::as_string::format_name(
                        msg,
                        c_text(c"Type '%s' cannot be a reference"),
                        super::as_string::address(tmp.create(|dst| {
                            super::as_datatype::format_local(dst, type_value, null_mut::<u8>());
                        })),
                    );
                }
                self::as_c_builder_write_error(
                    this,
                    msg,
                    file,
                    *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>(),
                );
                super::as_datatype::init_from(output, dt);
                return output;
            }
            super::as_datatype::as_c_data_type_make_reference(dt, true);
            n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            if (!n.is_null()) {
                if (!in_out_flags.is_null()) {
                    if ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                        == (TT_IN as i32))
                    {
                        *in_out_flags.cast::<u32>() = AS_TM_INREF;
                    } else {
                        if ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                            == (TT_OUT as i32))
                        {
                            *in_out_flags.cast::<u32>() = AS_TM_OUTREF;
                        } else {
                            if ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                                == (TT_IN_OUT as i32))
                            {
                                *in_out_flags.cast::<u32>() = AS_TM_INOUTREF;
                            }
                        }
                    }
                }
                n = *n.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            } else {
                if (!in_out_flags.is_null()) {
                    *in_out_flags.cast::<u32>() = AS_TM_INOUTREF;
                }
            }
            if ((!(*(((*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>()).add(AS_C_SCRIPT_ENGINE_EP))
                .add(ALLOW_UNSAFE_REFERENCES))
            .cast::<bool>())
                && !in_out_flags.is_null())
                && ((*in_out_flags.cast::<u32>() as i32) == (AS_TM_INOUTREF as i32)))
            {
                // Verify that the base type support &inout parameter types
                if ((!super::as_datatype::as_c_data_type_is_object(dt)
                    || super::as_datatype::object_handle(dt))
                    || !(((*super::as_datatype::info(dt)
                        .add(AS_C_TYPE_INFO_FLAGS)
                        .cast::<u32>()
                        & AS_OBJ_NOCOUNT)
                        != 0u32)
                        || ((*(((super::as_typeinfo::cast_to_object_type(
                            super::as_datatype::info(dt),
                        ))
                        .add(AS_C_OBJECT_TYPE_BEH))
                        .add(AS_S_TYPE_BEHAVIOUR_ADDREF))
                        .cast::<i32>()
                            != 0i32)
                            && (*(((super::as_typeinfo::cast_to_object_type(
                                super::as_datatype::info(dt),
                            ))
                            .add(AS_C_OBJECT_TYPE_BEH))
                            .add(AS_S_TYPE_BEHAVIOUR_RELEASE))
                            .cast::<i32>()
                                != 0i32))))
                {
                    {
                        let mut tmp_2 =
                            std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                        self::as_c_builder_write_error(
                            this,
                            tmp_2.create(|dst| {
                                super::as_string::from_c(dst, c_text(c"Only object types that support object handles can use &inout. Use &in or &out instead"));
                            }),
                            file,
                            *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>(),
                        );
                    }
                }
            }
        }
        if (!auto_handle.is_null()) {
            *auto_handle.cast::<bool>() = false;
        }
        if (!n.is_null()
            && ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32) == (TT_PLUS as i32)))
        {
            // Autohandles are not supported for types with NOCOUNT
            // If the type is not a handle then there was an error with building the type, but
            // this error would already have been reported so no need to report another error here
            if (super::as_datatype::object_handle(dt)
                && ((*super::as_datatype::info(dt)
                    .add(AS_C_TYPE_INFO_FLAGS)
                    .cast::<u32>()
                    & AS_OBJ_NOCOUNT)
                    != 0u32))
            {
                {
                    let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    self::as_c_builder_write_error(
                        this,
                        tmp_3.create(|dst| {
                            super::as_string::from_c(dst, c_text(c"Autohandles cannot be used with types that have been registered with NOCOUNT"));
                        }),
                        file,
                        *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>(),
                    );
                }
            }
            if (!auto_handle.is_null()) {
                *auto_handle.cast::<bool>() = true;
            }
        }
        if (!n.is_null()
            && ((*n.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() as i32)
                == (TT_IDENTIFIER as i32)))
        {
            let mut str_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value = str_value_storage.create(|dst| {
                super::as_string::init(dst);
            });
            super::as_string::assign(
                str_value,
                array_element::<1>(
                    *file.add(AS_C_SCRIPT_CODE_CODE).cast::<Ptr>(),
                    *n.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() as isize,
                ),
                *n.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
            );
            if (super::as_string::eq_c(str_value, c_text(c"if_handle_then_const"))) {
                super::as_datatype::set_if_const(dt, true);
            } else {
                // TODO: Should give error if not currently parsing template registration
                let mut msg_2_storage =
                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                let msg_2 = msg_2_storage.create(|dst| {
                    super::as_string::init(dst);
                });
                super::as_string::format_name(
                    msg_2,
                    c_text(c"Unexpected token '%s'"),
                    super::as_string::address(str_value),
                );
                self::as_c_builder_write_error(
                    this,
                    msg_2,
                    file,
                    *node.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>(),
                );
            }
        }
        super::as_datatype::init_from(output, dt);
        output
    }
}

// asCBuilder::GetType
#[unsafe(export_name = "_ZN10asCBuilder7GetTypeEPKcP12asSNameSpaceP13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_builder_get_type(
    this: Ptr,
    mut type_value: Ptr,
    mut ns: Ptr,
    mut parent_type: Ptr,
) -> Ptr {
    unsafe {
        if (!ns.is_null()) {
            let mut ti: Ptr = {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                super::as_scriptengine::as_c_script_engine_get_registered_type(
                    *this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>(),
                    tmp.create(|dst| {
                        super::as_string::from_c(dst, type_value);
                    }),
                    ns,
                )
            };
            if (ti.is_null() && !(*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).is_null()) {
                ti = super::as_module::as_c_module_get_type(
                    *this.add(AS_C_BUILDER_MODULE).cast::<Ptr>(),
                    type_value,
                    ns,
                );
            }
            return ti;
        } else {
            // Recursively check base classes
            let mut curr_type: Ptr = parent_type;
            while (!curr_type.is_null()) {
                {
                    let mut n: u32 = (0i32 as u32);
                    while (n < array::get_length(curr_type.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS))) {
                        {
                            let mut func_def: Ptr = *(array::Array::<Ptr>::at(
                                curr_type.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                                n,
                            ))
                            .cast::<Ptr>();
                            if (!func_def.is_null()
                                && super::as_string::eq_c(
                                    func_def.add(AS_C_TYPE_INFO_NAME),
                                    type_value,
                                ))
                            {
                                return func_def;
                            }
                        }
                        n = n.wrapping_add(1u32);
                    }
                }
                curr_type = *curr_type.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>();
            }
        }
        null_mut::<u8>()
    }
}

// asCBuilder::GetObjectType
#[unsafe(export_name = "_ZN10asCBuilder13GetObjectTypeEPKcP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_get_object_type(
    this: Ptr,
    mut type_value: Ptr,
    mut ns: Ptr,
) -> Ptr {
    unsafe {
        super::as_typeinfo::cast_to_object_type(self::as_c_builder_get_type(
            this,
            type_value,
            ns,
            null_mut::<u8>(),
        ))
    }
}

// asCBuilder::DoesTypeExist

// This function will return true if there are any types in the engine or module
// with the given name. The namespace is ignored in this verification.
#[unsafe(export_name = "_ZN10asCBuilder13DoesTypeExistERK9asCString")]
pub(crate) unsafe extern "C" fn as_c_builder_does_type_exist(
    this: Ptr,
    mut type_value: Ptr,
) -> bool {
    unsafe {
        let mut n: u32 = 0u32;
        // This function is only used when parsing expressions for building bytecode
        // and this is only done after all types are known. For this reason the types
        // can be safely cached in a map for quick lookup. Once the builder is released
        // the cache will also be destroyed thus avoiding unnecessary memory consumption.
        if (!(*this.add(AS_C_BUILDER_HAS_CACHED_KNOWN_TYPES).cast::<bool>())) {
            // Only do this once
            *this.add(AS_C_BUILDER_HAS_CACHED_KNOWN_TYPES).cast::<bool>() = true;
            // Add registered types
            let mut cursor: Ptr = null_mut::<u8>();
            super::map::Map::<super::map::Qualified, Ptr>::first(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES),
                (&raw mut cursor).cast::<u8>(),
            );
            while (!cursor.is_null()) {
                if (!(super::map::Map::<super::map::Text, bool>::find(
                    this.add(AS_C_BUILDER_KNOWN_TYPES),
                    null_mut::<u8>(),
                    cursor
                        .add(AS_S_MAP_NODE_KEY)
                        .add(AS_S_NAME_SPACE_NAME_PAIR_NAME),
                ))) {
                    {
                        let mut tmp = std::pin::pin!(Storage::<1>::new(None));
                        super::map::Map::<super::map::Text, bool>::insert(
                            this.add(AS_C_BUILDER_KNOWN_TYPES),
                            cursor
                                .add(AS_S_MAP_NODE_KEY)
                                .add(AS_S_NAME_SPACE_NAME_PAIR_NAME),
                            tmp.put(true),
                        );
                    }
                }
                super::map::Map::<super::map::Qualified, Ptr>::next(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES),
                    (&raw mut cursor).cast::<u8>(),
                    cursor,
                );
            }
            if (!(*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).is_null()) {
                // Add script classes and interfaces
                {
                    n = (0i32 as u32);
                    while (n < array::get_length(
                        (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_CLASS_TYPES),
                    )) {
                        {
                            if (!(super::map::Map::<super::map::Text, bool>::find(
                                this.add(AS_C_BUILDER_KNOWN_TYPES),
                                null_mut::<u8>(),
                                (*(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_CLASS_TYPES),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_NAME),
                            ))) {
                                {
                                    let mut tmp_2 = std::pin::pin!(Storage::<1>::new(None));
                                    super::map::Map::<super::map::Text, bool>::insert(
                                        this.add(AS_C_BUILDER_KNOWN_TYPES),
                                        (*(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                                .add(AS_C_MODULE_CLASS_TYPES),
                                            n,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_TYPE_INFO_NAME),
                                        tmp_2.put(true),
                                    );
                                }
                            }
                        }
                        n = n.wrapping_add(1u32);
                    }
                }
                // Add script enums
                {
                    n = (0i32 as u32);
                    while (n < array::get_length(
                        (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_ENUM_TYPES),
                    )) {
                        {
                            if (!(super::map::Map::<super::map::Text, bool>::find(
                                this.add(AS_C_BUILDER_KNOWN_TYPES),
                                null_mut::<u8>(),
                                (*(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_ENUM_TYPES),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_NAME),
                            ))) {
                                {
                                    let mut tmp_3 = std::pin::pin!(Storage::<1>::new(None));
                                    super::map::Map::<super::map::Text, bool>::insert(
                                        this.add(AS_C_BUILDER_KNOWN_TYPES),
                                        (*(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                                .add(AS_C_MODULE_ENUM_TYPES),
                                            n,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_TYPE_INFO_NAME),
                                        tmp_3.put(true),
                                    );
                                }
                            }
                        }
                        n = n.wrapping_add(1u32);
                    }
                }
                // Add script typedefs
                {
                    n = (0i32 as u32);
                    while (n < array::get_length(
                        (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_TYPE_DEFS),
                    )) {
                        {
                            if (!(super::map::Map::<super::map::Text, bool>::find(
                                this.add(AS_C_BUILDER_KNOWN_TYPES),
                                null_mut::<u8>(),
                                (*(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_TYPE_DEFS),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_NAME),
                            ))) {
                                {
                                    let mut tmp_4 = std::pin::pin!(Storage::<1>::new(None));
                                    super::map::Map::<super::map::Text, bool>::insert(
                                        this.add(AS_C_BUILDER_KNOWN_TYPES),
                                        (*(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                                .add(AS_C_MODULE_TYPE_DEFS),
                                            n,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_TYPE_INFO_NAME),
                                        tmp_4.put(true),
                                    );
                                }
                            }
                        }
                        n = n.wrapping_add(1u32);
                    }
                }
                // Add script funcdefs
                {
                    n = (0i32 as u32);
                    while (n < array::get_length(
                        (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_FUNC_DEFS),
                    )) {
                        {
                            if (!(super::map::Map::<super::map::Text, bool>::find(
                                this.add(AS_C_BUILDER_KNOWN_TYPES),
                                null_mut::<u8>(),
                                (*(array::Array::<Ptr>::at(
                                    (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_FUNC_DEFS),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_NAME),
                            ))) {
                                {
                                    let mut tmp_5 = std::pin::pin!(Storage::<1>::new(None));
                                    super::map::Map::<super::map::Text, bool>::insert(
                                        this.add(AS_C_BUILDER_KNOWN_TYPES),
                                        (*(array::Array::<Ptr>::at(
                                            (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                                .add(AS_C_MODULE_FUNC_DEFS),
                                            n,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_TYPE_INFO_NAME),
                                        tmp_5.put(true),
                                    );
                                }
                            }
                        }
                        n = n.wrapping_add(1u32);
                    }
                }
            }
        }
        // Check if the type is known
        super::map::Map::<super::map::Text, bool>::find(
            this.add(AS_C_BUILDER_KNOWN_TYPES),
            null_mut::<u8>(),
            type_value,
        )
    }
}

// asCBuilder::GetTypeFromTypesKnownByObject
#[unsafe(export_name = "_ZN10asCBuilder29GetTypeFromTypesKnownByObjectEPKcP13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_builder_get_type_from_types_known_by_object(
    this: Ptr,
    mut type_value: Ptr,
    mut current_type: Ptr,
) -> Ptr {
    unsafe {
        if (super::as_string::eq_c(current_type.add(AS_C_TYPE_INFO_NAME), type_value)) {
            return current_type;
        }
        let mut n: u32 = 0u32;
        let mut found: Ptr = null_mut::<u8>();
        {
            n = (0i32 as u32);
            while (found.is_null()
                && (n < array::get_length(current_type.add(AS_C_OBJECT_TYPE_PROPERTIES))))
            {
                {
                    if (!(super::as_datatype::info(
                        (*(array::Array::<Ptr>::at(
                            current_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_OBJECT_PROPERTY_TYPE),
                    ))
                    .is_null()
                        && super::as_string::eq_c(
                            (super::as_datatype::info(
                                (*(array::Array::<Ptr>::at(
                                    current_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_OBJECT_PROPERTY_TYPE),
                            ))
                            .add(AS_C_TYPE_INFO_NAME),
                            type_value,
                        ))
                    {
                        found = super::as_datatype::info(
                            (*(array::Array::<Ptr>::at(
                                current_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                                n,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_OBJECT_PROPERTY_TYPE),
                        );
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        {
            n = (0i32 as u32);
            while (found.is_null()
                && (n < array::get_length(current_type.add(AS_C_OBJECT_TYPE_METHODS))))
            {
                {
                    let mut func: Ptr = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*(array::Array::<i32>::at(current_type.add(AS_C_OBJECT_TYPE_METHODS), n))
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>();
                    if (!(super::as_datatype::info(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE)))
                        .is_null()
                        && super::as_string::eq_c(
                            (super::as_datatype::info(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE)))
                                .add(AS_C_TYPE_INFO_NAME),
                            type_value,
                        ))
                    {
                        found =
                            super::as_datatype::info(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE));
                    }
                    {
                        let mut f: u32 = (0i32 as u32);
                        while (found.is_null()
                            && (f < array::get_length(
                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            )))
                        {
                            {
                                if (!(super::as_datatype::info(
                                    array::Array::<array::DataType>::at(
                                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        f,
                                    ),
                                ))
                                .is_null()
                                    && super::as_string::eq_c(
                                        (super::as_datatype::info(
                                            array::Array::<array::DataType>::at(
                                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                f,
                                            ),
                                        ))
                                        .add(AS_C_TYPE_INFO_NAME),
                                        type_value,
                                    ))
                                {
                                    found = super::as_datatype::info(
                                        array::Array::<array::DataType>::at(
                                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                            f,
                                        ),
                                    );
                                }
                            }
                            f = f.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        if (!found.is_null()) {
            // In case we find a template instance it mustn't be returned
            // because it is not known if the subtype is really matching
            if ((*found.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE) != 0u32) {
                return null_mut::<u8>();
            }
        }
        found
    }
}

// asCBuilder::GetFuncDef
#[unsafe(export_name = "_ZN10asCBuilder10GetFuncDefEPKcP12asSNameSpaceP13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_builder_get_func_def(
    this: Ptr,
    mut type_value: Ptr,
    mut ns: Ptr,
    mut parent_type: Ptr,
) -> Ptr {
    unsafe {
        if (!ns.is_null()) {
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(
                    (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                        .add(AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS),
                )) {
                    {
                        let mut func_def: Ptr = *(array::Array::<Ptr>::at(
                            (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                                .add(AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS),
                            n,
                        ))
                        .cast::<Ptr>();
                        // TODO: access: Only return the definitions that the module has access to
                        if ((!func_def.is_null()
                            && (*func_def.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() == ns))
                            && super::as_string::eq_c(
                                func_def.add(AS_C_TYPE_INFO_NAME),
                                type_value,
                            ))
                        {
                            return func_def;
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
            if (!(*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).is_null()) {
                {
                    let mut n_2: u32 = (0i32 as u32);
                    while (n_2
                        < array::get_length(
                            (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_FUNC_DEFS),
                        ))
                    {
                        {
                            let mut func_def_2: Ptr = *(array::Array::<Ptr>::at(
                                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                                    .add(AS_C_MODULE_FUNC_DEFS),
                                n_2,
                            ))
                            .cast::<Ptr>();
                            if ((!func_def_2.is_null()
                                && (*func_def_2.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()
                                    == ns))
                                && super::as_string::eq_c(
                                    func_def_2.add(AS_C_TYPE_INFO_NAME),
                                    type_value,
                                ))
                            {
                                return func_def_2;
                            }
                        }
                        n_2 = n_2.wrapping_add(1u32);
                    }
                }
            }
        } else {
            // Recursively check base classes
            let mut curr_type: Ptr = parent_type;
            while (!curr_type.is_null()) {
                {
                    let mut n_3: u32 = (0i32 as u32);
                    while (n_3 < array::get_length(curr_type.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS)))
                    {
                        {
                            let mut func_def_3: Ptr = *(array::Array::<Ptr>::at(
                                curr_type.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                                n_3,
                            ))
                            .cast::<Ptr>();
                            if (!func_def_3.is_null()
                                && super::as_string::eq_c(
                                    func_def_3.add(AS_C_TYPE_INFO_NAME),
                                    type_value,
                                ))
                            {
                                return func_def_3;
                            }
                        }
                        n_3 = n_3.wrapping_add(1u32);
                    }
                }
                curr_type = *curr_type.add(AS_C_OBJECT_TYPE_DERIVED_FROM).cast::<Ptr>();
            }
        }
        null_mut::<u8>()
    }
}

// asCBuilder::GetEnumValueFromType
#[unsafe(export_name = "_ZN10asCBuilder20GetEnumValueFromTypeEP11asCEnumTypePKcR11asCDataTypeRj")]
pub(crate) unsafe extern "C" fn as_c_builder_get_enum_value_from_type(
    this: Ptr,
    mut type_value: Ptr,
    mut name: Ptr,
    mut out_dt: Ptr,
    mut out_value: Ptr,
) -> i32 {
    unsafe {
        if (type_value.is_null()
            || !((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_ENUM) != 0u32))
        {
            return 0i32;
        }
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(type_value.add(AS_C_ENUM_TYPE_ENUM_VALUES))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(type_value.add(AS_C_ENUM_TYPE_ENUM_VALUES), n))
                            .cast::<Ptr>())
                        .add(AS_S_ENUM_VALUE_NAME),
                        name,
                    )) {
                        {
                            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            super::as_datatype::as_c_data_type_assign(
                                out_dt,
                                tmp.create(|dst| {
                                    super::as_datatype::named(dst, type_value, true);
                                }),
                            );
                        }
                        *out_value.cast::<u32>() = (*((*(array::Array::<Ptr>::at(
                            type_value.add(AS_C_ENUM_TYPE_ENUM_VALUES),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(AS_S_ENUM_VALUE_VALUE))
                        .cast::<i32>() as u32);
                        return 1i32;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        0i32
    }
}

// asCBuilder::GetEnumValue
#[unsafe(export_name = "_ZN10asCBuilder12GetEnumValueEPKcR11asCDataTypeRjP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_builder_get_enum_value(
    this: Ptr,
    mut name: Ptr,
    mut out_dt: Ptr,
    mut out_value: Ptr,
    mut ns: Ptr,
) -> i32 {
    unsafe {
        let mut found: bool = false;
        // Search all available enum types
        let mut t: u32 = 0u32;
        {
            t = (0i32 as u32);
            while (t < array::get_length(
                (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                    .add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS),
            )) {
                'body_1: {
                    let mut et: Ptr = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_ENGINE).cast::<Ptr>())
                            .add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS),
                        t,
                    ))
                    .cast::<Ptr>();
                    if (ns != *et.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()) {
                        break 'body_1;
                    }
                    // Don't bother with types the module doesn't have access to
                    if ((*et.add(AS_C_TYPE_INFO_ACCESS_MASK).cast::<u32>()
                        & *((*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>())
                            .add(AS_C_MODULE_ACCESS_MASK))
                        .cast::<u32>())
                        == (0i32 as u32))
                    {
                        break 'body_1;
                    }
                    if (self::as_c_builder_get_enum_value_from_type(
                        this, et, name, out_dt, out_value,
                    ) != 0i32)
                    {
                        if (!found) {
                            found = true;
                        } else {
                            // Found more than one value in different enum types
                            return 2i32;
                        }
                    }
                }
                t = t.wrapping_add(1u32);
            }
        }
        {
            t = (0i32 as u32);
            while (t < array::get_length(
                (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_ENUM_TYPES),
            )) {
                'body_2: {
                    let mut et_2: Ptr = *(array::Array::<Ptr>::at(
                        (*this.add(AS_C_BUILDER_MODULE).cast::<Ptr>()).add(AS_C_MODULE_ENUM_TYPES),
                        t,
                    ))
                    .cast::<Ptr>();
                    if (ns != *et_2.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()) {
                        break 'body_2;
                    }
                    if (self::as_c_builder_get_enum_value_from_type(
                        this, et_2, name, out_dt, out_value,
                    ) != 0i32)
                    {
                        if (!found) {
                            found = true;
                        } else {
                            // Found more than one value in different enum types
                            return 2i32;
                        }
                    }
                }
                t = t.wrapping_add(1u32);
            }
        }
        if found {
            return 1i32;
        }
        // Didn't find any value
        0i32
    }
}

// asCBuilder member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN10asCBuilderC1EP15asCScriptEngineP9asCModule")]
pub(super) unsafe extern "C" fn construct_as_c_builder(this: Ptr, engine: Ptr, module: Ptr) {
    unsafe {
        super::array::init(this.add(32));
        super::array::init(this.add(64));
        super::symbols::init(this.add(96));
        super::array::init(this.add(248));
        super::array::init(this.add(280));
        super::array::init(this.add(312));
        super::array::init(this.add(344));
        super::array::init(this.add(376));
        super::map::Map::<super::map::Text, bool>::init(this.add(416));
        initialize_as_c_builder_as_c_builder(this, engine, module);
    }
}
#[unsafe(export_name = "_ZN10asCBuilderC2EP15asCScriptEngineP9asCModule")]
unsafe extern "C" fn base_construct_as_c_builder(this: Ptr, engine: Ptr, module: Ptr) {
    unsafe { construct_as_c_builder(this, engine, module) }
}

// asCBuilder member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN10asCBuilderD1Ev")]
pub(super) unsafe extern "C" fn dispose_as_c_builder(this: Ptr) {
    unsafe {
        destroy_as_c_builder_as_c_builder(this);
        super::map::Map::<super::map::Text, bool>::dispose(this.add(416));
        super::array::Array::<Ptr>::destroy(this.add(376));
        super::array::Array::<Ptr>::destroy(this.add(344));
        super::array::Array::<Ptr>::destroy(this.add(312));
        super::array::Array::<Ptr>::destroy(this.add(280));
        super::array::Array::<Ptr>::destroy(this.add(248));
        super::symbols::dispose(this.add(96));
        super::array::Array::<Ptr>::destroy(this.add(64));
        super::array::Array::<Ptr>::destroy(this.add(32));
    }
}
#[unsafe(export_name = "_ZN10asCBuilderD2Ev")]
unsafe extern "C" fn base_dispose_as_c_builder(this: Ptr) {
    unsafe { dispose_as_c_builder(this) }
}

// The public signature takes the 32-bit flags by value. Internal callers
// also work on their own copies, including the extra traits inferred during parsing.
#[unsafe(export_name = "_ZN10asCBuilder22RegisterScriptFunctionEP13asCScriptNodeP13asCScriptCodeP13asCObjectTypebbP12asSNameSpacebbR9asCStringR11asCDataTypeR8asCArrayIS8_ERSC_ISA_ERSC_I16asETypeModifiersERSC_IPS8_E17asSFunctionTraits")]
unsafe extern "C" fn register_with_flags(
    this: Ptr,
    node: Ptr,
    file: Ptr,
    obj_type: Ptr,
    is_interface: bool,
    is_global_function: bool,
    ns: Ptr,
    is_existing_shared: bool,
    is_mixin: bool,
    name: Ptr,
    return_type: Ptr,
    parameter_names: Ptr,
    parameter_types: Ptr,
    in_out_flags: Ptr,
    default_args: Ptr,
    mut func_traits: u32,
) -> i32 {
    unsafe {
        as_c_builder_register_script_function(
            this,
            node,
            file,
            obj_type,
            is_interface,
            is_global_function,
            ns,
            is_existing_shared,
            is_mixin,
            name,
            return_type,
            parameter_names,
            parameter_types,
            in_out_flags,
            default_args,
            (&raw mut func_traits).cast(),
        )
    }
}
