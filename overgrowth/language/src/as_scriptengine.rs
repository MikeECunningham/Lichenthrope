//! Altered Rust implementation of AngelScript 2.32 as_scriptengine.cpp.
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
#[path = "scriptengine/instances.rs"]
pub(super) mod instances;
#[path = "scriptengine/lifetime.rs"]
pub(super) mod lifetime;
const AS_C_SCRIPT_ENGINE_EP: usize = 5592;
const ALLOW_UNSAFE_REFERENCES: usize = 0;
const OPTIMIZE_BYTE_CODE: usize = 1;
const COPY_SCRIPT_SECTIONS: usize = 2;
const MAXIMUM_CONTEXT_STACK_SIZE: usize = 4;
const AS_C_SCRIPT_ENGINE_INITIAL_CONTEXT_STACK_SIZE: usize = 120;
const USE_CHARACTER_LITERALS: usize = 8;
const ALLOW_MULTILINE_STRINGS: usize = 9;
const ALLOW_IMPLICIT_HANDLE_TYPES: usize = 10;
const BUILD_WITHOUT_LINE_CUES: usize = 11;
const INIT_GLOBAL_VARS_AFTER_BUILD: usize = 12;
const REQUIRE_ENUM_SCOPE: usize = 13;
const SCANNER: usize = 16;
const INCLUDE_JIT_INSTRUCTIONS: usize = 20;
const STRING_ENCODING: usize = 24;
const PROPERTY_ACCESSOR_MODE: usize = 28;
const EXPAND_DEFAULT_ARRAY_TO_TEMPLATE: usize = 32;
const AUTO_GARBAGE_COLLECT: usize = 33;
const DISALLOW_GLOBAL_VARS: usize = 34;
const ALWAYS_IMPL_DEFAULT_CONSTRUCT: usize = 35;
const COMPILER_WARNINGS: usize = 36;
const DISALLOW_VALUE_ASSIGN_FOR_REF_TYPE: usize = 40;
const ALTER_SYNTAX_NAMED_ARGS: usize = 44;
const DISABLE_INTEGER_DIVISION: usize = 48;
const DISALLOW_EMPTY_LIST_ELEMENTS: usize = 49;
const PRIVATE_PROP_AS_PROTECTED: usize = 50;
const ALLOW_UNICODE_IDENTIFIERS: usize = 51;
const HEREDOC_TRIM_MODE: usize = 52;
const MAX_NESTED_CALLS: usize = 56;
const AS_C_SCRIPT_ENGINE_SHUTTING_DOWN: usize = 5652;
const AS_C_SCRIPT_ENGINE_IN_DESTRUCTOR: usize = 5653;
const AS_C_SCRIPT_ENGINE_GC: usize = 4432;
const AS_C_GARBAGE_COLLECTOR_ENGINE: usize = 0;
const AS_C_SCRIPT_ENGINE_TOK: usize = 2184;
const AS_C_TOKENIZER_ENGINE: usize = 0;
const AS_C_SCRIPT_ENGINE_REF_COUNT: usize = 2088;
const AS_C_SCRIPT_ENGINE_STRING_FACTORY: usize = 1576;
const AS_C_SCRIPT_ENGINE_CONFIG_FAILED: usize = 1608;
const AS_C_SCRIPT_ENGINE_IS_PREPARED: usize = 8;
const AS_C_SCRIPT_ENGINE_IS_BUILDING: usize = 2136;
const AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES: usize = 2176;
const AS_C_SCRIPT_ENGINE_LAST_MODULE: usize = 2128;
const AS_C_SCRIPT_ENGINE_TYPE_ID_SEQ_NBR: usize = 4368;
const AS_C_SCRIPT_ENGINE_DEFAULT_GROUP: usize = 4792;
const AS_C_SCRIPT_ENGINE_CURRENT_GROUP: usize = 5016;
const AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK: usize = 5024;
const AS_C_SCRIPT_ENGINE_MSG_CALLBACK: usize = 5040;
const AS_C_SCRIPT_ENGINE_JIT_COMPILER: usize = 5248;
const AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE: usize = 5032;
const AS_C_SCRIPT_ENGINE_REQUEST_CTX_FUNC: usize = 5288;
const AS_C_SCRIPT_ENGINE_RETURN_CTX_FUNC: usize = 5296;
const AS_C_SCRIPT_ENGINE_CTX_CALLBACK_PARAM: usize = 5304;
const AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS: usize = 136;
const AS_C_TYPE_INFO_NAME_SPACE: usize = 32;
const AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS: usize = 624;
const AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS: usize = 1928;
const AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE: usize = 128;
pub(super) const AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK: usize = 5536;
const AS_C_SCRIPT_ENGINE_DISCARDED_MODULES: usize = 2144;
const AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES: usize = 1800;
const AS_C_GLOBAL_PROPERTY_REF_COUNT: usize = 108;
const AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES: usize = 1736;
const AS_C_SCRIPT_ENGINE_LIST_PATTERN_TYPES: usize = 1768;
const AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO: usize = 4376;
const AS_C_SCRIPT_ENGINE_CONFIG_GROUPS: usize = 4984;
const AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS: usize = 1208;
const AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES: usize = 1704;
const AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS: usize = 1144;
const AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS: usize = 1176;
const AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES: usize = 1112;
const AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS: usize = 1360;
const AS_C_SCRIPT_FUNCTION_ENGINE: usize = 24;
const AS_C_SCRIPT_ENGINE_FUNC_DEFS: usize = 4304;
const AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES: usize = 4336;
const AS_C_SCRIPT_ENGINE_USER_DATA: usize = 5312;
const AS_C_SCRIPT_ENGINE_CLEAN_ENGINE_FUNCS: usize = 5344;
const S_ENGINE_CLEAN_TYPE: usize = 0;
const S_ENGINE_CLEAN_CLEAN_FUNC: usize = 8;
const AS_C_SCRIPT_ENGINE_NAME_SPACES: usize = 5256;
const AS_C_TYPE_INFO_MODULE: usize = 72;
const AS_C_SCRIPT_ENGINE_SCRIPT_MODULES: usize = 2096;
const AS_C_TYPE_INFO_FLAGS: usize = 48;
const AS_C_MODULE_ENUM_TYPES: usize = 536;
const AS_C_MODULE_TYPE_DEFS: usize = 568;
const AS_C_MODULE_FUNC_DEFS: usize = 600;
const AS_C_MODULE_CLASS_TYPES: usize = 504;
const AS_C_SCRIPT_FUNCTION_MODULE: usize = 32;
const AS_C_MODULE_SCRIPT_FUNCTIONS: usize = 96;
const AS_S_NAME_SPACE_NAME: usize = 0;
const AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ: usize = 5176;
const AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC: usize = 5048;
const AS_C_SCRIPT_ENGINE_PRE_MESSAGE: usize = 5184;
const PRE_MESSAGE_T_IS_SET: usize = 0;
const PRE_MESSAGE_T_SCRIPTNAME: usize = 32;
const AS_S_MESSAGE_INFO_SECTION: usize = 0;
const PRE_MESSAGE_T_R: usize = 56;
const AS_S_MESSAGE_INFO_ROW: usize = 8;
const PRE_MESSAGE_T_C: usize = 60;
const AS_S_MESSAGE_INFO_COL: usize = 12;
const AS_S_MESSAGE_INFO_TYPE: usize = 16;
const PRE_MESSAGE_T_MESSAGE: usize = 8;
const AS_S_MESSAGE_INFO_MESSAGE: usize = 24;
const AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV: usize = 12;
const AS_C_TYPE_INFO_SIZE: usize = 40;
const AS_C_OBJECT_TYPE_BEH: usize = 320;
const AS_S_TYPE_BEHAVIOUR_FACTORIES: usize = 64;
const AS_C_BUILDER_SILENT: usize = 8;
const AS_C_SCRIPT_FUNCTION_OBJECT_TYPE: usize = 256;
const AS_C_OBJECT_TYPE_METHODS: usize = 152;
const AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES: usize = 4272;
const AS_C_TYPE_INFO_NAME: usize = 8;
const AS_C_OBJECT_PROPERTY_NAME: usize = 0;
const AS_C_OBJECT_PROPERTY_TYPE: usize = 24;
const AS_C_OBJECT_PROPERTY_BYTE_OFFSET: usize = 48;
const AS_C_OBJECT_PROPERTY_IS_PRIVATE: usize = 61;
const AS_C_OBJECT_PROPERTY_IS_PROTECTED: usize = 62;
const AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET: usize = 56;
const AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT: usize = 60;
const AS_C_OBJECT_PROPERTY_ACCESS_MASK: usize = 52;
const AS_C_OBJECT_TYPE_PROPERTIES: usize = 120;
const AS_C_CONFIG_GROUP_TYPES: usize = 32;
const AS_S_TYPE_BEHAVIOUR_FACTORY: usize = 0;
const AS_S_TYPE_BEHAVIOUR_ADDREF: usize = 28;
const AS_S_TYPE_BEHAVIOUR_RELEASE: usize = 32;
const AS_S_TYPE_BEHAVIOUR_COPY: usize = 24;
const AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES: usize = 1616;
const AS_C_SCRIPT_FUNCTION_FUNC_TYPE: usize = 272;
const AS_C_SCRIPT_FUNCTION_NAME: usize = 72;
const AS_C_SCRIPT_FUNCTION_ID: usize = 268;
const AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX: usize = 332;
const AS_C_TYPE_INFO_ACCESS_MASK: usize = 52;
const AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES: usize = 1544;
const AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES: usize = 448;
const AS_S_SYSTEM_FUNCTION_INTERFACE_COMPOSITE_OFFSET: usize = 76;
const AS_S_SYSTEM_FUNCTION_INTERFACE_IS_COMPOSITE_INDIRECT: usize = 80;
const AS_S_SYSTEM_FUNCTION_INTERFACE_PARAM_AUTO_HANDLES: usize = 40;
const AS_S_SYSTEM_FUNCTION_INTERFACE_RETURN_AUTO_HANDLE: usize = 72;
const AS_C_SCRIPT_FUNCTION_RETURN_TYPE: usize = 96;
const AS_S_TYPE_BEHAVIOUR_CONSTRUCT: usize = 12;
const AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS: usize = 96;
const AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES: usize = 120;
const AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS: usize = 184;
const AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT: usize = 16;
const AS_S_TYPE_BEHAVIOUR_DESTRUCT: usize = 20;
const AS_S_TYPE_BEHAVIOUR_LIST_FACTORY: usize = 4;
const AS_S_TYPE_BEHAVIOUR_COPYFACTORY: usize = 8;
const AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK: usize = 36;
const AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT: usize = 40;
const AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG: usize = 44;
const AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG: usize = 48;
const AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES: usize = 52;
const AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES: usize = 56;
const AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG: usize = 60;
const AS_C_OBJECT_TYPE_ACCEPT_VALUE_SUB_TYPE: usize = 480;
const AS_C_OBJECT_TYPE_ACCEPT_REF_SUB_TYPE: usize = 481;
const AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF: usize = 336;
const AS_C_SCRIPT_FUNCTION_ACCESS_MASK: usize = 276;
const AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES: usize = 152;
const AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS: usize = 216;
const AS_C_GLOBAL_PROPERTY_NAME: usize = 0;
const AS_C_GLOBAL_PROPERTY_NAME_SPACE: usize = 56;
const AS_C_GLOBAL_PROPERTY_TYPE: usize = 24;
const AS_C_GLOBAL_PROPERTY_ACCESS_MASK: usize = 104;
const AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP: usize = 1864;
const AS_C_CONFIG_GROUP_GLOBAL_PROPS: usize = 96;
const AS_C_SCRIPT_ENGINE_FREE_GLOBAL_PROPERTY_IDS: usize = 1832;
const AS_C_GLOBAL_PROPERTY_ID: usize = 48;
const AS_C_CONFIG_GROUP_GROUP_NAME: usize = 0;
const AS_C_SCRIPT_FUNCTION_NAME_SPACE: usize = 280;
const AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS: usize = 64;
const AS_S_MAP_NODE_VALUE: usize = 64;
const AS_C_SCRIPT_ENGINE_STRING_TYPE: usize = 1584;
const AS_C_MODULE_NAME: usize = 8;
const AS_C_SCRIPT_ENGINE_MEMORY_MGR: usize = 16;
const AS_C_TYPE_INFO_EXTERNAL_REF_COUNT: usize = 112;
const AS_C_CONFIG_GROUP_GENERATED_TEMPLATE_INSTANCES: usize = 160;
const AS_C_MODULE_TEMPLATE_INSTANCES: usize = 312;
const AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS: usize = 288;
const AS_C_FUNCDEF_TYPE_PARENT_CLASS: usize = 128;
const AS_C_SCRIPT_FUNCTION_SCRIPT_DATA: usize = 320;
const SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP: usize = 104;
const SCRIPT_FUNCTION_DATA_BYTE_CODE: usize = 0;
const SCRIPT_FUNCTION_DATA_STACK_NEEDED: usize = 144;
const AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION: usize = 328;
const AS_C_SCRIPT_FUNCTION_LIST_PATTERN: usize = 312;
const AS_S_LIST_PATTERN_NODE_TYPE: usize = 8;
const AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE: usize = 24;
const AS_S_LIST_PATTERN_NODE_NEXT: usize = 16;
const AS_C_FUNCDEF_TYPE_FUNCDEF: usize = 120;
const AS_S_SYSTEM_FUNCTION_INTERFACE_FUNC: usize = 0;
const AS_C_TYPE_INFO_TYPE_ID: usize = 44;
const AS_C_THREAD_LOCAL_DATA_STRING: usize = 32;
const AS_C_CONFIG_GROUP_REF_COUNT: usize = 24;
const AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS: usize = 1960;
const AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS: usize = 2024;
const AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS: usize = 2056;
const AS_C_SCRIPT_FUNCTION_SIGNATURE_ID: usize = 264;
const AS_C_SCRIPT_ENGINE_SIGNATURE_IDS: usize = 1992;
const AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS: usize = 1512;
const AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE: usize = 288;
const AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE: usize = 120;
const AS_C_ENUM_TYPE_ENUM_VALUES: usize = 120;
const AS_S_ENUM_VALUE_NAME: usize = 0;
const AS_S_ENUM_VALUE_VALUE: usize = 24;
const AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS: usize = 5376;
const S_MODULE_CLEAN_TYPE: usize = 0;
const S_MODULE_CLEAN_CLEAN_FUNC: usize = 8;
const AS_C_SCRIPT_ENGINE_CLEAN_CONTEXT_FUNCS: usize = 5408;
const S_CONTEXT_CLEAN_TYPE: usize = 0;
const S_CONTEXT_CLEAN_CLEAN_FUNC: usize = 8;
const AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS: usize = 5440;
const S_FUNCTION_CLEAN_TYPE: usize = 0;
const S_FUNCTION_CLEAN_CLEAN_FUNC: usize = 8;
const AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS: usize = 5472;
const S_TYPE_INFO_CLEAN_TYPE: usize = 0;
const S_TYPE_INFO_CLEAN_CLEAN_FUNC: usize = 8;
const AS_C_SCRIPT_ENGINE_CLEAN_SCRIPT_OBJECT_FUNCS: usize = 5504;
const S_SCRIPT_OBJ_CLEAN_TYPE: usize = 0;
const S_SCRIPT_OBJ_CLEAN_CLEAN_FUNC: usize = 8;
const AS_EP_ALLOW_UNSAFE_REFERENCES: u32 = 1u32;
const AS_EP_OPTIMIZE_BYTECODE: u32 = 2u32;
const AS_EP_COPY_SCRIPT_SECTIONS: u32 = 3u32;
const AS_EP_MAX_STACK_SIZE: u32 = 4u32;
const AS_EP_USE_CHARACTER_LITERALS: u32 = 5u32;
const AS_EP_ALLOW_MULTILINE_STRINGS: u32 = 6u32;
const AS_EP_ALLOW_IMPLICIT_HANDLE_TYPES: u32 = 7u32;
const AS_EP_BUILD_WITHOUT_LINE_CUES: u32 = 8u32;
const AS_EP_INIT_GLOBAL_VARS_AFTER_BUILD: u32 = 9u32;
const AS_EP_REQUIRE_ENUM_SCOPE: u32 = 10u32;
const AS_EP_SCRIPT_SCANNER: u32 = 11u32;
const AS_EP_INCLUDE_JIT_INSTRUCTIONS: u32 = 12u32;
const AS_EP_STRING_ENCODING: u32 = 13u32;
const AS_EP_PROPERTY_ACCESSOR_MODE: u32 = 14u32;
const AS_EP_EXPAND_DEF_ARRAY_TO_TMPL: u32 = 15u32;
const AS_EP_AUTO_GARBAGE_COLLECT: u32 = 16u32;
const AS_EP_DISALLOW_GLOBAL_VARS: u32 = 17u32;
const AS_EP_ALWAYS_IMPL_DEFAULT_CONSTRUCT: u32 = 18u32;
const AS_EP_COMPILER_WARNINGS: u32 = 19u32;
const AS_EP_DISALLOW_VALUE_ASSIGN_FOR_REF_TYPE: u32 = 20u32;
const AS_EP_ALTER_SYNTAX_NAMED_ARGS: u32 = 21u32;
const AS_EP_DISABLE_INTEGER_DIVISION: u32 = 22u32;
const AS_EP_DISALLOW_EMPTY_LIST_ELEMENTS: u32 = 23u32;
const AS_EP_PRIVATE_PROP_AS_PROTECTED: u32 = 24u32;
const AS_EP_ALLOW_UNICODE_IDENTIFIERS: u32 = 25u32;
const AS_EP_HEREDOC_TRIM_MODE: u32 = 26u32;
const AS_EP_MAX_NESTED_CALLS: u32 = 27u32;
const AS_INVALID_ARG: i32 = -5i32;
const AS_SUCCESS: i32 = 0i32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_SCOPED: u32 = 32u32;
const AS_OBJ_NOHANDLE: u32 = 16u32;
const AS_TYPEID_DOUBLE: u32 = 11u32;
const AS_MSGTYPE_ERROR: u32 = 0u32;
const AS_OBJ_ENUM: u32 = 67108864u32;
const AS_OBJ_TYPEDEF: u32 = 268435456u32;
const AS_OBJ_FUNCDEF: u32 = 16777216u32;
const TT_IDENTIFIER: u32 = 5u32;
const TT_SCOPE: u32 = 36u32;
const AS_INVALID_DECLARATION: i32 = -10i32;
const AS_CALL_GENERIC: u32 = 6u32;
const AS_CALL_THISCALL_OBJFIRST: u32 = 8u32;
const AS_CALL_THISCALL_OBJLAST: u32 = 7u32;
const AS_NOT_SUPPORTED: i32 = -7i32;
const AS_CALL_THISCALL: u32 = 3u32;
const AS_MSGTYPE_INFORMATION: u32 = 2u32;
const ICC_THISCALL: u32 = 6u32;
const AS_GM_ALWAYS_CREATE: u32 = 2u32;
const AS_GM_CREATE_IF_NOT_EXISTS: u32 = 1u32;
const AS_NO_MODULE: i32 = -15i32;
const AS_OBJ_SCRIPT_OBJECT: u32 = 2097152u32;
const AS_FUNC_DUMMY: i32 = -1i32;
const AS_NO_FUNCTION: i32 = -6i32;
const AS_MULTIPLE_FUNCTIONS: i32 = -14i32;
const AS_OUT_OF_MEMORY: i32 = -27i32;
const AS_OBJ_IMPLICIT_HANDLE: u32 = 1048576u32;
const AS_INVALID_OBJECT: i32 = -11i32;
const AS_OBJ_TEMPLATE: u32 = 64u32;
const AS_INVALID_TYPE: i32 = -12i32;
const AS_WRONG_CONFIG_GROUP: i32 = -21i32;
const AS_INVALID_NAME: i32 = -8i32;
const AS_ALREADY_REGISTERED: i32 = -13i32;
const AS_ERROR: i32 = -1i32;
const AS_NAME_TAKEN: i32 = -9i32;
const AS_OBJ_SHARED: u32 = 4194304u32;
const AS_FUNC_INTERFACE: i32 = 2i32;
const AS_OBJ_GC: u32 = 4u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const AS_OBJ_VALUE: u32 = 2u32;
const AS_OBJ_POD: u32 = 8u32;
const AS_OBJ_ASHANDLE: u32 = 128u32;
const AS_OBJ_APP_CLASS: u32 = 256u32;
const AS_OBJ_APP_PRIMITIVE: u32 = 8192u32;
const AS_OBJ_APP_FLOAT: u32 = 16384u32;
const AS_OBJ_APP_ARRAY: u32 = 32768u32;
const AS_OBJ_APP_CLASS_CONSTRUCTOR: u32 = 512u32;
const AS_OBJ_APP_CLASS_DESTRUCTOR: u32 = 1024u32;
const AS_OBJ_APP_CLASS_ASSIGNMENT: u32 = 2048u32;
const AS_OBJ_APP_CLASS_COPY_CONSTRUCTOR: u32 = 4096u32;
const AS_OBJ_APP_CLASS_ALLINTS: u32 = 65536u32;
const AS_OBJ_APP_CLASS_ALLFLOATS: u32 = 131072u32;
const AS_OBJ_MASK_VALID_FLAGS: u32 = 2097151u32;
const AS_OBJ_TEMPLATE_SUBTYPE: u32 = 134217728u32;
const AS_LOWER_ARRAY_DIMENSION_NOT_REGISTERED: i32 = -20i32;
const AS_BEHAVE_FACTORY: u32 = 3u32;
const AS_BEHAVE_LIST_FACTORY: u32 = 4u32;
const AS_BEHAVE_TEMPLATE_CALLBACK: u32 = 8u32;
const AS_BEHAVE_LIST_CONSTRUCT: u32 = 1u32;
const AS_BEHAVE_CONSTRUCT: u32 = 0u32;
const TT_VOID: u32 = 80u32;
const AS_ILLEGAL_BEHAVIOUR_FOR_TYPE: i32 = -23i32;
const AS_TM_INREF: u32 = 1u32;
const AS_BEHAVE_DESTRUCT: u32 = 2u32;
const AS_BEHAVE_ADDREF: u32 = 5u32;
const AS_BEHAVE_RELEASE: u32 = 6u32;
const TT_BOOL: u32 = 65u32;
const AS_TM_OUTREF: u32 = 2u32;
const AS_BEHAVE_FIRST_GC: u32 = 9u32;
const AS_BEHAVE_LAST_GC: u32 = 13u32;
const AS_BEHAVE_GETREFCOUNT: u32 = 9u32;
const AS_BEHAVE_SETGCFLAG: u32 = 10u32;
const AS_BEHAVE_GETGCFLAG: u32 = 11u32;
const AS_BEHAVE_ENUMREFS: u32 = 12u32;
const AS_BEHAVE_RELEASEREFS: u32 = 13u32;
const TT_INT: u32 = 68u32;
const AS_BEHAVE_GET_WEAKREF_FLAG: u32 = 7u32;
const AS_TM_INOUTREF: u32 = 3u32;
const TT_QUESTION: u32 = 59u32;
const AS_FUNC_SYSTEM: i32 = 0i32;
const AS_NO_GLOBAL_VAR: i32 = -16i32;
const ICC_GENERIC_FUNC: u32 = 0u32;
const ICC_GENERIC_METHOD: u32 = 14u32;
const AS_INVALID_CONFIGURATION: i32 = -17i32;
const AS_BUILD_IN_PROGRESS: i32 = -25i32;
const AS_FUNC_SCRIPT: i32 = 1i32;
const AS_BC_OBJTYPE: u32 = 75u32;
const AS_BC_CALLSYS: u32 = 61u32;
const AS_BC_RET: u32 = 10u32;
const AS_BC_JIT_ENTRY: u32 = 175u32;
const AS_BC_SWAP_PTR: u32 = 5u32;
const AS_LPT_TYPE: u32 = 4u32;
const ICC_CDECL: u32 = 2u32;
const ICC_STDCALL: u32 = 4u32;
const AS_TYPEID_VOID: u32 = 0u32;
const TT_INT8: u32 = 69u32;
const TT_INT16: u32 = 70u32;
const TT_INT64: u32 = 71u32;
const TT_U_INT8: u32 = 76u32;
const TT_U_INT16: u32 = 77u32;
const TT_U_INT: u32 = 75u32;
const TT_U_INT64: u32 = 78u32;
const TT_FLOAT: u32 = 79u32;
const TT_DOUBLE: u32 = 92u32;
const AS_TYPEID_BOOL: u32 = 1u32;
const AS_TYPEID_INT8: u32 = 2u32;
const AS_TYPEID_INT16: u32 = 3u32;
const AS_TYPEID_INT32: u32 = 4u32;
const AS_TYPEID_INT64: u32 = 5u32;
const AS_TYPEID_UINT8: u32 = 6u32;
const AS_TYPEID_UINT16: u32 = 7u32;
const AS_TYPEID_UINT32: u32 = 8u32;
const AS_TYPEID_UINT64: u32 = 9u32;
const AS_TYPEID_FLOAT: u32 = 10u32;
const AS_TYPEID_SCRIPTOBJECT: u32 = 134217728u32;
const AS_TYPEID_TEMPLATE: u32 = 268435456u32;
const AS_TYPEID_APPOBJECT: u32 = 67108864u32;
const AS_TYPEID_OBJHANDLE: u32 = 1073741824u32;
const AS_TYPEID_HANDLETOCONST: u32 = 536870912u32;
const AS_TYPEID_MASK_OBJECT: u32 = 469762048u32;
const AS_TYPEID_MASK_SEQNBR: u32 = 67108863u32;
const AS_EXECUTION_SUSPENDED: u32 = 1u32;
const AS_EXECUTION_FINISHED: u32 = 0u32;
const AS_EXECUTION_EXCEPTION: u32 = 3u32;
const AS_EXECUTION_ABORTED: u32 = 2u32;
const AS_OBJ_LIST_PATTERN: u32 = 33554432u32;
const AS_CONFIG_GROUP_IS_IN_USE: i32 = -22i32;
const AS_FUNC_IMPORTED: i32 = 5i32;
const AS_FUNC_FUNCDEF: i32 = 4i32;
const AS_TC_IDENTIFIER: u32 = 3u32;
const AS_LPT_REPEAT: u32 = 0u32;
const AS_LPT_REPEAT_SAME: u32 = 1u32;
const AS_LPT_START: u32 = 2u32;
const AS_LPT_END: u32 = 3u32;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {
        #[link_name = "_ZN15asCScriptEngineC1Ev"]
        pub(super) fn init_as_c_script_engine(object: Ptr);
        #[link_name = "_ZN19asCGarbageCollector34ReportAndReleaseUndestroyedObjectsEv"]
        pub(super) fn as_c_garbage_collector_report_and_release_undestroyed_objects(
            object: Ptr,
        ) -> i32;
        #[link_name = "_Z23DetectCallingConventionbRK10asSFuncPtriPvP26asSSystemFunctionInterface"]
        pub(super) fn detect_calling_convention(
            a0: bool,
            a1: Ptr,
            a2: i32,
            a3: Ptr,
            a4: Ptr,
        ) -> i32;
        #[link_name = "_ZNK15asCScriptEngine16CallObjectMethodEPvS0_P26asSSystemFunctionInterfaceP17asCScriptFunction"]
        pub(super) fn as_c_script_engine_call_object_method(
            object: Ptr,
            a0: Ptr,
            a1: Ptr,
            a2: Ptr,
            a3: Ptr,
        );
        #[link_name = "_ZN17asCScriptFunctionC1EP15asCScriptEngineP9asCModule11asEFuncType"]
        pub(super) fn init_as_c_script_function(object: Ptr, a0: Ptr, a1: Ptr, a2: i32);
        #[link_name = "_ZN10asCContextC1EP15asCScriptEngineb"]
        pub(super) fn init_as_c_context(object: Ptr, a0: Ptr, a1: bool);
        #[link_name = "_ZN13asCObjectTypeC1EP15asCScriptEngine"]
        pub(super) fn init_as_c_object_type(object: Ptr, a0: Ptr);
        #[link_name = "_ZN11asCTypeInfoC1EP15asCScriptEngine"]
        pub(super) fn init_as_c_type_info(object: Ptr, a0: Ptr);
        #[link_name = "_Z28PrepareSystemFunctionGenericP17asCScriptFunctionP26asSSystemFunctionInterfaceP15asCScriptEngine"]
        pub(super) fn prepare_system_function_generic(a0: Ptr, a1: Ptr, a2: Ptr) -> i32;
        #[link_name = "_Z21PrepareSystemFunctionP17asCScriptFunctionP26asSSystemFunctionInterfaceP15asCScriptEngine"]
        pub(super) fn prepare_system_function(a0: Ptr, a1: Ptr, a2: Ptr) -> i32;
        #[link_name = "_ZN9asCModuleC1EPKcP15asCScriptEngine"]
        pub(super) fn init_as_c_module(object: Ptr, a0: Ptr, a1: Ptr);
        #[link_name = "_ZNK15asCScriptEngine22CallObjectMethodRetPtrEPvi"]
        pub(super) fn as_c_script_engine_call_object_method_ret_ptr(
            object: Ptr,
            a0: Ptr,
            a1: i32,
        ) -> Ptr;
        #[link_name = "_ZN14asCFuncdefTypeC1EP15asCScriptEngineP17asCScriptFunction"]
        pub(super) fn init_as_c_funcdef_type(object: Ptr, a0: Ptr, a1: Ptr);
        #[link_name = "_ZN10asCGenericC1EP15asCScriptEngineP17asCScriptFunctionPvPj"]
        pub(super) fn init_as_c_generic(object: Ptr, a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr);
        #[link_name = "_ZN10asCGeneric16GetReturnPointerEv"]
        pub(super) fn as_c_generic_get_return_pointer(object: Ptr) -> Ptr;
        #[link_name = "_ZN19asCGarbageCollector19AddScriptObjectToGCEPvP13asCObjectType"]
        pub(super) fn as_c_garbage_collector_add_script_object_to_gc(
            object: Ptr,
            a0: Ptr,
            a1: Ptr,
        ) -> i32;
        #[link_name = "_ZN19asCGarbageCollector13GetObjectInGCEjPjPPvPP11asITypeInfo"]
        pub(super) fn as_c_garbage_collector_get_object_in_gc(
            object: Ptr,
            a0: u32,
            a1: Ptr,
            a2: Ptr,
            a3: Ptr,
        ) -> i32;
        #[link_name = "_ZN19asCGarbageCollector14GarbageCollectEjj"]
        pub(super) fn as_c_garbage_collector_garbage_collect(object: Ptr, a0: u32, a1: u32) -> i32;
        #[link_name = "_ZNK19asCGarbageCollector13GetStatisticsEPjS0_S0_S0_S0_"]
        pub(super) fn as_c_garbage_collector_get_statistics(
            object: Ptr,
            a0: Ptr,
            a1: Ptr,
            a2: Ptr,
            a3: Ptr,
            a4: Ptr,
        );
        #[link_name = "_ZN19asCGarbageCollector14GCEnumCallbackEPv"]
        pub(super) fn as_c_garbage_collector_gc_enum_callback(object: Ptr, a0: Ptr);
        #[link_name = "_Z33ScriptObject_ConstructUnitializedP13asCObjectTypeP15asCScriptObject"]
        pub(super) fn script_object_construct_unitialized(a0: Ptr, a1: Ptr);
        #[link_name = "_ZNK15asCScriptEngine16CallObjectMethodEPvS0_i"]
        pub(super) fn as_c_script_engine_call_object_method_2(
            object: Ptr,
            a0: Ptr,
            a1: Ptr,
            a2: i32,
        );
        #[link_name = "_ZNK15asCScriptEngine16CallObjectMethodEPvi"]
        pub(super) fn as_c_script_engine_call_object_method_3(object: Ptr, a0: Ptr, a1: i32);
    }
}
// asGetLibraryVersion
#[unsafe(export_name = "asGetLibraryVersion")]
unsafe extern "C" fn as_get_library_version() -> Ptr {
    unsafe { c_text(c"2.32.0") }
}

// asGetLibraryOptions
#[unsafe(export_name = "asGetLibraryOptions")]
unsafe extern "C" fn as_get_library_options() -> Ptr {
    unsafe {
        let mut string: Ptr = c_text(c" AS_64BIT_PTR AS_LINUX AS_X64_GCC ");
        string
    }
}

// asCreateScriptEngine
#[unsafe(export_name = "asCreateScriptEngine")]
unsafe extern "C" fn as_create_script_engine(mut version: u32) -> Ptr {
    unsafe {
        // Verify the version that the application expects
        if (version.wrapping_div(10000i32 as u32) != (23200i32.wrapping_div(10000i32) as u32)) {
            return null_mut::<u8>();
        }
        if ((version.wrapping_div(100i32 as u32)).wrapping_rem(100i32 as u32)
            != (23200i32.wrapping_div(100i32).wrapping_rem(100i32) as u32))
        {
            return null_mut::<u8>();
        }
        if (version.wrapping_rem(100i32 as u32) > (23200i32.wrapping_rem(100i32) as u32)) {
            return null_mut::<u8>();
        }

        let mut dw: u32 = (50462976i32 as u32);
        // C++ didn't have a standard way of declaring 64bit literal constants until C++11, so
        // I'm forced to do it like this to avoid compilers warnings when compiling with the full
        // C++ compliance.
        let mut qw: u64 = ((117835012i32 as u64).wrapping_shl(32i32 as u32) | (50462976i32 as u64));

        {
            dw;
        };
        {
            qw;
        };
        {
            let placement = as_memory::allocate(super::binding::ENGINE_ALLOCATION);
            ffi::init_as_c_script_engine(placement);
            placement
        }
    }
}

// asCScriptEngine::SetEngineProperty

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine17SetEnginePropertyE13asEEnginePropm")]
unsafe extern "C" fn as_c_script_engine_set_engine_property(
    this: Ptr,
    mut property: u32,
    mut value: u64,
) -> i32 {
    unsafe {
        'choice_1: {
            match (property as i32) {
                key if key == (AS_EP_ALLOW_UNSAFE_REFERENCES as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(ALLOW_UNSAFE_REFERENCES)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_OPTIMIZE_BYTECODE as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(OPTIMIZE_BYTE_CODE)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_COPY_SCRIPT_SECTIONS as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(COPY_SCRIPT_SECTIONS)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_MAX_STACK_SIZE as i32) => {
                    if (value == (0i32 as u64)) {
                        // Restore default: no limit and initially size 4KB
                        *this
                            .add(AS_C_SCRIPT_ENGINE_EP)
                            .add(MAXIMUM_CONTEXT_STACK_SIZE)
                            .cast::<u32>() = (0i32 as u32);
                        *this
                            .add(AS_C_SCRIPT_ENGINE_INITIAL_CONTEXT_STACK_SIZE)
                            .cast::<u32>() = (1024i32 as u32);
                    } else {
                        // The size is given in bytes, but we only store dwords
                        *this
                            .add(AS_C_SCRIPT_ENGINE_EP)
                            .add(MAXIMUM_CONTEXT_STACK_SIZE)
                            .cast::<u32>() = (value as u32).wrapping_div(4i32 as u32);
                        if (*this
                            .add(AS_C_SCRIPT_ENGINE_INITIAL_CONTEXT_STACK_SIZE)
                            .cast::<u32>()
                            > *this
                                .add(AS_C_SCRIPT_ENGINE_EP)
                                .add(MAXIMUM_CONTEXT_STACK_SIZE)
                                .cast::<u32>())
                        {
                            *this
                                .add(AS_C_SCRIPT_ENGINE_INITIAL_CONTEXT_STACK_SIZE)
                                .cast::<u32>() = *this
                                .add(AS_C_SCRIPT_ENGINE_EP)
                                .add(MAXIMUM_CONTEXT_STACK_SIZE)
                                .cast::<u32>();
                            if (*this
                                .add(AS_C_SCRIPT_ENGINE_INITIAL_CONTEXT_STACK_SIZE)
                                .cast::<u32>()
                                == (0i32 as u32))
                            {
                                *this
                                    .add(AS_C_SCRIPT_ENGINE_INITIAL_CONTEXT_STACK_SIZE)
                                    .cast::<u32>() = (1i32 as u32);
                            }
                        }
                    }
                }
                key if key == (AS_EP_USE_CHARACTER_LITERALS as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(USE_CHARACTER_LITERALS)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_ALLOW_MULTILINE_STRINGS as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(ALLOW_MULTILINE_STRINGS)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_ALLOW_IMPLICIT_HANDLE_TYPES as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(ALLOW_IMPLICIT_HANDLE_TYPES)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_BUILD_WITHOUT_LINE_CUES as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(BUILD_WITHOUT_LINE_CUES)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_INIT_GLOBAL_VARS_AFTER_BUILD as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(INIT_GLOBAL_VARS_AFTER_BUILD)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_REQUIRE_ENUM_SCOPE as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(REQUIRE_ENUM_SCOPE)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_SCRIPT_SCANNER as i32) => {
                    if (value <= (1i32 as u64)) {
                        *this.add(AS_C_SCRIPT_ENGINE_EP).add(SCANNER).cast::<i32>() =
                            (value as i32);
                    } else {
                        return AS_INVALID_ARG;
                    }
                }
                key if key == (AS_EP_INCLUDE_JIT_INSTRUCTIONS as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(INCLUDE_JIT_INSTRUCTIONS)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_STRING_ENCODING as i32) => {
                    if (value <= (1i32 as u64)) {
                        *this
                            .add(AS_C_SCRIPT_ENGINE_EP)
                            .add(STRING_ENCODING)
                            .cast::<i32>() = (value as i32);
                    } else {
                        return AS_INVALID_ARG;
                    }
                }
                key if key == (AS_EP_PROPERTY_ACCESSOR_MODE as i32) => {
                    if (value <= (2i32 as u64)) {
                        *this
                            .add(AS_C_SCRIPT_ENGINE_EP)
                            .add(PROPERTY_ACCESSOR_MODE)
                            .cast::<i32>() = (value as i32);
                    } else {
                        return AS_INVALID_ARG;
                    }
                }
                key if key == (AS_EP_EXPAND_DEF_ARRAY_TO_TMPL as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(EXPAND_DEFAULT_ARRAY_TO_TEMPLATE)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_AUTO_GARBAGE_COLLECT as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(AUTO_GARBAGE_COLLECT)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_DISALLOW_GLOBAL_VARS as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(DISALLOW_GLOBAL_VARS)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_ALWAYS_IMPL_DEFAULT_CONSTRUCT as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(ALWAYS_IMPL_DEFAULT_CONSTRUCT)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_COMPILER_WARNINGS as i32) => {
                    if (value <= (2i32 as u64)) {
                        *this
                            .add(AS_C_SCRIPT_ENGINE_EP)
                            .add(COMPILER_WARNINGS)
                            .cast::<i32>() = (value as i32);
                    } else {
                        return AS_INVALID_ARG;
                    }
                }
                key if key == (AS_EP_DISALLOW_VALUE_ASSIGN_FOR_REF_TYPE as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(DISALLOW_VALUE_ASSIGN_FOR_REF_TYPE)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_ALTER_SYNTAX_NAMED_ARGS as i32) => {
                    if (value <= (2i32 as u64)) {
                        *this
                            .add(AS_C_SCRIPT_ENGINE_EP)
                            .add(ALTER_SYNTAX_NAMED_ARGS)
                            .cast::<i32>() = (value as i32);
                    } else {
                        return AS_INVALID_ARG;
                    }
                }
                key if key == (AS_EP_DISABLE_INTEGER_DIVISION as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(DISABLE_INTEGER_DIVISION)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_DISALLOW_EMPTY_LIST_ELEMENTS as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(DISALLOW_EMPTY_LIST_ELEMENTS)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_PRIVATE_PROP_AS_PROTECTED as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(PRIVATE_PROP_AS_PROTECTED)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_ALLOW_UNICODE_IDENTIFIERS as i32) => {
                    *this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(ALLOW_UNICODE_IDENTIFIERS)
                        .cast::<bool>() = value != 0u64;
                }
                key if key == (AS_EP_HEREDOC_TRIM_MODE as i32) => {
                    if (value <= (2i32 as u64)) {
                        *this
                            .add(AS_C_SCRIPT_ENGINE_EP)
                            .add(HEREDOC_TRIM_MODE)
                            .cast::<i32>() = (value as i32);
                    } else {
                        return AS_INVALID_ARG;
                    }
                }
                key if key == (AS_EP_MAX_NESTED_CALLS as i32) => {
                    if (value > (4294967295u32 as u64)) {
                        *this
                            .add(AS_C_SCRIPT_ENGINE_EP)
                            .add(MAX_NESTED_CALLS)
                            .cast::<u32>() = 4294967295u32;
                    } else {
                        *this
                            .add(AS_C_SCRIPT_ENGINE_EP)
                            .add(MAX_NESTED_CALLS)
                            .cast::<u32>() = (value as u32);
                    }
                }
                _ => {
                    return AS_INVALID_ARG;
                }
            }
        }
        AS_SUCCESS
    }
}

// asCScriptEngine::GetEngineProperty

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine17GetEnginePropertyE13asEEngineProp")]
unsafe extern "C" fn as_c_script_engine_get_engine_property(this: Ptr, mut property: u32) -> u64 {
    unsafe {
        'choice_1: {
            match (property as i32) {
                key if key == (AS_EP_ALLOW_UNSAFE_REFERENCES as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(ALLOW_UNSAFE_REFERENCES)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_OPTIMIZE_BYTECODE as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(OPTIMIZE_BYTE_CODE)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_COPY_SCRIPT_SECTIONS as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(COPY_SCRIPT_SECTIONS)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_MAX_STACK_SIZE as i32) => {
                    ((*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(MAXIMUM_CONTEXT_STACK_SIZE)
                        .cast::<u32>())
                    .wrapping_mul(4i32 as u32) as u64)
                }
                key if key == (AS_EP_USE_CHARACTER_LITERALS as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(USE_CHARACTER_LITERALS)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_ALLOW_MULTILINE_STRINGS as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(ALLOW_MULTILINE_STRINGS)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_ALLOW_IMPLICIT_HANDLE_TYPES as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(ALLOW_IMPLICIT_HANDLE_TYPES)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_BUILD_WITHOUT_LINE_CUES as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(BUILD_WITHOUT_LINE_CUES)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_INIT_GLOBAL_VARS_AFTER_BUILD as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(INIT_GLOBAL_VARS_AFTER_BUILD)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_REQUIRE_ENUM_SCOPE as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(REQUIRE_ENUM_SCOPE)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_SCRIPT_SCANNER as i32) => {
                    (*this.add(AS_C_SCRIPT_ENGINE_EP).add(SCANNER).cast::<i32>() as u64)
                }
                key if key == (AS_EP_INCLUDE_JIT_INSTRUCTIONS as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(INCLUDE_JIT_INSTRUCTIONS)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_STRING_ENCODING as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(STRING_ENCODING)
                        .cast::<i32>() as u64)
                }
                key if key == (AS_EP_PROPERTY_ACCESSOR_MODE as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(PROPERTY_ACCESSOR_MODE)
                        .cast::<i32>() as u64)
                }
                key if key == (AS_EP_EXPAND_DEF_ARRAY_TO_TMPL as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(EXPAND_DEFAULT_ARRAY_TO_TEMPLATE)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_AUTO_GARBAGE_COLLECT as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(AUTO_GARBAGE_COLLECT)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_DISALLOW_GLOBAL_VARS as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(DISALLOW_GLOBAL_VARS)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_ALWAYS_IMPL_DEFAULT_CONSTRUCT as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(ALWAYS_IMPL_DEFAULT_CONSTRUCT)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_COMPILER_WARNINGS as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(COMPILER_WARNINGS)
                        .cast::<i32>() as u64)
                }
                key if key == (AS_EP_DISALLOW_VALUE_ASSIGN_FOR_REF_TYPE as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(DISALLOW_VALUE_ASSIGN_FOR_REF_TYPE)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_ALTER_SYNTAX_NAMED_ARGS as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(ALTER_SYNTAX_NAMED_ARGS)
                        .cast::<i32>() as u64)
                }
                key if key == (AS_EP_DISABLE_INTEGER_DIVISION as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(DISABLE_INTEGER_DIVISION)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_DISALLOW_EMPTY_LIST_ELEMENTS as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(DISALLOW_EMPTY_LIST_ELEMENTS)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_PRIVATE_PROP_AS_PROTECTED as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(PRIVATE_PROP_AS_PROTECTED)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_ALLOW_UNICODE_IDENTIFIERS as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(ALLOW_UNICODE_IDENTIFIERS)
                        .cast::<bool>() as u64)
                }
                key if key == (AS_EP_HEREDOC_TRIM_MODE as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(HEREDOC_TRIM_MODE)
                        .cast::<i32>() as u64)
                }
                key if key == (AS_EP_MAX_NESTED_CALLS as i32) => {
                    (*this
                        .add(AS_C_SCRIPT_ENGINE_EP)
                        .add(MAX_NESTED_CALLS)
                        .cast::<u32>() as u64)
                }
                _ => (0i32 as u64),
            }
        }
    }
}

// asCScriptEngine::CreateDelegate

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine14CreateDelegateEP17asIScriptFunctionPv")]
unsafe extern "C" fn as_c_script_engine_create_delegate(
    this: Ptr,
    mut func: Ptr,
    mut obj: Ptr,
) -> Ptr {
    unsafe {
        if (func.is_null() || obj.is_null()) {
            return null_mut::<u8>();
        }
        // The function must be a class method
        let mut type_value: Ptr = super::dispatch::i_script_function_get_object_type(func);
        if type_value.is_null() {
            return null_mut::<u8>();
        }
        // The object type must allow handles
        if (((super::dispatch::i_type_info_get_flags(type_value) & AS_OBJ_REF) == (0i32 as u32))
            || ((super::dispatch::i_type_info_get_flags(type_value)
                & (((AS_OBJ_SCOPED as i32) | (AS_OBJ_NOHANDLE as i32)) as u32))
                != 0u32))
        {
            return null_mut::<u8>();
        }
        // Create the delegate the same way it would be created by the scripts
        super::as_scriptfunction::create_delegate(func, obj)
    }
}

// asCScriptEngine::asCScriptEngine
unsafe fn initialize_as_c_script_engine_as_c_script_engine(this: Ptr) {
    unsafe {
        super::as_thread::prepare(null_mut::<u8>());
        *this.add(AS_C_SCRIPT_ENGINE_SHUTTING_DOWN).cast::<bool>() = false;
        *this.add(AS_C_SCRIPT_ENGINE_IN_DESTRUCTOR).cast::<bool>() = false;
        // Engine properties
        {
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(ALLOW_UNSAFE_REFERENCES)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(OPTIMIZE_BYTE_CODE)
                .cast::<bool>() = true;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(COPY_SCRIPT_SECTIONS)
                .cast::<bool>() = true;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(MAXIMUM_CONTEXT_STACK_SIZE)
                .cast::<u32>() = (0i32 as u32);
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(USE_CHARACTER_LITERALS)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(ALLOW_MULTILINE_STRINGS)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(ALLOW_IMPLICIT_HANDLE_TYPES)
                .cast::<bool>() = false;
            // TODO: optimize: Maybe this should be turned off by default? If a debugger is not used
            // then this is just slowing down the execution.
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(BUILD_WITHOUT_LINE_CUES)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(INIT_GLOBAL_VARS_AFTER_BUILD)
                .cast::<bool>() = true;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(REQUIRE_ENUM_SCOPE)
                .cast::<bool>() = false;
            *this.add(AS_C_SCRIPT_ENGINE_EP).add(SCANNER).cast::<i32>() = 1i32;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(INCLUDE_JIT_INSTRUCTIONS)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(STRING_ENCODING)
                .cast::<i32>() = 0i32;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(PROPERTY_ACCESSOR_MODE)
                .cast::<i32>() = 2i32;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(EXPAND_DEFAULT_ARRAY_TO_TEMPLATE)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(AUTO_GARBAGE_COLLECT)
                .cast::<bool>() = true;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(DISALLOW_GLOBAL_VARS)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(ALWAYS_IMPL_DEFAULT_CONSTRUCT)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(COMPILER_WARNINGS)
                .cast::<i32>() = 1i32;
            // TODO: 3.0.0: disallowValueAssignForRefType should be true by default
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(DISALLOW_VALUE_ASSIGN_FOR_REF_TYPE)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(ALTER_SYNTAX_NAMED_ARGS)
                .cast::<i32>() = 0i32;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(DISABLE_INTEGER_DIVISION)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(DISALLOW_EMPTY_LIST_ELEMENTS)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(PRIVATE_PROP_AS_PROTECTED)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(ALLOW_UNICODE_IDENTIFIERS)
                .cast::<bool>() = false;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(HEREDOC_TRIM_MODE)
                .cast::<i32>() = 1i32;
            *this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(MAX_NESTED_CALLS)
                .cast::<u32>() = (100i32 as u32);
        }
        *this
            .add(AS_C_SCRIPT_ENGINE_GC)
            .add(AS_C_GARBAGE_COLLECTOR_ENGINE)
            .cast::<Ptr>() = this;
        *this
            .add(AS_C_SCRIPT_ENGINE_TOK)
            .add(AS_C_TOKENIZER_ENGINE)
            .cast::<Ptr>() = this;
        super::as_atomic::set(this.add(AS_C_SCRIPT_ENGINE_REF_COUNT), (1i32 as u32));
        *this.add(AS_C_SCRIPT_ENGINE_STRING_FACTORY).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_ENGINE_CONFIG_FAILED).cast::<bool>() = false;
        *this.add(AS_C_SCRIPT_ENGINE_IS_PREPARED).cast::<bool>() = false;
        *this.add(AS_C_SCRIPT_ENGINE_IS_BUILDING).cast::<bool>() = false;
        *this
            .add(AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES)
            .cast::<bool>() = false;
        *this.add(AS_C_SCRIPT_ENGINE_LAST_MODULE).cast::<Ptr>() = null_mut::<u8>();
        *this
            .add(AS_C_SCRIPT_ENGINE_INITIAL_CONTEXT_STACK_SIZE)
            .cast::<u32>() = (1024i32 as u32);
        *this.add(AS_C_SCRIPT_ENGINE_TYPE_ID_SEQ_NBR).cast::<i32>() = 0i32;
        *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>() =
            this.add(AS_C_SCRIPT_ENGINE_DEFAULT_GROUP);
        *this
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK)
            .cast::<u32>() = 4294967295u32;
        *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>() = false;
        *this.add(AS_C_SCRIPT_ENGINE_JIT_COMPILER).cast::<Ptr>() = null_mut::<u8>();
        // Create the global namespace
        *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>() =
            self::as_c_script_engine_add_name_space(this, c_text(c""));
        *this.add(AS_C_SCRIPT_ENGINE_REQUEST_CTX_FUNC).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_ENGINE_RETURN_CTX_FUNC).cast::<Ptr>() = null_mut::<u8>();
        *this
            .add(AS_C_SCRIPT_ENGINE_CTX_CALLBACK_PARAM)
            .cast::<Ptr>() = null_mut::<u8>();
        // We must set the namespace in the built-in types explicitly as
        // this wasn't done by the default constructor. If we do not do
        // this we will get null pointer access in other parts of the code
        *this
            .add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS)
            .add(AS_C_TYPE_INFO_NAME_SPACE)
            .cast::<Ptr>() = *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>();
        *this
            .add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS)
            .add(AS_C_TYPE_INFO_NAME_SPACE)
            .cast::<Ptr>() = *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>();
        // Reserve function id 0 for no function
        {
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            array::Array::<Ptr>::push_last(
                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                tmp.put(null_mut::<u8>()),
            );
        }
        // Reserve the first typeIds for the primitive types
        *this.add(AS_C_SCRIPT_ENGINE_TYPE_ID_SEQ_NBR).cast::<i32>() =
            (AS_TYPEID_DOUBLE as i32).wrapping_add(1i32);

        *this
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE)
            .cast::<Ptr>() = null_mut::<u8>();
        instances::register(this);
        super::as_scriptfunction::register_script_function(this);
    }
}

// asCScriptEngine::DeleteDiscardedModules
#[unsafe(export_name = "_ZN15asCScriptEngine22DeleteDiscardedModulesEv")]
pub(crate) unsafe extern "C" fn as_c_script_engine_delete_discarded_modules(this: Ptr) {
    unsafe {
        super::as_thread::shared(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        let mut max_count: u32 = array::get_length(this.add(AS_C_SCRIPT_ENGINE_DISCARDED_MODULES));
        super::as_thread::release_read(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        {
            let mut n: u32 = (0i32 as u32);
            while (n < max_count) {
                {
                    super::as_thread::shared(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
                    let mut mod_value: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_DISCARDED_MODULES),
                        n,
                    ))
                    .cast::<Ptr>();
                    super::as_thread::release_read(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
                    if (!(super::as_module::as_c_module_has_external_references(
                        mod_value,
                        *this.add(AS_C_SCRIPT_ENGINE_SHUTTING_DOWN).cast::<bool>(),
                    ))) {
                        {
                            let mut tmp: Ptr = mod_value;
                            super::dynamic::release_module(mod_value);
                            as_memory::release(tmp);
                        }
                        n = n.wrapping_sub(1u32);
                    }
                    super::as_thread::shared(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
                    // Determine the max count again, since another module may have been discarded during the processing
                    max_count = array::get_length(this.add(AS_C_SCRIPT_ENGINE_DISCARDED_MODULES));
                    super::as_thread::release_read(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Go over the list of global properties, to see if it is possible to clean
        // up some variables that are no longer referred to by any functions
        {
            let mut n_2: u32 = (0i32 as u32);
            while (n_2 < array::get_length(this.add(AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES))) {
                {
                    let mut prop: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES),
                        n_2,
                    ))
                    .cast::<Ptr>();
                    if (!prop.is_null()
                        && (super::as_atomic::get(prop.add(AS_C_GLOBAL_PROPERTY_REF_COUNT))
                            == (1i32 as u32)))
                    {
                        self::as_c_script_engine_remove_global_property(this, prop);
                    }
                }
                n_2 = n_2.wrapping_add(1u32);
            }
        }
    }
}

// asCScriptEngine::~asCScriptEngine
unsafe fn destroy_as_c_script_engine_as_c_script_engine(this: Ptr) {
    unsafe {
        *this.add(AS_C_SCRIPT_ENGINE_IN_DESTRUCTOR).cast::<bool>() = true;

        // If ShutDown hasn't been called yet do it now
        if (!(*this.add(AS_C_SCRIPT_ENGINE_SHUTTING_DOWN).cast::<bool>())) {
            super::dispatch::c_script_engine_add_ref(this);
            super::dispatch::c_script_engine_shut_down_and_release(this);
        }
        // Unravel the registered interface
        if (!(*this
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE)
            .cast::<Ptr>())
        .is_null())
        {
            super::dispatch::c_type_info_release_internal(
                *this
                    .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE)
                    .cast::<Ptr>(),
            );
            *this
                .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE)
                .cast::<Ptr>() = null_mut::<u8>();
        }
        // Delete the functions for generated template types that may references object types
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES))) {
                {
                    let mut template_type: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                        n,
                    ))
                    .cast::<Ptr>();
                    if (!(*(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                        n,
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        super::dispatch::c_object_type_destroy_internal(template_type);
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        {
            let mut n_2: u32 = (0i32 as u32);
            while (n_2 < array::get_length(this.add(AS_C_SCRIPT_ENGINE_LIST_PATTERN_TYPES))) {
                {
                    let mut type_value: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_LIST_PATTERN_TYPES),
                        n_2,
                    ))
                    .cast::<Ptr>();
                    if (!type_value.is_null()) {
                        super::dispatch::c_type_info_release_internal(type_value);
                    }
                }
                n_2 = n_2.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(
            this.add(AS_C_SCRIPT_ENGINE_LIST_PATTERN_TYPES),
            (0i32 as u32),
        );

        // It is allowed to create new references to the engine temporarily while destroying objects
        // but these references must be release immediately or else something is can go wrong later on
        if (super::as_atomic::get(this.add(AS_C_SCRIPT_ENGINE_REF_COUNT)) > (0i32 as u32)) {
            super::dispatch::c_script_engine_write_message(
                this,
                c_text(c""),
                0i32,
                0i32,
                AS_MSGTYPE_ERROR,
                c_text(c"Uh oh! The engine's reference count is increasing while it is being destroyed. Make sure references needed for clean-up are immediately released"),
            );
        }
        super::map::Map::<i32, Ptr>::clear(this.add(AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO));
        // First remove what is not used, so that other groups can be deleted safely
        super::as_configgroup::as_c_config_group_remove_configuration(
            this.add(AS_C_SCRIPT_ENGINE_DEFAULT_GROUP),
            this,
            true,
        );
        while (array::get_length(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS)) != 0u32) {
            // Delete config groups in the right order
            let mut grp: Ptr =
                array::Array::<Ptr>::pop_last(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS));
            if (!grp.is_null()) {
                super::as_configgroup::as_c_config_group_remove_configuration(grp, this, false);
                {
                    let mut tmp: Ptr = grp;
                    super::as_configgroup::dispose_as_c_config_group(grp);
                    as_memory::release(tmp);
                }
            }
        }
        // Remove what is remaining
        super::as_configgroup::as_c_config_group_remove_configuration(
            this.add(AS_C_SCRIPT_ENGINE_DEFAULT_GROUP),
            this,
            false,
        );
        // Any remaining objects in templateInstanceTypes is from generated template instances
        {
            let mut n_3: u32 = (0i32 as u32);
            while (n_3 < array::get_length(this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES))) {
                {
                    let mut template_type_2: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                        n_3,
                    ))
                    .cast::<Ptr>();
                    if (!(*(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                        n_3,
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        super::dispatch::c_type_info_release_internal(template_type_2);
                    }
                }
                n_3 = n_3.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(
            this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
            (0i32 as u32),
        );
        let mut it_storage = std::pin::pin!(Storage::<16>::new(None));
        let it = it_storage.create(|dst| {
            super::symbols::list(dst, this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS));
        });
        while super::symbols::valid(it) {
            {
                self::as_c_script_engine_remove_global_property(this, super::symbols::current(it));
                super::as_globalproperty::as_c_global_property_release(super::symbols::current(it));
            }
            super::symbols::next(it, 0i32);
        }
        super::symbols::clear(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS));
        {
            let mut n_4: u32 = (0i32 as u32);
            while (n_4 < array::get_length(this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES))) {
                {
                    if (!(*(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES),
                        n_4,
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        super::dispatch::c_type_info_destroy_internal(
                            *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES),
                                n_4,
                            ))
                            .cast::<Ptr>(),
                        );
                        super::dispatch::c_type_info_release_internal(
                            *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES),
                                n_4,
                            ))
                            .cast::<Ptr>(),
                        );
                    }
                }
                n_4 = n_4.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(
            this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES),
            (0i32 as u32),
        );
        array::Array::<Ptr>::set_length(
            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS),
            (0i32 as u32),
        );
        array::Array::<Ptr>::set_length(
            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS),
            (0i32 as u32),
        );
        array::Array::<Ptr>::set_length(
            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES),
            (0i32 as u32),
        );
        let mut func_it_storage = std::pin::pin!(Storage::<16>::new(None));
        let func_it = func_it_storage.create(|dst| {
            super::symbols::list(dst, this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS));
        });
        while super::symbols::valid(func_it) {
            {
                super::as_scriptfunction::as_c_script_function_release_internal(
                    super::symbols::current(func_it),
                );
            }
            super::symbols::next(func_it, 0i32);
        }
        super::symbols::clear(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS));
        super::as_objecttype::as_c_object_type_release_all_functions(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS),
        );
        super::as_objecttype::as_c_object_type_release_all_functions(
            this.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS),
        );
        {
            let mut n_5: u32 = (0i32 as u32);
            while (n_5 < array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        n_5,
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        super::as_scriptfunction::as_c_script_function_destroy_internal(
                            *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                n_5,
                            ))
                            .cast::<Ptr>(),
                        );
                        // Set the engine pointer to null to signal that the function is no longer part of the engine
                        *((*(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            n_5,
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_SCRIPT_FUNCTION_ENGINE))
                        .cast::<Ptr>() = null_mut::<u8>();
                    }
                }
                n_5 = n_5.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (0i32 as u32),
        );
        // Increase the internal ref count for these builtin object types, so the destructor is not called incorrectly
        super::dispatch::c_type_info_add_ref_internal(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS),
        );
        super::dispatch::c_type_info_add_ref_internal(
            this.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS),
        );
        // Destroy the funcdefs
        // As funcdefs are shared between modules it shouldn't be a problem to keep the objects until the engine is released
        {
            let mut n_6: u32 = (0i32 as u32);
            while (n_6 < array::get_length(this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS), n_6))
                        .cast::<Ptr>())
                    .is_null())
                    {
                        super::dispatch::c_funcdef_type_destroy_internal(
                            *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS), n_6))
                                .cast::<Ptr>(),
                        );
                        super::dispatch::c_type_info_release_internal(
                            *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS), n_6))
                                .cast::<Ptr>(),
                        );
                    }
                }
                n_6 = n_6.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS), (0i32 as u32));
        // Free the global properties
        {
            let mut n_7: u32 = (0i32 as u32);
            while (n_7 < array::get_length(this.add(AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES))) {
                {
                    let mut prop: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES),
                        n_7,
                    ))
                    .cast::<Ptr>();
                    if (!prop.is_null()) {
                        self::as_c_script_engine_remove_global_property(this, prop);
                    }
                }
                n_7 = n_7.wrapping_add(1u32);
            }
        }
        // Free the script section names
        {
            let mut n_8: u32 = (0i32 as u32);
            while (n_8 < array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES))) {
                {
                    let mut tmp_2: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES),
                        n_8,
                    ))
                    .cast::<Ptr>();
                    super::as_string::destroy(
                        *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES),
                            n_8,
                        ))
                        .cast::<Ptr>(),
                    );
                    as_memory::release(tmp_2);
                }
                n_8 = n_8.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES),
            (0i32 as u32),
        );
        // Clean the user data
        {
            let mut n_9: u32 = (0i32 as u32);
            while (n_9 < array::get_length(this.add(AS_C_SCRIPT_ENGINE_USER_DATA))) {
                {
                    if (*(array::Array::<u64>::at(
                        this.add(AS_C_SCRIPT_ENGINE_USER_DATA),
                        n_9.wrapping_add(1i32 as u32),
                    ))
                    .cast::<u64>()
                        != 0u64)
                    {
                        {
                            let mut c: u32 = (0i32 as u32);
                            while (c < array::get_length(
                                this.add(AS_C_SCRIPT_ENGINE_CLEAN_ENGINE_FUNCS),
                            )) {
                                {
                                    if (*((super::array::raw_at::<16>(
                                        this.add(AS_C_SCRIPT_ENGINE_CLEAN_ENGINE_FUNCS),
                                        c,
                                    ))
                                    .add(S_ENGINE_CLEAN_TYPE))
                                    .cast::<u64>()
                                        == *(array::Array::<u64>::at(
                                            this.add(AS_C_SCRIPT_ENGINE_USER_DATA),
                                            n_9,
                                        ))
                                        .cast::<u64>())
                                    {
                                        std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr) -> ()>(
                                            *((super::array::raw_at::<16>(
                                                this.add(AS_C_SCRIPT_ENGINE_CLEAN_ENGINE_FUNCS),
                                                c,
                                            ))
                                            .add(S_ENGINE_CLEAN_CLEAN_FUNC))
                                            .cast::<Ptr>(),
                                        )(this);
                                    }
                                }
                                c = c.wrapping_add(1u32);
                            }
                        }
                    }
                }
                n_9 = n_9.wrapping_add(2i32 as u32);
            }
        }
        // Free namespaces
        {
            let mut n_10: u32 = (0i32 as u32);
            while (n_10 < array::get_length(this.add(AS_C_SCRIPT_ENGINE_NAME_SPACES))) {
                {
                    let mut tmp_3: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_NAME_SPACES), n_10))
                            .cast::<Ptr>();
                    super::records::drop_name::<0>(
                        *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_NAME_SPACES), n_10))
                            .cast::<Ptr>(),
                    );
                    as_memory::release(tmp_3);
                }
                n_10 = n_10.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_SCRIPT_ENGINE_NAME_SPACES), (0i32 as u32));
        super::as_thread::unprepare();
    }
}

// asCScriptEngine::SetContextCallbacks

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine19SetContextCallbacksEPFP16asIScriptContextP15asIScriptEnginePvEPFvS3_S1_S4_ES4_")]
unsafe extern "C" fn as_c_script_engine_set_context_callbacks(
    this: Ptr,
    mut request_ctx: Ptr,
    mut return_ctx: Ptr,
    mut param: Ptr,
) -> i32 {
    unsafe {
        // Both callbacks or neither must be set
        if ((request_ctx.is_null() && !return_ctx.is_null())
            || (!request_ctx.is_null() && return_ctx.is_null()))
        {
            return AS_INVALID_ARG;
        }
        *this.add(AS_C_SCRIPT_ENGINE_REQUEST_CTX_FUNC).cast::<Ptr>() = request_ctx;
        *this.add(AS_C_SCRIPT_ENGINE_RETURN_CTX_FUNC).cast::<Ptr>() = return_ctx;
        *this
            .add(AS_C_SCRIPT_ENGINE_CTX_CALLBACK_PARAM)
            .cast::<Ptr>() = param;
        0i32
    }
}

// asCScriptEngine::RequestContext

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine14RequestContextEv")]
unsafe extern "C" fn as_c_script_engine_request_context(this: Ptr) -> Ptr {
    unsafe {
        if (!(*this.add(AS_C_SCRIPT_ENGINE_REQUEST_CTX_FUNC).cast::<Ptr>()).is_null()) {
            let mut ctx: Ptr = std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr, Ptr) -> Ptr>(
                *this.add(AS_C_SCRIPT_ENGINE_REQUEST_CTX_FUNC).cast::<Ptr>(),
            )(
                this,
                *this
                    .add(AS_C_SCRIPT_ENGINE_CTX_CALLBACK_PARAM)
                    .cast::<Ptr>(),
            );
            return ctx;
        }
        // As fallback we create a new context
        super::dispatch::c_script_engine_create_context(this)
    }
}

// asCScriptEngine::FindNewOwnerForSharedType

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine25FindNewOwnerForSharedTypeEP11asCTypeInfoP9asCModule")]
pub(crate) unsafe extern "C" fn as_c_script_engine_find_new_owner_for_shared_type(
    this: Ptr,
    mut in_type: Ptr,
    mut in_mod: Ptr,
) -> Ptr {
    unsafe {
        if (*in_type.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() != in_mod) {
            return *in_type.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>();
        }
        {
            let mut n: u32 = (0i32 as u32);
            'cycle_1: while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES))) {
                'body_1: {
                    // TODO: optimize: If the modules already stored the shared types separately, this would be quicker
                    let mut found_idx: i32 = 1i32.wrapping_neg();
                    let mut mod_value: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES), n))
                            .cast::<Ptr>();
                    if (mod_value == *in_type.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>()) {
                        break 'body_1;
                    }
                    if ((*in_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_ENUM) != 0u32) {
                        {
                            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
                            found_idx = array::Array::<Ptr>::index_of(
                                mod_value.add(AS_C_MODULE_ENUM_TYPES),
                                tmp.put(super::as_typeinfo::cast_to_enum_type(in_type)),
                            );
                        }
                    } else {
                        if ((*in_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TYPEDEF)
                            != 0u32)
                        {
                            {
                                let mut tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                found_idx = array::Array::<Ptr>::index_of(
                                    mod_value.add(AS_C_MODULE_TYPE_DEFS),
                                    tmp_2.put(super::as_typeinfo::cast_to_typedef_type(in_type)),
                                );
                            }
                        } else {
                            if ((*in_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_FUNCDEF)
                                != 0u32)
                            {
                                {
                                    let mut tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                    found_idx = array::Array::<Ptr>::index_of(
                                        mod_value.add(AS_C_MODULE_FUNC_DEFS),
                                        tmp_3
                                            .put(super::as_typeinfo::cast_to_funcdef_type(in_type)),
                                    );
                                }
                            } else {
                                {
                                    let mut tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                    found_idx = array::Array::<Ptr>::index_of(
                                        mod_value.add(AS_C_MODULE_CLASS_TYPES),
                                        tmp_4.put(super::as_typeinfo::cast_to_object_type(in_type)),
                                    );
                                }
                            }
                        }
                    }
                    if (found_idx >= 0i32) {
                        *in_type.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() = mod_value;
                        break 'cycle_1;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        *in_type.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>()
    }
}

// asCScriptEngine::FindNewOwnerForSharedFunc

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine25FindNewOwnerForSharedFuncEP17asCScriptFunctionP9asCModule")]
pub(crate) unsafe extern "C" fn as_c_script_engine_find_new_owner_for_shared_func(
    this: Ptr,
    mut in_func: Ptr,
    mut in_mod: Ptr,
) -> Ptr {
    unsafe {
        if (*in_func.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>() != in_mod) {
            return *in_func.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>();
        }
        {
            let mut n: u32 = (0i32 as u32);
            'cycle_1: while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES))) {
                'body_1: {
                    // TODO: optimize: If the modules already stored the shared types separately, this would be quicker
                    let mut found_idx: i32 = 1i32.wrapping_neg();
                    let mut mod_value: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES), n))
                            .cast::<Ptr>();
                    if (mod_value == *in_func.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>()) {
                        break 'body_1;
                    }
                    found_idx = array::Array::<Ptr>::index_of(
                        mod_value.add(AS_C_MODULE_SCRIPT_FUNCTIONS),
                        (&raw mut in_func).cast::<u8>(),
                    );
                    if (found_idx >= 0i32) {
                        *in_func.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>() = mod_value;
                        break 'cycle_1;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        *in_func.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>()
    }
}

// asCScriptEngine::ReturnContext

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine13ReturnContextEP16asIScriptContext")]
unsafe extern "C" fn as_c_script_engine_return_context(this: Ptr, mut ctx: Ptr) {
    unsafe {
        if (!(*this.add(AS_C_SCRIPT_ENGINE_RETURN_CTX_FUNC).cast::<Ptr>()).is_null()) {
            std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr, Ptr, Ptr) -> ()>(
                *this.add(AS_C_SCRIPT_ENGINE_RETURN_CTX_FUNC).cast::<Ptr>(),
            )(
                this,
                ctx,
                *this
                    .add(AS_C_SCRIPT_ENGINE_CTX_CALLBACK_PARAM)
                    .cast::<Ptr>(),
            );
            return;
        }
        // As fallback we just release the context
        if (!ctx.is_null()) {
            super::dispatch::i_script_context_release(ctx);
        }
    }
}

// asCScriptEngine::AddRef

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine6AddRefEv")]
unsafe extern "C" fn as_c_script_engine_add_ref(this: Ptr) -> i32 {
    unsafe { (super::as_atomic::increment(this.add(AS_C_SCRIPT_ENGINE_REF_COUNT)) as i32) }
}

// asCScriptEngine::Release

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine7ReleaseEv")]
unsafe extern "C" fn as_c_script_engine_release(this: Ptr) -> i32 {
    unsafe {
        let mut r: i32 =
            (super::as_atomic::decrement(this.add(AS_C_SCRIPT_ENGINE_REF_COUNT)) as i32);
        if (r == 0i32) {
            // It is possible that some function will temporarily increment the engine ref count
            // during clean-up for example while destroying the objects in the garbage collector.
            if (!(*this.add(AS_C_SCRIPT_ENGINE_IN_DESTRUCTOR).cast::<bool>())) {
                let mut tmp: Ptr = this;
                super::dynamic::release_engine(this);
                as_memory::release(tmp);
            }
            return 0i32;
        }
        r
    }
}

// asCScriptEngine::ShutDownAndRelease

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine18ShutDownAndReleaseEv")]
unsafe extern "C" fn as_c_script_engine_shut_down_and_release(this: Ptr) -> i32 {
    unsafe {
        // Do a full garbage collection cycle to clean up any object that may still hold on to the engine
        super::dispatch::c_script_engine_garbage_collect(this);
        // Set the flag that the engine is being shutdown now. This will speed up
        // the process, and will also allow the engine to warn about invalid calls
        *this.add(AS_C_SCRIPT_ENGINE_SHUTTING_DOWN).cast::<bool>() = true;
        // Clear the context callbacks. If new context's are needed for the clean-up the engine will take care of this itself.
        // Context callbacks are normally used for pooling contexts, and if we allow new contexts to be created without being
        // immediately destroyed afterwards it means the engine's refcount will increase. This is turn may cause memory access
        // violations later on when the pool releases its contexts.
        super::dispatch::c_script_engine_set_context_callbacks(
            this,
            null_mut::<u8>(),
            null_mut::<u8>(),
            null_mut::<u8>(),
        );
        // The modules must be deleted first, as they may use
        // object types from the config groups
        {
            let mut n: u32 = array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES));
            while ({
                let previous = n;
                n = n.wrapping_sub(1u32);
                previous
            } > (0i32 as u32))
            {
                if (!(*(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES), n))
                    .cast::<Ptr>())
                .is_null())
                {
                    super::dispatch::c_module_discard(
                        *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES), n))
                            .cast::<Ptr>(),
                    );
                }
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES), (0i32 as u32));
        // Do another full garbage collection to destroy the object types/functions
        // that may have been placed in the gc when destroying the modules
        super::dispatch::c_script_engine_garbage_collect(this);
        // Do another sweep to delete discarded modules, that may not have
        // been deleted earlier due to still having external references
        self::as_c_script_engine_delete_discarded_modules(this);
        // If the application hasn't registered GC behaviours for all types
        // that can form circular references with script types, then there
        // may still be objects in the GC.
        ffi::as_c_garbage_collector_report_and_release_undestroyed_objects(
            this.add(AS_C_SCRIPT_ENGINE_GC),
        );
        // Release the engine reference
        super::dispatch::c_script_engine_release(this)
    }
}

// asCScriptEngine::AddNameSpace

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine12AddNameSpaceEPKc")]
pub(crate) unsafe extern "C" fn as_c_script_engine_add_name_space(this: Ptr, mut name: Ptr) -> Ptr {
    unsafe {
        // First check if it doesn't exist already
        let mut ns: Ptr = self::as_c_script_engine_find_name_space(this, name);
        if (!ns.is_null()) {
            return ns;
        }
        ns = {
            let placement = as_memory::allocate(24u64);
            super::records::named::<24, 0>(placement);
            placement
        };
        if ns.is_null() {
            // Out of memory
            return null_mut::<u8>();
        }
        super::as_string::assign_c(ns.add(AS_S_NAME_SPACE_NAME), name);
        array::Array::<Ptr>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
            (&raw mut ns).cast::<u8>(),
        );
        ns
    }
}

// asCScriptEngine::FindNameSpace

// internal
#[unsafe(export_name = "_ZNK15asCScriptEngine13FindNameSpaceEPKc")]
pub(crate) unsafe extern "C" fn as_c_script_engine_find_name_space(
    this: Ptr,
    mut name: Ptr,
) -> Ptr {
    unsafe {
        // TODO: optimize: Improve linear search
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_NAME_SPACES))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_NAME_SPACES), n))
                            .cast::<Ptr>())
                        .add(AS_S_NAME_SPACE_NAME),
                        name,
                    )) {
                        return *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_NAME_SPACES),
                            n,
                        ))
                        .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        null_mut::<u8>()
    }
}

// asCScriptEngine::GetDefaultNamespace

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine19GetDefaultNamespaceEv")]
unsafe extern "C" fn as_c_script_engine_get_default_namespace(this: Ptr) -> Ptr {
    unsafe {
        super::as_string::address(
            (*this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>())
                .add(AS_S_NAME_SPACE_NAME),
        )
    }
}

// asCScriptEngine::SetDefaultNamespace

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine19SetDefaultNamespaceEPKc")]
unsafe extern "C" fn as_c_script_engine_set_default_namespace(
    this: Ptr,
    mut name_space: Ptr,
) -> i32 {
    unsafe {
        if name_space.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"SetDefaultNamespace"),
                name_space,
                null_mut::<u8>(),
            );
        }
        let mut ns_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let ns = ns_storage.create(|dst| {
            super::as_string::from_c(dst, name_space);
        });
        if (super::as_string::ne_c(ns, c_text(c""))) {
            // Make sure the namespace is composed of alternating identifier and ::
            let mut pos: u64 = (0i32 as u64);
            let mut expect_identifier: bool = true;
            let mut len: u64 = 0u64;
            let mut t: u32 = TT_IDENTIFIER;
            while (pos < super::as_string::length(ns)) {
                {
                    t = as_tokenizer::read(
                        this.add(AS_C_SCRIPT_ENGINE_TOK),
                        super::as_string::address(ns).wrapping_offset(pos as isize),
                        super::as_string::length(ns).wrapping_sub(pos),
                        (&raw mut len).cast::<u8>(),
                    );
                    if ((expect_identifier && ((t as i32) != (TT_IDENTIFIER as i32)))
                        || (!expect_identifier && ((t as i32) != (TT_SCOPE as i32))))
                    {
                        return self::as_c_script_engine_config_error(
                            this,
                            AS_INVALID_DECLARATION,
                            c_text(c"SetDefaultNamespace"),
                            name_space,
                            null_mut::<u8>(),
                        );
                    }
                    // Make sure parent namespaces are registred in case of nested namespaces
                    if expect_identifier {
                        {
                            let mut tmp =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            self::as_c_script_engine_add_name_space(
                                this,
                                super::as_string::address(tmp.create(|dst| {
                                    super::as_string::slice(
                                        dst,
                                        ns,
                                        (0i32 as u64),
                                        pos.wrapping_add(len),
                                    );
                                })),
                            );
                        }
                    }
                    expect_identifier = !expect_identifier;
                }
                pos = pos.wrapping_add(len);
            }
            // If the namespace ends with :: then strip it off
            if ((t as i32) == (TT_SCOPE as i32)) {
                super::as_string::set_length(
                    ns,
                    super::as_string::length(ns).wrapping_sub(2i32 as u64),
                );
            }
        }
        *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>() =
            self::as_c_script_engine_add_name_space(this, super::as_string::address(ns));
        0i32
    }
}

// asCScriptEngine::SetUserData

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine11SetUserDataEPvm")]
unsafe extern "C" fn as_c_script_engine_set_user_data(
    this: Ptr,
    mut data: Ptr,
    mut type_value: u64,
) -> Ptr {
    unsafe {
        super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        // It is not intended to store a lot of different types of userdata,
        // so a more complex structure like a associative map would just have
        // more overhead than a simple array.
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_USER_DATA))) {
                {
                    if (*(array::Array::<u64>::at(this.add(AS_C_SCRIPT_ENGINE_USER_DATA), n))
                        .cast::<u64>()
                        == type_value)
                    {
                        let mut old_data: Ptr = (*(array::Array::<u64>::at(
                            this.add(AS_C_SCRIPT_ENGINE_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>() as Ptr);
                        *(array::Array::<u64>::at(
                            this.add(AS_C_SCRIPT_ENGINE_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>() = (data as u64);
                        super::as_thread::release_write(
                            this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return old_data;
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        array::Array::<u64>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_USER_DATA),
            (&raw mut type_value).cast::<u8>(),
        );
        {
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            array::Array::<u64>::push_last(
                this.add(AS_C_SCRIPT_ENGINE_USER_DATA),
                tmp.put(data as u64),
            );
        }
        super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        null_mut::<u8>()
    }
}

// asCScriptEngine::GetUserData

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine11GetUserDataEm")]
unsafe extern "C" fn as_c_script_engine_get_user_data(this: Ptr, mut type_value: u64) -> Ptr {
    unsafe {
        super::as_thread::shared(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_USER_DATA))) {
                {
                    if (*(array::Array::<u64>::at(this.add(AS_C_SCRIPT_ENGINE_USER_DATA), n))
                        .cast::<u64>()
                        == type_value)
                    {
                        super::as_thread::release_read(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
                        return (*(array::Array::<u64>::at(
                            this.add(AS_C_SCRIPT_ENGINE_USER_DATA),
                            n.wrapping_add(1i32 as u32),
                        ))
                        .cast::<u64>() as Ptr);
                    }
                }
                n = n.wrapping_add(2i32 as u32);
            }
        }
        super::as_thread::release_read(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        null_mut::<u8>()
    }
}

// asCScriptEngine::SetMessageCallback

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine18SetMessageCallbackERK10asSFuncPtrPvj")]
unsafe extern "C" fn as_c_script_engine_set_message_callback(
    this: Ptr,
    mut callback: Ptr,
    mut obj: Ptr,
    mut call_conv: u32,
) -> i32 {
    unsafe {
        *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>() = true;
        *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ).cast::<Ptr>() = obj;
        let mut is_obj: bool = false;
        if (((call_conv == AS_CALL_GENERIC) || (call_conv == AS_CALL_THISCALL_OBJFIRST))
            || (call_conv == AS_CALL_THISCALL_OBJLAST))
        {
            *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>() = false;
            return AS_NOT_SUPPORTED;
        }
        if (call_conv >= AS_CALL_THISCALL) {
            is_obj = true;
            if obj.is_null() {
                *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>() = false;
                return AS_INVALID_ARG;
            }
        }
        let mut r: i32 = ffi::detect_calling_convention(
            is_obj,
            callback,
            (call_conv as i32),
            null_mut::<u8>(),
            this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC),
        );
        if (r < 0i32) {
            *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>() = false;
        }
        r
    }
}

// asCScriptEngine::ClearMessageCallback

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine20ClearMessageCallbackEv")]
unsafe extern "C" fn as_c_script_engine_clear_message_callback(this: Ptr) -> i32 {
    unsafe {
        *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>() = false;
        0i32
    }
}

// asCScriptEngine::WriteMessage

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine12WriteMessageEPKcii10asEMsgTypeS1_")]
unsafe extern "C" fn as_c_script_engine_write_message(
    this: Ptr,
    mut section: Ptr,
    mut row: i32,
    mut col: i32,
    mut type_value: u32,
    mut message: Ptr,
) -> i32 {
    unsafe {
        // Validate input parameters
        if (section.is_null() || message.is_null()) {
            return AS_INVALID_ARG;
        }
        // If there is no callback then there's nothing to do
        if (!(*this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>())) {
            return 0i32;
        }
        // If a pre-message has been set, then write that first
        if (*this
            .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE)
            .add(PRE_MESSAGE_T_IS_SET)
            .cast::<bool>())
        {
            let mut msg_storage = std::pin::pin!(Storage::<32>::new(None));
            let msg = msg_storage.create(|dst| {
                zero_bytes(dst, 32);
            });
            *msg.add(AS_S_MESSAGE_INFO_SECTION).cast::<Ptr>() = super::as_string::address(
                this.add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE)
                    .add(PRE_MESSAGE_T_SCRIPTNAME),
            );
            *msg.add(AS_S_MESSAGE_INFO_ROW).cast::<i32>() = *this
                .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE)
                .add(PRE_MESSAGE_T_R)
                .cast::<i32>();
            *msg.add(AS_S_MESSAGE_INFO_COL).cast::<i32>() = *this
                .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE)
                .add(PRE_MESSAGE_T_C)
                .cast::<i32>();
            *msg.add(AS_S_MESSAGE_INFO_TYPE).cast::<u32>() = AS_MSGTYPE_INFORMATION;
            *msg.add(AS_S_MESSAGE_INFO_MESSAGE).cast::<Ptr>() = super::as_string::address(
                this.add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE)
                    .add(PRE_MESSAGE_T_MESSAGE),
            );
            if ((*this
                .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC)
                .add(AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV)
                .cast::<u32>() as i32)
                < (ICC_THISCALL as i32))
            {
                self::as_c_script_engine_call_global_function(
                    this,
                    msg,
                    *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ).cast::<Ptr>(),
                    this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC),
                    null_mut::<u8>(),
                );
            } else {
                ffi::as_c_script_engine_call_object_method(
                    this,
                    *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ).cast::<Ptr>(),
                    msg,
                    this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC),
                    null_mut::<u8>(),
                );
            }
            *this
                .add(AS_C_SCRIPT_ENGINE_PRE_MESSAGE)
                .add(PRE_MESSAGE_T_IS_SET)
                .cast::<bool>() = false;
        }
        // Write the message to the callback
        let mut msg_2_storage = std::pin::pin!(Storage::<32>::new(None));
        let msg_2 = msg_2_storage.create(|dst| {
            zero_bytes(dst, 32);
        });
        *msg_2.add(AS_S_MESSAGE_INFO_SECTION).cast::<Ptr>() = section;
        *msg_2.add(AS_S_MESSAGE_INFO_ROW).cast::<i32>() = row;
        *msg_2.add(AS_S_MESSAGE_INFO_COL).cast::<i32>() = col;
        *msg_2.add(AS_S_MESSAGE_INFO_TYPE).cast::<u32>() = type_value;
        *msg_2.add(AS_S_MESSAGE_INFO_MESSAGE).cast::<Ptr>() = message;
        if ((*this
            .add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC)
            .add(AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV)
            .cast::<u32>() as i32)
            < (ICC_THISCALL as i32))
        {
            self::as_c_script_engine_call_global_function(
                this,
                msg_2,
                *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ).cast::<Ptr>(),
                this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC),
                null_mut::<u8>(),
            );
        } else {
            ffi::as_c_script_engine_call_object_method(
                this,
                *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_OBJ).cast::<Ptr>(),
                msg_2,
                this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK_FUNC),
                null_mut::<u8>(),
            );
        }
        0i32
    }
}

// asCScriptEngine::SetJITCompiler
#[unsafe(export_name = "_ZN15asCScriptEngine14SetJITCompilerEP14asIJITCompiler")]
unsafe extern "C" fn as_c_script_engine_set_jit_compiler(this: Ptr, mut compiler: Ptr) -> i32 {
    unsafe {
        *this.add(AS_C_SCRIPT_ENGINE_JIT_COMPILER).cast::<Ptr>() = compiler;
        AS_SUCCESS
    }
}

// asCScriptEngine::GetJITCompiler
#[unsafe(export_name = "_ZNK15asCScriptEngine14GetJITCompilerEv")]
unsafe extern "C" fn as_c_script_engine_get_jit_compiler(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_C_SCRIPT_ENGINE_JIT_COMPILER).cast::<Ptr>() }
}

// asCScriptEngine::ParseToken

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine10ParseTokenEPKcmPj")]
unsafe extern "C" fn as_c_script_engine_parse_token(
    this: Ptr,
    mut string: Ptr,
    mut string_length: u64,
    mut token_length: Ptr,
) -> u32 {
    unsafe {
        if (string_length == (0i32 as u64)) {
            string_length = super::records::length(string);
        }
        let mut len: u64 = 0u64;
        let mut tc: u32 = 0u32;
        super::as_tokenizer::get(
            this.add(AS_C_SCRIPT_ENGINE_TOK),
            string,
            string_length,
            (&raw mut len).cast::<u8>(),
            (&raw mut tc).cast::<u8>(),
        );
        if (!token_length.is_null()) {
            *token_length.cast::<u32>() = (len as u32);
        }
        tc
    }
}

// asCScriptEngine::GetModule

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine9GetModuleEPKc10asEGMFlags")]
unsafe extern "C" fn as_c_script_engine_get_module(
    this: Ptr,
    mut module: Ptr,
    mut flag: u32,
) -> Ptr {
    unsafe {
        let mut mod_value: Ptr = self::as_c_script_engine_get_module_2(this, module, false);
        if ((flag as i32) == (AS_GM_ALWAYS_CREATE as i32)) {
            if !mod_value.is_null() {
                super::dispatch::c_module_discard(mod_value);
            }
            return self::as_c_script_engine_get_module_2(this, module, true);
        }
        if (mod_value.is_null() && ((flag as i32) == (AS_GM_CREATE_IF_NOT_EXISTS as i32))) {
            return self::as_c_script_engine_get_module_2(this, module, true);
        }
        mod_value
    }
}

// asCScriptEngine::DiscardModule

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine13DiscardModuleEPKc")]
unsafe extern "C" fn as_c_script_engine_discard_module(this: Ptr, mut module: Ptr) -> i32 {
    unsafe {
        let mut mod_value: Ptr = self::as_c_script_engine_get_module_2(this, module, false);
        if mod_value.is_null() {
            return AS_NO_MODULE;
        }
        super::dispatch::c_module_discard(mod_value);
        0i32
    }
}

// asCScriptEngine::GetModuleCount

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine14GetModuleCountEv")]
unsafe extern "C" fn as_c_script_engine_get_module_count(this: Ptr) -> u32 {
    unsafe {
        super::as_thread::shared(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        let mut length: u32 = array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES));
        super::as_thread::release_read(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        length
    }
}

// asCScriptEngine::GetModuleByIndex

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine16GetModuleByIndexEj")]
unsafe extern "C" fn as_c_script_engine_get_module_by_index(this: Ptr, mut index: u32) -> Ptr {
    unsafe {
        let mut mod_value: Ptr = null_mut::<u8>();
        super::as_thread::shared(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        if (index < array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES))) {
            mod_value =
                *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES), index))
                    .cast::<Ptr>();
        }
        super::as_thread::release_read(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        mod_value
    }
}

// asCScriptEngine::GetFactoryIdByDecl

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine18GetFactoryIdByDeclEPK13asCObjectTypePKc")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_factory_id_by_decl(
    this: Ptr,
    mut ot: Ptr,
    mut decl: Ptr,
) -> i32 {
    unsafe {
        let mut mod_value: Ptr = null_mut::<u8>();
        // Is this a script class?
        if (((*ot.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SCRIPT_OBJECT) != 0u32)
            && (*ot.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() > 0i32))
        {
            mod_value = *((*(array::Array::<Ptr>::at(
                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*(array::Array::<i32>::at(
                    ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                    (0i32 as u32),
                ))
                .cast::<i32>() as u32),
            ))
            .cast::<Ptr>())
            .add(AS_C_SCRIPT_FUNCTION_MODULE))
            .cast::<Ptr>();
        }
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, mod_value);
        });
        // Don't write parser errors to the message callback
        *bld.add(AS_C_BUILDER_SILENT).cast::<bool>() = true;
        let mut func_storage =
            std::pin::pin!(Storage::<344>::new(Some(super::dynamic::release_function)));
        let func = func_storage.create(|dst| {
            ffi::init_as_c_script_function(dst, this, mod_value, AS_FUNC_DUMMY);
        });
        let mut r: i32 = super::as_builder::as_c_builder_parse_function_declaration(
            bld,
            null_mut::<u8>(),
            decl,
            func,
            false,
            null_mut::<u8>(),
            null_mut::<u8>(),
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            NULL,
            NULL,
        );
        if (r < 0i32) {
            return AS_INVALID_DECLARATION;
        }
        // Search for matching factory function
        let mut id: i32 = 1i32.wrapping_neg();
        {
            let mut n: u32 = (0i32 as u32);
            'cycle_1: while (n < array::get_length(
                ot.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
            )) {
                {
                    let mut f: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*(array::Array::<i32>::at(
                            ot.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                            n,
                        ))
                        .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>();
                    if super::as_scriptfunction::as_c_script_function_is_signature_equal(f, func) {
                        id = *(array::Array::<i32>::at(
                            ot.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                            n,
                        ))
                        .cast::<i32>();
                        break 'cycle_1;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        if (id == 1i32.wrapping_neg()) {
            return AS_NO_FUNCTION;
        }
        id
    }
}

// asCScriptEngine::GetMethodIdByDecl

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine17GetMethodIdByDeclEPK13asCObjectTypePKcP9asCModule")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_method_id_by_decl(
    this: Ptr,
    mut ot: Ptr,
    mut decl: Ptr,
    mut mod_value: Ptr,
) -> i32 {
    unsafe {
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, mod_value);
        });
        // Don't write parser errors to the message callback
        *bld.add(AS_C_BUILDER_SILENT).cast::<bool>() = true;
        let mut func_storage =
            std::pin::pin!(Storage::<344>::new(Some(super::dynamic::release_function)));
        let func = func_storage.create(|dst| {
            ffi::init_as_c_script_function(dst, this, mod_value, AS_FUNC_DUMMY);
        });
        // Set the object type so that the signature can be properly compared
        // This cast is OK, it will only be used for comparison
        *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() = ot;
        super::dispatch::c_type_info_add_ref_internal(
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
        );
        let mut r: i32 = super::as_builder::as_c_builder_parse_function_declaration(
            bld,
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
            decl,
            func,
            false,
            NULL,
            NULL,
            NULL,
            NULL,
            NULL,
        );
        if (r < 0i32) {
            return AS_INVALID_DECLARATION;
        }
        // Search script functions for matching interface
        let mut id: i32 = 1i32.wrapping_neg();
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(ot.add(AS_C_OBJECT_TYPE_METHODS))) {
                {
                    if (super::as_scriptfunction::as_c_script_function_is_signature_equal(
                        func,
                        *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (*(array::Array::<i32>::at(ot.add(AS_C_OBJECT_TYPE_METHODS), n))
                                .cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>(),
                    )) {
                        if (id == 1i32.wrapping_neg()) {
                            id = *(array::Array::<i32>::at(ot.add(AS_C_OBJECT_TYPE_METHODS), n))
                                .cast::<i32>();
                        } else {
                            return AS_MULTIPLE_FUNCTIONS;
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        if (id == 1i32.wrapping_neg()) {
            return AS_NO_FUNCTION;
        }
        id
    }
}

// asCScriptEngine::GetFunctionDeclaration

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine22GetFunctionDeclarationEi")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_function_declaration(
    output: Ptr,
    this: Ptr,
    mut func_id: i32,
) -> Ptr {
    unsafe {
        let mut str_value_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let str_value = str_value_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut func: Ptr = self::as_c_script_engine_get_script_function(this, func_id);
        if (!func.is_null()) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                super::as_string::assign_move(
                    str_value,
                    tmp.create(|dst| {
                        super::as_scriptfunction::as_c_script_function_get_declaration_str(
                            dst, func, true, false, false,
                        );
                    }),
                );
            }
        }
        super::as_string::take(output, str_value);
        output
    }
}

// asCScriptEngine::GetScriptFunction

// internal
#[unsafe(export_name = "_ZNK15asCScriptEngine17GetScriptFunctionEi")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_script_function(
    this: Ptr,
    mut func_id: i32,
) -> Ptr {
    unsafe {
        if ((func_id < 0i32)
            || (func_id
                >= (array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS)) as i32)))
        {
            return null_mut::<u8>();
        }
        *(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (func_id as u32),
        ))
        .cast::<Ptr>()
    }
}

// asCScriptEngine::CreateContext

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine13CreateContextEv")]
unsafe extern "C" fn as_c_script_engine_create_context(this: Ptr) -> Ptr {
    unsafe {
        let mut ctx: Ptr = null_mut::<u8>();
        self::as_c_script_engine_create_context_2(this, (&raw mut ctx).cast::<u8>(), false);
        ctx
    }
}

// asCScriptEngine::CreateContext

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine13CreateContextEPP16asIScriptContextb")]
pub(crate) unsafe extern "C" fn as_c_script_engine_create_context_2(
    this: Ptr,
    mut context: Ptr,
    mut is_internal: bool,
) -> i32 {
    unsafe {
        *context.cast::<Ptr>() = {
            let placement = as_memory::allocate(576u64);
            ffi::init_as_c_context(placement, this, !is_internal);
            placement
        };
        if (*context.cast::<Ptr>()).is_null() {
            return AS_OUT_OF_MEMORY;
        }
        // We need to make sure the engine has been
        // prepared before any context is executed
        self::as_c_script_engine_prepare_engine(this);
        0i32
    }
}

// asCScriptEngine::RegisterObjectProperty

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine22RegisterObjectPropertyEPKcS1_iib")]
unsafe extern "C" fn as_c_script_engine_register_object_property(
    this: Ptr,
    mut obj: Ptr,
    mut declaration: Ptr,
    mut byte_offset: i32,
    mut composite_offset: i32,
    mut is_composite_indirect: bool,
) -> i32 {
    unsafe {
        let mut r: i32 = 0i32;
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        r = super::as_builder::as_c_builder_parse_data_type(
            bld,
            obj,
            dt,
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            false,
        );
        if (r < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                r,
                c_text(c"RegisterObjectProperty"),
                obj,
                declaration,
            );
        }
        if (super::as_datatype::info(dt).is_null()
            || (super::as_datatype::object_handle(dt)
                && !((super::dispatch::c_type_info_get_flags(super::as_datatype::info(dt))
                    & AS_OBJ_IMPLICIT_HANDLE)
                    != 0u32)))
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_OBJECT,
                c_text(c"RegisterObjectProperty"),
                obj,
                declaration,
            );
        }
        // Don't allow modifying generated template instances
        if ({
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            ((!super::as_datatype::info(dt).is_null()
                && ((*super::as_datatype::info(dt)
                    .add(AS_C_TYPE_INFO_FLAGS)
                    .cast::<u32>()
                    & AS_OBJ_TEMPLATE)
                    != 0u32))
                && array::Array::<Ptr>::exists(
                    this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                    tmp.put(super::as_typeinfo::cast_to_object_type(
                        super::as_datatype::info(dt),
                    )),
                ))
        }) {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_TYPE,
                c_text(c"RegisterObjectProperty"),
                obj,
                declaration,
            );
        }
        // Verify that the correct config group is used
        if super::as_configgroup::as_c_config_group_find_type(
            *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>(),
            super::as_string::address(super::as_datatype::info(dt).add(AS_C_TYPE_INFO_NAME)),
        )
        .is_null()
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_WRONG_CONFIG_GROUP,
                c_text(c"RegisterObjectProperty"),
                obj,
                declaration,
            );
        }
        let mut type_value_storage =
            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let type_value = type_value_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        if ({
            r = super::as_builder::as_c_builder_verify_property(
                bld,
                dt,
                declaration,
                name,
                type_value,
                null_mut::<u8>(),
            );
            r
        } < 0i32)
        {
            return self::as_c_script_engine_config_error(
                this,
                r,
                c_text(c"RegisterObjectProperty"),
                obj,
                declaration,
            );
        }
        // The VM currently only supports 16bit offsets
        // TODO: The VM needs to have support for 32bit offsets. Probably with a second ADDSi instruction
        // However, when implementing this it is necessary for the bytecode serialization to support
        // the switch between the instructions upon loading bytecode as the offset may not be the
        // same on all platforms
        if ((byte_offset > 32767i32) || (byte_offset < 32768i32.wrapping_neg())) {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterObjectProperty"),
                obj,
                declaration,
            );
        }
        // The composite offset must also obey the ADDSi restriction
        if ((composite_offset > 32767i32) || (composite_offset < 32768i32.wrapping_neg())) {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterObjectProperty"),
                obj,
                declaration,
            );
        }
        let mut prop: Ptr = {
            let placement = as_memory::allocate(64u64);
            super::records::init_object_property(placement);
            placement
        };
        if prop.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_OUT_OF_MEMORY,
                c_text(c"RegisterObjectProperty"),
                obj,
                declaration,
            );
        }
        super::as_string::assign_copy(prop.add(AS_C_OBJECT_PROPERTY_NAME), name);
        super::as_datatype::as_c_data_type_assign(prop.add(AS_C_OBJECT_PROPERTY_TYPE), type_value);
        *prop.add(AS_C_OBJECT_PROPERTY_BYTE_OFFSET).cast::<i32>() = byte_offset;
        *prop.add(AS_C_OBJECT_PROPERTY_IS_PRIVATE).cast::<bool>() = false;
        *prop.add(AS_C_OBJECT_PROPERTY_IS_PROTECTED).cast::<bool>() = false;
        *prop
            .add(AS_C_OBJECT_PROPERTY_COMPOSITE_OFFSET)
            .cast::<i32>() = composite_offset;
        *prop
            .add(AS_C_OBJECT_PROPERTY_IS_COMPOSITE_INDIRECT)
            .cast::<bool>() = is_composite_indirect;
        *prop.add(AS_C_OBJECT_PROPERTY_ACCESS_MASK).cast::<u32>() = *this
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK)
            .cast::<u32>();
        array::Array::<Ptr>::push_last(
            (super::as_typeinfo::cast_to_object_type(super::as_datatype::info(dt)))
                .add(AS_C_OBJECT_TYPE_PROPERTIES),
            (&raw mut prop).cast::<u8>(),
        );
        // Add references to types so they are not released too early
        if (!super::as_datatype::info(type_value).is_null()) {
            super::dispatch::c_type_info_add_ref_internal(super::as_datatype::info(type_value));
            // Add template instances to the config group
            if ({
                let mut tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                (((*super::as_datatype::info(type_value)
                    .add(AS_C_TYPE_INFO_FLAGS)
                    .cast::<u32>()
                    & AS_OBJ_TEMPLATE)
                    != 0u32)
                    && !(array::Array::<Ptr>::exists(
                        (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>())
                            .add(AS_C_CONFIG_GROUP_TYPES),
                        tmp_2.put(super::as_datatype::info(type_value)),
                    )))
            }) {
                {
                    let mut tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    array::Array::<Ptr>::push_last(
                        (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>())
                            .add(AS_C_CONFIG_GROUP_TYPES),
                        tmp_3.put(super::as_datatype::info(type_value)),
                    );
                }
            }
        }
        super::as_configgroup::as_c_config_group_add_references_for_type(
            *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>(),
            this,
            super::as_datatype::info(type_value),
        );
        AS_SUCCESS
    }
}

// asCScriptEngine::RegisterInterface

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine17RegisterInterfaceEPKc")]
unsafe extern "C" fn as_c_script_engine_register_interface(this: Ptr, mut name: Ptr) -> i32 {
    unsafe {
        if name.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_NAME,
                c_text(c"RegisterInterface"),
                null_mut::<u8>(),
                null_mut::<u8>(),
            );
        }
        // Verify if the name has been registered as a type already
        if ({
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            !(self::as_c_script_engine_get_registered_type(
                this,
                tmp.create(|dst| {
                    super::as_string::from_c(dst, name);
                }),
                *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            ))
            .is_null()
        }) {
            return AS_ALREADY_REGISTERED;
        }
        // Use builder to parse the datatype
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        let mut old_msg_callback: bool = *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>();
        *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>() = false;
        let mut r: i32 = super::as_builder::as_c_builder_parse_data_type(
            bld,
            name,
            dt,
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            false,
        );
        *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>() = old_msg_callback;
        if (r >= 0i32) {
            // If it is not in the defaultNamespace then the type was successfully parsed because
            // it is declared in a parent namespace which shouldn't be treated as an error
            if (!super::as_datatype::info(dt).is_null()
                && (*super::as_datatype::info(dt)
                    .add(AS_C_TYPE_INFO_NAME_SPACE)
                    .cast::<Ptr>()
                    == *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>()))
            {
                return self::as_c_script_engine_config_error(
                    this,
                    AS_ERROR,
                    c_text(c"RegisterInterface"),
                    name,
                    null_mut::<u8>(),
                );
            }
        }
        // Make sure the name is not a reserved keyword
        let mut token_len: u64 = 0u64;
        let mut token: i32 = (as_tokenizer::read(
            this.add(AS_C_SCRIPT_ENGINE_TOK),
            name,
            super::records::length(name),
            (&raw mut token_len).cast::<u8>(),
        ) as i32);
        if ((token != (TT_IDENTIFIER as i32)) || (super::records::length(name) != token_len)) {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_NAME,
                c_text(c"RegisterInterface"),
                name,
                null_mut::<u8>(),
            );
        }
        r = super::as_builder::as_c_builder_check_name_conflict(
            bld,
            name,
            null_mut::<u8>(),
            null_mut::<u8>(),
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
        );
        if (r < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                AS_NAME_TAKEN,
                c_text(c"RegisterInterface"),
                name,
                null_mut::<u8>(),
            );
        }
        // Register the object type for the interface
        let mut st: Ptr = {
            let placement = as_memory::allocate(488u64);
            ffi::init_as_c_object_type(placement, this);
            placement
        };
        if st.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_OUT_OF_MEMORY,
                c_text(c"RegisterInterface"),
                name,
                null_mut::<u8>(),
            );
        }
        *st.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() =
            ((((AS_OBJ_REF as i32) | (AS_OBJ_SCRIPT_OBJECT as i32)) | (AS_OBJ_SHARED as i32))
                as u32);
        *st.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() = 0i32;
        super::as_string::assign_c(st.add(AS_C_TYPE_INFO_NAME), name);
        *st.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() =
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>();
        // Use the default script class behaviours
        *st.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
            .cast::<i32>() = 0i32;
        *st.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
            .cast::<i32>() = *this
            .add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS)
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
            .cast::<i32>();
        super::as_scriptfunction::as_c_script_function_add_ref_internal(
            *(array::Array::<Ptr>::at(
                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*st.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>(),
        );
        *st.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
            .cast::<i32>() = *this
            .add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS)
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
            .cast::<i32>();
        super::as_scriptfunction::as_c_script_function_add_ref_internal(
            *(array::Array::<Ptr>::at(
                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*st.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>(),
        );
        *st.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_COPY)
            .cast::<i32>() = 0i32;
        {
            let mut tmp_2 =
                std::pin::pin!(Storage::<32>::new(Some(super::map::Qualified::destroy)));
            super::map::Map::<super::map::Qualified, Ptr>::insert(
                this.add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES),
                tmp_2.create(|dst| {
                    super::map::Qualified::init_pair(
                        dst,
                        *st.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                        st.add(AS_C_TYPE_INFO_NAME),
                    );
                }),
                (&raw mut st).cast::<u8>(),
            );
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES),
            (&raw mut st).cast::<u8>(),
        );
        array::Array::<Ptr>::push_last(
            (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>())
                .add(AS_C_CONFIG_GROUP_TYPES),
            (&raw mut st).cast::<u8>(),
        );
        super::dispatch::c_script_engine_get_type_id_by_decl(this, name)
    }
}

// asCScriptEngine::RegisterInterfaceMethod

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine23RegisterInterfaceMethodEPKcS1_")]
unsafe extern "C" fn as_c_script_engine_register_interface_method(
    this: Ptr,
    mut intf: Ptr,
    mut declaration: Ptr,
) -> i32 {
    unsafe {
        // Verify that the correct config group is set.
        if super::as_configgroup::as_c_config_group_find_type(
            *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>(),
            intf,
        )
        .is_null()
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_WRONG_CONFIG_GROUP,
                c_text(c"RegisterInterfaceMethod"),
                intf,
                declaration,
            );
        }
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        let mut r: i32 = super::as_builder::as_c_builder_parse_data_type(
            bld,
            intf,
            dt,
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            false,
        );
        if (r < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                r,
                c_text(c"RegisterInterfaceMethod"),
                intf,
                declaration,
            );
        }
        let mut func: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(placement, this, null_mut::<u8>(), AS_FUNC_INTERFACE);
            placement
        };
        if func.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_OUT_OF_MEMORY,
                c_text(c"RegisterInterfaceMethod"),
                intf,
                declaration,
            );
        }
        *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() =
            super::as_typeinfo::cast_to_object_type(super::as_datatype::info(dt));
        super::dispatch::c_type_info_add_ref_internal(
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
        );
        r = super::as_builder::as_c_builder_parse_function_declaration(
            bld,
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
            declaration,
            func,
            false,
            NULL,
            NULL,
            NULL,
            NULL,
            NULL,
        );
        if (r < 0i32) {
            *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
            {
                let mut tmp: Ptr = func;
                super::dynamic::release_function(func);
                as_memory::release(tmp);
            }
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_DECLARATION,
                c_text(c"RegisterInterfaceMethod"),
                intf,
                declaration,
            );
        }
        // Check name conflicts
        r = super::as_builder::as_c_builder_check_name_conflict_member(
            bld,
            super::as_datatype::info(dt),
            super::as_string::address(func.add(AS_C_SCRIPT_FUNCTION_NAME)),
            null_mut::<u8>(),
            null_mut::<u8>(),
            false,
        );
        if (r < 0i32) {
            *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
            {
                let mut tmp_2: Ptr = func;
                super::dynamic::release_function(func);
                as_memory::release(tmp_2);
            }
            return self::as_c_script_engine_config_error(
                this,
                AS_NAME_TAKEN,
                c_text(c"RegisterInterfaceMethod"),
                intf,
                declaration,
            );
        }
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
            self::as_c_script_engine_get_next_script_function_id(this);
        self::as_c_script_engine_add_script_function(this, func);
        // The index into the interface's vftable chunk should be
        // its index in the methods array.
        *func.add(AS_C_SCRIPT_FUNCTION_VF_TABLE_IDX).cast::<i32>() = (array::get_length(
            (*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                .add(AS_C_OBJECT_TYPE_METHODS),
        ) as i32);
        array::Array::<i32>::push_last(
            (*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                .add(AS_C_OBJECT_TYPE_METHODS),
            func.add(AS_C_SCRIPT_FUNCTION_ID),
        );
        super::as_scriptfunction::as_c_script_function_compute_signature_id(func);
        super::as_configgroup::as_c_config_group_add_references_for_func(
            *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>(),
            this,
            func,
        );
        // Return function id as success
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>()
    }
}

// asCScriptEngine::RegisterObjectType
#[unsafe(export_name = "_ZN15asCScriptEngine18RegisterObjectTypeEPKcij")]
unsafe extern "C" fn as_c_script_engine_register_object_type(
    this: Ptr,
    mut name: Ptr,
    mut byte_size: i32,
    mut flags: u32,
) -> i32 {
    unsafe {
        let mut r: i32 = 0i32;
        *this.add(AS_C_SCRIPT_ENGINE_IS_PREPARED).cast::<bool>() = false;
        // Verify flags
        // Must have either asOBJ_REF or asOBJ_VALUE
        if ((flags & AS_OBJ_REF) != 0u32) {
            // Can optionally have the asOBJ_GC, asOBJ_NOHANDLE, asOBJ_SCOPED, or asOBJ_TEMPLATE flag set, but nothing else
            if ((flags
                & (!(((((((AS_OBJ_REF as i32) | (AS_OBJ_GC as i32)) | (AS_OBJ_NOHANDLE as i32))
                    | (AS_OBJ_SCOPED as i32))
                    | (AS_OBJ_TEMPLATE as i32))
                    | (AS_OBJ_NOCOUNT as i32))
                    | (AS_OBJ_IMPLICIT_HANDLE as i32)) as u32))
                != 0u32)
            {
                return self::as_c_script_engine_config_error(
                    this,
                    AS_INVALID_ARG,
                    c_text(c"RegisterObjectType"),
                    name,
                    null_mut::<u8>(),
                );
            }
            // flags are exclusive
            if (((flags & AS_OBJ_GC) != 0u32)
                && ((flags
                    & ((((AS_OBJ_NOHANDLE as i32) | (AS_OBJ_SCOPED as i32))
                        | (AS_OBJ_NOCOUNT as i32)) as u32))
                    != 0u32))
            {
                return self::as_c_script_engine_config_error(
                    this,
                    AS_INVALID_ARG,
                    c_text(c"RegisterObjectType"),
                    name,
                    null_mut::<u8>(),
                );
            }
            if (((flags & AS_OBJ_NOHANDLE) != 0u32)
                && ((flags
                    & (((((AS_OBJ_GC as i32) | (AS_OBJ_SCOPED as i32)) | (AS_OBJ_NOCOUNT as i32))
                        | (AS_OBJ_IMPLICIT_HANDLE as i32)) as u32))
                    != 0u32))
            {
                return self::as_c_script_engine_config_error(
                    this,
                    AS_INVALID_ARG,
                    c_text(c"RegisterObjectType"),
                    name,
                    null_mut::<u8>(),
                );
            }
            if (((flags & AS_OBJ_SCOPED) != 0u32)
                && ((flags
                    & (((((AS_OBJ_GC as i32) | (AS_OBJ_NOHANDLE as i32)) | (AS_OBJ_NOCOUNT as i32))
                        | (AS_OBJ_IMPLICIT_HANDLE as i32)) as u32))
                    != 0u32))
            {
                return self::as_c_script_engine_config_error(
                    this,
                    AS_INVALID_ARG,
                    c_text(c"RegisterObjectType"),
                    name,
                    null_mut::<u8>(),
                );
            }
            if (((flags & AS_OBJ_NOCOUNT) != 0u32)
                && ((flags
                    & ((((AS_OBJ_GC as i32) | (AS_OBJ_NOHANDLE as i32)) | (AS_OBJ_SCOPED as i32))
                        as u32))
                    != 0u32))
            {
                return self::as_c_script_engine_config_error(
                    this,
                    AS_INVALID_ARG,
                    c_text(c"RegisterObjectType"),
                    name,
                    null_mut::<u8>(),
                );
            }
            // Implicit handle is only allowed if the engine property for this is turned on
            if (!(*this
                .add(AS_C_SCRIPT_ENGINE_EP)
                .add(ALLOW_IMPLICIT_HANDLE_TYPES)
                .cast::<bool>())
                && ((flags & AS_OBJ_IMPLICIT_HANDLE) != 0u32))
            {
                return self::as_c_script_engine_config_error(
                    this,
                    AS_INVALID_ARG,
                    c_text(c"RegisterObjectType"),
                    name,
                    null_mut::<u8>(),
                );
            }
        } else {
            if ((flags & AS_OBJ_VALUE) != 0u32) {
                // Cannot use reference flags
                if ((flags
                    & (((((((AS_OBJ_REF as i32) | (AS_OBJ_GC as i32)) | (AS_OBJ_NOHANDLE as i32))
                        | (AS_OBJ_SCOPED as i32))
                        | (AS_OBJ_NOCOUNT as i32))
                        | (AS_OBJ_IMPLICIT_HANDLE as i32)) as u32))
                    != 0u32)
                {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_INVALID_ARG,
                        c_text(c"RegisterObjectType"),
                        name,
                        null_mut::<u8>(),
                    );
                }
                // Flags are exclusive
                if (((flags & AS_OBJ_POD) != 0u32)
                    && ((flags & (((AS_OBJ_ASHANDLE as i32) | (AS_OBJ_TEMPLATE as i32)) as u32))
                        != 0u32))
                {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_INVALID_ARG,
                        c_text(c"RegisterObjectType"),
                        name,
                        null_mut::<u8>(),
                    );
                }
                // If the app type is given, we must validate the flags
                if ((flags & AS_OBJ_APP_CLASS) != 0u32) {
                    // Must not set the primitive or float flag
                    if ((flags
                        & ((((AS_OBJ_APP_PRIMITIVE as i32) | (AS_OBJ_APP_FLOAT as i32))
                            | (AS_OBJ_APP_ARRAY as i32)) as u32))
                        != 0u32)
                    {
                        return self::as_c_script_engine_config_error(
                            this,
                            AS_INVALID_ARG,
                            c_text(c"RegisterObjectType"),
                            name,
                            null_mut::<u8>(),
                        );
                    }
                } else {
                    // Must not set the class properties, without the class flag
                    if ((flags
                        & (((((((AS_OBJ_APP_CLASS_CONSTRUCTOR as i32)
                            | (AS_OBJ_APP_CLASS_DESTRUCTOR as i32))
                            | (AS_OBJ_APP_CLASS_ASSIGNMENT as i32))
                            | (AS_OBJ_APP_CLASS_COPY_CONSTRUCTOR as i32))
                            | (AS_OBJ_APP_CLASS_ALLINTS as i32))
                            | (AS_OBJ_APP_CLASS_ALLFLOATS as i32))
                            as u32))
                        != 0u32)
                    {
                        return self::as_c_script_engine_config_error(
                            this,
                            AS_INVALID_ARG,
                            c_text(c"RegisterObjectType"),
                            name,
                            null_mut::<u8>(),
                        );
                    }
                }
                if ((flags & AS_OBJ_APP_PRIMITIVE) != 0u32) {
                    if ((flags
                        & ((((AS_OBJ_APP_CLASS as i32) | (AS_OBJ_APP_FLOAT as i32))
                            | (AS_OBJ_APP_ARRAY as i32)) as u32))
                        != 0u32)
                    {
                        return self::as_c_script_engine_config_error(
                            this,
                            AS_INVALID_ARG,
                            c_text(c"RegisterObjectType"),
                            name,
                            null_mut::<u8>(),
                        );
                    }
                } else {
                    if ((flags & AS_OBJ_APP_FLOAT) != 0u32) {
                        if ((flags
                            & ((((AS_OBJ_APP_CLASS as i32) | (AS_OBJ_APP_PRIMITIVE as i32))
                                | (AS_OBJ_APP_ARRAY as i32))
                                as u32))
                            != 0u32)
                        {
                            return self::as_c_script_engine_config_error(
                                this,
                                AS_INVALID_ARG,
                                c_text(c"RegisterObjectType"),
                                name,
                                null_mut::<u8>(),
                            );
                        }
                    } else {
                        if ((flags & AS_OBJ_APP_ARRAY) != 0u32) {
                            if ((flags
                                & ((((AS_OBJ_APP_CLASS as i32) | (AS_OBJ_APP_PRIMITIVE as i32))
                                    | (AS_OBJ_APP_FLOAT as i32))
                                    as u32))
                                != 0u32)
                            {
                                return self::as_c_script_engine_config_error(
                                    this,
                                    AS_INVALID_ARG,
                                    c_text(c"RegisterObjectType"),
                                    name,
                                    null_mut::<u8>(),
                                );
                            }
                        }
                    }
                }
            } else {
                return self::as_c_script_engine_config_error(
                    this,
                    AS_INVALID_ARG,
                    c_text(c"RegisterObjectType"),
                    name,
                    null_mut::<u8>(),
                );
            }
        }
        if (flags.wrapping_sub(flags & AS_OBJ_MASK_VALID_FLAGS) != 0u32) {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterObjectType"),
                name,
                null_mut::<u8>(),
            );
        }
        // Value types must have a defined size
        if (((flags & AS_OBJ_VALUE) != 0u32) && (byte_size == 0i32)) {
            super::dispatch::c_script_engine_write_message(
                this,
                c_text(c""),
                0i32,
                0i32,
                AS_MSGTYPE_ERROR,
                c_text(c"A value type must be registered with a non-zero size"),
            );
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterObjectType"),
                name,
                null_mut::<u8>(),
            );
        }
        // Verify type name
        if name.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_NAME,
                c_text(c"RegisterObjectType"),
                name,
                null_mut::<u8>(),
            );
        }
        let mut type_name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let type_name = type_name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        if ((flags & AS_OBJ_TEMPLATE) != 0u32) {
            let mut subtype_names_storage = std::pin::pin!(Storage::<32>::new(Some(
                array::Array::<array::Text>::destroy
            )));
            let subtype_names = subtype_names_storage.create(|dst| {
                array::init(dst);
            });
            r = super::as_builder::as_c_builder_parse_template_decl(
                bld,
                name,
                type_name,
                subtype_names,
            );
            if (r < 0i32) {
                return self::as_c_script_engine_config_error(
                    this,
                    r,
                    c_text(c"RegisterObjectType"),
                    name,
                    null_mut::<u8>(),
                );
            }
            // Verify that the template name hasn't been registered as a type already
            if (!(self::as_c_script_engine_get_registered_type(
                this,
                type_name,
                *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            ))
            .is_null())
            {
                return AS_ALREADY_REGISTERED;
            }
            let mut type_value: Ptr = {
                let placement = as_memory::allocate(488u64);
                ffi::init_as_c_object_type(placement, this);
                placement
            };
            if type_value.is_null() {
                return self::as_c_script_engine_config_error(
                    this,
                    AS_OUT_OF_MEMORY,
                    c_text(c"RegisterObjectType"),
                    name,
                    null_mut::<u8>(),
                );
            }
            super::as_string::assign_copy(type_value.add(AS_C_TYPE_INFO_NAME), type_name);
            *type_value.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() =
                *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>();
            *type_value.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() = byte_size;
            *type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() = flags;
            *type_value.add(AS_C_TYPE_INFO_ACCESS_MASK).cast::<u32>() = *this
                .add(AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK)
                .cast::<u32>();
            // Store it in the object types
            {
                let mut tmp =
                    std::pin::pin!(Storage::<32>::new(Some(super::map::Qualified::destroy)));
                super::map::Map::<super::map::Qualified, Ptr>::insert(
                    this.add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES),
                    tmp.create(|dst| {
                        super::map::Qualified::init_pair(
                            dst,
                            *type_value.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                            type_value.add(AS_C_TYPE_INFO_NAME),
                        );
                    }),
                    (&raw mut type_value).cast::<u8>(),
                );
            }
            array::Array::<Ptr>::push_last(
                (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>())
                    .add(AS_C_CONFIG_GROUP_TYPES),
                (&raw mut type_value).cast::<u8>(),
            );
            array::Array::<Ptr>::push_last(
                this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES),
                (&raw mut type_value).cast::<u8>(),
            );
            array::Array::<Ptr>::push_last(
                this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES),
                (&raw mut type_value).cast::<u8>(),
            );
            // Define the template subtypes
            {
                let mut sub_type_idx: u32 = (0i32 as u32);
                while (sub_type_idx < array::get_length(subtype_names)) {
                    {
                        let mut subtype: Ptr = null_mut::<u8>();
                        {
                            let mut n: u32 = (0i32 as u32);
                            'cycle_2: while (n < array::get_length(
                                this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES),
                            )) {
                                {
                                    if (super::as_string::eq(
                                        (*(array::Array::<Ptr>::at(
                                            this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES),
                                            n,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_TYPE_INFO_NAME),
                                        array::Array::<array::Text>::at(
                                            subtype_names,
                                            sub_type_idx,
                                        ),
                                    )) {
                                        subtype = *(array::Array::<Ptr>::at(
                                            this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES),
                                            n,
                                        ))
                                        .cast::<Ptr>();
                                        break 'cycle_2;
                                    }
                                }
                                n = n.wrapping_add(1u32);
                            }
                        }
                        if subtype.is_null() {
                            // Create the new subtype if not already existing
                            subtype = {
                                let placement = as_memory::allocate(120u64);
                                ffi::init_as_c_type_info(placement, this);
                                placement
                            };
                            if subtype.is_null() {
                                return self::as_c_script_engine_config_error(
                                    this,
                                    AS_OUT_OF_MEMORY,
                                    c_text(c"RegisterObjectType"),
                                    name,
                                    null_mut::<u8>(),
                                );
                            }
                            super::as_string::assign_copy(
                                subtype.add(AS_C_TYPE_INFO_NAME),
                                array::Array::<array::Text>::at(subtype_names, sub_type_idx),
                            );
                            *subtype.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() = 0i32;
                            *subtype.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() =
                                AS_OBJ_TEMPLATE_SUBTYPE;
                            array::Array::<Ptr>::push_last(
                                this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_SUB_TYPES),
                                (&raw mut subtype).cast::<u8>(),
                            );
                        }
                        {
                            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            array::Array::<array::DataType>::push_last(
                                type_value.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                tmp_2.create(|dst| {
                                    super::as_datatype::named(dst, subtype, false);
                                }),
                            );
                        }
                        super::dispatch::c_type_info_add_ref_internal(subtype);
                    }
                    sub_type_idx = sub_type_idx.wrapping_add(1u32);
                }
            }
        } else {
            super::as_string::assign_c(type_name, name);
            // Verify if the name has been registered as a type already
            if (!(self::as_c_script_engine_get_registered_type(
                this,
                type_name,
                *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            ))
            .is_null())
            {
                return AS_ALREADY_REGISTERED;
            }
            // TODO: clean up: Is it really necessary to check here?
            {
                let mut n_2: u32 = (0i32 as u32);
                while (n_2
                    < array::get_length(this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES)))
                {
                    {
                        if ((!(*(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                            n_2,
                        ))
                        .cast::<Ptr>())
                        .is_null()
                            && super::as_string::eq(
                                (*(array::Array::<Ptr>::at(
                                    this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                                    n_2,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_NAME),
                                type_name,
                            ))
                            && (*((*(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                                n_2,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_NAME_SPACE))
                            .cast::<Ptr>()
                                == *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>()))
                        {
                            return AS_ALREADY_REGISTERED;
                        }
                    }
                    n_2 = n_2.wrapping_add(1u32);
                }
            }
            // Keep the most recent template generated instance type, so we know what it was before parsing the datatype
            let mut most_recent_template_instance_type: Ptr = null_mut::<u8>();
            let mut original_size_of_generated_template_types: u32 =
                array::get_length(this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES));
            if (original_size_of_generated_template_types != 0u32) {
                most_recent_template_instance_type = *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                    original_size_of_generated_template_types.wrapping_sub(1i32 as u32),
                ))
                .cast::<Ptr>();
            }
            // Use builder to parse the datatype
            let mut dt_storage =
                std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            let dt = dt_storage.create(|dst| {
                super::as_datatype::init(dst);
            });
            let mut old_msg_callback: bool =
                *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>();
            *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>() = false;
            r = super::as_builder::as_c_builder_parse_data_type(
                bld,
                name,
                dt,
                *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
                false,
            );
            *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>() = old_msg_callback;
            // If the builder fails or the namespace is different than the default
            // namespace, then the type name is new and it should be registered
            if ((r < 0i32)
                || (*super::as_datatype::info(dt)
                    .add(AS_C_TYPE_INFO_NAME_SPACE)
                    .cast::<Ptr>()
                    != *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>()))
            {
                // Make sure the name is not a reserved keyword
                let mut token_len: u64 = 0u64;
                let mut token: i32 = (as_tokenizer::read(
                    this.add(AS_C_SCRIPT_ENGINE_TOK),
                    name,
                    super::as_string::length(type_name),
                    (&raw mut token_len).cast::<u8>(),
                ) as i32);
                if ((token != (TT_IDENTIFIER as i32))
                    || (super::as_string::length(type_name) != token_len))
                {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_INVALID_NAME,
                        c_text(c"RegisterObjectType"),
                        name,
                        null_mut::<u8>(),
                    );
                }
                r = super::as_builder::as_c_builder_check_name_conflict(
                    bld,
                    name,
                    null_mut::<u8>(),
                    null_mut::<u8>(),
                    *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
                );
                if (r < 0i32) {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_NAME_TAKEN,
                        c_text(c"RegisterObjectType"),
                        name,
                        null_mut::<u8>(),
                    );
                }
                // Put the data type in the list
                let mut type_value_2: Ptr = {
                    let placement = as_memory::allocate(488u64);
                    ffi::init_as_c_object_type(placement, this);
                    placement
                };
                if type_value_2.is_null() {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_OUT_OF_MEMORY,
                        c_text(c"RegisterObjectType"),
                        name,
                        null_mut::<u8>(),
                    );
                }
                super::as_string::assign_copy(type_value_2.add(AS_C_TYPE_INFO_NAME), type_name);
                *type_value_2.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() =
                    *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>();
                *type_value_2.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() = byte_size;
                *type_value_2.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() = flags;
                *type_value_2.add(AS_C_TYPE_INFO_ACCESS_MASK).cast::<u32>() = *this
                    .add(AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK)
                    .cast::<u32>();
                {
                    let mut tmp_3 =
                        std::pin::pin!(Storage::<32>::new(Some(super::map::Qualified::destroy)));
                    super::map::Map::<super::map::Qualified, Ptr>::insert(
                        this.add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES),
                        tmp_3.create(|dst| {
                            super::map::Qualified::init_pair(
                                dst,
                                *type_value_2.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                                type_value_2.add(AS_C_TYPE_INFO_NAME),
                            );
                        }),
                        (&raw mut type_value_2).cast::<u8>(),
                    );
                }
                array::Array::<Ptr>::push_last(
                    this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES),
                    (&raw mut type_value_2).cast::<u8>(),
                );
                array::Array::<Ptr>::push_last(
                    (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>())
                        .add(AS_C_CONFIG_GROUP_TYPES),
                    (&raw mut type_value_2).cast::<u8>(),
                );
            } else {
                // TODO: Template: We don't require the lower dimensions to be registered first for registered template types
                // int[][] must not be allowed to be registered
                // if int[] hasn't been registered first
                if ({
                    let mut tmp_4 =
                        std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                    super::as_datatype::as_c_data_type_is_template(tmp_4.create(|dst| {
                        super::as_datatype::first_subtype(dst, dt);
                    }))
                }) {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_LOWER_ARRAY_DIMENSION_NOT_REGISTERED,
                        c_text(c"RegisterObjectType"),
                        name,
                        null_mut::<u8>(),
                    );
                }
                if (super::as_datatype::as_c_data_type_is_read_only(dt)
                    || super::as_datatype::reference(dt))
                {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_INVALID_TYPE,
                        c_text(c"RegisterObjectType"),
                        name,
                        null_mut::<u8>(),
                    );
                }
                // Was the template instance type generated before?
                if ({
                    let mut tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    (array::Array::<Ptr>::exists(
                        this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                        tmp_5.put(super::as_typeinfo::cast_to_object_type(
                            super::as_datatype::info(dt),
                        )),
                    ) && (*(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                        (array::get_length(this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES)))
                            .wrapping_sub(1i32 as u32),
                    ))
                    .cast::<Ptr>()
                        == most_recent_template_instance_type))
                }) {
                    let mut str_value_storage =
                        std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                    let str_value = str_value_storage.create(|dst| {
                        super::as_string::init(dst);
                    });
                    super::as_string::format_name(
                        str_value,
                        c_text(c"Cannot register. The template type instance '%s' has already been generated."),
                        super::as_string::address(type_name),
                    );
                    super::dispatch::c_script_engine_write_message(
                        this,
                        c_text(c""),
                        0i32,
                        0i32,
                        AS_MSGTYPE_ERROR,
                        super::as_string::address(str_value),
                    );
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_NOT_SUPPORTED,
                        c_text(c"RegisterObjectType"),
                        name,
                        null_mut::<u8>(),
                    );
                }
                // If this is not a generated template instance type, then it means it is an
                // already registered template specialization
                if ({
                    let mut tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                    !(array::Array::<Ptr>::exists(
                        this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                        tmp_6.put(super::as_typeinfo::cast_to_object_type(
                            super::as_datatype::info(dt),
                        )),
                    ))
                }) {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_ALREADY_REGISTERED,
                        c_text(c"RegisterObjectType"),
                        name,
                        null_mut::<u8>(),
                    );
                }
                // Put the data type in the list
                let mut type_value_3: Ptr = {
                    let placement = as_memory::allocate(488u64);
                    ffi::init_as_c_object_type(placement, this);
                    placement
                };
                if type_value_3.is_null() {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_OUT_OF_MEMORY,
                        c_text(c"RegisterObjectType"),
                        name,
                        null_mut::<u8>(),
                    );
                }
                super::as_string::assign_copy(
                    type_value_3.add(AS_C_TYPE_INFO_NAME),
                    super::as_datatype::info(dt).add(AS_C_TYPE_INFO_NAME),
                );
                // The namespace will be the same as the original template type
                *type_value_3.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() =
                    *super::as_datatype::info(dt)
                        .add(AS_C_TYPE_INFO_NAME_SPACE)
                        .cast::<Ptr>();
                {
                    let mut tmp_7 =
                        std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                    array::Array::<array::DataType>::push_last(
                        type_value_3.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                        tmp_7.create(|dst| {
                            super::as_datatype::first_subtype(dst, dt);
                        }),
                    );
                }
                {
                    let mut s: u32 = (0i32 as u32);
                    while (s < array::get_length(
                        type_value_3.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                    )) {
                        {
                            if (!(super::as_datatype::info(array::Array::<array::DataType>::at(
                                type_value_3.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                s,
                            )))
                            .is_null())
                            {
                                super::dispatch::c_type_info_add_ref_internal(
                                    super::as_datatype::info(array::Array::<array::DataType>::at(
                                        type_value_3.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                        s,
                                    )),
                                );
                            }
                        }
                        s = s.wrapping_add(1u32);
                    }
                }
                *type_value_3.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() = byte_size;
                *type_value_3.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() = flags;
                *type_value_3.add(AS_C_TYPE_INFO_ACCESS_MASK).cast::<u32>() = *this
                    .add(AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK)
                    .cast::<u32>();
                array::Array::<Ptr>::push_last(
                    this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                    (&raw mut type_value_3).cast::<u8>(),
                );
                array::Array::<Ptr>::push_last(
                    (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>())
                        .add(AS_C_CONFIG_GROUP_TYPES),
                    (&raw mut type_value_3).cast::<u8>(),
                );
                // Remove the template instance type, which will no longer be used.
                // It is possible that multiple template instances are generated if
                // they have any relationship, so all of them must be removed
                while (array::get_length(this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES))
                    > original_size_of_generated_template_types)
                {
                    self::as_c_script_engine_remove_template_instance_type(
                        this,
                        *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                            (array::get_length(
                                this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                            ))
                            .wrapping_sub(1i32 as u32),
                        ))
                        .cast::<Ptr>(),
                    );
                }
            }
        }
        // Return the type id as the success (except for template types)
        if ((flags & AS_OBJ_TEMPLATE) != 0u32) {
            return AS_SUCCESS;
        }
        super::dispatch::c_script_engine_get_type_id_by_decl(this, name)
    }
}

// asCScriptEngine::RegisterObjectBehaviour

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine23RegisterObjectBehaviourEPKc13asEBehavioursS1_RK10asSFuncPtrjPvib")]
unsafe extern "C" fn as_c_script_engine_register_object_behaviour(
    this: Ptr,
    mut datatype: Ptr,
    mut behaviour: u32,
    mut decl: Ptr,
    mut func_pointer: Ptr,
    mut call_conv: u32,
    mut auxiliary: Ptr,
    mut composite_offset: i32,
    mut is_composite_indirect: bool,
) -> i32 {
    unsafe {
        if datatype.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterObjectBehaviour"),
                datatype,
                decl,
            );
        }
        // Determine the object type
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        let mut type_value_storage =
            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let type_value = type_value_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut r: i32 = super::as_builder::as_c_builder_parse_data_type(
            bld,
            datatype,
            type_value,
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            false,
        );
        if (r < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                r,
                c_text(c"RegisterObjectBehaviour"),
                datatype,
                decl,
            );
        }
        if (super::as_datatype::info(type_value).is_null()
            || (super::as_datatype::object_handle(type_value)
                && !((super::dispatch::c_type_info_get_flags(super::as_datatype::info(
                    type_value,
                )) & AS_OBJ_IMPLICIT_HANDLE)
                    != 0u32)))
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_TYPE,
                c_text(c"RegisterObjectBehaviour"),
                datatype,
                decl,
            );
        }
        // Don't allow application to modify built-in types
        if ((super::as_datatype::info(type_value)
            == this.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS))
            || (super::as_datatype::info(type_value)
                == this.add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS)))
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_TYPE,
                c_text(c"RegisterObjectBehaviour"),
                datatype,
                decl,
            );
        }
        if (super::as_datatype::as_c_data_type_is_read_only(type_value)
            || super::as_datatype::reference(type_value))
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_TYPE,
                c_text(c"RegisterObjectBehaviour"),
                datatype,
                decl,
            );
        }
        // Don't allow modifying generated template instances
        if ({
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            ((!super::as_datatype::info(type_value).is_null()
                && ((*super::as_datatype::info(type_value)
                    .add(AS_C_TYPE_INFO_FLAGS)
                    .cast::<u32>()
                    & AS_OBJ_TEMPLATE)
                    != 0u32))
                && array::Array::<Ptr>::exists(
                    this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                    tmp.put(super::as_typeinfo::cast_to_object_type(
                        super::as_datatype::info(type_value),
                    )),
                ))
        }) {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_TYPE,
                c_text(c"RegisterObjectBehaviour"),
                datatype,
                decl,
            );
        }
        self::as_c_script_engine_register_behaviour_to_object_type(
            this,
            super::as_typeinfo::cast_to_object_type(super::as_datatype::info(type_value)),
            behaviour,
            decl,
            func_pointer,
            call_conv,
            auxiliary,
            composite_offset,
            is_composite_indirect,
        )
    }
}

// asCScriptEngine::RegisterBehaviourToObjectType

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine29RegisterBehaviourToObjectTypeEP13asCObjectType13asEBehavioursPKcRK10asSFuncPtrjPvib")]
pub(crate) unsafe extern "C" fn as_c_script_engine_register_behaviour_to_object_type(
    this: Ptr,
    mut object_type: Ptr,
    mut behaviour: u32,
    mut decl: Ptr,
    mut func_pointer: Ptr,
    mut call_conv: u32,
    mut auxiliary: Ptr,
    mut composite_offset: i32,
    mut is_composite_indirect: bool,
) -> i32 {
    unsafe {
        let mut internal_storage =
            std::pin::pin!(Storage::<128>::new(Some(super::callable::dispose)));
        let internal = internal_storage.create(|dst| {
            super::callable::init(dst);
        });
        let mut is_method: bool = !((((behaviour as i32) == (AS_BEHAVE_FACTORY as i32))
            || ((behaviour as i32) == (AS_BEHAVE_LIST_FACTORY as i32)))
            || ((behaviour as i32) == (AS_BEHAVE_TEMPLATE_CALLBACK as i32)));
        let mut r: i32 = ffi::detect_calling_convention(
            is_method,
            func_pointer,
            (call_conv as i32),
            auxiliary,
            internal,
        );
        if (r < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                r,
                c_text(c"RegisterObjectBehaviour"),
                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                decl,
            );
        }
        *internal
            .add(AS_S_SYSTEM_FUNCTION_INTERFACE_COMPOSITE_OFFSET)
            .cast::<i32>() = composite_offset;
        *internal
            .add(AS_S_SYSTEM_FUNCTION_INTERFACE_IS_COMPOSITE_INDIRECT)
            .cast::<bool>() = is_composite_indirect;
        if (((composite_offset != 0i32) || is_composite_indirect)
            && (call_conv != AS_CALL_THISCALL))
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterObjectBehaviour"),
                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                decl,
            );
        }
        // TODO: cleanup: This is identical to what is in RegisterMethodToObjectType
        // If the object type is a template, make sure there are no generated instances already
        if ((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE) != 0u32) {
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES)))
                {
                    {
                        let mut tmpl: Ptr = *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                            n,
                        ))
                        .cast::<Ptr>();
                        if ((super::as_string::eq(
                            tmpl.add(AS_C_TYPE_INFO_NAME),
                            object_type.add(AS_C_TYPE_INFO_NAME),
                        ) && (*tmpl.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()
                            == *object_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()))
                            && !(!(super::as_datatype::info(array::Array::<array::DataType>::at(
                                tmpl.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                (0i32 as u32),
                            )))
                            .is_null()
                                && ((*((super::as_datatype::info(array::Array::<
                                    array::DataType,
                                >::at(
                                    tmpl.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                    (0i32 as u32),
                                )))
                                .add(AS_C_TYPE_INFO_FLAGS))
                                .cast::<u32>()
                                    & AS_OBJ_TEMPLATE_SUBTYPE)
                                    != 0u32)))
                        {
                            let mut msg_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let msg = msg_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            {
                                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(
                                    super::as_datatype::destroy
                                )));
                                let mut tmp_2 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                super::as_string::format_name(
                                    msg,
                                    c_text(c"Cannot register. The template type instance '%s' has already been generated."),
                                    super::as_string::address(tmp_2.create(|dst| {
                                        super::as_datatype::format_local(
                                            dst,
                                            tmp.create(|dst| {
                                                super::as_datatype::named(dst, tmpl, false);
                                            }),
                                            *tmpl.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                                        );
                                    })),
                                );
                            }
                            super::dispatch::c_script_engine_write_message(
                                this,
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_ERROR,
                                super::as_string::address(msg),
                            );
                            return self::as_c_script_engine_config_error(
                                this,
                                AS_ERROR,
                                c_text(c"RegisterObjectBehaviour"),
                                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                                decl,
                            );
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
        }
        *this.add(AS_C_SCRIPT_ENGINE_IS_PREPARED).cast::<bool>() = false;
        let mut beh: Ptr = object_type.add(AS_C_OBJECT_TYPE_BEH);
        // Verify function declaration
        let mut func_storage =
            std::pin::pin!(Storage::<344>::new(Some(super::dynamic::release_function)));
        let func = func_storage.create(|dst| {
            ffi::init_as_c_script_function(dst, this, null_mut::<u8>(), AS_FUNC_DUMMY);
        });
        let mut expect_list_pattern: bool = (((behaviour as i32)
            == (AS_BEHAVE_LIST_FACTORY as i32))
            || ((behaviour as i32) == (AS_BEHAVE_LIST_CONSTRUCT as i32)));
        let mut list_pattern: Ptr = null_mut::<u8>();
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        r = super::as_builder::as_c_builder_parse_function_declaration(
            bld,
            object_type,
            decl,
            func,
            true,
            internal.add(AS_S_SYSTEM_FUNCTION_INTERFACE_PARAM_AUTO_HANDLES),
            internal.add(AS_S_SYSTEM_FUNCTION_INTERFACE_RETURN_AUTO_HANDLE),
            null_mut::<u8>(),
            (if expect_list_pattern {
                (&raw mut list_pattern).cast::<u8>()
            } else {
                null_mut::<u8>()
            }),
            NULL,
        );
        if (r < 0i32) {
            if (!list_pattern.is_null()) {
                super::as_scriptnode::as_c_script_node_destroy(list_pattern, this);
            }
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_DECLARATION,
                c_text(c"RegisterObjectBehaviour"),
                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                decl,
            );
        }
        super::as_string::format_number(
            func.add(AS_C_SCRIPT_FUNCTION_NAME),
            c_text(c"$beh%d"),
            (behaviour as i32),
        );
        if (((behaviour as i32) != (AS_BEHAVE_FACTORY as i32))
            && ((behaviour as i32) != (AS_BEHAVE_LIST_FACTORY as i32)))
        {
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() = object_type;
            super::dispatch::c_type_info_add_ref_internal(
                *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
            );
        }
        // Check if the method restricts that use of the template to value types or reference types
        if ((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE) != 0u32) {
            r = self::as_c_script_engine_set_template_restrictions(
                this,
                object_type,
                func,
                c_text(c"RegisterObjectBehaviour"),
                decl,
            );
            if (r < 0i32) {
                return r;
            }
        }
        if ((behaviour as i32) == (AS_BEHAVE_CONSTRUCT as i32)) {
            // Verify that the return type is void
            if ({
                let mut tmp_3 =
                    std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                super::as_datatype::as_c_data_type_different(
                    func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                    tmp_3.create(|dst| {
                        super::as_datatype::primitive(dst, TT_VOID, false);
                    }),
                )
            }) {
                return self::as_c_script_engine_config_error(
                    this,
                    AS_INVALID_DECLARATION,
                    c_text(c"RegisterObjectBehaviour"),
                    super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                    decl,
                );
            }
            if ((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SCRIPT_OBJECT)
                != 0u32)
            {
                *beh.add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT).cast::<i32>() =
                    self::as_c_script_engine_add_behaviour_function(this, func, internal);
                *beh.add(AS_S_TYPE_BEHAVIOUR_FACTORY).cast::<i32>() =
                    *beh.add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT).cast::<i32>();
                super::as_scriptfunction::as_c_script_function_add_ref_internal(
                    *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*beh.add(AS_S_TYPE_BEHAVIOUR_FACTORY).cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>(),
                );
                array::Array::<i32>::push_last(
                    beh.add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                    beh.add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT),
                );
                array::Array::<i32>::push_last(
                    beh.add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                    beh.add(AS_S_TYPE_BEHAVIOUR_FACTORY),
                );
                *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
                    *beh.add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT).cast::<i32>();
            } else {
                // Verify that it is a value type
                if (!((*((*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_FLAGS))
                .cast::<u32>()
                    & AS_OBJ_VALUE)
                    != 0u32))
                {
                    super::dispatch::c_script_engine_write_message(
                        this,
                        c_text(c""),
                        0i32,
                        0i32,
                        AS_MSGTYPE_ERROR,
                        c_text(c"The behaviour is not compatible with the type"),
                    );
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_ILLEGAL_BEHAVIOUR_FOR_TYPE,
                        c_text(c"RegisterObjectBehaviour"),
                        super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                        decl,
                    );
                }
                // The templates take a hidden parameter with the object type
                if (((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE)
                    != 0u32)
                    && ((array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                        == (0i32 as u32))
                        || !(super::as_datatype::reference(array::Array::<array::DataType>::at(
                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            (0i32 as u32),
                        )))))
                {
                    super::dispatch::c_script_engine_write_message(
                        this,
                        c_text(c""),
                        0i32,
                        0i32,
                        AS_MSGTYPE_ERROR,
                        c_text(c"First parameter to template factory must be a reference. This will be used to pass the object type of the template"),
                    );
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_INVALID_DECLARATION,
                        c_text(c"RegisterObjectBehaviour"),
                        super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                        decl,
                    );
                }
                // Store all constructors in a list
                *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
                    self::as_c_script_engine_add_behaviour_function(this, func, internal);
                array::Array::<i32>::push_last(
                    beh.add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                    func.add(AS_C_SCRIPT_FUNCTION_ID),
                );
                if ((array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                    == (0i32 as u32))
                    || ((array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                        == (1i32 as u32))
                        && ((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                            & AS_OBJ_TEMPLATE)
                            != 0u32)))
                {
                    *beh.add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT).cast::<i32>() =
                        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                } else {
                    if (array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                        == (1i32 as u32))
                    {
                        // Is this the copy constructor?
                        let mut param_type_storage =
                            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                        let param_type = param_type_storage.create(|dst| {
                            super::as_datatype::init_from(
                                dst,
                                array::Array::<array::DataType>::at(
                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                    (0i32 as u32),
                                ),
                            );
                        });
                        // If the parameter is object, and const reference for input or inout,
                        // and same type as this class, then this is a copy constructor.
                        if ((((super::as_datatype::as_c_data_type_is_object(param_type)
                            && super::as_datatype::reference(param_type))
                            && super::as_datatype::as_c_data_type_is_read_only(param_type))
                            && (((*(array::Array::<u32>::at(
                                func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                                (0i32 as u32),
                            ))
                            .cast::<u32>() as i32)
                                & (AS_TM_INREF as i32))
                                != 0i32))
                            && (super::as_datatype::info(param_type) == object_type))
                        {
                            *beh.add(AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT).cast::<i32>() =
                                *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                        }
                    }
                }
            }
        } else {
            if ((behaviour as i32) == (AS_BEHAVE_DESTRUCT as i32)) {
                // Must be a value type
                if (!((*((*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                    .add(AS_C_TYPE_INFO_FLAGS))
                .cast::<u32>()
                    & AS_OBJ_VALUE)
                    != 0u32))
                {
                    super::dispatch::c_script_engine_write_message(
                        this,
                        c_text(c""),
                        0i32,
                        0i32,
                        AS_MSGTYPE_ERROR,
                        c_text(c"The behaviour is not compatible with the type"),
                    );
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_ILLEGAL_BEHAVIOUR_FOR_TYPE,
                        c_text(c"RegisterObjectBehaviour"),
                        super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                        decl,
                    );
                }
                if (*beh.add(AS_S_TYPE_BEHAVIOUR_DESTRUCT).cast::<i32>() != 0i32) {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_ALREADY_REGISTERED,
                        c_text(c"RegisterObjectBehaviour"),
                        super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                        decl,
                    );
                }
                // Verify that the return type is void
                if ({
                    let mut tmp_4 =
                        std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                    super::as_datatype::as_c_data_type_different(
                        func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                        tmp_4.create(|dst| {
                            super::as_datatype::primitive(dst, TT_VOID, false);
                        }),
                    )
                }) {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_INVALID_DECLARATION,
                        c_text(c"RegisterObjectBehaviour"),
                        super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                        decl,
                    );
                }
                // Verify that there are no parameters
                if (array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                    > (0i32 as u32))
                {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_INVALID_DECLARATION,
                        c_text(c"RegisterObjectBehaviour"),
                        super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                        decl,
                    );
                }
                *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = {
                    let place = beh.add(AS_S_TYPE_BEHAVIOUR_DESTRUCT);
                    *place.cast::<i32>() =
                        self::as_c_script_engine_add_behaviour_function(this, func, internal);
                    *place.cast::<i32>()
                };
            } else {
                if ((behaviour as i32) == (AS_BEHAVE_LIST_CONSTRUCT as i32)) {
                    // Verify that the return type is void
                    if ({
                        let mut tmp_5 =
                            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                        super::as_datatype::as_c_data_type_different(
                            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                            tmp_5.create(|dst| {
                                super::as_datatype::primitive(dst, TT_VOID, false);
                            }),
                        )
                    }) {
                        if (!list_pattern.is_null()) {
                            super::as_scriptnode::as_c_script_node_destroy(list_pattern, this);
                        }
                        return self::as_c_script_engine_config_error(
                            this,
                            AS_INVALID_DECLARATION,
                            c_text(c"RegisterObjectBehaviour"),
                            super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                            decl,
                        );
                    }
                    // Verify that it is a value type
                    if (!((*((*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_FLAGS))
                    .cast::<u32>()
                        & AS_OBJ_VALUE)
                        != 0u32))
                    {
                        if (!list_pattern.is_null()) {
                            super::as_scriptnode::as_c_script_node_destroy(list_pattern, this);
                        }
                        super::dispatch::c_script_engine_write_message(
                            this,
                            c_text(c""),
                            0i32,
                            0i32,
                            AS_MSGTYPE_ERROR,
                            c_text(c"The behaviour is not compatible with the type"),
                        );
                        return self::as_c_script_engine_config_error(
                            this,
                            AS_ILLEGAL_BEHAVIOUR_FOR_TYPE,
                            c_text(c"RegisterObjectBehaviour"),
                            super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                            decl,
                        );
                    }
                    // Verify the parameters
                    if ((array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                        != (1i32 as u32))
                        || !(super::as_datatype::reference(array::Array::<array::DataType>::at(
                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            (0i32 as u32),
                        ))))
                    {
                        if (!list_pattern.is_null()) {
                            super::as_scriptnode::as_c_script_node_destroy(list_pattern, this);
                        }
                        super::dispatch::c_script_engine_write_message(
                            this,
                            c_text(c""),
                            0i32,
                            0i32,
                            AS_MSGTYPE_ERROR,
                            c_text(c"List factory expects only one reference parameter. The pointer to the initialization buffer will be passed in this parameter"),
                        );
                        return self::as_c_script_engine_config_error(
                            this,
                            AS_INVALID_DECLARATION,
                            c_text(c"RegisterObjectBehaviour"),
                            super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                            decl,
                        );
                    }
                    // Don't accept duplicates
                    if (*beh.add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY).cast::<i32>() != 0i32) {
                        if (!list_pattern.is_null()) {
                            super::as_scriptnode::as_c_script_node_destroy(list_pattern, this);
                        }
                        return self::as_c_script_engine_config_error(
                            this,
                            AS_ALREADY_REGISTERED,
                            c_text(c"RegisterObjectBehaviour"),
                            super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                            decl,
                        );
                    }
                    // Add the function
                    *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
                        self::as_c_script_engine_add_behaviour_function(this, func, internal);
                    // Re-use the listFactory member, as it is not possible to have both anyway
                    *beh.add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY).cast::<i32>() =
                        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                    // Store the list pattern for this function
                    r = super::as_scriptfunction::as_c_script_function_register_list_pattern(
                        *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (*func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>(),
                        decl,
                        list_pattern,
                    );
                    if (!list_pattern.is_null()) {
                        super::as_scriptnode::as_c_script_node_destroy(list_pattern, this);
                    }
                    if (r < 0i32) {
                        return self::as_c_script_engine_config_error(
                            this,
                            r,
                            c_text(c"RegisterObjectBehaviour"),
                            super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                            decl,
                        );
                    }
                } else {
                    if (((behaviour as i32) == (AS_BEHAVE_FACTORY as i32))
                        || ((behaviour as i32) == (AS_BEHAVE_LIST_FACTORY as i32)))
                    {
                        // Must be a ref type and must not have asOBJ_NOHANDLE
                        if (!((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_REF)
                            != 0u32)
                            || ((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                & AS_OBJ_NOHANDLE)
                                != 0u32))
                        {
                            if (!list_pattern.is_null()) {
                                super::as_scriptnode::as_c_script_node_destroy(list_pattern, this);
                            }
                            super::dispatch::c_script_engine_write_message(
                                this,
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_ERROR,
                                c_text(c"The behaviour is not compatible with the type"),
                            );
                            return self::as_c_script_engine_config_error(
                                this,
                                AS_ILLEGAL_BEHAVIOUR_FOR_TYPE,
                                c_text(c"RegisterObjectBehaviour"),
                                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                                decl,
                            );
                        }
                        // Verify that the return type is a handle to the type
                        if ({
                            let mut tmp_6 = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            super::as_datatype::as_c_data_type_different(
                                func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                tmp_6.create(|dst| {
                                    super::as_datatype::object(dst, object_type, false);
                                }),
                            )
                        }) {
                            if (!list_pattern.is_null()) {
                                super::as_scriptnode::as_c_script_node_destroy(list_pattern, this);
                            }
                            return self::as_c_script_engine_config_error(
                                this,
                                AS_INVALID_DECLARATION,
                                c_text(c"RegisterObjectBehaviour"),
                                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                                decl,
                            );
                        }
                        // The templates take a hidden parameter with the object type
                        if (((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                            & AS_OBJ_TEMPLATE)
                            != 0u32)
                            && ((array::get_length(
                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            ) == (0i32 as u32))
                                || !(super::as_datatype::reference(
                                    array::Array::<array::DataType>::at(
                                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        (0i32 as u32),
                                    ),
                                ))))
                        {
                            if (!list_pattern.is_null()) {
                                super::as_scriptnode::as_c_script_node_destroy(list_pattern, this);
                            }
                            super::dispatch::c_script_engine_write_message(
                                this,
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_ERROR,
                                c_text(c"First parameter to template factory must be a reference. This will be used to pass the object type of the template"),
                            );
                            return self::as_c_script_engine_config_error(
                                this,
                                AS_INVALID_DECLARATION,
                                c_text(c"RegisterObjectBehaviour"),
                                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                                decl,
                            );
                        }
                        if ((behaviour as i32) == (AS_BEHAVE_LIST_FACTORY as i32)) {
                            // Make sure the factory takes a reference as its last parameter
                            if ((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                & AS_OBJ_TEMPLATE)
                                != 0u32)
                            {
                                if ((array::get_length(
                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                ) != (2i32 as u32))
                                    || !(super::as_datatype::reference(array::Array::<
                                        array::DataType,
                                    >::at(
                                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        (1i32 as u32),
                                    ))))
                                {
                                    if (!list_pattern.is_null()) {
                                        super::as_scriptnode::as_c_script_node_destroy(
                                            list_pattern,
                                            this,
                                        );
                                    }
                                    super::dispatch::c_script_engine_write_message(
                                        this,
                                        c_text(c""),
                                        0i32,
                                        0i32,
                                        AS_MSGTYPE_ERROR,
                                        c_text(c"Template list factory expects two reference parameters. The last is the pointer to the initialization buffer"),
                                    );
                                    return self::as_c_script_engine_config_error(
                                        this,
                                        AS_INVALID_DECLARATION,
                                        c_text(c"RegisterObjectBehaviour"),
                                        super::as_string::address(
                                            object_type.add(AS_C_TYPE_INFO_NAME),
                                        ),
                                        decl,
                                    );
                                }
                            } else {
                                if ((array::get_length(
                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                ) != (1i32 as u32))
                                    || !(super::as_datatype::reference(array::Array::<
                                        array::DataType,
                                    >::at(
                                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        (0i32 as u32),
                                    ))))
                                {
                                    if (!list_pattern.is_null()) {
                                        super::as_scriptnode::as_c_script_node_destroy(
                                            list_pattern,
                                            this,
                                        );
                                    }
                                    super::dispatch::c_script_engine_write_message(
                                        this,
                                        c_text(c""),
                                        0i32,
                                        0i32,
                                        AS_MSGTYPE_ERROR,
                                        c_text(
                                            c"List factory expects only one reference parameter. The pointer to the initialization buffer will be passed in this parameter",
                                        ),
                                    );
                                    return self::as_c_script_engine_config_error(
                                        this,
                                        AS_INVALID_DECLARATION,
                                        c_text(c"RegisterObjectBehaviour"),
                                        super::as_string::address(
                                            object_type.add(AS_C_TYPE_INFO_NAME),
                                        ),
                                        decl,
                                    );
                                }
                            }
                        }
                        // Don't accept duplicates
                        if (((behaviour as i32) == (AS_BEHAVE_LIST_FACTORY as i32))
                            && (*beh.add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY).cast::<i32>() != 0i32))
                        {
                            if (!list_pattern.is_null()) {
                                super::as_scriptnode::as_c_script_node_destroy(list_pattern, this);
                            }
                            return self::as_c_script_engine_config_error(
                                this,
                                AS_ALREADY_REGISTERED,
                                c_text(c"RegisterObjectBehaviour"),
                                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                                decl,
                            );
                        }
                        // Store all factory functions in a list
                        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
                            self::as_c_script_engine_add_behaviour_function(this, func, internal);
                        // The list factory is a special factory and isn't stored together with the rest
                        if ((behaviour as i32) != (AS_BEHAVE_LIST_FACTORY as i32)) {
                            array::Array::<i32>::push_last(
                                beh.add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                                func.add(AS_C_SCRIPT_FUNCTION_ID),
                            );
                        }
                        if ((array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                            == (0i32 as u32))
                            || ((array::get_length(
                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            ) == (1i32 as u32))
                                && ((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                    & AS_OBJ_TEMPLATE)
                                    != 0u32)))
                        {
                            *beh.add(AS_S_TYPE_BEHAVIOUR_FACTORY).cast::<i32>() =
                                *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                        } else {
                            if ((array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                                == (1i32 as u32))
                                || ((array::get_length(
                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                ) == (2i32 as u32))
                                    && ((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                        & AS_OBJ_TEMPLATE)
                                        != 0u32)))
                            {
                                if ((behaviour as i32) == (AS_BEHAVE_LIST_FACTORY as i32)) {
                                    *beh.add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY).cast::<i32>() =
                                        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                                    // Store the list pattern for this function
                                    r = super::as_scriptfunction::as_c_script_function_register_list_pattern(
                                        *(array::Array::<Ptr>::at(
                                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                            (*func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>()
                                                as u32),
                                        ))
                                        .cast::<Ptr>(),
                                        decl,
                                        list_pattern,
                                    );
                                    if (!list_pattern.is_null()) {
                                        super::as_scriptnode::as_c_script_node_destroy(
                                            list_pattern,
                                            this,
                                        );
                                    }
                                    if (r < 0i32) {
                                        return self::as_c_script_engine_config_error(
                                            this,
                                            r,
                                            c_text(c"RegisterObjectBehaviour"),
                                            super::as_string::address(
                                                object_type.add(AS_C_TYPE_INFO_NAME),
                                            ),
                                            decl,
                                        );
                                    }
                                } else {
                                    // Is this the copy factory?
                                    let mut param_type_2_storage = std::pin::pin!(
                                        Storage::<24>::new(Some(super::as_datatype::destroy))
                                    );
                                    let param_type_2 = param_type_2_storage.create(|dst| {
                                        super::as_datatype::init_from(
                                            dst,
                                            array::Array::<array::DataType>::at(
                                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                (array::get_length(
                                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                ))
                                                .wrapping_sub(1i32 as u32),
                                            ),
                                        );
                                    });
                                    // If the parameter is object, and const reference for input,
                                    // and same type as this class, then this is a copy constructor.
                                    if ((((super::as_datatype::as_c_data_type_is_object(
                                        param_type_2,
                                    ) && super::as_datatype::reference(param_type_2))
                                        && super::as_datatype::as_c_data_type_is_read_only(
                                            param_type_2,
                                        ))
                                        && ((*(array::Array::<u32>::at(
                                            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                                            (array::get_length(
                                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                            ))
                                            .wrapping_sub(1i32 as u32),
                                        ))
                                        .cast::<u32>()
                                            as i32)
                                            == (AS_TM_INREF as i32)))
                                        && (super::as_datatype::info(param_type_2) == object_type))
                                    {
                                        *beh.add(AS_S_TYPE_BEHAVIOUR_COPYFACTORY).cast::<i32>() =
                                            *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                                    }
                                }
                            }
                        }
                    } else {
                        if ((behaviour as i32) == (AS_BEHAVE_ADDREF as i32)) {
                            // Must be a ref type and must not have asOBJ_NOHANDLE, nor asOBJ_SCOPED
                            if (((!((*((*func
                                .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_FLAGS))
                            .cast::<u32>()
                                & AS_OBJ_REF)
                                != 0u32)
                                || ((*((*func
                                    .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                    .cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_FLAGS))
                                .cast::<u32>()
                                    & AS_OBJ_NOHANDLE)
                                    != 0u32))
                                || ((*((*func
                                    .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                    .cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_FLAGS))
                                .cast::<u32>()
                                    & AS_OBJ_SCOPED)
                                    != 0u32))
                                || ((*((*func
                                    .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                    .cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_FLAGS))
                                .cast::<u32>()
                                    & AS_OBJ_NOCOUNT)
                                    != 0u32))
                            {
                                super::dispatch::c_script_engine_write_message(
                                    this,
                                    c_text(c""),
                                    0i32,
                                    0i32,
                                    AS_MSGTYPE_ERROR,
                                    c_text(c"The behaviour is not compatible with the type"),
                                );
                                return self::as_c_script_engine_config_error(
                                    this,
                                    AS_ILLEGAL_BEHAVIOUR_FOR_TYPE,
                                    c_text(c"RegisterObjectBehaviour"),
                                    super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                                    decl,
                                );
                            }
                            if (*beh.add(AS_S_TYPE_BEHAVIOUR_ADDREF).cast::<i32>() != 0i32) {
                                return self::as_c_script_engine_config_error(
                                    this,
                                    AS_ALREADY_REGISTERED,
                                    c_text(c"RegisterObjectBehaviour"),
                                    super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                                    decl,
                                );
                            }
                            // Verify that the return type is void
                            if ({
                                let mut tmp_7 = std::pin::pin!(Storage::<24>::new(Some(
                                    super::as_datatype::destroy
                                )));
                                super::as_datatype::as_c_data_type_different(
                                    func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                    tmp_7.create(|dst| {
                                        super::as_datatype::primitive(dst, TT_VOID, false);
                                    }),
                                )
                            }) {
                                return self::as_c_script_engine_config_error(
                                    this,
                                    AS_INVALID_DECLARATION,
                                    c_text(c"RegisterObjectBehaviour"),
                                    super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                                    decl,
                                );
                            }
                            // Verify that there are no parameters
                            if (array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                                > (0i32 as u32))
                            {
                                return self::as_c_script_engine_config_error(
                                    this,
                                    AS_INVALID_DECLARATION,
                                    c_text(c"RegisterObjectBehaviour"),
                                    super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                                    decl,
                                );
                            }
                            *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = {
                                let place = beh.add(AS_S_TYPE_BEHAVIOUR_ADDREF);
                                *place.cast::<i32>() =
                                    self::as_c_script_engine_add_behaviour_function(
                                        this, func, internal,
                                    );
                                *place.cast::<i32>()
                            };
                        } else {
                            if ((behaviour as i32) == (AS_BEHAVE_RELEASE as i32)) {
                                // Must be a ref type and must not have asOBJ_NOHANDLE
                                if ((!((*((*func
                                    .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                    .cast::<Ptr>())
                                .add(AS_C_TYPE_INFO_FLAGS))
                                .cast::<u32>()
                                    & AS_OBJ_REF)
                                    != 0u32)
                                    || ((*((*func
                                        .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                        .cast::<Ptr>())
                                    .add(AS_C_TYPE_INFO_FLAGS))
                                    .cast::<u32>()
                                        & AS_OBJ_NOHANDLE)
                                        != 0u32))
                                    || ((*((*func
                                        .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                        .cast::<Ptr>())
                                    .add(AS_C_TYPE_INFO_FLAGS))
                                    .cast::<u32>()
                                        & AS_OBJ_NOCOUNT)
                                        != 0u32))
                                {
                                    super::dispatch::c_script_engine_write_message(
                                        this,
                                        c_text(c""),
                                        0i32,
                                        0i32,
                                        AS_MSGTYPE_ERROR,
                                        c_text(c"The behaviour is not compatible with the type"),
                                    );
                                    return self::as_c_script_engine_config_error(
                                        this,
                                        AS_ILLEGAL_BEHAVIOUR_FOR_TYPE,
                                        c_text(c"RegisterObjectBehaviour"),
                                        super::as_string::address(
                                            object_type.add(AS_C_TYPE_INFO_NAME),
                                        ),
                                        decl,
                                    );
                                }
                                if (*beh.add(AS_S_TYPE_BEHAVIOUR_RELEASE).cast::<i32>() != 0i32) {
                                    return self::as_c_script_engine_config_error(
                                        this,
                                        AS_ALREADY_REGISTERED,
                                        c_text(c"RegisterObjectBehaviour"),
                                        super::as_string::address(
                                            object_type.add(AS_C_TYPE_INFO_NAME),
                                        ),
                                        decl,
                                    );
                                }
                                // Verify that the return type is void
                                if ({
                                    let mut tmp_8 = std::pin::pin!(Storage::<24>::new(Some(
                                        super::as_datatype::destroy
                                    )));
                                    super::as_datatype::as_c_data_type_different(
                                        func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                        tmp_8.create(|dst| {
                                            super::as_datatype::primitive(dst, TT_VOID, false);
                                        }),
                                    )
                                }) {
                                    return self::as_c_script_engine_config_error(
                                        this,
                                        AS_INVALID_DECLARATION,
                                        c_text(c"RegisterObjectBehaviour"),
                                        super::as_string::address(
                                            object_type.add(AS_C_TYPE_INFO_NAME),
                                        ),
                                        decl,
                                    );
                                }
                                // Verify that there are no parameters
                                if (array::get_length(
                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                ) > (0i32 as u32))
                                {
                                    return self::as_c_script_engine_config_error(
                                        this,
                                        AS_INVALID_DECLARATION,
                                        c_text(c"RegisterObjectBehaviour"),
                                        super::as_string::address(
                                            object_type.add(AS_C_TYPE_INFO_NAME),
                                        ),
                                        decl,
                                    );
                                }
                                *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = {
                                    let place = beh.add(AS_S_TYPE_BEHAVIOUR_RELEASE);
                                    *place.cast::<i32>() =
                                        self::as_c_script_engine_add_behaviour_function(
                                            this, func, internal,
                                        );
                                    *place.cast::<i32>()
                                };
                            } else {
                                if ((behaviour as i32) == (AS_BEHAVE_TEMPLATE_CALLBACK as i32)) {
                                    // Must be a template type
                                    if (!((*((*func
                                        .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                        .cast::<Ptr>())
                                    .add(AS_C_TYPE_INFO_FLAGS))
                                    .cast::<u32>()
                                        & AS_OBJ_TEMPLATE)
                                        != 0u32))
                                    {
                                        super::dispatch::c_script_engine_write_message(
                                            this,
                                            c_text(c""),
                                            0i32,
                                            0i32,
                                            AS_MSGTYPE_ERROR,
                                            c_text(
                                                c"The behaviour is not compatible with the type",
                                            ),
                                        );
                                        return self::as_c_script_engine_config_error(
                                            this,
                                            AS_ILLEGAL_BEHAVIOUR_FOR_TYPE,
                                            c_text(c"RegisterObjectBehaviour"),
                                            super::as_string::address(
                                                object_type.add(AS_C_TYPE_INFO_NAME),
                                            ),
                                            decl,
                                        );
                                    }
                                    if (*beh
                                        .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
                                        .cast::<i32>()
                                        != 0i32)
                                    {
                                        return self::as_c_script_engine_config_error(
                                            this,
                                            AS_ALREADY_REGISTERED,
                                            c_text(c"RegisterObjectBehaviour"),
                                            super::as_string::address(
                                                object_type.add(AS_C_TYPE_INFO_NAME),
                                            ),
                                            decl,
                                        );
                                    }
                                    // Verify that the return type is bool
                                    if ({
                                        let mut tmp_9 = std::pin::pin!(Storage::<24>::new(Some(
                                            super::as_datatype::destroy
                                        )));
                                        super::as_datatype::as_c_data_type_different(
                                            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                            tmp_9.create(|dst| {
                                                super::as_datatype::primitive(dst, TT_BOOL, false);
                                            }),
                                        )
                                    }) {
                                        return self::as_c_script_engine_config_error(
                                            this,
                                            AS_INVALID_DECLARATION,
                                            c_text(c"RegisterObjectBehaviour"),
                                            super::as_string::address(
                                                object_type.add(AS_C_TYPE_INFO_NAME),
                                            ),
                                            decl,
                                        );
                                    }
                                    // Verify that there are two parameters
                                    if (array::get_length(
                                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                    ) != (2i32 as u32))
                                    {
                                        return self::as_c_script_engine_config_error(
                                            this,
                                            AS_INVALID_DECLARATION,
                                            c_text(c"RegisterObjectBehaviour"),
                                            super::as_string::address(
                                                object_type.add(AS_C_TYPE_INFO_NAME),
                                            ),
                                            decl,
                                        );
                                    }
                                    // The first parameter must be an inref (to receive the object type), and
                                    // the second must be a bool out ref (to return if the type should or shouldn't be garbage collected)
                                    if ({
                                        let mut tmp_10 = std::pin::pin!(Storage::<24>::new(Some(
                                            super::as_datatype::destroy
                                        )));
                                        ((((*(array::Array::<u32>::at(
                                            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                                            (0i32 as u32),
                                        ))
                                        .cast::<u32>()
                                            as i32)
                                            != (AS_TM_INREF as i32))
                                            || ((*(array::Array::<u32>::at(
                                                func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                                                (1i32 as u32),
                                            ))
                                            .cast::<u32>()
                                                as i32)
                                                != (AS_TM_OUTREF as i32)))
                                            || !(super::as_datatype::as_c_data_type_is_equal_except_ref(
                                                array::Array::<array::DataType>::at(
                                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                    (1i32 as u32),
                                                ),
                                                tmp_10.create(|dst| {
                                                    super::as_datatype::primitive(
                                                        dst, TT_BOOL, false,
                                                    );
                                                }),
                                            )))
                                    }) {
                                        return self::as_c_script_engine_config_error(
                                            this,
                                            AS_INVALID_DECLARATION,
                                            c_text(c"RegisterObjectBehaviour"),
                                            super::as_string::address(
                                                object_type.add(AS_C_TYPE_INFO_NAME),
                                            ),
                                            decl,
                                        );
                                    }
                                    *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = {
                                        let place = beh.add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK);
                                        *place.cast::<i32>() =
                                            self::as_c_script_engine_add_behaviour_function(
                                                this, func, internal,
                                            );
                                        *place.cast::<i32>()
                                    };
                                } else {
                                    if (((behaviour as i32) >= (AS_BEHAVE_FIRST_GC as i32))
                                        && ((behaviour as i32) <= (AS_BEHAVE_LAST_GC as i32)))
                                    {
                                        // Only allow GC behaviours for types registered to be garbage collected
                                        if (!((*((*func
                                            .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                            .cast::<Ptr>())
                                        .add(AS_C_TYPE_INFO_FLAGS))
                                        .cast::<u32>()
                                            & AS_OBJ_GC)
                                            != 0u32))
                                        {
                                            super::dispatch::c_script_engine_write_message(
                                                this,
                                                c_text(c""),
                                                0i32,
                                                0i32,
                                                AS_MSGTYPE_ERROR,
                                                c_text(c"The behaviour is not compatible with the type"),
                                            );
                                            return self::as_c_script_engine_config_error(
                                                this,
                                                AS_ILLEGAL_BEHAVIOUR_FOR_TYPE,
                                                c_text(c"RegisterObjectBehaviour"),
                                                super::as_string::address(
                                                    object_type.add(AS_C_TYPE_INFO_NAME),
                                                ),
                                                decl,
                                            );
                                        }
                                        // Verify parameter count
                                        if (((((behaviour as i32)
                                            == (AS_BEHAVE_GETREFCOUNT as i32))
                                            || ((behaviour as i32)
                                                == (AS_BEHAVE_SETGCFLAG as i32)))
                                            || ((behaviour as i32)
                                                == (AS_BEHAVE_GETGCFLAG as i32)))
                                            && (array::get_length(
                                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                            ) != (0i32 as u32)))
                                        {
                                            return self::as_c_script_engine_config_error(
                                                this,
                                                AS_INVALID_DECLARATION,
                                                c_text(c"RegisterObjectBehaviour"),
                                                super::as_string::address(
                                                    object_type.add(AS_C_TYPE_INFO_NAME),
                                                ),
                                                decl,
                                            );
                                        }
                                        if ((((behaviour as i32) == (AS_BEHAVE_ENUMREFS as i32))
                                            || ((behaviour as i32)
                                                == (AS_BEHAVE_RELEASEREFS as i32)))
                                            && (array::get_length(
                                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                            ) != (1i32 as u32)))
                                        {
                                            return self::as_c_script_engine_config_error(
                                                this,
                                                AS_INVALID_DECLARATION,
                                                c_text(c"RegisterObjectBehaviour"),
                                                super::as_string::address(
                                                    object_type.add(AS_C_TYPE_INFO_NAME),
                                                ),
                                                decl,
                                            );
                                        }
                                        // Verify return type
                                        if ({
                                            let mut tmp_11 = std::pin::pin!(Storage::<24>::new(
                                                Some(super::as_datatype::destroy)
                                            ));
                                            (((behaviour as i32) == (AS_BEHAVE_GETREFCOUNT as i32))
                                                && super::as_datatype::as_c_data_type_different(
                                                    func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                                    tmp_11.create(|dst| {
                                                        super::as_datatype::primitive(
                                                            dst, TT_INT, false,
                                                        );
                                                    }),
                                                ))
                                        }) {
                                            return self::as_c_script_engine_config_error(
                                                this,
                                                AS_INVALID_DECLARATION,
                                                c_text(c"RegisterObjectBehaviour"),
                                                super::as_string::address(
                                                    object_type.add(AS_C_TYPE_INFO_NAME),
                                                ),
                                                decl,
                                            );
                                        }
                                        if ({
                                            let mut tmp_12 = std::pin::pin!(Storage::<24>::new(
                                                Some(super::as_datatype::destroy)
                                            ));
                                            (((behaviour as i32) == (AS_BEHAVE_GETGCFLAG as i32))
                                                && super::as_datatype::as_c_data_type_different(
                                                    func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                                    tmp_12.create(|dst| {
                                                        super::as_datatype::primitive(
                                                            dst, TT_BOOL, false,
                                                        );
                                                    }),
                                                ))
                                        }) {
                                            return self::as_c_script_engine_config_error(
                                                this,
                                                AS_INVALID_DECLARATION,
                                                c_text(c"RegisterObjectBehaviour"),
                                                super::as_string::address(
                                                    object_type.add(AS_C_TYPE_INFO_NAME),
                                                ),
                                                decl,
                                            );
                                        }
                                        if ({
                                            let mut tmp_13 = std::pin::pin!(Storage::<24>::new(
                                                Some(super::as_datatype::destroy)
                                            ));
                                            (((((behaviour as i32)
                                                == (AS_BEHAVE_SETGCFLAG as i32))
                                                || ((behaviour as i32)
                                                    == (AS_BEHAVE_ENUMREFS as i32)))
                                                || ((behaviour as i32)
                                                    == (AS_BEHAVE_RELEASEREFS as i32)))
                                                && super::as_datatype::as_c_data_type_different(
                                                    func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                                    tmp_13.create(|dst| {
                                                        super::as_datatype::primitive(
                                                            dst, TT_VOID, false,
                                                        );
                                                    }),
                                                ))
                                        }) {
                                            return self::as_c_script_engine_config_error(
                                                this,
                                                AS_INVALID_DECLARATION,
                                                c_text(c"RegisterObjectBehaviour"),
                                                super::as_string::address(
                                                    object_type.add(AS_C_TYPE_INFO_NAME),
                                                ),
                                                decl,
                                            );
                                        }
                                        if ((behaviour as i32) == (AS_BEHAVE_GETREFCOUNT as i32)) {
                                            *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = {
                                                let place =
                                                    beh.add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT);
                                                *place.cast::<i32>() =
                                                    self::as_c_script_engine_add_behaviour_function(
                                                        this, func, internal,
                                                    );
                                                *place.cast::<i32>()
                                            };
                                        } else {
                                            if ((behaviour as i32) == (AS_BEHAVE_SETGCFLAG as i32))
                                            {
                                                *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = {
                                                    let place =
                                                        beh.add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG);
                                                    *place.cast::<i32>() = self::as_c_script_engine_add_behaviour_function(this, func, internal);
                                                    *place.cast::<i32>()
                                                };
                                            } else {
                                                if ((behaviour as i32)
                                                    == (AS_BEHAVE_GETGCFLAG as i32))
                                                {
                                                    *func
                                                        .add(AS_C_SCRIPT_FUNCTION_ID)
                                                        .cast::<i32>() = {
                                                        let place = beh
                                                            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG);
                                                        *place.cast::<i32>() = self::as_c_script_engine_add_behaviour_function(this, func, internal);
                                                        *place.cast::<i32>()
                                                    };
                                                } else {
                                                    if ((behaviour as i32)
                                                        == (AS_BEHAVE_ENUMREFS as i32))
                                                    {
                                                        *func
                                                            .add(AS_C_SCRIPT_FUNCTION_ID)
                                                            .cast::<i32>() = {
                                                            let place = beh.add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES);
                                                            *place.cast::<i32>() = self::as_c_script_engine_add_behaviour_function(this, func, internal);
                                                            *place.cast::<i32>()
                                                        };
                                                    } else {
                                                        if ((behaviour as i32)
                                                            == (AS_BEHAVE_RELEASEREFS as i32))
                                                        {
                                                            *func
                                                                .add(AS_C_SCRIPT_FUNCTION_ID)
                                                                .cast::<i32>() = {
                                                                let place = beh.add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES);
                                                                *place.cast::<i32>() = self::as_c_script_engine_add_behaviour_function(this, func, internal);
                                                                *place.cast::<i32>()
                                                            };
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        if ((behaviour as i32)
                                            == (AS_BEHAVE_GET_WEAKREF_FLAG as i32))
                                        {
                                            // This behaviour is only allowed for reference types
                                            if (!((*((*func
                                                .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                .cast::<Ptr>())
                                            .add(AS_C_TYPE_INFO_FLAGS))
                                            .cast::<u32>()
                                                & AS_OBJ_REF)
                                                != 0u32))
                                            {
                                                super::dispatch::c_script_engine_write_message(
                                                    this,
                                                    c_text(c""),
                                                    0i32,
                                                    0i32,
                                                    AS_MSGTYPE_ERROR,
                                                    c_text(c"The behaviour is not compatible with the type"),
                                                );
                                                return self::as_c_script_engine_config_error(
                                                    this,
                                                    AS_ILLEGAL_BEHAVIOUR_FOR_TYPE,
                                                    c_text(c"RegisterObjectBehaviour"),
                                                    super::as_string::address(
                                                        object_type.add(AS_C_TYPE_INFO_NAME),
                                                    ),
                                                    decl,
                                                );
                                            }
                                            // Don't allow it if the type is registered with nohandle or scoped
                                            if ((*((*func
                                                .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE)
                                                .cast::<Ptr>())
                                            .add(AS_C_TYPE_INFO_FLAGS))
                                            .cast::<u32>()
                                                & (((AS_OBJ_NOHANDLE as i32)
                                                    | (AS_OBJ_SCOPED as i32))
                                                    as u32))
                                                != 0u32)
                                            {
                                                super::dispatch::c_script_engine_write_message(
                                                    this,
                                                    c_text(c""),
                                                    0i32,
                                                    0i32,
                                                    AS_MSGTYPE_ERROR,
                                                    c_text(c"The behaviour is not compatible with the type"),
                                                );
                                                return self::as_c_script_engine_config_error(
                                                    this,
                                                    AS_ILLEGAL_BEHAVIOUR_FOR_TYPE,
                                                    c_text(c"RegisterObjectBehaviour"),
                                                    super::as_string::address(
                                                        object_type.add(AS_C_TYPE_INFO_NAME),
                                                    ),
                                                    decl,
                                                );
                                            }
                                            // Verify that the return type is a reference since it needs to return a pointer to an asISharedBool
                                            if (!(super::as_datatype::reference(
                                                func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                            ))) {
                                                return self::as_c_script_engine_config_error(
                                                    this,
                                                    AS_INVALID_DECLARATION,
                                                    c_text(c"RegisterObjectBehaviour"),
                                                    super::as_string::address(
                                                        object_type.add(AS_C_TYPE_INFO_NAME),
                                                    ),
                                                    decl,
                                                );
                                            }
                                            // Verify that there are no parameters
                                            if (array::get_length(
                                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                            ) != (0i32 as u32))
                                            {
                                                return self::as_c_script_engine_config_error(
                                                    this,
                                                    AS_INVALID_DECLARATION,
                                                    c_text(c"RegisterObjectBehaviour"),
                                                    super::as_string::address(
                                                        object_type.add(AS_C_TYPE_INFO_NAME),
                                                    ),
                                                    decl,
                                                );
                                            }
                                            if (*beh
                                                .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
                                                .cast::<i32>()
                                                != 0i32)
                                            {
                                                return self::as_c_script_engine_config_error(
                                                    this,
                                                    AS_ALREADY_REGISTERED,
                                                    c_text(c"RegisterObjectBehaviour"),
                                                    super::as_string::address(
                                                        object_type.add(AS_C_TYPE_INFO_NAME),
                                                    ),
                                                    decl,
                                                );
                                            }
                                            *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = {
                                                let place =
                                                    beh.add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG);
                                                *place.cast::<i32>() =
                                                    self::as_c_script_engine_add_behaviour_function(
                                                        this, func, internal,
                                                    );
                                                *place.cast::<i32>()
                                            };
                                        } else {
                                            return self::as_c_script_engine_config_error(
                                                this,
                                                AS_INVALID_ARG,
                                                c_text(c"RegisterObjectBehaviour"),
                                                super::as_string::address(
                                                    object_type.add(AS_C_TYPE_INFO_NAME),
                                                ),
                                                decl,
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
        if (*func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>(),
                c_text(c"RegisterObjectBehaviour"),
                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                decl,
            );
        }
        // Return function id as success
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>()
    }
}

// asCScriptEngine::SetTemplateRestrictions
#[unsafe(export_name = "_ZN15asCScriptEngine23SetTemplateRestrictionsEP13asCObjectTypeP17asCScriptFunctionPKcS5_")]
pub(crate) unsafe extern "C" fn as_c_script_engine_set_template_restrictions(
    this: Ptr,
    mut template_type: Ptr,
    mut func: Ptr,
    mut caller: Ptr,
    mut decl: Ptr,
) -> i32 {
    unsafe {
        {
            let mut sub_type_idx: u32 = (0i32 as u32);
            while (sub_type_idx
                < array::get_length(template_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES)))
            {
                {
                    if (super::as_datatype::info(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE))
                        == super::as_datatype::info(array::Array::<array::DataType>::at(
                            template_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                            sub_type_idx,
                        )))
                    {
                        if (super::as_datatype::object_handle(
                            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                        )) {
                            *template_type
                                .add(AS_C_OBJECT_TYPE_ACCEPT_VALUE_SUB_TYPE)
                                .cast::<bool>() = false;
                        } else {
                            if (!(super::as_datatype::reference(
                                func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                            ))) {
                                *template_type
                                    .add(AS_C_OBJECT_TYPE_ACCEPT_REF_SUB_TYPE)
                                    .cast::<bool>() = false;
                            }
                        }
                        // Can't support template subtypes by value, since each type is treated differently in the ABI
                        if (!(super::as_datatype::object_handle(
                            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                        )) && !(super::as_datatype::reference(
                            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                        ))) {
                            return self::as_c_script_engine_config_error(
                                this,
                                AS_NOT_SUPPORTED,
                                caller,
                                super::as_string::address(template_type.add(AS_C_TYPE_INFO_NAME)),
                                decl,
                            );
                        }
                    }
                    {
                        let mut n: u32 = (0i32 as u32);
                        while (n < array::get_length(
                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        )) {
                            {
                                if (super::as_datatype::info(array::Array::<array::DataType>::at(
                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                    n,
                                )) == super::as_datatype::info(
                                    array::Array::<array::DataType>::at(
                                        template_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                        sub_type_idx,
                                    ),
                                )) {
                                    // TODO: If unsafe references are allowed, then inout references allow value types
                                    if (super::as_datatype::object_handle(array::Array::<
                                        array::DataType,
                                    >::at(
                                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        n,
                                    )) || (super::as_datatype::reference(array::Array::<
                                        array::DataType,
                                    >::at(
                                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        n,
                                    )) && ((*(array::Array::<u32>::at(
                                        func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                                        n,
                                    ))
                                    .cast::<u32>()
                                        as i32)
                                        == (AS_TM_INOUTREF as i32))))
                                    {
                                        *template_type
                                            .add(AS_C_OBJECT_TYPE_ACCEPT_VALUE_SUB_TYPE)
                                            .cast::<bool>() = false;
                                    } else {
                                        if (!(super::as_datatype::reference(array::Array::<
                                            array::DataType,
                                        >::at(
                                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                            n,
                                        )))) {
                                            *template_type
                                                .add(AS_C_OBJECT_TYPE_ACCEPT_REF_SUB_TYPE)
                                                .cast::<bool>() = false;
                                        }
                                    }
                                    // Can't support template subtypes by value, since each type is treated differently in the ABI
                                    if (!(super::as_datatype::object_handle(array::Array::<
                                        array::DataType,
                                    >::at(
                                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        n,
                                    ))) && !(super::as_datatype::reference(array::Array::<
                                        array::DataType,
                                    >::at(
                                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        n,
                                    )))) {
                                        return self::as_c_script_engine_config_error(
                                            this,
                                            AS_NOT_SUPPORTED,
                                            caller,
                                            super::as_string::address(
                                                template_type.add(AS_C_TYPE_INFO_NAME),
                                            ),
                                            decl,
                                        );
                                    }
                                }
                            }
                            n = n.wrapping_add(1u32);
                        }
                    }
                }
                sub_type_idx = sub_type_idx.wrapping_add(1u32);
            }
        }
        AS_SUCCESS
    }
}

// asCScriptEngine::VerifyVarTypeNotInFunction
#[unsafe(export_name = "_ZN15asCScriptEngine26VerifyVarTypeNotInFunctionEP17asCScriptFunction")]
unsafe extern "C" fn as_c_script_engine_verify_var_type_not_in_function(
    this: Ptr,
    mut func: Ptr,
) -> i32 {
    unsafe {
        // Don't allow var type in this function
        if ((super::as_datatype::token(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE)) as i32)
            == (TT_QUESTION as i32))
        {
            return AS_INVALID_DECLARATION;
        }
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
                {
                    if ((super::as_datatype::token(array::Array::<array::DataType>::at(
                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                        n,
                    )) as i32)
                        == (TT_QUESTION as i32))
                    {
                        return AS_INVALID_DECLARATION;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        0i32
    }
}

// asCScriptEngine::AddBehaviourFunction
#[unsafe(export_name = "_ZN15asCScriptEngine20AddBehaviourFunctionER17asCScriptFunctionR26asSSystemFunctionInterface")]
pub(crate) unsafe extern "C" fn as_c_script_engine_add_behaviour_function(
    this: Ptr,
    mut func: Ptr,
    mut internal: Ptr,
) -> i32 {
    unsafe {
        let mut n: u32 = 0u32;
        let mut id: i32 = self::as_c_script_engine_get_next_script_function_id(this);
        let new_interface = super::binding::register(internal);
        if new_interface.is_null() {
            return AS_OUT_OF_MEMORY;
        }
        let mut f: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(placement, this, null_mut::<u8>(), AS_FUNC_SYSTEM);
            placement
        };
        if f.is_null() {
            super::binding::release(new_interface);
            return AS_OUT_OF_MEMORY;
        }

        super::as_string::assign_copy(
            f.add(AS_C_SCRIPT_FUNCTION_NAME),
            func.add(AS_C_SCRIPT_FUNCTION_NAME),
        );
        *f.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>() = new_interface;
        super::as_datatype::as_c_data_type_assign(
            f.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
        );
        *f.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() =
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>();
        if (!(*f.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null()) {
            super::dispatch::c_type_info_add_ref_internal(
                *f.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
            );
        }
        *f.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() = id;
        super::as_scriptfunction::set_trait::<4>(
            f,
            super::dispatch::c_script_function_is_read_only(func),
        );
        *f.add(AS_C_SCRIPT_FUNCTION_ACCESS_MASK).cast::<u32>() = *this
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK)
            .cast::<u32>();
        array::Array::<array::DataType>::assign(
            f.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
        );
        array::Array::<array::Text>::assign(
            f.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
        );
        array::Array::<u32>::assign(
            f.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
        );
        {
            n = (0i32 as u32);
            while (n < array::get_length(func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS))) {
                {
                    if (!(*(array::Array::<Ptr>::at(
                        func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                        n,
                    ))
                    .cast::<Ptr>())
                    .is_null())
                    {
                        {
                            let mut tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            array::Array::<Ptr>::push_last(
                                f.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                tmp_2.put({
                                    let placement = as_memory::allocate(24u64);
                                    super::as_string::copy(
                                        placement,
                                        *(array::Array::<Ptr>::at(
                                            func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                            n,
                                        ))
                                        .cast::<Ptr>(),
                                    );
                                    placement
                                }),
                            );
                        }
                    } else {
                        {
                            let mut tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            array::Array::<Ptr>::push_last(
                                f.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                tmp_3.put(null_mut::<u8>()),
                            );
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        self::as_c_script_engine_add_script_function(this, f);
        // If parameter type from other groups are used, add references
        super::as_configgroup::as_c_config_group_add_references_for_func(
            *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>(),
            this,
            f,
        );
        id
    }
}

// asCScriptEngine::RegisterGlobalProperty

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine22RegisterGlobalPropertyEPKcPv")]
unsafe extern "C" fn as_c_script_engine_register_global_property(
    this: Ptr,
    mut declaration: Ptr,
    mut pointer: Ptr,
) -> i32 {
    unsafe {
        // Don't accept a null pointer
        if pointer.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterGlobalProperty"),
                declaration,
                null_mut::<u8>(),
            );
        }
        let mut type_value_storage =
            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let type_value = type_value_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut r: i32 = 0i32;
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        if ({
            r = super::as_builder::as_c_builder_verify_property(
                bld,
                null_mut::<u8>(),
                declaration,
                name,
                type_value,
                *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            );
            r
        } < 0i32)
        {
            return self::as_c_script_engine_config_error(
                this,
                r,
                c_text(c"RegisterGlobalProperty"),
                declaration,
                null_mut::<u8>(),
            );
        }
        // Don't allow registering references as global properties
        if super::as_datatype::reference(type_value) {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_TYPE,
                c_text(c"RegisterGlobalProperty"),
                declaration,
                null_mut::<u8>(),
            );
        }
        // Store the property info
        let mut prop: Ptr = self::as_c_script_engine_allocate_global_property(this);
        super::as_string::assign_copy(prop.add(AS_C_GLOBAL_PROPERTY_NAME), name);
        *prop.add(AS_C_GLOBAL_PROPERTY_NAME_SPACE).cast::<Ptr>() =
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>();
        super::as_datatype::as_c_data_type_assign(prop.add(AS_C_GLOBAL_PROPERTY_TYPE), type_value);
        *prop.add(AS_C_GLOBAL_PROPERTY_ACCESS_MASK).cast::<u32>() = *this
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK)
            .cast::<u32>();
        super::as_globalproperty::as_c_global_property_set_registered_address(prop, pointer);
        {
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            super::map::Map::<Ptr, Ptr>::insert(
                this.add(AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP),
                tmp.put(super::as_globalproperty::as_c_global_property_get_address_of_value(prop)),
                (&raw mut prop).cast::<u8>(),
            );
        }
        super::symbols::put::<56, 0>(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS), prop);
        super::as_globalproperty::as_c_global_property_add_ref(prop);
        array::Array::<Ptr>::push_last(
            (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>())
                .add(AS_C_CONFIG_GROUP_GLOBAL_PROPS),
            (&raw mut prop).cast::<u8>(),
        );
        super::as_configgroup::as_c_config_group_add_references_for_type(
            *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>(),
            this,
            super::as_datatype::info(type_value),
        );
        AS_SUCCESS
    }
}

// asCScriptEngine::AllocateGlobalProperty

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine22AllocateGlobalPropertyEv")]
pub(crate) unsafe extern "C" fn as_c_script_engine_allocate_global_property(this: Ptr) -> Ptr {
    unsafe {
        let mut prop: Ptr = {
            let placement = as_memory::allocate(112u64);
            super::as_globalproperty::construct_as_c_global_property(placement);
            placement
        };
        if prop.is_null() {
            // Out of memory
            return null_mut::<u8>();
        }
        // First check the availability of a free slot
        if (array::get_length(this.add(AS_C_SCRIPT_ENGINE_FREE_GLOBAL_PROPERTY_IDS)) != 0u32) {
            *prop.add(AS_C_GLOBAL_PROPERTY_ID).cast::<u32>() = (array::Array::<i32>::pop_last(
                this.add(AS_C_SCRIPT_ENGINE_FREE_GLOBAL_PROPERTY_IDS),
            ) as u32);
            *(array::Array::<Ptr>::at(
                this.add(AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES),
                *prop.add(AS_C_GLOBAL_PROPERTY_ID).cast::<u32>(),
            ))
            .cast::<Ptr>() = prop;
            return prop;
        }
        *prop.add(AS_C_GLOBAL_PROPERTY_ID).cast::<u32>() =
            array::get_length(this.add(AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES));
        array::Array::<Ptr>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES),
            (&raw mut prop).cast::<u8>(),
        );
        prop
    }
}

// asCScriptEngine::RemoveGlobalProperty

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine20RemoveGlobalPropertyEP17asCGlobalProperty")]
pub(crate) unsafe extern "C" fn as_c_script_engine_remove_global_property(
    this: Ptr,
    mut prop: Ptr,
) {
    unsafe {
        let mut index: i32 = array::Array::<Ptr>::index_of(
            this.add(AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES),
            (&raw mut prop).cast::<u8>(),
        );
        if (index >= 0i32) {
            array::Array::<i32>::push_last(
                this.add(AS_C_SCRIPT_ENGINE_FREE_GLOBAL_PROPERTY_IDS),
                (&raw mut index).cast::<u8>(),
            );
            *(array::Array::<Ptr>::at(
                this.add(AS_C_SCRIPT_ENGINE_GLOBAL_PROPERTIES),
                (index as u32),
            ))
            .cast::<Ptr>() = null_mut::<u8>();
            let mut node: Ptr = null_mut::<u8>();
            {
                let mut tmp = std::pin::pin!(Storage::<8>::new(None));
                super::map::Map::<Ptr, Ptr>::find(
                    this.add(AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP),
                    (&raw mut node).cast::<u8>(),
                    tmp.put(
                        super::as_globalproperty::as_c_global_property_get_address_of_value(prop),
                    ),
                );
            }

            if (!node.is_null()) {
                super::map::Map::<Ptr, Ptr>::erase(
                    this.add(AS_C_SCRIPT_ENGINE_VAR_ADDRESS_MAP),
                    node,
                );
            }
            super::as_globalproperty::as_c_global_property_release(prop);
        }
    }
}

// asCScriptEngine::GetGlobalPropertyCount

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine22GetGlobalPropertyCountEv")]
unsafe extern "C" fn as_c_script_engine_get_global_property_count(this: Ptr) -> u32 {
    unsafe { super::symbols::size(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS)) }
}

// asCScriptEngine::GetGlobalPropertyByIndex

// interface
// TODO: If the typeId ever encodes the const flag, then the isConst parameter should be removed
#[unsafe(export_name = "_ZNK15asCScriptEngine24GetGlobalPropertyByIndexEjPPKcS2_PiPbS2_PPvPj")]
unsafe extern "C" fn as_c_script_engine_get_global_property_by_index(
    this: Ptr,
    mut index: u32,
    mut name: Ptr,
    mut name_space: Ptr,
    mut type_id: Ptr,
    mut is_const: Ptr,
    mut config_group: Ptr,
    mut pointer: Ptr,
    mut access_mask: Ptr,
) -> i32 {
    unsafe {
        let mut prop: Ptr =
            super::symbols::get(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS), index);
        if prop.is_null() {
            return AS_INVALID_ARG;
        }
        if (!name.is_null()) {
            *name.cast::<Ptr>() =
                super::as_string::address_const(prop.add(AS_C_GLOBAL_PROPERTY_NAME));
        }
        if (!name_space.is_null()) {
            *name_space.cast::<Ptr>() = super::as_string::address(
                (*prop.add(AS_C_GLOBAL_PROPERTY_NAME_SPACE).cast::<Ptr>())
                    .add(AS_S_NAME_SPACE_NAME),
            );
        }
        if (!type_id.is_null()) {
            *type_id.cast::<i32>() = self::as_c_script_engine_get_type_id_from_data_type(
                this,
                prop.add(AS_C_GLOBAL_PROPERTY_TYPE),
            );
        }
        if (!is_const.is_null()) {
            *is_const.cast::<bool>() = super::as_datatype::as_c_data_type_is_read_only(
                prop.add(AS_C_GLOBAL_PROPERTY_TYPE),
            );
        }
        if (!pointer.is_null()) {
            *pointer.cast::<Ptr>() =
                super::as_globalproperty::as_c_global_property_get_registered_address(prop);
        }
        if (!access_mask.is_null()) {
            *access_mask.cast::<u32>() = *prop.add(AS_C_GLOBAL_PROPERTY_ACCESS_MASK).cast::<u32>();
        }
        if (!config_group.is_null()) {
            let mut group: Ptr =
                self::as_c_script_engine_find_config_group_for_global_var(this, (index as i32));
            if (!group.is_null()) {
                *config_group.cast::<Ptr>() =
                    super::as_string::address(group.add(AS_C_CONFIG_GROUP_GROUP_NAME));
            } else {
                *config_group.cast::<Ptr>() = null_mut::<u8>();
            }
        }
        AS_SUCCESS
    }
}

// asCScriptEngine::GetGlobalPropertyIndexByName

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine28GetGlobalPropertyIndexByNameEPKc")]
unsafe extern "C" fn as_c_script_engine_get_global_property_index_by_name(
    this: Ptr,
    mut name: Ptr,
) -> i32 {
    unsafe {
        let mut ns: Ptr = *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>();
        // Find the global var id
        while (!ns.is_null()) {
            let mut id: i32 = {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                super::symbols::first_index(
                    this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS),
                    ns,
                    tmp.create(|dst| {
                        super::as_string::from_c(dst, name);
                    }),
                )
            };
            if (id >= 0i32) {
                return id;
            }
            // Recursively search parent namespace
            ns = self::as_c_script_engine_get_parent_name_space(this, ns);
        }
        AS_NO_GLOBAL_VAR
    }
}

// asCScriptEngine::GetGlobalPropertyIndexByDecl

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine28GetGlobalPropertyIndexByDeclEPKc")]
unsafe extern "C" fn as_c_script_engine_get_global_property_index_by_decl(
    this: Ptr,
    mut decl: Ptr,
) -> i32 {
    unsafe {
        // This const cast is OK. The builder won't modify the engine
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        // Don't write parser errors to the message callback
        *bld.add(AS_C_BUILDER_SILENT).cast::<bool>() = true;
        let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let name = name_storage.create(|dst| {
            super::as_string::init(dst);
        });
        let mut ns: Ptr = null_mut::<u8>();
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut r: i32 = super::as_builder::as_c_builder_parse_variable_declaration(
            bld,
            decl,
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            name,
            (&raw mut ns).cast::<u8>(),
            dt,
        );
        if (r < 0i32) {
            return r;
        }
        // Search for a match
        while (!ns.is_null()) {
            let mut id: i32 = {
                super::symbols::filtered_index(
                    this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS),
                    ns,
                    name,
                    dt,
                )
            };
            if (id >= 0i32) {
                return id;
            }
            ns = self::as_c_script_engine_get_parent_name_space(this, ns);
        }
        AS_NO_GLOBAL_VAR
    }
}

// asCScriptEngine::RegisterObjectMethod

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine20RegisterObjectMethodEPKcS1_RK10asSFuncPtrjPvib")]
unsafe extern "C" fn as_c_script_engine_register_object_method(
    this: Ptr,
    mut obj: Ptr,
    mut declaration: Ptr,
    mut func_pointer: Ptr,
    mut call_conv: u32,
    mut auxiliary: Ptr,
    mut composite_offset: i32,
    mut is_composite_indirect: bool,
) -> i32 {
    unsafe {
        if obj.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterObjectMethod"),
                obj,
                declaration,
            );
        }
        // Determine the object type
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        let mut r: i32 = super::as_builder::as_c_builder_parse_data_type(
            bld,
            obj,
            dt,
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            false,
        );
        if (r < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                r,
                c_text(c"RegisterObjectMethod"),
                obj,
                declaration,
            );
        }
        // Don't allow application to modify primitives or handles
        if (super::as_datatype::info(dt).is_null()
            || (super::as_datatype::object_handle(dt)
                && !((super::dispatch::c_type_info_get_flags(super::as_datatype::info(dt))
                    & AS_OBJ_IMPLICIT_HANDLE)
                    != 0u32)))
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterObjectMethod"),
                obj,
                declaration,
            );
        }
        // Don't allow application to modify built-in types or funcdefs
        if (((super::as_datatype::info(dt) == this.add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS))
            || (super::as_datatype::info(dt)
                == this.add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS)))
            || !(super::as_typeinfo::cast_to_funcdef_type(super::as_datatype::info(dt))).is_null())
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterObjectMethod"),
                obj,
                declaration,
            );
        }
        // Don't allow modifying generated template instances
        if ({
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            ((!super::as_datatype::info(dt).is_null()
                && ((*super::as_datatype::info(dt)
                    .add(AS_C_TYPE_INFO_FLAGS)
                    .cast::<u32>()
                    & AS_OBJ_TEMPLATE)
                    != 0u32))
                && array::Array::<Ptr>::exists(
                    this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                    tmp.put(super::as_typeinfo::cast_to_object_type(
                        super::as_datatype::info(dt),
                    )),
                ))
        }) {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_TYPE,
                c_text(c"RegisterObjectMethod"),
                obj,
                declaration,
            );
        }
        self::as_c_script_engine_register_method_to_object_type(
            this,
            super::as_typeinfo::cast_to_object_type(super::as_datatype::info(dt)),
            declaration,
            func_pointer,
            call_conv,
            auxiliary,
            composite_offset,
            is_composite_indirect,
        )
    }
}

// asCScriptEngine::RegisterMethodToObjectType

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine26RegisterMethodToObjectTypeEP13asCObjectTypePKcRK10asSFuncPtrjPvib")]
pub(crate) unsafe extern "C" fn as_c_script_engine_register_method_to_object_type(
    this: Ptr,
    mut object_type: Ptr,
    mut declaration: Ptr,
    mut func_pointer: Ptr,
    mut call_conv: u32,
    mut auxiliary: Ptr,
    mut composite_offset: i32,
    mut is_composite_indirect: bool,
) -> i32 {
    unsafe {
        let mut internal_storage =
            std::pin::pin!(Storage::<128>::new(Some(super::callable::dispose)));
        let internal = internal_storage.create(|dst| {
            super::callable::init(dst);
        });
        let mut r: i32 = ffi::detect_calling_convention(
            true,
            func_pointer,
            (call_conv as i32),
            auxiliary,
            internal,
        );
        if (r < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                r,
                c_text(c"RegisterObjectMethod"),
                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                declaration,
            );
        }
        *internal
            .add(AS_S_SYSTEM_FUNCTION_INTERFACE_COMPOSITE_OFFSET)
            .cast::<i32>() = composite_offset;
        *internal
            .add(AS_S_SYSTEM_FUNCTION_INTERFACE_IS_COMPOSITE_INDIRECT)
            .cast::<bool>() = is_composite_indirect;
        if (((composite_offset != 0i32) || is_composite_indirect)
            && (call_conv != AS_CALL_THISCALL))
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterObjectMethod"),
                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                declaration,
            );
        }
        // TODO: cleanup: This is identical to what is in RegisterMethodToObjectType
        // If the object type is a template, make sure there are no generated instances already
        if ((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE) != 0u32) {
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES)))
                {
                    {
                        let mut tmpl: Ptr = *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                            n,
                        ))
                        .cast::<Ptr>();
                        if ((super::as_string::eq(
                            tmpl.add(AS_C_TYPE_INFO_NAME),
                            object_type.add(AS_C_TYPE_INFO_NAME),
                        ) && (*tmpl.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()
                            == *object_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>()))
                            && !(!(super::as_datatype::info(array::Array::<array::DataType>::at(
                                tmpl.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                (0i32 as u32),
                            )))
                            .is_null()
                                && ((*((super::as_datatype::info(array::Array::<
                                    array::DataType,
                                >::at(
                                    tmpl.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                    (0i32 as u32),
                                )))
                                .add(AS_C_TYPE_INFO_FLAGS))
                                .cast::<u32>()
                                    & AS_OBJ_TEMPLATE_SUBTYPE)
                                    != 0u32)))
                        {
                            let mut msg_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let msg = msg_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            {
                                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(
                                    super::as_datatype::destroy
                                )));
                                let mut tmp_2 =
                                    std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                                super::as_string::format_name(
                                    msg,
                                    c_text(c"Cannot register. The template type instance '%s' has already been generated."),
                                    super::as_string::address(tmp_2.create(|dst| {
                                        super::as_datatype::format_local(
                                            dst,
                                            tmp.create(|dst| {
                                                super::as_datatype::named(dst, tmpl, false);
                                            }),
                                            *tmpl.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                                        );
                                    })),
                                );
                            }
                            super::dispatch::c_script_engine_write_message(
                                this,
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_ERROR,
                                super::as_string::address(msg),
                            );
                            return self::as_c_script_engine_config_error(
                                this,
                                AS_ERROR,
                                c_text(c"RegisterObjectMethod"),
                                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                                declaration,
                            );
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
        }
        *this.add(AS_C_SCRIPT_ENGINE_IS_PREPARED).cast::<bool>() = false;
        // Put the system function in the list of system functions
        let new_interface = super::binding::register(internal);
        if new_interface.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_OUT_OF_MEMORY,
                c_text(c"RegisterObjectMethod"),
                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                declaration,
            );
        }
        let mut func: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(placement, this, null_mut::<u8>(), AS_FUNC_SYSTEM);
            placement
        };
        if func.is_null() {
            super::binding::release(new_interface);
            return self::as_c_script_engine_config_error(
                this,
                AS_OUT_OF_MEMORY,
                c_text(c"RegisterObjectMethod"),
                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                declaration,
            );
        }
        *func.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>() = new_interface;
        *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() = object_type;
        super::dispatch::c_type_info_add_ref_internal(
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
        );
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        r = super::as_builder::as_c_builder_parse_function_declaration(
            bld,
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
            declaration,
            func,
            true,
            new_interface.add(AS_S_SYSTEM_FUNCTION_INTERFACE_PARAM_AUTO_HANDLES),
            new_interface.add(AS_S_SYSTEM_FUNCTION_INTERFACE_RETURN_AUTO_HANDLE),
            NULL,
            NULL,
            NULL,
        );
        if (r < 0i32) {
            // Set as dummy function before deleting
            *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
            {
                let mut tmp_4: Ptr = func;
                super::dynamic::release_function(func);
                as_memory::release(tmp_4);
            }
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_DECLARATION,
                c_text(c"RegisterObjectMethod"),
                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                declaration,
            );
        }
        // Check name conflicts
        r = super::as_builder::as_c_builder_check_name_conflict_member(
            bld,
            object_type,
            super::as_string::address(func.add(AS_C_SCRIPT_FUNCTION_NAME)),
            null_mut::<u8>(),
            null_mut::<u8>(),
            false,
        );
        if (r < 0i32) {
            *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
            {
                let mut tmp_5: Ptr = func;
                super::dynamic::release_function(func);
                as_memory::release(tmp_5);
            }
            return self::as_c_script_engine_config_error(
                this,
                AS_NAME_TAKEN,
                c_text(c"RegisterObjectMethod"),
                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                declaration,
            );
        }
        // Check against duplicate methods
        if (((super::as_string::eq_c(func.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c"opConv"))
            || super::as_string::eq_c(func.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c"opImplConv")))
            || super::as_string::eq_c(func.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c"opCast")))
            || super::as_string::eq_c(func.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c"opImplCast")))
        {
            // opConv and opCast are special methods that the compiler differentiates between by the return type
            {
                let mut n_2: u32 = (0i32 as u32);
                while (n_2
                    < array::get_length(
                        (*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                            .add(AS_C_OBJECT_TYPE_METHODS),
                    ))
                {
                    {
                        let mut f: Ptr = *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (*(array::Array::<i32>::at(
                                (*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                                    .add(AS_C_OBJECT_TYPE_METHODS),
                                n_2,
                            ))
                            .cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>();
                        if (super::as_string::eq(
                            f.add(AS_C_SCRIPT_FUNCTION_NAME),
                            func.add(AS_C_SCRIPT_FUNCTION_NAME),
                        ) && super::as_scriptfunction::as_c_script_function_is_signature_except_name_equal(f, func))
                        {
                            *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
                            {
                                let mut tmp_6: Ptr = func;
                                super::dynamic::release_function(func);
                                as_memory::release(tmp_6);
                            }
                            return self::as_c_script_engine_config_error(
                                this,
                                AS_ALREADY_REGISTERED,
                                c_text(c"RegisterObjectMethod"),
                                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                                declaration,
                            );
                        }
                    }
                    n_2 = n_2.wrapping_add(1u32);
                }
            }
        } else {
            {
                let mut n_3: u32 = (0i32 as u32);
                while (n_3
                    < array::get_length(
                        (*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                            .add(AS_C_OBJECT_TYPE_METHODS),
                    ))
                {
                    {
                        let mut f_2: Ptr = *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (*(array::Array::<i32>::at(
                                (*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                                    .add(AS_C_OBJECT_TYPE_METHODS),
                                n_3,
                            ))
                            .cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>();
                        if (super::as_string::eq(f_2.add(AS_C_SCRIPT_FUNCTION_NAME), func.add(AS_C_SCRIPT_FUNCTION_NAME))
                            && super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_return_type_equal(f_2, func))
                        {
                            *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
                            {
                                let mut tmp_7: Ptr = func;
                                super::dynamic::release_function(func);
                                as_memory::release(tmp_7);
                            }
                            return self::as_c_script_engine_config_error(
                                this,
                                AS_ALREADY_REGISTERED,
                                c_text(c"RegisterObjectMethod"),
                                super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                                declaration,
                            );
                        }
                    }
                    n_3 = n_3.wrapping_add(1u32);
                }
            }
        }
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
            self::as_c_script_engine_get_next_script_function_id(this);
        array::Array::<i32>::push_last(
            (*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                .add(AS_C_OBJECT_TYPE_METHODS),
            func.add(AS_C_SCRIPT_FUNCTION_ID),
        );
        *func.add(AS_C_SCRIPT_FUNCTION_ACCESS_MASK).cast::<u32>() = *this
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK)
            .cast::<u32>();
        self::as_c_script_engine_add_script_function(this, func);
        // If parameter type from other groups are used, add references
        super::as_configgroup::as_c_config_group_add_references_for_func(
            *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>(),
            this,
            func,
        );
        // Check if the method restricts that use of the template to value types or reference types
        if ((*((*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
            .add(AS_C_TYPE_INFO_FLAGS))
        .cast::<u32>()
            & AS_OBJ_TEMPLATE)
            != 0u32)
        {
            r = self::as_c_script_engine_set_template_restrictions(
                this,
                *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
                func,
                c_text(c"RegisterObjectMethod"),
                declaration,
            );
            if (r < 0i32) {
                return r;
            }
        }
        // TODO: beh.copy member will be removed, so this is not necessary
        // Is this the default copy behaviour?
        if ({
            let mut tmp_8 = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            (((super::as_string::eq_c(func.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c"opAssign"))
                && (array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                    == (1i32 as u32)))
                && !super::dispatch::c_script_function_is_read_only(func))
                && (((*object_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                    & AS_OBJ_SCRIPT_OBJECT)
                    != 0u32)
                    || super::as_datatype::as_c_data_type_is_equal_except_ref_and_const(
                        array::Array::<array::DataType>::at(
                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            (0i32 as u32),
                        ),
                        tmp_8.create(|dst| {
                            super::as_datatype::named(
                                dst,
                                *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
                                false,
                            );
                        }),
                    )))
        }) {
            if (*(((*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                .add(AS_C_OBJECT_TYPE_BEH))
            .add(AS_S_TYPE_BEHAVIOUR_COPY))
            .cast::<i32>()
                != 0i32)
            {
                return self::as_c_script_engine_config_error(
                    this,
                    AS_ALREADY_REGISTERED,
                    c_text(c"RegisterObjectMethod"),
                    super::as_string::address(object_type.add(AS_C_TYPE_INFO_NAME)),
                    declaration,
                );
            }
            *(((*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                .add(AS_C_OBJECT_TYPE_BEH))
            .add(AS_S_TYPE_BEHAVIOUR_COPY))
            .cast::<i32>() = *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
            super::as_scriptfunction::as_c_script_function_add_ref_internal(func);
        }
        // Return the function id as success
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>()
    }
}

// asCScriptEngine::RegisterGlobalFunction

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine22RegisterGlobalFunctionEPKcRK10asSFuncPtrjPv")]
unsafe extern "C" fn as_c_script_engine_register_global_function(
    this: Ptr,
    mut declaration: Ptr,
    mut func_pointer: Ptr,
    mut call_conv: u32,
    mut auxiliary: Ptr,
) -> i32 {
    unsafe {
        let mut internal_storage =
            std::pin::pin!(Storage::<128>::new(Some(super::callable::dispose)));
        let internal = internal_storage.create(|dst| {
            super::callable::init(dst);
        });
        let mut r: i32 = ffi::detect_calling_convention(
            false,
            func_pointer,
            (call_conv as i32),
            auxiliary,
            internal,
        );
        if (r < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                r,
                c_text(c"RegisterGlobalFunction"),
                declaration,
                null_mut::<u8>(),
            );
        }
        *this.add(AS_C_SCRIPT_ENGINE_IS_PREPARED).cast::<bool>() = false;
        // Put the system function in the list of system functions
        let new_interface = super::binding::register(internal);
        if new_interface.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_OUT_OF_MEMORY,
                c_text(c"RegisterGlobalFunction"),
                declaration,
                null_mut::<u8>(),
            );
        }
        let mut func: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(placement, this, null_mut::<u8>(), AS_FUNC_SYSTEM);
            placement
        };
        if func.is_null() {
            super::binding::release(new_interface);
            return self::as_c_script_engine_config_error(
                this,
                AS_OUT_OF_MEMORY,
                c_text(c"RegisterGlobalFunction"),
                declaration,
                null_mut::<u8>(),
            );
        }
        *func.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>() = new_interface;
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        r = super::as_builder::as_c_builder_parse_function_declaration(
            bld,
            null_mut::<u8>(),
            declaration,
            func,
            true,
            new_interface.add(AS_S_SYSTEM_FUNCTION_INTERFACE_PARAM_AUTO_HANDLES),
            new_interface.add(AS_S_SYSTEM_FUNCTION_INTERFACE_RETURN_AUTO_HANDLE),
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            NULL,
            NULL,
        );
        if (r < 0i32) {
            // Set as dummy function before deleting
            *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
            {
                let mut tmp_2: Ptr = func;
                super::dynamic::release_function(func);
                as_memory::release(tmp_2);
            }
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_DECLARATION,
                c_text(c"RegisterGlobalFunction"),
                declaration,
                null_mut::<u8>(),
            );
        }
        // TODO: namespace: What if the declaration defined an explicit namespace?
        *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() =
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>();
        // Check name conflicts
        r = super::as_builder::as_c_builder_check_name_conflict(
            bld,
            super::as_string::address(func.add(AS_C_SCRIPT_FUNCTION_NAME)),
            null_mut::<u8>(),
            null_mut::<u8>(),
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
        );
        if (r < 0i32) {
            // Set as dummy function before deleting
            *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
            {
                let mut tmp_3: Ptr = func;
                super::dynamic::release_function(func);
                as_memory::release(tmp_3);
            }
            return self::as_c_script_engine_config_error(
                this,
                AS_NAME_TAKEN,
                c_text(c"RegisterGlobalFunction"),
                declaration,
                null_mut::<u8>(),
            );
        }
        // Make sure the function is not identical to a previously registered function
        let mut n: u32 = 0u32;
        let mut idxs: Ptr = super::symbols::indexes(
            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
            *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>(),
            func.add(AS_C_SCRIPT_FUNCTION_NAME),
        );
        {
            n = (0i32 as u32);
            while (n < array::get_length(idxs)) {
                {
                    let mut f: Ptr = super::symbols::get(
                        this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
                        *array::Array::<u32>::at(idxs, n).cast::<u32>(),
                    );
                    if super::as_scriptfunction::as_c_script_function_is_signature_except_name_and_return_type_equal(
                        f, func,
                    ) {
                        *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
                        {
                            let mut tmp_4: Ptr = func;
                            super::dynamic::release_function(func);
                            as_memory::release(tmp_4);
                        }
                        return self::as_c_script_engine_config_error(
                            this,
                            AS_ALREADY_REGISTERED,
                            c_text(c"RegisterGlobalFunction"),
                            declaration,
                            null_mut::<u8>(),
                        );
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
            self::as_c_script_engine_get_next_script_function_id(this);
        self::as_c_script_engine_add_script_function(this, func);
        array::Array::<Ptr>::push_last(
            (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>())
                .add(AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS),
            (&raw mut func).cast::<u8>(),
        );
        *func.add(AS_C_SCRIPT_FUNCTION_ACCESS_MASK).cast::<u32>() = *this
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK)
            .cast::<u32>();
        super::symbols::put::<280, 72>(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS), func);
        // If parameter type from other groups are used, add references
        super::as_configgroup::as_c_config_group_add_references_for_func(
            *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>(),
            this,
            func,
        );
        // Return the function id as success
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>()
    }
}

// asCScriptEngine::GetGlobalFunctionCount

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine22GetGlobalFunctionCountEv")]
unsafe extern "C" fn as_c_script_engine_get_global_function_count(this: Ptr) -> u32 {
    unsafe {
        // Don't count the builtin delegate factory
        (super::symbols::size(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS)))
            .wrapping_sub(1i32 as u32)
    }
}

// asCScriptEngine::GetGlobalFunctionByIndex

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine24GetGlobalFunctionByIndexEj")]
unsafe extern "C" fn as_c_script_engine_get_global_function_by_index(
    this: Ptr,
    mut index: u32,
) -> Ptr {
    unsafe {
        // Don't count the builtin delegate factory
        index = index.wrapping_add(1u32);
        if (index >= super::symbols::size(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS))) {
            return null_mut::<u8>();
        }
        super::symbols::get(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS), index)
    }
}

// asCScriptEngine::GetGlobalFunctionByDecl

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine23GetGlobalFunctionByDeclEPKc")]
unsafe extern "C" fn as_c_script_engine_get_global_function_by_decl(
    this: Ptr,
    mut decl: Ptr,
) -> Ptr {
    unsafe {
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        // Don't write parser errors to the message callback
        *bld.add(AS_C_BUILDER_SILENT).cast::<bool>() = true;
        let mut func_storage =
            std::pin::pin!(Storage::<344>::new(Some(super::dynamic::release_function)));
        let func = func_storage.create(|dst| {
            ffi::init_as_c_script_function(dst, this, null_mut::<u8>(), AS_FUNC_DUMMY);
        });
        let mut r: i32 = super::as_builder::as_c_builder_parse_function_declaration(
            bld,
            null_mut::<u8>(),
            decl,
            func,
            false,
            null_mut::<u8>(),
            null_mut::<u8>(),
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            NULL,
            NULL,
        );
        if (r < 0i32) {
            return null_mut::<u8>();
        }
        let mut ns: Ptr = *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>();
        // Search script functions for matching interface
        while (!ns.is_null()) {
            let mut f: Ptr = null_mut::<u8>();
            let mut idxs: Ptr = super::symbols::indexes(
                this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
                ns,
                func.add(AS_C_SCRIPT_FUNCTION_NAME),
            );
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(idxs)) {
                    {
                        let mut func_ptr: Ptr = super::symbols::get(
                            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
                            *array::Array::<u32>::at(idxs, n).cast::<u32>(),
                        );
                        if (((*func_ptr.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>())
                            .is_null()
                            && super::as_datatype::as_c_data_type_equal(
                                func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                                func_ptr.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                            ))
                            && (array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))
                                == array::get_length(
                                    func_ptr.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                )))
                        {
                            let mut match_value: bool = true;
                            {
                                let mut p: u32 = (0i32 as u32);
                                'cycle_3: while (p < array::get_length(
                                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                )) {
                                    {
                                        if (super::as_datatype::as_c_data_type_different(
                                            array::Array::<array::DataType>::at(
                                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                p,
                                            ),
                                            array::Array::<array::DataType>::at(
                                                func_ptr.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                                p,
                                            ),
                                        )) {
                                            match_value = false;
                                            break 'cycle_3;
                                        }
                                    }
                                    p = p.wrapping_add(1u32);
                                }
                            }
                            if match_value {
                                if f.is_null() {
                                    f = func_ptr;
                                } else {
                                    return null_mut::<u8>();
                                }
                            }
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
            if (!f.is_null()) {
                return f;
            }
            // Recursively search parent namespaces
            ns = self::as_c_script_engine_get_parent_name_space(this, ns);
        }
        null_mut::<u8>()
    }
}

// asCScriptEngine::GetRegisteredType
#[unsafe(export_name = "_ZNK15asCScriptEngine17GetRegisteredTypeERK9asCStringP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_registered_type(
    this: Ptr,
    mut type_value: Ptr,
    mut ns: Ptr,
) -> Ptr {
    unsafe {
        let mut cursor: Ptr = null_mut::<u8>();
        if ({
            let mut tmp = std::pin::pin!(Storage::<32>::new(Some(super::map::Qualified::destroy)));
            super::map::Map::<super::map::Qualified, Ptr>::find(
                this.add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES),
                (&raw mut cursor).cast::<u8>(),
                tmp.create(|dst| {
                    super::map::Qualified::init_pair(dst, ns, type_value);
                }),
            )
        }) {
            return *cursor.add(AS_S_MAP_NODE_VALUE).cast::<Ptr>();
        }
        null_mut::<u8>()
    }
}

// asCScriptEngine::PrepareEngine
#[unsafe(export_name = "_ZN15asCScriptEngine13PrepareEngineEv")]
pub(crate) unsafe extern "C" fn as_c_script_engine_prepare_engine(this: Ptr) {
    unsafe {
        if (*this.add(AS_C_SCRIPT_ENGINE_IS_PREPARED).cast::<bool>()) {
            return;
        }
        if (*this.add(AS_C_SCRIPT_ENGINE_CONFIG_FAILED).cast::<bool>()) {
            return;
        }
        let mut n: u32 = 0u32;
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS))) {
                {
                    // Determine the host application interface
                    if (!(*(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        n,
                    ))
                    .cast::<Ptr>())
                    .is_null()
                        && (*((*(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE))
                        .cast::<i32>()
                            == AS_FUNC_SYSTEM))
                    {
                        if (((*((*((*(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF))
                        .cast::<Ptr>())
                        .add(AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV))
                        .cast::<u32>() as i32)
                            == (ICC_GENERIC_FUNC as i32))
                            || ((*((*((*(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                n,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF))
                            .cast::<Ptr>())
                            .add(AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV))
                            .cast::<u32>() as i32)
                                == (ICC_GENERIC_METHOD as i32)))
                        {
                            ffi::prepare_system_function_generic(
                                *(array::Array::<Ptr>::at(
                                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                    n,
                                ))
                                .cast::<Ptr>(),
                                *((*(array::Array::<Ptr>::at(
                                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF))
                                .cast::<Ptr>(),
                                this,
                            );
                        } else {
                            ffi::prepare_system_function(
                                *(array::Array::<Ptr>::at(
                                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                    n,
                                ))
                                .cast::<Ptr>(),
                                *((*(array::Array::<Ptr>::at(
                                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF))
                                .cast::<Ptr>(),
                                this,
                            );
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Validate object type registrations
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES))) {
                {
                    let mut type_value: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES),
                        n,
                    ))
                    .cast::<Ptr>();
                    if (!type_value.is_null()
                        && !((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                            & AS_OBJ_SCRIPT_OBJECT)
                            != 0u32))
                    {
                        let mut missing_behaviour: bool = false;
                        let mut info_msg: Ptr = null_mut::<u8>();
                        // Verify that GC types have all behaviours
                        if ((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_GC)
                            != 0u32)
                        {
                            if (((((((*type_value
                                .add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                                .cast::<i32>()
                                == 0i32)
                                || (*type_value
                                    .add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                                    .cast::<i32>()
                                    == 0i32))
                                || (*type_value
                                    .add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
                                    .cast::<i32>()
                                    == 0i32))
                                || (*type_value
                                    .add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
                                    .cast::<i32>()
                                    == 0i32))
                                || (*type_value
                                    .add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
                                    .cast::<i32>()
                                    == 0i32))
                                || (*type_value
                                    .add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
                                    .cast::<i32>()
                                    == 0i32))
                                || (*type_value
                                    .add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
                                    .cast::<i32>()
                                    == 0i32))
                            {
                                info_msg = c_text(c"A garbage collected type must have the addref, release, and all gc behaviours");
                                missing_behaviour = true;
                            }
                        } else {
                            if ((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                & AS_OBJ_SCOPED)
                                != 0u32)
                            {
                                if (*type_value
                                    .add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                                    .cast::<i32>()
                                    == 0i32)
                                {
                                    info_msg = c_text(
                                        c"A scoped reference type must have the release behaviour",
                                    );
                                    missing_behaviour = true;
                                }
                            } else {
                                if ((((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                    & AS_OBJ_REF)
                                    != 0u32)
                                    && !((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                        & AS_OBJ_NOHANDLE)
                                        != 0u32))
                                    && !((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                        & AS_OBJ_NOCOUNT)
                                        != 0u32))
                                {
                                    if ((*type_value
                                        .add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                                        .cast::<i32>()
                                        == 0i32)
                                        || (*type_value
                                            .add(AS_C_OBJECT_TYPE_BEH)
                                            .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                                            .cast::<i32>()
                                            == 0i32))
                                    {
                                        info_msg = c_text(c"A reference type must have the addref and release behaviours");
                                        missing_behaviour = true;
                                    }
                                } else {
                                    if (((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                        & AS_OBJ_VALUE)
                                        != 0u32)
                                        && !((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                            & AS_OBJ_POD)
                                            != 0u32))
                                    {
                                        if ((array::get_length(
                                            type_value
                                                .add(AS_C_OBJECT_TYPE_BEH)
                                                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                        ) == (0i32 as u32))
                                            || (*type_value
                                                .add(AS_C_OBJECT_TYPE_BEH)
                                                .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                                                .cast::<i32>()
                                                == 0i32))
                                        {
                                            info_msg = c_text(c"A non-pod value type must have at least one constructor and the destructor behaviours");
                                            missing_behaviour = true;
                                        }
                                    }
                                }
                            }
                        }
                        if missing_behaviour {
                            let mut str_value_storage =
                                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                            let str_value = str_value_storage.create(|dst| {
                                super::as_string::init(dst);
                            });
                            super::as_string::format_name(
                                str_value,
                                c_text(c"Type '%s' is missing behaviours"),
                                super::as_string::address(type_value.add(AS_C_TYPE_INFO_NAME)),
                            );
                            super::dispatch::c_script_engine_write_message(
                                this,
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_ERROR,
                                super::as_string::address(str_value),
                            );
                            super::dispatch::c_script_engine_write_message(
                                this,
                                c_text(c""),
                                0i32,
                                0i32,
                                AS_MSGTYPE_INFORMATION,
                                info_msg,
                            );
                            self::as_c_script_engine_config_error(
                                this,
                                AS_INVALID_CONFIGURATION,
                                null_mut::<u8>(),
                                null_mut::<u8>(),
                                null_mut::<u8>(),
                            );
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        *this.add(AS_C_SCRIPT_ENGINE_IS_PREPARED).cast::<bool>() = true;
    }
}

// asCScriptEngine::ConfigError
#[unsafe(export_name = "_ZN15asCScriptEngine11ConfigErrorEiPKcS1_S1_")]
pub(crate) unsafe extern "C" fn as_c_script_engine_config_error(
    this: Ptr,
    mut err: i32,
    mut func_name: Ptr,
    mut arg1: Ptr,
    mut arg2: Ptr,
) -> i32 {
    unsafe {
        *this.add(AS_C_SCRIPT_ENGINE_CONFIG_FAILED).cast::<bool>() = true;
        if (!func_name.is_null()) {
            let mut str_value_storage =
                std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let str_value = str_value_storage.create(|dst| {
                super::as_string::init(dst);
            });
            if (!arg1.is_null()) {
                if (!arg2.is_null()) {
                    super::as_string::format_three_names_number(
                        str_value,
                        c_text(c"Failed in call to function '%s' with '%s' and '%s' (Code: %d)"),
                        func_name,
                        arg1,
                        arg2,
                        err,
                    );
                } else {
                    super::as_string::format_names_number(
                        str_value,
                        c_text(c"Failed in call to function '%s' with '%s' (Code: %d)"),
                        func_name,
                        arg1,
                        err,
                    );
                }
            } else {
                super::as_string::format_name_number(
                    str_value,
                    c_text(c"Failed in call to function '%s' (Code: %d)"),
                    func_name,
                    err,
                );
            }
            super::dispatch::c_script_engine_write_message(
                this,
                c_text(c""),
                0i32,
                0i32,
                AS_MSGTYPE_ERROR,
                super::as_string::address(str_value),
            );
        }
        err
    }
}

// asCScriptEngine::RegisterDefaultArrayType

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine24RegisterDefaultArrayTypeEPKc")]
unsafe extern "C" fn as_c_script_engine_register_default_array_type(
    this: Ptr,
    mut type_value: Ptr,
) -> i32 {
    unsafe {
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut r: i32 = super::as_builder::as_c_builder_parse_data_type(
            bld,
            type_value,
            dt,
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            false,
        );
        if (r < 0i32) {
            return r;
        }
        if (super::as_datatype::info(dt).is_null()
            || !((super::dispatch::c_type_info_get_flags(super::as_datatype::info(dt))
                & AS_OBJ_TEMPLATE)
                != 0u32))
        {
            return AS_INVALID_TYPE;
        }
        *this
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE)
            .cast::<Ptr>() = super::as_typeinfo::cast_to_object_type(super::as_datatype::info(dt));
        super::dispatch::c_type_info_add_ref_internal(
            *this
                .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE)
                .cast::<Ptr>(),
        );
        0i32
    }
}

// asCScriptEngine::GetDefaultArrayTypeId

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine21GetDefaultArrayTypeIdEv")]
unsafe extern "C" fn as_c_script_engine_get_default_array_type_id(this: Ptr) -> i32 {
    unsafe {
        if (!(*this
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE)
            .cast::<Ptr>())
        .is_null())
        {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                return self::as_c_script_engine_get_type_id_from_data_type(
                    this,
                    tmp.create(|dst| {
                        super::as_datatype::named(
                            dst,
                            *this
                                .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE)
                                .cast::<Ptr>(),
                            false,
                        );
                    }),
                );
            }
        }
        AS_INVALID_TYPE
    }
}

// asCScriptEngine::RegisterStringFactory

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine21RegisterStringFactoryEPKcP16asIStringFactory")]
unsafe extern "C" fn as_c_script_engine_register_string_factory(
    this: Ptr,
    mut datatype: Ptr,
    mut factory: Ptr,
) -> i32 {
    unsafe {
        if factory.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterStringFactory"),
                datatype,
                null_mut::<u8>(),
            );
        }
        // Parse the data type
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut r: i32 = super::as_builder::as_c_builder_parse_data_type(
            bld,
            datatype,
            dt,
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            true,
        );
        if (r < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_TYPE,
                c_text(c"RegisterStringFactory"),
                datatype,
                null_mut::<u8>(),
            );
        }
        // Validate the type. It must not be reference or handle
        if (super::as_datatype::reference(dt) || super::as_datatype::object_handle(dt)) {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_TYPE,
                c_text(c"RegisterStringFactory"),
                datatype,
                null_mut::<u8>(),
            );
        }
        // All string literals will be treated as const
        super::as_datatype::as_c_data_type_make_read_only(dt, true);
        super::as_datatype::as_c_data_type_assign(this.add(AS_C_SCRIPT_ENGINE_STRING_TYPE), dt);
        *this.add(AS_C_SCRIPT_ENGINE_STRING_FACTORY).cast::<Ptr>() = factory;
        AS_SUCCESS
    }
}

// asCScriptEngine::GetStringFactoryReturnTypeId

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine28GetStringFactoryReturnTypeIdEPj")]
unsafe extern "C" fn as_c_script_engine_get_string_factory_return_type_id(
    this: Ptr,
    mut flags: Ptr,
) -> i32 {
    unsafe {
        if (*this.add(AS_C_SCRIPT_ENGINE_STRING_FACTORY).cast::<Ptr>()).is_null() {
            return AS_NO_FUNCTION;
        }
        if (!flags.is_null()) {
            *flags.cast::<u32>() = (0i32 as u32);
        }
        self::as_c_script_engine_get_type_id_from_data_type(
            this,
            this.add(AS_C_SCRIPT_ENGINE_STRING_TYPE),
        )
    }
}

// asCScriptEngine::GetModule

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine9GetModuleEPKcb")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_module_2(
    this: Ptr,
    mut name: Ptr,
    mut create: bool,
) -> Ptr {
    unsafe {
        // Accept null as well as zero-length string
        if name.is_null() {
            name = c_text(c"");
        }
        let mut ret_module: Ptr = null_mut::<u8>();
        super::as_thread::shared(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        if (!(*this.add(AS_C_SCRIPT_ENGINE_LAST_MODULE).cast::<Ptr>()).is_null()
            && super::as_string::eq_c(
                (*this.add(AS_C_SCRIPT_ENGINE_LAST_MODULE).cast::<Ptr>()).add(AS_C_MODULE_NAME),
                name,
            ))
        {
            ret_module = *this.add(AS_C_SCRIPT_ENGINE_LAST_MODULE).cast::<Ptr>();
        } else {
            // TODO: optimize: Improve linear search
            {
                let mut n: u32 = (0i32 as u32);
                'cycle_1: while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES)))
                {
                    {
                        if (!(*(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES),
                            n,
                        ))
                        .cast::<Ptr>())
                        .is_null()
                            && super::as_string::eq_c(
                                (*(array::Array::<Ptr>::at(
                                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_MODULE_NAME),
                                name,
                            ))
                        {
                            ret_module = *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES),
                                n,
                            ))
                            .cast::<Ptr>();
                            break 'cycle_1;
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
        }
        super::as_thread::release_read(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        if (!ret_module.is_null()) {
            super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
            *this.add(AS_C_SCRIPT_ENGINE_LAST_MODULE).cast::<Ptr>() = ret_module;
            super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
            return ret_module;
        }
        if create {
            ret_module = {
                let placement = as_memory::allocate(696u64);
                ffi::init_as_c_module(placement, name, this);
                placement
            };
            if ret_module.is_null() {
                // Out of memory
                return null_mut::<u8>();
            }
            super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
            array::Array::<Ptr>::push_last(
                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_MODULES),
                (&raw mut ret_module).cast::<u8>(),
            );
            *this.add(AS_C_SCRIPT_ENGINE_LAST_MODULE).cast::<Ptr>() = ret_module;
            super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        }
        ret_module
    }
}

// asCScriptEngine::GetModuleFromFuncId
#[unsafe(export_name = "_ZN15asCScriptEngine19GetModuleFromFuncIdEi")]
unsafe extern "C" fn as_c_script_engine_get_module_from_func_id(this: Ptr, mut id: i32) -> Ptr {
    unsafe {
        if (id < 0i32) {
            return null_mut::<u8>();
        }
        if (id >= (array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS)) as i32)) {
            return null_mut::<u8>();
        }
        let mut func: Ptr =
            *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS), (id as u32)))
                .cast::<Ptr>();
        if func.is_null() {
            return null_mut::<u8>();
        }
        *func.add(AS_C_SCRIPT_FUNCTION_MODULE).cast::<Ptr>()
    }
}

// asCScriptEngine::RequestBuild

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine12RequestBuildEv")]
pub(crate) unsafe extern "C" fn as_c_script_engine_request_build(this: Ptr) -> i32 {
    unsafe {
        super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        if (*this.add(AS_C_SCRIPT_ENGINE_IS_BUILDING).cast::<bool>()) {
            super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
            return AS_BUILD_IN_PROGRESS;
        }
        *this.add(AS_C_SCRIPT_ENGINE_IS_BUILDING).cast::<bool>() = true;
        super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        0i32
    }
}

// asCScriptEngine::BuildCompleted

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine14BuildCompletedEv")]
pub(crate) unsafe extern "C" fn as_c_script_engine_build_completed(this: Ptr) {
    unsafe {
        // Always free up pooled memory after a completed build
        super::as_memory::free_unused(this.add(AS_C_SCRIPT_ENGINE_MEMORY_MGR));
        *this.add(AS_C_SCRIPT_ENGINE_IS_BUILDING).cast::<bool>() = false;
    }
}

// asCScriptEngine::RemoveTemplateInstanceType
#[unsafe(export_name = "_ZN15asCScriptEngine26RemoveTemplateInstanceTypeEP13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_script_engine_remove_template_instance_type(
    this: Ptr,
    mut t: Ptr,
) {
    unsafe {
        // If there is a module that still owns the generated type, then don't remove it
        if (!(*t.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>()).is_null()) {
            return;
        }
        // Don't remove it if there are external refernces
        if (super::as_atomic::get(t.add(AS_C_TYPE_INFO_EXTERNAL_REF_COUNT)) != 0u32) {
            return;
        }
        // Only remove the template instance type if no config group is using it
        if (array::Array::<Ptr>::exists(
            this.add(AS_C_SCRIPT_ENGINE_DEFAULT_GROUP)
                .add(AS_C_CONFIG_GROUP_GENERATED_TEMPLATE_INSTANCES),
            (&raw mut t).cast::<u8>(),
        )) {
            return;
        }
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS))) {
                {
                    if (array::Array::<Ptr>::exists(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS), n))
                            .cast::<Ptr>())
                        .add(AS_C_CONFIG_GROUP_GENERATED_TEMPLATE_INSTANCES),
                        (&raw mut t).cast::<u8>(),
                    )) {
                        return;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        super::dispatch::c_object_type_destroy_internal(t);
        array::Array::<Ptr>::remove_value(
            this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
            (&raw mut t).cast::<u8>(),
        );
        array::Array::<Ptr>::remove_value(
            this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
            (&raw mut t).cast::<u8>(),
        );
        super::dispatch::c_type_info_release_internal(t);
    }
}

// asCScriptEngine::GetTemplateInstanceType

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine23GetTemplateInstanceTypeEP13asCObjectTypeR8asCArrayI11asCDataTypeEP9asCModule")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_template_instance_type(
    this: Ptr,
    mut template_type: Ptr,
    mut sub_types: Ptr,
    mut requesting_module: Ptr,
) -> Ptr {
    unsafe {
        let mut n: u32 = 0u32;
        // Is there any template instance type or template specialization already with this subtype?
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES))) {
                {
                    let mut type_value: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                        n,
                    ))
                    .cast::<Ptr>();
                    if ((!type_value.is_null()
                        && super::as_string::eq(
                            type_value.add(AS_C_TYPE_INFO_NAME),
                            template_type.add(AS_C_TYPE_INFO_NAME),
                        ))
                        && array::Array::<array::DataType>::equal(
                            type_value.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                            sub_types,
                        ))
                    {
                        // If the template instance is generated, then the module should hold a reference
                        // to it so the config group can determine see that the template type is in use.
                        // Template specializations will be treated as normal types
                        if (!requesting_module.is_null()
                            && array::Array::<Ptr>::exists(
                                this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                                (&raw mut type_value).cast::<u8>(),
                            ))
                        {
                            if (*type_value.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>()).is_null() {
                                // Set the ownership of this template type
                                // It may be without ownership if it was previously created from application with for example GetTypeInfoByDecl
                                *type_value.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() =
                                    requesting_module;
                            }
                            if (!(array::Array::<Ptr>::exists(
                                requesting_module.add(AS_C_MODULE_TEMPLATE_INSTANCES),
                                (&raw mut type_value).cast::<u8>(),
                            ))) {
                                array::Array::<Ptr>::push_last(
                                    requesting_module.add(AS_C_MODULE_TEMPLATE_INSTANCES),
                                    (&raw mut type_value).cast::<u8>(),
                                );
                                super::dispatch::c_type_info_add_ref_internal(type_value);
                            }
                        }
                        return *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                            n,
                        ))
                        .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Make sure this template supports the subtype
        {
            n = (0i32 as u32);
            while (n < array::get_length(sub_types)) {
                {
                    if (!(*template_type
                        .add(AS_C_OBJECT_TYPE_ACCEPT_VALUE_SUB_TYPE)
                        .cast::<bool>())
                        && (super::as_datatype::as_c_data_type_is_primitive(array::Array::<
                            array::DataType,
                        >::at(
                            sub_types, n
                        )) || ((*((super::as_datatype::info(
                            array::Array::<array::DataType>::at(sub_types, n),
                        ))
                        .add(AS_C_TYPE_INFO_FLAGS))
                        .cast::<u32>()
                            & AS_OBJ_VALUE)
                            != 0u32)))
                    {
                        return null_mut::<u8>();
                    }
                    if (!(*template_type
                        .add(AS_C_OBJECT_TYPE_ACCEPT_REF_SUB_TYPE)
                        .cast::<bool>())
                        && (super::as_datatype::as_c_data_type_is_object(array::Array::<
                            array::DataType,
                        >::at(
                            sub_types, n
                        )) && ((*((super::as_datatype::info(
                            array::Array::<array::DataType>::at(sub_types, n),
                        ))
                        .add(AS_C_TYPE_INFO_FLAGS))
                        .cast::<u32>()
                            & AS_OBJ_REF)
                            != 0u32)))
                    {
                        return null_mut::<u8>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Create a new template instance type based on the templateType
        let mut ot: Ptr = {
            let placement = as_memory::allocate(488u64);
            ffi::init_as_c_object_type(placement, this);
            placement
        };
        if ot.is_null() {
            // Out of memory
            return null_mut::<u8>();
        }
        array::Array::<array::DataType>::assign(
            ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
            sub_types,
        );
        *ot.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() =
            *template_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>();
        *ot.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() =
            *template_type.add(AS_C_TYPE_INFO_SIZE).cast::<i32>();
        super::as_string::assign_copy(
            ot.add(AS_C_TYPE_INFO_NAME),
            template_type.add(AS_C_TYPE_INFO_NAME),
        );
        *ot.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() =
            *template_type.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>();
        // If the template is being requested from a module, then the module should hold a reference to the type
        if (!requesting_module.is_null()) {
            // Set the ownership of this template type
            *ot.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() = requesting_module;
            array::Array::<Ptr>::push_last(
                requesting_module.add(AS_C_MODULE_TEMPLATE_INSTANCES),
                (&raw mut ot).cast::<u8>(),
            );
            super::dispatch::c_type_info_add_ref_internal(ot);
        } else {
            // If the template type is not requested directly from a module, then set the ownership
            // of it to the same module as one of the subtypes. If none of the subtypes are owned by]
            // any module, the template instance will be without ownership and can be removed from the
            // engine at any time (unless the application holds an external reference).
            {
                n = (0i32 as u32);
                'cycle_3: while (n < array::get_length(sub_types)) {
                    {
                        if (!(super::as_datatype::info(array::Array::<array::DataType>::at(
                            sub_types, n,
                        )))
                        .is_null())
                        {
                            *ot.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() =
                                *((super::as_datatype::info(array::Array::<array::DataType>::at(
                                    sub_types, n,
                                )))
                                .add(AS_C_TYPE_INFO_MODULE))
                                .cast::<Ptr>();
                            if (!(*ot.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>()).is_null()) {
                                array::Array::<Ptr>::push_last(
                                    (*ot.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>())
                                        .add(AS_C_MODULE_TEMPLATE_INSTANCES),
                                    (&raw mut ot).cast::<u8>(),
                                );
                                super::dispatch::c_type_info_add_ref_internal(ot);
                                break 'cycle_3;
                            }
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
        }
        // Before filling in the methods, call the template instance callback behaviour to validate the type
        if (*template_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
            .cast::<i32>()
            != 0i32)
        {
            // If the validation is deferred then the validation will be done later,
            // so it is necessary to continue the preparation of the template instance type
            if (!(*this
                .add(AS_C_SCRIPT_ENGINE_DEFER_VALIDATION_OF_TEMPLATE_TYPES)
                .cast::<bool>()))
            {
                let mut callback: Ptr = *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*template_type
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>();
                let mut dont_garbage_collect: bool = false;
                if (!(self::as_c_script_engine_call_global_function_ret_bool(
                    this,
                    ot,
                    (&raw mut dont_garbage_collect).cast::<u8>(),
                    *callback
                        .add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF)
                        .cast::<Ptr>(),
                    callback,
                ))) {
                    // The type cannot be instantiated
                    array::Array::<array::DataType>::set_length(
                        ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                        (0i32 as u32),
                    );
                    if (!(*ot.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>()).is_null()) {
                        array::Array::<Ptr>::remove_value(
                            (*ot.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>())
                                .add(AS_C_MODULE_TEMPLATE_INSTANCES),
                            (&raw mut ot).cast::<u8>(),
                        );
                        super::dispatch::c_type_info_release_internal(ot);
                    }
                    super::dispatch::c_type_info_release_internal(ot);
                    return null_mut::<u8>();
                }
                // If the callback said this template instance won't be garbage collected then remove the flag
                if dont_garbage_collect {
                    {
                        let place = ot.add(AS_C_TYPE_INFO_FLAGS);
                        *place.cast::<u32>() =
                            (*place.cast::<u32>() & (!(AS_OBJ_GC as i32) as u32));
                    };
                }
            }
            *ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
                .cast::<i32>() = *template_type
                .add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
                .cast::<i32>();
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_TEMPLATE_CALLBACK)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        array::Array::<i32>::assign(
            ot.add(AS_C_OBJECT_TYPE_METHODS),
            template_type.add(AS_C_OBJECT_TYPE_METHODS),
        );
        {
            n = (0i32 as u32);
            while (n < array::get_length(ot.add(AS_C_OBJECT_TYPE_METHODS))) {
                {
                    super::as_scriptfunction::as_c_script_function_add_ref_internal(
                        *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (*(array::Array::<i32>::at(ot.add(AS_C_OBJECT_TYPE_METHODS), n))
                                .cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>(),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
        if ((*template_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_REF) != 0u32) {
            // Store the real factory in the constructor. This is used by the CreateScriptObject function.
            // Otherwise it wouldn't be necessary to store the real factory ids.
            *ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                .cast::<i32>() = *template_type
                .add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
                .cast::<i32>();
            array::Array::<i32>::assign(
                ot.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                template_type
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
            );
        } else {
            *ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                .cast::<i32>() = *template_type
                .add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                .cast::<i32>();
            array::Array::<i32>::assign(
                ot.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                template_type
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
            );
        }
        {
            n = (0i32 as u32);
            while (n < array::get_length(
                ot.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
            )) {
                {
                    super::as_scriptfunction::as_c_script_function_add_ref_internal(
                        *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                            (*(array::Array::<i32>::at(
                                ot.add(AS_C_OBJECT_TYPE_BEH)
                                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                n,
                            ))
                            .cast::<i32>() as u32),
                        ))
                        .cast::<Ptr>(),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Before proceeding with the generation of the template functions for the template instance it is necessary
        // to include the new template instance type in the list of known types, otherwise it is possible that we get
        // a infinite recursive loop as the template instance type is requested again during the generation of the
        // template functions.
        array::Array::<Ptr>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
            (&raw mut ot).cast::<u8>(),
        );
        // Store the template instance types that have been created automatically by the engine from a template type
        // The object types in templateInstanceTypes that are not also in generatedTemplateTypes are registered template specializations
        array::Array::<Ptr>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
            (&raw mut ot).cast::<u8>(),
        );
        // Any child funcdefs must be copied to the template instance (with adjustments in case of template subtypes)
        // This must be done before resolving other methods, to make sure the other methods that may refer to the
        // templated funcdef will resolve to the new funcdef
        {
            n = (0i32 as u32);
            while (n < array::get_length(template_type.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS))) {
                {
                    let mut funcdef: Ptr = self::as_c_script_engine_generate_new_template_funcdef(
                        this,
                        template_type,
                        ot,
                        *(array::Array::<Ptr>::at(
                            template_type.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                            n,
                        ))
                        .cast::<Ptr>(),
                    );
                    *funcdef.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>() = ot;
                    array::Array::<Ptr>::push_last(
                        ot.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                        (&raw mut funcdef).cast::<u8>(),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
        // As the new template type is instantiated the engine should
        // generate new functions to substitute the ones with the template subtype.
        {
            n = (0i32 as u32);
            while (n < array::get_length(
                ot.add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
            )) {
                {
                    let mut func_id: i32 = *(array::Array::<i32>::at(
                        ot.add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                        n,
                    ))
                    .cast::<i32>();
                    let mut func: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (func_id as u32),
                    ))
                    .cast::<Ptr>();
                    if (self::as_c_script_engine_generate_new_template_function(
                        this,
                        template_type,
                        ot,
                        func,
                        (&raw mut func).cast::<u8>(),
                    )) {
                        // Release the old function, the new one already has its ref count set to 1
                        super::as_scriptfunction::as_c_script_function_release_internal(
                            *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                (func_id as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                        *(array::Array::<i32>::at(
                            ot.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                            n,
                        ))
                        .cast::<i32>() = *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                        if (*ot
                            .add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                            .cast::<i32>()
                            == func_id)
                        {
                            *ot.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                                .cast::<i32>() = *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        *ot.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
            .cast::<i32>() = 0i32;
        if ((*template_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_REF) != 0u32) {
            // Generate factory stubs for each of the factories
            {
                n = (0i32 as u32);
                while (n < array::get_length(
                    ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                )) {
                    {
                        let mut func_2: Ptr =
                            self::as_c_script_engine_generate_template_factory_stub(
                                this,
                                template_type,
                                ot,
                                *(array::Array::<i32>::at(
                                    ot.add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                    n,
                                ))
                                .cast::<i32>(),
                            );
                        array::Array::<i32>::push_last(
                            ot.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_FACTORIES),
                            func_2.add(AS_C_SCRIPT_FUNCTION_ID),
                        );
                        // Set the default factory as well
                        if (*(array::Array::<i32>::at(
                            ot.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                            n,
                        ))
                        .cast::<i32>()
                            == *ot
                                .add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                                .cast::<i32>())
                        {
                            *ot.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_FACTORY)
                                .cast::<i32>() = *func_2.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
        } else {
            // Generate factory stubs for each of the constructors
            {
                n = (0i32 as u32);
                while (n < array::get_length(
                    ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                )) {
                    {
                        let mut func_3: Ptr =
                            self::as_c_script_engine_generate_template_factory_stub(
                                this,
                                template_type,
                                ot,
                                *(array::Array::<i32>::at(
                                    ot.add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                    n,
                                ))
                                .cast::<i32>(),
                            );
                        if (*(array::Array::<i32>::at(
                            ot.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                            n,
                        ))
                        .cast::<i32>()
                            == *ot
                                .add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                                .cast::<i32>())
                        {
                            *ot.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                                .cast::<i32>() = *func_3.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                        }
                        // Release previous constructor
                        super::as_scriptfunction::as_c_script_function_release_internal(
                            *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                (*(array::Array::<i32>::at(
                                    ot.add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                                    n,
                                ))
                                .cast::<i32>() as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                        *(array::Array::<i32>::at(
                            ot.add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS),
                            n,
                        ))
                        .cast::<i32>() = *func_3.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                    }
                    n = n.wrapping_add(1u32);
                }
            }
        }
        // Generate stub for the list factory as well
        if (*template_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY)
            .cast::<i32>()
            != 0i32)
        {
            let mut func_4: Ptr = self::as_c_script_engine_generate_template_factory_stub(
                this,
                template_type,
                ot,
                *template_type
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY)
                    .cast::<i32>(),
            );
            // Rename the function to easily identify it in LoadByteCode
            super::as_string::assign_c(func_4.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c"$list"));
            *ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY)
                .cast::<i32>() = *func_4.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
        }
        *ot.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
            .cast::<i32>() = *template_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
            .cast::<i32>();
        if (!(*(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .is_null())
        {
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *ot.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
            .cast::<i32>() = *template_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
            .cast::<i32>();
        if (!(*(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .is_null())
        {
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *ot.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
            .cast::<i32>() = *template_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
            .cast::<i32>();
        if (!(*(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .is_null())
        {
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *ot.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_COPY)
            .cast::<i32>() = *template_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_COPY)
            .cast::<i32>();
        if (!(*(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_COPY)
                .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .is_null())
        {
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_COPY)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *ot.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
            .cast::<i32>() = *template_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
            .cast::<i32>();
        if (!(*(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
                .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .is_null())
        {
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_GET_REF_COUNT)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *ot.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
            .cast::<i32>() = *template_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
            .cast::<i32>();
        if (!(*(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
                .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .is_null())
        {
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_SET_FLAG)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *ot.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
            .cast::<i32>() = *template_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
            .cast::<i32>();
        if (!(*(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
                .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .is_null())
        {
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_GET_FLAG)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *ot.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
            .cast::<i32>() = *template_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
            .cast::<i32>();
        if (!(*(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
                .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .is_null())
        {
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_ENUM_REFERENCES)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *ot.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
            .cast::<i32>() = *template_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
            .cast::<i32>();
        if (!(*(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
                .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .is_null())
        {
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GC_RELEASE_ALL_REFERENCES)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        *ot.add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
            .cast::<i32>() = *template_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
            .cast::<i32>();
        if (!(*(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
                .cast::<i32>() as u32),
        ))
        .cast::<Ptr>())
        .is_null())
        {
            super::as_scriptfunction::as_c_script_function_add_ref_internal(
                *(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (*ot.add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
                        .cast::<i32>() as u32),
                ))
                .cast::<Ptr>(),
            );
        }
        // As the new template type is instantiated, the engine should
        // generate new functions to substitute the ones with the template subtype.
        {
            n = (0i32 as u32);
            while (n < array::get_length(ot.add(AS_C_OBJECT_TYPE_METHODS))) {
                {
                    let mut func_id_2: i32 =
                        *(array::Array::<i32>::at(ot.add(AS_C_OBJECT_TYPE_METHODS), n))
                            .cast::<i32>();
                    let mut func_5: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (func_id_2 as u32),
                    ))
                    .cast::<Ptr>();
                    if (self::as_c_script_engine_generate_new_template_function(
                        this,
                        template_type,
                        ot,
                        func_5,
                        (&raw mut func_5).cast::<u8>(),
                    )) {
                        // Release the old function, the new one already has its ref count set to 1
                        super::as_scriptfunction::as_c_script_function_release_internal(
                            *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                (func_id_2 as u32),
                            ))
                            .cast::<Ptr>(),
                        );
                        *(array::Array::<i32>::at(ot.add(AS_C_OBJECT_TYPE_METHODS), n))
                            .cast::<i32>() = *func_5.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Increase ref counter for sub type if it is an object type
        {
            n = (0i32 as u32);
            while (n < array::get_length(ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES))) {
                {
                    if (!(super::as_datatype::info(array::Array::<array::DataType>::at(
                        ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                        n,
                    )))
                    .is_null())
                    {
                        super::dispatch::c_type_info_add_ref_internal(super::as_datatype::info(
                            array::Array::<array::DataType>::at(
                                ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                n,
                            ),
                        ));
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Copy the properties to the template instance
        {
            n = (0i32 as u32);
            while (n < array::get_length(template_type.add(AS_C_OBJECT_TYPE_PROPERTIES))) {
                {
                    let mut prop: Ptr = *(array::Array::<Ptr>::at(
                        template_type.add(AS_C_OBJECT_TYPE_PROPERTIES),
                        n,
                    ))
                    .cast::<Ptr>();
                    {
                        let mut tmp = std::pin::pin!(Storage::<8>::new(None));
                        array::Array::<Ptr>::push_last(
                            ot.add(AS_C_OBJECT_TYPE_PROPERTIES),
                            tmp.put({
                                let placement = as_memory::allocate(64u64);
                                super::records::copy_object_property(placement, prop);
                                placement
                            }),
                        );
                    }
                    if (!(super::as_datatype::info(prop.add(AS_C_OBJECT_PROPERTY_TYPE))).is_null())
                    {
                        super::dispatch::c_type_info_add_ref_internal(super::as_datatype::info(
                            prop.add(AS_C_OBJECT_PROPERTY_TYPE),
                        ));
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        ot
    }
}

// asCScriptEngine::GetWeakRefFlagOfScriptObject

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine28GetWeakRefFlagOfScriptObjectEPvPK11asITypeInfo")]
unsafe extern "C" fn as_c_script_engine_get_weak_ref_flag_of_script_object(
    this: Ptr,
    mut obj: Ptr,
    mut type_value: Ptr,
) -> Ptr {
    unsafe {
        // Make sure it is not a null pointer
        if (obj.is_null() || type_value.is_null()) {
            return null_mut::<u8>();
        }
        let mut obj_type: Ptr = type_value;
        let mut dest: Ptr = null_mut::<u8>();
        if (*obj_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
            .cast::<i32>()
            != 0i32)
        {
            // Call the getweakrefflag behaviour
            dest = ffi::as_c_script_engine_call_object_method_ret_ptr(
                this,
                obj,
                *obj_type
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_GET_WEAK_REF_FLAG)
                    .cast::<i32>(),
            );
        }
        dest
    }
}

// asCScriptEngine::DetermineTypeForTemplate

// internal
// orig is the parameter type that is to be replaced
// tmpl is the registered template. Used to find which subtype is being replaced
// ot is the new template instance that is being created. Used to find the target type
#[unsafe(export_name = "_ZN15asCScriptEngine24DetermineTypeForTemplateERK11asCDataTypeP13asCObjectTypeS4_")]
unsafe extern "C" fn as_c_script_engine_determine_type_for_template(
    output: Ptr,
    this: Ptr,
    mut orig: Ptr,
    mut tmpl: Ptr,
    mut ot: Ptr,
) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        if (!super::as_datatype::info(orig).is_null()
            && ((*super::as_datatype::info(orig)
                .add(AS_C_TYPE_INFO_FLAGS)
                .cast::<u32>()
                & AS_OBJ_TEMPLATE_SUBTYPE)
                != 0u32))
        {
            let mut found: bool = false;
            {
                let mut n: u32 = (0i32 as u32);
                'cycle_1: while (n < array::get_length(
                    tmpl.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                )) {
                    {
                        if (super::as_datatype::info(orig)
                            == super::as_datatype::info(array::Array::<array::DataType>::at(
                                tmpl.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                n,
                            )))
                        {
                            found = true;
                            super::as_datatype::as_c_data_type_assign(
                                dt,
                                array::Array::<array::DataType>::at(
                                    ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                    n,
                                ),
                            );
                            if (super::as_datatype::object_handle(orig)
                                && !(super::as_datatype::object_handle(array::Array::<
                                    array::DataType,
                                >::at(
                                    ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                    n,
                                ))))
                            {
                                super::as_datatype::as_c_data_type_make_handle(dt, true, true);

                                if super::as_datatype::as_c_data_type_is_handle_to_const(orig) {
                                    super::as_datatype::as_c_data_type_make_handle_to_const(
                                        dt, true,
                                    );
                                }
                                super::as_datatype::as_c_data_type_make_reference(
                                    dt,
                                    super::as_datatype::reference(orig),
                                );
                                super::as_datatype::as_c_data_type_make_read_only(
                                    dt,
                                    super::as_datatype::as_c_data_type_is_read_only(orig),
                                );
                            } else {
                                // The target type is a handle, then check if the application
                                // wants this handle to be to a const object. This is done by
                                // flagging the type with 'if_handle_then_const' in the declaration.
                                if (super::as_datatype::object_handle(dt)
                                    && super::as_datatype::if_const(orig))
                                {
                                    super::as_datatype::as_c_data_type_make_handle_to_const(
                                        dt, true,
                                    );
                                }
                                super::as_datatype::as_c_data_type_make_reference(
                                    dt,
                                    super::as_datatype::reference(orig),
                                );
                                super::as_datatype::as_c_data_type_make_read_only(
                                    dt,
                                    (super::as_datatype::as_c_data_type_is_read_only(
                                        array::Array::<array::DataType>::at(
                                            ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                            n,
                                        ),
                                    ) || super::as_datatype::as_c_data_type_is_read_only(orig)),
                                );
                            }
                            break 'cycle_1;
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }

            {
                found;
            };
        } else {
            if (super::as_datatype::info(orig) == tmpl) {
                if super::as_datatype::object_handle(orig) {
                    {
                        let mut tmp =
                            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                        super::as_datatype::as_c_data_type_assign(
                            dt,
                            tmp.create(|dst| {
                                super::as_datatype::object(dst, ot, false);
                            }),
                        );
                    }
                } else {
                    {
                        let mut tmp_2 =
                            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                        super::as_datatype::as_c_data_type_assign(
                            dt,
                            tmp_2.create(|dst| {
                                super::as_datatype::named(dst, ot, false);
                            }),
                        );
                    }
                }
                super::as_datatype::as_c_data_type_make_reference(
                    dt,
                    super::as_datatype::reference(orig),
                );
                super::as_datatype::as_c_data_type_make_read_only(
                    dt,
                    super::as_datatype::as_c_data_type_is_read_only(orig),
                );
            } else {
                if (!super::as_datatype::info(orig).is_null()
                    && ((*super::as_datatype::info(orig)
                        .add(AS_C_TYPE_INFO_FLAGS)
                        .cast::<u32>()
                        & AS_OBJ_TEMPLATE)
                        != 0u32))
                {
                    // The type is itself a template, so it is necessary to find the correct template instance type
                    let mut tmpl_sub_types_storage = std::pin::pin!(Storage::<32>::new(Some(
                        array::Array::<array::DataType>::destroy
                    )));
                    let tmpl_sub_types = tmpl_sub_types_storage.create(|dst| {
                        array::init(dst);
                    });
                    let mut orig_type: Ptr =
                        super::as_typeinfo::cast_to_object_type(super::as_datatype::info(orig));
                    let mut need_instance: bool = true;
                    // Find the matching replacements for the subtypes
                    {
                        let mut n_2: u32 = (0i32 as u32);
                        'cycle_2: while (n_2
                            < array::get_length(orig_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES)))
                        {
                            {
                                if (super::as_datatype::info(array::Array::<array::DataType>::at(
                                    orig_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                    n_2,
                                ))
                                .is_null()
                                    || !((*((super::as_datatype::info(array::Array::<
                                        array::DataType,
                                    >::at(
                                        orig_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                        n_2,
                                    )))
                                    .add(AS_C_TYPE_INFO_FLAGS))
                                    .cast::<u32>()
                                        & AS_OBJ_TEMPLATE_SUBTYPE)
                                        != 0u32))
                                {
                                    // The template is already an instance so we shouldn't attempt to create another instance
                                    need_instance = false;
                                    break 'cycle_2;
                                }
                                {
                                    let mut m: u32 = (0i32 as u32);
                                    while (m < array::get_length(
                                        tmpl.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                    )) {
                                        {
                                            if (super::as_datatype::info(array::Array::<
                                                array::DataType,
                                            >::at(
                                                orig_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                                n_2,
                                            )) == super::as_datatype::info(array::Array::<
                                                array::DataType,
                                            >::at(
                                                tmpl.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                                m,
                                            ))) {
                                                array::Array::<array::DataType>::push_last(
                                                    tmpl_sub_types,
                                                    array::Array::<array::DataType>::at(
                                                        ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                                        m,
                                                    ),
                                                );
                                            }
                                        }
                                        m = m.wrapping_add(1u32);
                                    }
                                }
                                if (array::get_length(tmpl_sub_types)
                                    != n_2.wrapping_add(1i32 as u32))
                                {
                                    super::as_datatype::init_from(output, orig);
                                    return output;
                                }
                            }
                            n_2 = n_2.wrapping_add(1u32);
                        }
                    }
                    let mut ntype: Ptr = orig_type;
                    if need_instance {
                        // Always find the original template type when creating a new template instance otherwise the
                        // generation will fail since it will attempt to create factory stubs when they already exists, etc
                        {
                            let mut n_3: u32 = (0i32 as u32);
                            'cycle_4: while (n_3
                                < array::get_length(
                                    this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES),
                                ))
                            {
                                {
                                    if (super::as_string::eq(
                                        (*(array::Array::<Ptr>::at(
                                            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES),
                                            n_3,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_TYPE_INFO_NAME),
                                        orig_type.add(AS_C_TYPE_INFO_NAME),
                                    )) {
                                        orig_type = *(array::Array::<Ptr>::at(
                                            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES),
                                            n_3,
                                        ))
                                        .cast::<Ptr>();
                                        break 'cycle_4;
                                    }
                                }
                                n_3 = n_3.wrapping_add(1u32);
                            }
                        }
                        ntype = self::as_c_script_engine_get_template_instance_type(
                            this,
                            orig_type,
                            tmpl_sub_types,
                            *ot.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>(),
                        );
                        if ntype.is_null() {
                            ntype = tmpl;
                        }
                    }
                    if super::as_datatype::object_handle(orig) {
                        {
                            let mut tmp_3 = std::pin::pin!(Storage::<24>::new(Some(
                                super::as_datatype::destroy
                            )));
                            super::as_datatype::as_c_data_type_assign(
                                dt,
                                tmp_3.create(|dst| {
                                    super::as_datatype::object(dst, ntype, false);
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
                                    super::as_datatype::named(dst, ntype, false);
                                }),
                            );
                        }
                    }
                    super::as_datatype::as_c_data_type_make_reference(
                        dt,
                        super::as_datatype::reference(orig),
                    );
                    super::as_datatype::as_c_data_type_make_read_only(
                        dt,
                        super::as_datatype::as_c_data_type_is_read_only(orig),
                    );
                } else {
                    if ((!super::as_datatype::info(orig).is_null()
                        && ((*super::as_datatype::info(orig)
                            .add(AS_C_TYPE_INFO_FLAGS)
                            .cast::<u32>()
                            & AS_OBJ_FUNCDEF)
                            != 0u32))
                        && (*((super::as_typeinfo::cast_to_funcdef_type(
                            super::as_datatype::info(orig),
                        ))
                        .add(AS_C_FUNCDEF_TYPE_PARENT_CLASS))
                        .cast::<Ptr>()
                            == tmpl))
                    {
                        // The type is a child funcdef. Find the corresponding child funcdef in the template instance
                        {
                            let mut n_4: u32 = (0i32 as u32);
                            while (n_4
                                < array::get_length(ot.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS)))
                            {
                                {
                                    if (super::as_string::eq(
                                        (*(array::Array::<Ptr>::at(
                                            ot.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                                            n_4,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_TYPE_INFO_NAME),
                                        super::as_datatype::info(orig).add(AS_C_TYPE_INFO_NAME),
                                    )) {
                                        super::as_datatype::as_c_data_type_assign(dt, orig);
                                        super::as_datatype::set_info(
                                            dt,
                                            *(array::Array::<Ptr>::at(
                                                ot.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                                                n_4,
                                            ))
                                            .cast::<Ptr>(),
                                        );
                                    }
                                }
                                n_4 = n_4.wrapping_add(1u32);
                            }
                        }
                    } else {
                        super::as_datatype::as_c_data_type_assign(dt, orig);
                    }
                }
            }
        }
        super::as_datatype::init_from(output, dt);
        output
    }
}

// asCScriptEngine::GenerateTemplateFactoryStub

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine27GenerateTemplateFactoryStubEP13asCObjectTypeS1_i")]
pub(crate) unsafe extern "C" fn as_c_script_engine_generate_template_factory_stub(
    this: Ptr,
    mut template_type: Ptr,
    mut ot: Ptr,
    mut factory_id: i32,
) -> Ptr {
    unsafe {
        let mut factory: Ptr = *(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (factory_id as u32),
        ))
        .cast::<Ptr>();
        // By first instantiating the function as a dummy and then changing it to be a script function
        // I avoid having it added to the garbage collector. As it is known that this object will stay
        // alive until the template instance is no longer used there is no need to have the GC check
        // this function all the time.
        let mut func: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(placement, this, null_mut::<u8>(), AS_FUNC_DUMMY);
            placement
        };
        if func.is_null() {
            // Out of memory
            return null_mut::<u8>();
        }
        *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_SCRIPT;
        super::as_scriptfunction::as_c_script_function_allocate_script_function_data(func);
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
            self::as_c_script_engine_get_next_script_function_id(this);
        self::as_c_script_engine_add_script_function(this, func);
        super::as_scriptfunction::set_trait::<128>(func, true);
        if ((*template_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_REF) != 0u32) {
            super::as_string::assign_c(func.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c"$fact"));
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                super::as_datatype::as_c_data_type_assign(
                    func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                    tmp.create(|dst| {
                        super::as_datatype::object(dst, ot, false);
                    }),
                );
            }
        } else {
            super::as_string::assign_c(func.add(AS_C_SCRIPT_FUNCTION_NAME), c_text(c"$beh0"));
            super::as_datatype::as_c_data_type_assign(
                func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                factory.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            );
            *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() = ot;
            super::dispatch::c_type_info_add_ref_internal(
                *func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
            );
        }
        // Skip the first parameter as this is the object type pointer that the stub will add
        array::Array::<array::DataType>::set_length(
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            (array::get_length(factory.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES)))
                .wrapping_sub(1i32 as u32),
        );
        array::Array::<array::Text>::set_length(
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
            (array::get_length(factory.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES)))
                .wrapping_sub(1i32 as u32),
        );
        array::Array::<u32>::set_length(
            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            (array::get_length(factory.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS)))
                .wrapping_sub(1i32 as u32),
        );
        array::Array::<Ptr>::set_length(
            func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
            (array::get_length(factory.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS)))
                .wrapping_sub(1i32 as u32),
        );
        {
            let mut p: u32 = (1i32 as u32);
            while (p < array::get_length(factory.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
                {
                    super::as_datatype::as_c_data_type_assign(
                        array::Array::<array::DataType>::at(
                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            p.wrapping_sub(1i32 as u32),
                        ),
                        array::Array::<array::DataType>::at(
                            factory.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            p,
                        ),
                    );
                    super::as_string::assign_copy(
                        array::Array::<array::Text>::at(
                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                            p.wrapping_sub(1i32 as u32),
                        ),
                        array::Array::<array::Text>::at(
                            factory.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
                            p,
                        ),
                    );
                    *(array::Array::<u32>::at(
                        func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                        p.wrapping_sub(1i32 as u32),
                    ))
                    .cast::<u32>() = *(array::Array::<u32>::at(
                        factory.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                        p,
                    ))
                    .cast::<u32>();
                    *(array::Array::<Ptr>::at(
                        func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                        p.wrapping_sub(1i32 as u32),
                    ))
                    .cast::<Ptr>() = (if !(*(array::Array::<Ptr>::at(
                        factory.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                        p,
                    ))
                    .cast::<Ptr>())
                    .is_null()
                    {
                        {
                            let placement = as_memory::allocate(24u64);
                            super::as_string::copy(
                                placement,
                                *(array::Array::<Ptr>::at(
                                    factory.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                    p,
                                ))
                                .cast::<Ptr>(),
                            );
                            placement
                        }
                    } else {
                        null_mut::<u8>()
                    });
                }
                p = p.wrapping_add(1u32);
            }
        }
        *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
            .add(SCRIPT_FUNCTION_DATA_OBJ_VARIABLES_ON_HEAP))
        .cast::<u32>() = (0i32 as u32);
        // Generate the bytecode for the factory stub
        let mut bc_length: u32 = (((forms::layout(AS_BC_OBJTYPE as usize).words)
            .wrapping_add(forms::layout(AS_BC_CALLSYS as usize).words))
        .wrapping_add(forms::layout(AS_BC_RET as usize).words)
            as u32);
        if (*this
            .add(AS_C_SCRIPT_ENGINE_EP)
            .add(INCLUDE_JIT_INSTRUCTIONS)
            .cast::<bool>())
        {
            bc_length =
                bc_length.wrapping_add(forms::layout(AS_BC_JIT_ENTRY as usize).words as u32);
        }
        if ((*template_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_VALUE) != 0u32) {
            bc_length = bc_length.wrapping_add(forms::layout(AS_BC_SWAP_PTR as usize).words as u32);
        }
        array::Array::<u32>::set_length(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
            bc_length,
        );
        let mut bc: Ptr = array::address_of(
            (*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
                .add(SCRIPT_FUNCTION_DATA_BYTE_CODE),
        );
        if (*this
            .add(AS_C_SCRIPT_ENGINE_EP)
            .add(INCLUDE_JIT_INSTRUCTIONS)
            .cast::<bool>())
        {
            *bc.cast::<u8>() = (AS_BC_JIT_ENTRY as u8);
            bc.add(4).cast::<u64>().write_unaligned(0);
            bc = bc.wrapping_offset((forms::layout(AS_BC_JIT_ENTRY as usize).words as isize) * 4);
        }
        *bc.cast::<u8>() = (AS_BC_OBJTYPE as u8);
        // AngelScript bytecode starts operands one 32-bit word after
        // the opcode. A pointer there need not be 64-bit aligned.
        bc.add(4).cast::<u64>().write_unaligned(ot as u64);
        bc = bc.wrapping_offset((forms::layout(AS_BC_OBJTYPE as usize).words as isize) * 4);
        if ((*template_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_VALUE) != 0u32) {
            // Swap the object pointer with the object type
            *bc.cast::<u8>() = (AS_BC_SWAP_PTR as u8);
            bc = bc.wrapping_offset((forms::layout(AS_BC_SWAP_PTR as usize).words as isize) * 4);
        }
        *bc.cast::<u8>() = (AS_BC_CALLSYS as u8);
        *(bc.wrapping_offset((1i32 as isize) * 4)).cast::<u32>() = (factory_id as u32);
        bc = bc.wrapping_offset((forms::layout(AS_BC_CALLSYS as usize).words as isize) * 4);
        *bc.cast::<u8>() = (AS_BC_RET as u8);
        *(bc.wrapping_offset((1i32 as isize) * 2)).cast::<u16>() =
            (((super::as_scriptfunction::as_c_script_function_get_space_needed_for_arguments(func)
                as u16) as i32)
                .wrapping_add(
                    (if !(*func.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>()).is_null() {
                        2i32
                    } else {
                        0i32
                    }),
                ) as u16);
        super::as_scriptfunction::as_c_script_function_add_references(func);
        *((*func.add(AS_C_SCRIPT_FUNCTION_SCRIPT_DATA).cast::<Ptr>())
            .add(SCRIPT_FUNCTION_DATA_STACK_NEEDED))
        .cast::<i32>() = 2i32;
        // Tell the virtual machine not to clean up the object on exception
        *func
            .add(AS_C_SCRIPT_FUNCTION_DONT_CLEAN_UP_ON_EXCEPTION)
            .cast::<bool>() = true;
        super::as_scriptfunction::as_c_script_function_jit_compile(func);
        // Need to translate the list pattern too so the VM and compiler will know the correct type of the members
        if (!(*factory.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>()).is_null()) {
            let mut n: Ptr = *factory.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>();
            let mut last: Ptr = null_mut::<u8>();
            while (!n.is_null()) {
                let mut new_node: Ptr = super::dispatch::s_list_pattern_node_duplicate(n);
                if ((*new_node.add(AS_S_LIST_PATTERN_NODE_TYPE).cast::<u32>() as i32)
                    == (AS_LPT_TYPE as i32))
                {
                    let mut type_node: Ptr = new_node;
                    {
                        let mut tmp_2 =
                            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                        super::as_datatype::as_c_data_type_assign(
                            type_node.add(AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE),
                            tmp_2.create(|dst| {
                                self::as_c_script_engine_determine_type_for_template(
                                    dst,
                                    this,
                                    type_node.add(AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE),
                                    template_type,
                                    ot,
                                );
                            }),
                        );
                    }
                }
                if (!last.is_null()) {
                    *last.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>() = new_node;
                } else {
                    *func.add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN).cast::<Ptr>() = new_node;
                }
                last = new_node;
                n = *n.add(AS_S_LIST_PATTERN_NODE_NEXT).cast::<Ptr>();
            }
        }
        func
    }
}

// asCScriptEngine::RequireTypeReplacement
#[unsafe(export_name = "_ZN15asCScriptEngine22RequireTypeReplacementER11asCDataTypeP13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_script_engine_require_type_replacement(
    this: Ptr,
    mut type_value: Ptr,
    mut template_type: Ptr,
) -> bool {
    unsafe {
        if (super::as_datatype::info(type_value) == template_type) {
            return true;
        }
        if (!super::as_datatype::info(type_value).is_null()
            && ((*super::as_datatype::info(type_value)
                .add(AS_C_TYPE_INFO_FLAGS)
                .cast::<u32>()
                & AS_OBJ_TEMPLATE_SUBTYPE)
                != 0u32))
        {
            return true;
        }
        if (!super::as_datatype::info(type_value).is_null()
            && ((*super::as_datatype::info(type_value)
                .add(AS_C_TYPE_INFO_FLAGS)
                .cast::<u32>()
                & AS_OBJ_TEMPLATE)
                != 0u32))
        {
            let mut ot: Ptr =
                super::as_typeinfo::cast_to_object_type(super::as_datatype::info(type_value));
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES))) {
                    {
                        if (!(super::as_datatype::info(array::Array::<array::DataType>::at(
                            ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                            n,
                        )))
                        .is_null()
                            && ((*((super::as_datatype::info(
                                array::Array::<array::DataType>::at(
                                    ot.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                                    n,
                                ),
                            ))
                            .add(AS_C_TYPE_INFO_FLAGS))
                            .cast::<u32>()
                                & AS_OBJ_TEMPLATE_SUBTYPE)
                                != 0u32))
                        {
                            return true;
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
        }
        if ((!super::as_datatype::info(type_value).is_null()
            && ((*super::as_datatype::info(type_value)
                .add(AS_C_TYPE_INFO_FLAGS)
                .cast::<u32>()
                & AS_OBJ_FUNCDEF)
                != 0u32))
            && (*((super::as_typeinfo::cast_to_funcdef_type(super::as_datatype::info(
                type_value,
            )))
            .add(AS_C_FUNCDEF_TYPE_PARENT_CLASS))
            .cast::<Ptr>()
                == template_type))
        {
            return true;
        }
        false
    }
}

// asCScriptEngine::GenerateNewTemplateFunction
#[unsafe(export_name = "_ZN15asCScriptEngine27GenerateNewTemplateFunctionEP13asCObjectTypeS1_P17asCScriptFunctionPS3_")]
pub(crate) unsafe extern "C" fn as_c_script_engine_generate_new_template_function(
    this: Ptr,
    mut template_type: Ptr,
    mut ot: Ptr,
    mut func: Ptr,
    mut new_func: Ptr,
) -> bool {
    unsafe {
        let mut need_new_func: bool = false;
        if (self::as_c_script_engine_require_type_replacement(
            this,
            func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            template_type,
        )) {
            need_new_func = true;
        } else {
            {
                let mut p: u32 = (0i32 as u32);
                'cycle_1: while (p < array::get_length(
                    func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                )) {
                    {
                        if (self::as_c_script_engine_require_type_replacement(
                            this,
                            array::Array::<array::DataType>::at(
                                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                p,
                            ),
                            template_type,
                        )) {
                            need_new_func = true;
                            break 'cycle_1;
                        }
                    }
                    p = p.wrapping_add(1u32);
                }
            }
        }
        if (!need_new_func) {
            return false;
        }
        let mut func2: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(
                placement,
                this,
                null_mut::<u8>(),
                *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>(),
            );
            placement
        };
        if func2.is_null() {
            // Out of memory
            return false;
        }
        super::as_string::assign_copy(
            func2.add(AS_C_SCRIPT_FUNCTION_NAME),
            func.add(AS_C_SCRIPT_FUNCTION_NAME),
        );
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                func2.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                tmp.create(|dst| {
                    self::as_c_script_engine_determine_type_for_template(
                        dst,
                        this,
                        func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                        template_type,
                        ot,
                    );
                }),
            );
        }
        array::Array::<array::DataType>::set_length(
            func2.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES)),
        );
        {
            let mut p_2: u32 = (0i32 as u32);
            while (p_2 < array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
                {
                    {
                        let mut tmp_2 =
                            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                        super::as_datatype::as_c_data_type_assign(
                            array::Array::<array::DataType>::at(
                                func2.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                p_2,
                            ),
                            tmp_2.create(|dst| {
                                self::as_c_script_engine_determine_type_for_template(
                                    dst,
                                    this,
                                    array::Array::<array::DataType>::at(
                                        func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        p_2,
                                    ),
                                    template_type,
                                    ot,
                                );
                            }),
                        );
                    }
                }
                p_2 = p_2.wrapping_add(1u32);
            }
        }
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
                        {
                            let mut tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            array::Array::<Ptr>::push_last(
                                func2.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                tmp_3.put({
                                    let placement = as_memory::allocate(24u64);
                                    super::as_string::copy(
                                        placement,
                                        *(array::Array::<Ptr>::at(
                                            func.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                            n,
                                        ))
                                        .cast::<Ptr>(),
                                    );
                                    placement
                                }),
                            );
                        }
                    } else {
                        {
                            let mut tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            array::Array::<Ptr>::push_last(
                                func2.add(AS_C_SCRIPT_FUNCTION_DEFAULT_ARGS),
                                tmp_4.put(null_mut::<u8>()),
                            );
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<array::Text>::assign(
            func2.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_NAMES),
        );
        array::Array::<u32>::assign(
            func2.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
        );
        super::as_scriptfunction::set_trait::<4>(
            func2,
            super::dispatch::c_script_function_is_read_only(func),
        );
        *func2.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>() = ot;
        super::dispatch::c_type_info_add_ref_internal(
            *func2.add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE).cast::<Ptr>(),
        );
        *func2.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>() =
            super::binding::register(*func.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>());
        // Adjust the clean up instructions
        if (((*((*func2.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>())
            .add(AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV))
        .cast::<u32>() as i32)
            == (ICC_GENERIC_FUNC as i32))
            || ((*((*func2.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>())
                .add(AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV))
            .cast::<u32>() as i32)
                == (ICC_GENERIC_METHOD as i32)))
        {
            ffi::prepare_system_function_generic(
                func2,
                *func2.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>(),
                this,
            );
        } else {
            ffi::prepare_system_function(
                func2,
                *func2.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>(),
                this,
            );
        }
        *func2.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
            self::as_c_script_engine_get_next_script_function_id(this);
        self::as_c_script_engine_add_script_function(this, func2);
        // Return the new function
        *new_func.cast::<Ptr>() = func2;
        true
    }
}

// asCScriptEngine::GenerateNewTemplateFuncdef
#[unsafe(export_name = "_ZN15asCScriptEngine26GenerateNewTemplateFuncdefEP13asCObjectTypeS1_P14asCFuncdefType")]
pub(crate) unsafe extern "C" fn as_c_script_engine_generate_new_template_funcdef(
    this: Ptr,
    mut template_type: Ptr,
    mut ot: Ptr,
    mut func: Ptr,
) -> Ptr {
    unsafe {
        let mut func2: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(
                placement,
                this,
                null_mut::<u8>(),
                *((*func.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>())
                    .add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE))
                .cast::<i32>(),
            );
            placement
        };
        if func2.is_null() {
            // Out of memory
            return null_mut::<u8>();
        }
        super::as_string::assign_copy(
            func2.add(AS_C_SCRIPT_FUNCTION_NAME),
            func.add(AS_C_TYPE_INFO_NAME),
        );
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                func2.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                tmp.create(|dst| {
                    self::as_c_script_engine_determine_type_for_template(
                        dst,
                        this,
                        (*func.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>())
                            .add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                        template_type,
                        ot,
                    );
                }),
            );
        }
        array::Array::<array::DataType>::set_length(
            func2.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            array::get_length(
                (*func.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>())
                    .add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            ),
        );
        {
            let mut p: u32 = (0i32 as u32);
            while (p < array::get_length(
                (*func.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>())
                    .add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            )) {
                {
                    {
                        let mut tmp_2 =
                            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                        super::as_datatype::as_c_data_type_assign(
                            array::Array::<array::DataType>::at(
                                func2.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                p,
                            ),
                            tmp_2.create(|dst| {
                                self::as_c_script_engine_determine_type_for_template(
                                    dst,
                                    this,
                                    array::Array::<array::DataType>::at(
                                        (*func.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>())
                                            .add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                                        p,
                                    ),
                                    template_type,
                                    ot,
                                );
                            }),
                        );
                    }
                }
                p = p.wrapping_add(1u32);
            }
        }
        array::Array::<u32>::assign(
            func2.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            (*func.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>())
                .add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
        );
        super::as_scriptfunction::set_trait::<4>(
            func2,
            super::dispatch::c_script_function_is_read_only(
                *func.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>(),
            ),
        );

        *func2.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
            self::as_c_script_engine_get_next_script_function_id(this);
        self::as_c_script_engine_add_script_function(this, func2);
        let mut fdt2: Ptr = {
            let placement = as_memory::allocate(136u64);
            ffi::init_as_c_funcdef_type(placement, this, func2);
            placement
        };
        array::Array::<Ptr>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
            (&raw mut fdt2).cast::<u8>(),
        );
        // Return the new function
        fdt2
    }
}

// asCScriptEngine::CallGlobalFunction
#[unsafe(export_name = "_ZNK15asCScriptEngine18CallGlobalFunctionEPvS0_P26asSSystemFunctionInterfaceP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_script_engine_call_global_function(
    this: Ptr,
    mut param1: Ptr,
    mut param2: Ptr,
    mut i: Ptr,
    mut s: Ptr,
) {
    unsafe {
        if ((*i
            .add(AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV)
            .cast::<u32>() as i32)
            == (ICC_CDECL as i32))
        {
            let mut f: Ptr = *i.add(AS_S_SYSTEM_FUNCTION_INTERFACE_FUNC).cast::<Ptr>();
            std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr, Ptr) -> ()>(f)(param1, param2);
        } else {
            if ((*i
                .add(AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV)
                .cast::<u32>() as i32)
                == (ICC_STDCALL as i32))
            {
                let mut f_2: Ptr = *i.add(AS_S_SYSTEM_FUNCTION_INTERFACE_FUNC).cast::<Ptr>();
                std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr, Ptr) -> ()>(f_2)(
                    param1, param2,
                );
            } else {
                // We must guarantee the order of the arguments which is why we copy them to this
                // array. Otherwise the compiler may put them anywhere it likes, or even keep them
                // in the registers which causes problem.
                let mut params_storage = std::pin::pin!(Storage::<16>::new(None));
                let params = params_storage.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(0).cast::<Ptr>() = param1;
                        *dst.add(8).cast::<Ptr>() = param2;
                    };
                });
                let mut gen_value_storage =
                    std::pin::pin!(Storage::<56>::new(Some(super::dynamic::release_generic)));
                let gen_value = gen_value_storage.create(|dst| {
                    ffi::init_as_c_generic(dst, this, s, null_mut::<u8>(), params);
                });
                let mut f_3: Ptr = *i.add(AS_S_SYSTEM_FUNCTION_INTERFACE_FUNC).cast::<Ptr>();
                std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr) -> ()>(f_3)(gen_value);
            }
        }
    }
}

// asCScriptEngine::CallGlobalFunctionRetBool
#[unsafe(export_name = "_ZNK15asCScriptEngine25CallGlobalFunctionRetBoolEPvS0_P26asSSystemFunctionInterfaceP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_script_engine_call_global_function_ret_bool(
    this: Ptr,
    mut param1: Ptr,
    mut param2: Ptr,
    mut i: Ptr,
    mut s: Ptr,
) -> bool {
    unsafe {
        if ((*i
            .add(AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV)
            .cast::<u32>() as i32)
            == (ICC_CDECL as i32))
        {
            let mut f: Ptr = *i.add(AS_S_SYSTEM_FUNCTION_INTERFACE_FUNC).cast::<Ptr>();
            std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr, Ptr) -> bool>(f)(param1, param2)
        } else {
            if ((*i
                .add(AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV)
                .cast::<u32>() as i32)
                == (ICC_STDCALL as i32))
            {
                let mut f_2: Ptr = *i.add(AS_S_SYSTEM_FUNCTION_INTERFACE_FUNC).cast::<Ptr>();
                std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr, Ptr) -> bool>(f_2)(
                    param1, param2,
                )
            } else {
                // We must guarantee the order of the arguments which is why we copy them to this
                // array. Otherwise the compiler may put them anywhere it likes, or even keep them
                // in the registers which causes problem.
                let mut params_storage = std::pin::pin!(Storage::<16>::new(None));
                let params = params_storage.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(0).cast::<Ptr>() = param1;
                        *dst.add(8).cast::<Ptr>() = param2;
                    };
                });
                let mut gen_value_storage =
                    std::pin::pin!(Storage::<56>::new(Some(super::dynamic::release_generic)));
                let gen_value = gen_value_storage.create(|dst| {
                    ffi::init_as_c_generic(dst, this, s, null_mut::<u8>(), params);
                });
                let mut f_3: Ptr = *i.add(AS_S_SYSTEM_FUNCTION_INTERFACE_FUNC).cast::<Ptr>();
                std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr) -> ()>(f_3)(gen_value);
                *ffi::as_c_generic_get_return_pointer(gen_value).cast::<bool>()
            }
        }
    }
}

// asCScriptEngine::CallAlloc
#[unsafe(export_name = "_ZNK15asCScriptEngine9CallAllocEPK13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_script_engine_call_alloc(
    this: Ptr,
    mut type_value: Ptr,
) -> Ptr {
    unsafe {
        // Pad to the next even 4 bytes to avoid asBC_CPY writing outside of allocated buffer for registered POD types
        let mut size: u32 = (*type_value.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() as u32);
        if ((size & (3i32 as u32)) != 0u32) {
            size = size.wrapping_add((4i32 as u32).wrapping_sub(size & (3i32 as u32)));
        }
        as_memory::allocate(size as u64)
    }
}

// asCScriptEngine::CallFree
#[unsafe(export_name = "_ZNK15asCScriptEngine8CallFreeEPv")]
pub(crate) unsafe extern "C" fn as_c_script_engine_call_free(this: Ptr, mut obj: Ptr) {
    unsafe {
        as_memory::release(obj);
    }
}

// asCScriptEngine::NotifyGarbageCollectorOfNewObject

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine33NotifyGarbageCollectorOfNewObjectEPvP11asITypeInfo")]
unsafe extern "C" fn as_c_script_engine_notify_garbage_collector_of_new_object(
    this: Ptr,
    mut obj: Ptr,
    mut type_value: Ptr,
) -> i32 {
    unsafe {
        ffi::as_c_garbage_collector_add_script_object_to_gc(
            this.add(AS_C_SCRIPT_ENGINE_GC),
            obj,
            type_value,
        )
    }
}

// asCScriptEngine::GetObjectInGC

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine13GetObjectInGCEjPjPPvPP11asITypeInfo")]
unsafe extern "C" fn as_c_script_engine_get_object_in_gc(
    this: Ptr,
    mut idx: u32,
    mut seq_nbr: Ptr,
    mut obj: Ptr,
    mut type_value: Ptr,
) -> i32 {
    unsafe {
        ffi::as_c_garbage_collector_get_object_in_gc(
            this.add(AS_C_SCRIPT_ENGINE_GC),
            idx,
            seq_nbr,
            obj,
            type_value,
        )
    }
}

// asCScriptEngine::GarbageCollect

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine14GarbageCollectEjj")]
unsafe extern "C" fn as_c_script_engine_garbage_collect(
    this: Ptr,
    mut flags: u32,
    mut iterations: u32,
) -> i32 {
    unsafe {
        let mut r: i32 = ffi::as_c_garbage_collector_garbage_collect(
            this.add(AS_C_SCRIPT_ENGINE_GC),
            flags,
            iterations,
        );
        if (r == 0i32) {
            // Delete any modules that have been discarded previously but not
            // removed due to being referred to by objects in the garbage collector
            self::as_c_script_engine_delete_discarded_modules(this);
        }
        r
    }
}

// asCScriptEngine::GetGCStatistics

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine15GetGCStatisticsEPjS0_S0_S0_S0_")]
unsafe extern "C" fn as_c_script_engine_get_gc_statistics(
    this: Ptr,
    mut current_size: Ptr,
    mut total_destroyed: Ptr,
    mut total_detected: Ptr,
    mut new_objects: Ptr,
    mut total_new_destroyed: Ptr,
) {
    unsafe {
        ffi::as_c_garbage_collector_get_statistics(
            this.add(AS_C_SCRIPT_ENGINE_GC),
            current_size,
            total_destroyed,
            total_detected,
            new_objects,
            total_new_destroyed,
        );
    }
}

// asCScriptEngine::GCEnumCallback

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine14GCEnumCallbackEPv")]
unsafe extern "C" fn as_c_script_engine_gc_enum_callback(this: Ptr, mut reference: Ptr) {
    unsafe {
        ffi::as_c_garbage_collector_gc_enum_callback(this.add(AS_C_SCRIPT_ENGINE_GC), reference);
    }
}

// asCScriptEngine::GetTypeIdFromDataType
#[unsafe(export_name = "_ZNK15asCScriptEngine21GetTypeIdFromDataTypeERK11asCDataType")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_type_id_from_data_type(
    this: Ptr,
    mut dt_in: Ptr,
) -> i32 {
    unsafe {
        if super::as_datatype::as_c_data_type_is_null_handle(dt_in) {
            return (AS_TYPEID_VOID as i32);
        }
        if super::as_datatype::info(dt_in).is_null() {
            // Primitives have pre-fixed typeIds
            'choice_1: {
                match (super::as_datatype::token(dt_in) as i32) {
                    key if key == (TT_VOID as i32) => {
                        return (AS_TYPEID_VOID as i32);
                    }
                    key if key == (TT_BOOL as i32) => {
                        return (AS_TYPEID_BOOL as i32);
                    }
                    key if key == (TT_INT8 as i32) => {
                        return (AS_TYPEID_INT8 as i32);
                    }
                    key if key == (TT_INT16 as i32) => {
                        return (AS_TYPEID_INT16 as i32);
                    }
                    key if key == (TT_INT as i32) => {
                        return (AS_TYPEID_INT32 as i32);
                    }
                    key if key == (TT_INT64 as i32) => {
                        return (AS_TYPEID_INT64 as i32);
                    }
                    key if key == (TT_U_INT8 as i32) => {
                        return (AS_TYPEID_UINT8 as i32);
                    }
                    key if key == (TT_U_INT16 as i32) => {
                        return (AS_TYPEID_UINT16 as i32);
                    }
                    key if key == (TT_U_INT as i32) => {
                        return (AS_TYPEID_UINT32 as i32);
                    }
                    key if key == (TT_U_INT64 as i32) => {
                        return (AS_TYPEID_UINT64 as i32);
                    }
                    key if key == (TT_FLOAT as i32) => {
                        return (AS_TYPEID_FLOAT as i32);
                    }
                    key if key == (TT_DOUBLE as i32) => {
                        return (AS_TYPEID_DOUBLE as i32);
                    }
                    _ => {
                        return 1i32.wrapping_neg();
                    }
                }
            }
        }
        let mut type_id: i32 = 1i32.wrapping_neg();
        let mut ot: Ptr = super::as_datatype::info(dt_in);

        // Object's hold the typeId themselves
        type_id = *ot.add(AS_C_TYPE_INFO_TYPE_ID).cast::<i32>();
        if (type_id == 1i32.wrapping_neg()) {
            super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
            // Make sure another thread didn't determine the typeId while we were waiting for the lock
            if (*ot.add(AS_C_TYPE_INFO_TYPE_ID).cast::<i32>() == 1i32.wrapping_neg()) {
                type_id = {
                    let place = this.add(AS_C_SCRIPT_ENGINE_TYPE_ID_SEQ_NBR);
                    let previous = *place.cast::<i32>();
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                    previous
                };
                if ((*ot.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SCRIPT_OBJECT) != 0u32) {
                    type_id = (type_id | (AS_TYPEID_SCRIPTOBJECT as i32));
                } else {
                    if ((*ot.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE) != 0u32) {
                        type_id = (type_id | (AS_TYPEID_TEMPLATE as i32));
                    } else {
                        if ((*ot.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_ENUM) != 0u32) {
                        } else {
                            type_id = (type_id | (AS_TYPEID_APPOBJECT as i32));
                        }
                    }
                }
                *ot.add(AS_C_TYPE_INFO_TYPE_ID).cast::<i32>() = type_id;
                super::map::Map::<i32, Ptr>::insert(
                    this.add(AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO),
                    (&raw mut type_id).cast::<u8>(),
                    (&raw mut ot).cast::<u8>(),
                );
            }
            super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        }
        // Add flags according to the requested type
        if (!super::as_datatype::info(dt_in).is_null()
            && !((*super::as_datatype::info(dt_in)
                .add(AS_C_TYPE_INFO_FLAGS)
                .cast::<u32>()
                & AS_OBJ_ASHANDLE)
                != 0u32))
        {
            // The ASHANDLE types behave like handles, but are really
            // value types so the typeId is never returned as a handle
            if super::as_datatype::object_handle(dt_in) {
                type_id = (type_id | (AS_TYPEID_OBJHANDLE as i32));
            }
            if super::as_datatype::as_c_data_type_is_handle_to_const(dt_in) {
                type_id = (type_id | (AS_TYPEID_HANDLETOCONST as i32));
            }
        }
        type_id
    }
}

// asCScriptEngine::GetDataTypeFromTypeId
#[unsafe(export_name = "_ZNK15asCScriptEngine21GetDataTypeFromTypeIdEi")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_data_type_from_type_id(
    output: Ptr,
    this: Ptr,
    mut type_id: i32,
) -> Ptr {
    unsafe {
        let mut base_id: i32 =
            (type_id & ((AS_TYPEID_MASK_OBJECT as i32) | (AS_TYPEID_MASK_SEQNBR as i32)));
        if (type_id <= (AS_TYPEID_DOUBLE as i32)) {
            let mut type_value_storage = std::pin::pin!(Storage::<48>::new(None));
            let type_value = type_value_storage.create(|dst| {
                {
                    zero_bytes(dst, 48);
                    *dst.add(0).cast::<u32>() = TT_VOID;
                    *dst.add(4).cast::<u32>() = TT_BOOL;
                    *dst.add(8).cast::<u32>() = TT_INT8;
                    *dst.add(12).cast::<u32>() = TT_INT16;
                    *dst.add(16).cast::<u32>() = TT_INT;
                    *dst.add(20).cast::<u32>() = TT_INT64;
                    *dst.add(24).cast::<u32>() = TT_U_INT8;
                    *dst.add(28).cast::<u32>() = TT_U_INT16;
                    *dst.add(32).cast::<u32>() = TT_U_INT;
                    *dst.add(36).cast::<u32>() = TT_U_INT64;
                    *dst.add(40).cast::<u32>() = TT_FLOAT;
                    *dst.add(44).cast::<u32>() = TT_DOUBLE;
                };
            });
            super::as_datatype::primitive(
                output,
                *(array_element::<4>(type_value, type_id as isize)).cast::<u32>(),
                false,
            );
            return output;
        }
        // First check if the typeId is an object type
        let mut ot: Ptr = null_mut::<u8>();
        super::as_thread::shared(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        let mut cursor: Ptr = null_mut::<u8>();
        if (super::map::Map::<i32, Ptr>::find(
            this.add(AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO),
            (&raw mut cursor).cast::<u8>(),
            (&raw mut base_id).cast::<u8>(),
        )) {
            ot = *(super::map::Map::<i32, Ptr>::value(
                this.add(AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO),
                cursor,
            ))
            .cast::<Ptr>();
        }
        super::as_thread::release_read(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        if (!ot.is_null()) {
            let mut dt_storage =
                std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            let dt = dt_storage.create(|dst| {
                super::as_datatype::named(dst, ot, false);
            });
            if ((type_id & (AS_TYPEID_OBJHANDLE as i32)) != 0i32) {
                super::as_datatype::as_c_data_type_make_handle(dt, true, true);
            }
            if ((type_id & (AS_TYPEID_HANDLETOCONST as i32)) != 0i32) {
                super::as_datatype::as_c_data_type_make_handle_to_const(dt, true);
            }
            super::as_datatype::init_from(output, dt);
            return output;
        }
        super::as_datatype::init(output);
        output
    }
}

// asCScriptEngine::GetObjectTypeFromTypeId
#[unsafe(export_name = "_ZNK15asCScriptEngine23GetObjectTypeFromTypeIdEi")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_object_type_from_type_id(
    this: Ptr,
    mut type_id: i32,
) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            self::as_c_script_engine_get_data_type_from_type_id(dst, this, type_id);
        });
        super::as_typeinfo::cast_to_object_type(super::as_datatype::info(dt))
    }
}

// asCScriptEngine::RemoveFromTypeIdMap
#[unsafe(export_name = "_ZN15asCScriptEngine19RemoveFromTypeIdMapEP11asCTypeInfo")]
pub(crate) unsafe extern "C" fn as_c_script_engine_remove_from_type_id_map(
    this: Ptr,
    mut type_value: Ptr,
) {
    unsafe {
        super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        let mut cursor: Ptr = null_mut::<u8>();
        super::map::Map::<i32, Ptr>::first(
            this.add(AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO),
            (&raw mut cursor).cast::<u8>(),
        );
        'cycle_1: while (!cursor.is_null()) {
            if (*(super::map::Map::<i32, Ptr>::value(
                this.add(AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO),
                cursor,
            ))
            .cast::<Ptr>()
                == type_value)
            {
                super::map::Map::<i32, Ptr>::erase(
                    this.add(AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO),
                    cursor,
                );
                break 'cycle_1;
            }
            super::map::Map::<i32, Ptr>::next(
                this.add(AS_C_SCRIPT_ENGINE_MAP_TYPE_ID_TO_TYPE_INFO),
                (&raw mut cursor).cast::<u8>(),
                cursor,
            );
        }
        super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
    }
}

// asCScriptEngine::GetTypeInfoByDecl

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine17GetTypeInfoByDeclEPKc")]
unsafe extern "C" fn as_c_script_engine_get_type_info_by_decl(this: Ptr, mut decl: Ptr) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        // This cast is ok, because we are not changing anything in the engine
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        // Don't write parser errors to the message callback
        *bld.add(AS_C_BUILDER_SILENT).cast::<bool>() = true;
        let mut r: i32 = super::as_builder::as_c_builder_parse_data_type(
            bld,
            decl,
            dt,
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            false,
        );
        if (r < 0i32) {
            return null_mut::<u8>();
        }
        super::as_datatype::info(dt)
    }
}

// asCScriptEngine::GetTypeIdByDecl

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine15GetTypeIdByDeclEPKc")]
unsafe extern "C" fn as_c_script_engine_get_type_id_by_decl(this: Ptr, mut decl: Ptr) -> i32 {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        // This cast is ok, because we are not changing anything in the engine
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        // Don't write parser errors to the message callback
        *bld.add(AS_C_BUILDER_SILENT).cast::<bool>() = true;
        let mut r: i32 = super::as_builder::as_c_builder_parse_data_type(
            bld,
            decl,
            dt,
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            false,
        );
        if (r < 0i32) {
            return AS_INVALID_TYPE;
        }
        self::as_c_script_engine_get_type_id_from_data_type(this, dt)
    }
}

// asCScriptEngine::GetTypeDeclaration

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine18GetTypeDeclarationEib")]
unsafe extern "C" fn as_c_script_engine_get_type_declaration(
    this: Ptr,
    mut type_id: i32,
    mut include_namespace: bool,
) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            self::as_c_script_engine_get_data_type_from_type_id(dst, this, type_id);
        });
        let mut temp_string: Ptr = super::as_thread::get_local().add(AS_C_THREAD_LOCAL_DATA_STRING);
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            super::as_string::assign_move(
                temp_string,
                tmp.create(|dst| {
                    super::as_datatype::format_full(
                        dst,
                        dt,
                        *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
                        include_namespace,
                    );
                }),
            );
        }
        super::as_string::address(temp_string)
    }
}

// asCScriptEngine::GetSizeOfPrimitiveType

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine22GetSizeOfPrimitiveTypeEi")]
unsafe extern "C" fn as_c_script_engine_get_size_of_primitive_type(
    this: Ptr,
    mut type_id: i32,
) -> i32 {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            self::as_c_script_engine_get_data_type_from_type_id(dst, this, type_id);
        });
        if (!super::as_datatype::as_c_data_type_is_primitive(dt)) {
            return 0i32;
        }
        super::as_datatype::as_c_data_type_get_size_in_memory_bytes(dt)
    }
}

// asCScriptEngine::RefCastObject

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine13RefCastObjectEPvP11asITypeInfoS2_PS0_b")]
unsafe extern "C" fn as_c_script_engine_ref_cast_object(
    this: Ptr,
    mut obj: Ptr,
    mut from_type: Ptr,
    mut to_type: Ptr,
    mut new_ptr: Ptr,
    mut use_only_implicit_cast: bool,
) -> i32 {
    unsafe {
        if new_ptr.is_null() {
            return AS_INVALID_ARG;
        }
        *new_ptr.cast::<Ptr>() = null_mut::<u8>();
        if (from_type.is_null() || to_type.is_null()) {
            return AS_INVALID_ARG;
        }
        // A null-pointer can always be cast to another type, so it will always be successful
        if obj.is_null() {
            return AS_SUCCESS;
        }
        if (from_type == to_type) {
            *new_ptr.cast::<Ptr>() = obj;
            super::dispatch::c_script_engine_add_ref_script_object(
                this,
                *new_ptr.cast::<Ptr>(),
                to_type,
            );
            return AS_SUCCESS;
        }
        // Check for funcdefs
        if (((super::dispatch::i_type_info_get_flags(from_type) & AS_OBJ_FUNCDEF) != 0u32)
            && ((super::dispatch::i_type_info_get_flags(to_type) & AS_OBJ_FUNCDEF) != 0u32))
        {
            let mut from_func: Ptr = super::as_typeinfo::cast_to_funcdef_type(from_type);
            let mut to_func: Ptr = super::as_typeinfo::cast_to_funcdef_type(to_type);
            if ((!from_func.is_null() && !to_func.is_null())
                && super::as_scriptfunction::as_c_script_function_is_signature_except_name_equal(
                    *from_func.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>(),
                    *to_func.add(AS_C_FUNCDEF_TYPE_FUNCDEF).cast::<Ptr>(),
                ))
            {
                *new_ptr.cast::<Ptr>() = obj;
                super::dispatch::c_script_engine_add_ref_script_object(
                    this,
                    *new_ptr.cast::<Ptr>(),
                    to_type,
                );
                return AS_SUCCESS;
            }
            return AS_SUCCESS;
        }
        // Look for ref cast behaviours
        let mut universal_cast_func: Ptr = null_mut::<u8>();
        let mut from: Ptr = from_type;
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(from.add(AS_C_OBJECT_TYPE_METHODS))) {
                {
                    let mut func: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (*(array::Array::<i32>::at(from.add(AS_C_OBJECT_TYPE_METHODS), n))
                            .cast::<i32>() as u32),
                    ))
                    .cast::<Ptr>();
                    if (super::as_string::eq_c(
                        func.add(AS_C_SCRIPT_FUNCTION_NAME),
                        c_text(c"opImplCast"),
                    ) || (!use_only_implicit_cast
                        && super::as_string::eq_c(
                            func.add(AS_C_SCRIPT_FUNCTION_NAME),
                            c_text(c"opCast"),
                        )))
                    {
                        if (super::as_datatype::info(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE))
                            == to_type)
                        {
                            *new_ptr.cast::<Ptr>() =
                                ffi::as_c_script_engine_call_object_method_ret_ptr(
                                    this,
                                    obj,
                                    *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>(),
                                );
                            // The ref cast behaviour returns a handle with incremented
                            // ref counter, so there is no need to call AddRef explicitly
                            // unless the function is registered with autohandle
                            if (*((*func.add(AS_C_SCRIPT_FUNCTION_SYS_FUNC_INTF).cast::<Ptr>())
                                .add(AS_S_SYSTEM_FUNCTION_INTERFACE_RETURN_AUTO_HANDLE))
                            .cast::<bool>())
                            {
                                super::dispatch::c_script_engine_add_ref_script_object(
                                    this,
                                    *new_ptr.cast::<Ptr>(),
                                    to_type,
                                );
                            }
                            return AS_SUCCESS;
                        } else {
                            universal_cast_func = func;
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // One last chance if the object has a void opCast(?&out) behaviour
        if (!universal_cast_func.is_null()) {
            // TODO: Add proper error handling
            let mut ctx: Ptr = super::dispatch::c_script_engine_request_context(this);
            super::dispatch::i_script_context_prepare(ctx, universal_cast_func);
            super::dispatch::i_script_context_set_object(ctx, obj);
            super::dispatch::i_script_context_set_arg_var_type(
                ctx,
                (0i32 as u32),
                new_ptr,
                (super::dispatch::i_type_info_get_type_id(to_type) | (AS_TYPEID_OBJHANDLE as i32)),
            );
            super::dispatch::i_script_context_execute(ctx);
            super::dispatch::c_script_engine_return_context(this, ctx);
            // The opCast(?&out) method already incremented the
            // refCount so there is no need to do it manually
            return AS_SUCCESS;
        }
        // For script classes and interfaces there is a quick route
        if (((super::dispatch::i_type_info_get_flags(from_type) & AS_OBJ_SCRIPT_OBJECT) != 0u32)
            && ((super::dispatch::i_type_info_get_flags(to_type) & AS_OBJ_SCRIPT_OBJECT) != 0u32))
        {
            if (from_type == to_type) {
                *new_ptr.cast::<Ptr>() = obj;
                super::dispatch::c_script_object_add_ref(*new_ptr.cast::<Ptr>());
                return AS_SUCCESS;
            }
            // Up casts to base class or interface can be done implicitly
            if (super::dispatch::i_type_info_derives_from(from_type, to_type)
                || super::dispatch::i_type_info_implements(from_type, to_type))
            {
                *new_ptr.cast::<Ptr>() = obj;
                super::dispatch::c_script_object_add_ref(*new_ptr.cast::<Ptr>());
                return AS_SUCCESS;
            }
            // Down casts to derived class or from interface can only be done explicitly
            if (!use_only_implicit_cast) {
                // Get the true type of the object so the explicit cast can evaluate all possibilities
                let mut true_type: Ptr = super::dispatch::c_script_object_get_object_type(obj);
                if (super::dispatch::i_type_info_derives_from(true_type, to_type)
                    || super::dispatch::i_type_info_implements(true_type, to_type))
                {
                    *new_ptr.cast::<Ptr>() = obj;
                    super::dispatch::c_script_object_add_ref(*new_ptr.cast::<Ptr>());
                    return AS_SUCCESS;
                }
            }
        }
        // The cast is not available, but it is still a success
        AS_SUCCESS
    }
}

// asCScriptEngine::CallScriptObjectMethod

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine22CallScriptObjectMethodEPvi")]
unsafe extern "C" fn as_c_script_engine_call_script_object_method(
    this: Ptr,
    mut obj: Ptr,
    mut func_id: i32,
) -> i32 {
    unsafe {
        let mut ctx: Ptr = null_mut::<u8>();
        let mut r: i32 = 0i32;
        let mut is_nested: bool = false;
        // Use nested call in the context if there is an active context
        ctx = crate::protect::current();
        if (!ctx.is_null()) {
            // It may not always be possible to reuse the current context,
            // in which case we'll have to create a new one any way.
            if ((super::dispatch::i_script_context_get_engine(ctx) == this)
                && (super::dispatch::i_script_context_push_state(ctx) == AS_SUCCESS))
            {
                is_nested = true;
            } else {
                ctx = null_mut::<u8>();
            }
        }
        if ctx.is_null() {
            // Request a context from the engine
            ctx = super::dispatch::c_script_engine_request_context(this);
            if ctx.is_null() {
                // TODO: How to best report this failure?
                return AS_ERROR;
            }
        }
        r = super::dispatch::i_script_context_prepare(
            ctx,
            *(array::Array::<Ptr>::at(
                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (func_id as u32),
            ))
            .cast::<Ptr>(),
        );
        if (r < 0i32) {
            if is_nested {
                super::dispatch::i_script_context_pop_state(ctx);
            } else {
                super::dispatch::c_script_engine_return_context(this, ctx);
            }
            // TODO: How to best report this failure?
            return AS_ERROR;
        }
        // Set the object
        super::dispatch::i_script_context_set_object(ctx, obj);
        'cycle_1: loop {
            r = super::dispatch::i_script_context_execute(ctx);
            // We can't allow this execution to be suspended
            // so resume the execution immediately
            if (r != (AS_EXECUTION_SUSPENDED as i32)) {
                break 'cycle_1;
            }
        }
        if (r != (AS_EXECUTION_FINISHED as i32)) {
            if is_nested {
                super::dispatch::i_script_context_pop_state(ctx);
                // If the execution was aborted or an exception occurred,
                // then we should forward that to the outer execution.
                if (r == (AS_EXECUTION_EXCEPTION as i32)) {
                    // TODO: How to improve this exception
                    super::dispatch::i_script_context_set_exception(
                        ctx,
                        c_text(c"An exception occurred in a nested call"),
                    );
                } else {
                    if (r == (AS_EXECUTION_ABORTED as i32)) {
                        super::dispatch::i_script_context_abort(ctx);
                    }
                }
            } else {
                super::dispatch::c_script_engine_return_context(this, ctx);
            }
            // TODO: How to best report the error?
            return AS_ERROR;
        }
        if is_nested {
            super::dispatch::i_script_context_pop_state(ctx);
        } else {
            super::dispatch::c_script_engine_return_context(this, ctx);
        }
        AS_SUCCESS
    }
}

// asCScriptEngine::CreateUninitializedScriptObject

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine31CreateUninitializedScriptObjectEPK11asITypeInfo")]
unsafe extern "C" fn as_c_script_engine_create_uninitialized_script_object(
    this: Ptr,
    mut type_value: Ptr,
) -> Ptr {
    unsafe {
        // This function only works for script classes. Registered types cannot be created this way.
        if (type_value.is_null()
            || !((super::dispatch::i_type_info_get_flags(type_value) & AS_OBJ_SCRIPT_OBJECT)
                != 0u32))
        {
            return null_mut::<u8>();
        }
        let mut obj_type: Ptr = type_value;
        // Construct the object, but do not call the actual constructor that initializes the members
        // The initialization will be done by the application afterwards, e.g. through serialization.
        let mut obj: Ptr = self::as_c_script_engine_call_alloc(this, obj_type);
        // Pre-initialize the memory so there are no invalid pointers
        ffi::script_object_construct_unitialized(obj_type, obj);
        obj
    }
}

// asCScriptEngine::ConstructScriptObjectCopy

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine25ConstructScriptObjectCopyEPvS0_P13asCObjectType")]
unsafe extern "C" fn as_c_script_engine_construct_script_object_copy(
    this: Ptr,
    mut mem: Ptr,
    mut obj: Ptr,
    mut type_value: Ptr,
) {
    unsafe {
        if ((type_value.is_null() || mem.is_null()) || obj.is_null()) {
            return;
        }

        // Call the copy constructor if available, else call the default constructor followed by the opAssign
        let mut func_index: i32 = *type_value
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_COPYCONSTRUCT)
            .cast::<i32>();
        if (func_index != 0i32) {
            ffi::as_c_script_engine_call_object_method_2(this, mem, obj, func_index);
        } else {
            func_index = *type_value
                .add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_CONSTRUCT)
                .cast::<i32>();
            if (func_index != 0i32) {
                ffi::as_c_script_engine_call_object_method_3(this, mem, func_index);
            }
            super::dispatch::c_script_engine_assign_script_object(this, mem, obj, type_value);
        }
    }
}

// asCScriptEngine::AssignScriptObject

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine18AssignScriptObjectEPvS0_PK11asITypeInfo")]
unsafe extern "C" fn as_c_script_engine_assign_script_object(
    this: Ptr,
    mut dst_obj: Ptr,
    mut src_obj: Ptr,
    mut type_value: Ptr,
) -> i32 {
    unsafe {
        // TODO: Warn about invalid call in message stream
        // TODO: Should a script exception be set in case a context is active?
        if ((type_value.is_null() || dst_obj.is_null()) || src_obj.is_null()) {
            return AS_INVALID_ARG;
        }
        let mut obj_type: Ptr = type_value;
        // If value assign for ref types has been disabled, then don't do anything if the type is a ref type
        if ((*this
            .add(AS_C_SCRIPT_ENGINE_EP)
            .add(DISALLOW_VALUE_ASSIGN_FOR_REF_TYPE)
            .cast::<bool>()
            && ((*obj_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_REF) != 0u32))
            && !((*obj_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_SCOPED) != 0u32))
        {
            return AS_NOT_SUPPORTED;
        }
        // Must not copy if the opAssign is not available and the object is not a POD object
        if (*obj_type
            .add(AS_C_OBJECT_TYPE_BEH)
            .add(AS_S_TYPE_BEHAVIOUR_COPY)
            .cast::<i32>()
            != 0i32)
        {
            let mut func: Ptr = *(array::Array::<Ptr>::at(
                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*obj_type
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_COPY)
                    .cast::<i32>() as u32),
            ))
            .cast::<Ptr>();
            if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_SYSTEM) {
                ffi::as_c_script_engine_call_object_method_2(
                    this,
                    dst_obj,
                    src_obj,
                    *obj_type
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_COPY)
                        .cast::<i32>(),
                );
            } else {
                super::dispatch::c_script_object_copy_from(dst_obj, src_obj);
            }
        } else {
            if ((*obj_type.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() != 0i32)
                && ((*obj_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_POD) != 0u32))
            {
                super::records::copy(
                    dst_obj,
                    src_obj,
                    (*obj_type.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() as u64),
                );
            }
        }
        AS_SUCCESS
    }
}

// asCScriptEngine::AddRefScriptObject

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine18AddRefScriptObjectEPvPK11asITypeInfo")]
unsafe extern "C" fn as_c_script_engine_add_ref_script_object(
    this: Ptr,
    mut obj: Ptr,
    mut type_value: Ptr,
) {
    unsafe {
        // Make sure it is not a null pointer
        if (obj.is_null() || type_value.is_null()) {
            return;
        }
        let mut ti: Ptr = type_value;
        if ((*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_FUNCDEF) != 0u32) {
            ffi::as_c_script_engine_call_object_method_3(
                this,
                obj,
                *this
                    .add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS)
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                    .cast::<i32>(),
            );
        } else {
            let mut obj_type: Ptr = super::as_typeinfo::cast_to_object_type(ti);
            if (!obj_type.is_null()
                && (*obj_type
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                    .cast::<i32>()
                    != 0i32))
            {
                // Call the addref behaviour
                ffi::as_c_script_engine_call_object_method_3(
                    this,
                    obj,
                    *obj_type
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_ADDREF)
                        .cast::<i32>(),
                );
            }
        }
    }
}

// asCScriptEngine::ReleaseScriptObject

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine19ReleaseScriptObjectEPvPK11asITypeInfo")]
unsafe extern "C" fn as_c_script_engine_release_script_object(
    this: Ptr,
    mut obj: Ptr,
    mut type_value: Ptr,
) {
    unsafe {
        // Make sure it is not a null pointer
        if (obj.is_null() || type_value.is_null()) {
            return;
        }
        let mut ti: Ptr = type_value;
        if ((*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_FUNCDEF) != 0u32) {
            ffi::as_c_script_engine_call_object_method_3(
                this,
                obj,
                *this
                    .add(AS_C_SCRIPT_ENGINE_FUNCTION_BEHAVIOURS)
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                    .cast::<i32>(),
            );
        } else {
            let mut obj_type: Ptr = super::as_typeinfo::cast_to_object_type(ti);
            if (!obj_type.is_null()
                && ((*obj_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_REF) != 0u32))
            {
                if (*obj_type
                    .add(AS_C_OBJECT_TYPE_BEH)
                    .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                    .cast::<i32>()
                    != 0i32)
                {
                    // Call the release behaviour
                    ffi::as_c_script_engine_call_object_method_3(
                        this,
                        obj,
                        *obj_type
                            .add(AS_C_OBJECT_TYPE_BEH)
                            .add(AS_S_TYPE_BEHAVIOUR_RELEASE)
                            .cast::<i32>(),
                    );
                }
            } else {
                if (!obj_type.is_null()) {
                    // Call the destructor
                    if (*obj_type
                        .add(AS_C_OBJECT_TYPE_BEH)
                        .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                        .cast::<i32>()
                        != 0i32)
                    {
                        ffi::as_c_script_engine_call_object_method_3(
                            this,
                            obj,
                            *obj_type
                                .add(AS_C_OBJECT_TYPE_BEH)
                                .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                                .cast::<i32>(),
                        );
                    } else {
                        if ((*obj_type.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                            & AS_OBJ_LIST_PATTERN)
                            != 0u32)
                        {
                            self::as_c_script_engine_destroy_list(this, obj, obj_type);
                        }
                    }
                    // Then free the memory
                    self::as_c_script_engine_call_free(this, obj);
                }
            }
        }
    }
}

// asCScriptEngine::BeginConfigGroup

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine16BeginConfigGroupEPKc")]
unsafe extern "C" fn as_c_script_engine_begin_config_group(this: Ptr, mut group_name: Ptr) -> i32 {
    unsafe {
        // Make sure the group name doesn't already exist
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS), n))
                            .cast::<Ptr>())
                        .add(AS_C_CONFIG_GROUP_GROUP_NAME),
                        group_name,
                    )) {
                        return AS_NAME_TAKEN;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        if (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>()
            != this.add(AS_C_SCRIPT_ENGINE_DEFAULT_GROUP))
        {
            return AS_NOT_SUPPORTED;
        }
        let mut group: Ptr = {
            let placement = as_memory::allocate(192u64);
            super::as_configgroup::construct_as_c_config_group(placement);
            placement
        };
        if group.is_null() {
            return AS_OUT_OF_MEMORY;
        }
        super::as_string::assign_c(group.add(AS_C_CONFIG_GROUP_GROUP_NAME), group_name);
        array::Array::<Ptr>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
            (&raw mut group).cast::<u8>(),
        );
        *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>() = group;
        0i32
    }
}

// asCScriptEngine::EndConfigGroup

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine14EndConfigGroupEv")]
unsafe extern "C" fn as_c_script_engine_end_config_group(this: Ptr) -> i32 {
    unsafe {
        // Raise error if trying to end the default config
        if (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>()
            == this.add(AS_C_SCRIPT_ENGINE_DEFAULT_GROUP))
        {
            return AS_ERROR;
        }
        *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>() =
            this.add(AS_C_SCRIPT_ENGINE_DEFAULT_GROUP);
        0i32
    }
}

// asCScriptEngine::RemoveConfigGroup

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine17RemoveConfigGroupEPKc")]
unsafe extern "C" fn as_c_script_engine_remove_config_group(this: Ptr, mut group_name: Ptr) -> i32 {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS), n))
                            .cast::<Ptr>())
                        .add(AS_C_CONFIG_GROUP_GROUP_NAME),
                        group_name,
                    )) {
                        let mut group: Ptr = *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                            n,
                        ))
                        .cast::<Ptr>();
                        // Remove any unused generated template instances
                        // before verifying if the config group is still in use.
                        // RemoveTemplateInstanceType() checks if the instance is in use
                        {
                            let mut g: u32 = array::get_length(
                                this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                            );
                            while ({
                                let previous = g;
                                g = g.wrapping_sub(1u32);
                                previous
                            } > (0i32 as u32))
                            {
                                self::as_c_script_engine_remove_template_instance_type(
                                    this,
                                    *(array::Array::<Ptr>::at(
                                        this.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                                        g,
                                    ))
                                    .cast::<Ptr>(),
                                );
                            }
                        }
                        // Make sure the group isn't referenced by anyone
                        if (*group.add(AS_C_CONFIG_GROUP_REF_COUNT).cast::<i32>() > 0i32) {
                            return AS_CONFIG_GROUP_IS_IN_USE;
                        }
                        // Verify if any objects registered in this group is still alive
                        if super::as_configgroup::as_c_config_group_has_live_objects(group) {
                            return AS_CONFIG_GROUP_IS_IN_USE;
                        }
                        // Remove the group from the list
                        if (n
                            == (array::get_length(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS)))
                                .wrapping_sub(1i32 as u32))
                        {
                            array::Array::<Ptr>::pop_last(
                                this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                            );
                        } else {
                            *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                                n,
                            ))
                            .cast::<Ptr>() = array::Array::<Ptr>::pop_last(
                                this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                            );
                        }
                        // Remove the configurations registered with this group
                        super::as_configgroup::as_c_config_group_remove_configuration(
                            group, this, false,
                        );
                        {
                            let mut tmp: Ptr = group;
                            super::as_configgroup::dispose_as_c_config_group(group);
                            as_memory::release(tmp);
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        0i32
    }
}

// asCScriptEngine::FindConfigGroupForFunction
#[unsafe(export_name = "_ZNK15asCScriptEngine26FindConfigGroupForFunctionEi")]
pub(crate) unsafe extern "C" fn as_c_script_engine_find_config_group_for_function(
    this: Ptr,
    mut func_id: i32,
) -> Ptr {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS))) {
                {
                    // Check global functions
                    let mut m: u32 = 0u32;
                    {
                        m = (0i32 as u32);
                        while (m < array::get_length(
                            (*(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                                n,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS),
                        )) {
                            {
                                if (*((*(array::Array::<Ptr>::at(
                                    (*(array::Array::<Ptr>::at(
                                        this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                                        n,
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS),
                                    m,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_SCRIPT_FUNCTION_ID))
                                .cast::<i32>()
                                    == func_id)
                                {
                                    return *(array::Array::<Ptr>::at(
                                        this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                                        n,
                                    ))
                                    .cast::<Ptr>();
                                }
                            }
                            m = m.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        null_mut::<u8>()
    }
}

// asCScriptEngine::FindConfigGroupForGlobalVar
#[unsafe(export_name = "_ZNK15asCScriptEngine27FindConfigGroupForGlobalVarEi")]
pub(crate) unsafe extern "C" fn as_c_script_engine_find_config_group_for_global_var(
    this: Ptr,
    mut gvar_id: i32,
) -> Ptr {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS))) {
                {
                    {
                        let mut m: u32 = (0i32 as u32);
                        while (m < array::get_length(
                            (*(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                                n,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_CONFIG_GROUP_GLOBAL_PROPS),
                        )) {
                            {
                                if ((*((*(array::Array::<Ptr>::at(
                                    (*(array::Array::<Ptr>::at(
                                        this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                                        n,
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_C_CONFIG_GROUP_GLOBAL_PROPS),
                                    m,
                                ))
                                .cast::<Ptr>())
                                .add(AS_C_GLOBAL_PROPERTY_ID))
                                .cast::<u32>() as i32)
                                    == gvar_id)
                                {
                                    return *(array::Array::<Ptr>::at(
                                        this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                                        n,
                                    ))
                                    .cast::<Ptr>();
                                }
                            }
                            m = m.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        null_mut::<u8>()
    }
}

// asCScriptEngine::FindConfigGroupForTypeInfo
#[unsafe(export_name = "_ZNK15asCScriptEngine26FindConfigGroupForTypeInfoEPK11asCTypeInfo")]
pub(crate) unsafe extern "C" fn as_c_script_engine_find_config_group_for_type_info(
    this: Ptr,
    mut obj_type: Ptr,
) -> Ptr {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS))) {
                {
                    {
                        let mut m: u32 = (0i32 as u32);
                        while (m < array::get_length(
                            (*(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                                n,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_CONFIG_GROUP_TYPES),
                        )) {
                            {
                                if (*(array::Array::<Ptr>::at(
                                    (*(array::Array::<Ptr>::at(
                                        this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                                        n,
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_C_CONFIG_GROUP_TYPES),
                                    m,
                                ))
                                .cast::<Ptr>()
                                    == obj_type)
                                {
                                    return *(array::Array::<Ptr>::at(
                                        this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                                        n,
                                    ))
                                    .cast::<Ptr>();
                                }
                            }
                            m = m.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        null_mut::<u8>()
    }
}

// asCScriptEngine::FindConfigGroupForFuncDef
#[unsafe(export_name = "_ZNK15asCScriptEngine25FindConfigGroupForFuncDefEPK14asCFuncdefType")]
pub(crate) unsafe extern "C" fn as_c_script_engine_find_config_group_for_func_def(
    this: Ptr,
    mut func_def: Ptr,
) -> Ptr {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS))) {
                {
                    let mut f: Ptr = func_def;
                    if (array::Array::<Ptr>::exists(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS), n))
                            .cast::<Ptr>())
                        .add(AS_C_CONFIG_GROUP_TYPES),
                        (&raw mut f).cast::<u8>(),
                    )) {
                        return *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_CONFIG_GROUPS),
                            n,
                        ))
                        .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        null_mut::<u8>()
    }
}

// asCScriptEngine::SetDefaultAccessMask

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine20SetDefaultAccessMaskEj")]
unsafe extern "C" fn as_c_script_engine_set_default_access_mask(
    this: Ptr,
    mut default_mask: u32,
) -> u32 {
    unsafe {
        let mut old: u32 = *this
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK)
            .cast::<u32>();
        *this
            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ACCESS_MASK)
            .cast::<u32>() = default_mask;
        old
    }
}

// asCScriptEngine::GetNextScriptFunctionId
#[unsafe(export_name = "_ZN15asCScriptEngine23GetNextScriptFunctionIdEv")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_next_script_function_id(this: Ptr) -> i32 {
    unsafe {
        // This function only returns the next function id that
        // should be used. It doesn't update the internal arrays.
        if (array::get_length(this.add(AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS)) != 0u32) {
            return *(array::Array::<i32>::at(
                this.add(AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS),
                (array::get_length(this.add(AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS)))
                    .wrapping_sub(1i32 as u32),
            ))
            .cast::<i32>();
        }
        (array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS)) as i32)
    }
}

// asCScriptEngine::AddScriptFunction
#[unsafe(export_name = "_ZN15asCScriptEngine17AddScriptFunctionEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_script_engine_add_script_function(this: Ptr, mut func: Ptr) {
    unsafe {
        super::binding::register_id(this, *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>());
        // Update the internal arrays with the function id that is now used
        if ((array::get_length(this.add(AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS)) != 0u32)
            && (*(array::Array::<i32>::at(
                this.add(AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS),
                (array::get_length(this.add(AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS)))
                    .wrapping_sub(1i32 as u32),
            ))
            .cast::<i32>()
                == *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>()))
        {
            array::Array::<i32>::pop_last(this.add(AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS));
        }
        if ((*func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() as u32)
            == array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS)))
        {
            array::Array::<Ptr>::push_last(
                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (&raw mut func).cast::<u8>(),
            );
        } else {
            *(array::Array::<Ptr>::at(
                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (*func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() as u32),
            ))
            .cast::<Ptr>() = func;
        }
    }
}

// asCScriptEngine::RemoveScriptFunction
#[unsafe(export_name = "_ZN15asCScriptEngine20RemoveScriptFunctionEP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_script_engine_remove_script_function(
    this: Ptr,
    mut func: Ptr,
) {
    unsafe {
        if (func.is_null() || (*func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() < 0i32)) {
            return;
        }
        let mut id: i32 = (*func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() & !1073741824i32);
        if (*func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() == AS_FUNC_IMPORTED) {
            if (id >= (array::get_length(this.add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS)) as i32)) {
                return;
            }
            if (!(*(array::Array::<Ptr>::at(
                this.add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS),
                (id as u32),
            ))
            .cast::<Ptr>())
            .is_null())
            {
                // Remove the function from the list of script functions
                if (id
                    == (array::get_length(this.add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS)) as i32)
                        .wrapping_sub(1i32))
                {
                    array::Array::<Ptr>::pop_last(this.add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS));
                } else {
                    *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_IMPORTED_FUNCTIONS),
                        (id as u32),
                    ))
                    .cast::<Ptr>() = null_mut::<u8>();
                    array::Array::<i32>::push_last(
                        this.add(AS_C_SCRIPT_ENGINE_FREE_IMPORTED_FUNCTION_IDXS),
                        (&raw mut id).cast::<u8>(),
                    );
                }
            }
        } else {
            if (id >= (array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS)) as i32)) {
                return;
            }
            super::binding::reset(this, id);

            if (!(*(array::Array::<Ptr>::at(
                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                (id as u32),
            ))
            .cast::<Ptr>())
            .is_null())
            {
                // Remove the function from the list of script functions
                if (id
                    == (array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS)) as i32)
                        .wrapping_sub(1i32))
                {
                    array::Array::<Ptr>::pop_last(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS));
                } else {
                    *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                        (id as u32),
                    ))
                    .cast::<Ptr>() = null_mut::<u8>();
                    array::Array::<i32>::push_last(
                        this.add(AS_C_SCRIPT_ENGINE_FREE_SCRIPT_FUNCTION_IDS),
                        (&raw mut id).cast::<u8>(),
                    );
                }
                // Is the function used as signature id?
                if (*func.add(AS_C_SCRIPT_FUNCTION_SIGNATURE_ID).cast::<i32>() == id) {
                    // Remove the signature id
                    array::Array::<Ptr>::remove_value(
                        this.add(AS_C_SCRIPT_ENGINE_SIGNATURE_IDS),
                        (&raw mut func).cast::<u8>(),
                    );
                    // Update all functions using the signature id
                    let mut new_sig_id: i32 = 0i32;
                    {
                        let mut n: u32 = (0i32 as u32);
                        while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS)))
                        {
                            {
                                if (!(*(array::Array::<Ptr>::at(
                                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                    n,
                                ))
                                .cast::<Ptr>())
                                .is_null()
                                    && (*((*(array::Array::<Ptr>::at(
                                        this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                        n,
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_C_SCRIPT_FUNCTION_SIGNATURE_ID))
                                    .cast::<i32>()
                                        == id))
                                {
                                    if (new_sig_id == 0i32) {
                                        new_sig_id = *((*(array::Array::<Ptr>::at(
                                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                            n,
                                        ))
                                        .cast::<Ptr>())
                                        .add(AS_C_SCRIPT_FUNCTION_ID))
                                        .cast::<i32>();
                                        array::Array::<Ptr>::push_last(
                                            this.add(AS_C_SCRIPT_ENGINE_SIGNATURE_IDS),
                                            array::Array::<Ptr>::at(
                                                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                                n,
                                            ),
                                        );
                                    }
                                    *((*(array::Array::<Ptr>::at(
                                        this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                                        n,
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_C_SCRIPT_FUNCTION_SIGNATURE_ID))
                                    .cast::<i32>() = new_sig_id;
                                }
                            }
                            n = n.wrapping_add(1u32);
                        }
                    }
                }
            }
        }
    }
}

// asCScriptEngine::RemoveFuncdef

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine13RemoveFuncdefEP14asCFuncdefType")]
pub(crate) unsafe extern "C" fn as_c_script_engine_remove_funcdef(this: Ptr, mut funcdef: Ptr) {
    unsafe {
        array::Array::<Ptr>::remove_value(
            this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
            (&raw mut funcdef).cast::<u8>(),
        );
    }
}

// asCScriptEngine::RegisterFuncdef

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine15RegisterFuncdefEPKc")]
unsafe extern "C" fn as_c_script_engine_register_funcdef(this: Ptr, mut decl: Ptr) -> i32 {
    unsafe {
        if decl.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_ARG,
                c_text(c"RegisterFuncdef"),
                decl,
                null_mut::<u8>(),
            );
        }
        // Parse the function declaration
        let mut func: Ptr = {
            let placement = as_memory::allocate(344u64);
            ffi::init_as_c_script_function(placement, this, null_mut::<u8>(), AS_FUNC_FUNCDEF);
            placement
        };
        if func.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_OUT_OF_MEMORY,
                c_text(c"RegisterFuncdef"),
                decl,
                null_mut::<u8>(),
            );
        }
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        let mut parent_class: Ptr = null_mut::<u8>();
        let mut r: i32 = super::as_builder::as_c_builder_parse_function_declaration(
            bld,
            null_mut::<u8>(),
            decl,
            func,
            false,
            null_mut::<u8>(),
            null_mut::<u8>(),
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            null_mut::<u8>(),
            (&raw mut parent_class).cast::<u8>(),
        );
        if (r < 0i32) {
            // Set as dummy function before deleting
            *func.add(AS_C_SCRIPT_FUNCTION_FUNC_TYPE).cast::<i32>() = AS_FUNC_DUMMY;
            {
                let mut tmp: Ptr = func;
                super::dynamic::release_function(func);
                as_memory::release(tmp);
            }
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_DECLARATION,
                c_text(c"RegisterFuncdef"),
                decl,
                null_mut::<u8>(),
            );
        }
        // Check name conflicts
        r = super::as_builder::as_c_builder_check_name_conflict(
            bld,
            super::as_string::address(func.add(AS_C_SCRIPT_FUNCTION_NAME)),
            null_mut::<u8>(),
            null_mut::<u8>(),
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
        );
        if (r < 0i32) {
            {
                let mut tmp_2: Ptr = func;
                super::dynamic::release_function(func);
                as_memory::release(tmp_2);
            }
            return self::as_c_script_engine_config_error(
                this,
                AS_NAME_TAKEN,
                c_text(c"RegisterFuncdef"),
                decl,
                null_mut::<u8>(),
            );
        }
        *func.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
            self::as_c_script_engine_get_next_script_function_id(this);
        self::as_c_script_engine_add_script_function(this, func);
        let mut fdt: Ptr = {
            let placement = as_memory::allocate(136u64);
            ffi::init_as_c_funcdef_type(placement, this, func);
            placement
        };
        array::Array::<Ptr>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
            (&raw mut fdt).cast::<u8>(),
        );
        array::Array::<Ptr>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS),
            (&raw mut fdt).cast::<u8>(),
        );
        {
            let mut tmp_3 =
                std::pin::pin!(Storage::<32>::new(Some(super::map::Qualified::destroy)));
            super::map::Map::<super::map::Qualified, Ptr>::insert(
                this.add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES),
                tmp_3.create(|dst| {
                    super::map::Qualified::init_pair(
                        dst,
                        *fdt.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                        fdt.add(AS_C_TYPE_INFO_NAME),
                    );
                }),
                (&raw mut fdt).cast::<u8>(),
            );
        }
        array::Array::<Ptr>::push_last(
            (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>())
                .add(AS_C_CONFIG_GROUP_TYPES),
            (&raw mut fdt).cast::<u8>(),
        );
        if (!parent_class.is_null()) {
            array::Array::<Ptr>::push_last(
                parent_class.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS),
                (&raw mut fdt).cast::<u8>(),
            );
            *fdt.add(AS_C_FUNCDEF_TYPE_PARENT_CLASS).cast::<Ptr>() = parent_class;
            // Check if the method restricts that use of the template to value types or reference types
            if ((*parent_class.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE) != 0u32) {
                r = self::as_c_script_engine_set_template_restrictions(
                    this,
                    parent_class,
                    func,
                    c_text(c"RegisterFuncdef"),
                    decl,
                );
                if (r < 0i32) {
                    return r;
                }
            }
        }
        // If parameter type from other groups are used, add references
        super::as_configgroup::as_c_config_group_add_references_for_func(
            *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>(),
            this,
            func,
        );
        // Return the type id as success
        {
            let mut tmp_4 = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            self::as_c_script_engine_get_type_id_from_data_type(
                this,
                tmp_4.create(|dst| {
                    super::as_datatype::named(dst, fdt, false);
                }),
            )
        }
    }
}

// asCScriptEngine::GetFuncdefCount

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine15GetFuncdefCountEv")]
unsafe extern "C" fn as_c_script_engine_get_funcdef_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS)) }
}

// asCScriptEngine::GetFuncdefByIndex

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine17GetFuncdefByIndexEj")]
unsafe extern "C" fn as_c_script_engine_get_funcdef_by_index(this: Ptr, mut index: u32) -> Ptr {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS))) {
            return null_mut::<u8>();
        }
        *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS), index))
            .cast::<Ptr>()
    }
}

// asCScriptEngine::FindMatchingFuncdef

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine19FindMatchingFuncdefEP17asCScriptFunctionP9asCModule")]
pub(crate) unsafe extern "C" fn as_c_script_engine_find_matching_funcdef(
    this: Ptr,
    mut func: Ptr,
    mut module: Ptr,
) -> Ptr {
    unsafe {
        let mut func_def: Ptr = *func.add(AS_C_SCRIPT_FUNCTION_FUNCDEF_TYPE).cast::<Ptr>();
        if func_def.is_null() {
            // Check if there is any matching funcdefs already in the engine that can be reused
            {
                let mut n: u32 = (0i32 as u32);
                'cycle_1: while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS))) {
                    'body_1: {
                        if (super::as_scriptfunction::as_c_script_function_is_signature_except_name_equal(
                            *((*(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
                                n,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_FUNCDEF_TYPE_FUNCDEF))
                            .cast::<Ptr>(),
                            func,
                        )) {
                            if (super::dispatch::c_script_function_is_shared(func)
                                && !(super::dispatch::c_script_function_is_shared(
                                    *((*(array::Array::<Ptr>::at(
                                        this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
                                        n,
                                    ))
                                    .cast::<Ptr>())
                                    .add(AS_C_FUNCDEF_TYPE_FUNCDEF))
                                    .cast::<Ptr>(),
                                )))
                            {
                                break 'body_1;
                            }
                            func_def = *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
                                n,
                            ))
                            .cast::<Ptr>();
                            break 'cycle_1;
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
        }
        if func_def.is_null() {
            // Create a matching funcdef
            let mut fd: Ptr = {
                let placement = as_memory::allocate(344u64);
                ffi::init_as_c_script_function(placement, this, null_mut::<u8>(), AS_FUNC_FUNCDEF);
                placement
            };
            super::as_string::assign_copy(
                fd.add(AS_C_SCRIPT_FUNCTION_NAME),
                func.add(AS_C_SCRIPT_FUNCTION_NAME),
            );
            *fd.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>() =
                *func.add(AS_C_SCRIPT_FUNCTION_NAME_SPACE).cast::<Ptr>();
            super::as_scriptfunction::set_trait::<128>(
                fd,
                super::dispatch::c_script_function_is_shared(func),
            );
            super::as_datatype::as_c_data_type_assign(
                fd.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
                func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            );
            array::Array::<array::DataType>::assign(
                fd.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
            );
            array::Array::<u32>::assign(
                fd.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
                func.add(AS_C_SCRIPT_FUNCTION_IN_OUT_FLAGS),
            );
            func_def = {
                let placement = as_memory::allocate(136u64);
                ffi::init_as_c_funcdef_type(placement, this, fd);
                placement
            };
            array::Array::<Ptr>::push_last(
                this.add(AS_C_SCRIPT_ENGINE_FUNC_DEFS),
                (&raw mut func_def).cast::<u8>(),
            );
            *fd.add(AS_C_SCRIPT_FUNCTION_ID).cast::<i32>() =
                self::as_c_script_engine_get_next_script_function_id(this);
            self::as_c_script_engine_add_script_function(this, fd);
            if (!module.is_null()) {
                // Add the new funcdef to the module so it will
                // be available when saving the bytecode
                *func_def.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() = module;
                array::Array::<Ptr>::push_last(
                    module.add(AS_C_MODULE_FUNC_DEFS),
                    (&raw mut func_def).cast::<u8>(),
                );
            }
        }
        if (((!func_def.is_null() && !module.is_null())
            && !(*func_def.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>()).is_null())
            && (*func_def.add(AS_C_TYPE_INFO_MODULE).cast::<Ptr>() != module))
        {
            // Unless this is a registered funcDef the returned funcDef must
            // be stored as part of the module for saving/loading bytecode
            if (!(array::Array::<Ptr>::exists(
                module.add(AS_C_MODULE_FUNC_DEFS),
                (&raw mut func_def).cast::<u8>(),
            ))) {
                array::Array::<Ptr>::push_last(
                    module.add(AS_C_MODULE_FUNC_DEFS),
                    (&raw mut func_def).cast::<u8>(),
                );
                super::dispatch::c_type_info_add_ref_internal(func_def);
            }
        }
        func_def
    }
}

// asCScriptEngine::RegisterTypedef

// interface
// TODO: typedef: Accept complex types for the typedefs
#[unsafe(export_name = "_ZN15asCScriptEngine15RegisterTypedefEPKcS1_")]
unsafe extern "C" fn as_c_script_engine_register_typedef(
    this: Ptr,
    mut type_value: Ptr,
    mut decl: Ptr,
) -> i32 {
    unsafe {
        if type_value.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_NAME,
                c_text(c"RegisterTypedef"),
                type_value,
                decl,
            );
        }
        // Verify if the name has been registered as a type already
        // TODO: Must check against registered funcdefs too
        if ({
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            !(self::as_c_script_engine_get_registered_type(
                this,
                tmp.create(|dst| {
                    super::as_string::from_c(dst, type_value);
                }),
                *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            ))
            .is_null()
        }) {
            return AS_ALREADY_REGISTERED;
        }
        // Grab the data type
        let mut token_len: u64 = 0u64;
        let mut token: u32 = 0u32;
        let mut data_type_storage =
            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let data_type = data_type_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        // Create the data type
        token = as_tokenizer::read(
            this.add(AS_C_SCRIPT_ENGINE_TOK),
            decl,
            super::records::length(decl),
            (&raw mut token_len).cast::<u8>(),
        );
        'choice_1: {
            match (token as i32) {
                key if key == (TT_BOOL as i32)
                    || key == (TT_INT as i32)
                    || key == (TT_INT8 as i32)
                    || key == (TT_INT16 as i32)
                    || key == (TT_INT64 as i32)
                    || key == (TT_U_INT as i32)
                    || key == (TT_U_INT8 as i32)
                    || key == (TT_U_INT16 as i32)
                    || key == (TT_U_INT64 as i32)
                    || key == (TT_FLOAT as i32)
                    || key == (TT_DOUBLE as i32) =>
                {
                    if (super::records::length(decl) != token_len) {
                        return self::as_c_script_engine_config_error(
                            this,
                            AS_INVALID_TYPE,
                            c_text(c"RegisterTypedef"),
                            type_value,
                            decl,
                        );
                    }
                }
                _ => {
                    return self::as_c_script_engine_config_error(
                        this,
                        AS_INVALID_TYPE,
                        c_text(c"RegisterTypedef"),
                        type_value,
                        decl,
                    );
                }
            }
        }
        {
            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            super::as_datatype::as_c_data_type_assign(
                data_type,
                tmp_2.create(|dst| {
                    super::as_datatype::primitive(dst, token, false);
                }),
            );
        }
        // Make sure the name is not a reserved keyword
        token = as_tokenizer::read(
            this.add(AS_C_SCRIPT_ENGINE_TOK),
            type_value,
            super::records::length(type_value),
            (&raw mut token_len).cast::<u8>(),
        );
        if (((token as i32) != (TT_IDENTIFIER as i32))
            || (super::records::length(type_value) != token_len))
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_NAME,
                c_text(c"RegisterTypedef"),
                type_value,
                decl,
            );
        }
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        let mut r: i32 = super::as_builder::as_c_builder_check_name_conflict(
            bld,
            type_value,
            null_mut::<u8>(),
            null_mut::<u8>(),
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
        );
        if (r < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                AS_NAME_TAKEN,
                c_text(c"RegisterTypedef"),
                type_value,
                decl,
            );
        }
        // Put the data type in the list
        let mut td: Ptr = {
            let placement = as_memory::allocate(144u64);
            super::dynamic::make_typedef(placement, this);
            placement
        };
        if td.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_OUT_OF_MEMORY,
                c_text(c"RegisterTypedef"),
                type_value,
                decl,
            );
        }
        *td.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() = AS_OBJ_TYPEDEF;
        *td.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() =
            super::as_datatype::as_c_data_type_get_size_in_memory_bytes(data_type);
        super::as_string::assign_c(td.add(AS_C_TYPE_INFO_NAME), type_value);
        *td.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() =
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>();
        super::as_datatype::as_c_data_type_assign(
            td.add(AS_C_TYPEDEF_TYPE_ALIAS_FOR_TYPE),
            data_type,
        );
        {
            let mut tmp_3 =
                std::pin::pin!(Storage::<32>::new(Some(super::map::Qualified::destroy)));
            super::map::Map::<super::map::Qualified, Ptr>::insert(
                this.add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES),
                tmp_3.create(|dst| {
                    super::map::Qualified::init_pair(
                        dst,
                        *td.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                        td.add(AS_C_TYPE_INFO_NAME),
                    );
                }),
                (&raw mut td).cast::<u8>(),
            );
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS),
            (&raw mut td).cast::<u8>(),
        );
        array::Array::<Ptr>::push_last(
            (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>())
                .add(AS_C_CONFIG_GROUP_TYPES),
            (&raw mut td).cast::<u8>(),
        );
        super::dispatch::c_script_engine_get_type_id_by_decl(this, type_value)
    }
}

// asCScriptEngine::GetTypedefCount

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine15GetTypedefCountEv")]
unsafe extern "C" fn as_c_script_engine_get_typedef_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS)) }
}

// asCScriptEngine::GetTypedefByIndex

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine17GetTypedefByIndexEj")]
unsafe extern "C" fn as_c_script_engine_get_typedef_by_index(this: Ptr, mut index: u32) -> Ptr {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS))) {
            return null_mut::<u8>();
        }
        *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS), index))
            .cast::<Ptr>()
    }
}

// asCScriptEngine::RegisterEnum

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine12RegisterEnumEPKc")]
unsafe extern "C" fn as_c_script_engine_register_enum(this: Ptr, mut name: Ptr) -> i32 {
    unsafe {
        // Check the name
        if name.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_NAME,
                c_text(c"RegisterEnum"),
                name,
                null_mut::<u8>(),
            );
        }
        // Verify if the name has been registered as a type already
        if ({
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            !(self::as_c_script_engine_get_registered_type(
                this,
                tmp.create(|dst| {
                    super::as_string::from_c(dst, name);
                }),
                *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            ))
            .is_null()
        }) {
            return AS_ALREADY_REGISTERED;
        }
        // Use builder to parse the datatype
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        let mut old_msg_callback: bool = *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>();
        *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>() = false;
        let mut r: i32 = super::as_builder::as_c_builder_parse_data_type(
            bld,
            name,
            dt,
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            false,
        );
        *this.add(AS_C_SCRIPT_ENGINE_MSG_CALLBACK).cast::<bool>() = old_msg_callback;
        if (r >= 0i32) {
            // If it is not in the defaultNamespace then the type was successfully parsed because
            // it is declared in a parent namespace which shouldn't be treated as an error
            if (!super::as_datatype::info(dt).is_null()
                && (*super::as_datatype::info(dt)
                    .add(AS_C_TYPE_INFO_NAME_SPACE)
                    .cast::<Ptr>()
                    == *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>()))
            {
                return self::as_c_script_engine_config_error(
                    this,
                    AS_ERROR,
                    c_text(c"RegisterEnum"),
                    name,
                    null_mut::<u8>(),
                );
            }
        }
        // Make sure the name is not a reserved keyword
        let mut token_len: u64 = 0u64;
        let mut token: i32 = (as_tokenizer::read(
            this.add(AS_C_SCRIPT_ENGINE_TOK),
            name,
            super::records::length(name),
            (&raw mut token_len).cast::<u8>(),
        ) as i32);
        if ((token != (TT_IDENTIFIER as i32)) || (super::records::length(name) != token_len)) {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_NAME,
                c_text(c"RegisterEnum"),
                name,
                null_mut::<u8>(),
            );
        }
        r = super::as_builder::as_c_builder_check_name_conflict(
            bld,
            name,
            null_mut::<u8>(),
            null_mut::<u8>(),
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
        );
        if (r < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                AS_NAME_TAKEN,
                c_text(c"RegisterEnum"),
                name,
                null_mut::<u8>(),
            );
        }
        let mut st: Ptr = {
            let placement = as_memory::allocate(152u64);
            super::dynamic::make_enum(placement, this);
            placement
        };
        if st.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_OUT_OF_MEMORY,
                c_text(c"RegisterEnum"),
                name,
                null_mut::<u8>(),
            );
        }
        let mut data_type_storage =
            std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let data_type = data_type_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        {
            let mut tmp_2 = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            tmp_2.create(|dst| {
                super::as_datatype::primitive(dst, TT_INT, false);
            });
        }
        *st.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() =
            (((AS_OBJ_ENUM as i32) | (AS_OBJ_SHARED as i32)) as u32);
        *st.add(AS_C_TYPE_INFO_SIZE).cast::<i32>() = 4i32;
        super::as_string::assign_c(st.add(AS_C_TYPE_INFO_NAME), name);
        *st.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>() =
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>();
        {
            let mut tmp_3 =
                std::pin::pin!(Storage::<32>::new(Some(super::map::Qualified::destroy)));
            super::map::Map::<super::map::Qualified, Ptr>::insert(
                this.add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES),
                tmp_3.create(|dst| {
                    super::map::Qualified::init_pair(
                        dst,
                        *st.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                        st.add(AS_C_TYPE_INFO_NAME),
                    );
                }),
                (&raw mut st).cast::<u8>(),
            );
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS),
            (&raw mut st).cast::<u8>(),
        );
        array::Array::<Ptr>::push_last(
            (*this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>())
                .add(AS_C_CONFIG_GROUP_TYPES),
            (&raw mut st).cast::<u8>(),
        );
        super::dispatch::c_script_engine_get_type_id_by_decl(this, name)
    }
}

// asCScriptEngine::RegisterEnumValue

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine17RegisterEnumValueEPKcS1_i")]
unsafe extern "C" fn as_c_script_engine_register_enum_value(
    this: Ptr,
    mut type_name: Ptr,
    mut value_name: Ptr,
    mut value: i32,
) -> i32 {
    unsafe {
        // Verify that the correct config group is used
        if super::as_configgroup::as_c_config_group_find_type(
            *this.add(AS_C_SCRIPT_ENGINE_CURRENT_GROUP).cast::<Ptr>(),
            type_name,
        )
        .is_null()
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_WRONG_CONFIG_GROUP,
                c_text(c"RegisterEnumValue"),
                type_name,
                value_name,
            );
        }
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            super::as_datatype::init(dst);
        });
        let mut r: i32 = 0i32;
        let mut bld_storage = std::pin::pin!(Storage::<496>::new(Some(
            super::as_builder::dispose_as_c_builder
        )));
        let bld = bld_storage.create(|dst| {
            super::as_builder::construct_as_c_builder(dst, this, null_mut::<u8>());
        });
        r = super::as_builder::as_c_builder_parse_data_type(
            bld,
            type_name,
            dt,
            *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>(),
            false,
        );
        if (r < 0i32) {
            return self::as_c_script_engine_config_error(
                this,
                r,
                c_text(c"RegisterEnumValue"),
                type_name,
                value_name,
            );
        }
        // Store the enum value
        let mut ot: Ptr = super::as_typeinfo::cast_to_enum_type(super::as_datatype::info(dt));
        if ot.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_TYPE,
                c_text(c"RegisterEnumValue"),
                type_name,
                value_name,
            );
        }
        if value_name.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_NAME,
                c_text(c"RegisterEnumValue"),
                type_name,
                value_name,
            );
        }
        let mut token_len: u32 = (0i32 as u32);
        let mut token_class: u32 = super::dispatch::c_script_engine_parse_token(
            this,
            value_name,
            (0i32 as u64),
            (&raw mut token_len).cast::<u8>(),
        );
        if (((token_class as i32) != (AS_TC_IDENTIFIER as i32))
            || ((token_len as u64) != super::records::length(value_name)))
        {
            return self::as_c_script_engine_config_error(
                this,
                AS_INVALID_NAME,
                c_text(c"RegisterEnumValue"),
                type_name,
                value_name,
            );
        }
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(ot.add(AS_C_ENUM_TYPE_ENUM_VALUES))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(ot.add(AS_C_ENUM_TYPE_ENUM_VALUES), n))
                            .cast::<Ptr>())
                        .add(AS_S_ENUM_VALUE_NAME),
                        value_name,
                    )) {
                        return self::as_c_script_engine_config_error(
                            this,
                            AS_ALREADY_REGISTERED,
                            c_text(c"RegisterEnumValue"),
                            type_name,
                            value_name,
                        );
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        let mut e: Ptr = {
            let placement = as_memory::allocate(32u64);
            super::records::named::<32, 0>(placement);
            placement
        };
        if e.is_null() {
            return self::as_c_script_engine_config_error(
                this,
                AS_OUT_OF_MEMORY,
                c_text(c"RegisterEnumValue"),
                type_name,
                value_name,
            );
        }
        super::as_string::assign_c(e.add(AS_S_ENUM_VALUE_NAME), value_name);
        *e.add(AS_S_ENUM_VALUE_VALUE).cast::<i32>() = value;
        array::Array::<Ptr>::push_last(
            ot.add(AS_C_ENUM_TYPE_ENUM_VALUES),
            (&raw mut e).cast::<u8>(),
        );
        AS_SUCCESS
    }
}

// asCScriptEngine::GetEnumCount

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine12GetEnumCountEv")]
unsafe extern "C" fn as_c_script_engine_get_enum_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS)) }
}

// asCScriptEngine::GetEnumByIndex

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine14GetEnumByIndexEj")]
unsafe extern "C" fn as_c_script_engine_get_enum_by_index(this: Ptr, mut index: u32) -> Ptr {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS))) {
            return null_mut::<u8>();
        }
        *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS), index))
            .cast::<Ptr>()
    }
}

// asCScriptEngine::GetObjectTypeCount

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine18GetObjectTypeCountEv")]
unsafe extern "C" fn as_c_script_engine_get_object_type_count(this: Ptr) -> u32 {
    unsafe { array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES)) }
}

// asCScriptEngine::GetObjectTypeByIndex

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine20GetObjectTypeByIndexEj")]
unsafe extern "C" fn as_c_script_engine_get_object_type_by_index(this: Ptr, mut index: u32) -> Ptr {
    unsafe {
        if (index >= array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES))) {
            return null_mut::<u8>();
        }
        *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES), index))
            .cast::<Ptr>()
    }
}

// asCScriptEngine::GetTypeInfoByName

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine17GetTypeInfoByNameEPKc")]
unsafe extern "C" fn as_c_script_engine_get_type_info_by_name(this: Ptr, mut name: Ptr) -> Ptr {
    unsafe {
        let mut ns: Ptr = *this.add(AS_C_SCRIPT_ENGINE_DEFAULT_NAMESPACE).cast::<Ptr>();
        while (!ns.is_null()) {
            // Check the object types
            {
                let mut n: u32 = (0i32 as u32);
                while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES))) {
                    {
                        if (super::as_string::eq_c(
                            (*(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES),
                                n,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_NAME),
                            name,
                        ) && (*((*(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME_SPACE))
                        .cast::<Ptr>()
                            == ns))
                        {
                            return *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES),
                                n,
                            ))
                            .cast::<Ptr>();
                        }
                    }
                    n = n.wrapping_add(1u32);
                }
            }
            // Perhaps it is a template type? In this case
            // the returned type will be the generic type
            {
                let mut n_2: u32 = (0i32 as u32);
                while (n_2
                    < array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES)))
                {
                    {
                        if (super::as_string::eq_c(
                            (*(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES),
                                n_2,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_NAME),
                            name,
                        ) && (*((*(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES),
                            n_2,
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME_SPACE))
                        .cast::<Ptr>()
                            == ns))
                        {
                            return *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES),
                                n_2,
                            ))
                            .cast::<Ptr>();
                        }
                    }
                    n_2 = n_2.wrapping_add(1u32);
                }
            }
            // Check the enum types
            {
                let mut n_3: u32 = (0i32 as u32);
                while (n_3 < array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS))) {
                    {
                        if (super::as_string::eq_c(
                            (*(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS),
                                n_3,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_NAME),
                            name,
                        ) && (*((*(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS),
                            n_3,
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME_SPACE))
                        .cast::<Ptr>()
                            == ns))
                        {
                            return *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS),
                                n_3,
                            ))
                            .cast::<Ptr>();
                        }
                    }
                    n_3 = n_3.wrapping_add(1u32);
                }
            }
            // Check the typedefs
            {
                let mut n_4: u32 = (0i32 as u32);
                while (n_4 < array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS))) {
                    {
                        if (super::as_string::eq_c(
                            (*(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS),
                                n_4,
                            ))
                            .cast::<Ptr>())
                            .add(AS_C_TYPE_INFO_NAME),
                            name,
                        ) && (*((*(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS),
                            n_4,
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME_SPACE))
                        .cast::<Ptr>()
                            == ns))
                        {
                            return *(array::Array::<Ptr>::at(
                                this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS),
                                n_4,
                            ))
                            .cast::<Ptr>();
                        }
                    }
                    n_4 = n_4.wrapping_add(1u32);
                }
            }
            // Recursively search parent namespace
            ns = self::as_c_script_engine_get_parent_name_space(this, ns);
        }
        null_mut::<u8>()
    }
}

// asCScriptEngine::GetTypeInfoById

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine15GetTypeInfoByIdEi")]
unsafe extern "C" fn as_c_script_engine_get_type_info_by_id(this: Ptr, mut type_id: i32) -> Ptr {
    unsafe {
        let mut dt_storage = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
        let dt = dt_storage.create(|dst| {
            self::as_c_script_engine_get_data_type_from_type_id(dst, this, type_id);
        });
        // Is the type id valid?
        if (!super::as_datatype::as_c_data_type_is_valid(dt)) {
            return null_mut::<u8>();
        }
        super::as_datatype::info(dt)
    }
}

// asCScriptEngine::GetFunctionById

// interface
#[unsafe(export_name = "_ZNK15asCScriptEngine15GetFunctionByIdEi")]
unsafe extern "C" fn as_c_script_engine_get_function_by_id(this: Ptr, mut func_id: i32) -> Ptr {
    unsafe { self::as_c_script_engine_get_script_function(this, func_id) }
}

// asCScriptEngine::IsTemplateType

// internal
#[unsafe(export_name = "_ZNK15asCScriptEngine14IsTemplateTypeEPKc")]
pub(crate) unsafe extern "C" fn as_c_script_engine_is_template_type(
    this: Ptr,
    mut name: Ptr,
) -> bool {
    unsafe {
        // Only look in the list of template types (not instance types)
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES))) {
                {
                    let mut type_value: Ptr = *(array::Array::<Ptr>::at(
                        this.add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES),
                        n,
                    ))
                    .cast::<Ptr>();
                    if (!type_value.is_null()
                        && super::as_string::eq_c(type_value.add(AS_C_TYPE_INFO_NAME), name))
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

// asCScriptEngine::GetScriptSectionNameIndex

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine25GetScriptSectionNameIndexEPKc")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_script_section_name_index(
    this: Ptr,
    mut name: Ptr,
) -> i32 {
    unsafe {
        super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        // Store the script section names for future reference
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES))) {
                {
                    if (super::as_string::cmp_c(
                        *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES),
                            n,
                        ))
                        .cast::<Ptr>(),
                        name,
                    ) == 0i32)
                    {
                        super::as_thread::release_write(
                            this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return (n as i32);
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        let mut str_value: Ptr = {
            let placement = as_memory::allocate(24u64);
            super::as_string::from_c(placement, name);
            placement
        };
        if (!str_value.is_null()) {
            array::Array::<Ptr>::push_last(
                this.add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES),
                (&raw mut str_value).cast::<u8>(),
            );
        }
        let mut r: i32 = ((array::get_length(this.add(AS_C_SCRIPT_ENGINE_SCRIPT_SECTION_NAMES)))
            .wrapping_sub(1i32 as u32) as i32);
        super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        r
    }
}

// asCScriptEngine::SetEngineUserDataCleanupCallback

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine32SetEngineUserDataCleanupCallbackEPFvP15asIScriptEngineEm")]
unsafe extern "C" fn as_c_script_engine_set_engine_user_data_cleanup_callback(
    this: Ptr,
    mut callback: Ptr,
    mut type_value: u64,
) {
    unsafe {
        super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CLEAN_ENGINE_FUNCS))) {
                {
                    if (*((super::array::raw_at::<16>(
                        this.add(AS_C_SCRIPT_ENGINE_CLEAN_ENGINE_FUNCS),
                        n,
                    ))
                    .add(S_ENGINE_CLEAN_TYPE))
                    .cast::<u64>()
                        == type_value)
                    {
                        *((super::array::raw_at::<16>(
                            this.add(AS_C_SCRIPT_ENGINE_CLEAN_ENGINE_FUNCS),
                            n,
                        ))
                        .add(S_ENGINE_CLEAN_CLEAN_FUNC))
                        .cast::<Ptr>() = callback;
                        super::as_thread::release_write(
                            this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        let mut otc_storage = std::pin::pin!(Storage::<16>::new(None));
        let otc = otc_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(S_ENGINE_CLEAN_TYPE).cast::<u64>() = type_value;
                *dst.add(S_ENGINE_CLEAN_CLEAN_FUNC).cast::<Ptr>() = callback;
            };
        });
        super::array::Array::<super::array::Record<16>>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_CLEAN_ENGINE_FUNCS),
            otc,
        );
        super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
    }
}

// asCScriptEngine::SetModuleUserDataCleanupCallback

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine32SetModuleUserDataCleanupCallbackEPFvP15asIScriptModuleEm")]
unsafe extern "C" fn as_c_script_engine_set_module_user_data_cleanup_callback(
    this: Ptr,
    mut callback: Ptr,
    mut type_value: u64,
) {
    unsafe {
        super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS))) {
                {
                    if (*((super::array::raw_at::<16>(
                        this.add(AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS),
                        n,
                    ))
                    .add(S_MODULE_CLEAN_TYPE))
                    .cast::<u64>()
                        == type_value)
                    {
                        *((super::array::raw_at::<16>(
                            this.add(AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS),
                            n,
                        ))
                        .add(S_MODULE_CLEAN_CLEAN_FUNC))
                        .cast::<Ptr>() = callback;
                        super::as_thread::release_write(
                            this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        let mut otc_storage = std::pin::pin!(Storage::<16>::new(None));
        let otc = otc_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(S_MODULE_CLEAN_TYPE).cast::<u64>() = type_value;
                *dst.add(S_MODULE_CLEAN_CLEAN_FUNC).cast::<Ptr>() = callback;
            };
        });
        super::array::Array::<super::array::Record<16>>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_CLEAN_MODULE_FUNCS),
            otc,
        );
        super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
    }
}

// asCScriptEngine::SetContextUserDataCleanupCallback

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine33SetContextUserDataCleanupCallbackEPFvP16asIScriptContextEm")]
unsafe extern "C" fn as_c_script_engine_set_context_user_data_cleanup_callback(
    this: Ptr,
    mut callback: Ptr,
    mut type_value: u64,
) {
    unsafe {
        super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CLEAN_CONTEXT_FUNCS))) {
                {
                    if (*((super::array::raw_at::<16>(
                        this.add(AS_C_SCRIPT_ENGINE_CLEAN_CONTEXT_FUNCS),
                        n,
                    ))
                    .add(S_CONTEXT_CLEAN_TYPE))
                    .cast::<u64>()
                        == type_value)
                    {
                        *((super::array::raw_at::<16>(
                            this.add(AS_C_SCRIPT_ENGINE_CLEAN_CONTEXT_FUNCS),
                            n,
                        ))
                        .add(S_CONTEXT_CLEAN_CLEAN_FUNC))
                        .cast::<Ptr>() = callback;
                        super::as_thread::release_write(
                            this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        let mut otc_storage = std::pin::pin!(Storage::<16>::new(None));
        let otc = otc_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(S_CONTEXT_CLEAN_TYPE).cast::<u64>() = type_value;
                *dst.add(S_CONTEXT_CLEAN_CLEAN_FUNC).cast::<Ptr>() = callback;
            };
        });
        super::array::Array::<super::array::Record<16>>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_CLEAN_CONTEXT_FUNCS),
            otc,
        );
        super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
    }
}

// asCScriptEngine::SetFunctionUserDataCleanupCallback

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine34SetFunctionUserDataCleanupCallbackEPFvP17asIScriptFunctionEm")]
unsafe extern "C" fn as_c_script_engine_set_function_user_data_cleanup_callback(
    this: Ptr,
    mut callback: Ptr,
    mut type_value: u64,
) {
    unsafe {
        super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS))) {
                {
                    if (*((super::array::raw_at::<16>(
                        this.add(AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS),
                        n,
                    ))
                    .add(S_FUNCTION_CLEAN_TYPE))
                    .cast::<u64>()
                        == type_value)
                    {
                        *((super::array::raw_at::<16>(
                            this.add(AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS),
                            n,
                        ))
                        .add(S_FUNCTION_CLEAN_CLEAN_FUNC))
                        .cast::<Ptr>() = callback;
                        super::as_thread::release_write(
                            this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        let mut otc_storage = std::pin::pin!(Storage::<16>::new(None));
        let otc = otc_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(S_FUNCTION_CLEAN_TYPE).cast::<u64>() = type_value;
                *dst.add(S_FUNCTION_CLEAN_CLEAN_FUNC).cast::<Ptr>() = callback;
            };
        });
        super::array::Array::<super::array::Record<16>>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_CLEAN_FUNCTION_FUNCS),
            otc,
        );
        super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
    }
}

// asCScriptEngine::SetTypeInfoUserDataCleanupCallback

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine34SetTypeInfoUserDataCleanupCallbackEPFvP11asITypeInfoEm")]
unsafe extern "C" fn as_c_script_engine_set_type_info_user_data_cleanup_callback(
    this: Ptr,
    mut callback: Ptr,
    mut type_value: u64,
) {
    unsafe {
        super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS))) {
                {
                    if (*((super::array::raw_at::<16>(
                        this.add(AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS),
                        n,
                    ))
                    .add(S_TYPE_INFO_CLEAN_TYPE))
                    .cast::<u64>()
                        == type_value)
                    {
                        *((super::array::raw_at::<16>(
                            this.add(AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS),
                            n,
                        ))
                        .add(S_TYPE_INFO_CLEAN_CLEAN_FUNC))
                        .cast::<Ptr>() = callback;
                        super::as_thread::release_write(
                            this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        let mut otc_storage = std::pin::pin!(Storage::<16>::new(None));
        let otc = otc_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(S_TYPE_INFO_CLEAN_TYPE).cast::<u64>() = type_value;
                *dst.add(S_TYPE_INFO_CLEAN_CLEAN_FUNC).cast::<Ptr>() = callback;
            };
        });
        super::array::Array::<super::array::Record<16>>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_CLEAN_TYPE_INFO_FUNCS),
            otc,
        );
        super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
    }
}

// asCScriptEngine::SetScriptObjectUserDataCleanupCallback

// interface
#[unsafe(export_name = "_ZN15asCScriptEngine38SetScriptObjectUserDataCleanupCallbackEPFvP15asIScriptObjectEm")]
unsafe extern "C" fn as_c_script_engine_set_script_object_user_data_cleanup_callback(
    this: Ptr,
    mut callback: Ptr,
    mut type_value: u64,
) {
    unsafe {
        super::as_thread::exclusive(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_CLEAN_SCRIPT_OBJECT_FUNCS))) {
                {
                    if (*((super::array::raw_at::<16>(
                        this.add(AS_C_SCRIPT_ENGINE_CLEAN_SCRIPT_OBJECT_FUNCS),
                        n,
                    ))
                    .add(S_SCRIPT_OBJ_CLEAN_TYPE))
                    .cast::<u64>()
                        == type_value)
                    {
                        *((super::array::raw_at::<16>(
                            this.add(AS_C_SCRIPT_ENGINE_CLEAN_SCRIPT_OBJECT_FUNCS),
                            n,
                        ))
                        .add(S_SCRIPT_OBJ_CLEAN_CLEAN_FUNC))
                        .cast::<Ptr>() = callback;
                        super::as_thread::release_write(
                            this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK),
                        );
                        return;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        let mut soc_storage = std::pin::pin!(Storage::<16>::new(None));
        let soc = soc_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(S_SCRIPT_OBJ_CLEAN_TYPE).cast::<u64>() = type_value;
                *dst.add(S_SCRIPT_OBJ_CLEAN_CLEAN_FUNC).cast::<Ptr>() = callback;
            };
        });
        super::array::Array::<super::array::Record<16>>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_CLEAN_SCRIPT_OBJECT_FUNCS),
            soc,
        );
        super::as_thread::release_write(this.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK));
    }
}

// asCScriptEngine::GetListPatternType

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine18GetListPatternTypeEi")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_list_pattern_type(
    this: Ptr,
    mut list_pattern_func_id: i32,
) -> Ptr {
    unsafe {
        // Get the object type either from the constructor's object for value types
        // or from the factory's return type for reference types
        let mut ot: Ptr = *((*(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (list_pattern_func_id as u32),
        ))
        .cast::<Ptr>())
        .add(AS_C_SCRIPT_FUNCTION_OBJECT_TYPE))
        .cast::<Ptr>();
        if ot.is_null() {
            ot = super::as_typeinfo::cast_to_object_type(super::as_datatype::info(
                (*(array::Array::<Ptr>::at(
                    this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
                    (list_pattern_func_id as u32),
                ))
                .cast::<Ptr>())
                .add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE),
            ));
        }

        // Check if this object type already has a list pattern type
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_SCRIPT_ENGINE_LIST_PATTERN_TYPES))) {
                {
                    if (super::as_datatype::info(array::Array::<array::DataType>::at(
                        (*(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_LIST_PATTERN_TYPES),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                        (0i32 as u32),
                    )) == ot)
                    {
                        return *(array::Array::<Ptr>::at(
                            this.add(AS_C_SCRIPT_ENGINE_LIST_PATTERN_TYPES),
                            n,
                        ))
                        .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Create a new list pattern type for the given object type
        let mut lpt: Ptr = {
            let placement = as_memory::allocate(488u64);
            ffi::init_as_c_object_type(placement, this);
            placement
        };
        {
            let mut tmp = std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
            array::Array::<array::DataType>::push_last(
                lpt.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                tmp.create(|dst| {
                    super::as_datatype::named(dst, ot, false);
                }),
            );
        }
        *lpt.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() = AS_OBJ_LIST_PATTERN;
        array::Array::<Ptr>::push_last(
            this.add(AS_C_SCRIPT_ENGINE_LIST_PATTERN_TYPES),
            (&raw mut lpt).cast::<u8>(),
        );
        lpt
    }
}

// asCScriptEngine::DestroyList

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine11DestroyListEPhPK13asCObjectType")]
pub(crate) unsafe extern "C" fn as_c_script_engine_destroy_list(
    this: Ptr,
    mut buffer: Ptr,
    mut list_pattern_type: Ptr,
) {
    unsafe {
        // Get the list pattern from the listFactory function
        // TODO: runtime optimize: Store the used list factory in the listPatternType itself
        // TODO: runtime optimize: Keep a flag to indicate if there is really a need to free anything
        let mut ot: Ptr =
            super::as_typeinfo::cast_to_object_type(super::as_datatype::info(array::Array::<
                array::DataType,
            >::at(
                list_pattern_type.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES),
                (0i32 as u32),
            )));
        let mut list_factory: Ptr = *(array::Array::<Ptr>::at(
            this.add(AS_C_SCRIPT_ENGINE_SCRIPT_FUNCTIONS),
            (*ot.add(AS_C_OBJECT_TYPE_BEH)
                .add(AS_S_TYPE_BEHAVIOUR_LIST_FACTORY)
                .cast::<i32>() as u32),
        ))
        .cast::<Ptr>();

        let mut node: Ptr = *list_factory
            .add(AS_C_SCRIPT_FUNCTION_LIST_PATTERN)
            .cast::<Ptr>();
        self::as_c_script_engine_destroy_sub_list(
            this,
            (&raw mut buffer).cast::<u8>(),
            (&raw mut node).cast::<u8>(),
        );
    }
}

// asCScriptEngine::DestroySubList

// internal
#[unsafe(export_name = "_ZN15asCScriptEngine14DestroySubListERPhRP18asSListPatternNode")]
pub(crate) unsafe extern "C" fn as_c_script_engine_destroy_sub_list(
    this: Ptr,
    mut buffer: Ptr,
    mut node: Ptr,
) {
    unsafe {
        let mut count: i32 = 0i32;
        *node.cast::<Ptr>() =
            *((*node.cast::<Ptr>()).add(AS_S_LIST_PATTERN_NODE_NEXT)).cast::<Ptr>();
        while (!(*node.cast::<Ptr>()).is_null()) {
            if (((*((*node.cast::<Ptr>()).add(AS_S_LIST_PATTERN_NODE_TYPE)).cast::<u32>() as i32)
                == (AS_LPT_REPEAT as i32))
                || ((*((*node.cast::<Ptr>()).add(AS_S_LIST_PATTERN_NODE_TYPE)).cast::<u32>()
                    as i32)
                    == (AS_LPT_REPEAT_SAME as i32)))
            {
                // Align the offset to 4 bytes boundary
                if (((*buffer.cast::<Ptr>() as u64) & (3i32 as u64)) != 0u64) {
                    {
                        let place = buffer;
                        *place.cast::<Ptr>() = (*place.cast::<Ptr>()).wrapping_offset(
                            ((4i32 as u64)
                                .wrapping_sub((*buffer.cast::<Ptr>() as u64) & (3i32 as u64))
                                as isize),
                        );
                    };
                }
                // Determine how many times the pattern repeat
                count = (*(*buffer.cast::<Ptr>()).cast::<u32>() as i32);
                {
                    let place = buffer;
                    *place.cast::<Ptr>() = (*place.cast::<Ptr>()).wrapping_offset(4i32 as isize);
                };
                if (count == 0i32) {
                    // Skip the sub pattern that was expected to be repeated, otherwise
                    // we'll try to delete things that don't exist in the buffer
                    *node.cast::<Ptr>() =
                        *((*node.cast::<Ptr>()).add(AS_S_LIST_PATTERN_NODE_NEXT)).cast::<Ptr>();
                    if ((*((*node.cast::<Ptr>()).add(AS_S_LIST_PATTERN_NODE_TYPE)).cast::<u32>()
                        as i32)
                        == (AS_LPT_START as i32))
                    {
                        let mut sub_count: i32 = 1i32;
                        loop {
                            {
                                *node.cast::<Ptr>() = *((*node.cast::<Ptr>())
                                    .add(AS_S_LIST_PATTERN_NODE_NEXT))
                                .cast::<Ptr>();
                                if ((*((*node.cast::<Ptr>()).add(AS_S_LIST_PATTERN_NODE_TYPE))
                                    .cast::<u32>() as i32)
                                    == (AS_LPT_START as i32))
                                {
                                    sub_count = sub_count.wrapping_add(1i32);
                                } else {
                                    if ((*((*node.cast::<Ptr>()).add(AS_S_LIST_PATTERN_NODE_TYPE))
                                        .cast::<u32>()
                                        as i32)
                                        == (AS_LPT_END as i32))
                                    {
                                        sub_count = sub_count.wrapping_sub(1i32);
                                    }
                                }
                            }
                            if !(sub_count > 0i32) {
                                break;
                            }
                        }
                        return;
                    }
                }
            } else {
                if ((*((*node.cast::<Ptr>()).add(AS_S_LIST_PATTERN_NODE_TYPE)).cast::<u32>()
                    as i32)
                    == (AS_LPT_TYPE as i32))
                {
                    // If we're not in a repeat iteration, then only 1 value should be destroyed
                    if (count <= 0i32) {
                        count = 1i32;
                    }
                    let mut dt_storage =
                        std::pin::pin!(Storage::<24>::new(Some(super::as_datatype::destroy)));
                    let dt = dt_storage.create(|dst| {
                        super::as_datatype::init_from(
                            dst,
                            (*node.cast::<Ptr>()).add(AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE),
                        );
                    });
                    let mut is_var_type: bool =
                        ((super::as_datatype::token(dt) as i32) == (TT_QUESTION as i32));
                    while ({
                        let previous = count;
                        count = count.wrapping_sub(1i32);
                        previous
                    } != 0i32)
                    {
                        if is_var_type {
                            // Align the offset to 4 bytes boundary
                            if (((*buffer.cast::<Ptr>() as u64) & (3i32 as u64)) != 0u64) {
                                {
                                    let place = buffer;
                                    *place.cast::<Ptr>() = (*place.cast::<Ptr>()).wrapping_offset(
                                        ((4i32 as u64).wrapping_sub(
                                            ((*buffer.cast::<Ptr>() as u64) & (3i32 as u64)),
                                        ) as isize),
                                    );
                                };
                            }
                            let mut type_id: i32 = *(*buffer.cast::<Ptr>()).cast::<i32>();
                            {
                                let place = buffer;
                                *place.cast::<Ptr>() =
                                    (*place.cast::<Ptr>()).wrapping_offset(4i32 as isize);
                            };
                            {
                                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(
                                    super::as_datatype::destroy
                                )));
                                super::as_datatype::as_c_data_type_assign(
                                    dt,
                                    tmp.create(|dst| {
                                        self::as_c_script_engine_get_data_type_from_type_id(
                                            dst, this, type_id,
                                        );
                                    }),
                                );
                            }
                        }
                        let mut ti: Ptr = super::as_datatype::info(dt);
                        if (!ti.is_null()
                            && ((*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_ENUM)
                                == (0i32 as u32)))
                        {
                            // Free all instances of this type
                            if ((*ti.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_VALUE)
                                != 0u32)
                            {
                                let mut size: u32 = super::dispatch::c_type_info_get_size(ti);
                                // Align the offset to 4 bytes boundary
                                if ((size >= (4i32 as u32))
                                    && (((*buffer.cast::<Ptr>() as u64) & (3i32 as u64)) != 0u64))
                                {
                                    {
                                        let place = buffer;
                                        *place.cast::<Ptr>() = (*place.cast::<Ptr>())
                                            .wrapping_offset(
                                                ((4i32 as u64).wrapping_sub(
                                                    ((*buffer.cast::<Ptr>() as u64)
                                                        & (3i32 as u64)),
                                                )
                                                    as isize),
                                            );
                                    };
                                }
                                let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(ti);
                                if (!ot.is_null()
                                    && (*ot
                                        .add(AS_C_OBJECT_TYPE_BEH)
                                        .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                                        .cast::<i32>()
                                        != 0i32))
                                {
                                    {
                                        let mut n: u32 = (0i32 as u32);
                                        'cycle_4: while (n < size) {
                                            {
                                                if ((*(array_element::<1>(
                                                    *buffer.cast::<Ptr>(),
                                                    n as isize,
                                                ))
                                                .cast::<u8>()
                                                    as i32)
                                                    != 0i32)
                                                {
                                                    let mut ptr_2: Ptr = *buffer.cast::<Ptr>();
                                                    ffi::as_c_script_engine_call_object_method_3(
                                                        this,
                                                        ptr_2,
                                                        *ot.add(AS_C_OBJECT_TYPE_BEH)
                                                            .add(AS_S_TYPE_BEHAVIOUR_DESTRUCT)
                                                            .cast::<i32>(),
                                                    );
                                                    break 'cycle_4;
                                                }
                                            }
                                            n = n.wrapping_add(1u32);
                                        }
                                    }
                                }
                                // Advance the pointer in the buffer
                                {
                                    let place = buffer;
                                    *place.cast::<Ptr>() =
                                        (*place.cast::<Ptr>()).wrapping_offset(size as isize);
                                };
                            } else {
                                // Align the offset to 4 bytes boundary
                                if (((*buffer.cast::<Ptr>() as u64) & (3i32 as u64)) != 0u64) {
                                    {
                                        let place = buffer;
                                        *place.cast::<Ptr>() = (*place.cast::<Ptr>())
                                            .wrapping_offset(
                                                ((4i32 as u64).wrapping_sub(
                                                    ((*buffer.cast::<Ptr>() as u64)
                                                        & (3i32 as u64)),
                                                )
                                                    as isize),
                                            );
                                    };
                                }
                                // Call the release behaviour
                                // List handles are only aligned to a script word, even on 64-bit hosts.
                                let ptr_3 = (*buffer.cast::<Ptr>()).cast::<Ptr>().read_unaligned();
                                if (!ptr_3.is_null()) {
                                    super::dispatch::c_script_engine_release_script_object(
                                        this, ptr_3, ti,
                                    );
                                }
                                {
                                    let place = buffer;
                                    *place.cast::<Ptr>() = (*place.cast::<Ptr>())
                                        .wrapping_offset(2i32.wrapping_mul(4i32) as isize);
                                };
                            }
                        } else {
                            let mut size_2: u32 =
                                (super::as_datatype::as_c_data_type_get_size_in_memory_bytes(dt)
                                    as u32);
                            // Align the offset to 4 bytes boundary
                            if ((size_2 >= (4i32 as u32))
                                && (((*buffer.cast::<Ptr>() as u64) & (3i32 as u64)) != 0u64))
                            {
                                {
                                    let place = buffer;
                                    *place.cast::<Ptr>() = (*place.cast::<Ptr>()).wrapping_offset(
                                        ((4i32 as u64).wrapping_sub(
                                            ((*buffer.cast::<Ptr>() as u64) & (3i32 as u64)),
                                        ) as isize),
                                    );
                                };
                            }
                            // Advance the buffer
                            {
                                let place = buffer;
                                *place.cast::<Ptr>() =
                                    (*place.cast::<Ptr>()).wrapping_offset(size_2 as isize);
                            };
                        }
                    }
                } else {
                    if ((*((*node.cast::<Ptr>()).add(AS_S_LIST_PATTERN_NODE_TYPE)).cast::<u32>()
                        as i32)
                        == (AS_LPT_START as i32))
                    {
                        // If we're not in a repeat iteration, then only 1 value should be destroyed
                        if (count <= 0i32) {
                            count = 1i32;
                        }
                        while ({
                            let previous = count;
                            count = count.wrapping_sub(1i32);
                            previous
                        } != 0i32)
                        {
                            let mut sub_list: Ptr = *node.cast::<Ptr>();
                            self::as_c_script_engine_destroy_sub_list(
                                this,
                                buffer,
                                (&raw mut sub_list).cast::<u8>(),
                            );

                            if (count == 0i32) {
                                *node.cast::<Ptr>() = sub_list;
                            }
                        }
                    } else {
                        if ((*((*node.cast::<Ptr>()).add(AS_S_LIST_PATTERN_NODE_TYPE)).cast::<u32>()
                            as i32)
                            == (AS_LPT_END as i32))
                        {
                            return;
                        }
                    }
                }
            }
            *node.cast::<Ptr>() =
                *((*node.cast::<Ptr>()).add(AS_S_LIST_PATTERN_NODE_NEXT)).cast::<Ptr>();
        }
    }
}

// asCScriptEngine::GetParentNameSpace

// internal
#[unsafe(export_name = "_ZNK15asCScriptEngine18GetParentNameSpaceEP12asSNameSpace")]
pub(crate) unsafe extern "C" fn as_c_script_engine_get_parent_name_space(
    this: Ptr,
    mut ns: Ptr,
) -> Ptr {
    unsafe {
        if ns.is_null() {
            return null_mut::<u8>();
        }
        if (ns
            == *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_NAME_SPACES), (0i32 as u32)))
                .cast::<Ptr>())
        {
            return null_mut::<u8>();
        }
        let mut scope_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let scope = scope_storage.create(|dst| {
            super::as_string::copy(dst, ns.add(AS_S_NAME_SPACE_NAME));
        });
        let mut pos: i32 = super::as_string::find_last_match(scope, c_text(c"::"));
        if (pos >= 0i32) {
            {
                let mut tmp = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
                super::as_string::assign_move(
                    scope,
                    tmp.create(|dst| {
                        super::as_string::slice(dst, scope, (0i32 as u64), (pos as u64));
                    }),
                );
            }
            return self::as_c_script_engine_find_name_space(
                this,
                super::as_string::address(scope),
            );
        }
        *(array::Array::<Ptr>::at(this.add(AS_C_SCRIPT_ENGINE_NAME_SPACES), (0i32 as u32)))
            .cast::<Ptr>()
    }
}
